"""Module extension fetching base CWEB 4.12.2 as @cweb.

We build the original Knuth/Levy CWEB (`ctangle` + `cweave`) from the
official source drop, which bundles the pre-tangled bootstrap `.c` files.
No change files, no `tie`, no cwebbin extensions — those add i18n / kpathsea
/ ctwill, none of which serve the WEB-algebra / translation goal. They can be
layered later via http_archive `patches=` if a concrete need appears.

Build recipe (mirrors the upstream Makefile, as Bazel actions):
  - `ctangle`  = cc_binary(common.c, ctangle.c)          [pre-tangled]
  - `cweave.c` = tangle cweave.w (@i common.h, prod.w) with the built ctangle
  - `cweave`   = cc_binary(cweave.c, common.c)

Source: GitHub release asset (the official "source drop"), sha256-pinned.
`http_archive` accepts multiple `urls` if we ever want a mirror for longevity.

Provenance:
  repo:    github.com/ascherer/cweb  (Andreas Scherer's maintained CWEB)
  version: cweb-4.12.2
  license: original CWEB notice (Silvio Levy & Donald E. Knuth)
"""

load("@bazel_tools//tools/build_defs/repo:http.bzl", "http_archive")

_VERSION = "cweb-4.12.2"
_SHA256 = "8e0f878e30ed70e58a8768edfd9c3e2b303c2e62a59c7b9d17539ef9da80f26e"

# The release tarball is flat (files at root) — no strip_prefix.
_CWEB_BUILD = """
load("@rules_cc//cc:defs.bzl", "cc_binary")

package(default_visibility = ["//visibility:public"])

# ctangle: compiled directly from the pre-tangled bootstrap C sources.
# common.c/ctangle.c include only system headers; the shared common.h decls
# are inlined by the tangle, so no header wiring is needed.
cc_binary(
    name = "ctangle",
    srcs = ["common.c", "ctangle.c"],
    copts = ["-w"],
)

# cweave.c is produced by tangling cweave.w with the freshly-built ctangle.
# cweave.w @i-includes common.h + prod.w, and common.h in turn @i's
# iso_types.w, so the whole @i closure must be co-located. We stage every
# root-level .w/.h into the work dir and tangle there.
genrule(
    name = "cweave_c",
    srcs = glob([
        "*.w",
        "*.h",
    ]),
    outs = ["cweave.c"],
    tools = [":ctangle"],
    cmd = "set -e; " +
          "D=$$(mktemp -d); " +
          "CT=$$(pwd)/$(location :ctangle); " +
          "SRC=$$(dirname $(location cweave.w)); " +
          "cp $$SRC/*.w $$SRC/*.h $$D/; " +
          "(cd $$D && \\"$$CT\\" cweave.w - cweave.c); " +
          "cp $$D/cweave.c $@",
)

cc_binary(
    name = "cweave",
    srcs = [
        ":cweave_c",
        "common.c",
    ],
    copts = ["-w"],
)

# CWEB examples, exposed individually for tests/consumers
# (e.g. @cweb//:examples/wc.w).
exports_files(glob(["examples/*.w"]))

# Full source tree (.w, .c, .h) for later chunks (Lean reference).
filegroup(
    name = "sources",
    srcs = glob(["**"], exclude = ["BUILD.bazel"]),
)
"""

def _cweb_impl(_module_ctx):
    http_archive(
        name = "cweb",
        urls = [
            "https://github.com/ascherer/cweb/releases/download/{v}/{v}.tar.gz".format(v = _VERSION),
        ],
        sha256 = _SHA256,
        build_file_content = _CWEB_BUILD,
    )

cweb = module_extension(
    implementation = _cweb_impl,
    doc = "Fetches base CWEB 4.12.2 as @cweb and builds ctangle + cweave.",
)
