-- Appended to P2Return.lean. A producer may already have returned to the
-- propagating frame. Its completed transfer is distinct from the outer one.
namespace Propagation
open ReturnPath

inductive Route where
  | propagate | ordinary

inductive Signal where
  | pending | suspend | restore | cancel | commit

def resume : List Action → List Signal
  | [] => [.commit]
  | .clean _ :: rest => .suspend :: .restore :: resume rest
  | .fault _ _ :: _ => [.suspend, .cancel]

theorem noCommitAfterFault (before after : List Action) (i code : Nat) :
    Signal.commit ∉ resume (before ++ .fault i code :: after) := by
  induction before with
  | nil =>
    intro h
    cases h with | tail _ h => cases h with | tail _ h => cases h
  | cons a rest ih =>
    cases a with
    | clean _ =>
      intro h
      cases h with | tail _ h => cases h with | tail _ h => exact ih h
    | fault _ _ =>
      intro h
      cases h with | tail _ h => cases h with | tail _ h => cases h

theorem cancellationAtFirstFault (ids : List Nat) (after : List Action) (i code : Nat) :
    resume (ids.map Action.clean ++ .fault i code :: after) =
      ids.flatMap (fun _ => [Signal.suspend, .restore]) ++ [.suspend, .cancel] := by
  induction ids with
  | nil => rfl
  | cons k rest ih =>
    exact congrArg (fun xs => Signal.suspend :: .restore :: xs) ih

structure Observation (α : Type) where
  producer : Option (Except α α)
  route : Route
  continued : Bool
  signals : List Signal
  outer : Result (Except α α)

-- The success continuation in this slice returns Ok(x) after a marker print.
def question (nested : Bool) (old : Option (Except α α)) (input : Except α α)
    (actions : List Action) : Observation α :=
  let inner := if nested then some input else none
  match input with
  | .error e => ⟨inner, .propagate, false, .pending :: resume actions, execute old (.error e) actions⟩
  | .ok x => ⟨inner, .ordinary, true, [], execute old (.ok x) actions⟩

theorem interrupted (nested : Bool) (old : Option (Except α α)) (e : α)
    (actions : List Action) (i : Nat)
    (h : Event.interrupted i ∈ (question nested old (.error e) actions).outer.events) :
    let r := question nested old (.error e) actions
    r.route = .propagate ∧ r.continued = false ∧ Cancelled old r.outer :=
  ⟨rfl, rfl, interruptedCancels old (.error e) actions i h⟩

theorem priorTransfer (old : Option (Except α α)) (e : α)
    (before after : List Action) (i code : Nat) :
    let r := question true old (.error e) (before ++ .fault i code :: after)
    r.producer = some (.error e) ∧ Cancelled old r.outer :=
  ⟨rfl, faultCancels old (.error e) before after i code⟩

theorem noOuterLeak (nested : Bool) (old : Option (Except α α)) (x y : α)
    (before after : List Action) (i code : Nat) :
    (question nested old (.error x) (before ++ .fault i code :: after)).outer =
    (question nested old (.error y) (before ++ .fault i code :: after)).outer :=
  cancelledPayloadIndependent old (.error x) (.error y) before after i code

theorem cleanPropagates (nested : Bool) (old : Option (Except α α)) (e : α) (ids : List Nat) :
    let r := question nested old (.error e) (ids.map Action.clean)
    r.continued = false ∧ r.outer.destination = some (.error e) ∧
    r.outer.transfer = some (.error e) ∧ writes r.outer.events = 1 :=
  ⟨rfl, (cleanCommit old (.error e) ids).1, (cleanCommit old (.error e) ids).2.1,
    cleanTransfersOnce old (.error e) ids⟩

#print axioms noCommitAfterFault
#print axioms cancellationAtFirstFault
#print axioms interrupted
#print axioms priorTransfer
#print axioms noOuterLeak
#print axioms cleanPropagates
end Propagation
