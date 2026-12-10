-- Scoped root union and reachability, not a production extraction.
namespace AIpp.IRA
open AIpp.FSS AIpp.RSP
structure RootState where
  stack : Roots
  suspended : Roots
  payload : Roots
  cleanup : Roots
  temporary : Roots
 def roots (s : RootState) : Roots := fun x => s.stack x ∨ s.suspended x ∨ s.payload x ∨ s.cleanup x ∨ s.temporary x
 def Authenticated (s : RootState) (observed : Roots) : Prop := ∀ x, observed x ↔ roots s x
 theorem rootCompleteness (s : RootState) (observed : Roots) (h : Authenticated s observed) (x : Id) (hx : roots s x) : observed x := (h x).mpr hx
 theorem noSpurious (s : RootState) (observed : Roots) (h : Authenticated s observed) (x : Id) (hx : observed x) : roots s x := (h x).mp hx
 theorem reachPreservation (s : RootState) (observed : Roots) (h : Authenticated s observed) (heap : Heap) (x : Id) (hx : Reach heap (roots s) x) : Reach heap observed x := reachMono (fun i hi => rootCompleteness s observed h i hi) hx
 theorem payloadWitness (x : Id) : roots ⟨fun _ => False, fun _ => False, fun y => y = x, fun _ => False, fun _ => False⟩ x := Or.inr (Or.inr (Or.inl rfl))
end AIpp.IRA
