namespace AIpp.LIP99
open MLR
example : Dead [Life.retired] 0 := Dead.here
example : Live [Life.live] 0 := Live.here
example : Dead [Life.retired, Life.live] 0 := deadAppend (Dead.here : Dead [Life.retired] 0) [Life.live]
example : Dead [Life.retired, Life.retired] 0 := retirePermanent (Retire.there Retire.here) Dead.here
example : Dead [Life.retired, Life.live] 0 := runPermanent
  (Run.cons (Step.alloc : Step [Life.retired] [Life.retired, Life.live])
    (Run.nil : Run [Life.retired, Life.live] [Life.retired, Life.live]))
  (Dead.here : Dead [Life.retired] 0)
example : liveCount [Life.live, Life.retired] + deadCount [Life.live, Life.retired] = 2 := conservation _
example : Live [Life.retired, Life.live] 1 := freshLive [Life.retired]
example : 0 < ([Life.retired] : State).length := deadBound Dead.here
end AIpp.LIP99
