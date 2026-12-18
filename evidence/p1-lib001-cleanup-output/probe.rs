use aiplus::{cleanup_audit::Lifecycle, mir, runtime, Diagnostic};
use std::io::{self, Write};

const SOURCE: &str = "fn f(){defer{print(\"inner\")};print(\"body\");print(\"later\")}\n\
                     fn main(){defer{print(\"outer\")};f()}\n";

struct OneShotSink {
    remaining: Option<usize>,
    bytes: Vec<u8>,
    failures: usize,
}

impl OneShotSink {
    fn new(remaining: Option<usize>) -> Self {
        Self { remaining, bytes: Vec::new(), failures: 0 }
    }
}

impl Write for OneShotSink {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if data.is_empty() {
            return Ok(0);
        }
        let count = match self.remaining {
            Some(0) => {
                self.remaining = None;
                self.failures += 1;
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            Some(remaining) => {
                let count = remaining.min(data.len());
                self.remaining = Some(remaining - count);
                count
            }
            None => data.len(),
        };
        self.bytes.extend_from_slice(&data[..count]);
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn main() {
    let program = mir::lower(SOURCE.as_bytes()).unwrap();
    let prepared = mir::PreparedMir::new(&program).unwrap();
    let call = "print(\"body\")";
    let start = SOURCE.find(call).unwrap();
    for limit in [None, Some(0), Some(2), Some(4)] {
        let mut interpreter = OneShotSink::new(limit);
        let interpreter_error = runtime::run(SOURCE.as_bytes(), &mut interpreter).err();
        let mut general = OneShotSink::new(limit);
        let general_error = prepared.run_general(&mut general).err();
        let mut traced = OneShotSink::new(limit);
        let mut trace = Vec::new();
        let trace_error = mir::run_exceptional_trace(&program, &mut traced, &mut trace).err();
        assert_eq!(traced.bytes, general.bytes);
        assert_eq!(trace_error, general_error);

        if let Some(limit) = limit {
            let prefix = &b"body"[..limit];
            assert_eq!(interpreter.bytes, [prefix, b"inner\nouter\n"].concat());
            assert_eq!(general.bytes, prefix);
            assert_eq!(interpreter.failures, 1);
            assert_eq!(general.failures, 1);
            assert_eq!(interpreter_error, Some(Diagnostic {
                code: "RUN005", start, end: start + call.len(), message: "output failed",
            }));
            assert_eq!(general_error, Some(Diagnostic {
                code: "RUN005", start: 0, end: 0, message: "output failure",
            }));
            assert_eq!(trace.last().unwrap().resource_failure, Some("RUN005"));
            let events: Vec<_> = trace.iter().flat_map(|step| &step.lifecycle_events).collect();
            assert_eq!(events.iter().filter(|event| event.event.to == Lifecycle::Aborted).count(), 2);
            assert!(events.iter().all(|event| event.event.to != Lifecycle::Executing));
        } else {
            assert_eq!(interpreter.bytes, b"body\nlater\ninner\nouter\n");
            assert_eq!(general.bytes, interpreter.bytes);
            assert_eq!(interpreter_error, None);
            assert_eq!(general_error, None);
        }
        println!("accepted_prefix={limit:?} interpreter={:?} error={interpreter_error:?} mir={:?} error={general_error:?}",
                 String::from_utf8(interpreter.bytes).unwrap(), String::from_utf8(general.bytes).unwrap());
    }
}
