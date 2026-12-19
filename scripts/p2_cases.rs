mod p2_project;
use aiplus::{mir, runtime};

fn main() {
    for (name, source, expected) in [
        ("add", "fn up(x:Int)->Int{return x+1}\nfn main(){print(up(2))}", "3\n"),
        ("nested", "fn leaf(b:Bool)->Unit{if b{print(4);return};print(3)}\nfn relay(b:Bool)->Unit{leaf(b)}\nfn main(){relay(false);relay(true)}", "3\n4\n"),
    ] {
        let m = mir::lower(source.as_bytes()).unwrap();
        println!("{name} {m:?}");
        println!("projection {}", p2_project::project(&m).unwrap());
        let mut out = Vec::new();
        mir::PreparedMir::new(&m).unwrap().run_general(&mut out).unwrap();
        let mut reference = Vec::new();
        runtime::run(source.as_bytes(), &mut reference).unwrap();
        assert_eq!(out, reference);
        assert_eq!(out, expected.as_bytes());
        println!("output {out:?}");
    }
}
