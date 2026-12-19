namespace P2

abbrev Graph := List (Nat × Nat)

inductive Path (g : Graph) : Nat → Nat → Prop where
  | edge {a b} : (a,b) ∈ g → Path g a b
  | step {a b c} : (a,b) ∈ g → Path g b c → Path g a c

def ranked (g : Graph) (r : Nat → Nat) : Prop :=
  match g with
  | [] => True
  | (a,b) :: t => r b < r a ∧ ranked t r

theorem decreases {g : Graph} {r : Nat → Nat} {a b : Nat}
    (ok : ranked g r) (e : (a,b) ∈ g) : r b < r a := by
  induction e with
  | head => exact ok.1
  | tail _ _ ih => exact ih ok.2

theorem acyclic {g : Graph} {r : Nat → Nat} (ok : ranked g r) (a : Nat) :
    ¬ Path g a a := by
  have desc : ∀ {x y}, Path g x y → r y < r x := by
    intro x y path
    induction path with
    | edge e => exact decreases ok e
    | step e _ ih => exact Nat.lt_trans ih (decreases ok e)
  exact fun p => Nat.lt_irrefl _ (desc p)

#print axioms acyclic
end P2
theorem call_dag (a : Nat) : ¬ P2.Path [(0, 1)] a a := by
  apply P2.acyclic (r := fun i => ([2, 1] : List Nat)[i]?.getD 0)
  exact And.intro (by decide) (True.intro)
#print axioms call_dag
theorem branch_dag (a : Nat) : ¬ P2.Path [(0, 1), (0, 2), (1, 3), (2, 3)] a a := by
  apply P2.acyclic (r := fun i => ([4, 2, 3, 1] : List Nat)[i]?.getD 0)
  exact And.intro (by decide) (And.intro (by decide) (And.intro (by decide) (And.intro (by decide) (True.intro))))
#print axioms branch_dag
theorem nested_dag (a : Nat) : ¬ P2.Path [(0, 1), (1, 2), (2, 3), (2, 4), (4, 5)] a a := by
  apply P2.acyclic (r := fun i => ([6, 5, 4, 1, 3, 2] : List Nat)[i]?.getD 0)
  exact And.intro (by decide) (And.intro (by decide) (And.intro (by decide) (And.intro (by decide) (And.intro (by decide) (True.intro)))))
#print axioms nested_dag
