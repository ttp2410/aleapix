use super::*;

// Keep the uniform intervals and codecs, changing only each XOR group's base.
pub(super) fn run(data: &[Vec<u8>], side: u32, seed: u64) -> Result<()> {
    let n = data.len();
    let bank = Cache::limited(data, side, 8, false, 64 << 20)?;
    let g = &bank.graph;
    let record = 1 + 8 * n;
    let min = g.minimum() + record;
    let workloads = bench::workloads(n, seed)?;
    let u = solve(g, &workloads[0].1, min * 120 / 100 - record, false);
    for (sc, w) in &workloads {
        for pct in CAPS {
            let cap = min * (100 + pct) / 100 - record;
            let baseline = pick(&u, cap).unwrap();
            let allowed = |i: usize| {
                let e = &g.edges[i];
                baseline.ids.iter().any(|&j| {
                    let other = &g.edges[j];
                    e.start == other.start && e.end() == other.end() && e.method == other.method
                })
            };
            let paths = g.solve(w, cap, if n > 8 { 32 } else { 0 }, allowed);
            let best = choose(g, w, cap, &[Some(baseline), pick(&paths, cap)])
                .ok_or("no feasible base")?
                .1;
            let ec = |p| numerator(g, w, p) as f64 / w.total as f64 + record as f64;
            let bases = |p: &PathCost| {
                p.ids
                    .iter()
                    .map(|&i| {
                        let e = &g.edges[i];
                        format!("{}:{}:{}", e.access.len(), e.method.name(), e.base)
                    })
                    .collect::<Vec<_>>()
                    .join("|")
            };
            println!(
                "{sc},{pct},{},{},{},{},{},{}",
                ec(baseline),
                ec(best),
                best.size + record,
                cap + record,
                bases(baseline),
                bases(best)
            );
        }
    }
    Ok(())
}
