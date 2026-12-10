namespace AIpp.PLR
-- Closed workload: each job has a finite number of work units, then retires.
inductive Step : List Nat → List Nat → Prop where
  | work : Step (Nat.succ n :: xs) (n :: xs)
  | retire : Step (0 :: xs) xs

def rank : List Nat → Nat
  | [] => 0
  | n :: xs => rank xs + n + 1

inductive Run : List Nat → List Nat → Nat → Prop where
  | nil : Run xs xs 0
  | cons : Step xs ys → Run ys zs n → Run xs zs (Nat.succ n)

theorem decreases (h : Step xs ys) : rank xs = Nat.succ (rank ys) := by
  cases h <;> rfl

theorem progress (xs : List Nat) : xs = [] ∨ ∃ ys, Step xs ys := by
  cases xs with
  | nil => exact Or.inl rfl
  | cons n rest =>
    cases n with
    | zero => exact Or.inr ⟨rest, Step.retire⟩
    | succ n => exact Or.inr ⟨n :: rest, Step.work⟩

theorem terminalNoStep (h : Step [] ys) : False := by
  cases h

private def next : List Nat → List Nat
  | [] => []
  | 0 :: xs => xs
  | Nat.succ n :: xs => n :: xs

private theorem stepNext (h : Step xs ys) : next xs = ys := by
  cases h <;> rfl

theorem deterministic (h : Step xs ys) (k : Step xs zs) : ys = zs :=
  (stepNext h).symm.trans (stepNext k)

theorem historyRank (h : Run xs ys n) : rank xs = rank ys + n := by
  induction h with
  | nil => rfl
  | cons hs _ ih =>
    exact (decreases hs).trans (congrArg Nat.succ ih)

theorem exactDrain (xs : List Nat) : Run xs [] (rank xs) := by
  induction xs with
  | nil => exact Run.nil
  | cons n rest ih =>
    induction n with
    | zero => exact Run.cons Step.retire ih
    | succ n prev => exact Run.cons Step.work prev

theorem terminalExact (h : Run xs [] n) : rank xs = n := by
  exact (historyRank h).trans (Nat.zero_add n)

theorem zeroRank (xs : List Nat) (h : rank xs = 0) : xs = [] := by
  cases xs with
  | nil => rfl
  | cons n rest => cases h

theorem noStutter (h : Step xs xs) : False := by
  exact (Nat.ne_of_lt (Nat.lt_succ_self (rank xs))) (decreases h)

theorem witness : Run [2,1] [] 5 := exactDrain [2,1]
end AIpp.PLR
