import Web.ToRust

-- The paths are those of //corpus, where Bazel puts the sources.
def main : IO UInt32 :=
  Web.emitRust "Tex" "corpus/tex.web"
    ["corpus/etex.ch", "corpus/etex_standalone.ch", "corpus/wide.ch", "corpus/trip.ch",
      "corpus/etex_trip.ch", "corpus/single.ch"]
