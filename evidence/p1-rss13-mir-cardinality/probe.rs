use aiplus::mir::{self, Block, Inst, Mir, PreparedMir, Term, Value};
use aiplus::semantic::Type;
use aiplus::Diagnostic;

fn plan(metric: &str, count: usize) -> Mir {
    let mut slots = vec![];
    let mut blocks = vec![Block { instructions: vec![], term: Some(Term::Return) }];
    match metric {
        "slots" => slots.resize(count, Type::Int),
        "blocks" => {
            blocks = (0..count)
                .map(|i| Block {
                    instructions: vec![],
                    term: Some(if i + 1 < count { Term::Jump(i + 1) } else { Term::Return }),
                })
                .collect();
        }
        "instructions" => {
            slots.push(Type::Int);
            blocks[0].instructions = vec![Inst::Const(0, Value::Int(1)); count];
        }
        _ => unreachable!("fixed resource dimension"),
    }
    Mir { slots, blocks }
}

fn check(result: Result<(), Diagnostic>, over_limit: bool) -> Option<&'static str> {
    match result {
        Ok(()) if !over_limit => None,
        Err(error) if over_limit => {
            assert_eq!(error.code, "MIR002", "{error:?}");
            Some(error.code)
        }
        other => panic!("unexpected verification result: {other:?}"),
    }
}

fn main() {
    for (metric, limit) in [("slots", 4096), ("blocks", 1024), ("instructions", 65536)] {
        for count in [limit, limit + 1] {
            let program = plan(metric, count);
            let excess = count > limit;
            let verification = check(mir::verify(&program), excess);
            let preparation = check(PreparedMir::new(&program).map(|_| ()), excess);
            println!("{metric}={count} verify={verification:?} prepare={preparation:?}");
        }
    }
}
