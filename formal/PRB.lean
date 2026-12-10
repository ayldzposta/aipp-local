namespace AIpp.PRB
structure Concrete where
  remaining : Nat
  tag : Nat
def project (c : Concrete) : Nat := c.remaining
inductive CStep : Concrete → Concrete → Prop where
  | tick : CStep ⟨n+1,t⟩ ⟨n,t+1⟩
inductive AStep : Nat → Nat → Prop where
  | tick : AStep (n+1) n
inductive CRun : Concrete → Concrete → Nat → Prop where
  | nil : CRun c c 0
  | cons : CStep c d → CRun d e n → CRun c e (n+1)
inductive ARun : Nat → Nat → Nat → Prop where
  | nil : ARun a a 0
  | cons : AStep a b → ARun b c n → ARun a c (n+1)
theorem simulation (h : CStep c d) : AStep (project c) (project d) := by
  cases h
  exact AStep.tick
theorem history (h : CRun c d n) : ARun (project c) (project d) n := by
  induction h with
  | nil => exact ARun.nil
  | cons hs _ ih => exact ARun.cons (simulation hs) ih
theorem decrease (h : CStep c d) : project c = project d + 1 := by
  cases h
  rfl
theorem terminal (t : Nat) (h : CStep ⟨0,t⟩ d) : False := by
  cases h
theorem progress (n t : Nat) : ∃ d, CStep ⟨n+1,t⟩ d := ⟨⟨n,t+1⟩, CStep.tick⟩
theorem noStutter (h : CStep c d) : project c ≠ project d := by
  intro eq
  have h' := decrease h
  rw [eq] at h'
  exact (Nat.ne_of_lt (Nat.lt_succ_self (project d))) h'
theorem accounting (h : CRun c d n) : project c = project d + n := by
  induction h with
  | nil => rfl
  | cons hs _ ih => exact (decrease hs).trans (congrArg Nat.succ ih)
theorem terminalExact (h : CRun c ⟨0,t⟩ n) : project c = n :=
  (accounting h).trans (Nat.zero_add n)
theorem tagErasure (n t u : Nat) : project ⟨n,t⟩ = project ⟨n,u⟩ := rfl
theorem witness : CRun ⟨2,0⟩ ⟨0,2⟩ 2 := CRun.cons CStep.tick (CRun.cons CStep.tick CRun.nil)
end AIpp.PRB
