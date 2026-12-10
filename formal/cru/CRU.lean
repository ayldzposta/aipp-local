namespace AIpp.CRU
open IDG CSG

-- Constructive replacements for the five diagnostic-confirmed dependencies.
private theorem addMulPure (a b k : Nat) : (a + b) * k = a * k + b * k := by
 induction k with
 | zero => rfl
 | succ k ih =>
   change (a + b) * k + (a + b) = (a * k + a) + (b * k + b)
   rw [ih, Nat.add_assoc, ← Nat.add_assoc (b * k) a b,
       Nat.add_comm (b * k) a, Nat.add_assoc a (b * k) b,
       ← Nat.add_assoc (a * k) a (b * k + b)]

private theorem mulAssocPure (a b c : Nat) : (a * b) * c = a * (b * c) := by
 induction c with
 | zero => rfl
 | succ c ih =>
   change (a * b) * c + a * b = a * (b * c + b)
   rw [ih, Nat.mul_comm a (b * c + b), addMulPure,
       Nat.mul_comm (b * c) a, Nat.mul_comm b a]

private theorem addLeftCancelPure {a b c : Nat} (h : a + b = a + c) : b = c := by
 induction a with
 | zero =>
   rw [Nat.zero_add, Nat.zero_add] at h
   exact h
 | succ a ih =>
   rw [Nat.succ_add, Nat.succ_add] at h
   exact ih (Nat.succ.inj h)

private theorem appendNilPure (xs : List Char) : xs ++ [] = xs := by
 induction xs with
 | nil => rfl
 | cons x xs ih => exact congrArg (List.cons x) ih

private theorem appendAssocPure (xs ys zs : List Char) :
    (xs ++ ys) ++ zs = xs ++ (ys ++ zs) := by
 induction xs with
 | nil => rfl
 | cons x xs ih => exact congrArg (List.cons x) ih


theorem digitInjective (h : Digit c d) (g : Digit e d) : c = e := by
 let render : Nat → Char := fun k => Char.ofNat (48 + k)
 have hc : c = render d := by cases h <;> rfl
 have he : e = render d := by cases g <;> rfl
 exact hc.trans he.symm

theorem digitBounded (h : Digit c d) : d < 10 := by
 cases h <;> decide

theorem decimalLowerBound (h : Decimal cs a n) : a ≤ n := by
 induction h with
 | nil => exact Nat.le_refl _
 | @cons c d cs a n hd ht ih =>
   have hm : a * 1 ≤ a * 10 := Nat.mul_le_mul_left a (by decide)
   rw [Nat.mul_one] at hm
   exact Nat.le_trans (Nat.le_trans hm (Nat.le_add_right _ _)) ih

theorem decimalUpperBound (h : Decimal cs a n) : n < (a+1) * 10^cs.length := by
 induction h with
 | nil =>
   change _ < (_ + 1) * 1
   rw [Nat.mul_one]
   exact Nat.lt_succ_self _
 | @cons c d cs a n hd ht ih =>
   have hd' := digitBounded hd
   have hm : a * 10 + d + 1 ≤ (a + 1) * 10 := by
     rw [addMulPure, Nat.one_mul, Nat.add_assoc]
     exact Nat.add_le_add_left hd' _
   have hh := Nat.mul_le_mul_right (10 ^ cs.length) hm
   change n < (a + 1) * 10^(cs.length + 1)
   rw [Nat.pow_succ]
   rw [Nat.mul_comm (10 ^ cs.length) 10, ← mulAssocPure]
   exact Nat.le_trans ih hh

theorem decimalPositionalValue (h : Decimal (xs ++ ys) a n) : ∃ b, Decimal xs a b ∧ Decimal ys b n := by
 induction xs generalizing a with
 | nil => exact ⟨a, Decimal.nil a, h⟩
 | cons c xs ih =>
   cases h with
   | cons hd ht =>
     obtain ⟨b, hb, hy⟩ := ih ht
     exact ⟨b, Decimal.cons hd hb, hy⟩

private theorem lastDigit (h : Decimal (xs ++ [c]) a n) : ∃ b d, Decimal xs a b ∧ Digit c d ∧ n = b * 10 + d := by
 obtain ⟨b, hb, ht⟩ := decimalPositionalValue h
 cases ht with
 | cons hd ht =>
   cases ht
   exact ⟨b, _, hb, hd, rfl⟩

-- Positional uniqueness by constructive order, without omega.
private theorem constructiveCompare (u v : Nat) : u < v ∨ u = v ∨ v < u := by
 induction u generalizing v with
 | zero =>
   cases v with
   | zero => exact Or.inr (Or.inl rfl)
   | succ v => exact Or.inl (Nat.succ_le_succ (Nat.zero_le v))
 | succ u ih =>
   cases v with
   | zero => exact Or.inr (Or.inr (Nat.succ_le_succ (Nat.zero_le u)))
   | succ v =>
     cases ih v with
     | inl h => exact Or.inl (Nat.succ_le_succ h)
     | inr h =>
       cases h with
       | inl h => exact Or.inr (Or.inl (congrArg Nat.succ h))
       | inr h => exact Or.inr (Or.inr (Nat.succ_le_succ h))

private theorem splitValue (hd : d < 10) (hf : f < 10)
    (he : u * 10 + d = v * 10 + f) : u = v ∧ d = f := by
 have lessImpossible : ∀ x y i j : Nat, x < y → i < 10 → x * 10 + i = y * 10 + j → False := by
   intro x y i j hxy hi hval
   have hmul : (x + 1) * 10 ≤ y * 10 := Nat.mul_le_mul_right 10 hxy
   rw [addMulPure, Nat.one_mul] at hmul
   have hlt := Nat.add_lt_add_left hi (x * 10)
   have hle := Nat.le_trans hmul (Nat.le_add_right (y * 10) j)
   have hbad : x * 10 + i < y * 10 + j := Nat.le_trans hlt hle
   rw [hval] at hbad
   exact Nat.lt_irrefl _ hbad
 cases constructiveCompare u v with
 | inl h => exact False.elim (lessImpossible u v d f h hd he)
 | inr h =>
   cases h with
   | inl h =>
     subst v
     exact ⟨rfl, addLeftCancelPure he⟩
   | inr h => exact False.elim (lessImpossible v u f d h hf he.symm)

theorem decimalSuffixUnique (h : Decimal (xs ++ [c]) a n) (g : Decimal (ys ++ [e]) b n) : c = e := by
 obtain ⟨u, d, _, hd, hn⟩ := lastDigit h
 obtain ⟨v, f, _, hf, hm⟩ := lastDigit g
 have eq := (splitValue (digitBounded hd) (digitBounded hf) (hn.symm.trans hm)).2
 subst f
 exact digitInjective hd hf

private theorem snocInduction (P : List Char → Prop) (base : P [])
    (step : ∀ xs c, P xs → P (xs ++ [c])) (xs : List Char) : P xs := by
 have go : ∀ ys pre, P pre → P (pre ++ ys) := by
   intro ys
   induction ys with
   | nil => intro pre hp; rw [appendNilPure]; exact hp
   | cons c ys ih =>
     intro pre hp
     have h := ih (pre ++ [c]) (step pre c hp)
     rw [appendAssocPure] at h
     exact h
 exact go xs [] base

private theorem prefixPositive (h : Spelling (xs ++ [c]) n) (hx : xs ≠ []) : ∃ b d, Spelling xs b ∧ 0 < b ∧ Digit c d ∧ n = b * 10 + d := by
 cases xs with
 | nil => exact False.elim (hx rfl)
 | cons x xs =>
   have aux : ∀ zs k, Spelling zs k → zs = x :: (xs ++ [c]) → ∃ b d, Spelling (x :: xs) b ∧ 0 < b ∧ Digit c d ∧ k = b * 10 + d := by
     intro zs k hs he
     cases hs with
     | zero =>
       have ht := (List.cons.inj he).2
       have bad : xs ++ [c] ≠ [] := by
         cases xs <;> intro e <;> cases e
       exact False.elim (bad ht.symm)
     | positive hd hp ht =>
       have hh := List.cons.inj he
       cases hh.1
       rw [hh.2] at ht
       obtain ⟨b, d, hb, hc, hn⟩ := lastDigit ht
       exact ⟨b, d, Spelling.positive hd hp hb, Nat.le_trans hp (decimalLowerBound hb), hc, hn⟩
   exact aux _ _ h rfl

theorem spellingRepresentationUnique (h : Spelling xs n) (g : Spelling ys n) : xs = ys := by
 have all : ∀ xs : List Char, ∀ ys n, Spelling xs n → Spelling ys n → xs = ys := by
   apply snocInduction (fun xs => ∀ ys n, Spelling xs n → Spelling ys n → xs = ys)
   · intro ys n h g; exact False.elim (nonemptyCanonical h)
   · intro xs c ih ys
     apply snocInduction (fun ys => ∀ n, Spelling (xs ++ [c]) n → Spelling ys n → xs ++ [c] = ys)
     · intro n h g; exact False.elim (nonemptyCanonical g)
     · intro ys e _ n h g
       obtain ⟨u, d, hu, hd, hn⟩ := lastDigit (spellingDecimalSound h)
       obtain ⟨v, f, hv, hf, hm⟩ := lastDigit (spellingDecimalSound g)
       have eq := splitValue (digitBounded hd) (digitBounded hf) (hn.symm.trans hm)
       have hc := decimalSuffixUnique (spellingDecimalSound h) (spellingDecimalSound g)
       cases xs with
       | nil =>
         cases hu
         cases ys with
         | nil => exact congrArg (fun k => [k]) hc
         | cons y ys =>
           obtain ⟨b, k, hb, hp, hk, hval⟩ := prefixPositive g (by intro e; cases e)
           have eb := (splitValue (digitBounded hd) (digitBounded hk) (hn.symm.trans hval)).1
           rw [← eb] at hp
           exact False.elim (Nat.not_lt_zero _ hp)
       | cons x xs =>
         obtain ⟨b, k, hb, hp, hk, hval⟩ := prefixPositive h (by intro e; cases e)
         cases ys with
         | nil =>
           cases hv
           have eb := (splitValue (digitBounded hk) (digitBounded hf) (hval.symm.trans hm)).1
           rw [eb] at hp
           exact False.elim (Nat.not_lt_zero _ hp)
         | cons y ys =>
           obtain ⟨q, j, hq, hpos, hj, hval2⟩ := prefixPositive g (by intro e; cases e)
           have eb := (splitValue (digitBounded hk) (digitBounded hj) (hval.symm.trans hval2)).1
           subst q
           have hs := ih _ _ hb hq
           exact (congrArg (fun a => a ++ [c]) hs).trans
             (congrArg (fun k => (y :: ys) ++ [k]) hc)
 exact all xs ys n h g

theorem canonicalLengthUnique (h : Spelling xs n) (g : Spelling ys n) : xs.length = ys.length :=
 congrArg List.length (spellingRepresentationUnique h g)

theorem zeroRepresentationUnique (h : Spelling xs 0) : xs = ['0'] := spellingRepresentationUnique h Spelling.zero

theorem positiveRepresentationUnique (h : Spelling xs n) (g : Spelling ys n) (_hp : 0 < n) : xs = ys := spellingRepresentationUnique h g

theorem spellingRelationInjective (h : Spelling xs n) (g : Spelling ys n) : xs = ys := spellingRepresentationUnique h g

theorem spellingBidirectionalUnique (h : Spelling xs n) (g : Spelling ys m) : (xs = ys → n = m) ∧ (n = m → xs = ys) := by
 constructor
 · intro e; subst ys; exact spellingValueUnique h g
 · intro e; subst m; exact spellingRepresentationUnique h g
end AIpp.CRU
#print axioms AIpp.CRU.digitInjective
#print axioms AIpp.CRU.digitBounded
#print axioms AIpp.CRU.decimalLowerBound
#print axioms AIpp.CRU.decimalUpperBound
#print axioms AIpp.CRU.decimalPositionalValue
#print axioms AIpp.CRU.decimalSuffixUnique
#print axioms AIpp.CRU.spellingRepresentationUnique
#print axioms AIpp.CRU.canonicalLengthUnique
#print axioms AIpp.CRU.zeroRepresentationUnique
#print axioms AIpp.CRU.positiveRepresentationUnique
#print axioms AIpp.CRU.spellingRelationInjective
#print axioms AIpp.CRU.spellingBidirectionalUnique
