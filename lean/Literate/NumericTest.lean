/-
Tests for `Literate.Numeric`: WEB numeric-macro constant folding — decimal,
octal `@'`, arithmetic, fixpoint over chained references, and passthrough of
non-numeric / parametric macros. Shapes mirror real `tangle.web` macros.
-/
import Literate.Program

open Literate

private def md (s : String) : Option Macro := parseDef (lex s)
private def fold (defs : List String) : List Macro := foldNumericMacros (defs.filterMap md)
private def bodyOf (ms : List Macro) (nm : String) : Option String :=
  (ms.find? (fun m => m.name == nm.toList)).map (fun m => print m.body)

-- ── literals ───────────────────────────────────────────────────────
-- Plain decimal is unchanged.
example : bodyOf (fold ["exit=10"]) "exit" = some "10" := by native_decide
-- WEB octal `@'11` folds to decimal 9; `@'210` to 136.
example : bodyOf (fold ["tab_mark=@'11"]) "tab_mark" = some "9" := by native_decide
example : bodyOf (fold ["new_module=@'210"]) "new_module" = some "136" := by native_decide

-- ── arithmetic ─────────────────────────────────────────────────────
example : bodyOf (fold ["c=2*3+1"]) "c" = some "7" := by native_decide
example : bodyOf (fold ["d=17 div 5"]) "d" = some "3" := by native_decide
example : bodyOf (fold ["e=17 mod 5"]) "e" = some "2" := by native_decide
example : bodyOf (fold ["f=-(2+3)"]) "f" = some "-5" := by native_decide
example : bodyOf (fold ["g=2*(3+4)"]) "g" = some "14" := by native_decide

-- ── references + fixpoint ──────────────────────────────────────────
-- `b` references `a`; folds to 8.
example : bodyOf (fold ["a=5", "b=a+3"]) "b" = some "8" := by native_decide
-- Forward reference (b defined before a) is resolved by the fixed point.
example : bodyOf (fold ["b=a+3", "a=5"]) "b" = some "8" := by native_decide
-- A chain a → b → c folds fully.
example : bodyOf (fold ["a=5", "b=a+3", "c=b*2"]) "c" = some "16" := by native_decide

-- ── passthrough ────────────────────────────────────────────────────
-- A string macro is not numeric → body untouched.
example : bodyOf (fold ["banner=='hi'"]) "banner" = some "'hi'" := by native_decide
-- A parametric macro is never folded.
example : bodyOf (fold ["incr(#)==#+1"]) "incr" = some "#+1" := by native_decide

-- ── pipeline: a folded numeric macro used in code ──────────────────
-- `n` folds to 5, so the use expands to `5` (not the expression `2+3`).
example : tangleFaithful 1000 "@ @d n=2+3\n@p a:=n;" = " a:=5;" := by native_decide
