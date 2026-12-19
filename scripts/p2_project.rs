//! Typed projection of verified scalar MIR. Source spans have no normal-step effect.
use aiplus::{
    mir::{self, Inst, Mir, Term, Value},
    semantic::Type,
};

fn instruction(i: &Inst) -> Result<String, &'static str> {
    Ok(match i {
        Inst::Const(d, Value::Int(x)) => format!(".lit {d} (.int ({x}))"),
        Inst::Const(d, Value::Bool(b)) => format!(".lit {d} (.bool {b})"),
        Inst::Copy(d, a) => format!(".copy {d} {a}"),
        Inst::BinaryAt(d, op, a, b, _) | Inst::Binary(d, op, a, b) if op == "+" => {
            format!(".add {d} {a} {b}")
        }
        Inst::Invoke(dest, target, args, _) => {
            let [(param, arg)] = args.as_slice() else {
                return Err("only unary calls are modeled");
            };
            let dst = dest.map_or("none".into(), |i| format!("(some {i})"));
            format!(".call {dst} {target} {param} {arg}")
        }
        Inst::Print(a) => format!(".print {a}"),
        _ => return Err("unsupported instruction"),
    })
}

pub fn project(m: &Mir) -> Result<String, &'static str> {
    mir::verify(m).map_err(|_| "invalid MIR")?;
    if !m.slots.iter().all(|t| matches!(t, Type::Int | Type::Bool)) {
        return Err("unsupported slot type");
    }
    let mut blocks = Vec::new();
    for block in &m.blocks {
        let mut ops = block
            .instructions
            .iter()
            .map(instruction)
            .collect::<Result<Vec<_>, _>>()?;
        ops.push(match block.term {
            Some(Term::Jump(b)) => format!(".jump {b}"),
            Some(Term::Branch(a, x, y)) => format!(".branch {a} {x} {y}"),
            Some(Term::Return) => ".ret none".into(),
            Some(Term::ReturnValue(s)) => format!(".ret (some {s})"),
            _ => return Err("unsupported terminator"),
        });
        blocks.push(format!("[{}]", ops.join(", ")));
    }
    Ok(format!("{} [{}]", m.slots.len(), blocks.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_outside_slice() {
        assert!(project(&Mir::default()).is_err());
        for source in [
            "fn main(){print(4-1)}",
            "fn f()->Int{return 1}\nfn main(){print(f())}",
            "fn f(a:Int,b:Int)->Int{return a+b}\nfn main(){print(f(1,2))}",
        ] {
            let m = mir::lower(source.as_bytes()).unwrap();
            mir::verify(&m).unwrap();
            assert!(project(&m).is_err());
        }
    }
}
