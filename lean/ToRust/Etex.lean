import Web.ToRust

-- The paths are those of //corpus, where Bazel puts the sources.
def main : IO UInt32 :=
  Web.emitRust "Tex" "corpus/tex.web"
    ["corpus/etex.ch", "corpus/etex_standalone.ch", "corpus/tex_external.ch", "corpus/wide.ch",
      "corpus/tex.ch", "corpus/names.ch", "corpus/real.ch"]
