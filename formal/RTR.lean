namespace AIpp.RTR
-- Closed fuel model: a tick consumes one unit; rejection consumes none.
inductive State where
  | running : Nat → Nat → State
  | failed : Nat → State
inductive Step : State → State → Prop where
  | tick : Step (.running (n+1) d) (.running n (d+1))
  | reject : Step (.running 0 d) (.failed d)
def budget : State → Nat
  | .running n _ => n
  | .failed _ => 0
def count : State → Nat
  | .running n d => n+d
  | .failed d => d
inductive Run : State → State → Prop where
  | nil : Run s s
  | cons : Step s t → Run t u → Run s u
theorem conservation (h : Step s t) : count s = count t := by
  cases h with
  | tick => exact (Nat.succ_add _ _).trans (Nat.add_succ _ _).symm
  | reject => exact Nat.zero_add _
theorem history (h : Run s t) : count s = count t := by
  induction h with
  | nil => rfl
  | cons hs _ ih => exact (conservation hs).trans ih
theorem monotone (h : Step s t) : budget t ≤ budget s := by
  cases h with
  | tick => exact Nat.le_succ _
  | reject => exact Nat.le_refl _
theorem historyBudget (h : Run s t) : budget t ≤ budget s := by
  induction h with
  | nil => exact Nat.le_refl _
  | cons hs _ ih => exact Nat.le_trans ih (monotone hs)
theorem failedNoStep (h : Step (.failed d) t) : False := by cases h
theorem zeroNoTick (h : Step (.running 0 d) (.running n k)) : False := by cases h
theorem rejectCount (h : Step (.running n d) (.failed k)) : d = k := by cases h; rfl
theorem rejectBudget (h : Step (.running n d) (.failed k)) : n = 0 := by cases h; rfl
theorem positiveNoReject (h : Step (.running (n+1) d) (.failed k)) : False :=
  Nat.noConfusion (rejectBudget h)
theorem tickBudget (h : Step (.running n d) (.running m k)) : n = m+1 := by cases h; rfl
theorem tickCount (h : Step (.running n d) (.running m k)) : k = d+1 := by cases h; rfl
theorem drain (n d : Nat) : Run (.running n d) (.failed (d+n)) := by
  induction n generalizing d with
  | zero => exact Run.cons Step.reject Run.nil
  | succ n ih =>
    have h := ih (d+1)
    have e : (d+1)+n = d+(n+1) := (Nat.succ_add d n).trans (Nat.add_succ d n).symm
    rw [e] at h
    exact Run.cons Step.tick h
-- Abstract transaction: rejected request preserves committed state.
inductive Tx : Nat → Nat → Bool → Nat → Prop where
  | commit : Tx old request true (old+request)
  | reject : Tx old request false old
theorem rollback (h : Tx old request false after) : after = old := by cases h; rfl
theorem commitCharge (h : Tx old request true after) : after = old+request := by cases h; rfl
theorem rejectedSequence (h : Tx old a false mid) (k : Tx mid b false after) : after = old := (rollback k).trans (rollback h)
theorem witness : Run (.running 1 0) (.failed 1) := Run.cons Step.tick (Run.cons Step.reject Run.nil)
end AIpp.RTR
