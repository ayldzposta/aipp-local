namespace AIpp.EWR
example : invariant initial := initialInvariant
example : invariant ⟨[1],[],[1],0⟩ := stepPreserve ( (show Step initial (.register 1) ⟨[1],[],[1],0⟩ from Step.register (by simp))) initialInvariant
example : Run initial [.register 1, .dispatch 1, .interrupt 1] ⟨[],[],[1],1⟩ :=
 Run.cons (Step.register (by simp)) (Run.cons Step.dispatch (Run.cons Step.interrupt Run.nil))
example : (⟨[],[],[1],1⟩ : State).retired = 1 := rfl
end AIpp.EWR
