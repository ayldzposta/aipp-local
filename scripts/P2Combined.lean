-- Appended inside Graph.Pressure.Dual.Frames.Mixed.Interrupt.Unwind.Retry.
-- The two scans share the same distinct roots and edges. Duplicate
-- temporary references do not introduce new reachable objects.
theorem combinedSafe {saved : List Exit} {roots a b : List Nat} {es : Edges}
    (periodic : valid (saved,roots,es,a) = true)
    (pressure : valid (saved,roots,es,b) = true)
    (lim : Limits) (costs : List Nat) (cost : Nat) (old : Option Val)
    (blocked : cause lim (ledger a 0 costs).1 (ledger a 0 costs).2 cost ≠ .fits)
    {p : Exit} (waiting : p ∈ saved) {j : Nat} (path : Reach [p.2.2.1] es j) :
    let state := ledger a 0 costs
    compose lim cost old true state (ledger b 0 costs) =
      ⟨[0,1],state.2,state.2,cause lim state.1 state.2 cost,
        ⟨state.2,false,some (old,old)⟩⟩ ∧ j ∈ a ∧ j ∈ b := by
  have ok : every valid [(saved,roots,es,a),(saved,roots,es,b)] = true := by
    change (valid _ && (valid _ && true)) = true
    rw [periodic, pressure]
    rfl
  refine ⟨?_, outerReachable ok (.head _) waiting path,
    outerReachable ok (.tail _ (.head [])) waiting path⟩
  have h := stableFailure (bothTrue periodic).2 (bothTrue pressure).2 lim costs cost old true blocked
  cases old with
  | none => exact h
  | some v => cases v <;> exact h

#print axioms combinedSafe
