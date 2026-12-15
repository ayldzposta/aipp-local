use aiplus::{mir, runtime};
use std::io::{self, Write};

#[derive(Default)]
struct FailingWriter {
    attempts: usize,
}

impl Write for FailingWriter {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        self.attempts += 1;
        Err(io::Error::new(io::ErrorKind::BrokenPipe, "candidate sink refusal"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn main() {
    let source = b"fn main(){print(\"hello\")}";
    let mut ast_writer = FailingWriter::default();
    let ast_error = runtime::run(source, &mut ast_writer).unwrap_err();
    assert_eq!(ast_error.code, "RUN005");
    assert_eq!(ast_writer.attempts, 1);

    let ir = mir::lower(source).unwrap();
    let mut mir_writer = FailingWriter::default();
    let mir_error = mir::run(&ir, &mut mir_writer).unwrap_err();
    assert_eq!(mir_error.code, "RUN005");
    assert_eq!(mir_writer.attempts, 1);

    println!("runtime::run {} attempts={}", ast_error.code, ast_writer.attempts);
    println!("mir::run {} attempts={}", mir_error.code, mir_writer.attempts);
}
