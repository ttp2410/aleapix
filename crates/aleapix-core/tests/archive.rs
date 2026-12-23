use aleapix_core::*;
use rand::{SeedableRng, rngs::StdRng};
fn images() -> Vec<Image> {
    let a = Image {
        width: 16,
        height: 12,
        channels: 4,
        pixels: vec![37; 16 * 12 * 4],
    };
    let mut b = a.clone();
    b.pixels[13] = 255;
    vec![
        a.clone(),
        b,
        a,
        Image {
            width: 3,
            height: 9,
            channels: 1,
            pixels: vec![123; 27],
        },
    ]
}
#[test]
fn profiles_and_corruption() {
    for profile in [
        Profile::Fast,
        Profile::Balanced,
        Profile::Compact,
        Profile::ProbabilityAware,
        Profile::Robust,
    ] {
        let mut enc = Encoder::new(EncodeOptions {
            profile,
            ..Default::default()
        });
        for (i, p) in images().into_iter().enumerate() {
            enc.add_image(p, [0, 1, 9, 0][i]).unwrap()
        }
        let b = enc.encode().unwrap();
        let mut a = Archive::from_memory(b.clone()).unwrap();
        for (i, p) in images().iter().enumerate() {
            assert_eq!(*p, a.decode(i).unwrap())
        }
        assert!(a.decode(4).is_err());
        a.verify().unwrap();
        let mut rng = StdRng::seed_from_u64(42);
        let mut count = [0; 4];
        for _ in 0..10000 {
            count[a.sample_index(&mut rng).unwrap()] += 1
        }
        assert_eq!(count[0] + count[3], 0);
        assert!((8500..9500).contains(&count[2]));
        for i in [0, 6, 20, 50, b.len() - 1] {
            let mut bad = b.clone();
            bad[i] ^= 1;
            assert!(
                Archive::from_memory(bad)
                    .and_then(|mut a| a.verify())
                    .is_err()
            )
        }
        for i in [0, 1, 47, b.len() - 1] {
            assert!(Archive::from_memory(b[..i].to_vec()).is_err())
        }
        assert!(
            Archive::from_reader(
                std::io::Cursor::new(b),
                Limits {
                    images: 1,
                    ..Default::default()
                }
            )
            .is_err()
        );
    }
}
#[test]
fn weights_and_malformed() {
    let mut rng = StdRng::seed_from_u64(42);
    assert!(sample(&[0, 0], &mut rng).is_err());
    assert!(sample(&[u64::MAX, 1], &mut rng).is_err());
    for n in 0..1024 {
        let b = (0..n).map(|i| ((i * 97 + n * 14) % 256) as u8).collect();
        assert!(Archive::from_memory(b).is_err())
    }
}
#[test]
fn single_and_many() {
    for n in [1, 128] {
        let mut e = Encoder::new(EncodeOptions {
            profile: Profile::Fast,
            ..Default::default()
        });
        for _ in 0..n {
            e.add_image(images()[0].clone(), 1).unwrap()
        }
        let mut a = Archive::from_memory(e.encode().unwrap()).unwrap();
        assert_eq!(a.image_count(), n);
        a.verify().unwrap();
    }
}

#[test]
fn golden_v01() {
    let mut archive = Archive::from_memory(include_bytes!("golden.alp").to_vec()).unwrap();
    assert_eq!(archive.weights(), vec![1]);
    assert_eq!(archive.decode(0).unwrap().pixels, vec![1, 2, 3, 4, 5, 6]);
}

#[test]
fn robust_uniform_guarantee() {
    let w = [1, 9, 0, 1];
    let encode = |profile| {
        let mut e = Encoder::new(EncodeOptions {
            profile,
            ..Default::default()
        });
        for (p, w) in images().into_iter().zip(w) {
            e.add_image(p, w).unwrap()
        }
        Archive::from_memory(e.encode().unwrap()).unwrap()
    };
    assert!(
        encode(Profile::Robust).expected_bytes(&w).unwrap()
            <= encode(Profile::Balanced).expected_bytes(&w).unwrap()
    );
}

#[test]
fn golden_v02_and_limits() {
    let bytes = include_bytes!("golden-webp.alp").to_vec();
    let mut a = Archive::from_memory(bytes.clone()).unwrap();
    assert_eq!(a.decode(0).unwrap().pixels, [7, 8, 9, 0, 200, 1, 2, 255]);
    assert_eq!(a.metadata().minor_version, 2);
    let mut wrong = bytes;
    wrong[5] = 1;
    wrong[6] = 0;
    assert!(Archive::from_memory(wrong).is_err());
    let mut e = Encoder::new(EncodeOptions {
        limits: Limits {
            input_bytes: 3,
            ..Default::default()
        },
        ..Default::default()
    });
    assert!(e.add_image(images()[0].clone(), 1).is_err());
}
