namespace AIpp.MCBECFR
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
inductive Step : State → Event → State → Prop where
  | register (h : i ∉ seen) : Step ⟨a,r,seen⟩ (.register i) ⟨i::a,r,i::seen⟩
  | dispatch : Step ⟨i::a,r,seen⟩ (.dispatch i) ⟨a,i::r,seen⟩
  | complete : Step ⟨a,i::r,seen⟩ (.complete i) ⟨a,r,seen⟩
  | interrupt : Step ⟨a,i::r,seen⟩ (.interrupt i) ⟨a,r,seen⟩
  | cancelActive : Step ⟨i::a,r,seen⟩ (.cancel i) ⟨a,r,seen⟩
  | cancelRunning : Step ⟨a,i::r,seen⟩ (.cancel i) ⟨a,r,seen⟩
inductive Run : State → List Event → State → Prop where
  | nil : Run s [] s
  | cons : Step s e t → Run t es u → Run s (e::es) u
theorem dispatchLifo (h : Step s (.dispatch i) t) : s.active = i :: t.active := by cases h; rfl
theorem dispatchPush (h : Step s (.dispatch i) t) : t.running = i :: s.running := by cases h; rfl
theorem completePop (h : Step s (.complete i) t) : s.running = i :: t.running := by cases h; rfl
theorem registerFresh (h : Step s (.register i) t) : i ∉ s.seen := by cases h with | register h => exact h
end AIpp.MCBECFR
#print axioms AIpp.MCBECFR.dispatchLifo
#print axioms AIpp.MCBECFR.dispatchPush
#print axioms AIpp.MCBECFR.completePop
#print axioms AIpp.MCBECFR.registerFresh
