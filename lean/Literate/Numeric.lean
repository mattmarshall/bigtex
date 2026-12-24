/-
WEB numeric-macro constant folding.

A WEB definition `@d name = formula` is *numeric* when the formula evaluates to
an integer: a constant (decimal, WEB octal `@'…`, or hex `@"…`), a reference to
another numeric macro, or such combined by `+ - *` / `div` / `mod` and parens
(with unary sign). tangle evaluates these at tangle time and substitutes the
integer — e.g. `@d tab_mark=@'11` folds to `9`, and a chain like
`@d sign_val=num_or_id+2` … `@d unbreakable=sign_val_val+1` resolves by
iterating to a fixed point.

`foldNumericMacros` computes those values (fixed-point over the macro list) and
rewrites each numeric macro's body to its decimal value, so the ordinary
`@d` expansion (`Literate.Macro`) then splices the folded number. Macros whose
bodies aren't purely numeric (string/parametric macros, `others:` idioms, …)
are left untouched. Self-contained (Lean core only), like the rest of the model.
-/
import Literate.Macro

namespace Literate

/-- A numeric environment: macro name → its integer value. -/
abbrev NumEnv := List (List Char × Int)

private def isOctDigit (c : Char) : Bool := decide ('0' ≤ c ∧ c ≤ '7')
private def isHexDigit (c : Char) : Bool :=
  c.isDigit || decide ('a' ≤ c ∧ c ≤ 'f') || decide ('A' ≤ c ∧ c ≤ 'F')

/-- Value of a hex/decimal/octal digit char (0 for non-digits). -/
private def digitVal (c : Char) : Nat :=
  if c.isDigit then c.toNat - '0'.toNat
  else if decide ('a' ≤ c ∧ c ≤ 'f') then c.toNat - 'a'.toNat + 10
  else if decide ('A' ≤ c ∧ c ≤ 'F') then c.toNat - 'A'.toNat + 10
  else 0

private def digitsToNat (base : Nat) (cs : List Char) : Nat :=
  cs.foldl (fun a c => a * base + digitVal c) 0

/-- Take a maximal run of `lit` chars satisfying `p`; returns the chars + rest. -/
private def takeLitsWhile (p : Char → Bool) : List Tok → List Char × List Tok
  | Tok.lit c :: rest =>
      if p c then let (cs, r) := takeLitsWhile p rest; (c :: cs, r)
      else ([], Tok.lit c :: rest)
  | ts => ([], ts)

mutual
  /-- additive level: term (('+'|'-') term)* -/
  def evalExpr (env : NumEnv) : Nat → List Tok → Option (Int × List Tok)
    | 0, _ => none
    | fuel + 1, ts =>
        match evalTerm env fuel ts with
        | none => none
        | some (v, rest) => evalExprTail env fuel v rest

  def evalExprTail (env : NumEnv) : Nat → Int → List Tok → Option (Int × List Tok)
    | 0, v, ts => some (v, ts)
    | fuel + 1, v, ts =>
        match dropWs ts with
        | Tok.lit '+' :: rest =>
            match evalTerm env fuel rest with
            | some (w, r) => evalExprTail env fuel (v + w) r
            | none => none
        | Tok.lit '-' :: rest =>
            match evalTerm env fuel rest with
            | some (w, r) => evalExprTail env fuel (v - w) r
            | none => none
        | _ => some (v, ts)

  /-- multiplicative level: factor (('*'|`div`|`mod`) factor)* -/
  def evalTerm (env : NumEnv) : Nat → List Tok → Option (Int × List Tok)
    | 0, _ => none
    | fuel + 1, ts =>
        match evalFactor env fuel ts with
        | none => none
        | some (v, rest) => evalTermTail env fuel v rest

  def evalTermTail (env : NumEnv) : Nat → Int → List Tok → Option (Int × List Tok)
    | 0, v, ts => some (v, ts)
    | fuel + 1, v, ts =>
        match dropWs ts with
        | Tok.lit '*' :: rest =>
            match evalFactor env fuel rest with
            | some (w, r) => evalTermTail env fuel (v * w) r
            | none => none
        | ds =>
            match takeIdent ds with
            | (['d', 'i', 'v'], rest) =>
                match evalFactor env fuel rest with
                | some (w, r) => if w == 0 then none else evalTermTail env fuel (v / w) r
                | none => none
            | (['m', 'o', 'd'], rest) =>
                match evalFactor env fuel rest with
                | some (w, r) => if w == 0 then none else evalTermTail env fuel (v % w) r
                | none => none
            | _ => some (v, ts)

  /-- atom: unary sign | '(' expr ')' | octal `@'` | hex `@"` | decimal | ref -/
  def evalFactor (env : NumEnv) : Nat → List Tok → Option (Int × List Tok)
    | 0, _ => none
    | fuel + 1, ts =>
        match dropWs ts with
        | Tok.lit '-' :: rest =>
            match evalFactor env fuel rest with
            | some (v, r) => some (-v, r)
            | none => none
        | Tok.lit '+' :: rest => evalFactor env fuel rest
        | Tok.lit '(' :: rest =>
            match evalExpr env fuel rest with
            | some (v, r) =>
                match dropWs r with
                | Tok.lit ')' :: r' => some (v, r')
                | _ => none
            | none => none
        | Tok.esc '\'' :: rest =>
            let (cs, r) := takeLitsWhile isOctDigit rest
            if cs.isEmpty then none else some (Int.ofNat (digitsToNat 8 cs), r)
        | Tok.esc '"' :: rest =>
            let (cs, r) := takeLitsWhile isHexDigit rest
            if cs.isEmpty then none else some (Int.ofNat (digitsToNat 16 cs), r)
        -- Pascal string-as-char-code: `"X"` represents `ord X`.
        -- WEB uses this idiom heavily in token-table definitions —
        -- e.g. `@d zero_token = other_token + "0"`. Without
        -- folding this, `zero_token` doesn't reduce to an integer,
        -- so when it's later referenced as `cur_tok - zero_token`,
        -- the literal `other_token + "0"` gets substituted in
        -- place — and the subtraction wrongly distributes only
        -- over the first term, producing `(cur_tok - 3072) + 48`
        -- instead of `cur_tok - 3120`. That's how scan_int's
        -- digit-accumulator returned 97 for input "1" in phase
        -- 2.d.30's TRIP test.
        | Tok.lit '"' :: Tok.lit c :: Tok.lit '"' :: r =>
            some (Int.ofNat c.toNat, r)
        | Tok.lit c :: rest =>
            if c.isDigit then
              let (cs, r) := takeLitsWhile (·.isDigit) (Tok.lit c :: rest)
              some (Int.ofNat (digitsToNat 10 cs), r)
            else if isIdentStart c then
              let (cs, r) := takeIdent (Tok.lit c :: rest)
              match env.find? (fun e => e.1 == cs) with
              | some e => some (e.2, r)
              | none => none
            else none
        | _ => none
end

/-- Evaluate a non-parametric macro body as a numeric formula (must consume all
tokens). Returns the integer value, or `none` if it isn't purely numeric. -/
def evalNumericBody (env : NumEnv) (m : Macro) : Option Int :=
  if m.params then none
  else match evalExpr env (m.body.length + 8) m.body with
    | some (v, rest) => if (dropWs rest).isEmpty then some v else none
    | none => none

/-- One folding round: add every newly-evaluable numeric macro to the env. -/
def foldRound (ms : List Macro) (env : NumEnv) : NumEnv :=
  ms.foldl (fun e m =>
    if e.any (fun x => x.1 == m.name) then e
    else match evalNumericBody e m with
      | some v => (m.name, v) :: e
      | none => e) env

/-- Iterate folding rounds to a fixed point (resolves forward/chained refs). -/
def foldFix : Nat → List Macro → NumEnv → NumEnv
  | 0, _, env => env
  | fuel + 1, ms, env =>
      let env' := foldRound ms env
      if env'.length == env.length then env else foldFix fuel ms env'

/-- The numeric environment of a macro list (name → folded value). -/
def numericEnv (ms : List Macro) : NumEnv := foldFix (ms.length + 1) ms []

private def intToToks (v : Int) : List Tok := (toString v).toList.map Tok.lit

/-- Rewrite each numeric macro's body to its decimal value; leave the rest. -/
def foldNumericMacros (ms : List Macro) : List Macro :=
  let env := numericEnv ms
  ms.map (fun m =>
    match env.find? (fun e => e.1 == m.name) with
    | some e => { m with body := intToToks e.2, params := false }
    | none => m)

end Literate
