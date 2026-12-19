namespace Scalar

inductive V where
  | int (n : Int)
  | bool (b : Bool)

inductive Arithmetic where
  | plus | minus | times | quotient | remainder

inductive Fault where
  | overflow | zeroDivisor

-- Rust checked division and remainder both reject min / -1.
def checked (op : Arithmetic) (x y : Int) : Except Fault Int := do
  let bound := fun z : Int =>
    if -9223372036854775808 ≤ z ∧ z ≤ 9223372036854775807 then
      Except.ok z else Except.error Fault.overflow
  match op with
  | .plus => bound (x + y)
  | .minus => bound (x - y)
  | .times => bound (x * y)
  | .quotient | .remainder =>
    if y = 0 then throw .zeroDivisor
    if x = -9223372036854775808 ∧ y = -1 then throw .overflow
    match op with
    | .quotient => return x.tdiv y
    | _ => return x.tmod y

inductive Op where
  | arithmetic (op : Arithmetic) (d a b first last : Nat)
  | lit (d : Nat) (v : V)
  | copy (d a : Nat)
  | add (d a b : Nat)
  | call (dest : Option Nat) (target param arg : Nat)
  | branch (pred yes no : Nat)
  | jump (target : Nat)
  | ret (src : Option Nat)
  | print (src : Nat)

structure Frame where
  id : Nat
  pc : Nat
  ip : Nat
  dest : Option Nat
  slots : List (Option V)

abbrev Stack := List Frame
abbrev Program := List (List Op)

structure State where
  stack : Stack
  next : Nat
  output : List Nat

def readSlot (f : Frame) (i : Nat) : Option V := (f.slots[i]?).join

def put (f : Frame) (i : Nat) (v : V) : Option Frame := do
  guard (i < f.slots.length)
  return { f with slots := f.slots.set i (some v) }

-- Nonnegative i64 output fits in 19 decimal digits.
def digits : Nat → Nat → List Nat
  | 0, _ => []
  | fuel+1, n =>
    (if n < 10 then [] else digits fuel (n / 10)) ++ [48 + n % 10]

def step (p : Program) (s : State) : Option State := do
  let f :: rest := s.stack | none
  let op ← (← p[f.pc]?)[f.ip]?
  let resume := { f with ip := f.ip + 1 }
  let advance := fun x => { s with stack := x :: rest }
  match op with
  | .lit d v => return advance (← put resume d v)
  | .copy d a => return advance (← put resume d (← readSlot f a))
  | .add d a b =>
    let .int x ← readSlot f a | none
    let .int y ← readSlot f b | none
    let .ok z := checked .plus x y | none
    return advance (← put resume d (.int z))
  | .arithmetic op d a b _ _ =>
    let .int x ← readSlot f a | none
    let .int y ← readSlot f b | none
    let .ok z := checked op x y | none
    return advance (← put resume d (.int z))
  | .call dest target param arg =>
    guard (s.stack.length < 64)
    let fresh : Frame := ⟨s.next, target, 0, dest, List.replicate f.slots.length none⟩
    let child ← put fresh param (← readSlot f arg)
    return ⟨child :: resume :: rest, s.next+1, s.output⟩
  | .branch pred yes no =>
    let .bool b ← readSlot f pred | none
    return advance { f with pc := (if b then yes else no), ip := 0 }
  | .jump target => return advance { f with pc := target, ip := 0 }
  | .ret src =>
    match src, f.dest, rest with
    | none, none, _ => return { s with stack := rest }
    | some i, some d, caller :: tail =>
      let updated ← put caller d (← readSlot f i)
      return { s with stack := updated :: tail }
    | _, _, _ => none
  | .print i =>
    let .int x ← readSlot f i | none
    guard (0 ≤ x ∧ x ≤ 9223372036854775807)
    return { (advance resume) with output := s.output ++ digits 19 x.toNat ++ [10] }

-- The observer records the caller first, immediately before each operation.
def replay (p : Program) : Nat → State → Option (List Stack × List Nat)
  | 0, s => if s.stack.isEmpty then some ([], s.output) else none
  | n+1, s => do
    let (tail, bytes) ← replay p n (← step p s)
    return (s.stack.reverse :: tail, bytes)

def start (width : Nat) : State :=
  ⟨[⟨0,0,0,none,List.replicate width none⟩], 1, []⟩

-- Only the scalar fragment without cleanup handlers is admitted here.
structure Unhandled where
  code : String
  reason : Fault
  first : Nat
  last : Nat
  popped : Stack
  output : List Nat

def failure (p : Program) (s : State) : Option Unhandled := do
  let f :: rest := s.stack | none
  let .arithmetic op _ a b first last ← (← p[f.pc]?)[f.ip]? | none
  let .int x ← readSlot f a | none
  let .int y ← readSlot f b | none
  let .error e := checked op x y | none
  -- Dispatch increments ip before evaluation. No destination write on failure.
  return ⟨"RUN002", e, first, last, {f with ip := f.ip + 1} :: rest, s.output⟩

def replayError (p : Program) : Nat → State → Option (List Stack × Unhandled)
  | 0, _ => none
  | 1, s => do return ([s.stack.reverse], ← failure p s)
  | n+2, s => do
    let (tail, err) ← replayError p (n+1) (← step p s)
    return (s.stack.reverse :: tail, err)

end Scalar
