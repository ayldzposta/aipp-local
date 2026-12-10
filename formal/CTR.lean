-- Scoped CRP projection, not a Rust semantics theorem.
namespace AIpp.CTR
open AIpp.CRP
 def alpha (c : CState) : AState := ⟨c.pc, fun s k => k = AIpp.FSS.kind (c.slots s), c.status⟩
 theorem projection (c : CState) : Rel c (alpha c) := ⟨rfl, rfl, fun _ => rfl⟩
 theorem forwardRun (h : Steps (CStep p) c d) : ∃ a, Steps (AStep p) (alpha c) a ∧ Rel d a :=
   simulation h (projection c)
 theorem observe (h : Rel c a) : c.status = a.status := observation h
 theorem stutter (p : Program) (a : AState) : Steps (AStep p) a a := .refl
 theorem initialWitness (pc : AIpp.FSS.Site) : Rel (⟨pc, fun _ => none, .running⟩ : CState) (alpha ⟨pc, fun _ => none, .running⟩) := projection _
end AIpp.CTR
