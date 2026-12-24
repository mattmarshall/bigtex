/-
Exercise the change-file algebra on genuine WEB source: Knuth's `tangle.web`
and the web2c `tangle.ch` (staged via `data`). Compiled + run by
`lean_main_test`; exits 0 iff every check passes.

This is the "real input" milestone for the `@x/@y/@z` engine — the path by
which `tex.web`+`tex.ch`+`pdftex.ch` compose into the pdfTeX source.

`lex`/`print`/`parse` are stack-safe (tail-recursive `@[implemented_by]`), so
the lexer round-trip and section split both run on the whole 130 KB file.
-/
import Literate.Program
import Literate.Change

open Literate

def main : IO UInt32 := do
  let web ← IO.FS.readFile "lean/testdata/tangle.web"
  let ch ← IO.FS.readFile "lean/testdata/tangle.ch"
  let applied := applyChangeFile web ch
  let nSections := (parse (lex web)).sections.length
  let chs := parseChanges ((toLines ch).length + 1) (toLines ch)
  let appliedLines := toLines applied
  -- Whole-file structure extraction (root code + named modules + @d defs).
  let (root, env, defs) := extract (lex web)
  -- Whole-file tangle: stack-safe `expand` runs to completion on the real file.
  -- (Output is incomplete until module-name abbreviation matching lands, but
  -- this confirms no stack overflow + substantial output.)
  let tangled := tangleString 20000000 web
  -- WEB-faithful tangle: module expansion + `@d` macro expansion.
  let macros := collectMacros (lex web)
  let folded := foldNumericMacros macros
  let bodyOf := fun nm => (folded.find? (fun m => m.name == nm)).map (fun m => print m.body)
  let faithful := tangleFaithful 20000000 web
  -- Fully-faithful: also pool the double-quoted string constants.
  let (pooledCode, poolText) := tangleWithPool 20000000 web

  let checks : List (String × Bool) :=
    [ -- Lexer round-trips on the whole 130 KB WEB source (stack-safe).
      ("lexer round-trip on tangle.web", print (lex web) == web),
      -- The section parser runs on the whole file and finds its sections.
      ("section count ≥ 150", decide (nSections ≥ 150)),
      -- Whole-file extraction finds the program root, the named modules
      -- (@<…@>=, grep ≈138) and the @d/@f definitions (grep ≈115).
      ("tangle: program root extracted (@p)", !root.isEmpty),
      ("tangle: ≥100 named modules extracted", decide (env.length ≥ 100)),
      ("tangle: ≥100 definitions extracted", decide (defs.length ≥ 100)),
      -- Whole-file expand runs (stack-safe); abbreviation matching resolves the
      -- `...` module references, so the output is substantial (≈56 KB).
      ("tangle: whole-file expand produces output", decide (tangled.length ≥ 40000)),
      -- WEB-faithful tangle: the `@d` macros parse (grep ≈115) and macro
      -- expansion runs on the whole file (stack-safe), producing output that
      -- differs from the module-only tangle — i.e. macros actually expanded.
      ("faithful: ≥100 @d macros parsed", decide (macros.length ≥ 100)),
      ("faithful: whole-file faithful tangle produces output", decide (faithful.length ≥ 8000)),
      ("faithful: macro expansion changes the output", faithful != tangled),
      -- WEB in-code control-code cleanup turns the output into real Pascal-H:
      -- the program header survives and the `@`-artifacts collapse (≈1018 → tens).
      ("controls: tangled output contains `program TANGLE`",
        (faithful.splitOn "program TANGLE").length ≥ 2),
      ("controls: stray `@` artifacts cut below 100",
        decide ((faithful.toList.filter (· == '@')).length < 100)),
      -- WEB string pool: pooling rewrites `"…"` constants. tangle.web's
      -- error messages and program text use Pascal `'…'` (which pool skips
      -- verbatim — `'X'` is a char literal, not a pool string), and after
      -- the strip-comments TeX-aware fix, the few `"…"` constants that
      -- survive are all 1-char (e.g. `xchr[34]:='"';` where `"` is single
      -- char and internStr returns its toNat, not a pool entry). So
      -- tangle.web yields 0 genuine multichar pool entries. The earlier
      -- "≥20" threshold was an artifact: fake comments (`'{'` opening a
      -- comment-strip) leaked text into pool until [strip: Pascal-`'` skip]
      -- landed. The remaining test confirms pool does run and rewrite.
      ("pool: pooling changes the code", pooledCode != faithful),
      -- Numeric-macro constant folding: octal `@'11`→9, `@'210`→136, and a
      -- chained reference (`sign_val_val`) folds to pure digits via fixpoint.
      ("fold: octal @'11 (tab_mark) → 9", bodyOf "tab_mark".toList == some "9"),
      ("fold: octal @'210 (new_module) → 136", bodyOf "new_module".toList == some "136"),
      ("fold: chained sign_val_val is pure digits",
        (folded.find? (fun m => m.name == "sign_val_val".toList)).map
          (fun m => m.body.all (fun t => match t with | .lit c => c.isDigit | _ => false))
          == some true),
      -- The change-file parser finds all of tangle.ch's changes (grep: 61).
      ("parsed 61 changes from tangle.ch", chs.length == 61),
      -- Every change's replacement block actually lands in the output.
      ("all 61 replacements present in applied output",
        chs.all (fun c => isInfixBlock c.replLines appliedLines)),
      -- The real change file actually changes the source.
      ("change file applied (result ≠ source)", web != applied),
      -- Targeted correctness on tangle.ch's first change:
      --   \def\title{TANGLE}  →  \def\title{TANGLE changes for C}
      ("source has original title line", (toLines web).contains "\\def\\title{TANGLE}"),
      ("applied has replacement title line",
        (toLines applied).contains "\\def\\title{TANGLE changes for C}"),
      ("applied no longer has original title line",
        !(toLines applied).contains "\\def\\title{TANGLE}") ]

  let mut ok := true
  for (name, pass) in checks do
    if pass then
      IO.println s!"PASS  {name}"
    else
      IO.eprintln s!"FAIL  {name}"
      ok := false
  IO.println s!"(sections: {nSections}, named modules: {env.length}, defs: {defs.length}, macros: {macros.length}, tangled bytes: {tangled.length}, faithful bytes: {faithful.length}, pool entries: {(toLines poolText).length}, pooled bytes: {pooledCode.length})"
  return (if ok then 0 else 1)
