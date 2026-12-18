use aiplus::{exceptional_machine::PanicState, mir, runtime};
use std::collections::{BTreeMap, BTreeSet};

fn main() {
    let cases = [
        ("acyclic", "fn up(x:Int)->Int{return x+1}\nfn main(){print(up(2))}", false, false),
        ("loop", "fn main(){var again=true;while again{again=false};print(3)}", true, false),
        ("recursion", "fn down(again:Bool)->Int{if again{return down(false)}else{return 3}}\nfn main(){print(down(true))}", false, true),
    ];

    for (name, source, expected_repeat, expected_nested_entry) in cases {
        let program = mir::lower(source.as_bytes()).unwrap();
        mir::verify(&program).unwrap();
        let mut interpreter = Vec::new();
        runtime::run(source.as_bytes(), &mut interpreter).unwrap();
        let mut general = Vec::new();
        mir::PreparedMir::new(&program).unwrap().run_general(&mut general).unwrap();
        let mut traced = Vec::new();
        let mut trace = Vec::new();
        mir::run_exceptional_trace(&program, &mut traced, &mut trace).unwrap();
        assert_eq!(general, b"3\n");
        assert_eq!(interpreter, general);
        assert_eq!(traced, general);
        assert_eq!(trace.last().unwrap().terminal, Some(PanicState::Finished));

        let mut positions = BTreeSet::new();
        let mut entries = BTreeMap::new();
        let mut repeated_site = None;
        let mut nested_entry = None;
        for step in trace.iter().filter(|step| step.terminal.is_none()) {
            let frame = *step.frame_ids.last().unwrap();
            let position = (frame, step.block, step.instruction);
            if !positions.insert(position) && repeated_site.is_none() {
                repeated_site = Some(position);
            }
            let entry = *entries.entry(frame).or_insert((step.block, step.instruction));
            let ancestors = &step.frame_ids[..step.frame_ids.len() - 1];
            if let Some(parent) = ancestors.iter().find(|id| entries[id] == entry) {
                nested_entry.get_or_insert((*parent, frame, entry));
            }
        }
        assert_eq!(repeated_site.is_some(), expected_repeat);
        assert_eq!(nested_entry.is_some(), expected_nested_entry);
        println!("{name}: verify=OK interpreter=OK general=OK trace=Finished output=\"3\\n\" repeated_site={repeated_site:?} nested_entry={nested_entry:?}");
    }
}
