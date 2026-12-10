namespace AIpp.LIP99
open MLR
-- Retired ordinal membership, independent of numeric runtime handles.
inductive Dead : State → Nat → Prop where
 | here : Dead (Life.retired :: xs) 0
 | there : Dead xs i → Dead (x :: xs) (Nat.succ i)
inductive Live : State → Nat → Prop where
 | here : Live (Life.live :: xs) 0
 | there : Live xs i → Live (x :: xs) (Nat.succ i)
private def statusAt : State → Nat → Life
 | [], _ => Life.live
 | x :: _, 0 => x
 | _ :: xs, Nat.succ i => statusAt xs i
private theorem deadStatus (d : Dead s i) : statusAt s i = Life.retired := by
 induction d with
 | here => rfl
 | there _ ih => exact ih
private theorem liveStatus (l : Live s i) : statusAt s i = Life.live := by
 induction l with
 | here => rfl
 | there _ ih => exact ih
theorem disjoint (d : Dead s i) : Live s i → False :=
 fun l => Life.noConfusion (Eq.trans (deadStatus d).symm (liveStatus l))
theorem deadAppend (d : Dead s i) (tail : State) : Dead (s ++ tail) i := by
 induction d with
 | here => exact Dead.here
 | there _ ih => exact Dead.there ih
theorem retirePermanent (r : Retire s t) (d : Dead s i) : Dead t i := by
 induction r generalizing i with
 | here => cases d with | there h => exact Dead.there h
 | there _ ih => cases d with
   | here => exact Dead.here
   | there h => exact Dead.there (ih h)
theorem stepPermanent (r : Step s t) (d : Dead s i) : Dead t i := by
 cases r with
 | alloc => exact deadAppend d [Life.live]
 | retire h => exact retirePermanent h d
 | reject => exact d
theorem runPermanent (r : Run s t) (d : Dead s i) : Dead t i := by
 induction r with
 | nil => exact d
 | cons h _ ih => exact ih (stepPermanent h d)
theorem noResurrection (r : Run s t) (d : Dead s i) (l : Live t i) : False :=
 disjoint (runPermanent r d) l
def liveCount : State → Nat
 | [] => 0
 | Life.live :: xs => Nat.succ (liveCount xs)
 | Life.retired :: xs => liveCount xs
def deadCount : State → Nat
 | [] => 0
 | Life.live :: xs => deadCount xs
 | Life.retired :: xs => Nat.succ (deadCount xs)
theorem conservation (s : State) : liveCount s + deadCount s = s.length := by
 induction s with
 | nil => rfl
 | cons x xs ih => cases x with
   | live => exact Eq.trans (Nat.succ_add _ _) (congrArg Nat.succ ih)
   | retired => exact congrArg Nat.succ ih
theorem freshLive (s : State) : Live (s ++ [Life.live]) s.length := by
 induction s with
 | nil => exact Live.here
 | cons x xs ih => exact Live.there ih
theorem deadBound (d : Dead s i) : i < s.length := by
 induction d with
 | here => exact Nat.zero_lt_succ _
 | there _ ih => exact Nat.succ_lt_succ ih
theorem freshNotDead (d : Dead s s.length) : False := Nat.lt_irrefl _ (deadBound d)
end AIpp.LIP99
#print axioms AIpp.LIP99.disjoint
#print axioms AIpp.LIP99.deadAppend
#print axioms AIpp.LIP99.retirePermanent
#print axioms AIpp.LIP99.stepPermanent
#print axioms AIpp.LIP99.runPermanent
#print axioms AIpp.LIP99.noResurrection
#print axioms AIpp.LIP99.conservation
#print axioms AIpp.LIP99.freshLive
#print axioms AIpp.LIP99.deadBound
#print axioms AIpp.LIP99.freshNotDead
