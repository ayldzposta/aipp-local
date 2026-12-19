use aiplus::{
    mir::{self, Inst, Mir, PreparedMir},
    runtime, safepoint_audit, Diagnostic,
};

fn copies(program: &Mir) -> Vec<(usize, usize)> {
    program
        .blocks
        .iter()
        .enumerate()
        .flat_map(|(b, block)| {
            block
                .instructions
                .iter()
                .enumerate()
                .filter_map(move |(i, inst)| matches!(inst, Inst::Copy(..)).then_some((b, i)))
        })
        .collect()
}

fn variant(source: &str, single: bool) -> Mir {
    // Preserve all diagnostic offsets by replacing the binding with spaces.
    let bare = source.replacen("let v=", "      ", 1);
    assert_ne!(bare, source);
    assert_eq!(mir::lower(bare.as_bytes()).unwrap_err().code, "MIR001");
    let mut program = mir::lower(source.as_bytes()).unwrap();
    mir::verify(&program).unwrap();
    let mut sites = copies(&program);
    if source.contains("let v=tap()") {
        assert_eq!(sites.len(), 2);
        sites.retain(|&(b, i)| {
            let block = &program.blocks[b];
            !matches!((&block.instructions[i],&block.term),
                (Inst::Copy(dst,_),Some(mir::Term::ReturnValue(ret))) if dst==ret)
        });
        assert_eq!(sites.len(), 1);
        let (b, i) = sites[0];
        assert!(
            matches!((&program.blocks[b].instructions[i-1],&program.blocks[b].instructions[i]),
            (Inst::BinaryAt(dst,..),Inst::Copy(_,src)) if dst==src)
        );
    }
    if single {
        assert_eq!(sites.len(), 1);
    }
    let (b, i) = sites[0];
    if !single {
        assert_eq!(b, 0);
        assert!(matches!(
            program.blocks[b].instructions[i - 1],
            Inst::List(..)
        ));
    }
    program.blocks[b].instructions.remove(i);
    mir::verify(&program).unwrap();
    program
}

fn compare(source: &str, program: &Mir, stdout: &[u8], expected: Result<(), Diagnostic>) {
    let bare = source.replacen("let v=", "      ", 1);
    let mut out = Vec::new();
    assert_eq!(runtime::run(bare.as_bytes(), &mut out), expected);
    assert_eq!(out, stdout);
    let prepared = PreparedMir::new(program).unwrap();
    for general in [false, true] {
        out.clear();
        let actual = if general {
            prepared.run_general(&mut out)
        } else {
            prepared.run(&mut out)
        };
        assert_eq!(actual, expected);
        assert_eq!(out, stdout);
    }
    println!("direct_lower=MIR001 variant_match=true source={source:?} output={out:?} result={expected:?}");
}

fn main() {
    for (expr, taken) in [
        "1", "true", "\"x\"", "1d", "1+2", "[1]", "[1][0]", "tap()+1", "1/0", "[1][1]",
    ]
    .into_iter()
    .map(|e| (e, true))
    .chain([("tap()+1", false), ("1/0", false)])
    {
        let prefix = if taken { "" } else { "if false{" };
        let suffix = if taken { "" } else { "}" };
        let source=format!("fn tap()->Int{{print(4);return 2}}\nfn main(){{defer{{print(7)}};print(3);{prefix}let v={expr}{suffix};print(9)}}");
        let program = variant(&source, true);
        let trap = match (expr, taken) {
            ("1/0", true) => Some("integer overflow or division by zero"),
            ("[1][1]", true) => Some("index out of bounds"),
            _ => None,
        };
        if let Some(message) = trap {
            let start = source.find("let v=").unwrap() + 6;
            compare(
                &source,
                &program,
                b"3\n7\n",
                Err(Diagnostic {
                    code: "RUN002",
                    start,
                    end: start + expr.len(),
                    message,
                }),
            );
        } else {
            let output: &[u8] = if taken && expr == "tap()+1" {
                b"3\n4\n9\n7\n"
            } else {
                b"3\n9\n7\n"
            };
            compare(&source, &program, output, Ok(()));
        }
    }
    let source="fn main(){let v=[7];let kept=[42];defer{print(kept[0])};var i=0;while i<75{i+=1};print(i)}";
    let program = variant(source, false);
    compare(source, &program, b"75\n42\n", Ok(()));
    let mut trace = Vec::new();
    let mut output = Vec::new();
    mir::run_exceptional_trace(&program, &mut output, &mut trace).unwrap();
    assert_eq!(output, b"75\n42\n");
    let handles: Vec<_> = trace
        .iter()
        .flat_map(|s| &s.allocations)
        .map(|a| a.handle)
        .collect();
    assert_eq!(handles.len(), 2);
    assert_ne!(handles[0], handles[1]);
    assert_eq!(
        safepoint_audit::audit(&program, &trace, 20_000_000).unwrap(),
        1
    );
    let event = trace
        .iter_mut()
        .flat_map(|s| &mut s.safepoints)
        .next()
        .unwrap();
    assert!(!event.pressure && !event.roots.contains(&handles[0]));
    assert!(event.roots.contains(&handles[1]));
    assert_eq!(event.survivors, [handles[1]]);
    event.survivors.clear();
    assert!(safepoint_audit::audit(&program, &trace, 20_000_000).is_err());

    let mut needed = mir::lower(b"fn main(){let v=[7];print(v[0])}").unwrap();
    mir::verify(&needed).unwrap();
    let sites = copies(&needed);
    assert_eq!(sites.len(), 1);
    let (b, i) = sites[0];
    needed.blocks[b].instructions.remove(i);
    assert!(mir::verify(&needed).is_err());
    println!("discarded_list_absent=true cleanup_survived=true missing_survivor_rejected=true missing_live_copy_rejected=true");
}
