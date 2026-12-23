use std::{fs, process::Command};
#[test]
fn weighted_worker_end_to_end() {
    let root = std::env::temp_dir().join(format!("aleapix-p4-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for i in 0..4 {
        fs::write(root.join(format!("test-{i}.rgb")), vec![i % 3; 64 * 64 * 3]).unwrap();
    }
    let output = root.join("result");
    let status = Command::new(env!("CARGO_BIN_EXE_aleapix-experiments"))
        .arg("phase4")
        .arg(&root)
        .args(["test", "4", "64"])
        .arg(&output)
        .args(["41", "0,1,0,9/10"])
        .status()
        .unwrap();
    assert!(status.success());
    let rows = fs::read_to_string(output.join("choices")).unwrap();
    let id = |prefix: &str| {
        rows.lines()
            .find(|s| s.starts_with(prefix))
            .unwrap()
            .split(',')
            .nth(3)
            .unwrap()
    };
    assert_eq!(id("fixed,storage,0,"), id("custom,lambda,0,"));
    assert_eq!(id("fixed,uniform,5,"), id("uniform,aware,5,"));
    assert!(rows.contains("custom,exhaustive,5,"));
    fs::remove_dir_all(root).unwrap();
}
