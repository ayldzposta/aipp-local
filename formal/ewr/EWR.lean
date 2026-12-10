namespace AIpp.EWR
inductive Event where
 | register (id : Nat)
 | dispatch (id : Nat)
 | complete (id : Nat)
 | interrupt (id : Nat)
 | cancel (id : Nat)
structure State where
 active : List Nat
 running : List Nat
 seen : List Nat
 retired : Nat
inductive Step : State → Event → State → Prop where
 | register (h : i ∉ seen) : Step ⟨a,r,seen,n⟩ (.register i) ⟨i::a,r,i::seen,n⟩
 | dispatch : Step ⟨i::a,r,seen,n⟩ (.dispatch i) ⟨a,i::r,seen,n⟩
 | complete : Step ⟨a,i::r,seen,n⟩ (.complete i) ⟨a,r,seen,n+1⟩
 | interrupt : Step ⟨a,i::r,seen,n⟩ (.interrupt i) ⟨a,r,seen,n+1⟩
 | cancelActive : Step ⟨i::a,r,seen,n⟩ (.cancel i) ⟨a,r,seen,n+1⟩
 | cancelRunning : Step ⟨a,i::r,seen,n⟩ (.cancel i) ⟨a,r,seen,n+1⟩
inductive Run : State → List Event → State → Prop where
 | nil : Run s [] s
 | cons : Step s e t → Run t es u → Run s (e::es) u
def initial : State := ⟨[],[],[],0⟩
def invariant (s : State) : Prop := s.active.length + s.running.length + s.retired = s.seen.length
theorem initialInvariant : invariant initial := rfl
theorem stepPreserve (h : Step s e t) (hi : invariant s) : invariant t := by
 cases h <;> simp only [invariant, List.length_cons] at * <;> omega
theorem runPreserve (h : Run s es t) (hi : invariant s) : invariant t := by
 induction h with
 | nil => exact hi
 | cons hs _ ih => exact ih (stepPreserve hs hi)
theorem terminalAccounting (h : Run initial es t) (ha : t.active = []) (hr : t.running = []) : t.retired = t.seen.length := by
 have hi := runPreserve h initialInvariant
 simp only [invariant, ha, hr, List.length_nil, Nat.zero_add] at hi
 exact hi
theorem dispatchLifo (h : Step s (.dispatch i) t) : s.active = i :: t.active := by cases h; rfl
theorem registrationFresh (h : Step s (.register i) t) : i ∉ s.seen := by cases h with | register h => exact h
end AIpp.EWR
#print axioms AIpp.EWR.initialInvariant
#print axioms AIpp.EWR.stepPreserve
#print axioms AIpp.EWR.runPreserve
#print axioms AIpp.EWR.terminalAccounting
#print axioms AIpp.EWR.dispatchLifo
#print axioms AIpp.EWR.registrationFresh
