mod p2_project;
use aiplus::{exceptional_machine::PanicState, mir, runtime};

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert!(!args.is_empty() && args.len() % 4 == 0);
    for case in args.chunks_exact(4) {
        let (name, source, expr, expected) = (&case[0], &case[1], &case[2], &case[3]);
        let m = mir::lower(source.as_bytes()).unwrap();
        let prepared = mir::PreparedMir::new(&m).unwrap();
        println!("{name} {m:?}");
        println!("projection {}", p2_project::project(&m, true).unwrap());
        let mut out = Vec::new();
        #[cfg(observe_frames)]
        eprintln!("begin {name}");
        let err = prepared.run_general(&mut out).unwrap_err();
        #[cfg(observe_frames)]
        eprintln!("end {name}");
        let mut reference = Vec::new();
        assert_eq!(
            runtime::run(source.as_bytes(), &mut reference).unwrap_err(),
            err
        );
        assert_eq!(out, reference);
        assert_eq!(out, expected.as_bytes());
        let start = source.find(expr).unwrap();
        assert_eq!(source.matches(expr).count(), 1);
        assert_eq!(err.code, "RUN002");
        assert_eq!(err.message, "integer overflow or division by zero");
        assert_eq!((err.start, err.end), (start, start + expr.len()));
        let mut trace = Vec::new();
        let mut bytes = Vec::new();
        assert_eq!(
            mir::run_exceptional_trace(&m, &mut bytes, &mut trace).unwrap_err(),
            err
        );
        assert_eq!(out, bytes);
        assert_eq!(trace.last().unwrap().terminal, Some(PanicState::Unhandled));
        assert!(trace.iter().all(|row| row.return_transfer.is_none()));
        println!("Unhandled {} {} {} {out:?}", err.code, err.start, err.end);
    }
}
