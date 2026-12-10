namespace AIpp.FTC
structure Row where
  fixture : Nat
  sequence : Nat
  ip : Nat
  rejection : Nat

def expected (n i : Nat) : Row := ⟨n, i, i % (n+1), if i = 100000 then 1 else 0⟩
def encode (r : Row) : String :=
  s!"{r.fixture}\t{r.sequence}\t{r.ip}\t{r.rejection}\n"
def checkRow (n i : Nat) (line : String) : Bool :=
  decide (line = encode (expected n i))
theorem rowSound (h : checkRow n i line = true) : line = encode (expected n i) :=
  of_decide_eq_true h
-- Abstract transition for each positive remaining budget and the rejection boundary.
theorem tickSound (b d : Nat) : AIpp.RTR.Step (.running (b+1) d) (.running b (d+1)) :=
  AIpp.RTR.Step.tick
theorem rejectSound (d : Nat) : AIpp.RTR.Step (.running 0 d) (.failed d) :=
  AIpp.RTR.Step.reject
end AIpp.FTC

def main (args : List String) : IO Unit := do
  match args with
  | [path] =>
    let f ← IO.FS.Handle.mk path IO.FS.Mode.read
    for n in [0, 2, 10] do
      for i in [:100001] do
        let line ← f.getLine
        unless AIpp.FTC.checkRow n i line do
          throw (IO.userError s!"FTC row mismatch {n}:{i}")
    let tail ← f.getLine
    unless tail.isEmpty do
      throw (IO.userError "FTC trailing data")
    IO.println "FTC Lean full trace PASS; 300003 rows"
  | _ => throw (IO.userError "expected witness path")
#print axioms AIpp.FTC.rowSound
#print axioms AIpp.FTC.tickSound
#print axioms AIpp.FTC.rejectSound
