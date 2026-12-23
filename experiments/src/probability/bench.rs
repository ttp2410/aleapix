use super::{search::*, *};
use crate::{adaptive::peak_bytes, refine, shuffle, timed};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::{
    collections::HashMap,
    fs,
    hint::black_box,
    io::{BufWriter, Write},
    time::Instant,
};

const CAPS: [usize; 5] = [0, 1, 5, 10, 20];
const DRAWS: usize = 100_000;
fn list<T: ToString>(items: &[T]) -> String {
    items
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("|")
}
pub(super) fn workloads(n: usize, seed: u64) -> Result<Vec<(String, Weights)>> {
    let mut state = seed;
    let mut order: Vec<usize> = (0..n).collect();
    shuffle(&mut order, &mut state);
    let mut all = vec![("uniform".to_owned(), Weights::new(vec![1; n])?)];
    for (name, index, factor) in [
        ("first80", 0, 4),
        ("last90", n - 1, 9),
        ("rotated90", order[0], 9),
    ] {
        let mut v = vec![1; n];
        v[index] = factor * (n - 1) as u64;
        all.push((name.into(), Weights::new(v)?));
    }
    for alpha in [1, 2] {
        let mut v = vec![0; n];
        for (rank, &i) in order.iter().enumerate() {
            v[i] = 1_000_000 / (rank as u64 + 1).pow(alpha);
        }
        all.push((format!("zipf{alpha}"), Weights::new(v)?));
    }
    let mut bimodal = vec![2; n];
    bimodal[order[0]] = 9 * (n - 2) as u64;
    bimodal[order[1]] = bimodal[order[0]];
    all.push(("bimodal".into(), Weights::new(bimodal)?));
    let mut sparse = vec![0; n];
    sparse[order[0]] = 3;
    sparse[order[1]] = 1;
    all.push(("sparse".into(), Weights::new(sparse)?));
    let die = Weights::new(vec![1; 100])?;
    let random = (0..n)
        .map(|_| 1 + die.sample_index(&mut state) as u64)
        .collect();
    all.push(("random".into(), Weights::new(random)?));
    Ok(all)
}

struct Recorder<'a> {
    images: &'a [Vec<u8>],
    plans: BufWriter<fs::File>,
    choices: BufWriter<fs::File>,
    known: HashMap<[u8; 32], usize>,
    seed: u64,
}
impl Recorder<'_> {
    fn profile(&mut self, bytes: &[u8], w: &Weights) -> Result<usize> {
        let hash: [u8; 32] = Sha256::digest(bytes).into();
        if let Some(&id) = self.known.get(&hash) {
            return Ok(id);
        }
        let id = self.known.len();
        let mut parse = vec![];
        let mut full = vec![];
        let mut times = vec![vec![]; self.images.len()];
        let mut access = Vec::new();
        let mut refs = Vec::new();
        let mut frames = Vec::new();
        let mut order: Vec<_> = (0..self.images.len()).collect();
        let view = Layout::parse(bytes)?;
        let directory = 1 + 5 * view.0.len();
        let metadata = directory
            + view
                .0
                .iter()
                .map(|g| g.inner.metadata_size())
                .sum::<usize>();
        let bases: usize = view.0.iter().map(|g| g.inner.reference_size()).sum();
        let groups: Vec<_> = view
            .0
            .iter()
            .map(|g| format!("{}:{}:{}", g.inner.count, g.method().name(), g.base))
            .collect();
        for &i in &order {
            let (group, local) = view.locate(i)?;
            let (cost, r, f) = group.access(local)?;
            access.push(cost + directory);
            refs.push(r);
            frames.push(f);
        }
        for trial in 0..=5 {
            let (layout, p) = timed(|| Layout::parse(bytes))?;
            let (decoded, d) = timed(|| layout.full())?;
            if decoded != self.images {
                return Err("full mismatch".into());
            }
            drop(decoded);
            if trial > 0 {
                parse.push(p);
                full.push(d);
            }
            shuffle(&mut order, &mut self.seed);
            for &i in &order {
                let (decoded, t) = timed(|| layout.decode(i))?;
                if decoded != self.images[i] {
                    return Err("indexed mismatch".into());
                }
                if trial > 0 {
                    times[i].push(t);
                }
            }
            let (i, decoded) = layout.decode_random(w, &mut self.seed)?;
            if decoded != self.images[i] {
                return Err("random mismatch".into());
            }
        }
        let latency = times.iter().map(|t| list(t)).collect::<Vec<_>>().join("/");
        writeln!(
            self.plans,
            "{id},{},{metadata},{bases},{},{},{},{},{},{},{latency}",
            bytes.len(),
            list(&groups),
            list(&access),
            list(&refs),
            list(&frames),
            list(&parse),
            list(&full)
        )?;
        self.known.insert(hash, id);
        Ok(id)
    }
    fn save(
        &mut self,
        bank: &Bank,
        w: &Weights,
        name: &str,
        states: &[State],
        search: f64,
        cap: usize,
    ) -> Result<()> {
        let Some(path) = budget(states, cap) else {
            return Err("unexpected infeasible search".into());
        };
        let (bytes, pack) = timed(|| Ok(bank.pack(path)))?;
        if bytes.len() != path.size {
            return Err("size mismatch".into());
        }
        let id = self.profile(&bytes, w)?;
        writeln!(self.choices, "{name},{id},{search:.3},{pack:.3}")?;
        Ok(())
    }
}

fn baseline(data: &[Vec<u8>], side: usize, mode: &str) -> Result<Vec<u8>> {
    let mut groups = vec![];
    for chunk in data.chunks(8) {
        let (bytes, _) = refine::encode(chunk, side, mode)?;
        for inner in refine::Set::parse(&bytes)?.0 {
            groups.push(Group { inner, base: 0 });
        }
    }
    Ok(Layout::pack(&groups.iter().collect::<Vec<_>>()))
}

fn experiment(
    images: &[Vec<u8>],
    side: usize,
    out: &Path,
    seed: u64,
    custom: Option<&String>,
) -> Result<()> {
    fs::create_dir(out)?;
    let writer =
        |file: &str| -> Result<_> { Ok(BufWriter::new(fs::File::create(out.join(file))?)) };
    let mut rec = Recorder {
        images,
        plans: writer("plans")?,
        choices: writer("choices")?,
        known: HashMap::new(),
        seed,
    };
    let n = images.len();
    let mut profiles = workloads(n, seed)?;
    if let Some(input) = custom {
        let weights = Weights::parse(input)?;
        if weights.values.len() != n {
            return Err("wrong number of weights".into());
        }
        profiles.push(("custom".into(), weights));
    }
    let uniform = &profiles[0].1;
    let mut sampling = writer("sampling")?;
    let mut order = vec![
        "png",
        "zstd",
        "legacy",
        "legacy-adaptive",
        "refined-adaptive",
        "oracle-all",
    ];
    let mut state = seed;
    shuffle(&mut order, &mut state);
    for method in order {
        let (bytes, elapsed) = timed(|| baseline(images, side, method))?;
        let id = rec.profile(&bytes, uniform)?;
        writeln!(rec.choices, "fixed,{method},0,{id},{elapsed:.3},0")?;
    }
    let (bank, build) = timed(|| Bank::build(images, side as u32))?;
    let mask = vec![true; bank.edges.len()];
    let (blind, blind_time) = timed(|| Ok(frontier(&bank, uniform, &mask)))?;
    let minimum = blind[0].size;
    let mut uniform_restrictions = Vec::new();
    for pct in CAPS {
        let cap = minimum * (100 + pct) / 100;
        let path = budget(&blind, cap).unwrap();
        rec.save(
            &bank,
            uniform,
            &format!("fixed,uniform,{pct}"),
            &blind,
            blind_time,
            cap,
        )?;
        let mut controls = vec![];
        for mode in ["codec", "reference", "partition"] {
            let start = Instant::now();
            let allowed = restriction(&bank, path, mode);
            let setup = start.elapsed().as_secs_f64() * 1e6;
            let frozen = frontier(&bank, uniform, &allowed);
            let elapsed = start.elapsed().as_secs_f64() * 1e6 + blind_time;
            rec.save(
                &bank,
                uniform,
                &format!("fixed,{mode}_uniform,{pct}"),
                &frozen,
                elapsed,
                cap,
            )?;
            controls.push((mode, allowed, setup));
        }
        uniform_restrictions.push(controls);
    }
    rec.save(
        &bank,
        uniform,
        "fixed,storage,0",
        &blind,
        blind_time,
        minimum,
    )?;
    for (scenario, w) in &profiles {
        let mut counts = vec![0usize; n];
        let mut draw_seed = state;
        let start = Instant::now();
        for _ in 0..DRAWS {
            counts[black_box(w.sample_index(&mut draw_seed))] += 1;
        }
        let ns = start.elapsed().as_nanos() as f64 / DRAWS as f64;
        let mut shuffled = w.values.clone();
        shuffle(&mut shuffled, &mut state);
        let mut stale = w.values.clone();
        stale.rotate_right(1);
        writeln!(
            sampling,
            "{scenario},{},{},{},{},{ns:.3}",
            list(&w.values),
            list(&shuffled),
            list(&stale),
            list(&counts)
        )?;
        let (aware, elapsed) = timed(|| Ok(frontier(&bank, w, &mask)))?;
        if aware[0].size != minimum {
            return Err("storage disagreement".into());
        }
        for (name, values) in [("shuffled", shuffled), ("stale", stale)] {
            let predicted = Weights::new(values)?;
            let (paths, t) = timed(|| Ok(frontier(&bank, &predicted, &mask)))?;
            for pct in CAPS {
                rec.save(
                    &bank,
                    w,
                    &format!("{scenario},{name},{pct}"),
                    &paths,
                    t,
                    minimum * (100 + pct) / 100,
                )?;
            }
        }
        for (index, pct) in CAPS.into_iter().enumerate() {
            let cap = minimum * (100 + pct) / 100;
            rec.save(
                &bank,
                w,
                &format!("{scenario},aware,{pct}"),
                &aware,
                elapsed,
                cap,
            )?;
            for (mode, allowed, setup) in &uniform_restrictions[index] {
                let (paths, t) = timed(|| Ok(frontier(&bank, w, allowed)))?;
                rec.save(
                    &bank,
                    w,
                    &format!("{scenario},{mode},{pct}"),
                    &paths,
                    t + blind_time + setup,
                    cap,
                )?;
            }
        }
        if n == 4 {
            let (mut all, t) = timed(|| Ok(exhaustive(&bank, w)))?;
            all.sort_by_key(|s| (s.size, s.cost));
            for pct in CAPS {
                let cap = minimum * (100 + pct) / 100;
                let best = all
                    .iter()
                    .filter(|s| s.size <= cap)
                    .min_by_key(|s| (s.cost, s.size))
                    .unwrap();
                let dp = budget(&aware, cap).unwrap();
                if (best.cost, best.size) != (dp.cost, dp.size) {
                    return Err("enumeration mismatch".into());
                }
                rec.save(
                    &bank,
                    w,
                    &format!("{scenario},exhaustive,{pct}"),
                    std::slice::from_ref(best),
                    t,
                    cap,
                )?;
            }
        }
        for lambda in [0, 1, 4, 16] {
            let best = if lambda == 0 {
                &blind[0]
            } else {
                aware
                    .iter()
                    .min_by_key(|s| s.size as u128 * w.total as u128 + lambda * s.cost)
                    .unwrap()
            };
            rec.save(
                &bank,
                w,
                &format!("{scenario},lambda,{lambda}"),
                std::slice::from_ref(best),
                if lambda == 0 { blind_time } else { elapsed },
                best.size,
            )?;
        }
        if n <= 8 {
            for (i, path) in aware.iter().enumerate() {
                rec.save(
                    &bank,
                    w,
                    &format!("{scenario},frontier,{i}"),
                    std::slice::from_ref(path),
                    elapsed,
                    path.size,
                )?;
            }
        }
    }
    rec.plans.flush()?;
    rec.choices.flush()?;
    sampling.flush()?;
    fs::write(
        out.join("worker"),
        format!(
            "{minimum},{build:.3},{},{}",
            peak_bytes()?,
            bank.edges.len()
        ),
    )?;
    Ok(())
}

pub(crate) fn run(args: &[String]) -> Result<()> {
    let [root, name, count, side, output, seed, rest @ ..] = args else {
        return Err("phase4 root group count side output seed [w1,w2,...[/denominator]]".into());
    };
    let n = count.parse::<usize>()?;
    let side = side.parse::<usize>()?;
    if !(4..=128).contains(&n)
        || !matches!(side, 64 | 96 | 128 | 256 | 384 | 512 | 1024 | 1536)
        || rest.len() > 1
    {
        return Err("bad case".into());
    }
    let images = (0..n)
        .map(|i| fs::read(Path::new(root).join(format!("{name}-{i}.rgb"))))
        .collect::<std::io::Result<Vec<_>>>()?;
    if images.iter().any(|p| p.len() != side * side * 3) {
        return Err("wrong RGB size".into());
    }
    experiment(
        &images,
        side,
        Path::new(output),
        seed.parse()?,
        rest.first(),
    )
}
