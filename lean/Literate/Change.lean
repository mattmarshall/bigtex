/-
The `@x`/`@y`/`@z` change-file algebra.

A WEB/CWEB change file is a line-based patch. Ignoring preamble and
inter-change commentary, it is a sequence of changes, each:

    @x
    <lines to match in the source>
    @y
    <replacement lines>
    @z

Applying it scans the source for each change's match-lines (a contiguous run,
in order) and replaces them with the replacement-lines. This is verbatim and
*line-oriented* — distinct from the `@`-token lexer used for tangle — so we
work at the `String`/line level.

This is the concrete path to `pdftex.web`: `tex.web` + `tex.ch` + `pdftex.ch`
applied in sequence yield the pdfTeX program source. It is a transform (no
round-trip); both passes are fuel-bounded for totality. `@x`/`@y`/`@z` are
recognized at the start of a line (the common form; `@@x`-escaping etc. is a
v0 simplification).
-/

namespace Literate

/-- One change: match these lines, replace with those. -/
structure Change where
  matchLines : List String
  replLines : List String
  deriving Repr, DecidableEq, Inhabited

/-- Split / join on newlines (the line view of a source). -/
def toLines (s : String) : List String := s.splitOn "\n"
def fromLines (ls : List String) : String := String.intercalate "\n" ls

/-- Lines up to (but excluding) the first line satisfying `p`, plus the rest
(including that line). -/
def spanUntil (p : String → Bool) : List String → List String × List String
  | [] => ([], [])
  | l :: ls => if p l then ([], l :: ls) else
      let (a, b) := spanUntil p ls
      (l :: a, b)

/-- Parse change-file lines into changes; preamble / inter-change text is
ignored. Fuel-bounded (one unit per line suffices). -/
def parseChanges : Nat → List String → List Change
  | 0, _ => []
  | _ + 1, [] => []
  | fuel + 1, l :: ls =>
      if l.startsWith "@x" then
        let (matchLines, r1) := spanUntil (·.startsWith "@y") ls
        let (replLines, r3) := spanUntil (·.startsWith "@z") (r1.drop 1)
        { matchLines := matchLines, replLines := replLines } :: parseChanges fuel (r3.drop 1)
      else
        parseChanges fuel ls

/-- Apply changes (in order) to source lines: replace each change's match-run
with its replacement. Unmatched changes are dropped (CWEB errors). -/
def applyChanges : Nat → List Change → List String → List String
  | 0, _, src => src
  | _ + 1, [], src => src
  | fuel + 1, c :: cs, src =>
      match c.matchLines.isPrefixOf? src with
      | some rest => c.replLines ++ applyChanges fuel cs rest
      | none =>
          match src with
          | [] => []
          | l :: ls => l :: applyChanges fuel (c :: cs) ls

/-- Apply a change-file string to a source string. -/
def applyChangeFile (source change : String) : String :=
  let srcLines := toLines source
  let chs := parseChanges ((toLines change).length + 1) (toLines change)
  fromLines (applyChanges (chs.length + srcLines.length + 1) chs srcLines)

/-- Is `sub` a contiguous block (infix) of `l`? Used to check that a change's
replacement lines actually landed in the output. -/
def isInfixBlock (sub : List String) : List String → Bool
  | [] => sub.isPrefixOf []
  | x :: t => sub.isPrefixOf (x :: t) || isInfixBlock sub t

/-- No changes leaves the source untouched. -/
theorem applyChanges_nil (n : Nat) (src : List String) :
    applyChanges n [] src = src := by
  cases n <;> rfl

end Literate
