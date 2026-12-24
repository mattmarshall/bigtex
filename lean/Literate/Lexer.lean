/-
The lexical layer of the WEB/CWEB literate language — phase 0 of a
Lean-authoritative `tangle`.

A literate source is, at the lowest level, ordinary characters interspersed
with `@`-control codes (`@*`, `@ `, `@c`, `@d`, `@<`, `@>`, `@@`, ...). This
module models exactly that split and nothing more, with a `print` that is a
left inverse of `lex` — so the lexer loses no information (the round-trip
theorem below). Higher phases (sections, module references, the tangle
output ordering) build on this token stream.

Reference: CWEB's `common.w` scanning loop; validated against the C `ctangle`
(@cweb) downstream.
-/

namespace Literate

/-- A lexical token: either an ordinary character, or an `@`-escape carrying
the control character that followed `@`. `@@` (a literal at-sign) is the
`esc '@'` token. -/
inductive Tok where
  | lit : Char → Tok
  | esc : Char → Tok
  deriving DecidableEq, Repr, Inhabited, BEq

namespace Tok

/-- Tail-recursive lexer (accumulator reversed). The compiler uses this for
`lexList`, so lexing is stack-safe on whole-file inputs. -/
def lexAcc : List Char → List Tok → List Tok
  | [], acc => acc.reverse
  | '@' :: c :: rest, acc => lexAcc rest (.esc c :: acc)
  | ['@'], acc => (.lit '@' :: acc).reverse
  | c :: rest, acc => lexAcc rest (.lit c :: acc)

/-- One-argument wrapper used as `lexList`'s compiled implementation. -/
def lexListTR (cs : List Char) : List Tok := lexAcc cs []

/-- Lex a character list into tokens. `@` consumes the next character as an
escape; a lone trailing `@` (degenerate, not valid CWEB) lexes as a literal so
the function stays total and round-trips. (Logical spec; compiled via the
tail-recursive `lexListTR`.) -/
@[implemented_by lexListTR]
def lexList : List Char → List Tok
  | [] => []
  | '@' :: c :: rest => .esc c :: lexList rest
  | '@' :: [] => [.lit '@']
  | c :: rest => .lit c :: lexList rest

/-- Tail-recursive printer (accumulator reversed); compiles `printList`. -/
def printAcc : List Tok → List Char → List Char
  | [], acc => acc.reverse
  | .lit c :: ts, acc => printAcc ts (c :: acc)
  | .esc c :: ts, acc => printAcc ts (c :: '@' :: acc)

def printListTR (ts : List Tok) : List Char := printAcc ts []

/-- Render tokens back to characters: the left inverse of `lexList`. (Logical
spec; compiled via the tail-recursive `printListTR`.) -/
@[implemented_by printListTR]
def printList : List Tok → List Char
  | [] => []
  | .lit c :: ts => c :: printList ts
  | .esc c :: ts => '@' :: c :: printList ts

/-- The round-trip law: lexing then printing recovers the input verbatim. -/
theorem printList_lexList (cs : List Char) : printList (lexList cs) = cs := by
  induction cs using lexList.induct <;> simp_all [lexList, printList]

/-- The tail-recursive lexer agrees with the spec (so the compiled `lexList` is
correct). -/
theorem lexAcc_eq (cs : List Char) (acc : List Tok) :
    lexAcc cs acc = acc.reverse ++ lexList cs := by
  induction cs using lexList.induct generalizing acc <;>
    simp_all [lexAcc, lexList, List.reverse_cons]

theorem lexListTR_eq (cs : List Char) : lexListTR cs = lexList cs := by
  simp [lexListTR, lexAcc_eq]

/-- The tail-recursive printer agrees with the spec. -/
theorem printAcc_eq (ts : List Tok) (acc : List Char) :
    printAcc ts acc = acc.reverse ++ printList ts := by
  induction ts using printList.induct generalizing acc <;>
    simp_all [printAcc, printList, List.reverse_cons]

theorem printListTR_eq (ts : List Tok) : printListTR ts = printList ts := by
  simp [printListTR, printAcc_eq]

end Tok

/-- Lex a `String`. -/
def lex (s : String) : List Tok := Tok.lexList s.toList

/-- Print tokens to a `String`. -/
def print (ts : List Tok) : String := String.ofList (Tok.printList ts)

/-- String-level round-trip: `print ∘ lex = id`. -/
theorem print_lex (s : String) : print (lex s) = s := by
  simp only [print, lex, Tok.printList_lexList, String.ofList_toList]

end Literate
