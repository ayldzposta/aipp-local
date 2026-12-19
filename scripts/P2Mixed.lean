-- Appended inside Graph.Pressure.Dual.Frames.
namespace Mixed

-- Frame, registration, slot, allocation ordinal, exit kind (0 return, 1 ?).
abbrev Tagged := Nat × Nat × Nat × Nat × Nat
def eraseKind (p : Tagged) : Saved := (p.1,p.2.1,p.2.2.1,p.2.2.2.1)
def identityOf (p : Tagged) := (p.1,p.2.1,p.2.2.2.1,p.2.2.2.2)

-- The source creates a string and an Err. Propagation additionally
-- extracts the error and builds a fresh Err sharing that string.
def wrapper (base kind : Nat) := base + 1 + kind

def identities (level base : Nat) : List Nat → List (Nat × Nat × Nat × Nat)
  | [] => []
  | k :: ks =>
    let obj := wrapper base k
    (level+1,level,obj,k) :: identities (level+1) (obj+1) ks

def linksFor (base : Nat) : List Nat → Edges
  | [] => []
  | k :: ks =>
    let obj := wrapper base k
    [(base+1,base)] ++ (if k == 1 then [(obj,base)] else []) ++ linksFor (obj+1) ks

def lastText (base : Nat) : List Nat → Nat
  | [] => base
  | k :: ks => match ks with
    | [] => base
    | _ :: _ => lastText (wrapper base k + 1) ks

def writesFor (kinds : List Nat) (success : Bool) :=
  if success then (identities 0 1 kinds).reverse.map (fun (f,r,x,_) => (f,r,x)) else []

theorem freshErr (base : Nat) : wrapper base 1 ≠ wrapper base 0 :=
  Nat.succ_ne_self (base+1)

theorem erasedMember {p : Tagged} {ps : List Tagged} (h : p ∈ ps) :
    eraseKind p ∈ ps.map eraseKind := by
  induction h with
  | head => exact .head _
  | tail _ _ ih => exact .tail _ ih

-- A projection that drops the reason is used only for lookup. The ordered
-- reason-bearing identity list is checked separately against the source.
theorem protectedExit {bindings : List Binding} {ps : List Tagged}
    {roots a b : List Nat} {es : Edges} {n m : Nat}
    (bound : every (attached bindings) (ps.map eraseKind) = true)
    (scan : every (rooted roots) bindings = true)
    (first : certificate roots es a n = true)
    (second : certificate roots es b m = true)
    {f r v x kind : Nat} (pending : (f,r,v,x,kind) ∈ ps) :
    lookup f v bindings = some x ∧ x ∈ a ∧ x ∈ b ∧
    ∀ j, Reach [x] es j → j ∈ a ∧ j ∈ b := by
  have e : (f,r,v,x) ∈ ps.map eraseKind := erasedMember pending
  obtain ⟨slot, one, two⟩ := pendingProtected bound scan first second e
  exact ⟨slot, one, two, fun _ path => bothSweeps scan first second slot path⟩

theorem simultaneous {bindings : List Binding} {ps : List Tagged}
    {roots a b : List Nat} {es : Edges} {n m : Nat}
    (bound : every (attached bindings) (ps.map eraseKind) = true)
    (scan : every (rooted roots) bindings = true)
    (first : certificate roots es a n = true)
    (second : certificate roots es b m = true)
    {f r v x g s w y : Nat}
    (normal : (f,r,v,x,0) ∈ ps) (propagate : (g,s,w,y,1) ∈ ps) :
    (lookup f v bindings = some x ∧ lookup g w bindings = some y) ∧
    (x ∈ a ∧ y ∈ a) ∧ (x ∈ b ∧ y ∈ b) := by
  obtain ⟨sx,xa,xb,_⟩ := protectedExit bound scan first second normal
  obtain ⟨sy,ya,yb,_⟩ := protectedExit bound scan first second propagate
  exact ⟨⟨sx,sy⟩,⟨xa,ya⟩,⟨xb,yb⟩⟩

#print axioms freshErr
#print axioms erasedMember
#print axioms protectedExit
#print axioms simultaneous
