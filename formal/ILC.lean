namespace AIpp.ILC
inductive Phase where
  | pending | executing | completed | interrupted | aborted
  deriving DecidableEq
structure State where
  pending : List Nat
  running : List Nat
  done : List Nat
  next : Nat

def Inv (s : State) : Prop :=
  s.next = s.pending.length + s.running.length + s.done.length

def initial : State := ⟨[], [], [], 0⟩
inductive Step : State → State → Prop where
  | register : Step ⟨p,r,d,n⟩ ⟨n::p,r,d,n+1⟩
  | dispatch : Step ⟨i::p,r,d,n⟩ ⟨p,i::r,d,n⟩
  | complete : Step ⟨p,i::r,d,n⟩ ⟨p,r,i::d,n⟩
  | interrupt : Step ⟨p,i::r,d,n⟩ ⟨p,r,i::d,n⟩
  | abort : Step ⟨p,r,d,n⟩ ⟨[],[],p++r++d,n⟩
inductive Run : State → State → Prop where
  | nil : Run s s
  | cons : Step s t → Run t u → Run s u

theorem initialInv : Inv initial := rfl

private theorem lengthAppendFree
    (xs ys : List Nat) :
    (xs ++ ys).length = xs.length + ys.length := by
  induction xs with
  | nil =>
    exact (Nat.zero_add ys.length).symm
  | cons x xs ih =>
    change
      (xs ++ ys).length + 1 =
      (xs.length + 1) + ys.length
    exact
      (congrArg (fun n : Nat => n + 1) ih).trans
        (Nat.add_right_comm xs.length ys.length 1)

theorem preserve (h : Step s t) (hi : Inv s) : Inv t := by
  cases h with
  | register =>
    rename_i p r d n
    change n = p.length + r.length + d.length at hi
    change n + 1 =
      (p.length + 1) + r.length + d.length
    exact (congrArg (fun x : Nat => x + 1) hi).trans
      ((Nat.add_right_comm
        (p.length + r.length) d.length 1).trans
        (congrArg (fun x : Nat => x + d.length)
          (Nat.add_right_comm p.length r.length 1)))
  | dispatch =>
    rename_i i p r d n
    change n =
      (p.length + 1) + r.length + d.length at hi
    change n =
      p.length + (r.length + 1) + d.length
    exact hi.trans
      (congrArg (fun x : Nat => x + d.length)
        ((Nat.add_right_comm p.length 1 r.length).trans
          (Nat.add_assoc p.length r.length 1)))
  | complete =>
    rename_i p i r d n
    change n =
      p.length + (r.length + 1) + d.length at hi
    change n =
      p.length + r.length + (d.length + 1)
    exact hi.trans
      ((congrArg (fun x : Nat => x + d.length)
        (Nat.add_assoc p.length r.length 1).symm).trans
        ((Nat.add_right_comm
          (p.length + r.length) 1 d.length).trans
          (Nat.add_assoc
            (p.length + r.length) d.length 1)))
  | interrupt =>
    rename_i p i r d n
    change n =
      p.length + (r.length + 1) + d.length at hi
    change n =
      p.length + r.length + (d.length + 1)
    exact hi.trans
      ((congrArg (fun x : Nat => x + d.length)
        (Nat.add_assoc p.length r.length 1).symm).trans
        ((Nat.add_right_comm
          (p.length + r.length) 1 d.length).trans
          (Nat.add_assoc
            (p.length + r.length) d.length 1)))
  | abort =>
    rename_i p r d n
    change n = p.length + r.length + d.length at hi
    change n = 0 + 0 + (p ++ r ++ d).length
    exact hi.trans
      ((congrArg (fun x : Nat => x + d.length)
        (lengthAppendFree p r).symm).trans
        ((lengthAppendFree (p ++ r) d).symm.trans
          (Nat.zero_add
            (p ++ r ++ d).length).symm))

theorem historyPreserve (h : Run s t) (hi : Inv s) : Inv t := by
  induction h with
  | nil => exact hi
  | cons hs _ ih => exact ih (preserve hs hi)

theorem terminalConservation (s : State) (h : Inv s)
    (hp : s.pending = []) (hr : s.running = []) : s.next = s.done.length := by
  unfold Inv at h
  rw [hp, hr] at h
  simpa only [List.length_nil, Nat.zero_add] using h

theorem freshRegistration (s : State) (h : ∀ i ∈ s.pending ++ s.running ++ s.done, i < s.next) :
    s.next ∉ s.pending ++ s.running ++ s.done := by
  intro hm
  exact Nat.lt_irrefl _ (h _ hm)

theorem dispatchLifo (i : Nat) (p r d : List Nat) (n : Nat) :
    Step ⟨i::p,r,d,n⟩ ⟨p,i::r,d,n⟩ := Step.dispatch

theorem flpBridge (i : Nat) (p : List Nat) : AIpp.FLP.Step (i::p) p := AIpp.FLP.Step.pop

theorem elcBridge (s : AIpp.ELC.State) (i : Nat) (p : List Nat) (h : s.pending = i::p) :
    (AIpp.ELC.dispatch s).pending = p := (AIpp.ELC.dispatchTop s i p h).1

theorem witness : Run initial ⟨[],[],[0],1⟩ :=
  Run.cons Step.register (Run.cons Step.dispatch (Run.cons Step.complete Run.nil))
end AIpp.ILC
