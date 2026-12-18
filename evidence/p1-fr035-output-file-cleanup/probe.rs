use aiplus::{mir, resource, runtime, Diagnostic};
use std::io::{self, Write};
use std::path::Path;

const SOURCE: &[u8] = br#"
fn work()->Result[Bool,String]{
    let file=file_open("data.txt")?;
    defer{print("before");file_close(file);print("after")};
    print("body");
    return Ok(true)
}
fn main(){work();print("done")}
"#;

fn fixture_descriptors(fixture: &Path) -> usize {
    std::fs::read_dir("/proc/self/fd").unwrap().filter_map(Result::ok)
        .filter_map(|entry| std::fs::read_link(entry.path()).ok())
        .filter(|target| target == fixture).count()
}

struct Sink<'a> {
    fixture: &'a Path,
    fail_first: bool,
    bytes: Vec<u8>,
    descriptor_counts: Vec<usize>,
}

impl Write for Sink<'_> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        if data.is_empty() {
            return Ok(0);
        }
        let count = fixture_descriptors(self.fixture);
        assert_eq!(resource::FileHandle::open_count(), count);
        if std::mem::take(&mut self.fail_first) {
            assert_eq!(count, 1);
            assert!(data.starts_with(b"body"));
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.bytes.extend_from_slice(data);
        self.descriptor_counts.extend(std::iter::repeat(count).take(data.len()));
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn observe(
    mode: &str, fixture: &Path, fail_first: bool, expected: &[(&str, usize)],
    execute: impl FnOnce(&mut Sink<'_>) -> Result<(), Diagnostic>,
) {
    assert_eq!(fixture_descriptors(fixture), 0);
    let mut sink = Sink { fixture, fail_first, bytes: Vec::new(), descriptor_counts: Vec::new() };
    let error = resource::with_read_limits(fixture.parent().unwrap(), 1, 64, || execute(&mut sink))
        .unwrap().err();
    assert!(!sink.fail_first);
    assert_eq!(error.as_ref().map(|error| error.code), fail_first.then_some("RUN005"));
    let expected_output = expected.iter().map(|(text, _)| *text).collect::<String>();
    let expected_counts: Vec<_> = expected.iter().flat_map(|(text, count)| {
        std::iter::repeat(*count).take(text.len())
    }).collect();
    assert_eq!(sink.bytes, expected_output.as_bytes());
    assert_eq!(sink.descriptor_counts, expected_counts);
    assert_eq!(fixture_descriptors(fixture), 0);
    assert_eq!(resource::FileHandle::open_count(), 0);
    println!("mode={mode} fail_first={fail_first} output={expected_output:?} descriptor_counts={expected:?} error={error:?} descriptors_after=0");
}

fn main() {
    let fixture = std::env::args_os().nth(1).unwrap();
    let fixture = Path::new(&fixture).canonicalize().unwrap();
    let program = mir::lower(SOURCE).unwrap();
    let prepared = mir::PreparedMir::new(&program).unwrap();
    let normal = [("body\n", 1), ("before\n", 1), ("after\n", 0), ("done\n", 0)];
    observe("interpreter", &fixture, false, &normal, |sink| runtime::run(SOURCE, sink));
    observe("mir", &fixture, false, &normal, |sink| prepared.run_general(sink));
    observe("interpreter", &fixture, true, &normal[1..3], |sink| runtime::run(SOURCE, sink));
    observe("mir", &fixture, true, &[], |sink| prepared.run_general(sink));
}
