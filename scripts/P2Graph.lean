-- Appended to P2Overwrite.lean. Allocation ordinals name the objects.
namespace Graph
abbrev Edges := List (Nat × Nat)

inductive Reach (roots : List Nat) (edges : Edges) : Nat → Prop
  | root {i} : i ∈ roots → Reach roots edges i
  | child {i j} : Reach roots edges i → (i,j) ∈ edges → Reach roots edges j

def has (i : Nat) : List Nat → Bool
  | [] => false
  | j :: js => decide (i = j) || has i js

theorem hasMem (i : Nat) (xs : List Nat) (h : has i xs = true) : i ∈ xs := by
  induction xs with
  | nil => contradiction
  | cons j xs ih =>
    change (decide (i = j) || has i xs) = true at h
    cases e : decide (i = j) with
    | true =>
      have eq := of_decide_eq_true e
      subst j
      exact .head _
    | false =>
      rw [e] at h
      exact .tail _ (ih h)

theorem appendCases {i : Nat} (xs ys : List Nat) (h : i ∈ xs ++ ys) :
    i ∈ xs ∨ i ∈ ys := by
  induction xs with
  | nil => exact .inr h
  | cons x xs ih =>
    cases h with
    | head => exact .inl (.head _)
    | tail _ h =>
      cases ih h with
      | inl t => exact .inl (.tail _ t)
      | inr t => exact .inr t

-- One wave follows all outgoing edges from the previous frontier.
def wave (seen : List Nat) : Edges → List Nat
  | [] => []
  | (a,b) :: es =>
    cond (has a seen) (b :: wave seen es) (wave seen es)

def mark (roots : List Nat) (edges : Edges) : Nat → List Nat
  | 0 => roots
  | n+1 =>
    let seen := mark roots edges n
    seen ++ wave seen edges

theorem waveSource {seen : List Nat} {j : Nat} (es : Edges)
    (h : j ∈ wave seen es) : ∃ i, i ∈ seen ∧ (i,j) ∈ es := by
  induction es with
  | nil => cases h
  | cons e es ih =>
    obtain ⟨a,b⟩ := e
    change j ∈ cond (has a seen) (b :: wave seen es) (wave seen es) at h
    cases e : has a seen with
    | true =>
      rw [e] at h
      have ha := hasMem a seen e
      cases h with
      | head => exact ⟨a,ha,.head _⟩
      | tail _ t =>
        obtain ⟨i,hi,he⟩ := ih t
        exact ⟨i,hi,.tail _ he⟩
    | false =>
      rw [e] at h
      obtain ⟨i,hi,he⟩ := ih h
      exact ⟨i,hi,.tail _ he⟩

theorem sound {roots : List Nat} {edges : Edges} (n : Nat) {j : Nat}
    (h : j ∈ mark roots edges n) : Reach roots edges j := by
  induction n generalizing j with
  | zero => exact .root h
  | succ n ih =>
    cases appendCases (mark roots edges n) (wave (mark roots edges n) edges) h with
    | inl old => exact ih old
    | inr fresh =>
      obtain ⟨i,hi,he⟩ := waveSource edges fresh
      exact .child (ih hi) he

def every {α : Type} (p : α → Bool) : List α → Bool
  | [] => true
  | x :: xs => p x && every p xs

theorem bothTrue {x y : Bool} (h : (x && y) = true) : x = true ∧ y = true := by
  cases x <;> cases y <;> first | contradiction | exact ⟨rfl,rfl⟩

theorem checked {α : Type} {p : α → Bool} {xs : List α} {x : α}
    (ok : every p xs = true) (h : x ∈ xs) : p x = true := by
  induction h with
  | head =>
    change (p _ && _) = true at ok
    exact (bothTrue ok).1
  | tail _ _ ih =>
    change (_ && _) = true at ok
    exact ih (bothTrue ok).2

def certificate (roots : List Nat) (es : Edges) (live : List Nat) (fuel : Nat) :=
  every (fun i => has i live) roots &&
  every (fun e => !has e.1 live || has e.2 live) es &&
  every (fun i => has i (mark roots es fuel)) live

theorem found {i : Nat} {xs : List Nat} (h : i ∈ xs) : has i xs = true := by
  induction h with
  | head =>
    change (decide (i = i) || _) = true
    rw [decide_eq_true (rfl : i = i)]
    rfl
  | tail j xs ih =>
    change (decide (i = j) || _) = true
    rw [ih]
    cases decide (i = j) <;> rfl

-- A bounded search only supplies positive witnesses. Closure proves completeness.
theorem exactClosure {roots live : List Nat} {es : Edges} {n : Nat}
    (ok : certificate roots es live n = true) (j : Nat) :
    j ∈ live ↔ Reach roots es j := by
  unfold certificate at ok
  obtain ⟨both, witnesses⟩ := bothTrue ok
  obtain ⟨initial, closed⟩ := bothTrue both
  constructor
  · intro h
    exact sound n (hasMem j _ (checked (p := fun i => has i (mark roots es n)) witnesses h))
  · intro path
    induction path with
    | root h => exact hasMem _ _ (checked (p := fun i => has i live) initial h)
    | @child i j _ e ih =>
      have next : (!has i live || has j live) = true := checked (p := fun e : Nat × Nat => !has e.1 live || has e.2 live) closed e
      rw [found ih] at next
      exact hasMem _ _ next

theorem prunedButReachable {roots : List Nat} {edges : Edges} {old parent : Nat}
    (bs : List Bool) (dead : bs.all id = false)
    (path : Reach roots edges parent) (link : (parent,old) ∈ edges) :
    history (some (.obj old)) bs = none ∧ Reach roots edges old := by
  constructor
  · rw [objectHistory, dead]
    rfl
  · exact .child path link

#print axioms hasMem
#print axioms appendCases
#print axioms waveSource
#print axioms sound
#print axioms bothTrue
#print axioms checked
#print axioms found
#print axioms exactClosure
#print axioms prunedButReachable

-- Fixture topology. The outer list has two references to the same child
-- at each level. The observed graph describes survivors, not the whole heap.
def chain : Nat → Edges
  | 0 => []
  | d+1 => chain d ++ [(d+1,d),(d+1,d)]

def expectedRoots (d : Nat) (outer read : Bool) :=
  (if read then [0] else []) ++ (if outer then [d] else [])

def shape (d : Nat) (outer read fault : Bool) :=
  (expectedRoots d outer read, if outer then chain d else [],
   (history (some (.obj 0)) [read]).isSome, fault)
