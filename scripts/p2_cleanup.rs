//! Cross-check the concrete VM, general MIR path, and lifecycle ledger.
use aiplus::{
    cleanup_audit::{self, Lifecycle},
    exceptional_machine::PanicState,
    mir::{self, CleanupReason},
    resource::with_read_root,
    runtime,
};
use std::path::Path;

fn check(name: &str, source: &str) {
    let m = mir::lower(source.as_bytes()).unwrap();
    let prepared = mir::PreparedMir::new(&m).unwrap();
    let mut bytes = Vec::new();
    #[cfg(observe_frames)]
    eprintln!("begin {name}");
    let error = prepared.run_general(&mut bytes).unwrap_err();
    #[cfg(observe_frames)]
    eprintln!("end {name}");
    let mut interpreted = Vec::new();
    assert_eq!(
        runtime::run(source.as_bytes(), &mut interpreted).unwrap_err(),
        error
    );
    assert_eq!(interpreted, bytes);
    let mut traced = Vec::new();
    let mut trace = Vec::new();
    assert_eq!(
        mir::run_exceptional_trace(&m, &mut traced, &mut trace).unwrap_err(),
        error
    );
    assert_eq!(traced, bytes);
    assert!(trace.iter().all(|s| s.return_transfer.is_none()));
    let ledger = cleanup_audit::audit(&m, &trace, 2_000_000).unwrap();
    cleanup_audit::validate_terminal(&ledger, &mut 2_000_000).unwrap();
    let mut damaged = trace.clone();
    damaged
        .iter_mut()
        .find(|s| !s.lifecycle_events.is_empty())
        .unwrap()
        .lifecycle_events
        .remove(0);
    assert!(cleanup_audit::audit(&m, &damaged, 2_000_000).is_err());

    let terminal = trace.last().unwrap().terminal.unwrap();
    assert!(matches!(
        terminal,
        PanicState::Aborted | PanicState::Unhandled
    ));
    println!("begin {name}");
    for step in &trace {
        for event in &step.lifecycle_events {
            if matches!(event.event.to, Lifecycle::Executing | Lifecycle::Completed) {
                assert_eq!(event.event.reason, Some(CleanupReason::Unwind));
            }
            println!(
                "{:?} {} {}",
                event.event.to, event.frame, event.registration
            );
        }
    }
    if terminal == PanicState::Aborted {
        let frames = &trace[trace.len() - 2].frame_ids;
        for frame in frames.iter().rev() {
            println!("atAbort {frame}");
        }
    }
    println!("output {bytes:?}");
    println!("{terminal:?} {} {} {}", error.code, error.start, error.end);
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert!(!args.is_empty() && args.len() % 2 == 0);
    with_read_root(Path::new("."), || {
        for pair in args.chunks_exact(2) {
            check(&pair[0], &pair[1]);
        }
    })
    .unwrap();
}
