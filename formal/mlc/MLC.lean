namespace AIpp.MLC
open MLR
-- Finite protocol for the observed LRC fixture, not a general collector.
inductive Event where
 | a0 | a1 | a2 | collect | a3
 deriving DecidableEq
inductive Phase where
 | empty | one | two | three | swept | done
 deriving DecidableEq

def decode (s : String) : Option Event :=
 if s == "A 0 -" then some .a0 else
 if s == "A 1 0" then some .a1 else
 if s == "A 2 -" then some .a2 else
 if s == "C 1 0 1" then some .collect else
 if s == "A 3 -" then some .a3 else none

def next : Phase → Event → Option Phase
 | .empty, .a0 => some .one
 | .one, .a1 => some .two
 | .two, .a2 => some .three
 | .three, .collect => some .swept
 | .swept, .collect => some .swept
 | .swept, .a3 => some .done
 | _, _ => none

inductive Transition : Phase → Event → Phase → Prop where
 | a0 : Transition .empty .a0 .one
 | a1 : Transition .one .a1 .two
 | a2 : Transition .two .a2 .three
 | sweep : Transition .three .collect .swept
 | repeatSweep : Transition .swept .collect .swept
 | a3 : Transition .swept .a3 .done

theorem sound (h : next p e = some q) : Transition p e q := by
 cases p <;> cases e <;> cases h <;> constructor

theorem complete (h : Transition p e q) : next p e = some q := by
 cases h <;> rfl

def project : Phase → State
 | .empty => []
 | .one => [.live]
 | .two => [.live, .live]
 | .three => [.live, .live, .live]
 | .swept => [.live, .live, .retired]
 | .done => [.live, .live, .retired, .live]

theorem bridge (h : Transition p e q) : Step (project p) (project q) := by
 cases h with
 | a0 => exact Step.alloc
 | a1 => exact Step.alloc
 | a2 => exact Step.alloc
 | sweep => exact Step.retire (Retire.there (Retire.there Retire.here))
 | repeatSweep => exact Step.reject
 | a3 => exact Step.alloc

def replay : Phase → List Event → Option Phase
 | p, [] => some p
 | p, e :: es => match next p e with
   | none => none
   | some q => replay q es

inductive Trace : Phase → List Event → Phase → Prop where
 | nil : Trace p [] p
 | cons : Transition p e q → Trace q es r → Trace p (e :: es) r

theorem runSound (es : List Event) (p q : Phase) (h : replay p es = some q) : Trace p es q := by
 induction es generalizing p with
 | nil => cases h; exact Trace.nil
 | cons e es ih =>
   cases hn : next p e with
   | none =>
     change (match next p e with | none => none | some t => replay t es) = some q at h
     rw [hn] at h <;> contradiction
   | some t =>
     have ht : replay t es = some q := by
       change (match next p e with | none => none | some t => replay t es) = some q at h
       rw [hn] at h
       exact h
     exact Trace.cons (sound hn) (ih t ht)

theorem runComplete (h : Trace p es q) : replay p es = some q := by
 induction h with
 | nil => rfl
 | cons hs _ ih =>
   rw [replay, complete hs]
   exact ih

theorem connected (h : Trace p es q) : Run (project p) (project q) := by
 induction h with
 | nil => exact Run.nil
 | cons hs _ ih => exact Run.cons (bridge hs) ih

theorem permanent (h : Trace p es q) (d : AIpp.LIP99.Dead (project p) i) : AIpp.LIP99.Dead (project q) i :=
 AIpp.LIP99.runPermanent (connected h) d

theorem fresh : AIpp.LIP99.Live (project .done) (project .swept).length :=
 AIpp.LIP99.freshLive (project .swept)

theorem idempotent : next .swept .collect = some .swept := rfl

-- Failure returns no successor, not a claim about runtime rollback.
def apply (p : Phase) (e : Event) : Phase := (next p e).getD p
theorem rejectionPreservation (h : next p e = none) : apply p e = p := by
 unfold apply
 rw [h] <;> rfl

def decodeRows : List String → Option (List Event)
 | [] => some []
 | s :: ss => match decode s, decodeRows ss with
   | some e, some es => some (e :: es)
   | _, _ => none

def check (rows : List String) : Bool :=
 match decodeRows rows with
 | none => false
 | some es => match replay .empty es with
   | some .done => true
   | _ => false
end AIpp.MLC
#print axioms AIpp.MLC.sound
#print axioms AIpp.MLC.complete
#print axioms AIpp.MLC.bridge
#print axioms AIpp.MLC.runSound
#print axioms AIpp.MLC.runComplete
#print axioms AIpp.MLC.connected
#print axioms AIpp.MLC.permanent
#print axioms AIpp.MLC.fresh
#print axioms AIpp.MLC.idempotent
#print axioms AIpp.MLC.rejectionPreservation
