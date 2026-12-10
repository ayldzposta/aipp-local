namespace AIpp.DGE
open DCP.Pure IDG

theorem digitSound (h : digit c = some d) : Digit c d := by
 unfold digit at h
 split at h
 · rename_i hc
   have he : c = '0' := LawfulBEq.eq_of_beq hc
   have hd := Option.some.inj h
   subst c
   subst d
   exact Digit.d0
 split at h
 · rename_i hc
   have he : c = '1' := LawfulBEq.eq_of_beq hc
   have hd := Option.some.inj h
   subst c
   subst d
   exact Digit.d1
 split at h
 · rename_i hc
   have he : c = '2' := LawfulBEq.eq_of_beq hc
   have hd := Option.some.inj h
   subst c
   subst d
   exact Digit.d2
 split at h
 · rename_i hc
   have he : c = '3' := LawfulBEq.eq_of_beq hc
   have hd := Option.some.inj h
   subst c
   subst d
   exact Digit.d3
 split at h
 · rename_i hc
   have he : c = '4' := LawfulBEq.eq_of_beq hc
   have hd := Option.some.inj h
   subst c
   subst d
   exact Digit.d4
 split at h
 · rename_i hc
   have he : c = '5' := LawfulBEq.eq_of_beq hc
   have hd := Option.some.inj h
   subst c
   subst d
   exact Digit.d5
 split at h
 · rename_i hc
   have he : c = '6' := LawfulBEq.eq_of_beq hc
   have hd := Option.some.inj h
   subst c
   subst d
   exact Digit.d6
 split at h
 · rename_i hc
   have he : c = '7' := LawfulBEq.eq_of_beq hc
   have hd := Option.some.inj h
   subst c
   subst d
   exact Digit.d7
 split at h
 · rename_i hc
   have he : c = '8' := LawfulBEq.eq_of_beq hc
   have hd := Option.some.inj h
   subst c
   subst d
   exact Digit.d8
 split at h
 · rename_i hc
   have he : c = '9' := LawfulBEq.eq_of_beq hc
   have hd := Option.some.inj h
   subst c
   subst d
   exact Digit.d9
 cases h

theorem digitEquivalence : Digit c d ↔ digit c = some d :=
 ⟨digitComplete, digitSound⟩

theorem digitUnique (h₁ : Digit c d₁) (h₂ : Digit c d₂) : d₁ = d₂ :=
 Option.some.inj ((digitComplete h₁).symm.trans (digitComplete h₂))

theorem invalidReject (h : ∀ d, Digit c d → False) : digit c = none := by
 cases he : digit c with
 | none => rfl
 | some d => exact False.elim (h d (digitSound he))

theorem decimalSound (h : parseDigits cs a = some n) : Decimal cs a n := by
 induction cs generalizing a with
 | nil =>
   change some a = some n at h
   have he := Option.some.inj h
   subst n
   exact Decimal.nil a
 | cons c cs ih =>
   change (digit c >>= fun d => parseDigits cs (a * 10 + d)) = some n at h
   cases hd : digit c with
   | none => rw [hd] at h; cases h
   | some d =>
     rw [hd] at h
     exact Decimal.cons (digitSound hd) (ih (a := a * 10 + d) h)

theorem decimalEquivalence : Decimal cs a n ↔ parseDigits cs a = some n :=
 ⟨accumulatorComplete, decimalSound⟩

theorem decimalDeterministic (h₁ : Decimal cs a n₁) (h₂ : Decimal cs a n₂) : n₁ = n₂ :=
 Option.some.inj ((accumulatorComplete h₁).symm.trans (accumulatorComplete h₂))

theorem canonicalUnique (h₁ : Canonical s n₁) (h₂ : Canonical s n₂) : n₁ = n₂ :=
 Option.some.inj ((canonicalComplete h₁).symm.trans (canonicalComplete h₂))

theorem canonicalEquivalence : Canonical s n ↔ number s = some n :=
 ⟨canonicalComplete, canonicalSound⟩

theorem decimalReject (h : ∀ n, Decimal cs a n → False) : parseDigits cs a = none := by
 cases he : parseDigits cs a with
 | none => rfl
 | some n => exact False.elim (h n (decimalSound he))

theorem digitBound (h : Digit c d) : d ≤ 9 := by
 cases h <;> decide

theorem nonemptySound (h : pureToNat (String.mk (c :: cs)) = some n) : Decimal (c :: cs) 0 n :=
 decimalSound h
end AIpp.DGE
#print axioms AIpp.DGE.digitSound
#print axioms AIpp.DGE.digitEquivalence
#print axioms AIpp.DGE.digitUnique
#print axioms AIpp.DGE.invalidReject
#print axioms AIpp.DGE.decimalSound
#print axioms AIpp.DGE.decimalEquivalence
#print axioms AIpp.DGE.decimalDeterministic
#print axioms AIpp.DGE.canonicalUnique
#print axioms AIpp.DGE.canonicalEquivalence
#print axioms AIpp.DGE.decimalReject
#print axioms AIpp.DGE.digitBound
#print axioms AIpp.DGE.nonemptySound
