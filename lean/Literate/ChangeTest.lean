/-
Tests for `Literate.Change`: the `@x`/`@y`/`@z` change-file patcher.
-/
import Literate.Change

open Literate

-- Single-line replacement.
private def src : String := "line1\nline2\nline3"
private def chg : String := "@x\nline2\n@y\nLINE2-NEW\n@z"
example : applyChangeFile src chg = "line1\nLINE2-NEW\nline3" := by native_decide

-- Multi-line match collapses to one replacement line.
private def src2 : String := "a\nb\nc\nd"
private def chg2 : String := "@x\nb\nc\n@y\nX\n@z"
example : applyChangeFile src2 chg2 = "a\nX\nd" := by native_decide

-- Preamble before @x and commentary after @z are ignored.
private def chg3 : String := "preamble\n@x\nb\nc\n@y\nX\n@z\ntrailing notes"
example : applyChangeFile src2 chg3 = "a\nX\nd" := by native_decide

-- Two changes apply in order.
private def src4 : String := "p\nq\nr\ns"
private def chg4 : String := "@x\nq\n@y\nQ\n@z\n@x\ns\n@y\nS\n@z"
example : applyChangeFile src4 chg4 = "p\nQ\nr\nS" := by native_decide

-- An empty change file leaves the source unchanged.
example : applyChangeFile "p\nq" "" = "p\nq" := by native_decide

-- No-changes identity, applied.
example (n : Nat) (src : List String) : applyChanges n [] src = src :=
  applyChanges_nil n src
