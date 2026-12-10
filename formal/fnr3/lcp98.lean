namespace AIpp.LCP98
open MLR
example : Run ([] : State) [Life.retired] := two Step.alloc (Step.retire Retire.here)
example : Run ([] : State) [Life.live] := prepend Step.alloc Run.nil
end AIpp.LCP98
