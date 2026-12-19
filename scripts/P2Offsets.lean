-- Compare histories with one positive delta assigned to opposite objects.
-- The two positions are separated by an arbitrary list of intervening costs.
namespace Graph.Pressure.Dual

theorem offsetVisibility (live pre mid post : List Nat) (a b d : Nat) :
    let left := (ledger live 0 (pre ++ (a + d.succ) :: (mid ++ b :: post))).2
    let right := (ledger live 0 (pre ++ a :: (mid ++ (b + d.succ) :: post))).2
    match has pre.length live, has (pre.length + mid.length + 1) live with
    | true, false => left = right + d.succ ∧ right < left
    | false, true => right = left + d.succ ∧ left < right
    | _, _ => left = right := by
  -- Prove the two list identities directly to keep the axiom inventory empty.
  have assoc (xs ys zs : List Nat) : xs ++ ys ++ zs = xs ++ (ys ++ zs) := by
    induction xs with
    | nil => rfl
    | cons x xs ih => exact congrArg (List.cons x) ih
  have size (xs ys : List Nat) : (xs ++ ys).length = xs.length + ys.length := by
    induction xs with
    | nil => exact (Nat.zero_add _).symm
    | cons x xs ih =>
      rw [List.cons_append, List.length_cons, ih, List.length_cons, Nat.add_right_comm]
  have lower := editBalance live pre (mid ++ b :: post) 0 a d.succ
  have upper := editBalance live (pre ++ a :: mid) post 0 b d.succ
  rw [Nat.zero_add] at lower
  rw [assoc, assoc, List.cons_append, List.cons_append,
      Nat.zero_add, size, List.length_cons, ← Nat.add_assoc] at upper
  dsimp only
  rw [lower, upper]
  cases has pre.length live <;> cases has (pre.length + mid.length + 1) live
  · rfl
  · exact ⟨rfl, Nat.lt_add_of_pos_right (Nat.succ_pos d)⟩
  · exact ⟨rfl, Nat.lt_add_of_pos_right (Nat.succ_pos d)⟩
  · rfl

#print axioms offsetVisibility
end Graph.Pressure.Dual
