/-
The `literate` CLI — a runnable front-end over the dep-free `Literate` engine.

  literate tangle        <web> [change.ch ...]   # apply changes, then tangle → stdout
  literate apply-changes <web> [change.ch ...]   # apply changes → stdout
  literate sections      <web>                   # print the section count

Bazel rules (`web_tangle` / `web_apply_changes`) invoke this; see web.bzl.
-/
import Literate.Program
import Literate.Change

open Literate

/-- Fuel ceiling for whole-file tangle/expand (cheap; Nat). -/
private def bigFuel : Nat := 100000000

/-- Apply a sequence of change files to a source, in order. -/
private def applyAll (src : String) : List String → IO String
  | [] => pure src
  | cf :: rest => do
      let ch ← IO.FS.readFile cf
      applyAll (applyChangeFile src ch) rest

def main (args : List String) : IO UInt32 := do
  match args with
  | "tangle" :: web :: changeFiles => do
      let src ← applyAll (← IO.FS.readFile web) changeFiles
      IO.print (tangleProgram bigFuel src)
      pure 0
  | "apply-changes" :: web :: changeFiles => do
      let src ← applyAll (← IO.FS.readFile web) changeFiles
      IO.print src
      pure 0
  | ["sections", web] => do
      let src ← IO.FS.readFile web
      IO.println s!"{(parse (lex src)).sections.length}"
      pure 0
  | _ => do
      IO.eprintln
        "usage: literate (tangle|apply-changes) <web> [change.ch ...] | sections <web>"
      pure 1
