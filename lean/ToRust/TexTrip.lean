import Web.ToRust

-- The paths are those of //corpus, where Bazel puts the sources.
def main : IO UInt32 :=
  Web.emitRust "Tex" "corpus/tex.web" ["corpus/wide.ch", "corpus/trip.ch", "corpus/single.ch"]
