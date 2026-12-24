/-
Wiring the parse phases into `tangle` — turning a real `.w` *string* into
tangled output.

For each section (from the `Section` phase) we re-scan its body with the
module scanner (`Modules`) and find where the *code* begins:
  * a `@<Name@>=` definition node  → a named environment entry (its body is
    the rest of the section);
  * a `@c` / `@p` escape           → unnamed code, appended to the root;
  * anything earlier               → TeX commentary, dropped (tangle ignores it).

The root is the concatenation of unnamed code across sections; the environment
collects the named definitions (same-name concatenation handled by
`Env.lookup`). `@d`/`@f` macros are not modeled in this v0 (note).
-/
import Literate.Section
import Literate.Modules
import Literate.Tangle
import Literate.Macro
import Literate.Numeric
import Literate.Pool
import Literate.Controls

namespace Literate

/-- `@c`/`@p` begin an unnamed code part. -/
def isCodeStart (c : Char) : Bool := c == 'c' || c == 'C' || c == 'p' || c == 'P'

/-- `@d`/`@D` (definition) and `@f`/`@s` (format) begin the "middle" part. -/
def isDefStart (c : Char) : Bool :=
  c == 'd' || c == 'D' || c == 'f' || c == 'F' || c == 's' || c == 'S'

/-- `@d`/`@D` ONLY — the real tangle-time macro definition. `@f`/`@s` are
WEAVE format hints (`@f type==true` tells WEAVE to render `type` in the
font used for the keyword `true`); they MUST NOT be treated as tangle
expansions. pdftex.web has `@f type==true` and `type` is a real procedure
field accessor (`@d type(#) == mem[#].hh.b0`); confusing the two replaces
every `type(k)` in `initialize`'s body with `true(k)`. -/
def isMacroDefStart (c : Char) : Bool :=
  c == 'd' || c == 'D'

/-- A node that ends the TeX/def run and begins a new part. -/
def isMarkerNode : Node → Bool
  | .modname _ _ defn => defn
  | .tok (.esc c) => isCodeStart c || isDefStart c
  | _ => false

/-- Tail-recursive accumulator for `spanToMarker` — pdftex.web (40 K lines)
needs the stack flat. `partial` because Lean's structural-recursion checker
needs an explicit measure; spec proves it (induction on length). -/
partial def spanToMarkerAcc : List Node → List Node → List Node × List Node
  | [], acc => (acc.reverse, [])
  | n :: rest, acc =>
      if isMarkerNode n then (acc.reverse, n :: rest)
      else spanToMarkerAcc rest (n :: acc)

def spanToMarkerTR (ns : List Node) : List Node × List Node := spanToMarkerAcc ns []

/-- Nodes up to (excluding) the next part marker, plus the rest (from marker).
(Logical spec; compiled via the stack-safe `spanToMarkerTR`.) -/
@[implemented_by spanToMarkerTR]
def spanToMarker : List Node → List Node × List Node
  | [] => ([], [])
  | n :: rest => if isMarkerNode n then ([], n :: rest) else
      let (a, b) := spanToMarker rest
      (n :: a, b)

/-- Walk a section's parts (positioned at the first marker): collect the
unnamed code (root), any named-module definition (env), and the `@d`/`@f`
definition bodies. Fuel-bounded. -/
def collectFromMarkers : Nat → List Node → List Node × Env × List (List Node)
  | 0, _ => ([], [], [])
  | _ + 1, [] => ([], [], [])
  | fuel + 1, n :: rest =>
      match n with
      | .modname _ nm true => ([], [(nm, rest)], [])
      | .tok (.esc c) =>
          if isCodeStart c then (rest, [], [])
          else if isMacroDefStart c then
            -- `@d` proper — emit the body as a tangle-time macro.
            let (body, more) := spanToMarker rest
            let (root, env, defs) := collectFromMarkers fuel more
            (root, env, body :: defs)
          else if isDefStart c then
            -- `@f`/`@s` format hint — walk past its body but DON'T emit it.
            let (_, more) := spanToMarker rest
            collectFromMarkers fuel more
          else collectFromMarkers fuel rest
      | _ => collectFromMarkers fuel rest

/-- From one section's scanned nodes: its (root code, env entries, `@d`/`@f`
definition bodies). Skips leading TeX commentary, then walks the parts. -/
def collectSection (nodes : List Node) : List Node × Env × List (List Node) :=
  collectFromMarkers (nodes.length + 1) (spanToMarker nodes).2

/-- Extract the tangle root + environment + definition bodies from a token
stream: parse into sections, then collect each section's contribution. -/
def extract (toks : List Tok) : List Node × Env × List (List Node) :=
  (parse toks).sections.foldl
    (fun acc sec =>
      let (r, e, d) := collectSection (scanAll sec.body)
      (acc.1 ++ r, acc.2.1 ++ e, acc.2.2 ++ d))
    ([], [], [])

/-- The `@d`/`@f` definition bodies of a source (each a node list). Useful for
translation (macros → target constants) and for `#define` emission. -/
def extractDefs (toks : List Tok) : List (List Node) := (extract toks).2.2

/-- Tangle a literate source string to its program text (expands the root;
`@d`/`@f` definitions are extracted separately via `extractDefs`). -/
def tangleString (fuel : Nat) (s : String) : String :=
  let (root, env, _defs) := extract (lex s)
  emit env fuel root

/-- A typed tangle-output item — the program as a structured value rather than
a flat string. `define` is a `@d`/`@f` macro (its `name value` body tokens);
`code` is a run of expanded program tokens. Rendered to text by `OutItem.render`. -/
inductive OutItem where
  | define : List Tok → OutItem
  | code : List Tok → OutItem
  deriving DecidableEq, Repr, Inhabited

/-- Render one output item to text: a `define` becomes a `#define` line; `code`
prints verbatim. (The Printer for the `OutItem` model.) -/
def OutItem.render : OutItem → String
  | .define body => "#define" ++ print body
  | .code toks => print toks

/-- Render a tangle program (a list of output items) to text. -/
def renderProgram (items : List OutItem) : String :=
  String.intercalate "" (items.map OutItem.render)

/-- Tangle to the typed output model: one `define` per `@d`/`@f` definition,
then the expanded program `code`. This is the typed transform
`Literate → List OutItem`; `renderProgram` is the (separate) Printer. -/
def tangleItems (fuel : Nat) (s : String) : List OutItem :=
  let (root, env, defs) := extract (lex s)
  defs.map (fun d => OutItem.define (expand env fuel d)) ++ [OutItem.code (expand env fuel root)]

/-- Full tangle to text: render the typed output items. -/
def tangleProgram (fuel : Nat) (s : String) : String :=
  renderProgram (tangleItems fuel s)

/-- The `@d`/`@f` definition bodies parsed as WEB macros (those that parse). -/
def collectMacros (toks : List Tok) : List Macro :=
  (extractDefs toks).filterMap (fun d => parseDef (flattenNodes d))

/-- WEB-faithful tangle: expand module references *and* `@d` macro uses. First
the root is module-expanded (splicing every `@<Name@>`), then `@d` macros are
expanded inline at their use sites (parametric `#` substituted). This is closer
to real `tangle` than `tangleString`, which left macros unexpanded. -/
def tangleFaithful (fuel : Nat) (s : String) : String :=
  let toks := lex s
  let (root, env, _defs) := extract toks
  let expanded := expandMacros (foldNumericMacros (collectMacros toks)) fuel (expand env fuel root)
  print (stripComments (cleanControlCodes expanded))

/-- Fully-faithful tangle: module expansion, `@d` macro expansion (numeric
folding included), WEB in-code control-code cleanup, then string pooling.
Returns the program text (with `"…"` constants replaced by their pool numbers)
paired with the rendered string pool. -/
def tangleWithPool (fuel : Nat) (s : String) : String × String :=
  let toks := lex s
  let (root, env, _defs) := extract toks
  let expanded := expandMacros (foldNumericMacros (collectMacros toks)) fuel (expand env fuel root)
  let (pooled, pool) := poolStrings (stripComments (cleanControlCodes expanded))
  (print pooled, renderPool pool)

/-- Same as `tangleWithPool`, but returns the structured pool — a list of
`(strNumber, chars)` pairs starting at 256 — so callers can emit it as
typed Rust statics (offsets + bytes) rather than parse the rendered form.
-/
def tangleWithStructuredPool (fuel : Nat) (s : String)
    : String × List (Nat × List Char) :=
  let toks := lex s
  let (root, env, _defs) := extract toks
  let expanded := expandMacros (foldNumericMacros (collectMacros toks)) fuel (expand env fuel root)
  let (pooled, pool) := poolStrings (stripComments (cleanControlCodes expanded))
  (print pooled, pool)

end Literate
