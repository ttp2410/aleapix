use super::{search::*, *};

#[test]
fn normalization_and_invalid_inputs() {
    for invalid in [
        "",
        "0,0",
        "1,-2",
        "1,1/3",
        "NaN",
        "18446744073709551615,1",
        "2/0",
    ] {
        assert!(Weights::parse(invalid).is_err());
    }
    assert_eq!(Weights::parse("1,0,3/4").unwrap().total, 4);
}
#[test]
fn seeded_sampling_and_zeros() {
    let w = Weights::parse("0,1,3").unwrap();
    let (mut a, mut b) = (21, 21);
    let mut counts = [0; 3];
    for _ in 0..100000 {
        let i = w.sample_index(&mut a);
        assert_eq!(i, w.sample_index(&mut b));
        counts[i] += 1;
    }
    assert_eq!(counts[0], 0);
    assert!((24000..26000).contains(&counts[1]));
}
fn data() -> Vec<Vec<u8>> {
    [0, 1, 0, 3].iter().map(|v| vec![*v; 64 * 64 * 3]).collect()
}
#[test]
fn exhaustive_matches_and_hand_cost() -> Result<()> {
    let bank = Bank::build(&data(), 64)?;
    for spec in ["1,1,1,1", "0,0,9,1", "8,1,0,1"] {
        let w = Weights::parse(spec)?;
        let all = exhaustive(&bank, &w);
        let f = frontier(&bank, &w, &vec![true; bank.edges.len()]);
        assert_eq!(f[0].size, all.iter().map(|a| a.size).min().unwrap());
        assert!(budget(&f, f[0].size - 1).is_none());
        for s in &f {
            assert_eq!(
                s.cost,
                all.iter()
                    .filter(|p| p.size <= s.size)
                    .map(|p| p.cost)
                    .min()
                    .unwrap()
            );
            assert_eq!(s.size, bank.pack(s).len());
        }
    }
    let w = Weights::parse("1,3,0,0")?;
    let id = bank.incoming[4][0];
    let edge = &bank.edges[id];
    let pair = bank.incoming[2]
        .iter()
        .find(|&&i| bank.edges[i].start == 0)
        .unwrap();
    let mut fixed = vec![false; bank.edges.len()];
    fixed[*pair] = true;
    fixed[id] = true;
    assert_eq!(edge.start, 3);
    fixed[bank.incoming[3][0]] = true;
    let state = frontier(&bank, &w, &fixed).pop().unwrap();
    let c = &bank.edges[*pair].costs;
    assert_eq!(state.cost, (16 * 4 + c[0] + 3 * c[1]) as u128);
    Ok(())
}
#[test]
fn identity_dependencies_and_corruption() -> Result<()> {
    let images = data();
    let bank = Bank::build(&images, 64)?;
    for edge in bank.edges.iter().filter(|e| e.costs.len() == 4) {
        let bytes = Layout::pack(&[&edge.group]);
        let view = Layout::parse(&bytes)?;
        assert_eq!(view.full()?, images);
        let mut seed = 12;
        for (i, img) in images.iter().enumerate() {
            assert_eq!(&view.decode(i)?, img);
            let mut weights = vec![0; 4];
            weights[i] = 1;
            assert_eq!(view.decode_random(&Weights::new(weights)?, &mut seed)?.0, i);
            if edge.group.method() == Method::Delta {
                assert_eq!(edge.group.access(i)?.1, usize::from(i != edge.group.base));
            }
        }
        assert!(view.decode(4).is_err());
        assert!(Layout::parse(&bytes[..bytes.len() - 1]).is_err());
        let mut bad = bytes;
        bad[5] = 255;
        assert!(Layout::parse(&bad).is_err());
    }
    Ok(())
}

#[test]
fn uniform_and_storage_controls() -> Result<()> {
    let bank = Bank::build(&data(), 64)?;
    let uniform = Weights::parse("1,1,1,1")?;
    let scaled = Weights::parse("25,25,25,25/100")?;
    let mask = vec![true; bank.edges.len()];
    let a = frontier(&bank, &uniform, &mask);
    let b = frontier(&bank, &scaled, &mask);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x.ids, y.ids);
        assert_eq!(x.cost * 25, y.cost);
        assert!(budget(&a, x.size).unwrap().size <= x.size);
    }
    let hot = Weights::parse("9,1,0,0")?;
    assert_eq!(frontier(&bank, &hot, &mask)[0].size, a[0].size);
    Ok(())
}
