use aiplus::{exceptional_machine::TraceStep, mir, resource, runtime, safepoint_audit, Diagnostic};

const MIB: usize = 1024 * 1024;

fn observe(
    program: &mir::Mir,
    reserved: usize,
    expected: &Result<(), Diagnostic>,
) -> Vec<TraceStep> {
    resource::with_shared_budget(reserved, || {
        let mut trace = Vec::new();
        let mut out = Vec::new();
        let result = mir::run_exceptional_trace(program, &mut out, &mut trace);
        assert_eq!(&result, expected);
        assert_eq!(out, b"3\n9\n42\n");
        trace
    })
    .unwrap()
}

fn main() {
    for panic in [false, true] {
        let tail = if panic { "print(1/0)" } else { "return" };
        let source=format!("fn main(){{let pad=\"x\";let kept=[42];defer{{print(kept[0])}};defer{{let temp=[9];print(temp[0])}};print(3);{tail}}}");
        let mut out = Vec::new();
        let expected = runtime::run(source.as_bytes(), &mut out);
        assert_eq!(out, b"3\n9\n42\n");
        if panic {
            let start = source.find("1/0").unwrap();
            let e = expected.as_ref().unwrap_err();
            assert_eq!(
                (e.code, e.start, e.end, e.message),
                (
                    "RUN002",
                    start,
                    start + 3,
                    "integer overflow or division by zero"
                )
            );
        } else {
            assert!(expected.is_ok());
        }

        let mut program = mir::lower(source.as_bytes()).unwrap();
        let block = &mut program.blocks[0].instructions;
        let Some(mir::Inst::Text(dst, _)) = block.first() else {
            panic!("missing padding")
        };
        let dst = *dst;
        block.splice(..1, (0..63).map(|_| mir::Inst::Text(dst, "x".repeat(MIB))));
        let prepared = mir::PreparedMir::new(&program).unwrap();
        let calibrated = observe(&program, 0, &expected);
        let attempts: Vec<_> = calibrated
            .iter()
            .flat_map(|s| &s.allocation_attempts)
            .collect();
        assert_eq!(attempts.len(), 65);
        assert!(attempts.iter().all(|a| !a.pressure && a.handle.is_some()));
        let fit = 64 * MIB - attempts.last().unwrap().after.unwrap();
        drop(calibrated);
        for reserve in [fit, fit + 1] {
            let mut trace = observe(&program, reserve, &expected);
            let count = safepoint_audit::audit(&program, &trace, 20_000_000).unwrap();
            assert_eq!(count, reserve - fit);
            resource::with_shared_budget(reserve, || {
                let mut output = Vec::new();
                assert_eq!(prepared.run_general(&mut output), expected);
                assert_eq!(output, out);
            })
            .unwrap();
            println!("panic={panic} reserved={reserve} sweeps={count} output={out:?} result={expected:?}");
            if count == 0 {
                continue;
            }
            let alloc: Vec<_> = trace
                .iter()
                .flat_map(|s| &s.allocations)
                .map(|a| a.handle)
                .collect();
            assert_eq!(alloc.len(), 65);
            let step = trace.iter_mut().find(|s| !s.safepoints.is_empty()).unwrap();
            assert_eq!(step.pending, panic);
            assert_eq!(step.allocations[0].handle, alloc[64]);
            let event = &mut step.safepoints[0];
            println!(
                "pending={} roots={:?} survivors={:?} kept={:?}",
                step.pending, event.roots, event.survivors, alloc[63]
            );
            assert!(event.pressure && event.temporary.is_empty());
            assert!(alloc[..62]
                .iter()
                .all(|h| !event.roots.contains(h) && !event.survivors.contains(h)));
            assert_eq!(event.survivors.len(), 2);
            assert_ne!(alloc[62], alloc[63]);
            assert!(event.roots.contains(&alloc[62]) && event.survivors.contains(&alloc[62]));
            assert!(event.roots.contains(&alloc[63]) && event.survivors.contains(&alloc[63]));
            event.survivors.retain(|h| *h != alloc[63]);
            assert!(safepoint_audit::audit(&program, &trace, 20_000_000).is_err());
            println!("missing cleanup survivor rejected");
        }
    }
}
