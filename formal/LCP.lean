-- Scoped single-registration history and finite ledger model.
namespace AIpp.LCP
open AIpp.FSS

def terminal : Life → Prop
  | .completed | .interrupted | .aborted => True
  | _ => False

def rank : Life → Nat
  | .registered => 0
  | .executing => 1
  | _ => 2

theorem rankIncreases (h : LifeStep x y) : rank x < rank y := by
  cases h <;> decide

theorem terminalNoStep (h : terminal x) (s : LifeStep x y) : False := by
  cases s <;> exact h

inductive History : Life → Life → Nat → Prop where
  | nil : History x x 0
  | cons : LifeStep x y → History y z n → History x z (n + 1)

theorem historyBound (h : History x y n) : rank x + n ≤ rank y := by
  induction h with
  | nil => simp
  | cons step rest ih =>
    have hs := rankIncreases step
    omega

theorem registrationBound (h : History .registered y n) : n ≤ 2 := by
  have hb := historyBound h
  cases y <;> simp [rank] at hb <;> omega

theorem noReturnToRegistered (h : History .registered .registered n) : n = 0 := by
  have hb := historyBound h
  simp [rank] at hb
  omega

theorem terminalHistory (ht : terminal x) (h : History x y n) : n = 0 ∧ x = y := by
  cases h with
  | nil => exact ⟨rfl, rfl⟩
  | cons step rest => exact False.elim (terminalNoStep ht step)

-- IDs are positional indices, never removed; newest registration is appended.
abbrev Ledger := List Life

def register (l : Ledger) : Ledger := l ++ [.registered]

def freshId (l : Ledger) : Nat := l.length

theorem fresh (l : Ledger) (i : Nat) (h : i < l.length) : i ≠ freshId l := by
  unfold freshId
  omega

theorem registerCount (l : Ledger) : (register l).length = l.length + 1 := by
  simp [register]

-- A single existing entry changes, with all other entries unchanged.
inductive Update : Ledger → Ledger → Prop where
  | here : LifeStep x y → Update (x :: xs) (y :: xs)
  | there : Update xs ys → Update (x :: xs) (x :: ys)

theorem updateCount (h : Update l r) : l.length = r.length := by
  induction h with
  | here => rfl
  | there _ ih => simp [ih]

inductive Run : Ledger → Nat → Prop where
  | initial : Run [] 0
  | push : Run l n → Run (register l) (n + 1)
  | change : Run l n → Update l r → Run r n

theorem conservation (h : Run l n) : l.length = n := by
  induction h with
  | initial => rfl
  | push _ ih => rw [registerCount, ih]
  | change _ step ih => exact (updateCount step).symm.trans ih

-- LIFO is only a local stack rule, not yet coupled to the ledger.
inductive Dispatch : List Nat → Nat → List Nat → Prop where
  | top : Dispatch (i :: rest) i rest

theorem dispatchTop (h : Dispatch xs i ys) : xs = i :: ys := by
  cases h
  rfl
end AIpp.LCP
