use std::fs;
use std::path::Path;

pub fn read_input(day: u8) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day_{day:02}.txt"));

    fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("missing input: {} ({error})", path.display()))
}
