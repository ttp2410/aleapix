use super::*;
use crate::shuffle;
use file::Indexed;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    io::{BufWriter, Write},
    process::Command,
};

fn list<T: ToString>(v: &[T]) -> String {
    v.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("|")
}
fn pick(paths: &[PathCost], limit: usize) -> Option<&PathCost> {
    paths.iter().rev().find(|p| p.size <= limit)
}

struct Worker<'a> {
    bank: Cache<'a>,
    data: &'a [Vec<u8>],
    known: HashMap<Vec<usize>, usize>,
    profiles: BufWriter<fs::File>,
    decisions: BufWriter<fs::File>,
    cold: BufWriter<fs::File>,
    tmp: &'a Path,
    seed: u64,
}
impl Worker<'_> {
    fn measure(&mut self, p: &PathCost, w: &Weights) -> Result<usize> {
        if let Some(&id) = self.known.get(&p.ids) {
            return Ok(id);
        }
        let id = self.known.len();
        let (bytes, pack) = timed(|| self.bank.pack(p))?;
        fs::write(self.tmp, &bytes)?;
        let (mut disk, open) = timed(|| Indexed::open(self.tmp))?;
        let (view, parse) = timed(|| Layout::parse(&bytes))?;
        let (pixels, full) = timed(|| view.full())?;
        assert_eq!(pixels, self.data);
        let dir = 1 + 5 * view.0.len();
        assert_eq!(
            disk.metadata.bytes,
            dir + view
                .0
                .iter()
                .map(|g| g.inner.metadata_size())
                .sum::<usize>()
        );
        let n = self.data.len();
        let mut access = vec![0; n];
        let mut payload = vec![0; n];
        let mut reads = vec![0; n];
        let mut mem = vec![vec![]; n];
        let mut file = mem.clone();
        let mut seek = mem.clone();
        let mut order = (0..n).collect::<Vec<_>>();
        for trial in 0..=3 {
            shuffle(&mut order, &mut self.seed);
            for &i in &order {
                let (g, j) = view.locate(i)?;
                let (cost, refs, _) = g.access(j)?;
                let (a, t) = timed(|| view.decode(i))?;
                let ((b, io), u) = timed(|| disk.decode(i))?;
                assert_eq!(a, self.data[i]);
                assert_eq!(b, a);
                assert_eq!(cost, io.bytes + g.inner.metadata_size());
                assert_eq!(io.reads, 1 + refs);
                access[i] = dir + cost;
                payload[i] = io.bytes;
                reads[i] = io.reads;
                if trial != 0 {
                    mem[i].push(t);
                    file[i].push(u);
                    seek[i].push(io.seek_us)
                }
            }
            let (i, x) = disk.random(w, &mut self.seed)?;
            assert_eq!(x, self.data[i]);
        }
        let layout = p
            .ids
            .iter()
            .map(|&id| {
                let e = &self.bank.graph.edges[id];
                format!("{}:{}:{}", e.access.len(), e.method.name(), e.base)
            })
            .collect::<Vec<_>>();
        let matrix = |v: &[Vec<f64>]| v.iter().map(|x| list(x)).collect::<Vec<_>>().join("/");
        writeln!(
            self.profiles,
            "{id},{},{},{},{pack},{parse},{full},{open},{},{},{},{},{},{},{},{}",
            bytes.len(),
            disk.metadata.bytes,
            list(&layout),
            disk.metadata.reads,
            disk.metadata.seek_us,
            list(&access),
            list(&payload),
            list(&reads),
            matrix(&mem),
            matrix(&file),
            matrix(&seek)
        )?;
        self.known.insert(p.ids.clone(), id);
        Ok(id)
    }
    fn record(
        &mut self,
        sc: &str,
        method: &str,
        pct: usize,
        path: Option<&PathCost>,
        w: &Weights,
        search: f64,
    ) -> Result<()> {
        let Some(p) = path else {
            writeln!(self.decisions, "{sc},{method},{pct},,,{search}")?;
            return Ok(());
        };
        let id = self.measure(p, w)?;
        let cost = w.total as u128
            + p.ids
                .iter()
                .map(|&i| self.bank.graph.edges[i].cost(w))
                .sum::<u128>();
        if method == "aware" {
            assert_eq!(cost, p.cost)
        }
        writeln!(self.decisions, "{sc},{method},{pct},{id},{cost},{search}")?;
        if sc == "rotated90" && pct == 5 && matches!(method, "uniform" | "aware") {
            fs::write(self.tmp, self.bank.pack(p)?)?;
            let i = w
                .values
                .iter()
                .position(|x| Some(x) == w.values.iter().max())
                .unwrap();
            let output = Command::new(std::env::current_exe()?)
                .args(["phase41", "cold"])
                .arg(self.tmp)
                .arg(i.to_string())
                .output()?;
            if !output.status.success() {
                return Err("cold worker failed".into());
            }
            let row = String::from_utf8(output.stdout)?;
            assert_eq!(
                row.trim().split(',').next_back().unwrap(),
                format!("{:x}", Sha256::digest(&self.data[i]))
            );
            writeln!(self.cold, "{method},{id},{i},{}", row.trim())?;
        }
        Ok(())
    }
}
pub(super) fn run(data: &[Vec<u8>], side: u32, max: usize, seed: u64, out: &Path) -> Result<()> {
    fs::create_dir(out)?;
    let writer =
        |name: &str| -> Result<_> { Ok(BufWriter::new(fs::File::create(out.join(name))?)) };
    let n = data.len();
    let width = if n > 8 { 32 } else { 0 };
    let (bank, build) = timed(|| Cache::build(data, side, max, false, true))?;
    let min = bank.graph.minimum();
    let tmp = out.join("current.bin");
    let mut rec = Worker {
        bank,
        data,
        known: HashMap::new(),
        profiles: writer("profiles")?,
        decisions: writer("choices")?,
        cold: writer("cold")?,
        tmp: &tmp,
        seed,
    };
    let mut samples = writer("samples")?;
    let workloads = bench::workloads(n, seed)?;
    let uni = &workloads[0].1;
    let solve = |g: &Graph, w: &Weights, limit, filter: &dyn Fn(usize) -> bool| {
        timed(|| Ok(g.solve(w, limit, width, filter)))
    };
    let limit = min * 120 / 100;
    let (uniform, tu) = solve(&rec.bank.graph, uni, limit, &|_| true)?;
    let mut bounds = vec![];
    for (block, x) in data.chunks(8).enumerate() {
        bounds.extend(crate::refine::boundaries(x).iter().map(|i| block * 8 + i));
    }
    let g = &rec.bank.graph;
    let (content, tc) = solve(g, uni, limit, &|i| {
        let e = &g.edges[i];
        bounds.contains(&e.end())
            && bounds.iter().copied().find(|&v| v > e.start) == Some(e.end())
            && (e.start == 0 || bounds.contains(&e.start))
    })?;
    let mut selected = HashMap::new();
    for (i, e) in g.edges.iter().enumerate() {
        let key = (e.start, e.end());
        let score = (e.size, e.cost(uni), i);
        let prev = selected.entry(key).or_insert(score);
        *prev = score.min(*prev);
    }
    let partition = g
        .edges
        .iter()
        .enumerate()
        .map(|(i, e)| selected[&(e.start, e.end())].2 == i)
        .collect::<Vec<_>>();
    let (part_u, tpu) = solve(g, uni, limit, &|i| partition[i])?;
    let mut state = seed;
    shuffle(&mut [0, 1, 2, 3, 4, 5], &mut state);
    for (sc, w) in &workloads {
        let mut sh = w.values.clone();
        shuffle(&mut sh, &mut state);
        let mut stale = w.values.clone();
        stale.rotate_right(1);
        let mut counts = vec![0; n];
        let mut stream = state;
        let t = Instant::now();
        for _ in 0..100000 {
            counts[w.sample_index(&mut stream)] += 1
        }
        let ns = t.elapsed().as_nanos() as f64 / 100000.;
        writeln!(
            samples,
            "{sc},{},{},{},{},{ns}",
            list(&w.values),
            list(&sh),
            list(&stale),
            list(&counts)
        )?;
        let g = &rec.bank.graph;
        let (aware, ta) = solve(g, w, limit, &|_| true)?;
        let (shuf, ts) = solve(g, &Weights::new(sh)?, limit, &|_| true)?;
        let (mismatch, tm) = solve(g, &Weights::new(stale)?, limit, &|_| true)?;
        let (part, tp) = solve(g, w, limit, &|i| partition[i])?;
        let (beam, tb) = timed(|| Ok(g.solve(w, limit, 32, |_| true)))?;
        if n == 4 {
            let all = g.enumerate(w, n);
            for pct in [0, 1, 5, 10, 20] {
                let cap = min * (100 + pct) / 100;
                let a = pick(&aware, cap).unwrap();
                assert_eq!(
                    (a.cost, a.size),
                    all.iter()
                        .filter(|x| x.0 <= cap)
                        .map(|x| (x.1, x.0))
                        .min()
                        .unwrap()
                );
            }
        }
        if n <= 8 && sc == "zipf2" {
            for (j, p) in aware.iter().enumerate() {
                rec.record(sc, "frontier", j, Some(p), w, ta)?;
            }
        }
        for pct in [0, 1, 5, 10, 20] {
            let cap = min * (100 + pct) / 100;
            let u = pick(&uniform, cap).unwrap();
            let g = &rec.bank.graph;
            let (references, tr) = solve(g, w, cap, &|i| {
                let e = &g.edges[i];
                u.ids.iter().any(|&id| {
                    let other = &g.edges[id];
                    e.start == other.start && e.end() == other.end() && e.method == other.method
                })
            })?;
            for (method, paths, time) in [
                ("uniform", &uniform, tu),
                ("content", &content, tc),
                ("partition_uniform", &part_u, tpu),
                ("partition", &part, tp),
                ("reference", &references, tr + tu),
                ("shuffled", &shuf, ts),
                ("stale", &mismatch, tm),
                ("beam", &beam, tb),
                ("aware", &aware, ta),
            ] {
                let path = pick(paths, cap);
                assert!(method == "content" || path.is_some());
                rec.record(sc, method, pct, path, w, time)?;
            }
            rec.record(sc, "storage", pct, uniform.first(), w, tu)?;
        }
    }
    fs::remove_file(&tmp)?;
    rec.profiles.flush()?;
    rec.decisions.flush()?;
    rec.cold.flush()?;
    samples.flush()?;
    let c = &rec.bank;
    fs::write(
        out.join("workers"),
        format!(
            "{min},{build},{},{},{},{}",
            c.calls,
            c.hits,
            c.graph.edges.len(),
            peak_bytes()?
        ),
    )?;
    Ok(())
}
