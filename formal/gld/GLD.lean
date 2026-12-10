namespace AIpp.GLD
open MLR
inductive Event where
 | alloc (ordinal : Nat) (refs : List Nat)
 | collect (roots survivors : List Nat)
 deriving DecidableEq, Repr

def number (s : String) : Option Nat := do
 let n ← s.toNat?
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
 match s.splitOn " " with
 | "A" :: n :: xs => do
   let i ← number n
   let rs ← refs xs
   pure (.alloc i rs)
 | "C" :: root :: xs => do
   let rs ← refs [root]
   let ss ← refs xs
   pure (.collect rs ss)
 | _ => none

def renderRefs (xs : List Nat) : String :=
 if xs.isEmpty then "-" else String.intercalate " " (xs.map toString)
def encode : Event → String
 | .alloc n rs => "A " ++ toString n ++ " " ++ renderRefs rs
 | .collect rs ss => "C " ++ renderRefs rs ++ " " ++ renderRefs ss
-- Legacy wire protocol supports at most one root. Canonicality checked by re-encoding.
def decode (s : String) : Option Event := do
 let e ← parse s
 if encode e == s then some e else none

def liveAt (s : State) (i : Nat) : Bool :=
 match s[i]? with | some .live => true | _ => false

def retireExcept (s : State) (keep : List Nat) (i : Nat) : State :=
 match s with
 | [] => []
 | x :: xs => (if keep.contains i then x else Life.retired) :: retireExcept xs keep (i+1)

def next (s : State) : Event → Option State
 | .alloc n rs => if n == s.length && rs.all (liveAt s) then some (s ++ [Life.live]) else none
 | .collect rs ss => if rs.all (liveAt s) && ss.all (liveAt s) && rs.all (fun i => ss.contains i) then some (retireExcept s ss 0) else none

def replay (s : State) : List Event → Option State
 | [] => some s
 | e :: es => do
   let t ← next s e
   replay t es

def decodeRows : List String → Option (List Event)
 | [] => some []
 | x :: xs => do
   let e ← decode x
   let es ← decodeRows xs
   pure (e :: es)
def check (rows : List String) : Option State := do
 let es ← decodeRows rows
 replay [] es

theorem retireLength (s : State) (keep : List Nat) (i : Nat) : (retireExcept s keep i).length = s.length := by
 induction s generalizing i with
 | nil => rfl
 | cons x xs ih => exact congrArg Nat.succ (ih (i+1))

theorem appendRun (h : Run s t) (k : Run t u) : Run s u := by
 induction h with
 | nil => exact k
 | cons hs _ ih => exact Run.cons hs (ih k)

theorem liftStep (h : Step s t) : Run (x :: s) (x :: t) := by
 cases h with
 | alloc => exact Run.cons Step.alloc Run.nil
 | retire hr => exact Run.cons (Step.retire (Retire.there hr)) Run.nil
 | reject => exact Run.nil

theorem liftRun (h : Run s t) : Run (x :: s) (x :: t) := by
 induction h with
 | nil => exact Run.nil
 | cons hs _ ih => exact appendRun (liftStep hs) ih

theorem sweepBridge (s : State) (keep : List Nat) (i : Nat) : Run s (retireExcept s keep i) := by
 induction s generalizing i with
 | nil => exact Run.nil
 | cons x xs ih =>
   unfold retireExcept
   split
   · exact liftRun (ih (i+1))
   · cases x with
     | live => exact Run.cons (Step.retire Retire.here) (liftRun (ih (i+1)))
     | retired => exact liftRun (ih (i+1))

theorem bridge (h : next s e = some t) : Run s t := by
 cases e with
 | alloc n rs =>
   change (if n == s.length && rs.all (liveAt s) then some (s ++ [Life.live]) else none) = some t at h
   split at h
   · exact (Option.some.inj h) ▸ (Run.cons Step.alloc Run.nil : Run s (s ++ [Life.live]))
   · cases h
 | collect rs ss =>
   change (if rs.all (liveAt s) && ss.all (liveAt s) && rs.all (fun i => ss.contains i) then some (retireExcept s ss 0) else none) = some t at h
   split at h
   · exact (Option.some.inj h) ▸ sweepBridge s ss 0
   · cases h

theorem connected (es : List Event) (s t : State) (h : replay s es = some t) : Run s t := by
 induction es generalizing s with
 | nil => cases h; exact Run.nil
 | cons e es ih =>
   cases hn : next s e with
   | none =>
     change (next s e >>= fun q => replay q es) = some t at h
     rw [hn] at h
     contradiction
   | some q =>
     have ht : replay q es = some t := by
       change (next s e >>= fun q => replay q es) = some t at h
       rw [hn] at h
       exact h
     exact appendRun (bridge hn) (ih q ht)
end AIpp.GLD
#print axioms AIpp.GLD.retireLength
#print axioms AIpp.GLD.appendRun
#print axioms AIpp.GLD.liftStep
#print axioms AIpp.GLD.liftRun
#print axioms AIpp.GLD.sweepBridge
#print axioms AIpp.GLD.bridge
#print axioms AIpp.GLD.connected
