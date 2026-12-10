namespace AIpp.MLR
example : Retire [Life.live] [Life.retired] := Retire.here
example : Step ([] : State) [Life.live] := Step.alloc
example : Run ([] : State) [Life.retired] := Run.cons Step.alloc (Run.cons (Step.retire Retire.here) Run.nil)
end AIpp.MLR
