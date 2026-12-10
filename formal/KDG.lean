-- Inspection only; no new proof obligations or production semantics.
open Lean
namespace AIpp.KDG
partial def constants (e : Expr) (acc : List Name) : List Name :=
  match e with
  | .const n _ => n :: acc
  | .app f a => constants a (constants f acc)
  | .lam _ t b _ => constants b (constants t acc)
  | .forallE _ t b _ => constants b (constants t acc)
  | .letE _ t v b _ => constants b (constants v (constants t acc))
  | .mdata _ b => constants b acc
  | .proj n _ b => constants b (n :: acc)
  | _ => acc

def describe (c : ConstantInfo) : String × List Name :=
  let ts := constants c.type []
  match c with
  | .axiomInfo _ => ("axiom", ts)
  | .thmInfo v => ("theorem", constants v.value ts)
  | .defnInfo v => ("definition", constants v.value ts)
  | .opaqueInfo v => ("opaque", constants v.value ts)
  | .inductInfo _ => ("inductive", ts)
  | .ctorInfo _ => ("constructor", ts)
  | .recInfo _ => ("recursor", ts)
  | .quotInfo _ => ("quotient", ts)

partial def walk (env : Environment) (todo : List Name) (seen : Std.HashSet Name) : IO Unit := do
  match todo with
  | [] => pure ()
  | n :: rest =>
    if seen.contains n then walk env rest seen
    else
      match env.find? n with
      | none => throw (IO.userError ("unknown declaration: " ++ n.toString))
      | some c =>
        let (kind, deps) := describe c
        let deps := deps.eraseDups
        IO.println ("KDG\t" ++ n.toString ++ "\t" ++ kind ++ "\t" ++ String.intercalate "\t" (deps.map Name.toString))
        walk env (deps ++ rest) (seen.insert n)
end AIpp.KDG
