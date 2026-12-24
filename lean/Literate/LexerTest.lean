/-
Tests for `Literate.Lexer`. The general round-trip is already a theorem
(`Literate.print_lex`); these `example`s pin down the concrete `@`-splitting
behaviour on representative CWEB fragments.
-/
import Literate.Lexer

open Literate Literate.Tok

-- `@@` is the literal at-sign: a single escape token.
example : lex "@@" = [Tok.esc '@'] := by native_decide

-- A code-part marker `@c` and a section marker `@ ` lex as escapes.
example : lex "@c" = [Tok.esc 'c'] := by native_decide
example : lex "a@ b" = [Tok.lit 'a', Tok.esc ' ', Tok.lit 'b'] := by native_decide

-- Module-name brackets `@<` ... `@>` are two escapes around literal text.
example :
    lex "@<Foo@>" =
      [Tok.esc '<', Tok.lit 'F', Tok.lit 'o', Tok.lit 'o', Tok.esc '>'] := by
  native_decide

-- Round-trip holds on a multi-construct fragment (instance of `print_lex`).
example :
    print (lex "@*\\Title.\n@ Body.\n@c\nint i;@@j\n") =
      "@*\\Title.\n@ Body.\n@c\nint i;@@j\n" := by
  native_decide

-- The theorem itself, applied.
example (s : String) : print (lex s) = s := print_lex s
