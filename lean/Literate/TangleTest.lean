/-
Tests for `Literate.Tangle`: the module-expansion semantics.
-/
import Literate.Tangle

open Literate

private def toks (s : String) : List Node := (lex s).map Node.tok
private def ref (s : String) : Node := Node.modname '<' (lex s) false

-- Reference-free: tangle is the identity on the code (instance of the theorem).
example : emit [] 100 (toks "int a;") = "int a;" := by native_decide

-- Single reference: `@<Foo@>` is replaced by Foo's text.
private def env1 : Env := [(lex "Foo", toks "x()")]
example : emit env1 100 (toks "a " ++ [ref "Foo"] ++ toks " b") = "a x() b" := by
  native_decide

-- Nested reference: Foo references Bar, which holds the leaf text.
private def env2 : Env := [(lex "Foo", [ref "Bar"]), (lex "Bar", toks "Z")]
example : emit env2 100 [ref "Foo"] = "Z" := by native_decide

-- Same-name concatenation: two `@<M@>=` sections join in order.
private def env3 : Env := [(lex "M", toks "1;"), (lex "M", toks "2;")]
example : emit env3 100 [ref "M"] = "1;2;" := by native_decide

-- Abbreviation matching: a `@<Foo...@>` reference resolves to the full
-- `@<Foo bar@>=` definition (CWEB prefix semantics).
private def envAbbr : Env := [(lex "Foo bar", toks "BODY")]
example : emit envAbbr 100 [ref "Foo..."] = "BODY" := by native_decide

-- A realistic shape: a root that splices a named helper into a function body.
private def envP : Env := [(lex "init", toks "n=0;")]
example :
    emit envP 100 (toks "void f(){" ++ [ref "init"] ++ toks "}") = "void f(){n=0;}" := by
  native_decide
