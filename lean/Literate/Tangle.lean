/-
Tangle — the core transform, on top of `Literate.Modules`.

`tangle` turns a literate program into source code by *expanding module
references*: starting from the unnamed "root" code, each `@<Name@>` reference
is replaced by that name's replacement text, recursively. CWEB concatenates
all `@<Name@>=` sections sharing a name, which we model with `Env.lookup`
gathering every matching entry in order.

This is where the pipeline stops being a round-trip (an isomorphism) and
becomes a real transformation. Note we do NOT reproduce C `ctangle`'s output
byte-for-byte: ctangle additionally strips comments, reformats the C, and
emits `#line` directives / section markers. This models the *expansion
semantics* — the part that's actually about the literate structure.

Module expansion can diverge on cyclic definitions (which CWEB forbids), so
`expand` is fuel-bounded rather than well-founded — honest about the partiality.
The one clean theorem: expanding reference-free code is the identity.
-/
import Literate.Modules

namespace Literate

/-- A tangle environment: named replacement texts, in source order. Multiple
entries may share a name (CWEB concatenates them). -/
abbrev Env := List (List Tok × List Node)

/-- Strip a trailing `...` (CWEB name abbreviation marker), returning the stem
and whether an ellipsis was present. -/
def stripEllipsis (x : List Tok) : List Tok × Bool :=
  if x.reverse.take 3 == [Tok.lit '.', Tok.lit '.', Tok.lit '.'] then
    ((x.reverse.drop 3).reverse, true)
  else
    (x, false)

/-- Is this token a whitespace literal (space, newline, tab, CR)? Module-name
matching in CWEB normalises any run of whitespace to a single space, so we
need to recognise the run-members. -/
def isWsTok : Tok → Bool
  | .lit ' ' | .lit '\n' | .lit '\t' | .lit '\r' => true
  | _ => false

/-- Normalise module-name whitespace the way CWEB's `names_match` does:
collapse every run of whitespace tokens to one space, drop a leading run, drop
a trailing run. Reference sites in pdftex.web often wrap a module name across
several lines for readability (`@<Move to next line of file,\n    or |goto
restart|...@>`); the definition site keeps it on one line with single spaces.
Without this normalisation the reference and definition look like different
names and the inline section never expands. -/
def normWs (xs : List Tok) : List Tok :=
  let rec go : List Tok → Bool → List Tok → List Tok
    | [], _, acc => acc.reverse
    | t :: rest, prevWs, acc =>
        if isWsTok t then
          go rest true acc
        else
          if prevWs ∧ acc ≠ [] then
            go rest false (t :: .lit ' ' :: acc)
          else
            go rest false (t :: acc)
  go xs false []

/-- CWEB module-name matching: a `Foo...` abbreviation matches any name with
`Foo` as a prefix; two full names match iff equal. Whitespace is normalised
on both sides via `normWs` so multi-line references match single-line
definitions of the same name. -/
def nameMatch (a b : List Tok) : Bool :=
  let (saRaw, ea) := stripEllipsis (normWs a)
  let (sbRaw, eb) := stripEllipsis (normWs b)
  let sa := normWs saRaw
  let sb := normWs sbRaw
  let na := normWs a
  let nb := normWs b
  match ea, eb with
  | true, true => sa.isPrefixOf sb || sb.isPrefixOf sa
  | true, false => sa.isPrefixOf nb
  | false, true => sb.isPrefixOf na
  | false, false => na == nb

/-- All replacement nodes for a name, concatenated in order. Uses CWEB
abbreviation matching, so `@<Foo...@>` references resolve to the `@<Foo …@>=`
definition(s). -/
def Env.lookup (env : Env) (nm : List Tok) : List Node :=
  (env.filter (fun e => nameMatch e.1 nm)).flatMap (·.2)

/-- Tail-recursive worklist expansion (stack-safe). `worklist` holds the
node-lists still to process, front first; `acc` collects output tokens in
reverse. A module *reference* pushes its (looked-up) replacement nodes to the
front of the worklist — depth-first expansion — keeping every recursive call in
tail position. A `@<…@>=` *definition* marker contributes nothing. `fuel`
bounds the recursion. -/
def expandAux (env : Env) : Nat → List (List Node) → List Tok → List Tok
  | 0, _, acc => acc.reverse
  | _ + 1, [], acc => acc.reverse
  | fuel + 1, [] :: rest, acc => expandAux env fuel rest acc
  | fuel + 1, (Node.tok t :: ns) :: rest, acc => expandAux env fuel (ns :: rest) (t :: acc)
  | fuel + 1, (Node.modname _ nm defn :: ns) :: rest, acc =>
      if defn then
        expandAux env fuel (ns :: rest) acc
      else
        expandAux env fuel (env.lookup nm :: ns :: rest) acc

/-- Expand a node list into output tokens, replacing each module reference with
its (recursively expanded) replacement text. Stack-safe via `expandAux`.

(Behaviour is validated by the concrete tests in `TangleTest` — substitution,
nesting, same-name concatenation, and reference-free identity.) -/
def expand (env : Env) (fuel : Nat) (nodes : List Node) : List Tok :=
  expandAux env fuel [nodes] []

/-- Tangle to a string: expand the root against the environment. -/
def emit (env : Env) (fuel : Nat) (root : List Node) : String :=
  print (expand env fuel root)

end Literate
