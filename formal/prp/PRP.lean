namespace AIpp.PRP
open IDG CSG CRU CRE CRC DCP.Pure PRC2
-- Conditional observation contract, not a mechanization of Rust execution.
def Agrees (n : Nat) (i m : List Char) : Prop := Spelling i n ∧ Spelling m n
theorem interpreterModel (h : Agrees n i m) : i = model n := observedCorrespondence n i h.1
theorem mirModel (h : Agrees n i m) : m = model n := observedCorrespondence n m h.2
theorem pathsEqual (h : Agrees n i m) : i = m := (interpreterModel h).trans (mirModel h).symm
theorem interpreterParse (h : Agrees n i m) : parseDigits i 0 = some n := (congrArg (fun x => parseDigits x 0) (interpreterModel h)).trans (UDC.nativeParserRoundtrip n)
theorem mirParse (h : Agrees n i m) : parseDigits m 0 = some n := (congrArg (fun x => parseDigits x 0) (mirModel h)).trans (UDC.nativeParserRoundtrip n)
theorem modelWitness (n : Nat) : Agrees n (model n) (model n) := ⟨UDC.nativeSpellingSound n, UDC.nativeSpellingSound n⟩
theorem swapPaths (h : Agrees n i m) : Agrees n m i := ⟨h.2,h.1⟩
theorem interpreterCanonical (h : Agrees n i m) : CanonicalInput i := Eq.mp (congrArg CanonicalInput (interpreterModel h).symm) (modelCanonical n)
theorem mirCanonical (h : Agrees n i m) : CanonicalInput m := Eq.mp (congrArg CanonicalInput (mirModel h).symm) (modelCanonical n)
theorem interpreterZero (h : Agrees 0 i m) : i = ['0'] := (interpreterModel h).trans modelZero
theorem mirZero (h : Agrees 0 i m) : m = ['0'] := (mirModel h).trans modelZero
theorem pathValueUnique (h : Agrees n i m) (g : Agrees k i j) : n = k := modelInjective ((interpreterModel h).symm.trans (interpreterModel g))
end AIpp.PRP
#print axioms AIpp.PRP.interpreterModel
#print axioms AIpp.PRP.mirModel
#print axioms AIpp.PRP.pathsEqual
#print axioms AIpp.PRP.interpreterParse
#print axioms AIpp.PRP.mirParse
#print axioms AIpp.PRP.modelWitness
#print axioms AIpp.PRP.swapPaths
#print axioms AIpp.PRP.interpreterCanonical
#print axioms AIpp.PRP.mirCanonical
#print axioms AIpp.PRP.interpreterZero
#print axioms AIpp.PRP.mirZero
#print axioms AIpp.PRP.pathValueUnique
