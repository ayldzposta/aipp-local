namespace AIpp.MIO
def fresh (n : Nat) := n
def Valid (n : Nat) (id : Nat) := id < n
theorem freshness (h : Valid n i) : i ≠ fresh n := Nat.ne_of_lt h
theorem oldValid (h : Valid n i) : Valid (n+1) i := Nat.lt_trans h (Nat.lt_succ_self n)
theorem newValid (n : Nat) : Valid (n+1) (fresh n) := Nat.lt_succ_self n
def encode (base id : Nat) := base + id
private theorem cancelFree (b i j : Nat) (h : b + i = b + j) : i = j := by
  induction b with
  | zero =>
    exact (Nat.zero_add i).symm.trans (h.trans (Nat.zero_add j))
  | succ b ih =>
    apply ih
    exact Nat.succ.inj ((Nat.succ_add b i).symm.trans (h.trans (Nat.succ_add b j)))
theorem injectivity (h : encode b i = encode b j) : i = j := cancelFree b i j h
theorem aliasForward (h : i = j) : encode b i = encode b j := congrArg (encode b) h
theorem aliasBackward (h : encode b i = encode b j) : i = j := injectivity h
theorem distinct (h : i ≠ j) : encode b i ≠ encode b j := fun e => h (injectivity e)
theorem copyIdentity (b i : Nat) : encode b i = encode b i := rfl
def aliases (b : Nat) (xs : List Nat) := xs.map (encode b)
theorem multiplicity (b : Nat) (xs : List Nat) : (aliases b xs).length = xs.length := by
  induction xs with
  | nil => rfl
  | cons x xs ih => exact congrArg Nat.succ ih
inductive Run : Nat → Nat → Nat → Prop where
  | nil : Run n n 0
  | cons : Run (n+1) m k → Run n m (k+1)
theorem history (h : Run n m k) : m = n + k := by
  induction h with
  | nil => rfl
  | cons _ ih => rw [ih, Nat.succ_add, Nat.add_succ]
theorem zeroFresh : fresh 0 = 0 := rfl
theorem witness : Run 0 2 2 := Run.cons (Run.cons Run.nil)
end AIpp.MIO
