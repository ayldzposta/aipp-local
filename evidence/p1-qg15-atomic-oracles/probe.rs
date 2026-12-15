use aiplus::heap::{Handle, Heap};
use aiplus::parser::{parse, Node};

fn without_spans(mut node: Node) -> Node {
    node.start = 0;
    node.end = 0;
    node.children = node.children.into_iter().map(without_spans).collect();
    node
}

fn syntax_oracles() {
    let lf = "fn main(){\nprint(3)\n}\n";
    let crlf = lf.replace('\n', "\r\n");
    let lf_ast = parse(lf.as_bytes()).unwrap();
    let crlf_ast = parse(crlf.as_bytes()).unwrap();
    assert_ne!(lf_ast.end, crlf_ast.end);
    assert_eq!(without_spans(lf_ast), without_spans(crlf_ast));
    println!("FR-001-A: identical syntax tree after removing source byte spans");

    let error = parse(b"fn main(){\nprint(3)\n").unwrap_err();
    assert_eq!(error.code, "PAR001");
    assert_eq!((error.start, error.end), (20, 20));
    println!("FR-001-B: missing delimiter rejected at EOF with PAR001");
}

fn cycle() -> (Heap, Handle, Handle) {
    let mut heap = Heap::new(8);
    let first = heap.alloc(vec![]).unwrap();
    let second = heap.alloc(vec![first]).unwrap();
    heap.set_edges(first, vec![second]).unwrap();
    (heap, first, second)
}

fn heap_oracles() {
    let (mut rooted, first, second) = cycle();
    assert_eq!(rooted.collect(&[first]), Ok(0));
    assert!(rooted.contains(first));
    assert!(rooted.contains(second));
    println!("FR-015-A retention: both cycle handles remain with one explicit root");

    let (mut unrooted, first, second) = cycle();
    assert_eq!(unrooted.collect(&[]), Ok(2));
    assert!(!unrooted.contains(first));
    assert!(!unrooted.contains(second));
    println!("FR-015-A reclaim: both cycle handles are absent with no roots");
}

fn main() {
    syntax_oracles();
    heap_oracles();
}
