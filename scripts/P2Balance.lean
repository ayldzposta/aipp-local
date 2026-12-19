-- A committed charge is counted once per live allocation, even with aliases.
-- Swap the two histories for a decrease. The suffix may contain later commits.
namespace Graph.Pressure.Dual

theorem editBalance (live pre post : List Nat) (i cost delta : Nat) :
    (ledger live i (pre ++ (cost + delta) :: post)).2 =
      (ledger live i (pre ++ cost :: post)).2 +
        (if has (i + pre.length) live then delta else 0) := by
  induction pre generalizing i with
  | nil =>
    rw [List.nil_append, List.nil_append, ledger, ledger, List.length_nil, Nat.add_zero i]
    cases h : has i live with
    | false => rfl
    | true => exact (Nat.add_assoc _ cost delta).symm
  | cons c cs ih =>
    have idx : i + (c :: cs).length = (i + 1) + cs.length := by
      rw [List.length_cons, Nat.add_comm cs.length, Nat.add_assoc]
    rw [idx, List.cons_append, List.cons_append, ledger, ledger]
    cases h : has i live with
    | false => exact ih (i + 1)
    | true =>
      change (ledger live (i + 1) (cs ++ (cost + delta) :: post)).2 + c =
        (ledger live (i + 1) (cs ++ cost :: post)).2 + c + _
      rw [ih, Nat.add_right_comm]

-- A total-only check can lose the discrepancy. Exact per-allocation costs
-- still distinguish the two histories even after reclamation.
theorem hiddenEdit (live pre post : List Nat) (cost delta : Nat)
    (dead : has pre.length live = false) :
    (ledger live 0 (pre ++ (cost + delta.succ) :: post)).2 =
      (ledger live 0 (pre ++ cost :: post)).2 ∧
    pre ++ (cost + delta.succ) :: post ≠ pre ++ cost :: post := by
  constructor
  · rw [editBalance, Nat.zero_add, dead]
    rfl
  · intro eq
    have same := List.cons.inj (List.append_cancel_left eq)
    exact Nat.ne_of_gt (Nat.lt_add_of_pos_right (Nat.succ_pos delta)) same.1

#print axioms editBalance
#print axioms hiddenEdit
end Graph.Pressure.Dual
