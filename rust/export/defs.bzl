"""`rust_workspace`: the translated programs as a Cargo workspace, for reading.

`web_rust_binary` joins the pieces of a program to one file. `rust_pieces` keeps the
list of them, in order, and `rust_workspace` makes a crate with many files of each list.
"""

RustPiecesInfo = provider(
    doc = "The files that make a program, in the order in which Rust reads them.",
    fields = {
        "files": "List of files: the prelude, the translated program, more files, and the one with `main`.",
        "program": "The name of the program.",
    },
)

def _rust_pieces_impl(ctx):
    return [
        DefaultInfo(files = depset(ctx.files.srcs)),
        RustPiecesInfo(files = ctx.files.srcs, program = ctx.attr.program),
    ]

rust_pieces = rule(
    implementation = _rust_pieces_impl,
    doc = "The pieces of a `web_rust_binary`, which makes this target itself.",
    attrs = {
        "program": attr.string(mandatory = True),
        "srcs": attr.label_list(allow_files = [".rs"], mandatory = True),
    },
)

def _rust_workspace_impl(ctx):
    out = ctx.actions.declare_directory(ctx.label.name)
    args = ctx.actions.args()
    args.add(out.path)
    args.add(ctx.attr.version)
    inputs = []
    for target, path in ctx.attr.files.items():
        file = target.files.to_list()[0]
        inputs.append(file)
        args.add_all(["--file", file, path])
    for target in ctx.attr.programs:
        info = target[RustPiecesInfo]
        inputs.extend(info.files)
        args.add_all(["--program", info.program])
        args.add_all(info.files)
    ctx.actions.run(
        executable = ctx.executable._export,
        arguments = [args],
        inputs = inputs,
        outputs = [out],
        mnemonic = "RustWorkspace",
        progress_message = "Writing the Rust sources of %{label}",
    )
    return [DefaultInfo(files = depset([out]))]

rust_workspace = rule(
    implementation = _rust_workspace_impl,
    doc = "A directory with a Cargo workspace that has a crate for each program.",
    attrs = {
        "files": attr.label_keyed_string_dict(
            allow_files = True,
            doc = "Files to copy, with their paths in the workspace.",
        ),
        "programs": attr.label_list(mandatory = True, providers = [RustPiecesInfo]),
        "version": attr.string(mandatory = True),
        "_export": attr.label(
            cfg = "exec",
            default = "//rust/export",
            executable = True,
        ),
    },
)
