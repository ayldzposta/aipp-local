namespace AIpp.URO
structure Sources where
  stack : Nat → Prop
  suspended : Nat → Prop
  payload : Nat → Prop
  cleanup : Nat → Prop
  temporary : Nat → Prop
def Roots (s : Sources) (x : Nat) : Prop :=
  s.stack x ∨ s.suspended x ∨ s.payload x ∨ s.cleanup x ∨ s.temporary x
inductive Reach (edge : Nat → Nat → Prop) (root : Nat → Prop) : Nat → Prop where
  | root : root x → Reach edge root x
  | next : Reach edge root x → edge x y → Reach edge root y
theorem rootCompleteness (s : Sources) (o : Nat → Prop) (h : ∀ x, Roots s x → o x) (x : Nat) (hx : Roots s x) : o x := h x hx
theorem rootSoundness (s : Sources) (o : Nat → Prop) (h : ∀ x, o x → Roots s x) (x : Nat) (hx : o x) : Roots s x := h x hx
theorem reachMono {e f : Nat → Nat → Prop} {r s : Nat → Prop} (hr : ∀ x, r x → s x) (he : ∀ x y, e x y → f x y) {x : Nat} (h : Reach e r x) : Reach f s x := by
  induction h with
  | root h => exact Reach.root (hr _ h)
  | next _ h ih => exact Reach.next ih (he _ _ h)
theorem reachExact {e f : Nat → Nat → Prop} {r s : Nat → Prop} (hr : ∀ x, r x ↔ s x) (he : ∀ x y, e x y ↔ f x y) (x : Nat) : Reach e r x ↔ Reach f s x :=
  ⟨reachMono (fun i => (hr i).mp) (fun i j => (he i j).mp), reachMono (fun i => (hr i).mpr) (fun i j => (he i j).mpr)⟩
theorem closedSound {e : Nat → Nat → Prop} {r mark : Nat → Prop} (hr : ∀ x, r x → mark x) (hc : ∀ x y, mark x → e x y → mark y) {x : Nat} (h : Reach e r x) : mark x := by
  induction h with
  | root h => exact hr _ h
  | next _ h ih => exact hc _ _ ih h
theorem cycleWitness : Reach (fun x y => (x = 0 ∧ y = 1) ∨ (x = 1 ∧ y = 0)) (fun x => x = 0) 1 := Reach.next (Reach.root rfl) (Or.inl ⟨rfl,rfl⟩)
end AIpp.URO
