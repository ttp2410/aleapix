use std::{fs, process::Command};
#[test]
fn workflow() {
    let d = tempfile::tempdir().unwrap();
    let input = d.path().join("input ảnh");
    fs::create_dir(&input).unwrap();
    for j in 0..3 {
        image::RgbImage::from_pixel(8, 8, image::Rgb([j, 2, 3]))
            .save(input.join(format!("ảnh {j}.png")))
            .unwrap()
    }
    let archive = d.path().join("test ảnh.alp");
    let out = d.path().join("output ảnh.png");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_aleapix"))
            .args(args)
            .output()
            .unwrap()
    };
    let a = archive.to_str().unwrap();
    let o = out.to_str().unwrap();
    assert!(
        run(&["pack", input.to_str().unwrap(), "-o", a])
            .status
            .success()
    );
    assert!(
        !run(&["pack", input.to_str().unwrap(), "-o", a])
            .status
            .success()
    );
    fs::remove_dir_all(input).unwrap();
    assert!(run(&["inspect", a, "--json"]).status.success());
    assert!(
        run(&["extract", a, "--index", "2", "-o", o])
            .status
            .success()
    );
    assert_eq!(
        image::open(&out).unwrap().to_rgb8().get_pixel(0, 0).0,
        [2, 2, 3]
    );
    assert!(
        run(&[
            "random",
            a,
            "--seed",
            "42",
            "-o",
            d.path().join("random.png").to_str().unwrap()
        ])
        .status
        .success()
    );
    assert!(
        run(&["unpack", a, "-o", d.path().join("all").to_str().unwrap()])
            .status
            .success()
    );
    assert!(run(&["verify", a]).status.success());
    assert!(
        !run(&["extract", a, "--index", "99", "-o", o])
            .status
            .success()
    );
    let mut b = fs::read(&archive).unwrap();
    *b.last_mut().unwrap() ^= 1;
    fs::write(&archive, b).unwrap();
    assert!(!run(&["verify", a]).status.success());
}
