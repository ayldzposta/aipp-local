namespace AIpp.IDG
open DCP.Pure

-- Independent relational decimal grammar: no calls to the decoder.
inductive Digit : Char → Nat → Prop where
 | d0 : Digit '0' 0
 | d1 : Digit '1' 1
 | d2 : Digit '2' 2
 | d3 : Digit '3' 3
 | d4 : Digit '4' 4
 | d5 : Digit '5' 5
 | d6 : Digit '6' 6
 | d7 : Digit '7' 7
 | d8 : Digit '8' 8
 | d9 : Digit '9' 9

inductive Decimal : List Char → Nat → Nat → Prop where
 | nil (a : Nat) : Decimal [] a a
 | cons : Digit c d → Decimal cs (a * 10 + d) n → Decimal (c :: cs) a n

-- Canonical spelling and bound, independent of parser compatibility.
inductive Canonical : String → Nat → Prop where
 | intro (n : Nat) (h : n ≤ 4096) : Canonical (toString n) n

theorem digitComplete (h : Digit c d) : digit c = some d := by
 cases h <;> rfl

theorem accumulatorComplete (h : Decimal cs a n) : parseDigits cs a = some n := by
 induction h with
 | nil => rfl
 | cons hd _ ih =>
   change (digit _ >>= fun d => parseDigits _ (_ * 10 + d)) = some _
   rw [digitComplete hd]
   exact ih

theorem emptyReject : pureToNat "" = none := rfl

theorem canonicalSound (h : number s = some n) : Canonical s n := by
 cases numericSound h with
 | canonical k hb _ => exact Canonical.intro _ hb

theorem boundPreserved (h : Canonical s n) : n ≤ 4096 := by
 cases h with
 | intro _ hb => exact hb

-- Finite reflection, checked by the kernel (not native_decide).
-- Each block contains at most 64 concrete computations.
def checkRange (start : Nat) : Nat → Bool
 | 0 => true
 | k+1 => decide (number (toString (start+k)) = some (start+k)) && checkRange start k

private theorem andParts (a b : Bool) (h : (a && b) = true) : a = true ∧ b = true := by
 cases a <;> cases b <;> first | exact ⟨rfl,rfl⟩ | cases h

theorem rangeSound (start k : Nat) (h : checkRange start k = true)
    (i : Nat) (hi : i < k) : number (toString (start+i)) = some (start+i) := by
 induction k with
 | zero => exact False.elim (Nat.not_lt_zero i hi)
 | succ k ih =>
   have hp := andParts _ _ h
   have hl : i ≤ k := Nat.le_of_lt_succ hi
   cases Nat.eq_or_lt_of_le hl with
   | inl he => cases he; exact of_decide_eq_true hp.1
   | inr ht => exact ih hp.2 ht

-- The blocks are selected by quotient and remainder; arithmetic is proved separately.
def checkBlocks : Nat → Bool
 | 0 => true
 | k+1 => checkRange (k*64) 64 && checkBlocks k

theorem blocksSound (k : Nat) (h : checkBlocks k = true)
    (b : Nat) (hb : b < k) : checkRange (b*64) 64 = true := by
 induction k with
 | zero => exact False.elim (Nat.not_lt_zero b hb)
 | succ k ih =>
   have hp := andParts _ _ h
   cases Nat.eq_or_lt_of_le (Nat.le_of_lt_succ hb) with
   | inl he => cases he; exact hp.1
   | inr ht => exact ih hp.2 ht

set_option maxRecDepth 10000 in
set_option maxHeartbeats 0 in
theorem boundedCertificate : checkBlocks 64 = true := by rfl

-- Compose small certificates propositionally, without reducing a 4096-deep range.
private theorem joinRanges (start a b : Nat)
    (ha : checkRange start a = true)
    (hb : checkRange (start+a) b = true) :
    checkRange start (a+b) = true := by
 induction b with
 | zero => exact ha
 | succ b ih =>
   have hp := andParts _ _ hb
   have ht := ih hp.2
   change (decide (number (toString (start+(a+b))) = some (start+(a+b))) && checkRange start (a+b)) = true
   rw [← Nat.add_assoc, hp.1, ht]
   rfl

private theorem prefixCertificate (k : Nat) (h : k ≤ 64) :
    checkRange 0 (k*64) = true := by
 induction k with
 | zero => rfl
 | succ k ih =>
   have hk : k < 64 := Nat.lt_of_succ_le h
   have ha := ih (Nat.le_of_lt hk)
   have hb := blocksSound 64 boundedCertificate k hk
   have hc := joinRanges 0 (k*64) 64 ha (by rw [Nat.zero_add]; exact hb)
   rw [Nat.succ_mul]
   exact hc

private theorem directCertificate : checkRange 0 4096 = true :=
 prefixCertificate 64 (Nat.le_refl 64)

theorem boundedNumericRoundtrip (n : Nat) (h : n ≤ 4096) :
    number (toString n) = some n := by
 cases Nat.eq_or_lt_of_le h with
 | inl he => cases he; rfl
 | inr ht =>
   have hc := rangeSound 0 4096 directCertificate n ht
   rw [Nat.zero_add] at hc
   exact hc

theorem canonicalComplete (h : Canonical s n) : number s = some n := by
 cases h with
 | intro k hb => exact boundedNumericRoundtrip _ hb
end AIpp.IDG
#print axioms AIpp.IDG.digitComplete
#print axioms AIpp.IDG.accumulatorComplete
#print axioms AIpp.IDG.emptyReject
#print axioms AIpp.IDG.canonicalSound
#print axioms AIpp.IDG.boundPreserved
#print axioms AIpp.IDG.rangeSound
#print axioms AIpp.IDG.blocksSound
#print axioms AIpp.IDG.boundedCertificate
#print axioms AIpp.IDG.boundedNumericRoundtrip
#print axioms AIpp.IDG.canonicalComplete
