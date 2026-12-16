use aiplus::{
    exceptional_machine::PanicState, independent_exceptional, mir, semantic_correspondence,
};

fn main() {
    let arms = [("true", "11\n9\n"), ("false", "22\n9\n")];
    for (predicate, expected) in arms {
        let source = format!(
            "fn add(x:Int)->Int{{return x+1}}\n\
             fn choose(take_left:Bool)->Int{{if take_left{{return add(10)}}else{{return add(21)}}}}\n\
             fn emit(){{print(9)}}\n\
             fn main(){{print(choose({predicate}));emit()}}\n"
        );
        let program = mir::lower(source.as_bytes()).unwrap();
        let mut output = Vec::new();
        let mut trace = Vec::new();
        mir::run_exceptional_trace(&program, &mut output, &mut trace).unwrap();
        assert_eq!(output, expected.as_bytes());
        let independent = independent_exceptional::audit(&program, &trace, &output, 200_000).unwrap();
        assert_eq!(independent.output, expected);
        assert_eq!(independent.terminal, PanicState::Finished);
        assert_eq!(independent.steps.len() + 1, trace.len());
        let report = semantic_correspondence::audit(&program, &trace, &output, 200_000).unwrap();
        assert_eq!(report.terminal, PanicState::Finished);
        let remaining = semantic_correspondence::tac_check(&program, &trace, &output, 200_000).unwrap();
        let other_output = if predicate == "true" { arms[1].1 } else { arms[0].1 };
        assert!(independent_exceptional::audit(&program, &trace, other_output.as_bytes(), 200_000).is_err());
        let transfers = trace.iter().filter(|step| step.return_transfer.is_some()).count();
        assert_eq!(transfers, 2);
        println!(
            "predicate={predicate} output={expected:?} projected_steps={} authenticated_returns={} \
             swapped_output_rejected=true tac_remaining_budget={remaining}",
            independent.steps.len(),
            transfers,
        );
    }
}
