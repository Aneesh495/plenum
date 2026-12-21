use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn parse_dm_rejects_an_empty_project_and_accepts_a_source() {
    let path: PathBuf = std::env::temp_dir().join(format!("plenum-empty-dme-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    fs::write(path.join("plenum.dme"), "// No source files in this project\n").unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_plenum"))
            .current_dir(&path)
            .arg("--parse-dm")
            .output()
            .unwrap()
    };
    let empty = run();
    fs::write(path.join("plenum.dme"), "#include \"core.dm\"\n").unwrap();
    fs::write(path.join("core.dm"), "/datum/sensor\n").unwrap();
    let valid = run();
    fs::remove_dir_all(path).unwrap();

    assert_eq!(empty.status.code(), Some(1), "{:?}", empty);
    assert!(String::from_utf8_lossy(&empty.stderr).contains("no DM source includes"));
    assert!(valid.status.success(), "{:?}", valid);
    assert!(String::from_utf8_lossy(&valid.stdout).contains("validated 1 .dm files"));
}

#[test]
fn parse_dm_rejects_ignored_arguments() {
    let output = Command::new(env!("CARGO_BIN_EXE_plenum"))
        .args(["--parse-dm", "--unknown-option"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("--parse-dm takes no arguments"));
}
