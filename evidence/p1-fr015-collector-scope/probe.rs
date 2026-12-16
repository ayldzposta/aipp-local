use aiplus::heap::{Handle, Heap};

fn cycle(heap: &mut Heap) -> (Handle, Handle) {
    let first = heap.alloc(vec![]).unwrap();
    let second = heap.alloc(vec![first]).unwrap();
    heap.set_edges(first, vec![second]).unwrap();
    (first, second)
}

fn main() {
    let mut heap = Heap::new(8);
    let (kept_first, kept_second) = cycle(&mut heap);
    let (dead_first, dead_second) = cycle(&mut heap);
    let root = heap.alloc(vec![kept_second]).unwrap();
    assert_eq!(heap.live(), 5);

    assert_eq!(heap.collect(&[root]), Ok(2));
    assert_eq!(heap.live(), 3);
    assert!([root, kept_first, kept_second].into_iter().all(|id| heap.contains(id)));
    assert!([dead_first, dead_second].into_iter().all(|id| !heap.contains(id)));
    println!("mixed_graph: reclaimed=2 rooted_cycle_and_bridge_live=3");

    heap.set_edges(root, vec![]).unwrap();
    assert_eq!(heap.collect(&[root]), Ok(2));
    assert_eq!(heap.live(), 1);
    assert!(heap.contains(root));
    assert!([kept_first, kept_second].into_iter().all(|id| !heap.contains(id)));
    println!("bridge_removed: reclaimed=2 live_root=1");

    assert_eq!(heap.collect(&[]), Ok(1));
    assert!(!heap.contains(root));
    assert_eq!((heap.live(), heap.bytes()), (0, 0));
    println!("empty_roots: reclaimed=1 live=0 bytes=0");
}
