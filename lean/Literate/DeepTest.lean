/-
Tests for `Literate.Deep`: the composed limbo + sections + parts structure and its
round-trip (`Literate.print_flattenDeep_parseDeep_lex`).
-/
import Literate.Deep

open Literate

-- Limbo, a minor section with a `@d` def + `@c` code, then a starred section.
private def doc : String := "Lim.\n@ S1.\n@d K 1\n@c\nx\n@*S2.\n@c\ny\n"

example : (parseDeep (lex doc)).sections.length = 2 := by native_decide

example : (parseDeep (lex doc)).sections.map (·.start) = [' ', '*'] := by native_decide

-- First section decomposes into a `@d` def part and a `@c` code part.
example :
    ((parseDeep (lex doc)).sections.head!.body.parts.map (·.intro)) = ['d', 'c'] := by
  native_decide

-- Whole-document deep round-trip (instance of the theorem).
example : print (flattenDeep (parseDeep (lex doc))) = doc := by native_decide

example (s : String) : print (flattenDeep (parseDeep (lex s))) = s :=
  print_flattenDeep_parseDeep_lex s
