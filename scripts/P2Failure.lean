-- Appended to P2Step by the exceptional replay driver.

namespace Scalar
theorem noNormalStep (p : Program) (s : State) (err : Unhandled)
    (h : failure p s = some err) : step p s = none := by
  unfold failure at h
  unfold step
  cases hs : s.stack with
  | nil => rfl
  | cons f fs =>
    rw [hs] at h
    dsimp only [Bind.bind, Option.bind] at h ⊢
    cases hb : p[f.pc]? with
    | none => rfl
    | some block =>
      rw [hb] at h
      dsimp only at h ⊢
      cases hi : block[f.ip]? with
      | none => rfl
      | some op =>
        rw [hi] at h
        cases op <;> try contradiction
        case arithmetic kind d a b lo hi =>
          dsimp only at h ⊢
          cases ha : readSlot f a with
          | none => rfl
          | some va =>
            rw [ha] at h
            cases va with
            | bool _ => rfl
            | int x =>
              dsimp only at h ⊢
              cases hb' : readSlot f b with
              | none => rfl
              | some vb =>
                rw [hb'] at h
                cases vb with
                | bool _ => rfl
                | int y =>
                  dsimp only at h ⊢
                  cases hc : checked kind x y with
                  | error _ => rfl
                  | ok z => rw [hc] at h; contradiction
#print axioms noNormalStep
end Scalar
