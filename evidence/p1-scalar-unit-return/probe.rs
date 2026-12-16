use aiplus::exceptional_machine::{audit_trace, PanicState};
use aiplus::mir::{self, Inst, PreparedMir, Term};
use std::{env, fs};

fn main() {
    let source = fs::read(env::args_os().nth(1).unwrap()).unwrap();
    let program = mir::lower(&source).unwrap();
    let prepared = PreparedMir::new(&program).unwrap();
    let mut automatic = Vec::new();
    let mut general = Vec::new();
    let mut output = Vec::new();
    let mut trace = Vec::new();
    prepared.run(&mut automatic).unwrap();
    prepared.run_general(&mut general).unwrap();
    mir::run_exceptional_trace(&program, &mut output, &mut trace).unwrap();
    for bytes in [automatic, general, output] {
        assert_eq!(bytes, b"11\n33\n22\n33\n44\n");
    }
    audit_trace(&program, &trace, 200_000).unwrap();
    assert!(trace.iter().all(|step| step.return_transfer.is_none()));

    let mut callers = Vec::new();
    let mut calls = 0;
    let mut returns = 0;
    for pair in trace.windows(2) {
        let (step, next) = (&pair[0], &pair[1]);
        let block = &program.blocks[step.block];
        if let Some(Inst::Invoke(destination, target, _, _)) = block.instructions.get(step.instruction) {
            assert_eq!(*destination, None);
            assert_eq!((next.block, next.instruction), (*target, 0));
            assert_eq!(next.depth, step.depth + 1);
            assert!(next.frame_ids.starts_with(&step.frame_ids));
            callers.push((step.block, step.instruction + 1, step.frame_ids.clone()));
            calls += 1;
        } else if step.instruction == block.instructions.len()
            && matches!(block.term, Some(Term::Return))
        {
            if let Some((block, instruction, frames)) = callers.pop() {
                assert_eq!((next.block, next.instruction), (block, instruction));
                assert_eq!(next.frame_ids, frames);
                assert_eq!(next.depth + 1, step.depth);
                returns += 1;
            } else {
                assert_eq!(step.depth, 1);
                assert_eq!(next.terminal, Some(PanicState::Finished));
            }
        }
    }
    assert!(callers.is_empty());
    assert_eq!((calls, returns), (4, 4));
    assert_eq!(trace.last().unwrap().terminal, Some(PanicState::Finished));
    println!("unit_calls={calls} caller_resumptions={returns} value_transfers=0 terminal=Finished");
}
