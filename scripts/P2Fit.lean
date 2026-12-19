-- Inside Graph.Pressure.Dual.Frames.Mixed.Interrupt.Unwind.Retry.
-- With one object slot available, byte equality admits the allocation.
theorem exactFitSafe {saved : List Exit} {roots live : List Nat} {es : Edges}
    (scan : valid (saved,roots,es,live) = true)
    (lim : Limits) (costs : List Nat) (cost : Nat)
    (room : (ledger live 0 costs).1 < lim.objects)
    (exactBytes : (ledger live 0 costs).2 + cost = lim.bytes)
    {p : Exit} (waiting : p ∈ saved) {j : Nat} (path : Reach [p.2.2.1] es j)
    (unused : Nat × Nat) :
    let state := ledger live 0 costs
    compose lim cost none true state unused =
      ⟨[0],state.2,state.2,.fits,⟨lim.bytes,true,none⟩⟩ ∧ j ∈ live := by
  have ok : every valid [(saved,roots,es,live)] = true := by
    change (valid _ && true) = true
    rw [scan]
    rfl
  refine ⟨?_, outerReachable ok (.head []) waiting path⟩
  have fit := (fitsExactly lim _ _ cost).mpr ⟨room, Nat.le_of_eq exactBytes⟩
  rw [periodicOnly _ _ _ _ _ _ fit, exactBytes]

#print axioms exactFitSafe
