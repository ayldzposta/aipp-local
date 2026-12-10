-- Scoped composition of existing abstract models; no Rust extraction.
namespace AIpp.CFA
open AIpp.FSS

structure State where
  ledger : LCP.Ledger
  registrations : Nat
  transfer : ATP.State
  heap : RSP.Heap
  account : RAP.Account

def ManagedSafe (s : State) : Prop :=
  ∀ f k i, s.transfer.slots f k = some (.managed i) → ∃ o, s.heap i = some o

def Invariant (s : State) (budget : Nat) : Prop :=
  s.ledger.length = s.registrations ∧ RAP.Balanced s.account ∧
  s.account.live ≤ budget ∧ ManagedSafe s

def Roots (s : State) : RSP.Roots :=
  fun i => ∃ f k, s.transfer.slots f k = some (.managed i)

def PayloadSafe (s : State) (v : Value) : Prop :=
  ∀ i, v = .managed i → ∃ o, s.heap i = some o

theorem transferSafe (s : State) (e : ATP.Event) (hs : ManagedSafe s)
    (hp : PayloadSafe s e.after) : ManagedSafe {s with transfer := ATP.apply s.transfer e} := by
  intro f k i hi
  change (ATP.apply s.transfer e).slots f k = some (.managed i) at hi
  by_cases h : f = e.target ∧ k = e.slot
  · rcases h with ⟨hf, hk⟩
    subst f
    subst k
    rw [ATP.writeExact] at hi
    exact hp i (Option.some.inj hi)
  · rw [ATP.otherSlot _ _ _ _ h] at hi
    exact hs f k i hi

theorem transferBridge (s : State) (e : ATP.Event) (x : ATP.Expected)
    (hv : ATP.Valid s.transfer x e) (hs : ManagedSafe s)
    (hp : PayloadSafe s x.payload) : ManagedSafe {s with transfer := ATP.apply s.transfer e} := by
  apply transferSafe s e hs
  rw [ATP.payloadExact hv]
  exact hp

theorem rootBridge (s : State) (mark : RSP.Roots) (hs : ManagedSafe s)
    (hm : RSP.Sound s.heap (Roots s) mark) :
    ManagedSafe {s with heap := RSP.sweep s.heap mark} := by
  intro f k i hi
  obtain ⟨o, ho⟩ := hs f k i hi
  have hr : Reach s.heap (Roots s) i := Reach.root ⟨f, k, hi⟩
  exact ⟨o, (RSP.collectionSafe s.heap (Roots s) mark hm hr).trans ho⟩

-- Reclaimed units are supplied externally; no heap-to-account sum is asserted.
inductive Step (budget : Nat) : State → State → Prop where
  | lifecycle (s : State) (l : LCP.Ledger) : LCP.Update s.ledger l →
      Step budget s {s with ledger := l}
  | register (s : State) : Step budget s {s with ledger := LCP.register s.ledger, registrations := s.registrations + 1}
  | transfer (s : State) (e : ATP.Event) (x : ATP.Expected) :
      ATP.Valid s.transfer x e → PayloadSafe s x.payload →
      Step budget s {s with transfer := ATP.apply s.transfer e}
  | collect (s : State) (mark : RSP.Roots) (u : Nat) :
      RSP.Sound s.heap (Roots s) mark → u ≤ s.account.live →
      Step budget s {s with heap := RSP.sweep s.heap mark, account := RAP.reclaim s.account u}
  | reject (s : State) (u : Nat) : ¬ RAP.Fits s.account u budget → Step budget s s

theorem preserve (h : Step budget s t) (hi : Invariant s budget) : Invariant t budget := by
  rcases hi with ⟨hl, ha, hb, hs⟩
  cases h with
  | lifecycle l hu => exact ⟨(LCP.updateCount hu).symm.trans hl, ha, hb, hs⟩
  | register => exact ⟨(LCP.registerCount s.ledger).trans (congrArg (fun n : Nat => n + 1) hl), ha, hb, hs⟩
  | transfer e x hv hp => exact ⟨hl, ha, hb, transferBridge s e x hv hs hp⟩
  | collect mark u hm hu =>
    exact ⟨hl, RAP.reclaimBalanced s.account u ha hu, RAP.stepBudget (RAP.Step.collect s.account u hu) hb, rootBridge s mark hs hm⟩
  | reject u hf => exact ⟨hl, ha, hb, hs⟩

inductive Run (budget : Nat) : State → State → Prop where
  | nil : Run budget s s
  | cons : Step budget s t → Run budget t u → Run budget s u

theorem runPreserve (h : Run budget s t) : Invariant s budget → Invariant t budget := by
  induction h with
  | nil => exact fun hi => hi
  | cons hs _ ih => exact fun hi => ih (preserve hs hi)

theorem pressureRejectBridge (s : State) (r u budget : Nat)
    (h : budget < (RAP.reclaim s.account r).live + u) :
    RAP.attempt (RAP.reclaim s.account r) u budget = RAP.reclaim s.account r :=
  RAP.pressureReject s.account r u budget h

def initial : State := ⟨[], 0, ⟨fun _ _ => none, fun _ => False⟩, fun _ => none, ⟨0,0,0⟩⟩

theorem initialInvariant (budget : Nat) : Invariant initial budget := by
  refine ⟨rfl, rfl, Nat.zero_le _, ?_⟩
  intro f k i h
  change (none : Option Value) = some (.managed i) at h
  cases h

theorem nonemptyRun (budget : Nat) : ∃ t, Step budget initial t ∧ t.registrations = 1 ∧ Invariant t budget := by
  refine ⟨_, Step.register initial, rfl, ?_⟩
  exact preserve (Step.register initial) (initialInvariant budget)
end AIpp.CFA
