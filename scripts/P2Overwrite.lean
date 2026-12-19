-- A pruning decision applies to the current slot, not to all aliases.
inductive Val where
  | scalar (n : Int)
  | obj (id : Nat)

def prune : Option Val → Bool → Option Val
  | some (.obj _), false => none
  | v, _ => v

def history (v : Option Val) : List Bool → Option Val
  | [] => v
  | b :: bs => history (prune v b) bs

theorem emptyStable (bs : List Bool) : history none bs = none := by
  induction bs with
  | nil => rfl
  | cons b bs ih => cases b <;> exact ih

theorem scalarStable (x : Int) (bs : List Bool) :
    history (some (.scalar x)) bs = some (.scalar x) := by
  induction bs with
  | nil => rfl
  | cons b bs ih => cases b <;> exact ih

theorem objectHistory (n : Nat) (bs : List Bool) :
    history (some (.obj n)) bs =
      (if bs.all id then some (.obj n) else none) := by
  induction bs with
  | nil => rfl
  | cons b bs ih =>
    cases b with
    | false => exact emptyStable bs
    | true => exact ih

-- The trace reports the old slot. The store receives the new value.
def commit (store : Nat → Option Val) (d : Nat) (bs : List Bool) (v : Val) :=
  (history (store d) bs, fun i => cond (decide (i = d)) (some v) (store i))

theorem overwrite (s : Nat → Option Val) (d : Nat) (bs : List Bool) (v : Val) :
    (commit s d bs v).1 = history (s d) bs ∧
    (commit s d bs v).2 d = some v ∧
    ∀ i, i ≠ d → (commit s d bs v).2 i = s i := by
  refine ⟨rfl, ?_, ?_⟩
  · unfold commit
    dsimp only
    rw [decide_eq_true (rfl : d = d)]
    rfl
  · intro i h
    unfold commit
    dsimp only
    rw [decide_eq_false h]
    rfl

-- For a heap of leaf objects, marking starts and ends at direct roots.
def refers (n : Nat) : Option Val → Bool
  | some (.obj k) => decide (k = n)
  | _ => false

def marked (n : Nat) (slots : List (Option Val)) := slots.any (refers n)

theorem prunedRoot (n : Nat) (rest : List (Option Val)) (bs : List Bool)
    (dead : bs.all id = false) :
    marked n (history (some (.obj n)) bs :: rest) = marked n rest := by
  rw [objectHistory, dead]
  rfl

theorem liveAlias (n : Nat) (bs : List Bool) (rest : List (Option Val)) :
    marked n (history (some (.obj n)) bs :: some (.obj n) :: rest) = true := by
  change (refers n (history (some (.obj n)) bs) || (decide (n = n) || _)) = true
  rw [decide_eq_true (rfl : n = n)]
  cases refers n (history (some (.obj n)) bs) <;> rfl

structure Observation where
  prior : Option Val
  returned : Val
  rooted : Bool
  survives : Bool
  unhandled : Bool

-- One direct, edgeless old string. Sweep at Invoke kills the old
-- destination before suspension. A child sweep sees the suspended slots.
def project (managed before read alias fault : Bool) : Observation :=
  let old := if managed then Val.obj 0 else Val.scalar 7
  let new := if managed then Val.obj 1 else Val.scalar 42
  let bs := if before then [false, read] else [read]
  let root := managed && (alias || (!before && read))
  let other := if alias then [some old] else []
  let survivor := marked 0 (history (some old) bs :: other)
  let write := commit (fun _ => some old) 0 bs new
  ⟨write.1, (write.2 0).getD old, root, survivor, fault⟩

theorem aliasSurvives (before fault : Bool) :
    (project true before false true fault).prior = none ∧
    (project true before false true fault).survives = true := by
  cases before <;> exact ⟨rfl, rfl⟩

theorem sweepOrder (alias fault : Bool) :
    (project true true true alias fault).prior = none ∧
    (project true false true alias fault).prior = some (.obj 0) := by
  exact ⟨rfl, rfl⟩

#print axioms emptyStable
#print axioms scalarStable
#print axioms objectHistory
#print axioms overwrite
#print axioms prunedRoot
#print axioms liveAlias
#print axioms aliasSurvives
#print axioms sweepOrder
