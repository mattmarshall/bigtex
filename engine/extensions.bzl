"""Vendor real TeX-engine WEB sources (pinned), for exercising the `web_*` rules
on genuine input.

Uses `http_file` to fetch individual `.web`/`.ch` files from `TeX-Live/pdftex`
(pinned to an immutable commit + sha256) — far lighter than vendoring the whole
multi-hundred-MB source tree. Engine `.web` is WEB/Pascal, so `web_apply_changes`
(line-based) and `web_tangle` apply; `web_translate` (clang→C AST) is for CWEB/C.
"""

load("@bazel_tools//tools/build_defs/repo:http.bzl", "http_file")
load("//engine/latex:sources.bzl", "latex_sources")
load("//rust/texlive_c:sources.bzl", "pdftex_c_sources")

_PDFTEX_COMMIT = "2975dde851e3b84cfdc8d2c63046498279ba1f12"
_PDFTEX_BASE = "https://raw.githubusercontent.com/TeX-Live/pdftex/{}/source/src/texk/web2c".format(_PDFTEX_COMMIT)

# tex.web isn't vendored under TeX-Live/pdftex; it lives in the broader
# TeX-Live/texlive-source repo. Pinned independently to a trunk commit so
# we get a stable URL with a stable sha256. (Knuth's tex.web has been
# byte-identical for years, so the pin is largely cosmetic.)
_TEXLIVE_COMMIT = "37f4ceb41688570898f256c013a4657b19da9135"
_TEXLIVE_BASE = "https://raw.githubusercontent.com/TeX-Live/texlive-source/{}/texk/web2c".format(_TEXLIVE_COMMIT)

# The end of the branch of TeX Live 2023.
_TEXLIVE_2023_COMMIT = "871c7a2856d70e1a9703d1f72f0587b9995dba5f"
_TEXLIVE_2023_BASE = "https://raw.githubusercontent.com/TeX-Live/texlive-source/{}/texk/web2c".format(_TEXLIVE_2023_COMMIT)

# Real TeX-ecosystem WEB sources — moderate size, freely usable.
# Value tuple: (base_url, url_path, sha256, downloaded basename).
# pdftex.web is the full pdfTeX engine source (~40 K lines, 1.6 MB), the
# integrated WEB program *before* web2c change-files get tied in. It parses
# standalone for our Pascal-H pipeline; the change-file tie chain
# (tex.ch0 → tex.ch → tex.ch1 → tex.pch) is a later concern when we need to
# byte-match the real web2c build output.
#
# tex.web is Knuth's original TeX engine source (~25 K lines), the
# third canonical Pascal-WEB program we exercise the translator on
# (after tangle.web + pdftex.web). Lives in texlive-source, not pdftex.
# mf.web is Knuth's Metafont (~23 K lines), the fourth corpus.
_FILES = {
    "engine_tangle_web": (_PDFTEX_BASE, "tangle.web", "60bb22ffeec81e10682ca903c2ccc5ba5c94eb9fe42387a01afc3173e681bf57", "tangle.web"),
    "engine_tangle_ch": (_PDFTEX_BASE, "tangle.ch", "fe034904be06dfa683e5653b1a4f9527e427b615cf87877ccf6287803e756e91", "tangle.ch"),
    "engine_pdftex_web": (_PDFTEX_BASE, "pdftexdir/pdftex.web", "38537f10300d66d790a39ed3e55bda01fb5daf1155c2ed6d5925e7983a419c07", "pdftex.web"),
    # The pdfTeX of TeX Live 2023, 1.40.25. The PDF files that the tests compare
    # with are its own.
    "engine_pdftex_2023_web": (_TEXLIVE_2023_BASE, "pdftexdir/pdftex.web", "c25ff29bbb733a5329a6c5daf0388495c18e801956c77fb6a70e28dc740dc631", "pdftex.web"),
    "engine_tex_web": (_TEXLIVE_BASE, "tex.web", "c62ab513ef167e93f71a23bd34f311e243210afd7c7a0f9b779614b71e398324", "tex.web"),
    "engine_mf_web": (_TEXLIVE_BASE, "mf.web", "08420f65b8b71d245c45b5b9ed5496713ec829d7e0c1e3fda4aac35dd1bb7565", "mf.web"),
    # weave writes a WEB program as a TeX document. //engine/plain:web_test
    # typesets tex.web and mf.web with it.
    "engine_weave_web": (_TEXLIVE_BASE, "weave.web", "cfc60754a531e242407e184860ea3063f27f37f4e804e2ae0b27b50e29a8d352", "weave.web"),
    # pltotf — "Property List TO TFM": converts the human-readable
    # `.pl` font-metric description to the binary `.tfm` that TeX's
    # `\font` reads. Tiny Pascal-WEB (~97 KB, ~1.5 K routines, same
    # dialect as the others). Pinned here so the TRIP test can build
    # `trip.tfm` from `trip.pl` via our own translated pltotf binary,
    # closing the last external-tool dependency in the canonical TRIP
    # bootstrap (initex needs `\font\trip=trip` → trip.tfm).
    "engine_pltotf_web": (_TEXLIVE_BASE, "pltotf.web", "52a02570db6abb14a25c396db6dc86e83254a5714a18f3c524cc24c2028fe522", "pltotf.web"),
    # tftopl and dvitype are the other two programs the TRIP test needs: TFtoPL
    # turns trip.tfm back into trip.pl, and DVItype describes trip.dvi.
    "engine_tftopl_web": (_TEXLIVE_BASE, "tftopl.web", "1670918787b215e91dfd9c5ac234e5e0f4017b025ec23928f0cd22ede180eb41", "tftopl.web"),
    "engine_dvitype_web": (_TEXLIVE_BASE, "dvitype.web", "3a2bef07d6613fdb3693b7c3a8bf39f1a220b5cdd19f74275c578be1c287d218", "dvitype.web"),
    # TRIP test artifacts — Knuth's canonical TeX torture test. Used by
    # `//engine:trip_test` as the runtime-correctness gate: run the
    # translated tex/pdftex binary on these inputs and diff the
    # output against the reference logs. Initial state = "diff is
    # enormous"; each fix reduces it. See `//engine:trip_test`.
    "engine_trip_tex": (_TEXLIVE_BASE, "triptrap/trip.tex", "15f15c2ca1470085299056ec89dea5f51e9fe9303ef25581b2f2eaf7809ae97b", "trip.tex"),
    "engine_trip_log": (_TEXLIVE_BASE, "triptrap/trip.log", "61a653523bdccab9fd3f9aa61d170d0198c322c951938327b7daef9b70f26d8b", "trip.log"),
    "engine_trip_diffs": (_TEXLIVE_BASE, "triptrap/trip.diffs", "a9ddd6488f3ca73f0a1c6dfd028173b3530fe0b4e374dfd61ad9321c325f0916", "trip.diffs"),
    "engine_trip_fot": (_TEXLIVE_BASE, "triptrap/trip.fot", "89e275ac12d025c06022e8dd6eb556b765954af2654b39ac2fbd451cf631b370", "trip.fot"),
    "engine_trip_pl": (_TEXLIVE_BASE, "triptrap/trip.pl", "93b38cc794f0c4a462667e25ef34a83552cbcdd62a42b10f739a431166525a79", "trip.pl"),
    "engine_trip_typ": (_TEXLIVE_BASE, "triptrap/trip.typ", "64efc62b962c592c2973f8c45a78e9e5d473f8b9da53ee53bc275a98041675cc", "trip.typ"),
    "engine_trip1_in": (_TEXLIVE_BASE, "triptrap/trip1.in", "13c44147bc0c9aaf09c3a502a87d0262f4bd00071e68d31d98e681dea1caaffc", "trip1.in"),
    "engine_trip2_in": (_TEXLIVE_BASE, "triptrap/trip2.in", "0826e9c727df598af8385d4c68ac19ddde289564e75c17f76ae1ef1be08cb30d", "trip2.in"),
    "engine_tripin_log": (_TEXLIVE_BASE, "triptrap/tripin.log", "ba01328756a8901d7c38162c9012014e9540322bf0963e105286f2a6ccb494cc", "tripin.log"),
    "engine_tripos_tex": (_TEXLIVE_BASE, "triptrap/tripos.tex", "ea7447c7a8f2de278d2f84474f22c48c9d8a0059d7e16edd578d0bbe7077b47f", "tripos.tex"),
    # Knuth's TRAP test of METAFONT, for //engine/mf:trap_test, and GFtype, which
    # describes the font it makes. TeX Live gave these files the prefix "mf"
    # where MetaPost's test has a file of the same name.
    "engine_gftype_web": (_TEXLIVE_BASE, "gftype.web", "5cf0a9953d4c1cee8c941c728cabd2ad8bfee3509d38e25729bbe2c06db98f21", "gftype.web"),
    "engine_trap_mf": (_TEXLIVE_BASE, "triptrap/trap.mf", "22b254232d1d2e0ff1789514630efd27796d8efa175e5e48de9d8520efcf130c", "trap.mf"),
    "engine_trap1_in": (_TEXLIVE_BASE, "triptrap/mftrap1.in", "e9b47f3a3a3808f447cf17b5fac0f1499cbfca77dbf038bacc9432db8a7596e3", "mftrap1.in"),
    "engine_trap2_in": (_TEXLIVE_BASE, "triptrap/mftrap2.in", "f51e99251d746480547dd4614323fb8ff2b6753ac4288e605df18b5e955abbb3", "mftrap2.in"),
    "engine_trapin_log": (_TEXLIVE_BASE, "triptrap/mftrapin.log", "d1f19ac54cc51e08ec8bc8ab8b3a1a5456bc1606743813a33de85f1a008417cd", "mftrapin.log"),
    "engine_trap_log": (_TEXLIVE_BASE, "triptrap/mftrap.log", "74cab955c5e59aa61832455ecd858e18a96d87a55b32b0997236a3f654b2ffce", "mftrap.log"),
    "engine_trap_fot": (_TEXLIVE_BASE, "triptrap/mftrap.fot", "54f3463fe174c65e8bfc98aa6bf571e56e5b0e9d6ed13d232d1cbf888d544a70", "mftrap.fot"),
    "engine_trap_typ": (_TEXLIVE_BASE, "triptrap/trap.typ", "70ec360bb63ee34a9f52a62b7e7955854c8ad89696249a3edff45a6387accef9", "trap.typ"),
    "engine_trap_pl": (_TEXLIVE_BASE, "triptrap/mftrap.pl", "bc75c721f9e462ca5716fc729483b07bd377a0bc25e09d2e4187f5bad1abdd4c", "mftrap.pl"),
    # A font for //engine/tex:big_test, from the tests of web2c.
    "engine_cmr10_tfm": (_TEXLIVE_BASE, "tests/cmr10.tfm", "2e17a794ab0c2158106ebb59cd3399cde90d9e146026d3f30b5ebe8b69fe1bf6", "cmr10.tfm"),
    # e-TeX is tex.web with this change file. Its licence asks that the file
    # is not changed, so it is fetched and applied as it is, and what we need
    # on top goes in engine/etex/standalone.ch.
    "engine_etex_ch": (_TEXLIVE_BASE, "etexdir/etex.ch", "b102df60c3c2535711e384be7aafe1f6b4e3bd0558864bb5b67c88e17120e02e", "etex.ch"),
    # The e-TRIP test, "A torture test for e-TeX". These master files were
    # written by TeX Live's e-TeX; engine/etex/expected/etrip.diff lists how
    # ours may differ from them.
    "engine_etrip_tex": (_TEXLIVE_BASE, "etexdir/etrip/etrip.tex", "423b528b758e5831a1f4da8d6fd9a0b8cff938700d0cf2d5d6422fd34e67876e", "etrip.tex"),
    "engine_etrip_pl": (_TEXLIVE_BASE, "etexdir/etrip/etrip.pl", "93b38cc794f0c4a462667e25ef34a83552cbcdd62a42b10f739a431166525a79", "etrip.pl"),
    "engine_etrip2_in": (_TEXLIVE_BASE, "etexdir/etrip/etrip2.in", "cd4ee472910d02bb99e2b2c22c7f206189e020cbd01e1ed824afdbbb28e1b1bd", "etrip2.in"),
    "engine_etrip3_in": (_TEXLIVE_BASE, "etexdir/etrip/etrip3.in", "072af4c1fe8140f5f6d42b77c2a81432a933de7a00a1cc55053ce2f75b901c39", "etrip3.in"),
    "engine_etripin_log": (_TEXLIVE_BASE, "etexdir/etrip/etripin.log", "a91fb1e10d3c1201afc6405c7abce99c0014bfe0789595fb35feed11834ab177", "etripin.log"),
    "engine_etrip_log": (_TEXLIVE_BASE, "etexdir/etrip/etrip.log", "f25fab2d0d64503559beeb6dc39dd2c474be9c35731fcb8b9e057e5e438c083e", "etrip.log"),
    "engine_etrip_fot": (_TEXLIVE_BASE, "etexdir/etrip/etrip.fot", "bf52cf8d302d74a673ea3991f1707296245b723a1af0227c8147401b218df355", "etrip.fot"),
    "engine_etrip_typ": (_TEXLIVE_BASE, "etexdir/etrip/etrip.typ", "130c54a2f158fb434f1103e05cc9c289ad372104cd7794251d78a79e8f02db15", "etrip.typ"),
    "engine_etrip_out": (_TEXLIVE_BASE, "etexdir/etrip/etrip.out", "4e35f0380c9eb0c2b61e3398ad6e508632654a94c14ba760792a9ab994413aca", "etrip.out"),
}

def _engine_impl(_module_ctx):
    for repo, (base, url_path, sha, basename) in _FILES.items():
        http_file(
            name = repo,
            urls = ["{}/{}".format(base, url_path)],
            sha256 = sha,
            downloaded_file_path = basename,
        )
    latex_sources(name = "engine_latex_sources")
    pdftex_c_sources(name = "engine_pdftex_c")

engine = module_extension(
    implementation = _engine_impl,
    doc = "Fetches pinned real TeX-engine WEB sources as @engine_tangle_web / @engine_tangle_ch / @engine_pdftex_web / @engine_tex_web / @engine_mf_web.",
)
