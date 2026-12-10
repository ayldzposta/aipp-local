namespace AIpp.CPR
inductive State where
  | running : List Nat → State
  | finished : State
  | unhandled : State
  | aborted : State
inductive Step : State → State → Prop where
  | call : Step (.running xs) (.running (i :: xs))
  | ret : Step (.running (i :: j :: xs)) (.running (j :: xs))
  | finish : Step (.running [i]) .finished
  | panic : Step (.running xs) .unhandled
  | abort : Step (.running xs) .aborted
inductive Edge where
  | push | pop | finish | panic | abort
inductive Observed : State → Edge → State → Prop where
  | call : Observed (.running xs) .push (.running (i :: xs))
  | ret : Observed (.running (i :: j :: xs)) .pop (.running (j :: xs))
  | finish : Observed (.running [i]) .finish .finished
  | panic : Observed (.running xs) .panic .unhandled
  | abort : Observed (.running xs) .abort .aborted
theorem simulation (h : Observed s e t) : Step s t := by
  cases h
  · exact Step.call
  · exact Step.ret
  · exact Step.finish
  · exact Step.panic
  · exact Step.abort
theorem terminalFinished (h : Step .finished t) : False := by cases h
theorem terminalUnhandled (h : Step .unhandled t) : False := by cases h
theorem terminalAborted (h : Step .aborted t) : False := by cases h
theorem witness : Observed (.running [0]) .push (.running [1,0]) := Observed.call
end AIpp.CPR
