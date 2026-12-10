-- Scoped, declarative collection model; not a Rust collector extraction.
namespace AIpp.RSP
open AIpp.FSS
abbrev Heap := Id → Option Object
abbrev Roots := Id → Prop
def Includes (r s : Roots) : Prop := ∀ x, r x → s x

theorem reachMono {h : Heap} {r s : Roots} (inc : Includes r s)
    {x : Id} (hx : Reach h r x) : Reach h s x := by
  induction hx with
  | root hr => exact Reach.root (inc _ hr)
  | edge _ ho he ih => exact Reach.edge ih ho he

theorem fallbackReach (m : Machine) (live : Id → Slot → Prop) (tmp : Roots)
    {x : Id} (hx : Reach m.heap (requiredRoots m live tmp) x) :
    Reach m.heap (fallbackRoots m tmp) x :=
  reachMono (fun i hi => fallbackIncludes m live tmp i hi) hx

theorem temporaryRoot (m : Machine) (live : Id → Slot → Prop) (tmp : Roots)
    {x : Id} (hx : tmp x) : requiredRoots m live tmp x := Or.inl hx

theorem liveRoot (m : Machine) (live : Id → Slot → Prop) (tmp : Roots)
    {f : Frame} {s : Slot} {x : Id} (hf : f ∈ m.frames)
    (hs : f.slots s = some (.managed x)) (hl : live f.id s) :
    requiredRoots m live tmp x := Or.inr ⟨f, hf, s, hs, Or.inl hl⟩

theorem payloadRoot (m : Machine) (live : Id → Slot → Prop) (tmp : Roots)
    {f : Frame} {s : Slot} {x : Id} {r : Continuation} (hf : f ∈ m.frames)
    (hs : f.slots s = some (.managed x)) (hr : r ∈ f.running)
    (hp : payloadSlot r.reason = some s) : requiredRoots m live tmp x :=
  Or.inr ⟨f, hf, s, hs, Or.inr (Or.inr (Or.inr ⟨r, hr, hp⟩))⟩

theorem pendingRoot (m : Machine) (live : Id → Slot → Prop) (tmp : Roots)
    {f : Frame} {s : Slot} {x : Id} (hf : f ∈ m.frames)
    (hs : f.slots s = some (.managed x)) (hp : m.pending = true) :
    requiredRoots m live tmp x := Or.inr ⟨f, hf, s, hs, Or.inr (Or.inl hp)⟩

-- A supplied mark predicate is required to cover every reachable ID.
def Sound (h : Heap) (r mark : Roots) : Prop := ∀ x, Reach h r x → mark x
noncomputable def sweep (h : Heap) (mark : Roots) : Heap := by
  classical
  exact fun x => if mark x then h x else none

theorem sweepKeeps (h : Heap) (mark : Roots) {x : Id} (hm : mark x) :
    sweep h mark x = h x := by
  classical
  simp [sweep, hm]

theorem sweepDrops (h : Heap) (mark : Roots) {x : Id} (hm : ¬ mark x) :
    sweep h mark x = none := by
  classical
  simp [sweep, hm]

theorem collectionSafe (h : Heap) (r mark : Roots) (hs : Sound h r mark)
    {x : Id} (hx : Reach h r x) : sweep h mark x = h x :=
  sweepKeeps h mark (hs x hx)

theorem reachAfter (h : Heap) (r mark : Roots) (hs : Sound h r mark)
    {x : Id} (hx : Reach h r x) : Reach (sweep h mark) r x := by
  induction hx with
  | root hr => exact Reach.root hr
  | edge hx ho he ih =>
    exact Reach.edge ih ((collectionSafe h r mark hs hx).trans ho) he

theorem sweepIdempotent (h : Heap) (mark : Roots) :
    sweep (sweep h mark) mark = sweep h mark := by
  funext x
  by_cases hm : mark x
  · exact sweepKeeps (sweep h mark) mark hm
  · exact (sweepDrops (sweep h mark) mark hm).trans (sweepDrops h mark hm).symm
end AIpp.RSP
