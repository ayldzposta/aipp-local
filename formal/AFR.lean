namespace AIpp.AFR
structure State where
  live : Nat
  reclaimed : Nat
  issued : Nat
  roots : List Nat
def Inv (s : State) : Prop := s.issued = s.live + s.reclaimed
def initial : State := ⟨0,0,0,[]⟩
inductive Step : State → State → Prop where
  | reclaim : Step ⟨u+v,r,i,rs⟩ ⟨v,u+r,i,rs⟩
  | reject : Step s s
  | commit : Step ⟨v,r,i,rs⟩ ⟨u+v,r,u+i,rs⟩
inductive Run : State → State → Prop where
  | nil : Run s s
  | cons : Step s t → Run t w → Run s w
def reject (s : State) : State := s
theorem initialInv : Inv initial := rfl
theorem reclaimPreserve (u v r i : Nat) (rs : List Nat)
    (h : Inv ⟨u+v,r,i,rs⟩) : Inv ⟨v,u+r,i,rs⟩ := by
  change i = (u+v)+r at h
  change i = v+(u+r)
  exact h.trans ((congrArg (fun n : Nat => n+r) (Nat.add_comm u v)).trans (Nat.add_assoc v u r))
theorem failureZeroCommit (s : State) : reject s = s := rfl
theorem failurePreserve (s : State) (h : Inv s) : Inv (reject s) := h
theorem successAccounting (u v r i : Nat) (rs : List Nat)
    (h : Inv ⟨v,r,i,rs⟩) : Inv ⟨u+v,r,u+i,rs⟩ := by
  change i = v+r at h
  change u+i = (u+v)+r
  exact (congrArg (fun n : Nat => u+n) h).trans (Nat.add_assoc u v r).symm
theorem historyPreserve (h : Run s t) (hi : Inv s) : Inv t := by
  induction h with
  | nil => exact hi
  | cons hs _ ih =>
    apply ih
    cases hs with
    | reclaim => exact reclaimPreserve _ _ _ _ _ hi
    | reject => exact hi
    | commit => exact successAccounting _ _ _ _ _ hi
theorem rootPreserve (h : Step s t) : s.roots = t.roots := by
  cases h <;> rfl
theorem witness : Run initial ⟨1,1,2,[]⟩ :=
  Run.cons (show Step initial ⟨2,0,2,[]⟩ from Step.commit (u := 2) (v := 0))
    (Run.cons (show Step ⟨2,0,2,[]⟩ ⟨1,1,2,[]⟩ from Step.reclaim (u := 1) (v := 1))
      (Run.cons Step.reject Run.nil))
end AIpp.AFR
