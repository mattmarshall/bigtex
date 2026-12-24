/-
Tests for `Literate.Modules`: recognizing module references vs definitions,
and the scan round-trip (`Literate.print_flattenNodes_scanAll_lex`).
-/
import Literate.Modules

open Literate

-- A named code-part definition `@<Foo@>=`, then code containing a reference
-- `@<Bar@>`.
private def code : String := "@<Foo@>=\nf(@<Bar@>);\n"

-- Two module nodes are recognized.
example :
    ((scanAll (lex code)).filter (fun n => n.isRef || n.isDef)).length = 2 := by
  native_decide

-- The first is a definition (`@<Foo@>=`), the second a reference (`@<Bar@>`).
example : ((scanAll (lex code)).filter Node.isDef).length = 1 := by native_decide
example : ((scanAll (lex code)).filter Node.isRef).length = 1 := by native_decide

-- The definition's name is `Foo`.
example :
    ((scanAll (lex code)).filterMap Node.name?).head? = some (lex "Foo") := by
  native_decide

-- Round-trip on the fragment (instance of the theorem).
example : print (flattenNodes (scanAll (lex code))) = code := by native_decide

example (s : String) : print (flattenNodes (scanAll (lex s))) = s :=
  print_flattenNodes_scanAll_lex s
