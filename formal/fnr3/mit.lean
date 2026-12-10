namespace AIpp.MIT
example : valid initial := initialInvariant
example : Step initial ⟨1,[]⟩ := Step.allocate (by simp)
example : Run initial ⟨1,[(0,0,0)]⟩ := Run.cons (Step.allocate (n := 0) (old := []) (bs := []) (by simp)) (Run.cons (Step.observe (by simp)) Run.nil)
example : (0 : Nat) ≠ 1 := allocationFresh (b := (0,0,0)) (bs := [(0,0,0)]) (n := 1) (by simp) (by simp)
end AIpp.MIT
