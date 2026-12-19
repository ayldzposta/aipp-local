namespace ReturnPath

inductive Action where
  | clean (id : Nat)
  | fault (id code : Nat)

inductive Event where
  | returning (id : Nat)
  | completed (id : Nat)
  | interrupted (id : Nat)
  | unwind (id : Nat)
  | aborted (id : Nat)
  | transfer

inductive Stop where
  | finished | unhandled | aborted

structure Result (α : Type) where
  events : List Event
  destination : Option α
  transfer : Option α
  stop : Stop
  code : Nat

def prepend (es : List Event) (r : Result α) : Result α :=
  {r with events := es ++ r.events}

def idOf : Action → Nat
  | .clean i | .fault i _ => i

-- Entry zero is the caller's defer. On abort Rust records the outer frame first.
def unwind (old : Option α) (primary : Nat) : List Action → Result α
  | [] => ⟨[.unwind 0, .completed 0], old, none, .unhandled, primary⟩
  | .clean i :: rest => prepend [.unwind i, .completed i] (unwind old primary rest)
  | .fault i secondary :: rest =>
    ⟨[.unwind i, .aborted 0] ++ rest.reverse.map (fun a => .aborted (idOf a)) ++ [.aborted i],
     old, none, .aborted, secondary⟩

-- Actions are in LIFO order. Only the empty successful suffix commits the snapshot.
def execute (old : Option α) (saved : α) : List Action → Result α
  | [] => ⟨[.transfer], some saved, some saved, .finished, 0⟩
  | .clean i :: rest => prepend [.returning i, .completed i] (execute old saved rest)
  | .fault i code :: rest =>
    prepend [.returning i, .interrupted i] (unwind old code rest)

def Cancelled (old : Option α) (r : Result α) : Prop :=
  r.destination = old ∧ r.transfer = none ∧ r.stop ≠ .finished ∧ Event.transfer ∉ r.events

theorem unwindSafe (old : Option α) (code : Nat) (actions : List Action) :
    Cancelled old (unwind old code actions) := by
  induction actions with
  | nil =>
    refine ⟨rfl, rfl, (by intro h; cases h), ?_⟩
    intro h
    cases h with | tail _ h => cases h with | tail _ h => cases h
  | cons a rest ih =>
    cases a with
    | clean i =>
      refine ⟨ih.1, ih.2.1, ih.2.2.1, ?_⟩
      intro h
      cases h with | tail _ h => cases h with | tail _ h => exact ih.2.2.2 h
    | fault i secondary =>
      refine ⟨rfl, rfl, (by intro h; cases h), ?_⟩
      have skip (xs : List Action) :
          Event.transfer ∉ xs.map (fun a => Event.aborted (idOf a)) ++ [.aborted i] := by
        induction xs with
        | nil => intro h; cases h with | tail _ h => cases h
        | cons x xs tail => intro h; cases h with | tail _ h => exact tail h
      intro h
      cases h with | tail _ h => cases h with | tail _ h => exact skip rest.reverse h

theorem faultCancels (old : Option α) (saved : α) (before after : List Action) (i code : Nat) :
    Cancelled old (execute old saved (before ++ .fault i code :: after)) := by
  induction before with
  | nil =>
    have h := unwindSafe old code after
    refine ⟨h.1, h.2.1, h.2.2.1, ?_⟩
    intro e
    cases e with | tail _ e => cases e with | tail _ e => exact h.2.2.2 e
  | cons a rest ih =>
    cases a with
    | clean k =>
      refine ⟨ih.1, ih.2.1, ih.2.2.1, ?_⟩
      intro e
      cases e with | tail _ e => cases e with | tail _ e => exact ih.2.2.2 e
    | fault k secondary =>
      have h := unwindSafe old secondary (rest ++ .fault i code :: after)
      refine ⟨h.1, h.2.1, h.2.2.1, ?_⟩
      intro e
      cases e with | tail _ e => cases e with | tail _ e => exact h.2.2.2 e

theorem cleanCommit (old : Option α) (saved : α) (ids : List Nat) :
    let r := execute old saved (ids.map Action.clean)
    r.destination = some saved ∧ r.transfer = some saved ∧ r.stop = .finished := by
  induction ids with
  | nil => exact ⟨rfl, rfl, rfl⟩
  | cons _ _ ih => exact ih

theorem interruptedCancels (old : Option α) (saved : α) (actions : List Action) (i : Nat)
    (h : Event.interrupted i ∈ (execute old saved actions).events) :
    Cancelled old (execute old saved actions) := by
  induction actions with
  | nil => cases h with | tail _ h => cases h
  | cons action rest ih =>
    cases action with
    | fault k code => exact faultCancels old saved [] rest k code
    | clean k =>
      cases h with | tail _ h =>
        cases h with | tail _ h =>
          obtain ⟨same, noneSent, stopped, noEvent⟩ := ih h
          refine ⟨same, noneSent, stopped, ?_⟩
          intro e
          cases e with | tail _ e => cases e with | tail _ e => exact noEvent e

-- This projection contains the destination, transfer, lifecycle and disposition.
-- It makes no claim about values printed by the cleanup itself.
theorem cancelledPayloadIndependent (old : Option α) (x y : α)
    (before after : List Action) (i code : Nat) :
    execute old x (before ++ .fault i code :: after) =
    execute old y (before ++ .fault i code :: after) := by
  induction before with
  | nil => rfl
  | cons action rest ih =>
    cases action with
    | fault _ _ => rfl
    | clean k => exact congrArg (prepend [.returning k, .completed k]) ih

def writes : List Event → Nat
  | [] => 0
  | .transfer :: rest => writes rest + 1
  | _ :: rest => writes rest

theorem cleanTransfersOnce (old : Option α) (saved : α) (ids : List Nat) :
    writes (execute old saved (ids.map Action.clean)).events = 1 := by
  induction ids with
  | nil => rfl
  | cons _ _ ih => exact ih

#print axioms cancelledPayloadIndependent
#print axioms cleanTransfersOnce
#print axioms interruptedCancels
#print axioms unwindSafe
#print axioms faultCancels
#print axioms cleanCommit
end ReturnPath
