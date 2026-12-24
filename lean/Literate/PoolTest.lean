/-
Tests for `Literate.Pool` (WEB string-pool interning) and the `tangleWithPool`
pipeline. Numbering: single char → its code; length-≠-1 → 256+ in first-
appearance order, interned; single-quoted strings untouched.
-/
import Literate.Program

open Literate

private def code (s : String) : String := print (poolStrings (lex s)).1
private def pool (s : String) : List (Nat × List Char) := (poolStrings (lex s)).2

-- ── numbering ──────────────────────────────────────────────────────
-- One-character string → its character code; nothing pooled.
example : code "\"A\"" = "65" := by native_decide
example : pool "\"A\"" = [] := by native_decide
-- Multi-character string → 256, pooled.
example : code "\"abc\"" = "256" := by native_decide
example : pool "\"abc\"" = [(256, "abc".toList)] := by native_decide
-- Empty string is length ≠ 1 → pooled at 256.
example : code "\"\"" = "256" := by native_decide
example : pool "\"\"" = [(256, [])] := by native_decide

-- ── interning + ordering ───────────────────────────────────────────
-- Identical strings share a number; only one pool entry.
example : code "\"ab\" \"ab\"" = "256 256" := by native_decide
example : pool "\"ab\" \"ab\"" = [(256, "ab".toList)] := by native_decide
-- Distinct strings get consecutive numbers in first-appearance order.
example : code "\"ab\" \"cd\"" = "256 257" := by native_decide
example : pool "\"ab\" \"cd\"" = [(256, "ab".toList), (257, "cd".toList)] := by native_decide

-- ── escaping + passthrough ─────────────────────────────────────────
-- A doubled "" inside a string is one literal " (body `a"b`, length 3).
example : pool "\"a\"\"b\"" = [(256, "a\"b".toList)] := by native_decide
-- A one-char string is still just its code even with a fancy char.
example : code "\"=\"" = "61" := by native_decide
-- Single-quoted Pascal strings are NOT pooled.
example : code "'foo'" = "'foo'" := by native_decide
example : pool "'foo'" = [] := by native_decide
-- In context: the constant is replaced in place.
example : code "x:=\"hi\";" = "x:=256;" := by native_decide

-- ── tangleWithPool pipeline ────────────────────────────────────────
-- A `@p` code part with a string constant: code gets the number, pool the text.
example :
    tangleWithPool 1000 "@ @p s:=\"msg\";" = (" s:=256;", "256:msg") := by native_decide
