//! Reproducible release smoke test for the installed or Cargo-built CLI.
use std::{fs, path::Path, process::Command};

fn run(binary: &Path, args: &[&str], success: bool) -> String {
    let result = Command::new(binary).args(args).output().unwrap();
    let stdout = String::from_utf8_lossy(&result.stdout);
    let stderr = String::from_utf8_lossy(&result.stderr);
    println!(
        "$ aleapix {}\nexit={}\n{}{}",
        args.join(" "),
        result.status,
        stdout,
        stderr
    );
    assert_eq!(result.status.success(), success);
    stdout.into_owned()
}

#[test]
fn release_smoke() {
    let binary = std::env::var_os("ALEAPIX_SMOKE_BINARY")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_aleapix").into());
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("images ảnh");
    fs::create_dir(&input).unwrap();
    let rgb = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(11, 9, |x, y| {
        image::Rgb([x as u8, y as u8, 37])
    }));
    let rgba = image::DynamicImage::ImageRgba8(image::RgbaImage::from_fn(8, 12, |x, y| {
        image::Rgba([x as u8, y as u8, 199, if x % 2 == 0 { 0 } else { 255 }])
    }));
    let gray = image::DynamicImage::ImageLuma8(image::GrayImage::from_fn(6, 5, |x, y| {
        image::Luma([(x * 11 + y) as u8])
    }));
    let images = [rgb, rgba, gray];
    for (i, image) in images.iter().enumerate() {
        image.save(input.join(format!("{i}.png"))).unwrap();
    }
    let bundle = root.path().join("demo.alp");
    let weights = root.path().join("weights.json");
    fs::write(&weights, "[0,9,0]").unwrap();
    let out = bundle.to_str().unwrap();
    let source = input.to_str().unwrap();
    run(
        &binary,
        &[
            "pack",
            source,
            "--weights",
            weights.to_str().unwrap(),
            "--profile",
            "robust",
            "-o",
            out,
        ],
        true,
    );
    let original = fs::read(&bundle).unwrap();
    run(&binary, &["pack", source, "-o", out], false);
    assert_eq!(fs::read(&bundle).unwrap(), original);
    let report = run(&binary, &["inspect", out, "--json"], true);
    let json: serde_json::Value = serde_json::from_str(&report).unwrap();
    assert_eq!(json["format_version"], "0.1");
    assert_eq!(json["image_count"], 3);
    assert_eq!(json["archive_bytes"], original.len());
    assert_eq!(json["pixel_bytes"], 11 * 9 * 3 + 8 * 12 * 4 + 6 * 5);
    for (i, weight) in [0, 9, 0].into_iter().enumerate() {
        assert_eq!(json["images"][i]["weight"], weight);
    }
    run(&binary, &["inspect", out], true);
    fs::remove_dir_all(&input).unwrap();
    fs::remove_file(&weights).unwrap();
    run(&binary, &["verify", out], true);
    let extracted = root.path().join("image.png");
    let dst = extracted.to_str().unwrap();
    run(&binary, &["extract", out, "--index", "0", "-o", dst], true);
    assert_eq!(image::open(&extracted).unwrap(), images[0]);
    let saved = fs::read(&extracted).unwrap();
    run(&binary, &["extract", out, "--index", "1", "-o", dst], false);
    assert_eq!(fs::read(&extracted).unwrap(), saved);
    run(&binary, &["extract", out, "--index", "3", "-o", dst], false);
    for i in 0..2 {
        let random = root.path().join(format!("random-{i}.png"));
        let selected = run(
            &binary,
            &[
                "random",
                out,
                "--seed",
                "42",
                "-o",
                random.to_str().unwrap(),
            ],
            true,
        );
        assert_eq!(selected.trim(), "1");
        assert_eq!(image::open(random).unwrap(), images[1]);
    }
    let unpack = root.path().join("extracted");
    run(
        &binary,
        &["unpack", out, "-o", unpack.to_str().unwrap()],
        true,
    );
    for (i, expected) in images.iter().enumerate() {
        assert_eq!(
            image::open(unpack.join(format!("{i:06}.png"))).unwrap(),
            *expected
        );
    }
    run(
        &binary,
        &["unpack", out, "-o", unpack.to_str().unwrap()],
        false,
    );
    for (name, bytes) in [
        ("v01", include_bytes!("fixtures/golden.alp").as_slice()),
        ("v02", include_bytes!("fixtures/golden-webp.alp").as_slice()),
    ] {
        let path = root.path().join(format!("{name}.alp"));
        fs::write(&path, bytes).unwrap();
        run(&binary, &["verify", path.to_str().unwrap()], true);
    }
    let mut bad = original;
    *bad.last_mut().unwrap() ^= 1;
    fs::write(&bundle, bad).unwrap();
    run(&binary, &["verify", out], false);
}
