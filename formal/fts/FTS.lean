namespace AIpp.FTS
-- Pure recursive checker over canonical encoded rows, parameterized by remaining rows.
def check : Nat → Nat → Nat → List String → Bool
  | 0, _, _, [] => true
  | 0, _, _, _ :: _ => false
  | _+1, _, _, [] => false
  | k+1, n, i, x :: xs => AIpp.FTC.checkRow n i x && check k n (i+1) xs

def canonical : Nat → Nat → Nat → List String
  | 0, _, _ => []
  | k+1, n, i => AIpp.FTC.encode (AIpp.FTC.expected n i) :: canonical k n (i+1)

private theorem andTrueFree
    (a b : Bool) (h : (a && b) = true) :
    a = true ∧ b = true := by
  cases a <;> cases b
  · contradiction
  · contradiction
  · contradiction
  · exact ⟨rfl, rfl⟩

theorem sound (k n i : Nat) (xs : List String) (h : check k n i xs = true) :
    xs = canonical k n i := by
  induction k generalizing i xs with
  | zero => cases xs with
    | nil => rfl
    | cons x xs => contradiction
  | succ k ih =>
    cases xs with
    | nil => contradiction
    | cons x xs =>
      have hh : (AIpp.FTC.checkRow n i x && check k n (i+1) xs) = true := h
      have p := andTrueFree _ _ hh
      have hx : x = AIpp.FTC.encode (AIpp.FTC.expected n i) :=
        AIpp.FTC.rowSound p.1
      have ht : xs = canonical k n (i+1) :=
        ih (i+1) xs p.2
      exact Eq.trans
        (congrArg (fun y : String => y :: xs) hx)
        (congrArg
          (fun ys : List String =>
            AIpp.FTC.encode (AIpp.FTC.expected n i) :: ys)
          ht)

theorem complete (k n i : Nat) : check k n i (canonical k n i) = true := by
  induction k generalizing i with
  | zero => rfl
  | succ k ih =>
    change (AIpp.FTC.checkRow n i (AIpp.FTC.encode (AIpp.FTC.expected n i)) && check k n (i+1) (canonical k n (i+1))) = true
    have hr : AIpp.FTC.checkRow n i
        (AIpp.FTC.encode (AIpp.FTC.expected n i)) = true :=
      decide_eq_true rfl
    rw [hr, ih (i+1)]
    rfl

theorem canonicalLength (k n i : Nat) : (canonical k n i).length = k := by
  induction k generalizing i with
  | zero => rfl
  | succ k ih => exact congrArg Nat.succ (ih (i+1))

theorem lengthSound (k n i : Nat) (xs : List String) (h : check k n i xs = true) : xs.length = k :=
  (congrArg List.length (sound k n i xs h)).trans (canonicalLength k n i)

-- A canonical accepted fixture is associated with the existing abstract drain.
-- This does not establish that runtime fuel is independently observable.
theorem runSound (n : Nat) (xs : List String) (h : check 100001 n 0 xs = true) :
    xs = canonical 100001 n 0 ∧ AIpp.RTR.Run (.running 100000 0) (.failed 100000) :=
  ⟨sound 100001 n 0 xs h, AIpp.RTR.drain 100000 0⟩
end AIpp.FTS
#print axioms AIpp.FTS.sound
#print axioms AIpp.FTS.complete
#print axioms AIpp.FTS.canonicalLength
#print axioms AIpp.FTS.lengthSound
#print axioms AIpp.FTS.runSound
