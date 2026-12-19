-- Appended inside Graph.Pressure.Dual.Frames.Mixed.Interrupt.Unwind.
namespace Retry

-- The active unwind frame retains its destination. Suspended exits belong
-- to outer frames. Rejection does not undo reclamation or publish a handle.
theorem rejectedSafe {saved : List Exit} {roots live : List Nat} {es : Edges}
    (scan : valid (saved,roots,es,live) = true)
    (lim : Limits) (kept cost : Nat) (old : Option Val)
    (full : cause lim live.length kept cost ≠ .fits)
    {p : Exit} (waiting : p ∈ saved) {j : Nat} (path : Reach [p.2.2.1] es j) :
    retry (cause lim live.length kept cost) kept cost old true =
      ⟨kept,false,some (old,old)⟩ ∧ j ∈ live := by
  have ok : every valid [(saved,roots,es,live)] = true := by
    change (valid _ && true) = true
    rw [scan]
    rfl
  refine ⟨?_, outerReachable ok (.head []) waiting path⟩
  rw [failureAtomic full]
  cases old with
  | none => rfl
  | some v => cases v <;> rfl

#print axioms rejectedSafe

def code : Cause → Nat
  | .fits => 0
  | .objects => 1
  | .bytes => 2
  | .both => 3

def slot : Nat → Option Val
  | 0 => none
  | n+1 => some (.obj n)

def account (lim : Limits) (costs live : List Nat) (cost old : Nat) :=
  let kept := (live.map (fun i => costs[i]?.getD 0)).sum
  let why := cause lim live.length kept cost
  (code (cause lim costs.length costs.sum cost), code why, costs.sum, kept,
   retry why kept cost (slot old) true)
