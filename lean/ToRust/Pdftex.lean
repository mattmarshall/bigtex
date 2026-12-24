import Web.ToRust

-- The paths are those of //corpus, where Bazel puts the sources.
def main : IO UInt32 :=
  Web.emitRust "Tex" "corpus/pdftex.web"
    ["corpus/etex_standalone.ch", "corpus/pdftex_standalone.ch", "corpus/pdftex_newer.ch",
      "corpus/pdftex_external.ch",
      "corpus/wide.ch", "corpus/tex.ch", "corpus/names.ch", "corpus/pdftex_everyday.ch",
      "corpus/real.ch"]
