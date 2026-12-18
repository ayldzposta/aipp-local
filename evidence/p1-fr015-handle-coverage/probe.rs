use aiplus::{heap::{Heap, HeapError}, mir, runtime};

fn main() {
    let source = b"fn main(){var x=[41];let keep=x;let nested=[keep];x=[42];print(nested[0][0]);print(x[0])}";
    let mut interpreted = Vec::new();
    runtime::run(source, &mut interpreted).unwrap();
    let program = mir::lower(source).unwrap();
    let mut verified = Vec::new();
    mir::PreparedMir::new(&program).unwrap().run_general(&mut verified).unwrap();
    assert_eq!(interpreted, b"41\n42\n");
    assert_eq!(verified, interpreted);
    println!("valid-source old-alias=41 current-binding=42 output_matches=true");

    let mut heap = Heap::new(2);
    let removed = heap.alloc(vec![]).unwrap();
    assert_eq!(heap.collect(&[]), Ok(1));
    assert!(!heap.contains(removed));
    let live = heap.alloc(vec![]).unwrap();
    assert_ne!(live, removed);
    let parent = heap.alloc(vec![live]).unwrap();
    let charged = heap.bytes();
    assert_eq!(heap.set_edges(parent, vec![removed]), Err(HeapError::InvalidHandle));
    assert_eq!(heap.bytes(), charged);
    assert_eq!(heap.collect(&[parent]), Ok(0));
    assert!(heap.contains(parent) && heap.contains(live));
    assert!(!heap.contains(removed));
    println!("host-boundary removed={removed:?} replacement={live:?} parent={parent:?} prior_edge_preserved=true");
}
