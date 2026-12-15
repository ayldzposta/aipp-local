theorem lrcStep0 : AIpp.MLR.Step [] [AIpp.MLR.Life.live] := AIpp.MLR.Step.alloc
theorem lrcStep1 : AIpp.MLR.Step [AIpp.MLR.Life.live] [AIpp.MLR.Life.live, AIpp.MLR.Life.live] := AIpp.MLR.Step.alloc
theorem lrcStep2 : AIpp.MLR.Step [AIpp.MLR.Life.live, AIpp.MLR.Life.live] [AIpp.MLR.Life.live, AIpp.MLR.Life.live, AIpp.MLR.Life.live] := AIpp.MLR.Step.alloc
theorem lrcStep3 : AIpp.MLR.Step [AIpp.MLR.Life.live, AIpp.MLR.Life.live, AIpp.MLR.Life.live] [AIpp.MLR.Life.live, AIpp.MLR.Life.live, AIpp.MLR.Life.retired] := AIpp.MLR.Step.retire ((AIpp.MLR.Retire.there (AIpp.MLR.Retire.there AIpp.MLR.Retire.here)))
theorem lrcStep4 : AIpp.MLR.Step [AIpp.MLR.Life.live, AIpp.MLR.Life.live, AIpp.MLR.Life.retired] [AIpp.MLR.Life.live, AIpp.MLR.Life.live, AIpp.MLR.Life.retired, AIpp.MLR.Life.live] := AIpp.MLR.Step.alloc
theorem lrcWitness : AIpp.MLR.Run [] [AIpp.MLR.Life.live, AIpp.MLR.Life.live, AIpp.MLR.Life.retired, AIpp.MLR.Life.live] := AIpp.MLR.Run.cons lrcStep0 (AIpp.MLR.Run.cons lrcStep1 (AIpp.MLR.Run.cons lrcStep2 (AIpp.MLR.Run.cons lrcStep3 (AIpp.MLR.Run.cons lrcStep4 (AIpp.MLR.Run.nil)))))
#print axioms lrcWitness
