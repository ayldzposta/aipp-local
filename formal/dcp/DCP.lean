namespace AIpp.DCP.Pure
open GLD

def digit (c : Char) : Option Nat :=
 if c == '0' then some 0 else if c == '1' then some 1 else
 if c == '2' then some 2 else if c == '3' then some 3 else
 if c == '4' then some 4 else if c == '5' then some 5 else
 if c == '6' then some 6 else if c == '7' then some 7 else
 if c == '8' then some 8 else if c == '9' then some 9 else none

def parseDigits : List Char → Nat → Option Nat
 | [], acc => some acc
 | c :: cs, acc => do
   let d ← digit c
   parseDigits cs (acc * 10 + d)

def pureToNat (s : String) : Option Nat :=
 match s.toList with
 | [] => none
 | cs => parseDigits cs 0

def splitChars : List Char → List Char → List String
 | [], acc => [String.mk acc.reverse]
 | c :: cs, acc =>
   if c == ' ' then String.mk acc.reverse :: splitChars cs []
   else splitChars cs (c :: acc)

def pureSplit (s : String) : List String := splitChars s.toList []

def number (s : String) : Option Nat := do
 let n ← pureToNat s
 if decide (n ≤ 4096) && s == toString n then some n else none

def numbers : List String → Option (List Nat)
 | [] => some []
 | x :: xs => do
   let n ← number x
   let ns ← numbers xs
   pure (n :: ns)

def refs (xs : List String) : Option (List Nat) :=
 if xs == ["-"] then some [] else if xs.isEmpty then none else numbers xs

def parse (s : String) : Option Event :=
 match pureSplit s with
 | "A" :: n :: xs => do
   let i ← number n
   let rs ← refs xs
   pure (.alloc i rs)
 | "C" :: root :: xs => do
   let rs ← refs [root]
   let ss ← refs xs
   pure (.collect rs ss)
 | _ => none

-- Legacy wire protocol supports at most one root. Canonicality checked by re-encoding.
def decode (s : String) : Option Event := do
 let e ← parse s
 if encode e == s then some e else none

def decodeRows : List String → Option (List Event)
 | [] => some []
 | x :: xs => do
   let e ← decode x
   let es ← decodeRows xs
   pure (e :: es)

-- Independent canonical spelling relation, with explicit parser compatibility.
-- Decimal parser completeness is not assumed or proved here.
inductive NumericWire : String → Nat → Prop where
 | canonical (n : Nat) (bound : n ≤ 4096) (parsed : pureToNat (toString n) = some n) : NumericWire (toString n) n

private theorem andTrueParts (a b : Bool) (h : (a && b) = true) : a = true ∧ b = true := by
 cases a <;> cases b <;> first | exact ⟨rfl, rfl⟩ | cases h

theorem numericSound (h : number s = some n) : NumericWire s n := by
 cases hp : pureToNat s with
 | none =>
   change (pureToNat s >>= fun j => if decide (j ≤ 4096) && s == toString j then some j else none) = some n at h
   rw [hp] at h
   cases h
 | some k =>
   change (pureToNat s >>= fun j => if decide (j ≤ 4096) && s == toString j then some j else none) = some n at h
   rw [hp] at h
   change (if decide (k ≤ 4096) && s == toString k then some k else none) = some n at h
   split at h
   · rename_i hc
     have hb := andTrueParts _ _ hc
     have hs : s = toString k := LawfulBEq.eq_of_beq hb.2
     have hk := Option.some.inj h
     subst n
     subst s
     exact NumericWire.canonical k (of_decide_eq_true hb.1) hp
   · cases h

private theorem numericCompleteCanonical (k : Nat) (hb : k ≤ 4096)
    (hp : pureToNat (toString k) = some k) : number (toString k) = some k := by
 change (pureToNat (toString k) >>= fun j => if decide (j ≤ 4096) && toString k == toString j then some j else none) = some k
 rw [hp]
 change (if decide (k ≤ 4096) && toString k == toString k then some k else none) = some k
 have hd : decide (k ≤ 4096) = true := decide_eq_true hb
 have he : (toString k == toString k) = true := LawfulBEq.rfl
 rw [hd, he]
 rfl

theorem numericComplete (h : NumericWire s n) : number s = some n :=
 match h with
 | .canonical k hb hp => numericCompleteCanonical k hb hp

-- Parser compatibility is explicit: this is not an independent row grammar.
def Compatible (e : Event) : Prop := parse (encode e) = some e

theorem canonicality (h : decode s = some e) : encode e = s := by
 cases hp : parse s with
 | none =>
   change (parse s >>= fun j => if encode j == s then some j else none) = some e at h
   rw [hp] at h
   cases h
 | some k =>
   change (parse s >>= fun j => if encode j == s then some j else none) = some e at h
   rw [hp] at h
   change (if encode k == s then some k else none) = some e at h
   split at h
   · rename_i hc
     exact (Option.some.inj h) ▸ (LawfulBEq.eq_of_beq hc)
   · cases h

theorem roundtrip (h : Compatible e) : decode (encode e) = some e := by
 unfold Compatible at h
 change (parse (encode e) >>= fun j => if encode j == encode e then some j else none) = some e
 rw [h]
 change (if encode e == encode e then some e else none) = some e
 have he : (encode e == encode e) = true := LawfulBEq.rfl
 rw [he]
 rfl

theorem sequenceRoundtrip (es : List Event) (h : ∀ e ∈ es, Compatible e) : decodeRows (es.map encode) = some es := by
 induction es with
 | nil => rfl
 | cons e es ih =>
   have he : Compatible e := h e (List.Mem.head _)
   have ht : ∀ x ∈ es, Compatible x := fun x hx => h x (List.Mem.tail e hx)
   change (decode (encode e) >>= fun x => decodeRows (es.map encode) >>= fun xs => some (x :: xs)) = some (e :: es)
   rw [roundtrip he]
   change (decodeRows (es.map encode) >>= fun xs => some (e :: xs)) = some (e :: es)
   rw [ih ht]
   rfl
end AIpp.DCP.Pure
#print axioms AIpp.DCP.Pure.digit
#print axioms AIpp.DCP.Pure.parseDigits
#print axioms AIpp.DCP.Pure.pureToNat
#print axioms AIpp.DCP.Pure.splitChars
#print axioms AIpp.DCP.Pure.pureSplit
#print axioms AIpp.DCP.Pure.number
#print axioms AIpp.DCP.Pure.numbers
#print axioms AIpp.DCP.Pure.refs
#print axioms AIpp.DCP.Pure.parse
#print axioms AIpp.DCP.Pure.decode
#print axioms AIpp.DCP.Pure.decodeRows
#print axioms AIpp.DCP.Pure.NumericWire
#print axioms AIpp.DCP.Pure.Compatible
#print axioms AIpp.DCP.Pure.numericSound
#print axioms AIpp.DCP.Pure.numericComplete
#print axioms AIpp.DCP.Pure.canonicality
#print axioms AIpp.DCP.Pure.roundtrip
#print axioms AIpp.DCP.Pure.sequenceRoundtrip
