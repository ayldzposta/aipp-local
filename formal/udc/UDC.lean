namespace AIpp.UDC
open IDG CSG CRU CRE CRC DCP.Pure

private theorem udcBoundedInduction (P : Nat → Prop) (step : ∀ n, (∀ k, k < n → P k) → P n) : ∀ n, P n := by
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

-- Prove the joint invariant directly over the native recursion fuel.
private theorem subAddConstructive (m n : Nat) (h : m ≤ n) : n - m + m = n := by
  induction m generalizing n with
  | zero => rfl
  | succ m ih =>
    cases n with
    | zero => exact False.elim (Nat.not_lt_zero m h)
    | succ n =>
      rw [Nat.succ_sub_succ_eq_sub, Nat.add_succ]
      exact congrArg Nat.succ (ih n (Nat.le_of_succ_le_succ h))

private theorem subAdd10 (n : Nat) (h : 10 ≤ n) : n - 10 + 10 = n := subAddConstructive 10 n h

private theorem appendAssocConstructive (xs ys zs : List Char) :
    (xs ++ ys) ++ zs = xs ++ (ys ++ zs) := by
  induction xs with
  | nil => rfl
  | cons x xs ih => exact congrArg (List.cons x) ih

private theorem goArithmetic (fuel n : Nat) (h : n < fuel) :
    Nat.div.go 10 (by decide) fuel n h * 10 +
      Nat.modCore.go 10 (by decide) fuel n h = n ∧
      Nat.modCore.go 10 (by decide) fuel n h < 10 := by
  induction fuel generalizing n with
  | zero => exact False.elim (Nat.not_lt_zero n h)
  | succ fuel ih =>
    rw [Nat.div.go.eq_2, Nat.modCore.go.eq_2]
    by_cases hn : 10 ≤ n
    · rw [dif_pos hn, dif_pos hn]
      have hs := Nat.div_rec_fuel_lemma (by decide : 0 < 10) hn h
      obtain ⟨he, hb⟩ := ih (n - 10) hs
      constructor
      · rw [Nat.succ_mul, Nat.add_assoc, Nat.add_comm 10 _, ← Nat.add_assoc, he]
        exact subAdd10 n hn
      · exact hb
    · rw [dif_neg hn, dif_neg hn]
      exact ⟨Nat.zero_add n, Nat.lt_of_not_ge hn⟩

private theorem nativeArithmetic (n : Nat) :
    n / 10 * 10 + n % 10 = n ∧ n % 10 < 10 := by
  have hg := goArithmetic (n+1) n (Nat.lt_succ_self n)
  have hd : n / 10 = Nat.div.go 10 (by decide) (n+1) n (Nat.lt_succ_self n) := by
    change Nat.div n 10 = _
    unfold Nat.div
    rw [dif_pos (by decide : 0 < 10)]
  have hm : n % 10 = Nat.modCore.go 10 (by decide) (n+1) n (Nat.lt_succ_self n) := by
    cases n with
    | zero => rfl
    | succ n =>
      change (if 10 ≤ n.succ then n.succ.modCore 10 else n.succ) = _
      by_cases hn : 10 ≤ n.succ
      · rw [if_pos hn]
        unfold Nat.modCore
        rw [dif_pos (by decide : 0 < 10)]
      · rw [if_neg hn, Nat.modCore.go.eq_2, dif_neg hn]
  rw [hd, hm]
  exact hg

theorem nativeDecomposition (n : Nat) : n / 10 * 10 + n % 10 = n := (nativeArithmetic n).1

private theorem remainderBound (n : Nat) : n % 10 < 10 := (nativeArithmetic n).2

theorem nativeDigitCorrespondence (d : Nat) (h : d < 10) : Digit d.digitChar d := by
  cases d with
  | zero => exact Digit.d0
  | succ d =>
   cases d with
   | zero => exact Digit.d1
   | succ d =>
    cases d with
    | zero => exact Digit.d2
    | succ d =>
     cases d with
     | zero => exact Digit.d3
     | succ d =>
      cases d with
      | zero => exact Digit.d4
      | succ d =>
       cases d with
       | zero => exact Digit.d5
       | succ d =>
        cases d with
        | zero => exact Digit.d6
        | succ d =>
         cases d with
         | zero => exact Digit.d7
         | succ d =>
          cases d with
          | zero => exact Digit.d8
          | succ d =>
           cases d with
           | zero => exact Digit.d9
           | succ d =>
            exact False.elim (Nat.not_lt_zero d (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (h))))))))))))

private theorem single (hd : Digit c d) : Spelling [c] d := by
  cases hd with
  | d0 => exact Spelling.zero
  | d1 => exact Spelling.positive Digit.d1 (by decide) (Decimal.nil 1)
  | d2 => exact Spelling.positive Digit.d2 (by decide) (Decimal.nil 2)
  | d3 => exact Spelling.positive Digit.d3 (by decide) (Decimal.nil 3)
  | d4 => exact Spelling.positive Digit.d4 (by decide) (Decimal.nil 4)
  | d5 => exact Spelling.positive Digit.d5 (by decide) (Decimal.nil 5)
  | d6 => exact Spelling.positive Digit.d6 (by decide) (Decimal.nil 6)
  | d7 => exact Spelling.positive Digit.d7 (by decide) (Decimal.nil 7)
  | d8 => exact Spelling.positive Digit.d8 (by decide) (Decimal.nil 8)
  | d9 => exact Spelling.positive Digit.d9 (by decide) (Decimal.nil 9)

-- Accumulator invariant: an independently canonical prefix exists for every suffix.
private theorem coreSound (fuel n : Nat) (h : n < fuel) (ds : List Char) :
    ∃ xs, Spelling xs n ∧ Nat.toDigitsCore 10 fuel n ds = xs ++ ds := by
  induction fuel generalizing n ds with
  | zero => exact False.elim (Nat.not_lt_zero _ h)
  | succ fuel ih =>
    have hd := nativeDigitCorrespondence (n % 10) (remainderBound n)
    have he := nativeDecomposition n
    by_cases hz : n / 10 = 0
    · have hn : n % 10 = n := by
        calc
          n % 10 = 0 * 10 + n % 10 := (Nat.zero_add _).symm
          _ = n / 10 * 10 + n % 10 := congrArg (fun q : Nat => q * 10 + n % 10) hz.symm
          _ = n := he
      refine ⟨[(n % 10).digitChar], ?_, ?_⟩
      · exact Eq.mp (congrArg (fun k => Spelling [(n % 10).digitChar] k) hn) (single hd)
      · exact by
          rw [Nat.toDigitsCore.eq_2, if_pos hz]
          rfl
    · have hp : 0 < n / 10 := Nat.pos_of_ne_zero hz
      have hl : n / 10 < n := Eq.mp (congrArg (fun k : Nat => n / 10 < k) he) (quotientSmaller (d := n % 10) hp)
      have hf : n / 10 < fuel := Nat.lt_of_lt_of_le hl (Nat.le_of_lt_succ h)
      obtain ⟨xs, hs, eq⟩ := ih (n / 10) hf ((n % 10).digitChar :: ds)
      refine ⟨xs ++ [(n % 10).digitChar], ?_, ?_⟩
      · exact Eq.mp (congrArg (fun k => Spelling (xs ++ [(n % 10).digitChar]) k) he) (positiveAppend hs hp hd)
      · rw [Nat.toDigitsCore.eq_2, if_neg hz, appendAssocConstructive]
        exact eq

private theorem accumulatorCorrespondence (fuel n : Nat) (h : n < fuel) (ds : List Char) :
    Nat.toDigitsCore 10 fuel n ds = URC.renderFuel fuel n ++ ds := by
  obtain ⟨xs, hs, he⟩ := coreSound fuel n h ds
  exact he.trans (congrArg (fun ys => ys ++ ds) (spellingRepresentationUnique hs (URC.renderFuelSound fuel n h)))

private theorem appendNilConstructive (xs : List Char) : xs ++ [] = xs := by
  induction xs with
  | nil => rfl
  | cons x xs ih => exact congrArg (List.cons x) ih

theorem nativeSpellingSound (n : Nat) : Spelling (toString n).toList n := by
  obtain ⟨xs, hs, he⟩ := coreSound (n+1) n (Nat.lt_succ_self n) []
  have eq : (toString n).toList = xs := by
    change (Nat.toDigitsCore 10 (n+1) n []).asString.toList = xs
    have hr := appendNilConstructive xs
    exact (congrArg (fun cs : List Char => cs.asString.toList) (he.trans hr))
  exact eq.symm ▸ hs

theorem nativeRendererUniversal (n : Nat) : URC.render n = (toString n).toList := URC.nativeRendererBridge (nativeSpellingSound n)
theorem nativeRendererComplete (h : Spelling xs n) : (toString n).toList = xs := spellingRepresentationUnique (nativeSpellingSound n) h
theorem nativeRendererCanonical (n : Nat) : CanonicalInput (toString n).toList := ⟨n,nativeSpellingSound n⟩
theorem nativeParserRoundtrip (n : Nat) : parseDigits (toString n).toList 0 = some n := parserComplete (nativeSpellingSound n)
theorem nativeCanonicalRoundtrip (hc : CanonicalInput xs) (hp : parseDigits xs 0 = some n) : (toString n).toList = xs := nativeRendererComplete (parserSoundOnCanonical hc hp)
theorem nativeRendererInjective {n m : Nat} (h : (toString n).toList = (toString m).toList) : n = m := spellingValueUnique (nativeSpellingSound n) (h.symm ▸ nativeSpellingSound m)
theorem nativeRendererNonempty (n : Nat) : (toString n).toList = [] → False := canonicalNonempty (nativeRendererCanonical n)
theorem nativeRendererZero : (toString (0 : Nat)).toList = ['0'] := nativeRendererComplete Spelling.zero
theorem nativeLeadingZeroReject {n : Nat} (h : (toString n).toList = '0' :: c :: cs) : False := leadingZeroReject (h ▸ nativeSpellingSound n)
end AIpp.UDC
#print axioms AIpp.UDC.nativeDecomposition
#print axioms AIpp.UDC.nativeDigitCorrespondence
#print axioms AIpp.UDC.nativeSpellingSound
#print axioms AIpp.UDC.nativeRendererUniversal
#print axioms AIpp.UDC.nativeRendererComplete
#print axioms AIpp.UDC.nativeRendererCanonical
#print axioms AIpp.UDC.nativeParserRoundtrip
#print axioms AIpp.UDC.nativeCanonicalRoundtrip
#print axioms AIpp.UDC.nativeRendererInjective
#print axioms AIpp.UDC.nativeRendererNonempty
#print axioms AIpp.UDC.nativeRendererZero
#print axioms AIpp.UDC.nativeLeadingZeroReject
