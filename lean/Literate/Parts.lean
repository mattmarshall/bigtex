/-
Decomposing a section body into its parts — phase 2, on top of `Literate.Lexer`.

Within a section (the tokens after its `@ `/`@*` begin), CWEB content runs:
leading TeX commentary, then a "middle" of `@d`/`@f`/`@s` definitions, then an
optional `@c`/`@p` code part. Per `ctangle.w`:

    ccode['d']=ccode['D']=definition;
    ccode['f']=ccode['F']=ccode['s']=ccode['S']=format_code;
    ccode['c']=ccode['C']=ccode['p']=ccode['P']=begin_C;

So we split the body on those single-character part-introducing escapes — the
exact same right-to-left structural recursion as `Literate.parse` (limbo+sections),
with a different boundary predicate. The round-trip theorem follows the same
one-line induction.

Scope note: this is a *context-free* split. A named code part `@<name@>=`
(which begins with `@<`, not `@c`) is left to the module-reference phase, and
a stray `@d` inside `@=verbatim@>`/`@<name@>` would over-split — but `flatten`
still reconstructs the input exactly, so the round-trip law is unaffected.
-/
import Literate.Lexer

namespace Literate

/-- Is `c` a part-introducing escape char: a definition (`d`), format (`f`/`s`)
or code (`c`/`p`) marker (either case)? -/
def isPartIntro (c : Char) : Bool :=
  c == 'd' || c == 'D' || c == 'f' || c == 'F' || c == 's' || c == 'S' ||
    c == 'c' || c == 'C' || c == 'p' || c == 'P'

/-- One part of a section body: its introducing escape char + token body. -/
structure Part where
  intro : Char
  body : List Tok
  deriving DecidableEq, Repr, Inhabited

/-- A decomposed section body: leading TeX commentary + the parts. -/
structure Body where
  tex : List Tok
  parts : List Part
  deriving DecidableEq, Repr, Inhabited

/-- Tokens of one part: its introducing escape followed by the body. -/
def Part.toToks (p : Part) : List Tok := Tok.esc p.intro :: p.body

/-- Flatten parts back to a token stream. -/
def flattenParts : List Part → List Tok
  | [] => []
  | p :: ps => p.toToks ++ flattenParts ps

/-- Flatten a decomposed body back to its token stream. -/
def flattenBody (b : Body) : List Tok := b.tex ++ flattenParts b.parts

/-- Split a section body into TeX commentary + parts. Right-to-left structural
recursion (cf. `Literate.parse`): a part-introducing head opens a new first part
whose body is the tail-parse's former TeX run. -/
def parseBody : List Tok → Body
  | [] => { tex := [], parts := [] }
  | h :: rest =>
      let w := parseBody rest
      match h with
      | .esc c =>
          if isPartIntro c then
            { tex := [], parts := { intro := c, body := w.tex } :: w.parts }
          else
            { tex := h :: w.tex, parts := w.parts }
      | .lit _ =>
          { tex := h :: w.tex, parts := w.parts }

/-- Round-trip: decomposing a body then flattening recovers the tokens. -/
theorem flattenBody_parseBody (ts : List Tok) : flattenBody (parseBody ts) = ts := by
  induction ts with
  | nil => rfl
  | cons h rest ih =>
    cases h with
    | lit c => simpa [parseBody, flattenBody, flattenParts] using congrArg (Tok.lit c :: ·) ih
    | esc c =>
      by_cases hc : isPartIntro c
      · simp only [parseBody, hc, ↓reduceIte, flattenBody, flattenParts, Part.toToks]
        simpa [flattenBody] using congrArg (Tok.esc c :: ·) ih
      · simp only [parseBody, hc, flattenBody]
        simpa [flattenBody] using congrArg (Tok.esc c :: ·) ih

end Literate
