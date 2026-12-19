use aiplus::{mir, runtime};

fn main() {
    for n in (0i64..4198).chain([9999, 10000, i64::MAX - 1, i64::MAX]) {
        let src = format!(
            "fn tap(x:Int)->Int{{print(to_string(x));return x}}\n\
             fn main(){{tap({n})+0}}"
        );
        let mut interpreted = Vec::new();
        runtime::run(src.as_bytes(), &mut interpreted).unwrap();
        let expected = format!("{n}\n");
        assert_eq!(interpreted, expected.as_bytes());
        let program = mir::lower(src.as_bytes()).unwrap();
        assert!(program
            .blocks
            .iter()
            .flat_map(|b| &b.instructions)
            .any(|i| matches!(i, mir::Inst::BinaryAt(_, op, ..) if op == "+")));
        let prepared = mir::PreparedMir::new(&program).unwrap();
        let mut general = Vec::new();
        prepared.run_general(&mut general).unwrap();
        assert_eq!(general, interpreted);
        let mut dispatched = Vec::new();
        prepared.run(&mut dispatched).unwrap();
        assert_eq!(dispatched, interpreted);
        println!(
            "{n}\t{}\t{}",
            std::str::from_utf8(&interpreted).unwrap().trim_end(),
            std::str::from_utf8(&general).unwrap().trim_end()
        );
    }
}
