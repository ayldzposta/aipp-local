namespace AIpp.ECFR
inductive Mode where
  | normal | unwind | finished | unhandled | aborted
structure State where
  pending : Nat
  dispatched : Nat
  mode : Mode
inductive Step : State → State → Prop where
  | normalDispatch : Step ⟨n+1,d,.normal⟩ ⟨n,d+1,.normal⟩
  | unwindDispatch : Step ⟨n+1,d,.unwind⟩ ⟨n,d+1,.unwind⟩
  | panic : Step ⟨n,d,.normal⟩ ⟨n,d,.unwind⟩
  | finish : Step ⟨0,d,.normal⟩ ⟨0,d,.finished⟩
  | unhandled : Step ⟨0,d,.unwind⟩ ⟨0,d,.unhandled⟩
  | abort : Step ⟨n,d,.unwind⟩ ⟨n,d,.aborted⟩
def count (s : State) := s.pending + s.dispatched
inductive Run : State → State → Prop where
  | nil : Run s s
  | cons : Step s t → Run t u → Run s u
theorem conservation (h : Step s t) : count s = count t := by
  cases h with
  | normalDispatch => exact (Nat.succ_add _ _).trans (Nat.add_succ _ _).symm
  | unwindDispatch => exact (Nat.succ_add _ _).trans (Nat.add_succ _ _).symm
  | panic => rfl
  | finish => rfl
  | unhandled => rfl
  | abort => rfl
theorem history (h : Run s t) : count s = count t := by
  induction h with
  | nil => rfl
  | cons hs _ ih => exact (conservation hs).trans ih
theorem finishedNoStep (h : Step ⟨n,d,.finished⟩ t) : False := by cases h
theorem unhandledNoStep (h : Step ⟨n,d,.unhandled⟩ t) : False := by cases h
theorem abortedNoStep (h : Step ⟨n,d,.aborted⟩ t) : False := by cases h
theorem normalDrain (n d : Nat) : Run ⟨n,d,.normal⟩ ⟨0,d+n,.finished⟩ := by
  induction n generalizing d with
  | zero => exact Run.cons Step.finish Run.nil
  | succ n ih =>
    have h := ih (d+1)
    have e : (d+1)+n = d+(n+1) := (Nat.succ_add d n).trans (Nat.add_succ d n).symm
    rw [e] at h
    exact Run.cons Step.normalDispatch h
theorem unwindDrain (n d : Nat) : Run ⟨n,d,.unwind⟩ ⟨0,d+n,.unhandled⟩ := by
  induction n generalizing d with
  | zero => exact Run.cons Step.unhandled Run.nil
  | succ n ih =>
    have h := ih (d+1)
    have e : (d+1)+n = d+(n+1) := (Nat.succ_add d n).trans (Nat.add_succ d n).symm
    rw [e] at h
    exact Run.cons Step.unwindDispatch h
-- The ordinal at the head of a descending closed stack is n.
inductive Dispatch : Nat → Nat → Nat → Prop where
  | top : Dispatch (n+1) n n
theorem lifo {n cleanupId rest : Nat} (h : Dispatch n cleanupId rest) : n = cleanupId+1 := by cases h; rfl
theorem consumes {n cleanupId rest : Nat} (h : Dispatch n cleanupId rest) : rest = cleanupId := by cases h; rfl
theorem unique (h : Dispatch n i r) (k : Dispatch n j q) : i = j :=
  Nat.succ.inj ((lifo h).symm.trans (lifo k))
theorem noRepeat (h : Dispatch n i r) (k : Dispatch r j q) : i ≠ j := by
  intro e
  have eq := (consumes h).symm.trans (lifo k)
  exact Nat.ne_of_lt (Nat.lt_succ_self j) (e.symm.trans eq)
theorem noEmpty (h : Dispatch 0 i r) : False := by cases h
theorem panicWitness : Run ⟨1,0,.normal⟩ ⟨0,1,.unhandled⟩ := Run.cons Step.panic (Run.cons Step.unwindDispatch (Run.cons Step.unhandled Run.nil))
theorem abortWitness : Run ⟨1,0,.normal⟩ ⟨1,0,.aborted⟩ := Run.cons Step.panic (Run.cons Step.abort Run.nil)
end AIpp.ECFR
