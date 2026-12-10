-- Loaded after FSS.lean by check-crp.sh. Restricted single-frame scalar model.
namespace AIpp.CRP
open AIpp.FSS
inductive Instr where
  | constInt (dst : Slot) (v : Int) (next : Site)
  | constBool (dst : Slot) (v : Bool) (next : Site)
  | copy (dst src : Slot) (next : Site)
  | jump (next : Site)
  | branch (src : Slot) (yes no : Site)
  | panic
  | finish
abbrev Program := Site → Option Instr
inductive Status where
  | running | finished | unhandled
  deriving DecidableEq
structure CState where
  pc : Site
  slots : Slot → Option Value
  status : Status
structure AState where
  pc : Site
  masks : Slot → Kind → Prop
  status : Status
def update {α : Type} (f : Slot → α) (d : Slot) (v : α) : Slot → α :=
  fun s => if s = d then v else f s
def CState.write (c : CState) (d : Slot) (v : Value) (n : Site) : CState :=
  ⟨n, update c.slots d (some v), c.status⟩
def AState.write (a : AState) (d : Slot) (k : Kind) (n : Site) : AState :=
  ⟨n, update a.masks d (fun x => x = k), a.status⟩
def Rel (c : CState) (a : AState) : Prop :=
  c.pc = a.pc ∧ c.status = a.status ∧ ∀ s, a.masks s (kind (c.slots s))
inductive CStep (p : Program) : CState → CState → Prop where
  | int : c.status = .running → p c.pc = some (.constInt d v n) → CStep p c (c.write d (.int v) n)
  | bool : c.status = .running → p c.pc = some (.constBool d v n) → CStep p c (c.write d (.bool v) n)
  | copy : c.status = .running → p c.pc = some (.copy d s n) → c.slots s = some v → CStep p c (c.write d v n)
  | jump : c.status = .running → p c.pc = some (.jump n) → CStep p c {c with pc := n}
  | yes : c.status = .running → p c.pc = some (.branch s y n) → c.slots s = some (.bool true) → CStep p c {c with pc := y}
  | no : c.status = .running → p c.pc = some (.branch s y n) → c.slots s = some (.bool false) → CStep p c {c with pc := n}
  | panic : c.status = .running → p c.pc = some .panic → CStep p c {c with status := .unhandled}
  | finish : c.status = .running → p c.pc = some .finish → CStep p c {c with status := .finished}
-- Independent kind-level rules; no CState or CStep premises.
inductive AStep (p : Program) : AState → AState → Prop where
  | int : a.status = .running → p a.pc = some (.constInt d v n) → AStep p a (a.write d .scalar n)
  | bool : a.status = .running → p a.pc = some (.constBool d v n) → AStep p a (a.write d .scalar n)
  | copy : a.status = .running → p a.pc = some (.copy d s n) → a.masks s k → k ≠ .empty → AStep p a (a.write d k n)
  | yes : a.status = .running → p a.pc = some (.branch s y n) → a.masks s .scalar → AStep p a {a with pc := y}
  | no : a.status = .running → p a.pc = some (.branch s y n) → a.masks s .scalar → AStep p a {a with pc := n}
  | jump : a.status = .running → p a.pc = some (.jump n) → AStep p a {a with pc := n}
  | panic : a.status = .running → p a.pc = some .panic → AStep p a {a with status := .unhandled}
  | finish : a.status = .running → p a.pc = some .finish → AStep p a {a with status := .finished}
theorem initial (pc : Site) : Rel ⟨pc, fun _ => none, .running⟩ ⟨pc, fun _ k => k = .empty, .running⟩ := by
  exact ⟨rfl, rfl, fun _ => rfl⟩
theorem writeRefines (h : Rel c a) (d : Slot) (v : Value) (n : Site) :
    Rel (c.write d v n) (a.write d (kind (some v)) n) := by
  refine ⟨rfl, h.2.1, ?_⟩
  intro s
  by_cases e : s = d
  · simp [CState.write, AState.write, update, e]
  · simpa [CState.write, AState.write, update, e] using h.2.2 s
theorem nonempty (v : Value) : kind (some v) ≠ .empty := by
  cases v <;> simp [kind]
theorem forward (h : Rel c a) (step : CStep p c c') : ∃ a', AStep p a a' ∧ Rel c' a' := by
  have pc := h.1
  have st := h.2.1
  have masks := h.2.2
  cases step with
  | int run ins => exact ⟨_, .int (st ▸ run) (pc ▸ ins), writeRefines h _ _ _⟩
  | bool run ins => exact ⟨_, .bool (st ▸ run) (pc ▸ ins), writeRefines h _ _ _⟩
  | @copy d s n v _ run ins =>
    rename_i read
    have hk := masks s
    rw [read] at hk
    exact ⟨_, .copy (st ▸ run) (pc ▸ ins) hk (nonempty _), writeRefines h _ _ _⟩
  | jump run ins => exact ⟨_, .jump (st ▸ run) (pc ▸ ins), ⟨rfl, st, masks⟩⟩
  | @yes s y n _ run ins =>
    rename_i read
    have hk := masks s
    rw [read] at hk
    exact ⟨_, .yes (st ▸ run) (pc ▸ ins) hk, ⟨rfl, st, masks⟩⟩
  | @no s y n _ run ins =>
    rename_i read
    have hk := masks s
    rw [read] at hk
    exact ⟨_, .no (st ▸ run) (pc ▸ ins) hk, ⟨rfl, st, masks⟩⟩
  | panic run ins => exact ⟨_, .panic (st ▸ run) (pc ▸ ins), ⟨pc, rfl, masks⟩⟩
  | finish run ins => exact ⟨_, .finish (st ▸ run) (pc ▸ ins), ⟨pc, rfl, masks⟩⟩
inductive Steps {α : Type} (r : α → α → Prop) : α → α → Prop where
  | refl : Steps r x x
  | next : r x y → Steps r y z → Steps r x z
theorem simulation (steps : Steps (CStep p) c c') (h : Rel c a) :
    ∃ a', Steps (AStep p) a a' ∧ Rel c' a' := by
  induction steps generalizing a with
  | refl => exact ⟨a, .refl, h⟩
  | next step rest ih =>
    obtain ⟨b, ab, hb⟩ := forward h step
    obtain ⟨z, bz, hz⟩ := ih hb
    exact ⟨z, .next ab bz, hz⟩
theorem observation (h : Rel c a) : c.status = a.status := h.2.1
end AIpp.CRP
