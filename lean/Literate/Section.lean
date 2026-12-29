/-
Section structure of a WEB/CWEB source — phase 1, on top of `Literate.Lexer`.

A literate file is *limbo* (text before the first section) followed by a list
of *sections*, each opened by `@` + whitespace (a minor section) or `@*` (a
starred/major section). Per CWEB's `ctangle.w`:

    @d new_section …  /* control code for `@ ` and `@*' */
    ccode[' ']=ccode['\t']=ccode['\n']=ccode['\v']=ccode['\r']=ccode['\f']
      =ccode['*']=new_section;

so the section-begin escape character is one of space/tab/nl/vt/cr/ff or `*`.

This phase only *splits* the token stream into limbo + sections; it does not
yet decompose a section into its TeX / definition / code parts (next phase).
`flatten` is the exact inverse of `parse` — the round-trip theorem below — so
no information is lost.
-/
import Literate.Lexer

namespace Literate

/-- Is `c` a section-begin escape character (the char following `@`)? -/
def isStart (c : Char) : Bool :=
  c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '*' ||
    c.val == 0x0b || c.val == 0x0c

/-- One section: the begin-escape character (`*` for starred, else whitespace)
plus the token body up to the next section begin. -/
structure Section where
  start : Char
  body : List Tok
  deriving DecidableEq, Repr

/-- A parsed WEB file: limbo tokens + the section list. -/
structure File where
  limbo : List Tok
  sections : List Section
  deriving DecidableEq, Repr

/-- `@*` opens a starred (major) section; whitespace opens a minor one. -/
def Section.starred (s : Section) : Bool := s.start == '*'

/-- Tokens of one section: its begin-escape followed by the body. -/
def Section.toToks (s : Section) : List Tok := Tok.esc s.start :: s.body

/-- Flatten sections back to a token stream. -/
def flattenSections : List Section → List Tok
  | [] => []
  | s :: ss => s.toToks ++ flattenSections ss

/-- Flatten a parsed file back to its token stream. -/
def flatten (f : File) : List Tok := f.limbo ++ flattenSections f.sections

/-- Split a token stream into limbo + sections (see `parse` below).

The head token `h` precedes everything parsed from the tail `w`: if `h` is a
section begin it opens a new first section whose body is `w`'s former limbo;
otherwise `h` joins the limbo.

`parse` is a right fold of `parseStep`; the compiled `parseImpl` is a stack-safe
left fold over the reversed tokens. -/
def parseStep (h : Tok) (w : File) : File :=
  match h with
  | .esc c =>
      if isStart c then
        { limbo := [], sections := { start := c, body := w.limbo } :: w.sections }
      else
        { limbo := h :: w.limbo, sections := w.sections }
  | .lit _ =>
      { limbo := h :: w.limbo, sections := w.sections }

/-- Stack-safe implementation: a left fold over the reversed tokens (both
`reverse` and `foldl` are tail-recursive in core). Compiles `parse`. -/
def parseImpl (ts : List Tok) : File :=
  ts.reverse.foldl (fun w h => parseStep h w) { limbo := [], sections := [] }

@[implemented_by parseImpl]
def parse : List Tok → File
  | [] => { limbo := [], sections := [] }
  | h :: rest => parseStep h (parse rest)

/-- `parse` is a right fold of `parseStep`. -/
theorem parse_eq_foldr (ts : List Tok) :
    parse ts = ts.foldr parseStep { limbo := [], sections := [] } := by
  induction ts with
  | nil => rfl
  | cons h rest ih => simp [parse, ih]

/-- The stack-safe implementation agrees with the spec. -/
theorem parseImpl_eq (ts : List Tok) : parseImpl ts = parse ts := by
  rw [parseImpl, parse_eq_foldr, List.foldr_eq_foldl_reverse]

/-- Round-trip: splitting into sections then flattening recovers the tokens. -/
theorem flatten_parse (ts : List Tok) : flatten (parse ts) = ts := by
  induction ts with
  | nil => rfl
  | cons h rest ih =>
    cases h with
    | lit c => simpa [parse, parseStep, flatten, flattenSections] using congrArg (Tok.lit c :: ·) ih
    | esc c =>
      by_cases hc : isStart c
      · simp only [parse, parseStep, hc, ↓reduceIte, flatten, flattenSections, Section.toToks]
        simpa [flatten] using congrArg (Tok.esc c :: ·) ih
      · simp only [parse, parseStep, hc, flatten]
        simpa [flatten] using congrArg (Tok.esc c :: ·) ih

/-- Whole-string round-trip: parse the lexed tokens, flatten, print. -/
theorem print_flatten_parse_lex (s : String) :
    print (flatten (parse (lex s))) = s := by
  rw [flatten_parse, print_lex]

end Literate
