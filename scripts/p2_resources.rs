//! Observe live handle counts during writes and immediately after exceptional return.
use aiplus::{
    exceptional_machine::PanicState,
    mir,
    resource::{with_read_limits, FileHandle},
    runtime,
};
use std::{
    io::{self, Write},
    path::Path,
};

#[derive(Default)]
struct Sink {
    bytes: Vec<u8>,
    counts: Vec<usize>,
}

impl Write for Sink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        for &b in buf {
            self.bytes.push(b);
            if b == b'\n' {
                self.counts.push(FileHandle::open_count());
            }
        }
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn released() {
    assert_eq!(FileHandle::open_count(), 0);
    assert_eq!(FileHandle::live_shared_states(), 0);
    assert_eq!(FileHandle::live_shared_bytes(), 0);
}

fn main() {
    with_read_limits(Path::new("."), 1, 4096, || {
        for (name, actions, bytes, counts, terminal, site) in [
            ("unhandled", "defer{file_close(h);print(2)}", "1\n2\n", [1,0], PanicState::Unhandled, "1/0"),
            ("abortAfterClose", "defer{file_close(h);print(2);print(2/0)}", "1\n2\n", [1,0], PanicState::Aborted, "2/0"),
            ("abortBeforeClose", "defer{file_close(h)};defer{print(3);print(2/0)}", "1\n3\n", [1,1], PanicState::Aborted, "2/0"),
        ] {
            let src = format!("fn f()->Result[Bool,String]{{let h=file_open(\"Cargo.toml\")?;{actions};print(1);print(1/0);return Ok(true)}}\nfn main(){{f()}}");
            let program = mir::lower(src.as_bytes()).unwrap();
            let prepared = mir::PreparedMir::new(&program).unwrap();
            for _ in 0..64 {
                released();
                let mut a = Sink::default();
                let err = runtime::run(src.as_bytes(), &mut a).unwrap_err();
                released();
                let mut b = Sink::default();
                assert_eq!(prepared.run_general(&mut b).unwrap_err(), err);
                released();
                let mut c = Sink::default();
                let mut trace = Vec::new();
                assert_eq!(mir::run_exceptional_trace(&program,&mut c,&mut trace).unwrap_err(),err);
                released();
                assert_eq!(err.code, "RUN002");
                assert_eq!(&src[err.start..err.end], site);
                assert_eq!(trace.last().unwrap().terminal, Some(terminal));
                for sink in [a,b,c] {
                    assert_eq!(sink.bytes, bytes.as_bytes());
                    assert_eq!(sink.counts, counts);
                }
            }
            println!("{name} {terminal:?} live_at_newline={counts:?} final_open=0 shared=0 bytes=0 iterations=64 paths=3");
        }
    }).unwrap();
}
