use aiplus::{independent_liveness, mir, semantic::Type};

fn chain(block_count: usize, slot_count: usize) -> mir::Mir {
    let blocks = (0..block_count)
        .map(|index| mir::Block {
            instructions: Vec::new(),
            term: Some(if index + 1 == block_count {
                mir::Term::Return
            } else {
                mir::Term::Jump(index + 1)
            }),
        })
        .collect();
    mir::Mir {
        slots: vec![Type::Int; slot_count],
        blocks,
    }
}

fn main() {
    let blocks = 513;
    let cap = 2_097_152;
    let within = cap / blocks;
    let above = within + 1;
    mir::verify(&chain(blocks, within)).expect("valid chain below matrix cap");
    let rejected = mir::verify(&chain(blocks, above)).expect_err("matrix cap must apply");
    assert_eq!(rejected.code, "SRA001");
    assert_eq!(rejected.message, "initialization matrix limit exceeded");
    println!(
        "mir::verify blocks={blocks} slots={within} cells={} PASS; slots={above} cells={} {} {}",
        blocks * within, blocks * above, rejected.code, rejected.message
    );

    let program = mir::lower(b"fn main(){var x=0;while x<3{x=x+1};print(x)}").unwrap();
    mir::verify(&program).unwrap();
    let mut generous = 100_000;
    independent_liveness::solve(&program, &mut generous).expect("generous positive control");
    let used = 100_000 - generous;
    assert!(used > 1);
    let mut exact = used;
    independent_liveness::solve(&program, &mut exact).expect("exact measured work");
    assert_eq!(exact, 0);
    let mut insufficient = used - 1;
    let failure = match independent_liveness::solve(&program, &mut insufficient) {
        Ok(_) => panic!("one fewer unit must be rejected"),
        Err(failure) => failure,
    };
    assert_eq!(failure.code, "SRA001");
    assert_eq!(failure.message, "independent liveness budget exceeded");
    println!("independent_liveness exact={used} PASS; insufficient={} {} {}", used - 1, failure.code, failure.message);
}
