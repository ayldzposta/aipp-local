use aiplus::resource::{with_read_limits, FileHandle};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

fn descriptors_for(path: &Path) -> usize {
    fs::read_dir("/proc/self/fd")
        .unwrap()
        .filter_map(|entry| fs::read_link(entry.unwrap().path()).ok())
        .filter(|target| target == path)
        .count()
}

fn main() {
    let root = std::env::args_os().nth(1).expect("fixture root");
    let root = Path::new(&root);
    let name = Path::new("payload.txt");
    let payload = root.join(name).canonicalize().unwrap();
    assert_eq!(descriptors_for(&payload), 0);
    println!("echo1: no fixture descriptor before open");

    with_read_limits(root, 1, 64, || {
        let handle = FileHandle::open_language(name).unwrap();
        assert_eq!(descriptors_for(&payload), 1);
        assert_eq!(FileHandle::open_count(), 1);
        println!("echo2: open creates one fixture descriptor");

        let alias = handle.clone();
        assert!(handle.aliases(&alias));
        assert_eq!(descriptors_for(&payload), 1);
        println!("echo3: alias shares the state without another descriptor");

        assert_eq!(alias.read_text().unwrap(), "resource fixture");
        println!("echo4: live read returns the fixture contents");

        let error = FileHandle::open_language(name).unwrap_err();
        assert_eq!((error.kind(), error.to_string()), (ErrorKind::Other, "open file quota".into()));
        println!("echo5: second open refuses the one-file quota");

        alias.close();
        assert!(handle.is_closed());
        assert_eq!(descriptors_for(&payload), 0);
        assert_eq!(FileHandle::open_count(), 0);
        println!("echo6: closing the alias releases the kernel descriptor");

        let error = handle.read_text().unwrap_err();
        assert_eq!((error.kind(), error.to_string()), (ErrorKind::BrokenPipe, "resource closed".into()));
        println!("echo7: text read on closed handle returns BrokenPipe");

        let error = handle.read(&mut [0; 1]).unwrap_err();
        assert_eq!((error.kind(), error.to_string()), (ErrorKind::BrokenPipe, "resource closed".into()));
        println!("echo8: byte read on closed handle returns BrokenPipe");

        handle.close();
        assert_eq!(FileHandle::open_count(), 0);
        assert_eq!(descriptors_for(&payload), 0);
        println!("echo9: repeated close leaves descriptor and quota counts at zero");

        let reopened = FileHandle::open_language(name).unwrap();
        assert!(!handle.aliases(&reopened));
        assert_eq!(reopened.read_text().unwrap(), "resource fixture");
        assert_eq!(descriptors_for(&payload), 1);
        drop(reopened);
        assert_eq!(descriptors_for(&payload), 0);
        assert_eq!(FileHandle::open_count(), 0);
        println!("echo10: fresh open reuses quota and releases on drop");
    })
    .unwrap();
}
