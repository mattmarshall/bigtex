/-
Tests for `Literate.Macro` (WEB `@d` parsing + use-site expansion) and the
`tangleFaithful` pipeline. Macros mirror real shapes from Knuth's `tangle.web`
(`exit=10`, `banner=='…'`, `incr(#) == #:=#+1`, …).
-/
import Literate.Program

open Literate

private def md (s : String) : Option Macro := parseDef (lex s)

-- ── parseDef ───────────────────────────────────────────────────────
-- Numeric macro, single `=`, no spaces.
example : md "exit=10" = some { name := "exit".toList, params := false, body := lex "10" } := by
  native_decide
-- General macro `==`, leading/trailing whitespace trimmed.
example : md " banner=='This is TANGLE' " =
    some { name := "banner".toList, params := false, body := lex "'This is TANGLE'" } := by
  native_decide
-- `=` with spaces and a trailing `{comment}` (stripped).
example : md "end_of_TANGLE = 9999 {wrap it up}" =
    some { name := "end_of_TANGLE".toList, params := false, body := lex "9999" } := by
  native_decide
-- Parametric macro: `(#)` flagged, body keeps the `#` placeholders.
example : md "incr(#) == #:=#+1 {increase a variable by unity}" =
    some { name := "incr".toList, params := true, body := lex "#:=#+1" } := by
  native_decide
-- No `=` ⇒ not a definition.
example : md "justtext" = none := by native_decide

-- ── expandMacros: use-site substitution ────────────────────────────
private def ms : List Macro := ["incr(#) == #:=#+1", "exit=10"].filterMap md

-- Parametric use: the argument replaces every `#`.
example : print (expandMacros ms 100 (lex "incr(k);")) = "k:=k+1;" := by native_decide
-- Non-parametric (numeric) use.
example : print (expandMacros ms 100 (lex "goto exit;")) = "goto 10;" := by native_decide
-- A longer identifier that merely *contains* a macro name is not a use.
example : print (expandMacros ms 100 (lex "exits;")) = "exits;" := by native_decide
-- A parametric macro used without `(…)` is left verbatim.
example : print (expandMacros ms 100 (lex "incr")) = "incr" := by native_decide

-- Nested/iterated expansion: `b`'s body uses `a`, which expands again.
private def msNest : List Macro := ["a == 5", "b == a+1"].filterMap md
example : print (expandMacros msNest 100 (lex "x:=b;")) = "x:=5+1;" := by native_decide

-- ── tangleFaithful pipeline ────────────────────────────────────────
-- A whole section: a parametric `@d` plus a `@p` code part that uses it.
example :
    tangleFaithful 1000 "@ @d sq(#)==#*#\n@p a:=sq(b);" = " a:=b*b;" := by native_decide

-- Module reference AND macro expansion compose: the `@p` code splices the
-- `@<B@>=` definition, whose macro use `inc(y)` is then expanded to `y+1`.
example :
    tangleFaithful 1000 "@ @d inc(#)==#+1\n@p@<B@>@ @<B@>=x:=inc(y);" =
      "x:=y+1;" := by native_decide
