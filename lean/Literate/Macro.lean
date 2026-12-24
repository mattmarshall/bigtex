/-
WEB `@d` macro expansion — the piece that makes tangle *faithful* rather than
module-references-only.

In WEB (Knuth's `tangle.web`) a definition is one of

    @d name == replacement            { general macro }
    @d name = 9999                    { numeric macro }
    @d incr(#) == #:=#+1              { parametric macro, one parameter `#` }

and tangle replaces every later *use* of `name` in the program text with its
replacement, substituting the actual argument for `#` in the parametric case.
A trailing `{…}` WEB comment in the definition is stripped.

This module models exactly that substitution over the char-level `Tok` stream:
`parseDef` reads one `@d` body into a `Macro`, and `expandMacros` rewrites a
token stream, expanding macro uses to a fixed point (fuel-bounded — WEB forbids
cyclic macros, so this is honest about the partiality). It is a transform, not
a round-trip; behaviour is pinned by the concrete tests in `MacroTest`.

Not modelled in v0: WEB's numeric-macro constant folding, the string pool, and
the `@{`/`@}`/`@t@>` control codes (they pass through verbatim).
-/
import Literate.Modules

namespace Literate

/-- A WEB `@d` macro: an identifier `name`, whether it takes the single `#`
parameter, and its replacement `body` (comments stripped, trimmed). -/
structure Macro where
  name : List Char
  params : Bool
  body : List Tok
  deriving DecidableEq, Repr, Inhabited

/-- Identifier-start char (WEB identifiers begin with a letter or `_`). -/
def isIdentStart (c : Char) : Bool := c.isAlpha || c == '_'
/-- Identifier-continuation char (letters, digits, `_`). -/
def isIdentChar (c : Char) : Bool := c.isAlphanum || c == '_'
/-- Whitespace char. -/
def isWsChar (c : Char) : Bool := c == ' ' || c == '\t' || c == '\n' || c == '\r'

/-- Read a maximal identifier run off the front: its chars + the remaining toks. -/
def takeIdent : List Tok → List Char × List Tok
  | Tok.lit c :: rest =>
      if isIdentChar c then
        let (cs, r) := takeIdent rest
        (c :: cs, r)
      else ([], Tok.lit c :: rest)
  | ts => ([], ts)

/-- Drop leading whitespace tokens. -/
def dropWs : List Tok → List Tok
  | Tok.lit c :: rest => if isWsChar c then dropWs rest else Tok.lit c :: rest
  | ts => ts

/-- Drop trailing whitespace tokens. -/
def trimTrailWs (ts : List Tok) : List Tok := (dropWs ts.reverse).reverse

/-- Substitute the argument tokens for each `#` in a parametric macro body. -/
def substHash (body arg : List Tok) : List Tok :=
  body.flatMap (fun t => match t with | Tok.lit '#' => arg | _ => [t])

/-- Strip WEB `{…}` comments (balanced) from a token stream. `acc` is reversed
output; `depth` tracks brace nesting. TeX-escape-aware inside comments: a
`\X` shields the next char (so `\}` doesn't prematurely close the comment).
Same trick as `Literate.stripCommentsAux` — needed when macro bodies have TeX
prose containing `\{` or `\}` (e.g. pdftex.web's `init==`/`tini==` comments
have `\.{@@\}}` which without shielding closes the macro body comment too
early, leaking TeX prose into the macro's expansion). -/
def removeComments : Nat → Nat → List Tok → List Tok → List Tok
  | 0, _, ts, acc => acc.reverse ++ ts
  | _ + 1, _, [], acc => acc.reverse
  | fuel + 1, depth, Tok.lit '\\' :: t :: rest, acc =>
      if depth > 0 then removeComments fuel depth rest acc
      else removeComments fuel depth rest (t :: Tok.lit '\\' :: acc)
  | fuel + 1, depth, t :: rest, acc =>
      match t with
      | Tok.lit '{' => removeComments fuel (depth + 1) rest acc
      | Tok.lit '}' =>
          if depth > 0 then removeComments fuel (depth - 1) rest acc
          else removeComments fuel depth rest (t :: acc)
      | _ =>
          if depth > 0 then removeComments fuel depth rest acc
          else removeComments fuel depth rest (t :: acc)

/-- Skip a Pascal/WEB string body until the matching closing quote `q`,
treating a doubled `qq` as an in-string escape. The opening quote `q` is
*already* consumed; this returns the body tokens (including the closing `q`)
plus the rest after it. Keeps macro-arg paren-balancing immune to `)` / `(`
characters that live inside string literals. -/
private def takeQuoted (q : Char) : Nat → List Tok → List Tok → List Tok × List Tok
  | 0, ts, acc => (acc.reverse, ts)
  | _ + 1, [], acc => (acc.reverse, [])
  | fuel + 1, Tok.lit c :: Tok.lit c' :: rest, acc =>
      if c == q && c' == q then
        takeQuoted q fuel rest (Tok.lit q :: Tok.lit q :: acc)
      else if c == q then
        ((Tok.lit q :: acc).reverse, Tok.lit c' :: rest)
      else takeQuoted q fuel (Tok.lit c' :: rest) (Tok.lit c :: acc)
  | fuel + 1, Tok.lit c :: rest, acc =>
      if c == q then ((Tok.lit q :: acc).reverse, rest)
      else takeQuoted q fuel rest (Tok.lit c :: acc)
  | fuel + 1, t :: rest, acc => takeQuoted q fuel rest (t :: acc)

/-- Read a balanced parenthesised group (the opening `(` already consumed):
returns the inner tokens + the tokens after the matching `)`. Skips over
single- and double-quoted strings verbatim — a `)` inside `"…"` or `'…'`
must not close the group (the v0 bug that swallowed `app(")")`'s following
tokens). -/
def takeBalanced : Nat → Nat → List Tok → List Tok → Option (List Tok × List Tok)
  | 0, _, _, _ => none
  | _ + 1, _, [], _ => none
  | fuel + 1, depth, t :: rest, acc =>
      match t with
      | Tok.lit ')' =>
          if depth == 1 then some (acc.reverse, rest)
          else takeBalanced fuel (depth - 1) rest (t :: acc)
      | Tok.lit '(' => takeBalanced fuel (depth + 1) rest (t :: acc)
      | Tok.lit '\'' =>
          let (body, rest') := takeQuoted '\'' (rest.length + 1) rest []
          takeBalanced fuel depth rest' (body.reverse ++ Tok.lit '\'' :: acc)
      | Tok.lit '"' =>
          let (body, rest') := takeQuoted '"' (rest.length + 1) rest []
          takeBalanced fuel depth rest' (body.reverse ++ Tok.lit '"' :: acc)
      | _ => takeBalanced fuel depth rest (t :: acc)

/-- Drop both lit whitespace AND WEAVE-only control codes (`@/`, `@+`, `@|`,
`@#`, `@;`, `@\`, `@&`) that may sit between a parametric macro's name and
its `(…)` arg. Plus `@^…@>` / `@.…@>` / `@:…@>` / `@t…@>` index-entry spans.
Needed because pdftex.web's `help2("text1")@/ ("text2")` and similar uses
write WEAVE formatting hints between the chained `(…)` calls. -/
partial def dropWsAndControls : List Tok → List Tok
  | [] => []
  | Tok.lit c :: rest =>
      if isWsChar c then dropWsAndControls rest else Tok.lit c :: rest
  | Tok.esc c :: rest =>
      if c == '/' || c == '+' || c == '|' || c == '#' || c == ';' ||
         c == '\\' || c == '&' then
        dropWsAndControls rest
      else if c == '^' || c == '.' || c == ':' || c == 't' then
        -- skip the `@X…@>` span body up to and including the closing `@>`.
        let rec skipBody : List Tok → List Tok
          | [] => []
          | Tok.esc '>' :: r => r
          | _ :: r => skipBody r
        dropWsAndControls (skipBody rest)
      else Tok.esc c :: rest

/-- Parse a parametric macro's actual argument: skip leading whitespace AND
WEAVE-only control codes, then a balanced `(…)`. Returns the inner argument
tokens + the rest. -/
def parseArg (ts : List Tok) : Option (List Tok × List Tok) :=
  match dropWsAndControls ts with
  | Tok.lit '(' :: rest => takeBalanced (rest.length + 1) 1 rest []
  | _ => none

/-- Strip `@X…@>` WEAVE-only span constructs (index entries `@:`/`@^`/`@.`/`@:`,
TeX prose `@t…@>`) from a token list. Without this, a stray `{` in a
TeX-prose body (e.g. `@:TeXbook}{\sl The \TeX book@>` after the `@d` value)
opens what `removeComments` treats as a Pascal comment, with no closing `}`
inside the index body — so the comment "stays open" to end of the macro
body and silently swallows the trailing `@>`. pdftex.web has this pattern
right after `@d escape=0 {…}`; without this pre-pass the `escape` macro
body ends up carrying the index-entry text, which then leaks into every
expansion of `escape`. -/
partial def stripIndexEntries : List Tok → List Tok → List Tok
  | [], acc => acc.reverse
  | Tok.esc c :: rest, acc =>
      if c == ':' ∨ c == '^' ∨ c == '.' ∨ c == 't' then
        -- skip everything up to (and including) the matching `esc '>'`
        let rec skip : List Tok → List Tok
          | [] => []
          | Tok.esc '>' :: r => r
          | _ :: r => skip r
        stripIndexEntries (skip rest) acc
      else
        stripIndexEntries rest (Tok.esc c :: acc)
  | t :: rest, acc => stripIndexEntries rest (t :: acc)

/-- Parse one `@d` definition body (the tokens *after* the `@d` escape) into a
`Macro`. Returns `none` if it doesn't begin with an identifier followed by
`=`/`==`. -/
def parseDef (raw : List Tok) : Option Macro :=
  let (nameCs, ts1) := takeIdent (dropWs raw)
  match nameCs with
  | [] => none
  | c :: _ =>
      if !isIdentStart c then none else
        let (params, ts2) :=
          match ts1 with
          | Tok.lit '(' :: Tok.lit '#' :: Tok.lit ')' :: r => (true, r)
          | _ => (false, ts1)
        match dropWs ts2 with
        | Tok.lit '=' :: r =>
            -- consume an optional second `=` (WEB's `==` macro sign vs `=` numeric)
            let r2 := match r with | Tok.lit '=' :: r' => r' | _ => r
            -- Strip index entries (`@:…@>` etc.) BEFORE comment removal, so a
            -- `{` inside the index body can't open a Pascal "comment" that
            -- runs off the end of the macro body.
            let r3 := stripIndexEntries r2 []
            let cleaned := removeComments (r3.length + 1) 0 r3 []
            some { name := nameCs, params := params, body := trimTrailWs (dropWs cleaned) }
        | _ => none

/-- Find a macro by exact name. -/
def findMacro (ms : List Macro) (name : List Char) : Option Macro :=
  ms.find? (fun m => m.name == name)

private def revLits (cs : List Char) : List Tok := cs.reverse.map Tok.lit

/-- Take tokens up to and including the first `lit close`. -/
private def takeTo (close : Char) : List Tok → List Tok × List Tok
  | Tok.lit c :: rest =>
      if c == close then ([Tok.lit c], rest)
      else let (a, b) := takeTo close rest; (Tok.lit c :: a, b)
  | t :: rest => let (a, b) := takeTo close rest; (t :: a, b)
  | [] => ([], [])

/-- Eat a `{…}` Pascal-WEB comment body (the opening `{` already consumed),
TeX-escape AND depth aware: a `\X` shields the next char so `\\par` doesn't
look like a comment-close, and `{`/`}` are brace-counted so TeX prose like
`\.{\\par}` (which opens an inner `{`) doesn't make the outer `}` of that
inner group close the OUTER Pascal comment. (Real Pascal comments don't
nest, but pdftex.web's prose-in-comments routinely nests TeX braces, and
that pattern would otherwise leak `won't`'s `'` outside the comment and
trigger `skipPasStr` on it.) Returns the body tokens (including the
closing `}`) plus the rest after it. -/
private def takeCommentAux : Nat → Nat → List Tok → List Tok → List Tok × List Tok
  | 0, _, ts, acc => (acc.reverse, ts)
  | _ + 1, _, [], acc => (acc.reverse, [])
  | fuel + 1, depth, Tok.lit '\\' :: t :: rest, acc =>
      takeCommentAux fuel depth rest (t :: Tok.lit '\\' :: acc)
  | fuel + 1, depth, Tok.lit '{' :: rest, acc =>
      takeCommentAux fuel (depth + 1) rest (Tok.lit '{' :: acc)
  | _ + 1, 0, Tok.lit '}' :: rest, acc =>
      ((Tok.lit '}' :: acc).reverse, rest)
  | fuel + 1, depth, Tok.lit '}' :: rest, acc =>
      takeCommentAux fuel (depth - 1) rest (Tok.lit '}' :: acc)
  | fuel + 1, depth, t :: rest, acc => takeCommentAux fuel depth rest (t :: acc)

private def takeComment (ts : List Tok) : List Tok × List Tok :=
  takeCommentAux (ts.length + 1) 0 ts []

/-- Skip a Pascal string body until matching `q` (the opening `q` already
consumed). Treats a doubled `qq` as an in-string escape. Returns the body
tokens (including the closing `q`) plus the rest. Used by expandMacroAux to
*not* macro-expand or comment-scan inside string literals. -/
private def skipPasStr (q : Char) : Nat → List Tok → List Tok → List Tok × List Tok
  | 0, ts, acc => (acc.reverse, ts)
  | _ + 1, [], acc => (acc.reverse, [])
  -- Doubled close-quote inside the string body is an escape: keep both, continue.
  | fuel + 1, Tok.lit c :: Tok.lit c' :: rest, acc =>
      if c == q && c' == q then skipPasStr q fuel rest (Tok.lit q :: Tok.lit q :: acc)
      else if c == q then ((Tok.lit q :: acc).reverse, Tok.lit c' :: rest)
      else skipPasStr q fuel (Tok.lit c' :: rest) (Tok.lit c :: acc)
  -- Single lit at end of input: close if it's the quote, otherwise consume and
  -- continue (the prior pair-of-lits case only fires with ≥2 lits; this catches
  -- the trailing-singleton case without bailing out mid-string).
  | fuel + 1, Tok.lit c :: rest, acc =>
      if c == q then ((Tok.lit q :: acc).reverse, rest)
      else skipPasStr q fuel rest (Tok.lit c :: acc)
  | fuel + 1, t :: rest, acc => skipPasStr q fuel rest (t :: acc)

/-- Core macro-expansion loop. `acc` is reversed output. Macro replacements are
pushed back onto the *input* (so nested/iterated uses re-expand) while only
verbatim tokens accumulate — keeping every call in tail position. `fuel` bounds
expansion (WEB forbids cyclic macros). -/
def expandMacroAux (ms : List Macro) : Nat → List Tok → List Tok → List Tok
  | 0, ts, acc => acc.reverse ++ ts
  | _ + 1, [], acc => acc.reverse
  | fuel + 1, Tok.lit '\'' :: rest, acc =>
      -- Pascal single-quoted string: pass through verbatim. Critical for
      -- pdftex.web because `@d TEX==PDFTEX` redefines the identifier `TEX`,
      -- and without this skip every `TEX` *inside* a Pascal string literal
      -- (like `bad_pool('! TEX.POOL has no check sum.')`) gets expanded —
      -- corrupting the string. With the takeQuoted (and skipPasStr) string
      -- skip now string-safe (later commit), re-enabling this is safe.
      let (body, after) := skipPasStr '\'' (rest.length + 1) rest []
      expandMacroAux ms fuel after (body.reverse ++ Tok.lit '\'' :: acc)
  | fuel + 1, Tok.lit '"' :: rest, acc =>
      -- Pascal-WEB double-quoted string: same — and a `{` inside (e.g. `"{"`
      -- as a 1-char string) must NOT open a comment.
      let (body, after) := skipPasStr '"' (rest.length + 1) rest []
      expandMacroAux ms fuel after (body.reverse ++ Tok.lit '"' :: acc)
  | fuel + 1, Tok.lit '{' :: rest, acc =>
      -- A `{…}` Pascal-WEB comment: pass through verbatim. Use
      -- `takeComment` (TeX-escape-aware) so `\.{\\par}` inside the comment
      -- doesn't close the outer at its inner `}` — otherwise the trailing
      -- comment text (with a stray `won't` apostrophe) escapes the comment
      -- and triggers `skipPasStr`, swallowing thousands of unrelated tokens.
      let (cmt, after) := takeComment rest
      expandMacroAux ms fuel after (cmt.reverse ++ (Tok.lit '{' :: acc))
  | fuel + 1, Tok.lit c :: rest, acc =>
      if isIdentStart c then
        let (name, after) := takeIdent (Tok.lit c :: rest)
        match findMacro ms name with
        | some m =>
            if m.params then
              match parseArg after with
              | some (arg, rest') => expandMacroAux ms fuel (substHash m.body arg ++ rest') acc
              | none => expandMacroAux ms fuel after (revLits name ++ acc)
            else
              expandMacroAux ms fuel (m.body ++ after) acc
        | none => expandMacroAux ms fuel after (revLits name ++ acc)
      else
        expandMacroAux ms fuel rest (Tok.lit c :: acc)
  | fuel + 1, t :: rest, acc => expandMacroAux ms fuel rest (t :: acc)

/-- Expand all macro uses in a token stream to a fixed point (fuel-bounded).
Pre-strips WEAVE-only `@X…@>` index/prose spans (`@:`, `@^`, `@.`, `@t`)
because their TeX prose can contain a STRAY apostrophe (e.g.
`@.TEX.POOL doesn't match@>`), which expandMacroAux's Pascal-string skip
would otherwise treat as a string opener — swallowing thousands of tokens
until the next `'` somewhere far away, all unmacro-expanded. -/
def expandMacros (ms : List Macro) (fuel : Nat) (ts : List Tok) : List Tok :=
  expandMacroAux ms fuel (stripIndexEntries ts []) []

end Literate
