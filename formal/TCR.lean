namespace AIpp.TCR
inductive Payload where
  | scalar : Nat → Payload
  | object : Nat → Payload
structure Transfer where
  source : Nat
  target : Nat
  sourceSlot : Nat
  targetSlot : Nat
  value : Payload
  aliases : List Nat
inductive State where
  | pending : Transfer → State
  | committed : Transfer → State
  | interrupted : Transfer → State
inductive Step : State → State → Prop where
  | commit : Step (.pending t) (.committed t)
  | interrupt : Step (.pending t) (.interrupted t)
def record : State → Transfer
  | .pending t | .committed t | .interrupted t => t
inductive Run : State → State → Prop where
  | nil : Run s s
  | cons : Step s t → Run t w → Run s w
theorem sourceExact (h : Step s t) : (record s).source = (record t).source := by
  cases h <;> rfl
theorem targetExact (h : Step s t) : (record s).target = (record t).target := by
  cases h <;> rfl
theorem slotExact (h : Step s t) : ((record s).sourceSlot, (record s).targetSlot) = ((record t).sourceSlot, (record t).targetSlot) := by
  cases h <;> rfl
theorem payloadExact (h : Step s t) : (record s).value = (record t).value := by
  cases h <;> rfl
theorem aliasPreserve (h : Step s t) : (record s).aliases = (record t).aliases := by
  cases h <;> rfl
theorem coordinatedReject (truth expected observed : Transfer) (he : truth = expected) (ho : expected = observed) (bad : truth ≠ observed) : False :=
  bad (he.trans ho)
theorem interruptedNoCommit (h : Step (.interrupted a) (.committed b)) : False := by
  cases h
theorem historyPreserve (h : Run s t) : record s = record t := by
  induction h with
  | nil => rfl
  | cons hs _ ih =>
    cases hs <;> exact ih
theorem witness : Run (.pending ⟨1,0,2,3,.object 7,[7,7]⟩) (.committed ⟨1,0,2,3,.object 7,[7,7]⟩) :=
  Run.cons Step.commit Run.nil
end AIpp.TCR
