-- Concrete witnesses, not universal premise satisfiability.
example : AIpp.RTR.Step (.running 1 0) (.running 0 1) := AIpp.RTR.Step.tick
example : AIpp.RTR.Step (.running 0 1) (.failed 1) := AIpp.RTR.Step.reject
example : AIpp.RTR.Tx 2 3 false 2 := AIpp.RTR.Tx.reject
example : AIpp.RTR.Tx 2 3 true 5 := AIpp.RTR.Tx.commit
example : AIpp.PLR.Step [1] [0] := AIpp.PLR.Step.work
example : AIpp.PLR.Step [0] [] := AIpp.PLR.Step.retire
example : AIpp.PLR.Run [1] [] 2 := AIpp.PLR.Run.cons AIpp.PLR.Step.work (AIpp.PLR.Run.cons AIpp.PLR.Step.retire AIpp.PLR.Run.nil)
example : AIpp.MIO.Valid 2 1 := by
  unfold AIpp.MIO.Valid
  decide
example : AIpp.MIO.encode 3 1 = AIpp.MIO.encode 3 1 := rfl
