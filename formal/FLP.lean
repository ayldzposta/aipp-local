-- Closed drain phase: no registration, allocation, or arbitrary stuttering.
namespace AIpp.FLP
inductive Step : List Nat → List Nat → Prop where
  | pop : Step (i :: xs) xs
inductive Run : List Nat → List Nat → Nat → Prop where
  | nil : Run xs xs 0
  | cons : Step xs ys → Run ys zs n → Run xs zs (n+1)
def rank (xs : List Nat) : Nat := xs.length
theorem decreases (h : Step xs ys) : rank xs = rank ys + 1 := by
  cases h
  rfl
theorem terminalNoStep (h : Step [] ys) : False := by
  cases h
theorem progress (xs : List Nat) : xs = [] ∨ ∃ ys, Step xs ys := by
  cases xs with
  | nil => exact Or.inl rfl
  | cons i rest => exact Or.inr ⟨rest, Step.pop⟩
theorem drain (xs : List Nat) : Run xs [] xs.length := by
  induction xs with
  | nil => exact Run.nil
  | cons i rest ih => exact Run.cons Step.pop ih
theorem lifo (h : Step (i :: xs) ys) : ys = xs := by
  cases h
  rfl
theorem witness : Run [2,1] [] 2 := drain [2,1]
end AIpp.FLP
