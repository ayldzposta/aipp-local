//! A completed producer transfer must survive a later interrupted Result propagation.
use aiplus::{
    exceptional_machine::{PanicState, TraceStep},
    mir::{self, Block, Inst, Mir, Term, Value},
    semantic::Type,
    semantic_correspondence::{tac_check, Failure},
};

const LIMIT: usize = 2_000_000;

fn trace(m: &Mir, terminal: PanicState) -> (Vec<TraceStep>, Vec<u8>) {
    mir::verify(m).unwrap();
    let mut steps = Vec::new();
    let mut bytes = Vec::new();
    mir::run_exceptional_trace(m, &mut bytes, &mut steps).unwrap_err();
    assert_eq!(steps.last().unwrap().terminal, Some(terminal));
    (steps, bytes)
}

fn propagation(cleanups: &str, terminal: PanicState, expected: &[u8]) {
    let source = format!(
        "fn g()->Result[Int,Int]{{return Err(42)}}\nfn f()->Result[Int,Int]{{{cleanups}let x=g()?;print(5);return Ok(x)}}\nfn main(){{defer{{print(9)}};f();print(8)}}"
    );
    let m = mir::lower(source.as_bytes()).unwrap();
    let (steps, bytes) = trace(&m, terminal);
    assert_eq!(bytes, expected);
    let transfers: Vec<_> = steps
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.return_transfer.map(|t| (i, t)))
        .collect();
    let [(i, (2, 1, d, None, Value::Managed(h)))] = transfers[..] else {
        panic!("expected only the inner transfer");
    };
    let j = steps
        .iter()
        .position(|s| !s.payload_values.is_empty())
        .unwrap();
    assert!(i < j);
    let pending = steps[j].payload_values[0].3;
    assert_ne!(pending, Value::Managed(h));
    let used = LIMIT - tac_check(&m, &steps, &bytes, LIMIT).unwrap();
    assert_eq!(tac_check(&m, &steps, &bytes, used).unwrap(), 0);
    assert!(matches!(
        tac_check(&m, &steps, &bytes, used - 1),
        Err(Failure::BudgetExceeded(_))
    ));
    for bad in [
        None,
        Some((2, 1, d, None, pending)),
        Some((2, 1, d, Some(Value::Managed(h)), Value::Managed(h))),
        Some((2, 1, d + 1, None, Value::Managed(h))),
        Some((1, 0, d, None, Value::Managed(h))),
    ] {
        let mut altered = steps.clone();
        altered[i].return_transfer = bad;
        assert!(matches!(
            tac_check(&m, &altered, &bytes, LIMIT),
            Err(Failure::SemanticMismatch(_))
        ));
    }
    for at in [i + 1, j, steps.len() - 1] {
        let mut forged = steps.clone();
        forged[at].return_transfer = steps[i].return_transfer;
        assert!(matches!(
            tac_check(&m, &forged, &bytes, LIMIT),
            Err(Failure::SemanticMismatch(_))
        ));
    }
    let mut resource = steps.clone();
    resource[i].resource_failure = Some("RUN004");
    assert!(matches!(
        tac_check(&m, &resource, &bytes, LIMIT),
        Err(Failure::Unsupported(_))
    ));
}

#[test]
fn inner_panic() {
    propagation(
        "defer{print(1)};defer{print(7);panic(\"stop\")};",
        PanicState::Unhandled,
        b"7\n1\n9\n",
    );
}

#[test]
fn inner_late() {
    propagation(
        "defer{print(7);print(2/0)};defer{print(7)};",
        PanicState::Unhandled,
        b"7\n7\n9\n",
    );
}

#[test]
fn inner_double() {
    propagation(
        "defer{print(1)};defer{print(7);print(2/0)};defer{print(7);panic(\"stop\")};",
        PanicState::Aborted,
        b"7\n7\n",
    );
}

#[test]
fn claimed_empty_cannot_hide_overwrite() {
    let m = Mir {
        slots: vec![Type::Int, Type::Int],
        blocks: vec![
            Block {
                instructions: vec![
                    Inst::Const(0, Value::Int(7)),
                    Inst::Invoke(Some(0), 1, vec![], (0, 0)),
                    Inst::Panic((0, 0)),
                ],
                term: Some(Term::Return),
            },
            Block {
                instructions: vec![Inst::Const(1, Value::Int(42))],
                term: Some(Term::ReturnValue(1)),
            },
        ],
    };
    let (mut steps, bytes) = trace(&m, PanicState::Unhandled);
    assert!(matches!(
        tac_check(&m, &steps, &bytes, LIMIT),
        Err(Failure::Unsupported(_))
    ));
    let prior = &mut steps
        .iter_mut()
        .find_map(|s| s.return_transfer.as_mut())
        .unwrap()
        .3;
    assert_eq!(*prior, Some(Value::Int(7)));
    *prior = None;
    assert!(matches!(
        tac_check(&m, &steps, &bytes, LIMIT),
        Err(Failure::Unsupported(_))
    ));
}
