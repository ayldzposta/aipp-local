mod p2_project;
use aiplus::{mir, runtime};

fn main() {
    for (name, source, expected) in [
        ("add", "fn up(x:Int)->Int{return x+1}\nfn main(){print(up(2))}", "3\n"),
        ("nested", "fn leaf(b:Bool)->Unit{if b{print(4);return};print(3)}\nfn relay(b:Bool)->Unit{leaf(b)}\nfn main(){relay(false);relay(true)}", "3\n4\n"),
    ] {
        execute(name, source, expected);
    }
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert_eq!(args.len() % 3, 0);
    for case in args.chunks_exact(3) {
        execute(&case[0], &case[1], &case[2]);
    }
}

fn execute(name: &str, source: &str, expected: &str) {
    let m = mir::lower(source.as_bytes()).unwrap();
    println!("{name} {m:?}");
    println!("projection {}", p2_project::project(&m, false).unwrap());
    let mut out = Vec::new();
    #[cfg(observe_frames)]
    eprintln!("begin {name}");
    mir::PreparedMir::new(&m)
        .unwrap()
        .run_general(&mut out)
        .unwrap();
    #[cfg(observe_frames)]
    eprintln!("end {name}");
    let mut reference = Vec::new();
    runtime::run(source.as_bytes(), &mut reference).unwrap();
    assert_eq!(out, reference);
    assert_eq!(out, expected.as_bytes());
    println!("output {out:?}");
}
