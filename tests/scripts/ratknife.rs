use std::process::Command;

use crate::helpers::{stderr, stdout};

#[test]
fn the_ratknife_example_prints_the_pinned_version() {
    let output = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["run", "--quiet", "--example", "ratknife", "--", "--version"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "ratknife 0.0.2\n");
}
