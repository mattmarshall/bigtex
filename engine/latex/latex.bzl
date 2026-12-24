"""`latex_format`: a LaTeX format from LaTeX's documented sources."""

def _latex_format_impl(ctx):
    inputs = ctx.actions.declare_directory(ctx.label.name + ".inputs")
    log = ctx.actions.declare_file(ctx.label.name + ".log")

    args = ctx.actions.args()
    args.add(ctx.executable.pdftex)
    args.add(ctx.file.sources_root)
    args.add(ctx.file.plain)
    args.add(ctx.file.hyphen)
    args.add(ctx.file.ltxdoc_cfg)
    args.add(ctx.file.font)
    args.add(inputs.path)
    args.add(ctx.outputs.format)
    args.add(log)

    ctx.actions.run(
        executable = ctx.executable._build,
        arguments = [args],
        inputs = depset(
            [
                ctx.file.sources_root,
                ctx.file.plain,
                ctx.file.hyphen,
                ctx.file.ltxdoc_cfg,
                ctx.file.font,
            ] + ctx.files.sources + ctx.files.fonts,
        ),
        tools = [ctx.executable.pdftex],
        outputs = [inputs, ctx.outputs.format, log],
        mnemonic = "LatexFormat",
        progress_message = "Unpacking LaTeX and making its format for %{label}",
        use_default_shell_env = True,
    )
    return [
        DefaultInfo(files = depset([inputs, ctx.outputs.format, log])),
        OutputGroupInfo(
            inputs = depset([inputs]),
            log = depset([log]),
        ),
    ]

latex_format = rule(
    implementation = _latex_format_impl,
    doc = """Unpacks LaTeX's sources and makes a format of them, all by one pdfTeX.

Writes the format, `<name>.log` with the transcript of making it, and the
directory `<name>.inputs` with the classes, packages and other files that a
document can read. The output groups `inputs` and `log` have the last two.
""",
    attrs = {
        "font": attr.label(
            doc = "One of the fonts, to find their directory by.",
            allow_single_file = [".tfm"],
            mandatory = True,
        ),
        "fonts": attr.label(
            doc = "The font metrics, in one directory.",
            allow_files = [".tfm"],
            mandatory = True,
        ),
        "format": attr.output(mandatory = True),
        "hyphen": attr.label(allow_single_file = True, mandatory = True),
        "ltxdoc_cfg": attr.label(allow_single_file = True, mandatory = True),
        "pdftex": attr.label(
            executable = True,
            cfg = "exec",
            mandatory = True,
        ),
        "plain": attr.label(allow_single_file = True, mandatory = True),
        "sources": attr.label(allow_files = True, mandatory = True),
        "sources_root": attr.label(
            doc = "A file of the sources in base/, to find their directory by.",
            allow_single_file = True,
            mandatory = True,
        ),
        "_build": attr.label(
            default = "//engine/latex:build",
            executable = True,
            cfg = "exec",
        ),
    },
)
