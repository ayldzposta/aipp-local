-- Appended inside Graph after P2Graph.lean. Charges use the active host ABI.
namespace Pressure

structure Limits where
  objects : Nat
  bytes : Nat

inductive Cause where
  | fits | objects | bytes | both

def classify (objects bytes : Bool) : Cause :=
  match objects, bytes with
  | false, false => .fits
  | true, false => .objects
  | false, true => .bytes
  | true, true => .both

-- The object bound counts existing objects. Byte equality is admissible.
def cause (lim : Limits) (count used cost : Nat) : Cause :=
  classify (decide (lim.objects ≤ count)) (decide (lim.bytes < used + cost))

theorem fitsExactly (lim : Limits) (count used cost : Nat) :
    cause lim count used cost = .fits ↔ count < lim.objects ∧ used + cost ≤ lim.bytes := by
  unfold cause
  cases ho : decide (lim.objects ≤ count) <;> cases hb : decide (lim.bytes < used + cost)
  · exact ⟨fun _ => ⟨Nat.lt_of_not_ge (of_decide_eq_false ho),
                     Nat.le_of_not_lt (of_decide_eq_false hb)⟩, fun _ => rfl⟩
  · exact ⟨fun h => (by cases h), fun h => False.elim (Nat.not_lt_of_ge h.2 (of_decide_eq_true hb))⟩
  · exact ⟨fun h => (by cases h), fun h => False.elim (Nat.not_le_of_lt h.1 (of_decide_eq_true ho))⟩
  · exact ⟨fun h => (by cases h), fun h => False.elim (Nat.not_le_of_lt h.1 (of_decide_eq_true ho))⟩

structure Outcome where
  bytes : Nat
  issued : Bool
  rollback : Option (Option Val × Option Val)

def retry (why : Cause) (kept cost : Nat) (old : Option Val) (keep : Bool) : Outcome :=
  match why with
  | .fits => ⟨kept + cost, true, none⟩
  | _ => ⟨kept, false, some (old, prune old keep)⟩

theorem retryCommits (lim : Limits) (n kept cost : Nat) (old : Option Val) (keep : Bool) :
    (retry (cause lim n kept cost) kept cost old keep).issued = true ↔
    n < lim.objects ∧ kept + cost ≤ lim.bytes := by
  apply Iff.trans _ (fitsExactly lim n kept cost)
  cases cause lim n kept cost <;> constructor <;> intro h <;> first | rfl | cases h

theorem failureAtomic {why : Cause} (h : why ≠ .fits) (kept cost : Nat)
    (old : Option Val) (keep : Bool) :
    retry why kept cost old keep = ⟨kept, false, some (old, prune old keep)⟩ := by
  cases why <;> first | contradiction | rfl

theorem byteBalance (why : Cause) (kept freed cost : Nat) (old : Option Val) (keep : Bool) :
    let out := retry why kept cost old keep
    out.bytes + freed = kept + freed + (if out.issued then cost else 0) := by
  cases why
  · exact Nat.add_right_comm kept cost freed
  all_goals rfl

-- Temporary edges can repeat. Each occurrence must be protected even when
-- the same handle is already present in the frame roots.
theorem temporaryClosure {temporary roots live : List Nat} {edges : Edges} {fuel : Nat}
    (protectedEdges : every (fun i => has i roots) temporary = true)
    (valid : certificate roots edges live fuel = true)
    {j : Nat} (path : Reach temporary edges j) : j ∈ live := by
  apply (exactClosure valid j).mpr
  induction path with
  | root h => exact .root (hasMem _ _ (checked (p := fun i => has i roots) protectedEdges h))
  | child _ e ih => exact .child ih e

#print axioms fitsExactly
#print axioms retryCommits
#print axioms failureAtomic
#print axioms byteBalance
#print axioms temporaryClosure

-- Model checked_mul and checked_add for nonnegative host sizes. Overflow
-- at any intermediate step implies the total cannot fit a host-sized budget.
def hostFits (max : Nat) (lim : Limits) (count used base capacity width payload : Nat) : Prop :=
  capacity * width ≤ max ∧
  base + capacity * width ≤ max ∧
  base + capacity * width + payload ≤ max ∧
  used + (base + capacity * width + payload) ≤ max ∧
  used + (base + capacity * width + payload) ≤ lim.bytes ∧ count < lim.objects

theorem checkedAgreement (max : Nat) (lim : Limits) (bound : lim.bytes ≤ max)
    (count used base capacity width payload : Nat) :
    hostFits max lim count used base capacity width payload ↔
    cause lim count used (base + capacity * width + payload) = .fits := by
  constructor
  · rintro ⟨_, _, _, _, total, objects⟩
    exact (fitsExactly _ _ _ _).mpr ⟨objects, total⟩
  · intro h
    obtain ⟨objects, total⟩ := (fitsExactly _ _ _ _).mp h
    have allBytes := Nat.le_trans total bound
    have charge := Nat.le_trans (Nat.le_add_left _ _) allBytes
    have partialCharge := Nat.le_trans (Nat.le_add_right _ _) charge
    have edges := Nat.le_trans (Nat.le_add_left _ _) partialCharge
    exact ⟨edges, partialCharge, charge, allBytes, total, objects⟩

-- Collection cannot make a previously affordable request unaffordable
-- provided both the live count and the charged bytes only decrease.
theorem reclaimMonotone {lim : Limits} {n m used kept cost : Nat}
    (objects : m ≤ n) (bytes : kept ≤ used) (ok : cause lim n used cost = .fits) :
    cause lim m kept cost = .fits := by
  obtain ⟨ho, hb⟩ := (fitsExactly _ _ _ _).mp ok
  exact (fitsExactly _ _ _ _).mpr
    ⟨Nat.lt_of_le_of_lt objects ho, Nat.le_trans (Nat.add_le_add_right bytes cost) hb⟩

#print axioms checkedAgreement
#print axioms reclaimMonotone

-- Fixture modes 0..2 start with an empty destination. Mode 4 executes
-- during cleanup, which inhibits slot pruning. All other old slots die.
structure Observation where
  initial : Nat
  collected : Nat
  finalCause : Cause
  result : Outcome

def measure (d mode : Nat) (limits : Limits) (costs live : List Nat) (request : Nat) :
    Observation :=
  let kept := (live.map (fun i => costs[i]?.getD 0)).sum
  let old := if mode < 3 then none else some (Val.obj (d+1))
  let why := cause limits live.length kept request
  ⟨costs.sum, kept, why, retry why kept request old (mode == 4)⟩

def limitsFor (d mode : Nat) (costs : List Nat) (request : Nat) : Limits :=
  let exactBytes := (costs.take (d+1)).sum + request
  let extra := if mode == 1 || mode == 3 || mode == 6 then 1 else 0
  let bytes := if mode == 7 then costs.sum + request
               else if mode == 0 || mode == 5 || mode == 6 then exactBytes
               else exactBytes - 1
  ⟨costs.length + extra, bytes⟩

def fixture (d mode : Nat) :=
  (if mode == 4 then List.range (d+2) else [d], [d,d], chain d)

def charges (base width : Nat) (requests : List (Nat × Nat)) : List Nat :=
  requests.map (fun (capacity, payload) => base + capacity * width + payload)
