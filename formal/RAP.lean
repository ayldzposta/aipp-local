-- Aggregate portable-unit model; not an extraction of the Rust allocator.
namespace AIpp.RAP
open AIpp.FSS
structure Account where
  committed : Nat
  live : Nat
  reclaimed : Nat
  deriving DecidableEq

def Balanced (a : Account) : Prop := a.committed = a.live + a.reclaimed
def Fits (a : Account) (u budget : Nat) : Prop := a.live + u ≤ budget
def commit (a : Account) (u : Nat) : Account :=
  ⟨a.committed + u, a.live + u, a.reclaimed⟩
def reclaim (a : Account) (u : Nat) : Account :=
  ⟨a.committed, a.live - u, a.reclaimed + u⟩
def attempt (a : Account) (u budget : Nat) : Account :=
  if a.live + u ≤ budget then commit a u else a

inductive Step (budget : Nat) : Account → Account → Prop where
  | allocate (a : Account) (u : Nat) : Fits a u budget → Step budget a (commit a u)
  | collect (a : Account) (u : Nat) : u ≤ a.live → Step budget a (reclaim a u)
  | reject (a : Account) (u : Nat) : ¬ Fits a u budget → Step budget a a
inductive Run (budget : Nat) : Account → Account → Prop where
  | nil (a : Account) : Run budget a a
  | cons : Step budget a b → Run budget b c → Run budget a c

theorem positiveCost (p e : Nat) : 0 < portableUnits p e := by
  unfold portableUnits
  omega

theorem commitBalanced (a : Account) (u : Nat) (h : Balanced a) :
    Balanced (commit a u) := by
  simp only [Balanced, commit] at *
  omega

theorem reclaimBalanced (a : Account) (u : Nat) (h : Balanced a)
    (hu : u ≤ a.live) : Balanced (reclaim a u) := by
  simp only [Balanced, reclaim] at *
  omega

theorem stepBalanced (h : Step budget a b) (ha : Balanced a) : Balanced b := by
  cases h with
  | allocate u hf => exact commitBalanced _ u ha
  | collect u hu => exact reclaimBalanced _ u ha hu
  | reject u hf => exact ha

theorem runBalanced (h : Run budget a b) : Balanced a → Balanced b := by
  induction h with
  | nil => exact fun ha => ha
  | cons hs _ ih => exact fun ha => ih (stepBalanced hs ha)

theorem stepBudget (h : Step budget a b) (ha : a.live ≤ budget) : b.live ≤ budget := by
  cases h with
  | allocate u hf => exact hf
  | collect u hu => simp only [reclaim]; omega
  | reject u hf => exact ha

theorem runBudget (h : Run budget a b) : a.live ≤ budget → b.live ≤ budget := by
  induction h with
  | nil => exact fun ha => ha
  | cons hs _ ih => exact fun ha => ih (stepBudget hs ha)

theorem exactBudget (a : Account) (u : Nat) :
    attempt a u (a.live + u) = commit a u := by
  simp [attempt]

theorem insufficientBudget (a : Account) (u budget : Nat)
    (h : budget < a.live + u) : attempt a u budget = a := by
  unfold attempt
  exact if_neg (by omega)

theorem pressureReject (a : Account) (r u budget : Nat)
    (h : budget < (reclaim a r).live + u) :
    attempt (reclaim a r) u budget = reclaim a r :=
  insufficientBudget (reclaim a r) u budget h

theorem pressureCommit (a : Account) (r u budget : Nat)
    (ha : Balanced a) (hr : r ≤ a.live)
    (hf : Fits (reclaim a r) u budget) :
    Balanced (attempt (reclaim a r) u budget) := by
  unfold Fits at hf
  rw [attempt, if_pos hf]
  exact commitBalanced _ _ (reclaimBalanced a r ha hr)

theorem attemptBalanced (a : Account) (u budget : Nat) (ha : Balanced a) :
    Balanced (attempt a u budget) := by
  unfold attempt
  split
  · exact commitBalanced _ u ha
  · exact ha
end AIpp.RAP
