-- Appended inside Graph.Pressure.Dual.Frames.Mixed.
namespace Interrupt

-- The stack is innermost first. Pending entries can carry either exit kind.
structure State (α : Type) where
  pending : List α
  delivered : List α
  charged : Nat

inductive Action where
  | allocate (cost : Nat)
  | interrupt
  | finishReturn
  | finishUnwind
  | abort

def step (s : State α) : Action → State α
  | .allocate cost => {s with charged := s.charged + cost}
  | .interrupt => {s with pending := s.pending.tail}
  | .finishReturn => match s.pending with
    | [] => s
    | x :: xs => {s with pending := xs, delivered := x :: s.delivered}
  | .finishUnwind => s
  | .abort => {s with pending := []}

theorem interruptedCannotCommit (x : α) (done : List α) (bytes : Nat) :
    step (step ⟨[x],done,bytes⟩ .interrupt) .finishReturn = ⟨[],done,bytes⟩ := by
  rfl

-- Phase codes are interrupt, begin unwind, complete unwind, abort.
abbrev Event := Nat × Nat × Nat

structure Trace where
  events : List Event
  snapshots : List (List Nat)
  faults : List Nat
  printed : List Nat
  error : Nat
  aborted : Bool

-- Runtime abort visits outer frames first, including main's registration 0.
def abortRows (frame : Nat) : List Event :=
  (4,0,0) :: (List.range (2*frame-1)).map (fun k => (4,(k+2)/2,k+1))

def trace (objects : List Nat) (secondaryAt primary : Nat) : Nat → Trace
  | 0 => ⟨[(2,0,0),(3,0,0)], [[]], [], [0], primary, false⟩
  | n+1 =>
    let frame := n+1
    let start : Event := (1,frame,2*frame)
    let fallback : Event := (2,frame,2*frame-1)
    let snapshot := objects.take n
    if secondaryAt = frame then
      ⟨start :: fallback :: abortRows frame, [snapshot], [8-primary], [frame], 8-primary, true⟩
    else
      let rest := trace objects secondaryAt primary n
      ⟨start :: fallback :: (3,frame,2*frame-1) :: rest.events,
       snapshot :: rest.snapshots, rest.faults, frame :: rest.printed,
       rest.error, rest.aborted⟩

theorem singleFailure (objects : List Nat) (code n : Nat) :
    (trace objects 0 code n).error = code ∧
    (trace objects 0 code n).aborted = false := by
  induction n with
  | zero => exact ⟨rfl,rfl⟩
  | succ n ih => exact ih

theorem doubleFailure (objects : List Nat) (code n k : Nat) (within : k < n) :
    (trace objects (k+1) code n).error = 8-code ∧
    (trace objects (k+1) code n).aborted = true := by
  induction n with
  | zero => exact False.elim (Nat.not_lt_zero _ within)
  | succ n ih =>
    rw [trace]
    split
    · exact ⟨rfl,rfl⟩
    · rename_i ne
      have diff : k ≠ n := fun h => ne (congrArg Nat.succ h)
      exact ih (Nat.lt_of_le_of_ne (Nat.le_of_lt_succ within) diff)

-- Unwind completion cannot publish a suspended return. The first abort
-- terminates the stack. Further abort rows are ledger entries only.
def replay : List Event → State α → State α
  | [], s => s
  | (phase,_,_) :: rest, s =>
    match phase with
    | 1 => replay rest (step s .interrupt)
    | 2 => replay rest s
    | 3 => replay rest (step s .finishUnwind)
    | 4 => step s .abort
    | _ => replay rest (step s .finishReturn)

theorem cancelStack (objects : List Nat) (primary second : Nat)
    (xs done : List α) (charged : Nat) :
    replay (trace objects second primary xs.length).events ⟨xs,done,charged⟩ =
      ⟨[],done,charged⟩ := by
  induction xs with
  | nil => rfl
  | cons x xs ih =>
    change replay (trace objects second primary (xs.length+1)).events _ = _
    rw [trace]
    split
    · rfl
    · exact ih

theorem allocationSurvives (objects : List Nat) (primary second : Nat)
    (xs done : List α) (before cost : Nat) :
    replay (trace objects second primary xs.length).events
      (step ⟨xs,done,before⟩ (.allocate cost)) = ⟨[],done,before + cost⟩ :=
  cancelStack objects primary second xs done (before + cost)

#print axioms cancelStack
#print axioms allocationSurvives
#print axioms interruptedCannotCommit
#print axioms singleFailure
#print axioms doubleFailure

abbrev Exit := Nat × Nat × Nat × Nat

def pendingExits (kinds : List Nat) : List Exit :=
  (identities 0 1 kinds).map (fun (frame,_,obj,kind) => (frame,2*frame,obj,kind))

def observe (saved : List Exit) (second primary : Nat) : Trace :=
  let t := trace (saved.map (fun e => e.2.2.1)) second primary saved.length
  {t with printed := 7 :: t.printed, faults := primary :: t.faults}

def finalState (saved : List Exit) (events : List Event) (before cost : Nat) :=
  let s := replay events (step ⟨saved.reverse,[],before⟩ (.allocate cost))
  (s.pending, s.delivered.length, s.charged)
