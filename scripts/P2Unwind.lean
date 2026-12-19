-- Appended inside Graph.Pressure.Dual.Frames.Mixed.Interrupt.
namespace Unwind

abbrev Scan := List Exit × List Nat × Edges × List Nat

def valid (s : Scan) :=
  every (fun p => has p.2.2.1 s.2.1) s.1 &&
  certificate s.2.1 s.2.2.1 s.2.2.2 1

-- Roots and edges may change between collections as inner frames disappear.
theorem outerReachable {history : List Scan} (ok : every valid history = true)
    {saved : List Exit} {roots live : List Nat} {es : Edges}
    (atGC : (saved,roots,es,live) ∈ history)
    {p : Exit} (waiting : p ∈ saved) {j : Nat}
    (path : Reach [p.2.2.1] es j) : j ∈ live := by
  have h := bothTrue (checked (p := valid) ok atGC)
  have root := hasMem _ roots
    (checked (p := fun x : Exit => has x.2.2.1 roots) h.1 waiting)
  exact (exactClosure h.2 j).mpr (liftPath root path)

#print axioms outerReachable

def expectedScan (ks : List Nat) (f : Nat) : Scan :=
  let active := ks.take f
  let next := 1 + 2*f + active.sum
  let child := lastText 1 active
  let extra := if f == ks.length then [(next,child),(next,child)] else []
  let objects := List.range (if f == ks.length then next+1 else next)
  ((pendingExits ks).take (f-1), objects, linksFor 1 active ++ extra, objects)
