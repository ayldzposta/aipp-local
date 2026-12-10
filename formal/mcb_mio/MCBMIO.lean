namespace AIpp.MCBMIO
abbrev Row := List Nat
abbrev Witness := List Row
def expected : Witness := [
  [0, 0, 0, 0, 1, 1, 0, 1, 0, 1, 0, 0, 0],
  [0, 1, 0, 1, 1, 1, 0, 1, 1, 0, 0, 1, 1, 0, 0],
  [0, 2, 0, 2, 1, 1, 0, 1, 2, 0, 0, 1, 1, 0, 0],
  [0, 3, 0, 3, 1, 1, 0, 1, 3, 0, 0, 1, 1, 2, 0, 0, 0],
  [0, 4, 0, 4, 1, 1, 0, 1, 3, 0, 0, 1, 0, 2, 0, 0, 0],
  [0, 5, 0, 5, 1, 1, 0, 1, 4, 0, 0, 1, 0, 2, 0, 3, 0, 0, 0],
  [0, 6, 0, 0, 0, 0, 0, 0, 0],
  [1, 0, 0, 0, 1, 1, 0, 1, 0, 1, 0, 0, 0],
  [1, 1, 0, 1, 1, 1, 0, 1, 1, 0, 0, 0, 0],
  [1, 2, 1, 0, 2, 2, 0, 1, 2, 1, 0, 0, 1, 1, 0, 0, 1, 1, 0, 2, 0, 0],
  [1, 3, 0, 2, 1, 1, 0, 1, 2, 0, 0, 2, 0, 0, 0],
  [1, 4, 0, 3, 1, 1, 0, 1, 3, 0, 0, 1, 0, 2, 0, 0, 0],
  [1, 5, 0, 4, 1, 1, 0, 1, 3, 0, 0, 1, 0, 2, 0, 0, 0],
  [1, 6, 0, 0, 0, 0, 0, 0, 0],
  [2, 0, 0, 0, 1, 1, 0, 1, 0, 1, 0, 0, 0],
  [2, 1, 0, 1, 1, 1, 0, 1, 1, 0, 0, 1, 1, 2, 0, 0, 0],
  [2, 2, 0, 2, 1, 1, 0, 1, 2, 0, 0, 1, 1, 0, 0],
  [2, 3, 0, 0, 0, 0, 0, 0, 0]]
def check (w : Witness) : Bool := decide (w = expected)
theorem sound (w : Witness) (h : check w = true) : w = expected := of_decide_eq_true h
theorem complete : check expected = true := decide_eq_true rfl
theorem lengthSound (w : Witness) (h : check w = true) : w.length = 18 :=
  (congrArg List.length (sound w h)).trans rfl
end AIpp.MCBMIO
#print axioms AIpp.MCBMIO.sound
#print axioms AIpp.MCBMIO.complete
#print axioms AIpp.MCBMIO.lengthSound
