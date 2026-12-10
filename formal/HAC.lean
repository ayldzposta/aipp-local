namespace AIpp.HAC
structure State where
  heap : List Nat
  live : Nat
 def cost : List Nat → Nat
  | [] => 0
  | x :: xs => x + cost xs
 def Coupled (s : State) : Prop := s.live = cost s.heap
 def allocate (s : State) (u : Nat) : State := ⟨u :: s.heap, u + s.live⟩
 def reclaimHead (u : Nat) (xs : List Nat) (live : Nat) : State := ⟨xs, live - u⟩
 def reject (s : State) : State := s
 theorem allocationPreservation (s : State) (u : Nat) (h : Coupled s) : Coupled (allocate s u) := by
  change u + s.live = u + cost s.heap
  rw [show s.live = cost s.heap from h]
 theorem reclamationPreservation (u : Nat) (xs : List Nat) (live : Nat) (h : live = u + cost xs) : Coupled (reclaimHead u xs live) := by
  change live - u = cost xs
  rw [h]
  exact Nat.add_sub_cancel_left u (cost xs)
 theorem rollbackConservation (s : State) : reject s = s := rfl
 theorem nonemptyWitness : Coupled (allocate ⟨[], 0⟩ 3) := rfl
end AIpp.HAC
