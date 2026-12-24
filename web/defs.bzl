"""Bazel rules for WEB/CWEB `.w` files, backed by the Lean `literate` CLI.

```starlark
load("@rules_texlive//web:defs.bzl", "web_tangle", "web_apply_changes")

web_tangle(name = "prog", src = "prog.w", changes = ["prog.ch"])      # → prog.c
web_apply_changes(name = "merged", src = "tex.web", changes = ["tex.ch"])  # → merged.w
```

Both are thin macros over a genrule invoking `//lean:literate` (a dep-free Lean
binary). `web_tangle` expands `@<…@>` module references; `web_apply_changes`
just applies the `@x/@y/@z` change files. The literate engine is
language-agnostic (CWEB/C and WEB/Pascal); tangled source is the seam to a
language-specific atlas (e.g. rules_lang's clang C-atlas) for translation.
"""

_CLI = "//lean:literate"

def _change_args(changes):
    return " ".join(["$(execpath {})".format(c) for c in changes])

def web_tangle(name, src, changes = [], out = None, **kwargs):
    """Tangle a `.w` source (after applying any change files) to program text."""
    native.genrule(
        name = name,
        srcs = [src] + changes,
        outs = [out or (name + ".c")],
        cmd = "$(execpath {cli}) tangle $(execpath {src}) {chs} > $@".format(
            cli = _CLI,
            src = src,
            chs = _change_args(changes),
        ),
        tools = [_CLI],
        **kwargs
    )

def web_apply_changes(name, src, changes, out = None, **kwargs):
    """Apply `@x/@y/@z` change files to a `.web`/`.w` source (no tangle)."""
    native.genrule(
        name = name,
        srcs = [src] + changes,
        outs = [out or (name + ".w")],
        cmd = "$(execpath {cli}) apply-changes $(execpath {src}) {chs} > $@".format(
            cli = _CLI,
            src = src,
            chs = _change_args(changes),
        ),
        tools = [_CLI],
        **kwargs
    )
