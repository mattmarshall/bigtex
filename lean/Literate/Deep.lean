/-
Deep parse — composing the section split (phase 1) with the section-body
decomposition (phase 2) into the full structure `tangle` consumes: limbo +
sections, each section decomposed into TeX / definitions / code parts.

The payoff is that the per-phase round-trip theorems *compose*: `flattenDeep ∘
parseDeep = id` falls out of `flatten_parse` and `flattenBody_parseBody` with no
new induction.
-/
import Literate.Section
import Literate.Parts

namespace Literate

/-- A section with its body decomposed into parts. -/
structure SectionD where
  start : Char
  body : Body
  deriving DecidableEq, Repr, Inhabited

/-- A fully decomposed file. -/
structure FileD where
  limbo : List Tok
  sections : List SectionD
  deriving DecidableEq, Repr

def parseSectionD (s : Section) : SectionD := { start := s.start, body := parseBody s.body }

def flattenSectionD (s : SectionD) : Section := { start := s.start, body := flattenBody s.body }

def parseDeep (ts : List Tok) : FileD :=
  let f := parse ts
  { limbo := f.limbo, sections := f.sections.map parseSectionD }

def flattenDeep (fd : FileD) : List Tok :=
  fd.limbo ++ flattenSections (fd.sections.map flattenSectionD)

/-- One section round-trips through decomposition. -/
theorem flattenSectionD_parseSectionD (s : Section) :
    flattenSectionD (parseSectionD s) = s := by
  cases s
  simp [flattenSectionD, parseSectionD, flattenBody_parseBody]

/-- Composed round-trip: the two phases together lose no information. -/
theorem flattenDeep_parseDeep (ts : List Tok) : flattenDeep (parseDeep ts) = ts := by
  have hcomp : flattenSectionD ∘ parseSectionD = id := by
    funext s; simpa [Function.comp] using flattenSectionD_parseSectionD s
  simp only [flattenDeep, parseDeep, List.map_map, hcomp, List.map_id]
  show flatten (parse ts) = ts
  exact flatten_parse ts

/-- Whole-string deep round-trip. -/
theorem print_flattenDeep_parseDeep_lex (s : String) :
    print (flattenDeep (parseDeep (lex s))) = s := by
  rw [flattenDeep_parseDeep, print_lex]

end Literate
