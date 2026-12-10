example : AIpp.FTC.checkRow 0 0 (AIpp.FTC.encode (AIpp.FTC.expected 0 0)) = true := decide_eq_true rfl
example : AIpp.FTC.checkRow 0 0 "" = false := by decide
example : AIpp.RTR.Step (.running 1 0) (.running 0 1) := AIpp.FTC.tickSound 0 0
