use aiplus::{
    mir::{self, Inst, Mir, Term, Value},
    runtime,
    semantic::Type,
};

// Structural filter only. Successful execution and arithmetic bounds are separate.
fn structural(m: &Mir, name: &str) -> Result<(), &'static str> {
    mir::verify(m).map_err(|_| "invalid")?;
    if !m.slots.iter().all(|t| matches!(t, Type::Int | Type::Bool)) {
        return Err("type");
    }
    let mut edges = vec![Vec::new(); m.blocks.len()];
    let mut incoming = vec![0; edges.len()];
    for (block, next) in m.blocks.iter().zip(&mut edges) {
        for inst in &block.instructions {
            match inst {
                Inst::Const(_, Value::Int(_) | Value::Bool(_))
                | Inst::Copy(..)
                | Inst::Print(_) => {}
                Inst::BinaryAt(_, op, ..) | Inst::Binary(_, op, ..) if op == "+" => {}
                Inst::Invoke(_, target, ..) => next.push(*target),
                _ => return Err("instruction"),
            }
        }
        match block.term {
            Some(Term::Jump(b)) => next.push(b),
            Some(Term::Branch(_, a, b)) => next.extend([a, b]),
            Some(Term::Return | Term::ReturnValue(_)) => {}
            _ => return Err("terminator"),
        }
        for &target in next.iter() {
            *incoming.get_mut(target).ok_or("target")? += 1usize;
        }
    }
    // Every call and control edge must decrease a common reverse topological rank.
    let mut ready: Vec<_> = (0..edges.len()).filter(|&i| incoming[i] == 0).collect();
    let mut ranks = vec![0; edges.len()];
    let mut count = 0;
    while let Some(i) = ready.pop() {
        ranks[i] = edges.len() - count;
        count += 1;
        for &j in &edges[i] {
            incoming[j] -= 1;
            if incoming[j] == 0 {
                ready.push(j);
            }
        }
    }
    if count == edges.len() {
        let pairs: Vec<_> = edges
            .iter()
            .enumerate()
            .flat_map(|(i, row)| row.iter().map(move |&j| (i, j)))
            .collect();
        let proof = format!(
            "{}True.intro{}",
            "And.intro (by decide) (".repeat(pairs.len()),
            ")".repeat(pairs.len())
        );
        println!("theorem {name}_dag (a : Nat) : ¬ P2.Path {pairs:?} a a := by");
        println!("  apply P2.acyclic (r := fun i => ({ranks:?} : List Nat)[i]?.getD 0)");
        println!("  exact {proof}");
        println!("#print axioms {name}_dag");
        Ok(())
    } else {
        Err("cycle")
    }
}

fn main() {
    for (name, src, expected) in [
        ("call", "fn up(x:Int)->Int{return x+1}\nfn main(){print(up(2))}", Ok(())),
        ("branch", "fn main(){if true{print(3)}else{print(4)}}", Ok(())),
        ("nested", "fn leaf(b:Bool)->Unit{if b{print(4);return};print(3)}\nfn relay(b:Bool)->Unit{leaf(b)}\nfn main(){relay(false)}", Ok(())),
        ("loop", "fn main(){var again=true;while again{again=false};print(3)}", Err("cycle")),
        ("recursion", "fn down(again:Bool)->Int{if again{return down(false)}else{return 3}}\nfn main(){print(down(true))}", Err("cycle")),
        ("untaken", "fn main(){if false{while true{print(4)}};print(3)}", Err("cycle")),
        ("subtract", "fn main(){print(4-1)}", Err("instruction")),
    ] {
        let m = mir::lower(src.as_bytes()).unwrap();
        let mut out = Vec::new();
        mir::PreparedMir::new(&m).unwrap().run_general(&mut out).unwrap();
        let mut interpreted = Vec::new();
        runtime::run(src.as_bytes(), &mut interpreted).unwrap();
        assert_eq!(out, b"3\n");
        assert_eq!(out, interpreted);
        assert_eq!(structural(&m, name), expected, "{name}");
        eprintln!("{name} general=3 interpreter=3 structural={expected:?}");
    }
    assert_eq!(structural(&Mir::default(), "invalid"), Err("invalid"));
}
