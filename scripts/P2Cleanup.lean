namespace Cleanup

inductive Body where
  | emit (digit : Nat)
  | close
  | status
  | fail (digit code : Nat)

abbrev Key := Nat × Nat
structure Frame where
  id : Nat
  registrations : List (Nat × Body)

inductive Task where
  | dispatch (key : Key) (body : Body)
  | pop (frame : Nat)

-- Input order is caller before callee and earlier registrations first.
def schedule (frames : List Frame) : List Task :=
  frames.reverse.flatMap fun f =>
    f.registrations.reverse.map (fun r => .dispatch (f.id, r.1) r.2) ++ [.pop f.id]

def ids : List Task → List Key
  | [] => []
  | .dispatch k _ :: ts => k :: ids ts
  | .pop _ :: ts => ids ts

def frames : List Task → List Nat
  | [] => []
  | .dispatch _ _ :: ts => frames ts
  | .pop f :: ts => f :: frames ts

inductive Terminal where
  | unhandled
  | aborted

structure Result where
  started : List Key
  completed : List Key
  aborted : List Key
  popped : List Nat
  atAbort : List Nat
  output : List Nat
  closed : Bool
  terminal : Terminal
  code : Nat

def finish (k : Key) (bytes : List Nat) (r : Result) : Result :=
  { r with started := k :: r.started, completed := k :: r.completed,
           output := bytes ++ r.output }

-- Structural reversal keeps the inventory argument independent of extensionality.
def backwards : List Key → List Key
  | [] => []
  | k :: ks => backwards ks ++ [k]

private theorem backSnoc (ks : List Key) (k : Key) :
    backwards (ks ++ [k]) = k :: backwards ks := by
  induction ks with
  | nil => rfl
  | cons x xs ih => exact congrArg (fun ys => ys ++ [x]) ih

private theorem backTwice (ks : List Key) : backwards (backwards ks) = ks := by
  induction ks with
  | nil => rfl
  | cons k rest ih =>
    exact Eq.trans (backSnoc (backwards rest) k) (congrArg (List.cons k) ih)

def run (primary : Nat) : List Task → Bool → Result
  | [], closed => ⟨[], [], [], [], [], [], closed, .unhandled, primary⟩
  | .pop f :: ts, closed =>
    let r := run primary ts closed
    {r with popped := f :: r.popped}
  | .dispatch k body :: ts, closed =>
    match body with
    | .emit n => finish k [48+n,10] (run primary ts closed)
    | .close => finish k [] (run primary ts true)
    | .status => finish k (if closed then [116,114,117,101,10] else [102,97,108,115,101,10])
        (run primary ts closed)
    | .fail n secondary =>
      ⟨[k], [], backwards (k :: ids ts), [], frames ts, [48+n,10], closed, .aborted, secondary⟩

-- The runtime records aborts from outer to inner, oldest registration first.
theorem registrationsAccounted (code : Nat) (tasks : List Task) (closed : Bool) :
    (run code tasks closed).completed ++ backwards (run code tasks closed).aborted = ids tasks := by
  induction tasks generalizing closed with
  | nil => rfl
  | cons task ts ih =>
    cases task with
    | pop _ => exact ih closed
    | dispatch k body =>
      cases body with
      | emit _ | status => exact congrArg (List.cons k) (ih closed)
      | close => exact congrArg (List.cons k) (ih true)
      | fail _ _ => exact backTwice (k :: ids ts)

theorem stackAccounted (code : Nat) (tasks : List Task) (closed : Bool) :
    (run code tasks closed).popped ++ (run code tasks closed).atAbort = frames tasks := by
  induction tasks generalizing closed with
  | nil => rfl
  | cons task ts ih =>
    cases task with
    | pop f => exact congrArg (List.cons f) (ih closed)
    | dispatch k body =>
      cases body with
      | emit _ | status => exact ih closed
      | close => exact ih true
      | fail _ _ => rfl

theorem doubleFaultStops (primary secondary n : Nat) (k : Key) (ts : List Task) (closed : Bool) :
    let r := run primary (.dispatch k (.fail n secondary) :: ts) closed
    r.started = [k] ∧ r.completed = [] ∧ r.popped = [] ∧ r.closed = closed ∧
    r.terminal = .aborted ∧ r.code = secondary := by
  exact ⟨rfl, rfl, rfl, rfl, rfl, rfl⟩

theorem staysClosed (code : Nat) (ts : List Task) : (run code ts true).closed = true := by
  induction ts with
  | nil => rfl
  | cons task ts ih =>
    cases task with
    | pop _ => exact ih
    | dispatch _ body =>
      cases body with
      | fail _ _ => rfl
      | _ => exact ih

-- A prefix of a schedule with unique registration keys cannot execute a key twice.
theorem dispatchPrefix (code : Nat) (tasks : List Task) (closed : Bool) :
    ∃ suffix, (run code tasks closed).started ++ suffix = ids tasks := by
  induction tasks generalizing closed with
  | nil => exact ⟨[], rfl⟩
  | cons task ts ih =>
    cases task with
    | pop _ => exact ih closed
    | dispatch k body =>
      cases body with
      | emit _ | status =>
        obtain ⟨suffix, h⟩ := ih closed
        exact ⟨suffix, congrArg (List.cons k) h⟩
      | close =>
        obtain ⟨suffix, h⟩ := ih true
        exact ⟨suffix, congrArg (List.cons k) h⟩
      | fail _ _ => exact ⟨ids ts, rfl⟩

theorem unhandledDrains (code : Nat) (tasks : List Task) (closed : Bool)
    (h : (run code tasks closed).terminal = .unhandled) :
    (run code tasks closed).completed = ids tasks ∧
    (run code tasks closed).popped = frames tasks ∧
    (run code tasks closed).code = code := by
  induction tasks generalizing closed with
  | nil => exact ⟨rfl, rfl, rfl⟩
  | cons task ts ih =>
    cases task with
    | pop f =>
      obtain ⟨hc, hp, he⟩ := ih closed h
      exact ⟨hc, congrArg (List.cons f) hp, he⟩
    | dispatch k body =>
      cases body with
      | emit _ | status =>
        obtain ⟨hc, hp, he⟩ := ih closed h
        exact ⟨congrArg (List.cons k) hc, hp, he⟩
      | close =>
        obtain ⟨hc, hp, he⟩ := ih true h
        exact ⟨congrArg (List.cons k) hc, hp, he⟩
      | fail _ _ => contradiction

#print axioms dispatchPrefix
#print axioms unhandledDrains
#print axioms registrationsAccounted
#print axioms stackAccounted
#print axioms doubleFaultStops
#print axioms staysClosed
end Cleanup
namespace Cleanup

private theorem prefixUnique {α : Type} (xs ys : List α)
    (h : (xs ++ ys).Nodup) : xs.Nodup := by
  induction xs with
  | nil => exact .nil
  | cons x xs ih =>
    cases h with
    | cons hne tail =>
      exact .cons (fun y hy => hne y (List.mem_append_left ys hy)) (ih tail)

theorem noRedispatch (code : Nat) (tasks : List Task) (closed : Bool)
    (unique : (ids tasks).Nodup) : (run code tasks closed).started.Nodup := by
  obtain ⟨suffix, h⟩ := dispatchPrefix code tasks closed
  exact prefixUnique _ suffix (h.symm ▸ unique)

theorem noDoublePop (code : Nat) (tasks : List Task) (closed : Bool)
    (unique : (frames tasks).Nodup) : (run code tasks closed).popped.Nodup := by
  exact prefixUnique _ (run code tasks closed).atAbort
    ((stackAccounted code tasks closed).symm ▸ unique)

#print axioms noRedispatch
#print axioms noDoublePop
end Cleanup
