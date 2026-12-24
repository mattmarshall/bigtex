# The model of WEB and CWEB

```
bazel build @cweb//:ctangle @cweb//:cweave   # CTANGLE/CWEAVE 4.12.2
bazel test  //cweb:cweb_smoke_test            # tangles + weaves examples/wc.w
```

`@cweb` is base CWEB 4.12.2, fetched via `http_archive` (sha256-pinned
release asset) by the module extension in [cweb/extensions.bzl](../cweb/extensions.bzl),
which carries the build overlay + provenance. The overlay mirrors the
upstream recipe as Bazel actions: `ctangle` is `cc_binary` over the
pre-tangled `common.c`/`ctangle.c`; `cweave.c` is produced by a `genrule`
that tangles `cweave.w` (plus its `@i` closure) with the freshly-built
`ctangle`, then `cweave` links it against `common.c`.

The C CWEB is an unmodified build input + reference; the editable "fork" is
the Lean reimplementation under `lean/`. `//cweb` holds aliases + the smoke test.

## Lean

```
bazel test //lean:all
```

`lean/` is a dep-free Lean (core only) project, toolchain provisioned by
rules_lean's `lake.workspace` (see MODULE.bazel). The `Literate` namespace
models the WEB/CWEB literate language (named to disambiguate from the WWW).
Each phase is proved to lose no information (a `flatten/print ∘ parse/lex = id`
theorem), and the per-phase theorems compose:

- `lean/Literate/Lexer.lean` — lexical phase: a `Tok` stream over the
  `@`-control codes; `Literate.print_lex : print (lex s) = s`.
- `lean/Literate/Section.lean` — section split: limbo + sections (begin escape
  per `ctangle.w`'s `new_section`); `Literate.flatten_parse`.
- `lean/Literate/Parts.lean` — section-body decomposition: TeX commentary +
  `@d`/`@f`/`@s` defs + `@c`/`@p` code part; `Literate.flattenBody_parseBody`.
- `lean/Literate/Deep.lean` — composes the above into limbo + sections +
  parts; `Literate.flattenDeep_parseDeep` falls out of the per-phase theorems
  with no new induction.
- `lean/Literate/Modules.lean` — module names: `@<…@>` references vs
  `@<…@>=` definitions (a *bracketed* span, so fuel-based scan + a
  `spanToClose` soundness lemma); `Literate.flattenNodes_scanAll`.

And the transform itself:

- `lean/Literate/Tangle.lean` — `expand` replaces each `@<Name@>` reference
  with its replacement text. `Env.lookup` concatenates same-named `@<…@>=`
  sections (as CWEB does) and resolves CWEB **`...` abbreviations** by prefix
  (`nameMatch`). `expand` is **stack-safe** (a tail-recursive worklist), so it
  runs on whole real `.web` files. Fuel-bounded (module cycles can diverge).
- `lean/Literate/Program.lean` — end-to-end: `tangleString` lexes a `.w`
  source, splits sections, finds each section's parts (`@c`/`@p` → root code,
  `@<Name@>=` → named env entry, `@d`/`@f` → definition bodies via
  `extractDefs`), and tangles. Tangles a real (small) CWEB document to its
  program text; `@d`/`@f` macros are extracted (→ target constants, for
  translation / `#define` emission).

This models the *expansion semantics*, not C `ctangle`'s exact output (which
additionally strips comments, reformats C, and emits `#line` directives).

And the change-file subsystem (the path to `pdftex.web`):

- `lean/Literate/Change.lean` — the `@x/@y/@z` line-based patch algebra:
  `parseChanges` reads a change file, `applyChangeFile` applies it to a source
  string (verbatim line matching, changes in order). This is how
  `tex.web` + `tex.ch` + `pdftex.ch` compose into the pdfTeX source.

## Real input

`//lean:real_tangle_test` runs the phases on genuine WEB source — Knuth's
`tangle.web` (130 KB) + the web2c `tangle.ch` ([lean/testdata/](../lean/testdata/),
see its `PROVENANCE.md`) — and checks, on the whole file:
- the lexer round-trips (`print (lex web) = web`);
- the section parser finds the program's sections (**189**, matching a `grep`
  of `tangle.web`'s `@ `/`@*` lines);
- whole-file extraction finds the program root (`@p`), **138** named modules
  (matching a `grep` of `@<…@>=`) and 123 `@d`/`@f` definitions;
- whole-file `tangle` runs end-to-end (stack-safe `expand` + `...` abbreviation
  matching) producing ≈56 KB of program text;
- the change-file parser finds all **61** of `tangle.ch`'s changes, and **every
  one of their replacement blocks appears in the applied output** — validating
  full change application end-to-end (plus a targeted check of the first change,
  `\def\title{TANGLE}` → `…TANGLE changes for C}`).

Remaining tangle fidelity (cosmetic, deferred — we don't byte-match `ctangle`):
interpreting `@&` (join), `@=…@>` (verbatim), `@'c'` (char constant); these
currently pass through as tokens rather than being specially rendered.

## Output representation

Tangle output is a **typed** model, not stringly-typed concatenation:
`tangleItems` produces a `List OutItem` (`define (body)` | `code (toks)`) — the
typed transform `Literate → List OutItem` — and `renderProgram` is the separate
`Printer` to text (a `define` becomes a `#define` line). `tangleProgram` is just
`renderProgram ∘ tangleItems`.

A typed *C* (or Pascal) AST is deliberately **not** built here: the `Literate`
layer is language-agnostic (embedded code is opaque `@`-tokens — the same phases
serve CWEB/C and WEB/Pascal). Parsing embedded C into a typed AST is rules_lang's
job (clang-based, its trust boundary); the tangled source string is the intended
seam between this literate layer and that language-specific atlas.

`lex`/`print`/`parse` are stack-safe via `@[implemented_by]`: the logical specs
(carrying the round-trip theorems) compile to tail-recursive implementations
(accumulator + `reverse`, or `reverse`+`foldl`), each *proved* equal to its spec
(`lexListTR_eq`, `printListTR_eq`, `parseImpl_eq`).

## CLI + Bazel rules

The Lean engine is exposed as a runnable tool and as Bazel rules:

- `//lean:literate` — a Lean binary:
  `literate tangle <web> [change.ch …]`, `apply-changes <web> [change.ch …]`,
  `sections <web>`.
- `//web:defs.bzl` — `web_tangle` / `web_apply_changes` macros wrapping the CLI:

  ```starlark
  load("@rules_texlive//web:defs.bzl", "web_tangle")
  web_tangle(name = "prog", src = "prog.w", changes = ["prog.ch"])  # → prog.c
  ```

  See `web/examples/` for a working `web_tangle` target + test.

## Translation bridge

`//web:translate.bzl` carries the `.w → C → typed C AST` bridge — the entry
point of the C→Rust pipeline:

- `web_translate_aspect` — a Bazel *aspect*: apply it to a `web_tangle` target to
  get each `.c` output's clang `-ast-dump=json` in the `ast_json` output group.
- `web_translate` — a macro (`web_tangle` + the AST dump) producing
  `<name>.ast.json` as a normal output (see `web/examples:add_ast`).

The emitted JSON is clang's AST — *the same format rules_lang's C-atlas
consumes* — so the literate→tangle→translate chain hands off to rules_lang's
existing C→Rust pipeline without coupling the repos. (Non-hermetic v0: host
`clang` via PATH.)

## Real engine sources

`//engine:extensions.bzl` (the `engine` module extension) fetches pinned real
TeX-engine WEB sources via `http_file` (Knuth's `tangle.web` + the web2c
`tangle.ch`, from `TeX-Live/pdftex` @ a pinned commit + sha). `//engine` runs the
rules on them:

- `web_apply_changes` applies the real `tangle.ch` to `tangle.web` (137 KB
  merged; the first change lands);
- `web_tangle` tangles `tangle.web` to its Pascal program text (≈64 KB).

Engine `.web` is WEB/Pascal, so `web_translate` (clang→C AST) is reserved for
CWEB/C programs; the Pascal side would feed a Pascal→Rust path. Vendoring whole
engine trees (xetex/pdftex) is the same mechanism at larger scale.

Next: `weave` (deferred — TeX documentation half); a hermetic clang toolchain;
cosmetic control codes (`@&`, `@=…@>`, `@'c'`); a native-compiled CLI for very
large sources.
