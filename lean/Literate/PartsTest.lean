/-
Tests for `Literate.Parts`. Round-trip is the theorem `Literate.flattenBody_parseBody`;
these pin down the concrete decomposition of a section body.
-/
import Literate.Parts

open Literate

-- A section body: TeX commentary, two `@d` definitions, then a `@c` code part.
private def secBody : String := " Intro text.\n@d MAX 100\n@d MIN 0\n@c\nint a;\n"

example : (parseBody (lex secBody)).parts.length = 3 := by native_decide

example : (parseBody (lex secBody)).parts.map (·.intro) = ['d', 'd', 'c'] := by native_decide

example : (parseBody (lex secBody)).tex = lex " Intro text.\n" := by native_decide

-- Round-trip on the body (instance of the theorem).
example : flattenBody (parseBody (lex secBody)) = lex secBody := by native_decide

example (ts : List Tok) : flattenBody (parseBody ts) = ts := flattenBody_parseBody ts
