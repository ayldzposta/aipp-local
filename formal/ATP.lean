-- Scoped transfer certificate model, not an extraction of the runtime.
namespace AIpp.ATP
open AIpp.FSS
structure Event where
  token : Id
  source : Id
  target : Id
  slot : Slot
  before : Option Value
  after : Value
structure State where
  slots : Id → Slot → Option Value
  used : Id → Prop
structure Expected where
  token : Id
  source : Id
  target : Id
  slot : Slot
  payload : Value
  ready : Prop

def Valid (s : State) (x : Expected) (e : Event) : Prop :=
  x.ready ∧ ¬ s.used e.token ∧ e.token = x.token ∧
  e.source = x.source ∧ e.target = x.target ∧ e.slot = x.slot ∧
  e.before = s.slots x.target x.slot ∧ e.after = x.payload

def apply (s : State) (e : Event) : State :=
  ⟨fun f k => if f = e.target ∧ k = e.slot then some e.after else s.slots f k,
   fun t => s.used t ∨ t = e.token⟩

theorem sourceExact (h : Valid s x e) : e.source = x.source := h.2.2.2.1
theorem targetExact (h : Valid s x e) : e.target = x.target := h.2.2.2.2.1
theorem slotExact (h : Valid s x e) : e.slot = x.slot := h.2.2.2.2.2.1
theorem payloadExact (h : Valid s x e) : e.after = x.payload := h.2.2.2.2.2.2.2
theorem beforeExact (h : Valid s x e) : e.before = s.slots x.target x.slot := h.2.2.2.2.2.2.1

theorem aliasReject (hp : x.payload = .managed i) (he : e.after = .managed j)
    (hne : i ≠ j) : ¬ Valid s x e := by
  intro h
  have hv := payloadExact h
  rw [he, hp] at hv
  exact hne (Value.managed.inj hv).symm

theorem writeExact (s : State) (e : Event) :
    (apply s e).slots e.target e.slot = some e.after := by
  simp [apply]

theorem otherSlot (s : State) (e : Event) (f : Id) (k : Slot)
    (h : ¬ (f = e.target ∧ k = e.slot)) :
    (apply s e).slots f k = s.slots f k := by
  simp [apply, h]

theorem interruptedReject (h : ¬ x.ready) : ¬ Valid s x e :=
  fun hv => h hv.1

theorem duplicateReject (s : State) (e e' : Event) (x : Expected)
    (h : e'.token = e.token) : ¬ Valid (apply s e) x e' := by
  intro hv
  exact hv.2.1 (Or.inr h)

inductive Run : State → State → Prop where
  | nil : Run s s
  | cons : Valid s x e → Run (apply s e) t → Run s t

theorem usedMono (h : Run s t) (i : Id) : s.used i → t.used i := by
  induction h with
  | nil => exact fun hi => hi
  | cons _ _ ih => exact fun hi => ih (Or.inl hi)

theorem noReplay (h : Run (apply s e) t) (he : e'.token = e.token) :
    ¬ Valid t x e' := by
  intro hv
  exact hv.2.1 (usedMono h e'.token (Or.inr he))
end AIpp.ATP
