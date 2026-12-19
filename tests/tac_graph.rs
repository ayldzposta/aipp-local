use aiplus::{
    exceptional_machine::PanicState,
    mir::{self, Block, Inst, Mir, Term, Value},
    semantic::Type,
    semantic_correspondence::{tac_check_history, Failure},
};

const LIMIT: usize = 10_000_000;

fn graph(depth: usize, rooted: bool, read: bool, double: bool) {
    let mut slots = vec![Type::String];
    let mut caller = vec![Inst::Text(0, "old".into())];
    for d in 1..=depth {
        slots.push(Type::List(Box::new(slots[d - 1].clone())));
        caller.push(Inst::List(d, vec![d - 1, d - 1]));
    }
    let idx = slots.len();
    slots.extend([Type::Int, Type::String]);
    if double {
        caller.push(Inst::PushCleanup(2));
    }
    caller.push(Inst::Invoke(Some(0), 1, vec![], (0, 0)));
    if read {
        caller.push(Inst::Print(0));
    }
    if rooted {
        caller.push(Inst::Const(idx, Value::Int(0)));
        for d in (1..=depth).rev() {
            caller.push(Inst::Index(d - 1, d, idx, (0, 0)));
        }
        caller.push(Inst::Print(0));
    }
    caller.push(Inst::Panic((0, 0)));
    if double {
        caller.push(Inst::RunCleanup(2));
    }
    let mut child = vec![Inst::Const(idx, Value::Int(0)); 256];
    child.push(Inst::Text(idx + 1, "new".into()));
    let mut blocks = vec![
        Block {
            instructions: caller,
            term: Some(Term::Return),
        },
        Block {
            instructions: child,
            term: Some(Term::ReturnValue(idx + 1)),
        },
    ];
    if double {
        blocks.push(Block {
            instructions: vec![Inst::Panic((0, 0))],
            term: Some(Term::CleanupEnd),
        });
    }
    if double {
        let body = blocks[0].instructions.split_off(depth + 2);
        blocks[0].term = Some(Term::Jump(3));
        blocks.push(Block {
            instructions: body,
            term: Some(Term::Return),
        });
    }
    let m = Mir { slots, blocks };
    mir::verify(&m).unwrap();
    let (mut t, mut out) = (vec![], vec![]);
    mir::run_exceptional_trace(&m, &mut out, &mut t).unwrap_err();
    let terminal = t.last().unwrap().terminal.unwrap();
    assert_eq!(
        terminal,
        if double {
            PanicState::Aborted
        } else {
            PanicState::Unhandled
        }
    );
    assert_eq!(
        out,
        format!(
            "{}{}",
            if read { "new\n" } else { "" },
            if rooted { "old\n" } else { "" }
        )
        .as_bytes()
    );
    let remaining = tac_check_history(&m, &t, &out, LIMIT).unwrap();
    let used = LIMIT - remaining;
    assert_eq!(tac_check_history(&m, &t, &out, used).unwrap(), 0);
    assert!(matches!(
        tac_check_history(&m, &t, &out, used - 1),
        Err(Failure::BudgetExceeded(_))
    ));
    let ids: Vec<_> = t
        .iter()
        .flat_map(|s| s.allocations.iter().map(|a| a.handle))
        .collect();
    assert_eq!(ids.len(), depth + 2);
    let transfers: Vec<_> = t
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.return_transfer.map(|x| (i, x)))
        .collect();
    let [(i, (1, 0, 0, prior, after))] = transfers[..] else {
        panic!("unexpected transfers")
    };
    assert_eq!(after, Value::Managed(ids[depth + 1]));
    assert_eq!(prior, read.then_some(Value::Managed(ids[0])));
    let event = &t[255].safepoints[0];
    assert!(!event.pressure);
    let ord = |h| ids.iter().position(|x| *x == h).unwrap();
    let mut roots: Vec<_> = event.roots.iter().copied().map(ord).collect();
    roots.sort_unstable();
    let mut live: Vec<_> = event.survivors.iter().copied().map(ord).collect();
    live.sort_unstable();
    let mut edges = vec![];
    for (h, children) in &event.graph {
        for c in children {
            edges.push((ord(*h), ord(*c)));
        }
    }
    edges.sort_unstable();
    println!(
        "GRAPH {depth} {rooted} {read} {double} {} {} {roots:?} {edges:?} {live:?}",
        prior.is_some(),
        terminal == PanicState::Aborted
    );
    let reject = |steps: &[_]| assert!(tac_check_history(&m, steps, &out, LIMIT).is_err());
    let mut forged = t.clone();
    forged[i].return_transfer.as_mut().unwrap().3 = if read {
        None
    } else {
        Some(Value::Managed(ids[0]))
    };
    assert!(matches!(
        tac_check_history(&m, &forged, &out, LIMIT),
        Err(Failure::SemanticMismatch(_))
    ));
    if rooted {
        let mut forged = t.clone();
        forged[255].safepoints[0]
            .graph
            .iter_mut()
            .find(|(h, _)| *h == ids[1])
            .unwrap()
            .1
            .pop();
        reject(&forged);
        let mut forged = t.clone();
        forged[255].safepoints[0].roots.retain(|h| *h != ids[depth]);
        reject(&forged);
    }
    let mut forged = t.clone();
    let survivors = &mut forged[255].safepoints[0].survivors;
    if rooted || read {
        survivors.retain(|h| *h != ids[0]);
    } else {
        survivors.push(ids[0]);
    }
    reject(&forged);
}

#[test]
fn nested_exceptional_transfers() {
    for depth in [2, 3, 5] {
        for rooted in [false, true] {
            for read in [false, true] {
                for double in [false, true] {
                    graph(depth, rooted, read, double);
                }
            }
        }
    }
}
