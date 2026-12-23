//! Verify that a deployed bundle needs no access to its source or manifest.
use std::{fs, process::Command};

#[test]
fn three_images_standalone() {
    let root = std::env::temp_dir().join(format!("aleapix-standalone-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let bin = env!("CARGO_BIN_EXE_aleapix-experiments");
    for i in 0..3 {
        fs::write(root.join(format!("group-{i}.rgb")), vec![i % 2; 12288]).unwrap();
    }
    let deploy = |weights: &str, name: &str| {
        Command::new(bin)
            .args(["phase42", "deploy"])
            .arg(&root)
            .args(["group", "3", "64", "402", "robust", weights])
            .arg(root.join(name))
            .arg("pack")
            .output()
            .unwrap()
    };
    for bad in ["0,0,0", "1,1", "-1,1,0", "18446744073709551615,1,0"] {
        assert!(!deploy(bad, "rejected").status.success());
    }
    assert!(deploy("0,0,9", "archive").status.success());
    assert_eq!(fs::read_dir(root.join("archive")).unwrap().count(), 1);
    for i in 0..3 {
        fs::remove_file(root.join(format!("group-{i}.rgb"))).unwrap()
    }
    for trial in 0..2 {
        let out = root.join(format!("decoded-{trial}.rgb"));
        let r = Command::new(bin)
            .args(["phase42", "sample"])
            .arg(root.join("archive/bundle"))
            .arg("27")
            .arg(&out)
            .output()
            .unwrap();
        assert!(r.status.success());
        assert_eq!(r.stdout, b"2\n");
        assert_eq!(fs::read(out).unwrap(), vec![0; 12288]);
    }
    fs::remove_dir_all(root).unwrap();
}
