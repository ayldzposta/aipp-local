use aiplus::{mir, runtime, Diagnostic};
use std::io::{self, Write};

const SOURCE: &str = "fn main(){print(\"é\");print(\"tail\")}\n";
const EXPECTED: &[u8] = "é\ntail\n".as_bytes();

struct BoundedSink {
    bytes: Vec<u8>,
    limit: usize,
    chunk: usize,
}

impl Write for BoundedSink {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let remaining = self.limit - self.bytes.len();
        if remaining == 0 && !data.is_empty() {
            return Err(io::Error::from(io::ErrorKind::BrokenPipe));
        }
        let size = remaining.min(self.chunk).min(data.len());
        self.bytes.extend_from_slice(&data[..size]);
        Ok(size)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn check(
    name: &str,
    limit: usize,
    expected_error: Option<Diagnostic>,
    run: impl FnOnce(&mut BoundedSink) -> Result<(), Diagnostic>,
) {
    let mut sink = BoundedSink { bytes: Vec::new(), limit, chunk: 1 };
    let error = run(&mut sink).err();
    println!("{name} limit={limit} bytes={:?} diagnostic={error:?}", sink.bytes);
    assert_eq!(sink.bytes, EXPECTED[..limit]);
    assert_eq!(error, expected_error);
}

fn main() {
    let mir = mir::lower(SOURCE.as_bytes()).unwrap();
    for limit in [1, 2, 3, 4, EXPECTED.len()] {
        let (start, end) = if limit < 3 { (10, 21) } else { (22, 35) };
        let runtime_error = (limit < EXPECTED.len()).then_some(Diagnostic {
            code: "RUN005", start, end, message: "output failed",
        });
        let mir_error = (limit < EXPECTED.len()).then_some(Diagnostic {
            code: "RUN005", start: 0, end: 0, message: "output failure",
        });
        check("runtime", limit, runtime_error, |sink| runtime::run(SOURCE.as_bytes(), sink));
        check("mir", limit, mir_error, |sink| mir::run(&mir, sink));
    }
}
