namespace AIpp.PRC2
open IDG CSG CRU CRE CRC DCP.Pure UDC
-- Mathematical model of the nonnegative integer formatting contract.
-- This is not an extraction or verification of Rust std::fmt.
def I64Domain (n : Nat) : Prop := n < 9223372036854775808
def U8Domain (n : Nat) : Prop := n < 256
def model (n : Nat) : List Char := (toString n).toList

theorem modelCorrespondence (n : Nat) : URC.render n = model n := nativeRendererUniversal n
theorem i64Sound (n : Nat) (_h : I64Domain n) : Spelling (model n) n := nativeSpellingSound n
theorem u8Sound (n : Nat) (_h : U8Domain n) : Spelling (model n) n := nativeSpellingSound n
theorem i64Roundtrip (n : Nat) (_h : I64Domain n) : parseDigits (model n) 0 = some n := nativeParserRoundtrip n
theorem u8Roundtrip (n : Nat) (_h : U8Domain n) : parseDigits (model n) 0 = some n := nativeParserRoundtrip n
theorem modelCanonical (n : Nat) : CanonicalInput (model n) := nativeRendererCanonical n
theorem modelComplete (h : Spelling xs n) : model n = xs := nativeRendererComplete h
theorem modelInjective {n m : Nat} (h : model n = model m) : n = m := nativeRendererInjective h
theorem modelNonempty (n : Nat) : model n = [] → False := nativeRendererNonempty n
theorem modelZero : model 0 = ['0'] := nativeRendererZero
theorem modelLeadingZeroReject {n : Nat} (h : model n = '0' :: c :: cs) : False := nativeLeadingZeroReject h
theorem observedCorrespondence (n : Nat) (observed : List Char) (h : Spelling observed n) : observed = model n := (nativeRendererComplete h).symm
end AIpp.PRC2
#print axioms AIpp.PRC2.modelCorrespondence
#print axioms AIpp.PRC2.i64Sound
#print axioms AIpp.PRC2.u8Sound
#print axioms AIpp.PRC2.i64Roundtrip
#print axioms AIpp.PRC2.u8Roundtrip
#print axioms AIpp.PRC2.modelCanonical
#print axioms AIpp.PRC2.modelComplete
#print axioms AIpp.PRC2.modelInjective
#print axioms AIpp.PRC2.modelNonempty
#print axioms AIpp.PRC2.modelZero
#print axioms AIpp.PRC2.modelLeadingZeroReject
#print axioms AIpp.PRC2.observedCorrespondence
