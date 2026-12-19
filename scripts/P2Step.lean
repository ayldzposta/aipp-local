namespace Scalar

inductive V where
  | int (n : Int)
  | bool (b : Bool)

inductive Op where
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
    guard (-9223372036854775808 ≤ x+y ∧ x+y ≤ 9223372036854775807)
    return advance (← put resume d (.int (x+y)))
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
    guard (0 ≤ x ∧ x ≤ 9)
    return { (advance resume) with output := s.output ++ [48+x.toNat, 10] }

-- The observer records the caller first, immediately before each operation.
def replay (p : Program) : Nat → State → Option (List Stack × List Nat)
  | 0, s => if s.stack.isEmpty then some ([], s.output) else none
  | n+1, s => do
    let (tail, bytes) ← replay p n (← step p s)
    return (s.stack.reverse :: tail, bytes)

def start (width : Nat) : State :=
  ⟨[⟨0,0,0,none,List.replicate width none⟩], 1, []⟩

def addCase : Program :=
  [[.lit 0 (.int 2), .copy 1 0, .call (some 6) 1 2 1, .print 6, .ret none],
   [.lit 3 (.int 1), .add 4 2 3, .copy 5 4, .ret (some 5)]]

def nestedCase : Program :=
  [[.lit 0 (.bool false), .copy 1 0, .call none 1 2 1,
    .lit 7 (.bool true), .copy 8 7, .call none 1 2 8, .ret none],
   [.copy 3 2, .call none 2 4 3, .ret none],
   [.branch 4 3 4], [.lit 5 (.int 4), .print 5, .ret none],
   [.jump 5], [.lit 6 (.int 3), .print 6, .ret none]]

end Scalar
