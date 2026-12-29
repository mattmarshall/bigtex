"""`web_rust_binary`: a WEB program, translated to Rust, as an executable.

```starlark
load("//web:rust.bzl", "web_rust_binary")

web_rust_binary(
    name = "tex",
    json = "//lean:tex_rust_json",   # the program, from Web.toRust
    main = "tex.rs",                 # its main function
)
```

The crate is one file: `prelude.rs`, the translated program, then `main`, which
connects the program's files to the command line. `<name>_pieces` is the list of
these files, of which //rust/export makes a crate that is easier to read.

The program is optimized whatever the compilation mode. Without that TeX is
many times slower, and with TeX Live's sizes it would spend two seconds
clearing its tables before it read a line: an optimized program gets them
from the system already clear. Arithmetic wraps around on overflow, as it does
in TeX Live's C. Knuth's programs do not test for overflow where they add
dimensions (tex.web, section 104), so a document can depend on it.
"""

load("@rules_rust//rust:defs.bzl", "rust_binary")
load("//rust/export:defs.bzl", "rust_pieces")

def web_rust_binary(name, json, main, srcs = [], **kwargs):
    """Builds a translated WEB program.

    Args:
      name: the binary. `<name>_rs` is its source file.
      json: the program as syn-serde JSON, a `lean_emit` of `Web.emitRust`.
      main: a Rust file with the `main` function.
      srcs: more Rust files to put before `main`.
      **kwargs: passed to `rust_binary`.
    """
    native.genrule(
        name = name + "_program",
        srcs = [json],
        outs = [name + "_program.rs"],
        cmd = "$(execpath //rust/json_to_rust) $< > $@",
        tools = ["//rust/json_to_rust"],
    )
    pieces = ["//rust/programs:prelude.rs", name + "_program.rs"] + srcs + [main]
    rust_pieces(
        name = name + "_pieces",
        srcs = pieces,
        program = name,
    )
    native.genrule(
        name = name + "_rs",
        srcs = pieces,
        outs = [name + "_crate.rs"],
        cmd = "cat {} > $@".format(" ".join(["$(execpath {})".format(f) for f in pieces])),
    )
    rust_binary(
        name = name,
        srcs = [name + "_rs"],
        crate_root = name + "_rs",
        edition = "2021",
        rustc_flags = [
            "-Copt-level=3",
            "-Coverflow-checks=off",
        ],
        deps = ["//rust/pascal_rt"],
        **kwargs
    )
