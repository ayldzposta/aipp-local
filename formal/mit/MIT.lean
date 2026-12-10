namespace AIpp.MIT
-- Allocation ordinals are never recycled; bindings are normalized snapshots.
abbrev Binding := Nat × Nat × Nat
structure State where
 next : Nat
 bindings : List Binding
inductive Step : State → State → Prop where
 | observe (h : ∀ b ∈ bs, b.2.2 < n) : Step ⟨n, old⟩ ⟨n, bs⟩
 | allocate (h : ∀ b ∈ bs, b.2.2 < n) : Step ⟨n, old⟩ ⟨n+1, bs⟩
inductive Run : State → State → Prop where
 | nil : Run s s
 | cons : Step s t → Run t u → Run s u
def initial : State := ⟨0, []⟩
def valid (s : State) : Prop := ∀ b ∈ s.bindings, b.2.2 < s.next
theorem initialInvariant : valid initial := by
 intro b h
 cases h
theorem stepPreserve (h : Step s t) : valid t := by
 cases h with
 | observe h => exact h
 | allocate h => intro b hb; exact Nat.lt.step (h b hb)
theorem runPreserve (h : Run s t) (hi : valid s) : valid t := by
 induction h with
 | nil => exact hi
 | cons hs _ ih => exact ih (stepPreserve hs)
theorem allocationFresh {b : Binding} {bs : List Binding} {n : Nat} (h : b ∈ bs) (hv : ∀ x ∈ bs, x.2.2 < n) : b.2.2 ≠ n := Nat.ne_of_lt (hv b h)
end AIpp.MIT
#print axioms AIpp.MIT.initialInvariant
#print axioms AIpp.MIT.stepPreserve
#print axioms AIpp.MIT.runPreserve
#print axioms AIpp.MIT.allocationFresh
