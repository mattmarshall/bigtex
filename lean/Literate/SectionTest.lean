/-
Tests for `Literate.Section`. The round-trip is a theorem (`Literate.flatten_parse`,
`Literate.print_flatten_parse_lex`); these `example`s pin down the concrete split
of a small multi-section fragment.
-/
import Literate.Section

open Literate

/-- Limbo, a minor section (`@ `), then a starred section (`@*`). `@c`/`@d`
inside bodies are *not* section begins. -/
private def frag : String := "Limbo.\n@ Intro.\n@c\nx\n@*Title.\n@d Y 1\n"

-- Two sections are found.
example : (parse (lex frag)).sections.length = 2 := by native_decide

-- Their begin characters: a space (minor) then `*` (starred).
example : (parse (lex frag)).sections.map (·.start) = [' ', '*'] := by native_decide

-- Starred flags follow.
example : (parse (lex frag)).sections.map (·.starred) = [false, true] := by native_decide

-- Limbo is exactly the pre-first-section text.
example : (parse (lex frag)).limbo = lex "Limbo.\n" := by native_decide

-- Whole-string round-trip on the fragment (instance of the theorem).
example : print (flatten (parse (lex frag))) = frag := by native_decide

-- The general theorems, applied.
example (s : String) : flatten (parse (lex s)) = lex s := flatten_parse (lex s)
example (s : String) : print (flatten (parse (lex s))) = s := print_flatten_parse_lex s
