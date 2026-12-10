namespace AIpp.CSG
open DCP.Pure IDG DGE

-- Independent syntax: zero alone, or a nonzero digit followed by decimal digits.
inductive Spelling : List Char → Nat → Prop where
 | zero : Spelling ['0'] 0
 | positive : Digit c d → 0 < d → Decimal cs d n → Spelling (c :: cs) n

theorem zeroCanonical : Spelling ['0'] 0 := Spelling.zero

theorem positiveHeadNonzero (h : Spelling (c :: cs) n) (hn : c = '0' → False) : ∃ d, Digit c d ∧ 0 < d := by
 cases h with
 | zero => exact False.elim (hn rfl)
 | positive hd hp _ => exact ⟨_, hd, hp⟩

theorem nonemptyCanonical (h : Spelling [] n) : False := by cases h

theorem leadingZeroReject (h : Spelling ('0' :: c :: cs) n) : False := by
 cases h with
 | positive hd hp _ =>
   have he := digitUnique hd Digit.d0
   rw [he] at hp
   exact Nat.not_lt_zero _ hp

theorem zeroValueUnique (h : Spelling ['0'] n) : n = 0 := by
 cases h with
 | zero => rfl
 | positive hd hp _ =>
   have he := digitUnique hd Digit.d0
   rw [he] at hp
   exact False.elim (Nat.not_lt_zero _ hp)

theorem suffixDecimalSound (h : Decimal cs d n) : parseDigits cs d = some n := accumulatorComplete h

theorem spellingDecimalSound (h : Spelling cs n) : Decimal cs 0 n := by
 cases h with
 | zero => exact Decimal.cons Digit.d0 (Decimal.nil 0)
 | positive hd _ ht =>
   apply Decimal.cons hd
   rw [Nat.zero_mul, Nat.zero_add]
   exact ht

theorem spellingValueUnique (h₁ : Spelling cs n₁) (h₂ : Spelling cs n₂) : n₁ = n₂ :=
 decimalDeterministic (spellingDecimalSound h₁) (spellingDecimalSound h₂)

private theorem decimalPositive (h : Decimal cs a n) (hp : 0 < a) : 0 < n := by
 induction h with
 | nil => exact hp
 | cons hd ht ih =>
   apply ih
   exact Nat.lt_of_lt_of_le (Nat.mul_pos hp (by decide)) (Nat.le_add_right _ _)

theorem spellingPositive (h : Spelling cs n) (hz : cs = ['0'] → False) : 0 < n := by
 cases h with
 | zero => exact False.elim (hz rfl)
 | positive _ hp ht => exact decimalPositive ht hp

private theorem decimalAscii (h : Decimal cs a n) : ∀ c, c ∈ cs → ∃ d, Digit c d := by
 induction h with
 | nil => intro c hc; cases hc
 | cons hd ht ih =>
   intro c hc
   cases hc with
   | head => exact ⟨_, hd⟩
   | tail _ hm => exact ih c hm

theorem spellingAsciiOnly (h : Spelling cs n) : ∀ c, c ∈ cs → ∃ d, Digit c d :=
 decimalAscii (spellingDecimalSound h)

-- A constructive bridge for a spelling whose renderer equality is known.
theorem boundedRendererSound (h : Spelling s.toList n) : pureToNat s = some n := by
 unfold pureToNat
 cases he : s.toList with
 | nil => rw [he] at h; exact False.elim (nonemptyCanonical h)
 | cons c cs => rw [he] at h; exact accumulatorComplete (spellingDecimalSound h)

theorem boundedRendererComplete (hb : n ≤ 4096) (he : s = toString n) : Canonical s n := by
 cases he
 exact Canonical.intro n hb

theorem boundedSpellingEquivalence (hb : n ≤ 4096) :
 Canonical s n ↔ s = toString n := by
 constructor
 · intro hc; cases hc; rfl
 · intro he; exact boundedRendererComplete hb he

theorem boundedParserEquivalence (_h : Spelling s.toList n) (hb : n ≤ 4096) :
 number s = some n ↔ s = toString n :=
 ⟨fun hp => (boundedSpellingEquivalence hb).mp (canonicalSound hp),
  fun he => canonicalComplete (boundedRendererComplete hb he)⟩
end AIpp.CSG
#print axioms AIpp.CSG.zeroCanonical
#print axioms AIpp.CSG.positiveHeadNonzero
#print axioms AIpp.CSG.nonemptyCanonical
#print axioms AIpp.CSG.leadingZeroReject
#print axioms AIpp.CSG.zeroValueUnique
#print axioms AIpp.CSG.suffixDecimalSound
#print axioms AIpp.CSG.spellingDecimalSound
#print axioms AIpp.CSG.spellingValueUnique
#print axioms AIpp.CSG.spellingPositive
#print axioms AIpp.CSG.spellingAsciiOnly
#print axioms AIpp.CSG.boundedRendererSound
#print axioms AIpp.CSG.boundedRendererComplete
#print axioms AIpp.CSG.boundedSpellingEquivalence
#print axioms AIpp.CSG.boundedParserEquivalence
