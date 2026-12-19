//! Bind the saved return payload, transfer site and interruption to production traces.
use aiplus::{
    cleanup_audit::{self, Lifecycle as L},
    exceptional_machine::PanicState,
    mir::{self, CleanupReason as Reason, Inst, Value},
    runtime, semantic_correspondence,
};

fn check(name: &str, src: &str, mode: &str, payload: i64) {
    let propagation = matches!(mode, "err" | "errCall");
    let nested = matches!(mode, "errCall" | "okCall");
    let result_case = propagation || matches!(mode, "ok" | "okCall");
    let mut program = mir::lower(src.as_bytes()).unwrap();
    let mut destinations = Vec::new();
    for block in &mut program.blocks {
        if let Some((pos, dest)) = block.instructions.iter().enumerate().find_map(|(i, ins)| {
            if let Inst::Invoke(Some(d), ..) = ins {
                Some((i, *d))
            } else {
                None
            }
        }) {
            destinations.push(dest);
            if mode == "seed" {
                block
                    .instructions
                    .insert(pos, Inst::Const(dest, Value::Int(99)));
            }
        }
    }
    assert_eq!(destinations.len(), if nested { 2 } else { 1 });
    let dest = destinations[0];
    let prepared = mir::PreparedMir::new(&program).unwrap();
    let mut out = Vec::new();
    #[cfg(observe_frames)]
    eprintln!("begin {name}");
    let result = prepared.run_general(&mut out);
    #[cfg(observe_frames)]
    eprintln!("end {name}");
    let mut interpreted = Vec::new();
    assert_eq!(runtime::run(src.as_bytes(), &mut interpreted), result);
    assert_eq!(interpreted, out);
    let mut traced = Vec::new();
    let mut trace = Vec::new();
    assert_eq!(
        mir::run_exceptional_trace(&program, &mut traced, &mut trace),
        result
    );
    assert_eq!(traced, out);
    let ledger = cleanup_audit::audit(&program, &trace, 2_000_000).unwrap();
    cleanup_audit::validate_terminal(&ledger, &mut 2_000_000).unwrap();
    semantic_correspondence::tac_check(&program, &trace, &out, 2_000_000).unwrap();
    semantic_correspondence::tac_check_history(&program, &trace, &out, 2_000_000).unwrap();
    if nested && result.is_err() {
        semantic_correspondence::audit(&program, &trace, &out, 2_000_000).unwrap();
        cleanup_audit::dlc_check(&program, &trace, &out, 2_000_000).unwrap();
    }
    let saved = trace
        .iter()
        .flat_map(|s| &s.payload_values)
        .next()
        .unwrap()
        .3;
    if mode == "managed" || result_case {
        assert!(matches!(saved, Value::Managed(_)));
    } else {
        assert_eq!(saved, Value::Int(payload));
    }
    let old = if mode == "seed" {
        Some(Value::Int(99))
    } else {
        None
    };
    let mut interrupted = None;
    let mut transfers = 0;
    let mut inner = None;
    let mut active = None;
    println!("begin {name}");
    if result_case {
        println!("TAC PASS");
    }
    println!("saved {saved:?}");
    for (i, step) in trace.iter().enumerate() {
        if let Some((id, slot)) = active {
            assert_eq!(step.payload_values, [(1, id, slot, saved)]);
        } else {
            assert!(step.payload_values.is_empty());
        }
        for e in &step.lifecycle_events {
            let id = e.registration;
            let reason = match e.event.reason {
                Some(Reason::ResultPropagation(slot)) => {
                    assert!(propagation);
                    Some(Reason::Return(Some(slot)))
                }
                Some(Reason::Return(_)) if propagation => panic!("wrong return reason"),
                reason => reason,
            };
            let phase = match (e.event.to, reason) {
                (L::Registered, _) => continue,
                (L::Executing, Some(Reason::Return(Some(slot)))) => {
                    assert!(active.replace((id, slot)).is_none());
                    if propagation {
                        "propagating"
                    } else {
                        "returning"
                    }
                }
                (L::Completed, Some(Reason::Return(Some(slot)))) => {
                    assert_eq!(active.take(), Some((id, slot)));
                    "completed"
                }
                (L::Interrupted, None) => {
                    assert_eq!(active.take().unwrap().0, id);
                    assert!(interrupted.replace(i).is_none());
                    "interrupted"
                }
                (L::Executing, Some(Reason::Unwind)) => "unwind",
                (L::Completed, Some(Reason::Unwind)) => "completed",
                (L::Aborted, None) => "aborted",
                (_, Some(Reason::Normal)) if e.frame == 0 && result.is_ok() => continue,
                _ => panic!("unexpected lifecycle {e:?}"),
            };
            assert_eq!(e.frame, usize::from(id != 0));
            println!("{phase} {id}");
        }
        if let Some(transfer) = step.return_transfer {
            if nested && transfer.0 == 2 {
                assert!(i > 0 && active.is_none() && interrupted.is_none() && transfers == 0);
                assert_eq!(transfer, (2, 1, destinations[1], None, transfer.4));
                assert!(matches!(transfer.4, Value::Managed(_)));
                assert_ne!(transfer.4, saved);
                assert!(inner.replace(i).is_none());
                println!("producer");
                continue;
            }
            assert_eq!(transfer, (1, 0, dest, old, saved));
            assert!(interrupted.is_none() && active.is_none() && result.is_ok());
            transfers += 1;
            println!("transfer");
        }
    }
    assert!(active.is_none());
    assert_eq!(inner.is_some(), nested);
    if let Some(i) = inner {
        assert!(
            i < trace
                .iter()
                .position(|s| !s.payload_values.is_empty())
                .unwrap()
        );
        let transfer = trace[i].return_transfer.unwrap();
        for changed in [
            None,
            Some((1, 1, transfer.2, None, transfer.4)),
            Some((2, 0, transfer.2, None, transfer.4)),
            Some((2, 1, dest, None, transfer.4)),
            Some((2, 1, transfer.2, Some(Value::Int(99)), transfer.4)),
            Some((2, 1, transfer.2, None, saved)),
        ] {
            let mut altered = trace.clone();
            altered[i].return_transfer = changed;
            assert!(matches!(
                semantic_correspondence::tac_check(&program, &altered, &out, 2_000_000),
                Err(semantic_correspondence::Failure::SemanticMismatch(_))
            ));
            assert!(matches!(
                semantic_correspondence::tac_check_history(&program, &altered, &out, 2_000_000),
                Err(semantic_correspondence::Failure::SemanticMismatch(_))
            ));
        }
        let mut missing = trace.clone();
        missing[i].return_transfer = None;
        assert!(semantic_correspondence::audit(&program, &missing, &out, 2_000_000).is_err());
    }
    assert_eq!(transfers, usize::from(result.is_ok()));
    assert_eq!(interrupted.is_some(), result.is_err());
    if let Some(i) = interrupted {
        let mut forged = trace.clone();
        forged[i].return_transfer = Some((1, 0, dest, old, saved));
        assert!(semantic_correspondence::audit(&program, &forged, &out, 2_000_000).is_err());
        assert!(semantic_correspondence::tac_check(&program, &forged, &out, 2_000_000).is_err());
        assert!(semantic_correspondence::tac_check_history(&program, &forged, &out, 2_000_000).is_err());
        let mut stale = trace.clone();
        stale[i + 1].payload_values = trace[i].payload_values.clone();
        assert!(semantic_correspondence::tac_check(&program, &stale, &out, 2_000_000).is_err());
        assert!(semantic_correspondence::tac_check_history(&program, &stale, &out, 2_000_000).is_err());
        assert!(semantic_correspondence::audit(&program, &stale, &out, 2_000_000).is_err());
    }
    let terminal = trace.last().unwrap().terminal.unwrap();
    assert_eq!(terminal == PanicState::Finished, result.is_ok());
    println!("output {out:?}");
    if let Err(e) = result {
        println!("{terminal:?} {} {} {}", e.code, e.start, e.end);
    } else {
        println!("Finished");
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert!(!args.is_empty() && args.len() % 4 == 0);
    for case in args.chunks_exact(4) {
        check(&case[0], &case[1], &case[2], case[3].parse().unwrap());
    }
}
