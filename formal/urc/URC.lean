namespace AIpp.URC
open IDG CSG CRU CRE CRC DCP.Pure

-- Explicit finite digit proof, without native_decide.
theorem digitRender (d : Nat) (h : d < 10) : Digit (Char.ofNat (48+d)) d := by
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

private theorem singleDigit (hd : Digit c d) : Spelling [c] d := by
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

-- Constructive certificate for decimal division; native arithmetic is only a candidate.
private structure Split10 (n : Nat) where
 q : Nat
 r : Nat
 bound : r < 10
 equation : q * 10 + r = n

private theorem carryStep (q : Nat) : (q * 10 + 9).succ = (q + 1) * 10 + 0 := by
 have distrib : ∀ k : Nat, (q + 1) * k = q * k + k := by
   intro k
   induction k with
   | zero => rfl
   | succ k ih =>
     change (q + 1) * k + (q + 1) = (q * k + q) + (k + 1)
     rw [ih, Nat.add_assoc, ← Nat.add_assoc k q 1, Nat.add_comm k q,
         Nat.add_assoc q k 1, ← Nat.add_assoc (q * k) q (k + 1)]
 exact (distrib 10).symm

private theorem nextBound (r : Nat) (h : r < 10) (hn : r ≠ 9) : r+1 < 10 := by
 cases r with
 | zero => decide
 | succ r =>
  cases r with
  | zero => decide
  | succ r =>
   cases r with
   | zero => decide
   | succ r =>
    cases r with
    | zero => decide
    | succ r =>
     cases r with
     | zero => decide
     | succ r =>
      cases r with
      | zero => decide
      | succ r =>
       cases r with
       | zero => decide
       | succ r =>
        cases r with
        | zero => decide
        | succ r =>
         cases r with
         | zero => decide
         | succ r =>
          cases r with
          | zero => exact False.elim (hn rfl)
          | succ r =>
           exact False.elim (Nat.not_lt_zero r (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (Nat.lt_of_succ_lt_succ (h))))))))))))

private def splitStep (n : Nat) (s : Split10 n) : Split10 (n+1) :=
 if h : s.r = 9 then
   ⟨s.q+1, 0, by decide,
     (carryStep s.q).symm.trans (congrArg Nat.succ ((congrArg (fun r => s.q*10+r) h.symm).trans s.equation))⟩
 else
   ⟨s.q, s.r+1, nextBound s.r s.bound h, congrArg Nat.succ s.equation⟩

private def splitFallback (n : Nat) : Split10 n :=
 Nat.rec (motive := Split10) ⟨0,0,by decide,rfl⟩ splitStep n

private def split10 (n : Nat) : Split10 n :=
 let q := n / 10
 let r := n % 10
 if hb : r < 10 then
   if he : q*10+r = n then ⟨q,r,hb,he⟩ else splitFallback n
 else splitFallback n

-- Native division is checked before use; the constructive fallback is total.
def renderFuel : Nat → Nat → List Char
 | 0, _ => []
 | fuel+1, n =>
   let s := split10 n
   let c := Char.ofNat (48 + s.r)
   match s.q with
   | 0 => [c]
   | q+1 => renderFuel fuel (q+1) ++ [c]

def render (n : Nat) : List Char := renderFuel (n+1) n

theorem renderFuelSound (fuel n : Nat) (h : n < fuel) : Spelling (renderFuel fuel n) n := by
 induction fuel generalizing n with
 | zero => exact False.elim (Nat.not_lt_zero _ h)
 | succ fuel ih =>
   let s := split10 n
   have hd := digitRender s.r s.bound
   have he := s.equation
   change Spelling (match s.q with | 0 => [Char.ofNat (48+s.r)] | q+1 => renderFuel fuel (q+1) ++ [Char.ofNat (48+s.r)]) n
   cases hq : s.q with
   | zero =>
     have hn : s.r = n := by
       rw [hq, Nat.zero_mul, Nat.zero_add] at he
       exact he
     exact Eq.mp (congrArg (fun k => Spelling [Char.ofNat (48+s.r)] k) hn) (singleDigit hd)
   | succ q =>
     rw [hq] at he
     have hp : 0 < q+1 := Nat.succ_le_succ (Nat.zero_le q)
     have hl : q+1 < n := he ▸ quotientSmaller (d := s.r) hp
     have hf : q+1 < fuel := Nat.lt_of_lt_of_le hl (Nat.le_of_lt_succ h)
     exact Eq.mp (congrArg (fun k => Spelling (renderFuel fuel (q+1) ++ [Char.ofNat (48+s.r)]) k) he) (positiveAppend (ih (q+1) hf) hp hd)

theorem rendererSound (n : Nat) : Spelling (render n) n := renderFuelSound (n+1) n (Nat.lt_succ_self n)
theorem rendererComplete (h : Spelling xs n) : render n = xs := spellingRepresentationUnique (rendererSound n) h
theorem rendererCanonical (n : Nat) : CanonicalInput (render n) := ⟨n,rendererSound n⟩
theorem parserRenderer (n : Nat) : parseDigits (render n) 0 = some n := parserComplete (rendererSound n)
theorem rendererParser (hc : CanonicalInput xs) (hp : parseDigits xs 0 = some n) : render n = xs := rendererComplete (parserSoundOnCanonical hc hp)
theorem rendererInjective (h : render n = render m) : n = m := spellingValueUnique (rendererSound n) (h.symm ▸ rendererSound m)
theorem rendererNonempty (n : Nat) : render n = [] → False := canonicalNonempty (rendererCanonical n)
theorem rendererZero : render 0 = ['0'] := rendererComplete Spelling.zero
theorem rendererUnique (n : Nat) : ∃ xs, xs = render n ∧ Spelling xs n := ⟨render n,rfl,rendererSound n⟩
theorem nativeRendererBridge (h : Spelling (toString n).toList n) : render n = (toString n).toList := rendererComplete h
end AIpp.URC
#print axioms AIpp.URC.digitRender
#print axioms AIpp.URC.renderFuelSound
#print axioms AIpp.URC.rendererSound
#print axioms AIpp.URC.rendererComplete
#print axioms AIpp.URC.rendererCanonical
#print axioms AIpp.URC.parserRenderer
#print axioms AIpp.URC.rendererParser
#print axioms AIpp.URC.rendererInjective
#print axioms AIpp.URC.rendererNonempty
#print axioms AIpp.URC.rendererZero
#print axioms AIpp.URC.rendererUnique
#print axioms AIpp.URC.nativeRendererBridge
