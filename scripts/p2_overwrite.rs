// Emit the observed projection in Lean syntax. Handles are named by allocation order.
use aiplus::{
    exceptional_machine::PanicState,
    mir::{self, Block, Inst, Mir, Term, Value},
    semantic::Type,
    semantic_correspondence::{tac_check, tac_check_history, Failure},
};
const LIMIT: usize = 10_000_000;

fn replay(managed: bool, before: bool, read: bool, alias: bool, panic: bool) {
    let ty = if managed { Type::String } else { Type::Int };
    let mut caller = vec![if managed {
        Inst::Text(0, "old".into())
    } else {
        Inst::Const(0, Value::Int(7))
    }];
    if alias {
        caller.push(Inst::Copy(2, 0));
    }
    let mut child = vec![];
    // Place dispatch 256 just before invocation or in the suspended interval.
    if before {
        caller.resize(255, Inst::Const(3, Value::Int(0)));
    } else {
        child.resize(255, Inst::Const(3, Value::Int(0)));
    }
    caller.push(Inst::Invoke(Some(0), 1, vec![], (0, 0)));
    if read {
        caller.push(Inst::Print(0));
    }
    if alias {
        caller.push(Inst::Print(2));
    }
    if panic {
        caller.push(Inst::Panic((0, 0)));
    }
    child.push(if managed {
        Inst::Text(1, "new".into())
    } else {
        Inst::Const(1, Value::Int(42))
    });
    let m = Mir {
        slots: vec![ty.clone(), ty, Type::String, Type::Int],
        blocks: vec![
            Block {
                instructions: caller,
                term: Some(Term::Return),
            },
            Block {
                instructions: child,
                term: Some(Term::ReturnValue(1)),
            },
        ],
    };
    mir::verify(&m).unwrap();
    let (mut t, mut out) = (vec![], vec![]);
    let result = mir::run_exceptional_trace(&m, &mut out, &mut t);
    assert_eq!(result.is_err(), panic);
    assert_eq!(
        t.last().unwrap().terminal,
        Some(if panic {
            PanicState::Unhandled
        } else {
            PanicState::Finished
        })
    );
    let expected = match (managed, read) {
        (true, true) => "new\n",
        (false, true) => "42\n",
        _ => "",
    };
    assert_eq!(
        out,
        format!("{}{}", expected, if alias { "old\n" } else { "" }).as_bytes()
    );
    let transfers: Vec<_> = t
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.return_transfer.map(|x| (i, x)))
        .collect();
    let [(i, (1, 0, 0, prior, after))] = transfers[..] else {
        panic!("unexpected transfer")
    };
    let ids: Vec<_> = t
        .iter()
        .flat_map(|s| s.allocations.iter().map(|a| a.handle))
        .collect();
    let (old, new) = if managed {
        assert_eq!(ids.len(), 2);
        assert_ne!(ids[0], ids[1]);
        (Value::Managed(ids[0]), Value::Managed(ids[1]))
    } else {
        (Value::Int(7), Value::Int(42))
    };
    assert_eq!(after, new);
    assert!(prior.is_none() || prior == Some(old));
    let mut root = false;
    let mut survives = false;
    if managed {
        assert_eq!(t.iter().map(|s| s.safepoints.len()).sum::<usize>(), 1);
        let e = &t[255].safepoints[0];
        assert!(!e.pressure);
        root = e.roots.contains(&ids[0]);
        survives = e.survivors.contains(&ids[0]);
        assert!(t[i + 1].frame_handles[0].contains(&(0, ids[1])));
        assert!(!t[i + 1].frame_handles[0].contains(&(0, ids[0])));
    }
    if !panic {
        tac_check(&m, &t, &out, LIMIT).unwrap();
    }
    tac_check_history(&m, &t, &out, LIMIT).unwrap();
    {
        let mut forged = t.clone();
        forged[i].return_transfer.as_mut().unwrap().3 =
            if prior.is_some() { None } else { Some(old) };
        if !panic {
            assert!(matches!(
                tac_check(&m, &forged, &out, LIMIT),
                Err(Failure::SemanticMismatch(_))
            ));
        }
        assert!(matches!(
            tac_check_history(&m, &forged, &out, LIMIT),
            Err(Failure::SemanticMismatch(_))
        ));
    }
    let prev = if prior.is_none() {
        "none"
    } else if managed {
        "(some (.obj 0))"
    } else {
        "(some (.scalar 7))"
    };
    let next = if managed { "(.obj 1)" } else { "(.scalar 42)" };
    println!("example : project {managed} {before} {read} {alias} {panic} = ⟨{prev}, {next}, {root}, {survives}, {panic}⟩ := rfl");
}
fn main() {
    for panic in [false, true] {
        for before in [false, true] {
            for read in [false, true] {
                for alias in [false, true] {
                    replay(true, before, read, alias, panic);
                }
                replay(false, before, read, false, panic);
            }
        }
    }
}
