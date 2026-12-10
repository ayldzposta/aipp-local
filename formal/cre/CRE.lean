namespace AIpp.CRE
open IDG CSG CRU

private theorem digitNext (h : Digit c d) : d = 9 ∨ ∃ e, Digit e (d+1) := by
 cases h with
 | d0 => exact Or.inr ⟨'1', Digit.d1⟩
 | d1 => exact Or.inr ⟨'2', Digit.d2⟩
 | d2 => exact Or.inr ⟨'3', Digit.d3⟩
 | d3 => exact Or.inr ⟨'4', Digit.d4⟩
 | d4 => exact Or.inr ⟨'5', Digit.d5⟩
 | d5 => exact Or.inr ⟨'6', Digit.d6⟩
 | d6 => exact Or.inr ⟨'7', Digit.d7⟩
 | d7 => exact Or.inr ⟨'8', Digit.d8⟩
 | d8 => exact Or.inr ⟨'9', Digit.d9⟩
 | d9 => exact Or.inl rfl

private theorem carryTen (q : Nat) : (q * 10 + 9).succ = (q + 1) * 10 + 0 := by
 have distrib : ∀ k : Nat, (q + 1) * k = q * k + k := by
   intro k
   induction k with
   | zero => rfl
   | succ k ih =>
     change (q + 1) * k + (q + 1) = (q * k + q) + (k + 1)
     rw [ih, Nat.add_assoc, ← Nat.add_assoc k q 1, Nat.add_comm k q,
         Nat.add_assoc q k 1, ← Nat.add_assoc (q * k) q (k + 1)]
 exact (distrib 10).symm

theorem decomposition (n : Nat) : ∃ q c d, Digit c d ∧ n = q*10+d := by
 induction n with
 | zero => exact ⟨0, '0', 0, Digit.d0, rfl⟩
 | succ n ih =>
   obtain ⟨q,c,d,hd,he⟩ := ih
   cases digitNext hd with
   | inl h =>
     subst d
     exact ⟨q+1, '0', 0, Digit.d0, (congrArg Nat.succ he).trans (carryTen q)⟩
   | inr h =>
     obtain ⟨e,he'⟩ := h
     exact ⟨q,e,d+1,he',congrArg Nat.succ he⟩

theorem decimalAppend (h : Decimal xs a b) (g : Decimal ys b n) : Decimal (xs ++ ys) a n := by
 induction h with
 | nil => exact g
 | cons hd ht ih => exact Decimal.cons hd (ih g)

theorem positiveAppend (h : Spelling xs q) (hp : 0 < q) (hd : Digit c d) : Spelling (xs ++ [c]) (q*10+d) := by
 cases h with
 | zero => exact False.elim (Nat.not_lt_zero _ hp)
 | positive hh hn ht => exact Spelling.positive hh hn (decimalAppend ht (Decimal.cons hd (Decimal.nil _)))

theorem quotientSmaller (hp : 0 < q) : q < q*10+d := by
 have h : q*2 ≤ q*10 := Nat.mul_le_mul_left q (by decide)
 have h2 : q < q*2 := by
   change q < q*1+q
   rw [Nat.mul_one]
   exact Nat.add_le_add_left hp q
 exact Nat.le_trans h2 (Nat.le_trans h (Nat.le_add_right _ _))

private theorem boundedInduction (P : Nat → Prop) (step : ∀ n, (∀ k, k < n → P k) → P n) : ∀ n, P n := by
 have all : ∀ n k, k < n → P k := by
   intro n
   induction n with
   | zero => exact fun k hk => False.elim (Nat.not_lt_zero k hk)
   | succ n ih =>
     intro k hk
     exact Nat.le.rec (motive := fun m _ => ∀ t : Nat, m = t.succ → (∀ j, j < t → P j) → P k)
       (fun t e prev =>
         have eq : k = t := Nat.succ.inj e
         Eq.mp (congrArg P eq.symm) (step t prev))
       (fun h _ t e prev =>
         prev k (Eq.mp (congrArg (fun x : Nat => k.succ ≤ x) (Nat.succ.inj e)) h))
       hk n rfl ih
 exact fun n => step n (all n)

theorem spellingRepresentationExists (n : Nat) : ∃ xs : List Char, Spelling xs n := by
 apply boundedInduction (fun n => ∃ xs : List Char, Spelling xs n) _ n
 intro n ih
 obtain ⟨q,c,d,hd,he⟩ := decomposition n
 cases q with
 | zero =>
   change n = 0 + d at he
   rw [Nat.zero_add] at he
   subst n
   cases hd with
   | d0 => exact ⟨['0'], Spelling.zero⟩
   | d1 => exact ⟨['1'], Spelling.positive Digit.d1 (by decide) (Decimal.nil 1)⟩
   | d2 => exact ⟨['2'], Spelling.positive Digit.d2 (by decide) (Decimal.nil 2)⟩
   | d3 => exact ⟨['3'], Spelling.positive Digit.d3 (by decide) (Decimal.nil 3)⟩
   | d4 => exact ⟨['4'], Spelling.positive Digit.d4 (by decide) (Decimal.nil 4)⟩
   | d5 => exact ⟨['5'], Spelling.positive Digit.d5 (by decide) (Decimal.nil 5)⟩
   | d6 => exact ⟨['6'], Spelling.positive Digit.d6 (by decide) (Decimal.nil 6)⟩
   | d7 => exact ⟨['7'], Spelling.positive Digit.d7 (by decide) (Decimal.nil 7)⟩
   | d8 => exact ⟨['8'], Spelling.positive Digit.d8 (by decide) (Decimal.nil 8)⟩
   | d9 => exact ⟨['9'], Spelling.positive Digit.d9 (by decide) (Decimal.nil 9)⟩
 | succ q =>
   have hp : 0 < q+1 := Nat.succ_le_succ (Nat.zero_le q)
   have hl : q+1 < n := he.symm ▸ quotientSmaller (d := d) hp
   obtain ⟨xs,hx⟩ := ih (q+1) hl
   exact ⟨xs ++ [c], he.symm ▸ positiveAppend hx hp hd⟩

theorem spellingExistsUnique (n : Nat) : ∃ xs, Spelling xs n ∧ ∀ ys, Spelling ys n → ys = xs := by
 obtain ⟨xs,h⟩ := spellingRepresentationExists n
 exact ⟨xs,h,fun ys g => spellingRepresentationUnique g h⟩

theorem decimalExists (n : Nat) : ∃ xs, Decimal xs 0 n := by
 obtain ⟨xs,h⟩ := spellingRepresentationExists n
 exact ⟨xs,spellingDecimalSound h⟩

theorem nonemptyExists (n : Nat) : ∃ xs, Spelling xs n ∧ (xs = [] → False) := by
 obtain ⟨xs,h⟩ := spellingRepresentationExists n
 exact ⟨xs,h,fun e => nonemptyCanonical (e ▸ h)⟩

theorem zeroExists : Spelling ['0'] 0 := Spelling.zero

theorem positiveExists (n : Nat) (_hp : 0 < n) : ∃ c cs, Spelling (c::cs) n := by
 obtain ⟨xs,h⟩ := spellingRepresentationExists n
 cases xs with
 | nil => exact False.elim (nonemptyCanonical h)
 | cons c cs => exact ⟨c,cs,h⟩

theorem successorExists (n : Nat) : ∃ xs, Spelling xs (n+1) := spellingRepresentationExists (n+1)

theorem parserWitness (n : Nat) : ∃ xs, Spelling xs n ∧ DCP.Pure.parseDigits xs 0 = some n := by
 obtain ⟨xs,h⟩ := spellingRepresentationExists n
 exact ⟨xs,h,accumulatorComplete (spellingDecimalSound h)⟩
end AIpp.CRE
#print axioms AIpp.CRE.decomposition
#print axioms AIpp.CRE.decimalAppend
#print axioms AIpp.CRE.positiveAppend
#print axioms AIpp.CRE.quotientSmaller
#print axioms AIpp.CRE.spellingRepresentationExists
#print axioms AIpp.CRE.spellingExistsUnique
#print axioms AIpp.CRE.decimalExists
#print axioms AIpp.CRE.nonemptyExists
#print axioms AIpp.CRE.zeroExists
#print axioms AIpp.CRE.positiveExists
#print axioms AIpp.CRE.successorExists
#print axioms AIpp.CRE.parserWitness
