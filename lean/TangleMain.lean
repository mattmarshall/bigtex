import Web.Tangle

/-- `tangle FILE.web OUT.p OUT.pool`: write the Pascal tokens, one per line. -/
def main (args : List String) : IO UInt32 := do
  let [web, out, pool] := args | IO.eprintln "usage: tangle FILE.web OUT.p OUT.pool"; return 2
  match Web.tangle (← IO.FS.readFile web) with
  | .error e => IO.eprintln s!"{web}: {e}"; return 1
  | .ok t =>
      let h ← IO.FS.Handle.mk out .write
      for k in t.tokens do
        h.putStrLn (if k.kind == .str then "'" ++ k.text.replace "'" "''" ++ "'" 
          else if k.kind == .num then toString k.val else k.text)
      IO.FS.writeFile pool t.pool.render
      return 0
