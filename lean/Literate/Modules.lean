/-
Module (section) names — phase 3, on top of `Literate.Lexer`.

CWEB names are written `@<Name@>` (or `@(file@>`), per `ctangle.w`:
`ccode['<']=ccode['(']=section_name`. A trailing `=` (`@<Name@>=`) marks the
*definition* of a named code part; without it, `@<Name@>` is a *reference* to
be expanded by tangle. This phase scans a token stream into `Node`s — plain
tokens or recognized module names — distinguishing definition from reference,
and round-trips.

Unlike the earlier split phases this is a *bracketed* span (open `@<`/`@(`,
close `@>`), so we scan left-to-right with explicit fuel (clean structural
termination). The round-trip law holds for *any* fuel: the out-of-fuel case
degrades to all-plain-tokens, which is itself lossless.
-/
import Literate.Lexer

namespace Literate

/-- A scanned token: an ordinary token, or a module name.

`modname o name defn` reconstructs as `@o` + `name` + `@>` + (`=` if `defn`),
where `o ∈ {'<','('}` is the opener char and `defn` marks a `@<…@>=`
definition. -/
inductive Node where
  | tok : Tok → Node
  | modname (opener : Char) (name : List Tok) (defn : Bool) : Node
  deriving DecidableEq, Repr, Inhabited

/-- Closing tokens of a module name: `@>` plus an optional `=` (definition). -/
def closeToks (defn : Bool) : List Tok :=
  Tok.esc '>' :: (if defn then [Tok.lit '='] else [])

/-- Tail-recursive accumulator for `spanToClose` — keeps the WHOLE scan stack
flat so we don't blow on real engine sources (`pdftex.web` is 1.5 MB / 40 K
lines). Accumulates the prefix `name` in reverse. `partial` because Lean's
structural-recursion checker can't see through the nested `match` to prove
termination; the logical spec below proves it (induction on `ts.length`). -/
partial def spanToCloseAcc : List Tok → List Tok → Option (List Tok × Bool × List Tok)
  | [], _ => none
  | tk :: rest, acc =>
      if tk = Tok.esc '>' then
        match rest with
        | Tok.lit '=' :: rest' => some (acc.reverse, true, rest')
        | _ => some (acc.reverse, false, rest)
      else
        spanToCloseAcc rest (tk :: acc)

def spanToCloseTR (ts : List Tok) : Option (List Tok × Bool × List Tok) :=
  spanToCloseAcc ts []

/-- Scan tokens after an opener up to the first `@>`. Returns the name tokens,
whether a `=` immediately follows (definition), and the remaining tokens.
`none` if there is no closing `@>`. (Logical spec carrying `spanToClose_sound`;
compiled via the tail-recursive `spanToCloseTR`.) -/
@[implemented_by spanToCloseTR]
def spanToClose : List Tok → Option (List Tok × Bool × List Tok)
  | [] => none
  | tk :: rest =>
      if tk = Tok.esc '>' then
        match rest with
        | Tok.lit '=' :: rest' => some ([], true, rest')
        | _ => some ([], false, rest)
      else
        match spanToClose rest with
        | some (name, defn, rest') => some (tk :: name, defn, rest')
        | none => none

/-- `spanToClose` accounts for exactly the tokens it consumed. -/
theorem spanToClose_sound :
    ∀ {ts name defn rest'}, spanToClose ts = some (name, defn, rest') →
      name ++ closeToks defn ++ rest' = ts := by
  intro ts
  induction ts with
  | nil => intro name defn rest' h; simp [spanToClose] at h
  | cons tk rest ih =>
    intro name defn rest' h
    simp only [spanToClose] at h
    by_cases ht : tk = Tok.esc '>'
    · subst ht
      rw [if_pos rfl] at h
      split at h <;>
        · simp only [Option.some.injEq, Prod.mk.injEq] at h
          obtain ⟨rfl, rfl, rfl⟩ := h
          simp_all [closeToks]
    · rw [if_neg ht] at h
      cases hs : spanToClose rest with
      | none => rw [hs] at h; simp at h
      | some v =>
        obtain ⟨n, d, r⟩ := v
        rw [hs] at h
        simp only [Option.some.injEq, Prod.mk.injEq] at h
        obtain ⟨rfl, rfl, rfl⟩ := h
        simp [List.cons_append, ih hs]

/-- Reconstruct the token stream from scanned nodes. -/
def flattenNodes : List Node → List Tok
  | [] => []
  | .tok t :: ns => t :: flattenNodes ns
  | .modname o name defn :: ns => Tok.esc o :: (name ++ closeToks defn ++ flattenNodes ns)

/-- Scan a token stream into nodes, recognizing `@<…@>` / `@(…@>` names.
`fuel` bounds the recursion; `scanAll` supplies enough. -/
def scan : Nat → List Tok → List Node
  | 0, ts => ts.map Node.tok
  | _ + 1, [] => []
  | n + 1, Tok.esc o :: rest =>
      if o = '<' ∨ o = '(' then
        match spanToClose rest with
        | some (name, defn, rest') => Node.modname o name defn :: scan n rest'
        | none => Node.tok (Tok.esc o) :: scan n rest
      else
        Node.tok (Tok.esc o) :: scan n rest
  | n + 1, t :: rest => Node.tok t :: scan n rest

/-- Tail-recursive scanner — used as `scanAll`'s compiled implementation so
whole-file inputs (e.g. pdftex.web at 40 K lines) don't blow the stack.
`partial` for the same reason as `spanToCloseAcc`: the structural-recursion
checker can't see through `spanToClose`'s output to prove `rest'.length <`. -/
partial def scanAcc : List Tok → List Node → List Node
  | [], acc => acc.reverse
  | Tok.esc o :: rest, acc =>
      if o = '<' ∨ o = '(' then
        match spanToClose rest with
        | some (name, defn, rest') => scanAcc rest' (Node.modname o name defn :: acc)
        | none => scanAcc rest (Node.tok (Tok.esc o) :: acc)
      else
        scanAcc rest (Node.tok (Tok.esc o) :: acc)
  | t :: rest, acc => scanAcc rest (Node.tok t :: acc)

def scanAllTR (ts : List Tok) : List Node := scanAcc ts []

/-- Scan with sufficient fuel (one unit per token). The logical spec carries
the round-trip theorem (`flattenNodes_scanAll`); the compiled implementation
runs the stack-safe `scanAllTR`. -/
@[implemented_by scanAllTR]
def scanAll (ts : List Tok) : List Node := scan ts.length ts

theorem flattenNodes_map_tok (ts : List Tok) :
    flattenNodes (ts.map Node.tok) = ts := by
  induction ts with
  | nil => rfl
  | cons t ts ih => simp [flattenNodes, ih]

/-- Round-trip for any fuel: scanning then flattening recovers the tokens. -/
theorem flattenNodes_scan (fuel : Nat) (ts : List Tok) :
    flattenNodes (scan fuel ts) = ts := by
  induction fuel generalizing ts with
  | zero => simpa [scan] using flattenNodes_map_tok ts
  | succ n ih =>
    match ts with
    | [] => rfl
    | Tok.lit c :: rest => simp [scan, flattenNodes, ih]
    | Tok.esc o :: rest =>
        simp only [scan]
        split
        · -- opener `@<` / `@(`
          split
          · next name defn rest' hsp =>
              simp only [flattenNodes, ih rest', spanToClose_sound hsp]
          · simp [flattenNodes, ih]
        · simp [flattenNodes, ih]

/-- `scanAll` round-trips. -/
theorem flattenNodes_scanAll (ts : List Tok) : flattenNodes (scanAll ts) = ts :=
  flattenNodes_scan _ ts

/-- Whole-string round-trip through scanning. -/
theorem print_flattenNodes_scanAll_lex (s : String) :
    print (flattenNodes (scanAll (lex s))) = s := by
  rw [flattenNodes_scanAll, print_lex]

/-- Is this node a module *reference* (a use, `@<…@>` with no `=`)? -/
def Node.isRef : Node → Bool
  | .modname _ _ defn => !defn
  | _ => false

/-- Is this node a module *definition* (`@<…@>=`)? -/
def Node.isDef : Node → Bool
  | .modname _ _ defn => defn
  | _ => false

/-- The name tokens of a module node, if any. -/
def Node.name? : Node → Option (List Tok)
  | .modname _ name _ => some name
  | _ => none

end Literate
