use aiplus::{mir::{self, Inst}, resource, runtime};
use std::path::Path;

fn check(source: &str, root: &Path, expected_payload: &str) {
    let mut program = mir::lower(source.as_bytes()).unwrap();
    let mut interpreter = Vec::new();
    let mut original_mir = Vec::new();
    resource::with_read_root(root, || {
        runtime::run(source.as_bytes(), &mut interpreter).unwrap();
        mir::run(&program, &mut original_mir).unwrap();
    }).unwrap();
    assert_eq!(interpreter, b"done\n");
    assert_eq!(original_mir, interpreter);

    let sites: Vec<_> = program.blocks.iter().enumerate().flat_map(|(block, body)| {
        body.instructions.iter().enumerate().filter_map(move |(index, inst)| match inst {
            Inst::ResultValue(slot, _, false) => Some((block, index, *slot)),
            _ => None,
        })
    }).collect();
    // Instrument all statically present Err edges. Only the selected failing edge may print.
    assert!(!sites.is_empty());
    for (block, index, slot) in sites.into_iter().rev() {
        program.blocks[block].instructions.insert(index + 1, Inst::Print(slot));
    }
    mir::verify(&program).unwrap();

    let mut observed = Vec::new();
    resource::with_read_root(root, || mir::run(&program, &mut observed).unwrap()).unwrap();
    assert_eq!(observed, format!("{expected_payload}\ndone\n").as_bytes());
    println!("unmodified interpreter and MIR: {interpreter:?}");
    println!("verified instrumented MIR: {:?}", String::from_utf8(observed).unwrap());
}

fn main() {
    let root = std::env::args_os().nth(1).expect("fixture directory");
    let root = Path::new(&root);
    check(
        r#"fn work()->Result[Int,String]{
let h=file_open("data.txt")?
file_close(h)
let value=file_read(h)?
print(value)
return Ok(1)
}
fn main(){work();print("done")}"#,
        root,
        "resource closed",
    );
    check(
        r#"fn source()->Result[Int,String]{return Err("exact failure")}
fn work()->Result[Int,String]{let value=source()?;print(value);return Ok(value)}
fn main(){work();print("done")}"#,
        root,
        "exact failure",
    );
}
