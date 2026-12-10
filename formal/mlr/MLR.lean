namespace AIpp.MLR
-- Each ordinal has one lifecycle cell; allocation appends, retirement changes live to retired.
inductive Life where
 | live | retired
abbrev State := List Life
inductive Retire : State → State → Prop where
 | here : Retire (.live :: xs) (.retired :: xs)
 | there : Retire xs ys → Retire (x :: xs) (x :: ys)
inductive Step : State → State → Prop where
 | alloc : Step xs (xs ++ [.live])
 | retire : Retire xs ys → Step xs ys
 | reject : Step xs xs
inductive Run : State → State → Prop where
 | nil : Run s s
 | cons : Step s t → Run t u → Run s u
theorem retirementLength (h : Retire s t) : s.length = t.length := by
 induction h with
 | here => rfl
 | there _ ih => exact congrArg Nat.succ ih
private theorem appendLiveLength (xs : State) : (xs ++ [Life.live]).length = Nat.succ xs.length := by
 induction xs with
 | nil => rfl
 | cons x xs ih => exact congrArg Nat.succ ih
theorem stepMonotone (h : Step s t) : s.length ≤ t.length := by
 cases h with
 | alloc => exact (appendLiveLength _).symm ▸ Nat.le_succ _
 | retire h => exact (retirementLength h) ▸ Nat.le_refl _
 | reject => exact Nat.le_refl _
theorem runMonotone (h : Run s t) : s.length ≤ t.length := by
 induction h with
 | nil => exact Nat.le_refl _
 | cons hs _ ih => exact Nat.le_trans (stepMonotone hs) ih
end AIpp.MLR
#print axioms AIpp.MLR.retirementLength
#print axioms AIpp.MLR.stepMonotone
#print axioms AIpp.MLR.runMonotone
