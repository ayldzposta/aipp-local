namespace AIpp.ELC
open AIpp.FSS AIpp.RSP
structure State where
  pending : List Nat
  done : List Nat
  next : Nat
  payload : Nat
  account : AIpp.HAC.State
  roots : AIpp.IRA.RootState

def Inv (s : State) : Prop :=
  s.next = s.pending.length + s.done.length ∧ AIpp.HAC.Coupled s.account

def dispatch (s : State) : State :=
  match s.pending with
  | [] => s
  | i :: rest => { s with pending := rest, done := i :: s.done }

def reject (s : State) : State := s

def allocate (s : State) (u : Nat) : State := { s with account := AIpp.HAC.allocate s.account u }

theorem dispatchTop (s : State) (i : Nat) (rest : List Nat) (h : s.pending = i :: rest) :
    (dispatch s).pending = rest ∧ (dispatch s).done = i :: s.done := by
  unfold dispatch
  rw [h]
  exact ⟨rfl, rfl⟩

theorem allocationCoupling (s : State) (u : Nat) (h : Inv s) : Inv (allocate s u) :=
  ⟨h.1, AIpp.HAC.allocationPreservation s.account u h.2⟩

theorem rejectConservation (s : State) : reject s = s := rfl

theorem authenticatedReach (s : State) (observed : Roots) (h : AIpp.IRA.Authenticated s.roots observed)
    (heap : Heap) (x : Id) (hx : Reach heap (AIpp.IRA.roots s.roots) x) : Reach heap observed x :=
  AIpp.IRA.reachPreservation s.roots observed h heap x hx

theorem dispatchPayload (s : State) : (dispatch s).payload = s.payload := by
  unfold dispatch
  split <;> rfl

theorem dispatchAccount (s : State) : (dispatch s).account = s.account := by
  unfold dispatch
  split <;> rfl

theorem witness : Inv (allocate ⟨[0], [], 1, 42, ⟨[], 0⟩, ⟨fun _ => False, fun _ => False, fun _ => False, fun _ => False, fun _ => False⟩⟩ 3) := ⟨rfl, rfl⟩
end AIpp.ELC
