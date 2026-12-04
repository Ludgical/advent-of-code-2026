use std::fmt::Display;
use std::time::Instant;

/// Read the text in the file at the given path
#[macro_export]
macro_rules! input {
    ($name:expr) => {{
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(file!()).parent().unwrap().join($name);
        let input: String = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()));
        let input = input.strip_prefix('\u{FEFF}').unwrap_or(&*input);
        let input = input.trim_end();
        input.replace("\r\n", "\n")
    }};
}

/// Time the code in the closure `f` and return the return value of `f`,
/// print the label and the time it took to execute `f`
pub fn time<T>(label: &str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = f();
    let elapsed = start.elapsed();
    println!("{label}: {elapsed:.0?}");
    result
}

/// Time part 1 or 2, print "Part 1" or "Part 2", the result and
/// the time it took to execute the part
pub fn time_part<T: Display>(part: u8, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let result = f();
    let elapsed = start.elapsed();
    println!("Part {part}: {result} ({elapsed:.0?})");
}
