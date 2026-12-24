/-
Tests for `Literate.Program`: tangling a real `.w` source string end-to-end
(lex → sections → module scan → expand).
-/
import Literate.Program

open Literate

-- A small CWEB program: an unnamed `@c` root that references a named section
-- `@<Body@>`, defined later by `@<Body@>=`.
private def doc : String :=
  "@ Root.\n@c\nint main(){@<Body@>}\n@ The body.\n@<Body@>=\nreturn 0;\n"

-- The reference is spliced in: `@<Body@>` becomes `return 0;`.
example : tangleString 100 doc = "\nint main(){\nreturn 0;\n}\n" := by native_decide

-- No named modules: tangle is just the unnamed code (commentary dropped).
private def doc2 : String := "@ Only code.\n@c\nint x = 1;\n"
example : tangleString 100 doc2 = "\nint x = 1;\n" := by native_decide

-- Two unnamed code sections concatenate into the root in source order.
private def doc3 : String := "@ One.\n@c\nA;\n@ Two.\n@c\nB;\n"
example : tangleString 100 doc3 = "\nA;\n\nB;\n" := by native_decide

-- A named module defined across two sections concatenates (CWEB semantics).
private def doc4 : String :=
  "@ Root.\n@c\n@<Decls@>\n@ first.\n@<Decls@>=\nint a;\n@ second.\n@<Decls@>=\nint b;\n"
example : tangleString 100 doc4 = "\n\nint a;\n\nint b;\n\n" := by native_decide

-- `@d`/`@f` definitions are extracted (two macros here), with their bodies.
private def docD : String := "@ S.\n@d MAX 100\n@d MIN 0\n@c\nint a[MAX];\n"
example : (extractDefs (lex docD)).length = 2 := by native_decide
example :
    (extractDefs (lex docD)).map (fun d => print (flattenNodes d)) = [" MAX 100\n", " MIN 0\n"] := by
  native_decide

-- Definitions don't disturb the tangled root (still just the @c code).
example : tangleString 100 docD = "\nint a[MAX];\n" := by native_decide

-- The typed output model: two `define`s then the program `code`.
example :
    tangleItems 100 docD =
      [OutItem.define (lex " MAX 100\n"), OutItem.define (lex " MIN 0\n"),
       OutItem.code (lex "\nint a[MAX];\n")] := by
  native_decide

-- Rendering the typed items gives the #define-prefixed program text.
example :
    tangleProgram 100 docD = "#define MAX 100\n#define MIN 0\n\nint a[MAX];\n" := by
  native_decide
