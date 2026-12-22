//! Phase 4.2 experiments. Keep policy costs in integer weighted bytes.
use super::*;
mod ablation;
mod deploy;
mod memory;
mod retrieval;

const CAPS: [usize; 5] = [0, 1, 5, 10, 20];
fn solve(g: &Graph, w: &Weights, limit: usize, independent: bool) -> Vec<PathCost> {
    g.solve(w, limit, if w.values.len() > 8 { 32 } else { 0 }, |i| {
        !independent
            || matches!(
                g.edges[i].method,
                Method::Independent | Method::IndependentZstd
            )
    })
}
fn pick(paths: &[PathCost], cap: usize) -> Option<&PathCost> {
    paths.iter().rev().find(|p| p.size <= cap)
}
fn numerator(g: &Graph, w: &Weights, p: &PathCost) -> u128 {
    w.total as u128 + p.ids.iter().map(|&id| g.edges[id].cost(w)).sum::<u128>()
}
fn choose<'a>(
    g: &Graph,
    w: &Weights,
    cap: usize,
    items: &[Option<&'a PathCost>],
) -> Option<(usize, &'a PathCost)> {
    items
        .iter()
        .enumerate()
        .filter_map(|(i, p)| p.map(|p| (i, p)))
        .filter(|(_, p)| p.size <= cap)
        .min_by_key(|(i, p)| (numerator(g, w, p), p.size, *i))
}
fn screen(g: &Graph, w: &Weights, u: &PathCost) -> bool {
    5 * u128::from(*w.values.iter().max().unwrap()) >= 2 * w.total as u128
        && u.ids.iter().any(|&i| {
            let e = &g.edges[i];
            e.access.len() > 1 && matches!(e.method, Method::Collective | Method::Delta)
        })
}
fn verify(g: &Graph, w: &Weights, p: &PathCost, bytes: &[u8], data: &[Vec<u8>]) -> Result<()> {
    assert_eq!(bytes.len(), p.size);
    let view = Layout::parse(bytes)?;
    assert_eq!(view.full()?, data);
    let mut total = 0;
    for (i, x) in data.iter().enumerate() {
        let (group, j) = view.locate(i)?;
        assert_eq!(&view.decode(i)?, x);
        total += (1 + 5 * view.0.len() + group.access(j)?.0) as u128 * w.values[i] as u128;
    }
    assert_eq!(total, numerator(g, w, p));
    Ok(())
}
fn audit(data: &[Vec<u8>], side: u32, seed: u64, extra: usize) -> Result<()> {
    let (mut cache, build) = timed(|| Cache::build(data, side, 8, false, false))?;
    let n = data.len();
    let minimum = cache.graph.minimum();
    let limit = (minimum + extra) * 120 / 100 - extra;
    let scenarios = bench::workloads(n, seed)?;
    let un = &scenarios[0].1;
    let (uniform, tu) = timed(|| Ok(solve(&cache.graph, un, limit, false)))?;
    let (ind, ti) = timed(|| Ok(solve(&cache.graph, un, limit, true)))?;
    let mut checked = std::collections::HashSet::new();
    for (scenario, w) in &scenarios {
        let (aware, ta) = timed(|| Ok(solve(&cache.graph, w, limit, false)))?;
        let mut moved = w.values.clone();
        moved.rotate_right(1);
        let future = Weights::new(moved)?;
        let all = if n <= 4 {
            cache.graph.enumerate(w, n)
        } else {
            vec![]
        };
        for pct in CAPS {
            let cap = (minimum + extra) * (100 + pct) / 100 - extra;
            let u = pick(&uniform, cap).unwrap();
            let a = pick(&aware, cap).unwrap();
            let options = [Some(u), Some(a), uniform.first(), ind.first()];
            let ((winner, p), compare) =
                timed(|| choose(&cache.graph, w, cap, &options).ok_or("infeasible".into()))?;
            let (gate, ts) = timed(|| Ok(screen(&cache.graph, w, u)))?;
            let cost = |q: &PathCost| numerator(&cache.graph, w, q);
            assert!(p.size <= cap && cost(p) <= cost(u));
            if !all.is_empty() {
                assert_eq!(
                    (cost(p), p.size),
                    all.iter()
                        .filter(|x| x.0 <= cap)
                        .map(|x| (x.1, x.0))
                        .min()
                        .unwrap()
                )
            }
            let ec = |q: &PathCost| cost(q) as f64 / w.total as f64;
            let shifted =
                |q: &PathCost| numerator(&cache.graph, &future, q) as f64 / future.total as f64;
            let independent = ind
                .first()
                .filter(|q| q.size <= cap)
                .map(|q| ec(q).to_string())
                .unwrap_or_default();
            println!(
                "{scenario},{pct},{minimum},{cap},{},{},{},{independent},{},{winner},{},{},{},{},{},{},{build},{tu},{ta},{ti},{compare},{ts}",
                ec(u),
                ec(a),
                ec(&uniform[0]),
                ec(p),
                p.size,
                usize::from(gate),
                ec(if gate { a } else { u }),
                shifted(u),
                shifted(p),
                p.ids.len()
            );
            for q in options.into_iter().flatten().filter(|q| q.size <= cap) {
                if checked.insert(q.ids.clone()) {
                    let bytes = cache.pack(q)?;
                    verify(&cache.graph, w, q, &bytes, data)?;
                }
            }
        }
    }
    Ok(())
}
pub(crate) fn run(args: &[String]) -> Result<()> {
    if let [mode, rest @ ..] = args {
        match mode.as_str() {
            "first" => return retrieval::first(rest),
            "sample" => return deploy::sample(rest),
            _ => {}
        }
    }
    let [mode, root, name, n, side, seed, opts @ ..] = args else {
        return Err("phase42 mode root group n side seed [options]".into());
    };
    let n = n.parse::<usize>()?;
    let side = side.parse::<u32>()?;
    let seed = seed.parse::<u64>()?;
    if !(3..=128).contains(&n) || !matches!(side, 64 | 96 | 128 | 256 | 384 | 512 | 1024 | 1536) {
        return Err("unsupported geometry".into());
    }
    let source = mode == "deploy" && opts.first().is_some_and(|s| s.starts_with("source"));
    let ext = if source { "src" } else { "rgb" };
    let data = (0..n)
        .map(|i| fs::read(Path::new(root).join(format!("{name}-{i}.{ext}"))))
        .collect::<std::io::Result<Vec<_>>>()?;
    if !source && data.iter().any(|x| x.len() != 3 * (side as usize).pow(2)) {
        return Err("invalid pixels".into());
    }
    match mode.as_str() {
        "bases" => ablation::run(&data, side, seed),
        "deploy" => retrieval::experiment(&data, side, seed, opts),
        "memory" if opts.len() == 2 => memory::run(&data, side, seed, &opts[0], &opts[1]),
        "audit" if opts.is_empty() => audit(&data, side, seed, 0),
        "embedded-audit" => audit(&data, side, seed, 1 + 8 * n),
        _ => Err("invalid worker".into()),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rescue_and_ties() -> Result<()> {
        let mut g = Graph::new(3);
        for (size, a) in [(50, 10), (49, 20), (50, 10), (48, 10)] {
            g.push(Edge {
                start: 0,
                method: Method::Delta,
                base: 0,
                size,
                access: vec![a, 5, 5],
            });
        }
        let w = Weights::new(vec![10, 0, 0])?;
        let paths = g
            .edges
            .iter()
            .enumerate()
            .map(|(i, e)| PathCost {
                cost: 0,
                size: e.size + 1,
                ids: vec![i],
            })
            .collect::<Vec<_>>();
        let items = paths.iter().map(Some).collect::<Vec<_>>();
        assert_eq!(choose(&g, &w, 51, &items[..3]).unwrap().0, 0);
        assert_eq!(choose(&g, &w, 51, &items).unwrap().0, 3);
        assert!(choose(&g, &w, 48, &items).is_none());
        assert!(screen(&g, &w, &paths[0]));
        assert!(!screen(&g, &Weights::new(vec![1; 3])?, &paths[0]));
        Ok(())
    }
}
