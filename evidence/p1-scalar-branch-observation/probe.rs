use aiplus::exceptional_machine::{audit_trace, PanicState};
use aiplus::mir::{self, Inst, PreparedMir, Term, Value};
use std::env;
use std::fs;

fn main() {
    let args: Vec<_> = env::args().collect();
    let take_left: bool = args[2].parse().unwrap();
    let expected_value = if take_left { 11 } else { 22 };
    let expected_output = format!("{expected_value}\n");
    let program = mir::lower(&fs::read(&args[1]).unwrap()).unwrap();
    let prepared = PreparedMir::new(&program).unwrap();
    prepared.prepare_metadata();
    let mut general = Vec::new();
    prepared.run_general(&mut general).unwrap();
    assert_eq!(general, expected_output.as_bytes());

    let mut output = Vec::new();
    let mut trace = Vec::new();
    mir::run_exceptional_trace(&program, &mut output, &mut trace).unwrap();
    assert_eq!(output, general);
    assert_eq!(trace.last().unwrap().terminal, Some(PanicState::Finished));
    audit_trace(&program, &trace, 200_000).unwrap();

    let mut branches = trace.windows(2).filter_map(|pair| {
        let [step, next] = pair else { unreachable!() };
        let block = &program.blocks[step.block];
        match &block.term {
            Some(Term::Branch(predicate, yes, no))
                if step.instruction == block.instructions.len() =>
            {
                Some((step, next, *predicate, *yes, *no))
            }
            _ => None,
        }
    });
    let (branch, successor, predicate, yes, no) = branches.next().unwrap();
    assert!(branches.next().is_none());
    assert_ne!(yes, no);
    assert_eq!(successor.block, if take_left { yes } else { no });
    assert_eq!(successor.instruction, 0);
    assert_eq!(branch.frame_ids, successor.frame_ids);
    println!(
        "branch sequence={} frame={:?} predicate_slot={} targets=({},{}) observed={}",
        branch.sequence, branch.frame_ids, predicate, yes, no, successor.block
    );

    let mut calls = trace.iter().filter_map(|step| {
        let block = &program.blocks[step.block];
        match block.instructions.get(step.instruction) {
            Some(Inst::Invoke(Some(destination), _, _, _)) if step.terminal.is_none() => {
                Some((step, *destination))
            }
            _ => None,
        }
    });
    let (call, call_destination) = calls.next().unwrap();
    assert!(calls.next().is_none());
    let mut transfers = trace
        .iter()
        .filter_map(|step| step.return_transfer.map(|transfer| (step, transfer)));
    let (ret, (from, to, destination, before, after)) = transfers.next().unwrap();
    assert!(transfers.next().is_none());
    assert_eq!(destination, call_destination);
    assert_eq!(call.frame_ids.last(), Some(&to));
    assert_eq!(ret.frame_ids.last(), Some(&from));
    assert_eq!(branch.frame_ids.last(), Some(&from));
    assert_eq!(trace[ret.sequence + 1].frame_ids, call.frame_ids);
    assert_eq!(before, None);
    assert_eq!(after, Value::Int(expected_value));
    println!(
        "return sequence={} from={} to={} slot={} before={:?} after={:?} trace_rows={} terminal=Finished",
        ret.sequence, from, to, destination, before, after, trace.len()
    );
}
