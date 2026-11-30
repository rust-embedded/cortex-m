extern crate compiletest_rs as compiletest;

use std::collections::BTreeSet;
use std::env;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Returns the directories that hold the artifacts cargo builds for this test.
///
/// Cargo decides where it puts build artifacts and has changed that layout before (and will
/// again), so ask cargo for the paths of the artifacts it builds instead of assuming
/// `target/debug/deps`.
fn artifact_dirs() -> BTreeSet<PathBuf> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .args([
            "test",
            "--no-run",
            "--test",
            "compiletest",
            "--features",
            "device",
            "--message-format=json",
        ])
        .stderr(Stdio::null())
        .output()
        .expect("failed to run cargo to find the build artifacts");
    assert!(
        output.status.success(),
        "cargo failed to build the test artifacts"
    );

    let mut dirs = BTreeSet::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if !line.contains("\"reason\":\"compiler-artifact\"") {
            continue;
        }
        let Some(start) = line.find("\"filenames\":[") else {
            continue;
        };
        let rest = &line[start + "\"filenames\":[".len()..];
        let list = &rest[..rest.find(']').unwrap_or(rest.len())];
        for name in list.split(',') {
            let name = name.trim().trim_matches('"').replace("\\\\", "\\");
            let path = PathBuf::from(name);
            let is_lib = matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("rlib" | "so" | "dylib" | "dll")
            );
            if is_lib {
                if let Some(dir) = path.parent() {
                    dirs.insert(dir.to_path_buf());
                }
            }
        }
    }
    dirs
}

fn run_mode(mode: &'static str) {
    let mut flags = String::from(
        "-L ../target/debug -L ../target/debug/deps -C panic=abort --cfg feature=\"device\"",
    );
    for dir in artifact_dirs() {
        flags.push_str(&format!(" -L {}", dir.display()));
    }

    let config = compiletest::Config {
        mode: mode.parse().expect("Invalid mode"),
        src_base: PathBuf::from(format!("tests/{}", mode)),
        target_rustcflags: Some(flags),
        ..Default::default()
    };
    config.clean_rmeta(); // If your tests import the parent crate, this helps with E0464

    compiletest::run_tests(&config);
}

#[test]
fn compile_test() {
    run_mode("compile-fail");
}
