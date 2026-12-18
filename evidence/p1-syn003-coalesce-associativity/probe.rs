use aiplus::{mir, parser, runtime, semantic};

fn first_coalesce(node: &parser::Node) -> Option<&parser::Node> {
    if node.kind == "binary" && node.children[1].text == "??" {
        return Some(node);
    }
    node.children.iter().find_map(first_coalesce)
}

fn main() {
    let choices = [
        ("Some(8)", "Some(7)", "1\n8\n", (145, 153)),
        ("none", "Some(7)", "1\n2\n7\n", (142, 150)),
        ("none", "none", "1\n2\n3\n4\n", (139, 147)),
    ];
    for (first, second, expected, span) in choices {
        let source = format!(
            "fn first()->Int?{{print(1);return {first}}}\n\
             fn second()->Int?{{print(2);return {second}}}\n\
             fn last()->Int{{print(3);return 4}}\n\
             fn main(){{print(first()??second()??last())}}\n"
        );
        let bytes = source.as_bytes();
        let ast = parser::parse(bytes).unwrap();
        let outer = first_coalesce(&ast).unwrap();
        let right = &outer.children[2];
        assert_eq!(right.kind, "binary");
        assert_eq!(right.children[1].text, "??");
        assert_eq!(&source[outer.children[0].start..outer.children[0].end], "first()");
        assert_eq!(&source[right.start..right.end], "second()??last()");

        let mut interpreted = Vec::new();
        runtime::run(bytes, &mut interpreted).unwrap();
        let lowered = mir::lower(bytes).unwrap();
        let mut verified = Vec::new();
        mir::PreparedMir::new(&lowered).unwrap().run_general(&mut verified).unwrap();
        assert_eq!(interpreted, expected.as_bytes());
        assert_eq!(verified, interpreted);
        println!("first={first} second={second} ast=right-grouped output={expected:?}");

        let left = source.replace("first()??second()??last()", "(first()??second())??last()");
        parser::parse(left.as_bytes()).unwrap();
        let diagnostic = semantic::check(left.as_bytes()).unwrap_err();
        assert_eq!(diagnostic.code, "SEM003");
        assert_eq!((diagnostic.start, diagnostic.end), span);
        println!("left-grouped control: syntax=accepted semantic={} span={}..{}", diagnostic.code, diagnostic.start, diagnostic.end);
    }
}
