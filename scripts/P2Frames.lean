-- Appended inside Graph.Pressure.Dual. Frame IDs and allocation ordinals
-- are different namespaces. A registration is local to its owning frame.
namespace Frames
abbrev Binding := Nat × Nat × Nat
abbrev Saved := Nat × Nat × Nat × Nat

def lookup (f slot : Nat) : List Binding → Option Nat
  | [] => none
  | (g,v,x) :: xs =>
    cond (decide (f = g) && decide (slot = v)) (some x) (lookup f slot xs)

def attached (frames : List Binding) (p : Saved) :=
  decide (lookup p.1 p.2.2.1 frames = some p.2.2.2)

def rooted (roots : List Nat) (binding : Binding) := has binding.2.2 roots

theorem lookupMember {f v x : Nat} {frames : List Binding}
    (h : lookup f v frames = some x) : (f,v,x) ∈ frames := by
  induction frames with
  | nil => contradiction
  | cons b bs ih =>
    obtain ⟨g,w,y⟩ := b
    change cond (decide (f = g) && decide (v = w)) (some y) (lookup f v bs) = some x at h
    cases eq : (decide (f = g) && decide (v = w)) with
    | true =>
      rw [eq] at h
      obtain ⟨hf,hv⟩ := bothTrue eq
      have ef := of_decide_eq_true hf
      have ev := of_decide_eq_true hv
      cases h
      subst g
      subst w
      exact .head _
    | false =>
      rw [eq] at h
      exact .tail _ (ih h)

theorem bindingRoot {frames : List Binding} {roots : List Nat} {f v x : Nat}
    (scan : every (rooted roots) frames = true)
    (h : lookup f v frames = some x) : x ∈ roots :=
  hasMem x roots (checked (p := rooted roots) scan (lookupMember h))

-- Lift an arbitrary path from a particular frame root to the collector's
-- entire root set. This also handles repeated references and cycles.
theorem liftPath {x j : Nat} {roots : List Nat} {es : Edges}
    (root : x ∈ roots) (path : Reach [x] es j) : Reach roots es j := by
  induction path with
  | root h =>
    cases h with
    | head => exact .root root
    | tail _ t => cases t
  | child _ e ih => exact .child ih e

theorem bothSweeps {frames : List Binding} {roots : List Nat} {es : Edges}
    {a b : List Nat} {n m : Nat}
    (scan : every (rooted roots) frames = true)
    (first : certificate roots es a n = true)
    (second : certificate roots es b m = true)
    {f v x j : Nat} (h : lookup f v frames = some x) (path : Reach [x] es j) :
    j ∈ a ∧ j ∈ b := by
  have reached := liftPath (bindingRoot scan h) path
  exact ⟨(exactClosure first j).mpr reached, (exactClosure second j).mpr reached⟩

theorem pendingProtected {frames : List Binding} {saved : List Saved}
    {roots a b : List Nat} {es : Edges} {n m : Nat}
    (bound : every (attached frames) saved = true)
    (scan : every (rooted roots) frames = true)
    (first : certificate roots es a n = true)
    (second : certificate roots es b m = true)
    {f r v x : Nat} (pending : (f,r,v,x) ∈ saved) :
    lookup f v frames = some x ∧ x ∈ a ∧ x ∈ b := by
  have h : lookup f v frames = some x :=
    of_decide_eq_true (checked (p := attached frames) bound pending)
  exact ⟨h, bothSweeps scan first second h (.root (.head _))⟩

#print axioms lookupMember
#print axioms bindingRoot
#print axioms liftPath
#print axioms bothSweeps
#print axioms pendingProtected

-- Each level calls a producer before entering its return cleanup.
-- Finished producers consume the even frame IDs.
def bindings (n : Nat) : List Binding :=
  (0,0,0) :: (List.range n).map (fun k => (2*k+1,1,2*k+2))

def payloads (n : Nat) : List Saved :=
  (List.range n).map (fun k => (2*k+1,k,1,2*k+2))

def links (n : Nat) : Edges :=
  (List.range n).flatMap (fun k => [(2*k+2,2*k+1),(2*k+2,2*k+1)])

def transfers (n : Nat) : List Saved :=
  (List.range n).reverse.map (fun k => (2*k+1,2*k-1,2,2*k+2))

def expected (n mode : Nat) :=
  (bindings n, payloads n, if mode == 3 then transfers n else [])

def frameLimits (n mode : Nat) (total : Nat) : Limits :=
  ⟨2*n+1 + (mode % 2), total - (if mode == 1 || mode == 2 then 1 else 0)⟩
