/-
WEB string pool — the other half of tangle-faithfulness (alongside `@d` macros).

In WEB, a double-quoted `"…"` constant is not emitted literally: tangle replaces
it with a *number* and collects the strings into a pool (the `.pool` file the
Pascal program reads at run time). The numbering, per `tangle.web`:

  * a one-character string `"x"` becomes that character's code (0–255);
  * every other string (empty, or length ≥ 2) gets a number ≥ 256, assigned in
    order of first appearance and shared by identical strings (interned);
  * only the length-≠-1 strings go into the pool file.

Inside a `"…"`, a doubled `""` denotes one literal `"`. Single-quoted Pascal
strings (`'…'`) are ordinary literals and pass through untouched — only `"…"`
is pooled.

This is a lexical post-pass over the (already module- and macro-expanded) token
stream. Divergence from real WEB to note: WEB recognises strings during its
single scan, so macros are *not* expanded inside string constants; here pooling
runs after macro expansion, so a `"…"` whose text happens to match a macro name
would have been (wrongly) expanded first — rare in practice. Byte-exact `.pool`
formatting (length-prefixed lines + checksum) is also out of scope; `renderPool`
is a readable model.
-/
import Literate.Lexer

namespace Literate

/-- Interning state for the string pool: the next number to hand out (starts at
256), the seen strings (for dedup), and the pool entries in reverse order. -/
structure PoolState where
  next : Nat
  seen : List (List Char × Nat)
  poolRev : List (Nat × List Char)
  deriving Inhabited

/-- Assign a number to a string: its char code if length 1, else a shared
pool number ≥ 256 (interned, first-appearance order). -/
def internStr (s : List Char) (st : PoolState) : Nat × PoolState :=
  match s with
  | [c] => (c.toNat, st)
  | _ =>
      match st.seen.find? (fun e => e.1 == s) with
      | some e => (e.2, st)
      | none =>
          (st.next,
           { next := st.next + 1,
             seen := (s, st.next) :: st.seen,
             poolRev := (st.next, s) :: st.poolRev })

/-- Read a string body after the opening `"`, treating `""` as one literal `"`.
Returns the body chars + the tokens after the closing `"`. `none` if the string
is unterminated or contains an `@`-escape (left for verbatim passthrough). -/
def readStringBody : Nat → List Tok → List Char → Option (List Char × List Tok)
  | 0, _, _ => none
  | _ + 1, [], _ => none
  | fuel + 1, Tok.lit '"' :: rest, acc =>
      match rest with
      | Tok.lit '"' :: rest' => readStringBody fuel rest' ('"' :: acc)
      | _ => some (acc.reverse, rest)
  | fuel + 1, Tok.lit c :: rest, acc => readStringBody fuel rest (c :: acc)
  | _ + 1, Tok.esc _ :: _, _ => none

private def litsRev (cs : List Char) : List Tok := cs.reverse.map Tok.lit

/-- Skip a Pascal single-quoted string (the opening `'` is consumed already).
A doubled `''` is an in-string escape (one literal `'`) and stays in the body;
a lone `'` closes. Returns the body chars (including the closing `'`) +
remaining tokens. Pool processing must skip these verbatim so a `"` *inside*
a Pascal string doesn't open a pool constant. -/
def skipPascalStr : Nat → List Tok → List Char → List Char × List Tok
  | 0, ts, acc => (acc.reverse, ts)
  | _ + 1, [], acc => (acc.reverse, [])
  | fuel + 1, Tok.lit '\'' :: Tok.lit '\'' :: rest, acc =>
      skipPascalStr fuel rest ('\'' :: '\'' :: acc)
  | _ + 1, Tok.lit '\'' :: rest, acc => (('\'' :: acc).reverse, rest)
  | fuel + 1, Tok.lit c :: rest, acc => skipPascalStr fuel rest (c :: acc)
  | fuel + 1, Tok.esc c :: rest, acc =>
      -- `@`-escapes inside a Pascal string are exotic; pass through as the
      -- literal `@c` so the printer round-trips.
      skipPascalStr fuel rest (c :: '@' :: acc)

/-- Core pooling loop. `acc` is reversed output; `st` threads the interning
state. Each `"…"` is replaced by the decimal digits of its pool number.
Pascal single-quoted strings `'…'` are passed through verbatim — a stray `"`
inside one must not open a pool constant. -/
def poolAux : Nat → List Tok → PoolState → List Tok → List Tok × PoolState
  | 0, ts, st, acc => (acc.reverse ++ ts, st)
  | _ + 1, [], st, acc => (acc.reverse, st)
  | fuel + 1, Tok.lit '\'' :: rest, st, acc =>
      let (body, rest') := skipPascalStr (rest.length + 1) rest []
      poolAux fuel rest' st (litsRev body ++ Tok.lit '\'' :: acc)
  | fuel + 1, Tok.lit '"' :: rest, st, acc =>
      match readStringBody (rest.length + 1) rest [] with
      | some (body, rest') =>
          let (n, st') := internStr body st
          poolAux fuel rest' st' (litsRev (toString n).toList ++ acc)
      | none => poolAux fuel rest st (Tok.lit '"' :: acc)
  | fuel + 1, t :: rest, st, acc => poolAux fuel rest st (t :: acc)

/-- Replace every `"…"` constant with its pool number; return the rewritten
tokens and the pool (length-≠-1 strings, numbered ≥ 256, in order). -/
def poolStrings (ts : List Tok) : List Tok × List (Nat × List Char) :=
  let (out, st) := poolAux (ts.length + 1) ts { next := 256, seen := [], poolRev := [] } []
  (out, st.poolRev.reverse)

/-- Render the string pool — a readable model of the `.pool` file (one
`number:string` per line), not the byte-exact WEB format. -/
def renderPool (pool : List (Nat × List Char)) : String :=
  String.intercalate "\n" (pool.map (fun e => toString e.1 ++ ":" ++ String.ofList e.2))

end Literate
