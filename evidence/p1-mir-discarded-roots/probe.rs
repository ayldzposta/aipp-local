use aiplus::{mir, runtime, safepoint_audit};

fn main() {
    for discarded in ["make()", "let unused=make()", "let unused=[7]"] {
        let source = format!(
            "fn make()->List[Int]{{return [7]}}\nfn main(){{{discarded};\
             let kept=[42];defer{{print(kept[0])}};\
             var i=0;while i<75{{i+=1}};print(i)}}"
        );
        let mut output = Vec::new();
        runtime::run(source.as_bytes(), &mut output).unwrap();
        assert_eq!(output, b"75\n42\n");
        let program = mir::lower(source.as_bytes()).unwrap();
        let mut trace = Vec::new();
        let mut traced = Vec::new();
        mir::run_exceptional_trace(&program, &mut traced, &mut trace).unwrap();
        assert_eq!(traced, output);
        let mut general = Vec::new();
        mir::PreparedMir::new(&program)
            .unwrap()
            .run_general(&mut general)
            .unwrap();
        assert_eq!(general, output);

        let allocations: Vec<_> = trace
            .iter()
            .flat_map(|s| &s.allocations)
            .map(|a| a.handle)
            .collect();
        let [dead, live] = allocations.as_slice() else {
            panic!("expected two lists")
        };
        assert_ne!(dead, live);
        let count = safepoint_audit::audit(&program, &trace, 20_000_000).unwrap();
        assert!(count > 0);
        println!(
            "source={source} discarded={dead:?} kept={live:?} sweeps={count} output={output:?}"
        );
        for event in trace.iter().flat_map(|s| &s.safepoints) {
            println!("roots={:?} survivors={:?}", event.roots, event.survivors);
            assert!(!event.pressure && event.temporary.is_empty());
            assert!(!event.roots.contains(dead));
            assert!(event.roots.contains(live));
            assert_eq!(event.survivors, [*live]);
        }
        let event = trace
            .iter_mut()
            .flat_map(|s| &mut s.safepoints)
            .next()
            .unwrap();
        event.survivors.clear();
        assert!(safepoint_audit::audit(&program, &trace, 20_000_000).is_err());
        println!("missing survivor rejected");
    }
}
