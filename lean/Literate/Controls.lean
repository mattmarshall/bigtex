/-
WEB in-code control-code cleanup — the pass that turns faithful-tangled output
into actual Pascal-H by handling the `@`-codes that survive expansion.

Real `tangle` interprets/strips WEB's in-code control codes; ours passed them
through verbatim (≈1000 stray `@`s on tangle.web). This pass, run after module
+ macro expansion (so the `@{`/`@}` introduced by `debug`/`stat` macros are
present) and before string pooling, handles them per `tangle.web`:

  * `@'ddd` / `@"hhh`  — octal / hex constant → its decimal value;
  * `@t…@>` `@^…@>` `@.…@>` `@:…@>` — TeX text / index entries → stripped whole;
  * `@& @{ @} @/ @| @# @+ @; @\` — join / debug-bracket / spacing markers → deleted;
  * `@@` — a literal at-sign;
  * any other stray `@x` (e.g. a lone `@>`) — dropped.

Stack-safe (tail-recursive accumulator); `fuel` bounds the scan (the tracked
deferred fuel-removal applies here too).
-/
import Literate.Lexer

namespace Literate

private def isOct (c : Char) : Bool := '0' ≤ c && c ≤ '7'
private def isHex (c : Char) : Bool :=
  ('0' ≤ c && c ≤ '9') || ('a' ≤ c && c ≤ 'f') || ('A' ≤ c && c ≤ 'F')

private def digitVal (c : Char) : Nat :=
  if '0' ≤ c && c ≤ '9' then c.toNat - '0'.toNat
  else if 'a' ≤ c && c ≤ 'f' then c.toNat - 'a'.toNat + 10
  else if 'A' ≤ c && c ≤ 'F' then c.toNat - 'A'.toNat + 10
  else 0

private def digitsToNat (base : Nat) (cs : List Char) : Nat :=
  cs.foldl (fun a c => a * base + digitVal c) 0

/-- Take a leading run of `lit` chars satisfying `p`. -/
private def takeLitRun (p : Char → Bool) : List Tok → List Char × List Tok
  | Tok.lit c :: rest => if p c then let (cs, r) := takeLitRun p rest; (c :: cs, r)
                         else ([], Tok.lit c :: rest)
  | ts => ([], ts)

/-- Skip up to and including the next `@>` (`esc '>'`). -/
private def skipToClose : Nat → List Tok → List Tok
  | 0, ts => ts
  | _ + 1, [] => []
  | _ + 1, Tok.esc '>' :: rest => rest
  | fuel + 1, _ :: rest => skipToClose fuel rest

private def litsRev (cs : List Char) : List Tok := cs.reverse.map Tok.lit

/-- The previous emitted char in the reversed accumulator (peek at `acc.head`). -/
private def lastEmittedChar (acc : List Tok) : Option Char :=
  match acc with
  | Tok.lit c :: _ => some c
  | _ => none

private def isAlnumLit (c : Char) : Bool :=
  ('0' ≤ c && c ≤ '9') || ('a' ≤ c && c ≤ 'z') || ('A' ≤ c && c ≤ 'Z') || c == '_'

/-- Prepend a separator space if the last emitted char is alphanumeric — keeps
`x div@'400` from collapsing to `x div256` (one identifier) on numeric-fold. -/
private def sepIfAlnum (acc : List Tok) : List Tok :=
  match lastEmittedChar acc with
  | some c => if isAlnumLit c then Tok.lit ' ' :: acc else acc
  | none => acc

/-- Core cleanup loop. `acc` is reversed output; `depth` tracks `@{`-nesting so
nested WEB braces collapse to one Pascal comment (emit `{`/`}` only at the
outermost level). Macro-introduced `@`-codes are handled, everything else
passes through. -/
def cleanAux : Nat → Nat → List Tok → List Tok → List Tok
  | 0, _, ts, acc => acc.reverse ++ ts
  | _ + 1, _, [], acc => acc.reverse
  | fuel + 1, depth, Tok.esc e :: rest, acc =>
      if e == '\'' then
        let (ds, r) := takeLitRun isOct rest
        cleanAux fuel depth r (litsRev (toString (digitsToNat 8 ds)).toList ++ sepIfAlnum acc)
      else if e == '"' then
        let (ds, r) := takeLitRun isHex rest
        cleanAux fuel depth r (litsRev (toString (digitsToNat 16 ds)).toList ++ sepIfAlnum acc)
      else if e == 't' || e == '^' || e == '.' || e == ':' then
        cleanAux fuel depth (skipToClose (rest.length + 1) rest) acc
      else if e == '@' then
        cleanAux fuel depth rest (Tok.lit '@' :: acc)
      else if e == '{' then
        -- `@{` opens; emit a literal `{` only for the outermost (so a
        -- `debug @{$C+@} gubed` block collapses to one comment `{ $C+ }`,
        -- the WEB conditional-compilation idiom — and Pascal comments don't nest).
        cleanAux fuel (depth + 1) rest (if depth == 0 then Tok.lit '{' :: acc else acc)
      else if e == '}' then
        cleanAux fuel (depth - 1) rest (if depth == 1 then Tok.lit '}' :: acc else acc)
      else if e == '&' then
        -- WEB `@&` is the JOIN operator — explicitly no separator. Drop silently.
        cleanAux fuel depth rest acc
      else if e == '$' then
        -- WEB `@$` is the pool-checksum placeholder; real `tangle` replaces it
        -- with the 9-digit decimal pool checksum. We don't compute that
        -- checksum (it depends on the full pool contents), so emit `0` so the
        -- surrounding Pascal expression (e.g. `if a<>@$ then …`) parses.
        cleanAux fuel depth rest (Tok.lit '0' :: sepIfAlnum acc)
      else
        -- Other stray `@X` (`@!`, `@+`, `@/`, `@|`, `@#`, `@;`, `@\`, …) are
        -- WEAVE-only formatting hints. At tangle time they vanish, but if they
        -- sit between two alphanumeric tokens they MUST act as whitespace so
        -- the consumer's lexer doesn't fuse them: `record@!mode_field` must
        -- become `record mode_field`, not `recordmode_field`.
        cleanAux fuel depth rest (sepIfAlnum acc)
  | fuel + 1, depth, Tok.lit '{' :: rest, acc =>
      -- At depth > 0 (inside an `@{…@}` block) drop literal `{`/`}` from inner
      -- Pascal comments — otherwise they'd close the outer block's brace early
      -- and leave a stray `}` behind (Pascal comments don't nest).
      if depth > 0 then cleanAux fuel depth rest acc
      else cleanAux fuel depth rest (Tok.lit '{' :: acc)
  | fuel + 1, depth, Tok.lit '}' :: rest, acc =>
      if depth > 0 then cleanAux fuel depth rest acc
      else cleanAux fuel depth rest (Tok.lit '}' :: acc)
  | fuel + 1, depth, t :: rest, acc => cleanAux fuel depth rest (t :: acc)

/-- Handle WEB in-code control codes in an (expanded) token stream. -/
def cleanControlCodes (ts : List Tok) : List Tok := cleanAux (ts.length + 1) 0 ts []

/-- Strip Pascal `{…}` comments depth-aware. Pascal-H comments don't nest, but
WEB comments contain TeX with arbitrary `{`/`}` (e.g.
`{current depth of $\.{@@\{}\ldots\.{@@\}}$ nesting}`) — letting them leak
through breaks Pascal lexing. Since comments don't affect parsing, strip them
entirely (tracking brace depth so nested TeX `{}` are consumed too). -/
private def skipStrIn (q : Char) : Nat → List Tok → List Tok → List Tok × List Tok
  | 0, ts, acc => (acc.reverse, ts)
  | _ + 1, [], acc => (acc.reverse, [])
  | fuel + 1, Tok.lit c :: Tok.lit c' :: rest, acc =>
      if c == q && c' == q then skipStrIn q fuel rest (Tok.lit q :: Tok.lit q :: acc)
      else if c == q then ((Tok.lit q :: acc).reverse, Tok.lit c' :: rest)
      else skipStrIn q fuel (Tok.lit c' :: rest) (Tok.lit c :: acc)
  -- Single lit token: close if it's the quote, otherwise consume & continue
  -- (mirrors the macro-layer skipPasStr fix — premature return here would
  -- silently drop in-string tokens like `error` from a stmt's tail).
  | fuel + 1, Tok.lit c :: rest, acc =>
      if c == q then ((Tok.lit q :: acc).reverse, rest)
      else skipStrIn q fuel rest (Tok.lit c :: acc)
  | fuel + 1, t :: rest, acc => skipStrIn q fuel rest (t :: acc)

def stripCommentsAux : Nat → Nat → List Tok → List Tok → List Tok
  | 0, _, ts, acc => acc.reverse ++ ts
  | _ + 1, _, [], acc => acc.reverse
  | fuel + 1, 0, Tok.lit '"' :: rest, acc =>
      -- Pascal-WEB double-quoted string: pass through verbatim so a `{` inside
      -- (e.g. `"{"` as a 1-char string) doesn't open a Pascal comment.
      let (body, after) := skipStrIn '"' (rest.length + 1) rest []
      stripCommentsAux fuel 0 after (body.reverse ++ Tok.lit '"' :: acc)
  | fuel + 1, 0, Tok.lit '\'' :: rest, acc =>
      -- Same for Pascal single-quoted strings: `xchr[123]:='{';` is a
      -- char literal containing `{`, NOT a comment opener. Without this skip,
      -- `'{'`'s `{` puts stripCommentsAux into depth=1 and consumes ~6 K
      -- bytes of real code until the next `}` (the close of a real comment
      -- much later) rebalances. The prose-`'` worry the original code had
      -- doesn't apply here: TeX prose lives inside `{…}`, and by the time
      -- we're at depth 0 the macro layer's `takeComment` has already eaten
      -- the comment body. At depth 0 a `'` is always a Pascal string opener.
      let (body, after) := skipStrIn '\'' (rest.length + 1) rest []
      stripCommentsAux fuel 0 after (body.reverse ++ Tok.lit '\'' :: acc)
  | fuel + 1, 0, Tok.lit '{' :: rest, acc =>
      stripCommentsAux fuel 1 rest acc
  | fuel + 1, depth, Tok.lit '{' :: rest, acc =>
      stripCommentsAux fuel (depth + 1) rest acc
  -- Inside a comment (depth > 0), a `\X` (TeX escape) shields the next char.
  -- WEB prose uses `\.\}` to print a literal `}` in the TeX rendering — that
  -- `}` must NOT close the Pascal comment. At depth 0 we MUST keep both `\`
  -- and the next char verbatim (Pascal source code uses backslash; dropping
  -- the next char silently erases tokens like `error`).
  | fuel + 1, depth, Tok.lit '\\' :: t :: rest, acc =>
      if depth > 0 then stripCommentsAux fuel depth rest acc
      else stripCommentsAux fuel depth rest (t :: Tok.lit '\\' :: acc)
  | fuel + 1, 1, Tok.lit '}' :: rest, acc =>
      stripCommentsAux fuel 0 rest acc
  | fuel + 1, depth, Tok.lit '}' :: rest, acc =>
      stripCommentsAux fuel (depth - 1) rest acc
  | fuel + 1, depth, t :: rest, acc =>
      if depth > 0 then stripCommentsAux fuel depth rest acc
      else stripCommentsAux fuel depth rest (t :: acc)

def stripComments (ts : List Tok) : List Tok := stripCommentsAux (ts.length + 1) 0 ts []

end Literate
