use aiplus::mir::{self, PreparedMir};
use std::{env, fs};

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let program = mir::lower(&fs::read(&args[0]).unwrap()).unwrap();
    let expected = fs::read(&args[1]).unwrap();
    let prepared = PreparedMir::new(&program).unwrap();
    assert!(prepared.is_scalar());
    let mut automatic = Vec::new();
    prepared.run(&mut automatic).unwrap();
    let mut general = Vec::new();
    prepared.run_general(&mut general).unwrap();
    assert_eq!(automatic, expected);
    assert_eq!(general, expected);
    println!("scalar_dispatch_eligible=true automatic_and_general_stdout_match=true");
}
