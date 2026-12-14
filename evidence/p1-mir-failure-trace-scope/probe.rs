use aiplus::exceptional_machine::{audit_trace, PanicState};
use aiplus::mir::{self, PreparedMir};
use aiplus::Diagnostic;
use std::io::{self, Write};

#[derive(Default)]
struct Sink {
    bytes: Vec<u8>,
    fail_after_line: bool,
}

impl Write for Sink {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.fail_after_line && self.bytes.ends_with(b"\n") {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "test sink closed"));
        }
        self.bytes.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn describe(err: &Diagnostic) -> (&str, usize, usize, &str) {
    (err.code, err.start, err.end, err.message)
}

fn main() {
    let cases = [
        ("division-zero", "fn main(){print(1);print(1/0)}",
         "RUN002", "integer overflow or division by zero", b"1\n".as_slice(), false, 1),
        ("output-failure", "fn main(){print(1);print(2)}",
         "RUN005", "output failure", b"1\n".as_slice(), true, 1),
        ("fuel", "fn main(){print(1);while true{}}",
         "RUN004", "MIR fuel exhausted", b"1\n".as_slice(), false, 1),
        ("call-depth", "fn f(){f()}\nfn main(){print(1);f()}",
         "RUN004", "call depth limit", b"1\n".as_slice(), false, 64),
    ];

    for (name, source, code, message, output, fail_after_line, max_depth) in cases {
        let program = mir::lower(source.as_bytes()).unwrap();
        let prepared = PreparedMir::new(&program).unwrap();
        prepared.prepare_metadata();
        let sink = || Sink { bytes: Vec::new(), fail_after_line };

        let mut automatic_out = sink();
        let automatic = prepared.run(&mut automatic_out).unwrap_err();
        let mut general_out = sink();
        let general = prepared.run_general(&mut general_out).unwrap_err();
        let mut traced_out = sink();
        let mut trace = Vec::new();
        let traced = mir::run_exceptional_trace(&program, &mut traced_out, &mut trace).unwrap_err();

        assert_eq!(describe(&automatic), describe(&general), "{name}");
        assert_eq!(describe(&traced), describe(&general), "{name}");
        assert_eq!((traced.code, traced.message), (code, message), "{name}");
        for actual in [automatic_out.bytes, general_out.bytes, traced_out.bytes] {
            assert_eq!(actual, output, "{name}");
        }
        assert_eq!(trace.iter().map(|step| step.depth).max(), Some(max_depth));
        let last = trace.last().unwrap();
        if code == "RUN002" {
            assert_eq!(last.terminal, Some(PanicState::Unhandled));
            assert_eq!(last.resource_failure, None);
            audit_trace(&program, &trace, 200_000).unwrap();
        } else {
            assert_eq!(last.terminal, None);
            assert_eq!(last.resource_failure, Some(code));
            assert!(audit_trace(&program, &trace, 5_000_000).is_err());
        }
        println!("{name} diagnostic={:?} trace_rows={} max_depth={max_depth} terminal={:?} failure={:?}",
                 describe(&traced), trace.len(), last.terminal, last.resource_failure);
    }
}
