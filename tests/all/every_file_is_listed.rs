//! A file in `tests/all/` that `main.rs` does not list is never compiled, so
//! its tests would be skipped without a word. This fails and names it.

use std::path::PathBuf;

#[test]
fn no_file_in_tests_all_is_left_out_of_main() {
    let root = std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let dir = PathBuf::from(root).join("tests/all");
    let main = std::fs::read_to_string(dir.join("main.rs")).expect("read main.rs");

    // Take `/* .. */` out first, then each line's `//` tail.
    let mut code = String::new();
    let mut rest = main.as_str();
    while let Some((before, after)) = rest.split_once("/*") {
        code.push_str(before);
        rest = after.split_once("*/").map_or("", |(_, tail)| tail);
    }
    code.push_str(rest);
    let listed: Vec<&str> = code
        .lines()
        .map(|line| line.split("//").next().unwrap_or("").trim())
        .collect();

    let mut found = 0;
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("read tests/all") {
        let path = entry.expect("entry of tests/all").path();
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let name = if path.is_dir() && path.join("mod.rs").is_file() {
            file.as_str()
        } else if let Some(stem) = file.strip_suffix(".rs") {
            stem
        } else {
            continue;
        };
        if name == "main" {
            continue;
        }
        found += 1;
        let line = format!("mod {name};");
        if !listed.contains(&line.as_str()) {
            missing.push(file.clone());
        }
    }
    missing.sort();

    assert!(
        found >= 100,
        "only {found} test files found in {}: wrong folder?",
        dir.display()
    );
    assert!(
        missing.is_empty(),
        "in tests/all/ but with no `mod` line in tests/all/main.rs, so never run: {missing:?}"
    );
}
