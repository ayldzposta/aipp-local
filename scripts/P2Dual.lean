-- Appended inside Graph.Pressure. Both events belong to one dispatch.
namespace Dual

-- Traverse allocation ordinals exactly once, independent of graph traversal
-- order and duplicate references. The result is (live objects, live bytes).
def ledger (live : List Nat) (i : Nat) : List Nat → Nat × Nat
  | [] => (0, 0)
  | c :: cs =>
    let rest := ledger live (i+1) cs
    if has i live then (rest.1+1, rest.2+c) else rest

theorem sameLive {roots a b : List Nat} {es : Edges} {n m : Nat}
    (first : certificate roots es a n = true) (second : certificate roots es b m = true)
    (i : Nat) : has i a = has i b := by
  cases x : has i a with
  | true => exact (found ((exactClosure second i).mpr
      ((exactClosure first i).mp (hasMem i a x)))).symm
  | false =>
    cases y : has i b with
    | false => rfl
    | true =>
      have z := found ((exactClosure first i).mpr
        ((exactClosure second i).mp (hasMem i b y)))
      rw [x] at z
      contradiction

theorem sameLedger {a b : List Nat} (equal : ∀ i, has i a = has i b)
    (costs : List Nat) (i : Nat) : ledger a i costs = ledger b i costs := by
  induction costs generalizing i with
  | nil => rfl
  | cons c cs ih =>
    unfold ledger
    rw [equal i, ih (i+1)]

theorem pruneTwice (old : Option Val) (keep : Bool) :
    prune (prune old keep) keep = prune old keep := by
  cases old with
  | none => cases keep <;> rfl
  | some v => cases v <;> cases keep <;> rfl

structure Run where
  phases : List Nat
  before : Nat
  after : Nat
  decision : Cause
  result : Outcome

-- 0 is periodic and 1 is pressure. The allocation reads the destination
-- after the periodic sweep. A pressure sweep is conditional on that heap.
def compose (lim : Limits) (cost : Nat) (old : Option Val) (keep : Bool)
    (first second : Nat × Nat) : Run :=
  let prior := prune old keep
  match cause lim first.1 first.2 cost with
  | .fits => ⟨[0], first.2, first.2, .fits, retry .fits first.2 cost prior keep⟩
  | _ =>
    let why := cause lim second.1 second.2 cost
    ⟨[0,1], first.2, second.2, why, retry why second.2 cost prior keep⟩

-- No intervening allocation, changed edge or new distinct root. Temporary
-- edges are already rooted operands. Neither the ledger nor the old slot
-- can change again, so a second collection cannot rescue this request.
theorem stableFailure {roots a b : List Nat} {es : Edges} {n m : Nat}
    (first : certificate roots es a n = true) (second : certificate roots es b m = true)
    (lim : Limits) (costs : List Nat) (cost : Nat) (old : Option Val) (keep : Bool)
    (blocked : cause lim (ledger a 0 costs).1 (ledger a 0 costs).2 cost ≠ .fits) :
    let state := ledger a 0 costs
    let prior := prune old keep
    compose lim cost old keep state (ledger b 0 costs) =
      ⟨[0,1], state.2, state.2, cause lim state.1 state.2 cost,
       ⟨state.2, false, some (prior, prior)⟩⟩ := by
  rw [← sameLedger (sameLive first second) costs 0]
  dsimp only [compose]
  cases h : cause lim (ledger a 0 costs).1 (ledger a 0 costs).2 cost with
  | fits => exact False.elim (blocked h)
  | _ => unfold retry; rw [pruneTwice]

theorem periodicOnly (lim : Limits) (cost : Nat) (old : Option Val) (keep : Bool)
    (a b : Nat × Nat) (ok : cause lim a.1 a.2 cost = .fits) :
    compose lim cost old keep a b =
      ⟨[0], a.2, a.2, .fits, ⟨a.2 + cost, true, none⟩⟩ := by
  unfold compose
  rw [ok]
  rfl

#print axioms sameLive
#print axioms sameLedger
#print axioms pruneTwice
#print axioms stableFailure
#print axioms periodicOnly
