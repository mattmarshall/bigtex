"""Translation bridge: WEB/CWEB `.w` → tangled C → typed C AST.

`web_tangle` already turns a `.w` into C source. This file takes the next step
toward translation: run clang's `-ast-dump=json` on that C, producing the *same*
JSON AST that rules_lang's clang C-atlas consumes — i.e. the entry point of the
C→Rust pipeline. (We emit the AST directly rather than depending on rules_lang,
keeping this repo decoupled; the JSON is format-compatible.)

Two forms:
- `web_translate_aspect` — a Bazel *aspect*: apply it to a `web_tangle` target to
  get each `.c` output's AST in the `ast_json` output group, e.g.
  `bazel build //pkg:prog --aspects=@rules_texlive//web:translate.bzl%web_translate_aspect --output_groups=ast_json`.
- `web_translate` — a convenience macro (`web_tangle` + the AST dump as a normal
  output), for declarative use and testing.

Non-hermetic v0: invokes host `clang` via PATH (see `.bazelrc` `--action_env=PATH`),
mirroring rules_lang's clang-dump spike. A hermetic clang toolchain is a later step.
"""

load("//web:defs.bzl", "web_tangle")

_AST_DUMP = "clang -Xclang -ast-dump=json -fsyntax-only"

def _web_translate_aspect_impl(target, ctx):
    outs = []
    for f in target.files.to_list():
        if f.extension != "c":
            continue
        out = ctx.actions.declare_file(f.basename + ".ast.json")
        ctx.actions.run_shell(
            outputs = [out],
            inputs = [f],
            command = '{dump} "{src}" > "{out}"'.format(dump = _AST_DUMP, src = f.path, out = out.path),
            use_default_shell_env = True,
            mnemonic = "WebCAst",
            progress_message = "Dumping C AST of %s" % f.short_path,
        )
        outs.append(out)
    return [OutputGroupInfo(ast_json = depset(outs))]

web_translate_aspect = aspect(
    implementation = _web_translate_aspect_impl,
    doc = "Run clang -ast-dump=json on a target's .c outputs (output group `ast_json`).",
)

def web_translate(name, src, changes = [], **kwargs):
    """`.w` → tangled C → clang JSON AST (`<name>.ast.json`)."""
    web_tangle(name = name + "_tangled", src = src, changes = changes)
    native.genrule(
        name = name,
        srcs = [":" + name + "_tangled"],
        outs = [name + ".ast.json"],
        cmd = "{dump} $(execpath :{n}_tangled) > $@".format(dump = _AST_DUMP, n = name),
        **kwargs
    )
