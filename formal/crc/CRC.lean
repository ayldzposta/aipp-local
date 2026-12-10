namespace AIpp.CRC
open IDG CSG CRU CRE DGE DCP.Pure

def CanonicalInput (xs : List Char) : Prop := ∃ n, Spelling xs n

theorem parserSoundOnCanonical (hc : CanonicalInput xs) (hp : parseDigits xs 0 = some n) : Spelling xs n := by
 obtain ⟨m, hm⟩ := hc
 have he := Option.some.inj ((accumulatorComplete (spellingDecimalSound hm)).symm.trans hp)
 exact he ▸ hm

theorem parserComplete (h : Spelling xs n) : parseDigits xs 0 = some n := accumulatorComplete (spellingDecimalSound h)

theorem parserEquivalence (hc : CanonicalInput xs) : Spelling xs n ↔ parseDigits xs 0 = some n :=
 ⟨parserComplete, parserSoundOnCanonical hc⟩

theorem parserDefined (hc : CanonicalInput xs) : ∃ n, parseDigits xs 0 = some n := by
 obtain ⟨n,h⟩ := hc
 exact ⟨n,parserComplete h⟩

theorem parserSurjective (n : Nat) : ∃ xs, CanonicalInput xs ∧ parseDigits xs 0 = some n := by
 obtain ⟨xs,h⟩ := spellingRepresentationExists n
 exact ⟨xs,⟨n,h⟩,parserComplete h⟩

theorem parserInjective (hx : CanonicalInput xs) (hy : CanonicalInput ys) (px : parseDigits xs 0 = some n) (py : parseDigits ys 0 = some n) : xs = ys :=
 spellingRepresentationUnique (parserSoundOnCanonical hx px) (parserSoundOnCanonical hy py)

theorem parserUniquePreimage (n : Nat) : ∃ xs, CanonicalInput xs ∧ parseDigits xs 0 = some n ∧ ∀ ys, CanonicalInput ys → parseDigits ys 0 = some n → ys = xs := by
 obtain ⟨xs,hc,hp⟩ := parserSurjective n
 exact ⟨xs,hc,hp,fun ys hy py => parserInjective hy hc py hp⟩

theorem canonicalNonempty (hc : CanonicalInput xs) : xs = [] → False := by
 obtain ⟨n,h⟩ := hc
 intro e
 exact nonemptyCanonical (e ▸ h)

theorem canonicalRejectLeadingZero : CanonicalInput ('0' :: c :: cs) → False := by
 intro hc
 obtain ⟨n,h⟩ := hc
 exact leadingZeroReject h

theorem stringParserComplete (h : Spelling s.toList n) : pureToNat s = some n := boundedRendererSound h

theorem stringParserSound (hc : CanonicalInput s.toList) (hp : pureToNat s = some n) : Spelling s.toList n := by
 obtain ⟨m,h⟩ := hc
 have he := Option.some.inj ((stringParserComplete h).symm.trans hp)
 exact he ▸ h

theorem rendererConditional (he : s = toString n) (hc : Spelling s.toList n) : pureToNat (toString n) = some n := by
 exact he ▸ stringParserComplete hc
end AIpp.CRC
#print axioms AIpp.CRC.parserSoundOnCanonical
#print axioms AIpp.CRC.parserComplete
#print axioms AIpp.CRC.parserEquivalence
#print axioms AIpp.CRC.parserDefined
#print axioms AIpp.CRC.parserSurjective
#print axioms AIpp.CRC.parserInjective
#print axioms AIpp.CRC.parserUniquePreimage
#print axioms AIpp.CRC.canonicalNonempty
#print axioms AIpp.CRC.canonicalRejectLeadingZero
#print axioms AIpp.CRC.stringParserComplete
#print axioms AIpp.CRC.stringParserSound
#print axioms AIpp.CRC.rendererConditional
