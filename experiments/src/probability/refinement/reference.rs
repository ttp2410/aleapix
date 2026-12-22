use super::*;

// Rank bases by the same additive cost on 16 evenly spaced 96-byte strips.
fn score(x: &[Vec<u8>], r: usize) -> Result<(usize, Vec<usize>)> {
    let base = zstd::bulk::compress(&x[r], 3)?.len();
    let mut size = 6 + 32 + 8 * x.len() + base;
    let mut access = vec![size; x.len()];
    let mut diff = vec![0; x[0].len()];
    for (i, p) in x.iter().enumerate() {
        if i == r {
            continue;
        }
        for ((v, a), b) in diff.iter_mut().zip(p).zip(&x[r]) {
            *v = *a ^ *b
        }
        let len = zstd::bulk::compress(&diff, 3)?.len();
        size += len;
        access[i] += len;
    }
    Ok((size, access))
}
fn dot(cost: &[usize], w: &Weights) -> u128 {
    cost.iter()
        .zip(&w.values)
        .map(|(&a, &b)| a as u128 * b as u128)
        .sum()
}
pub(super) fn run(x: &[Vec<u8>], seed: u64) -> Result<()> {
    let n = x.len();
    let mut cases = bench::workloads(n, seed)?;
    for pct in [25, 50, 75, 95, 100] {
        let mut v = vec![100 - pct; n];
        v[0] = pct * (n - 1) as u64;
        cases.push((format!("base{pct}"), Weights::new(v)?));
    }
    let t = Instant::now();
    let all = (0..n).map(|r| score(x, r)).collect::<Result<Vec<_>>>()?;
    let full_us = t.elapsed().as_secs_f64() * 1e6;
    let min = (0..n).min_by_key(|&r| all[r].0).unwrap();
    let cap = all[min].0 * 105 / 100;
    let feasible = || (0..n).filter(|&i| all[i].0 <= cap);
    let uniform = feasible()
        .min_by_key(|&r| all[r].1.iter().sum::<usize>())
        .unwrap();
    let start = Instant::now();
    let samples = x
        .iter()
        .map(|p| {
            (0..16)
                .flat_map(|i| {
                    let j = i * p.len() / 16;
                    p[j..j + 96].iter().copied()
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let medoid = (0..n)
        .min_by_key(|&r| {
            samples
                .iter()
                .flat_map(|p| p.iter().zip(&samples[r]))
                .map(|(a, b)| a.abs_diff(*b) as usize)
                .sum::<usize>()
        })
        .unwrap();
    let estimates = (0..n)
        .map(|r| score(&samples, r))
        .collect::<Result<Vec<_>>>()?;
    let sample_us = start.elapsed().as_secs_f64() * 1e6;
    for (sc, w) in cases {
        let hot = (0..n)
            .min_by_key(|&r| std::cmp::Reverse(w.values[r]))
            .unwrap();
        let oracle = feasible()
            .min_by_key(|&r| (dot(&all[r].1, &w), all[r].0))
            .unwrap();
        let aware = (0..n)
            .filter(|&r| all[r].0 <= cap)
            .min_by_key(|&r| {
                let b = all[r].1[r];
                let extra = all[r]
                    .1
                    .iter()
                    .zip(&w.values)
                    .map(|(&v, &p)| (v - b) as u128 * p as u128)
                    .sum::<u128>();
                (b as u128 * w.total as u128 + extra, all[r].0)
            })
            .unwrap();
        assert_eq!(aware, oracle);
        let start = Instant::now();
        let mut rank = (0..n).collect::<Vec<_>>();
        rank.sort_by_key(|&r| dot(&estimates[r].1, &w));
        let mut selected = None;
        let mut tried = 0;
        for &r in &rank {
            let trial = score(x, r)?;
            assert_eq!(trial, all[r]);
            tried += 1;
            if trial.0 <= cap {
                selected = Some(selected.map_or(r, |j: usize| {
                    if (dot(&trial.1, &w), trial.0) < (dot(&all[j].1, &w), all[j].0) {
                        r
                    } else {
                        j
                    }
                }));
            }
            if tried >= 2 && selected.is_some() {
                break;
            }
        }
        let limited_us = sample_us + start.elapsed().as_secs_f64() * 1e6;
        for (method, r) in [
            ("first", 0),
            ("last", n - 1),
            ("hot", hot),
            ("storage", min),
            ("medoid", medoid),
            ("uniform", uniform),
            ("aware", aware),
            ("oracle", oracle),
            ("screen", selected.unwrap()),
        ] {
            let (size, c) = &all[r];
            println!(
                "{sc},{method},{n},{r},{},{size},{cap},{},{},{},{},{tried},{full_us},{limited_us}",
                w.values[r] as f64 / w.total as f64,
                c[r],
                dot(c, &w) as f64 / w.total as f64,
                c.iter().max().unwrap() - c[r],
                usize::from(*size <= cap)
            );
        }
    }
    Ok(())
}
