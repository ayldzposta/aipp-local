use aiplus::{linking, semantic};
use std::{env, path::Path};

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let root = Path::new(&args[0]);
    let linked = linking::link(root, &root.join("main.aipp")).unwrap();
    let program = semantic::typed_ir(linked.ast).unwrap();
    let mut instances: Vec<_> = program.specializations.iter().map(|body| {
        format!("{} {:?}", body.instance.function, body.instance.args)
    }).collect();
    instances.sort();
    for instance in &instances {
        println!("{instance}");
    }
    assert_eq!(instances, [
        "__aipp_link_0_id [Bool]",
        "__aipp_link_0_id [Int]",
        "__aipp_link_1_id [Int]",
    ]);
}
