import Web.ToRust

-- The paths are those of //corpus, where Bazel puts the sources.
def main : IO UInt32 := Web.emitRust "Gftype" "corpus/gftype.web" ["corpus/gftype.ch"]
