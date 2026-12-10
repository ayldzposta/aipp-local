-- Draft specification, not a verified extraction of Rust.
namespace AIpp.FSS
abbrev Id := Nat
abbrev Slot := Nat
abbrev Site := Nat × Nat
inductive Value where
  | int (n : Int) | bool (b : Bool) | decimal (encoding : Int)
  | unit | managed (id : Id)
inductive Reason where
  | normal | returning (slot : Option Slot) | propagation (slot : Slot) | unwind
inductive Life where
  | registered | executing | completed | interrupted | aborted
  deriving DecidableEq
structure Continuation where
  registration : Id
  target : Nat
  resume : Option Site
  reason : Reason
structure Frame where
  id : Id
  site : Site
  slots : Slot → Option Value
  destination : Option Slot
  active : List (Id × Nat)
  running : List Continuation
structure Object where
  edges : List Id
  units : Nat
inductive Mode where
  | precise | fallback
inductive Outcome where
  | running | finished | unhandled | aborted | resourceFailure
structure Machine where
  frames : List Frame -- top first
  heap : Id → Option Object
  lifecycle : Id → Option Life
  nextRegistration : Nat
  pending : Bool
  mode : Mode
  outcome : Outcome
  committed : Nat
  reclaimed : Nat
  output : List UInt8
inductive Kind where
  | empty | scalar | managed
  deriving DecidableEq
def kind : Option Value → Kind
  | none => .empty
  | some (.managed _) => .managed
  | some _ => .scalar
structure AbstractFrame where
  site : Site
  masks : Slot → Kind → Prop
  active : List Nat
  running : List (Nat × Reason × Option Site)
structure AbstractMachine where
  frames : List AbstractFrame
  pending : Bool
  outcome : Outcome
def frameRefines (c : Frame) (a : AbstractFrame) : Prop :=
  c.site = a.site ∧ (∀ s, a.masks s (kind (c.slots s))) ∧
  c.active.map Prod.snd = a.active ∧
  c.running.map (fun r => (r.target, r.reason, r.resume)) = a.running
inductive StackRefines : List Frame → List AbstractFrame → Prop where
  | nil : StackRefines [] []
  | cons : frameRefines c a → StackRefines cs as' → StackRefines (c :: cs) (a :: as')
def refines (c : Machine) (a : AbstractMachine) : Prop :=
  StackRefines c.frames a.frames ∧ c.pending = a.pending ∧ c.outcome = a.outcome
inductive LifeStep : Life → Life → Prop where
  | dispatch : LifeStep .registered .executing
  | complete : LifeStep .executing .completed
  | interrupt : LifeStep .executing .interrupted
  | abortPending : LifeStep .registered .aborted
  | abortRunning : LifeStep .executing .aborted
-- A local relation only; global lifecycle conservation remains an obligation.
inductive Reach (heap : Id → Option Object) (roots : Id → Prop) : Id → Prop where
  | root : roots x → Reach heap roots x
  | edge : Reach heap roots x → heap x = some o → y ∈ o.edges → Reach heap roots y
def slotRoot (f : Frame) (h : Id) : Prop := ∃ s, f.slots s = some (.managed h)
def payloadSlot : Reason → Option Slot
  | .returning s => s
  | .propagation s => some s
  | _ => none
def requiredRoots (m : Machine) (live : Id → Slot → Prop) (temporary : Id → Prop) (h : Id) : Prop :=
  temporary h ∨ ∃ f ∈ m.frames, ∃ s, f.slots s = some (.managed h) ∧
    (live f.id s ∨ m.pending = true ∨ f.running ≠ [] ∨
      ∃ r ∈ f.running, payloadSlot r.reason = some s)
def fallbackRoots (m : Machine) (temporary : Id → Prop) (h : Id) : Prop :=
  temporary h ∨ ∃ f ∈ m.frames, slotRoot f h
def portableUnits (payload edges : Nat) : Nat := 1 + payload + edges
def conserves (m : Machine) (liveUnits : Nat) : Prop := m.committed = liveUnits + m.reclaimed
-- Model-level lemmas; kernel execution required before claiming checked.
theorem fallbackIncludes (m : Machine) (live : Id → Slot → Prop) (tmp : Id → Prop) (h : Id)
    (hr : requiredRoots m live tmp h) : fallbackRoots m tmp h := by
  rcases hr with ht | ⟨f, hf, s, hs, _⟩
  · exact Or.inl ht
  · exact Or.inr ⟨f, hf, s, hs⟩
theorem noRedispatch (h : LifeStep .executing x) : x ≠ .executing := by
  cases h <;> decide
-- Explicit interfaces, NOT axioms or assumed proofs of implementation correctness.
def refinementObligation (concrete : Machine → Machine → Prop)
    (abstractStep : AbstractMachine → AbstractMachine → Prop) : Prop :=
  ∀ c c' a, refines c a → concrete c c' → ∃ a', abstractStep a a' ∧ refines c' a'
end AIpp.FSS
