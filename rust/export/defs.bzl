"""`rust_workspace`: the translated programs as a Cargo workspace, for reading.

`web_rust_binary` makes one file of the pieces of a program. `rust_pieces` keeps the
list of them, in order, and `rust_workspace` makes a crate with many files of each list.
"""

RustPiecesInfo = provider(
    doc = "The files that make a program, in the order in which Rust reads them.",
    fields = {
        "crate": "The name of the crate.",
        "files": "List of files: the prelude, the translated program, more files, and the one with `main`.",
        "plan": "The file that says which topics the program has, for //rust/regroup.",
    },
)

def _rust_pieces_impl(ctx):
    return [
        DefaultInfo(files = depset(ctx.files.srcs)),
        RustPiecesInfo(
            crate = ctx.attr.crate,
            files = ctx.files.srcs,
            plan = ctx.file.plan,
        ),
    ]

rust_pieces = rule(
    implementation = _rust_pieces_impl,
    doc = "The pieces of a `web_rust_binary`, which makes this target itself.",
    attrs = {
        "crate": attr.string(mandatory = True),
        "plan": attr.label(allow_single_file = [".plan"], mandatory = True),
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
        crate = ctx.actions.declare_directory("{}_crates/{}".format(ctx.label.name, info.crate))
        regroup = ctx.actions.args()
        regroup.add_all([info.plan, info.crate, crate.path])
        regroup.add_all(info.files)
        ctx.actions.run(
            executable = ctx.executable._regroup,
            arguments = [regroup],
            inputs = info.files + [info.plan],
            outputs = [crate],
            mnemonic = "RustRegroup",
            progress_message = "Putting the Rust of %s in order" % info.crate,
        )
        inputs.append(crate)
        args.add_all(["--crate", info.crate, crate.path])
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
        "_regroup": attr.label(
            cfg = "exec",
            default = "//rust/regroup",
            executable = True,
        ),
    },
)
