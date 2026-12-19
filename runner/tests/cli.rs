use std::{fs, process::Command};

#[test]
fn fixture_to_replay() {
    let root = std::env::temp_dir().join(format!("observer cli {}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let file = root.join("terrain.json");
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_observer-runner"))
            .arg(&file)
            .output()
            .unwrap()
    };
    let valid = r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#;
    fs::write(&file, valid).unwrap();
    let result = run();
    assert!(result.status.success());
    assert!(String::from_utf8_lossy(&result.stdout).contains("market: 12"));
    fs::write(&file, valid.replace("33", "1")).unwrap();
    let result = run();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("side_samples"));
    fs::remove_dir_all(root).unwrap();
}
