//! Phase 4.1 workers. The frozen Bank and its solver remain callable separately.
use super::{search::Bank, *};
use crate::{adaptive::peak_bytes, timed};
use std::{fs, path::Path, time::Instant};

mod cache;
mod file;
mod panel;
pub(crate) mod practical;
mod profile;
mod reference;
use cache::Cache;
struct Edge {
    start: usize,
    method: Method,
    base: usize,
    size: usize,
    access: Vec<usize>,
}
impl Edge {
    fn end(&self) -> usize {
        self.start + self.access.len()
    }
    fn cost(&self, w: &Weights) -> u128 {
        5 * w.total as u128
            + self
                .access
                .iter()
                .zip(&w.values[self.start..])
                .map(|(&x, &y)| x as u128 * y as u128)
                .sum::<u128>()
    }
}
struct Graph {
    edges: Vec<Edge>,
    incoming: Vec<Vec<usize>>,
}
impl Graph {
    fn new(n: usize) -> Self {
        Self {
            edges: vec![],
            incoming: vec![vec![]; n + 1],
        }
    }
    fn push(&mut self, e: Edge) {
        self.incoming[e.end()].push(self.edges.len());
        self.edges.push(e);
    }
    fn original(bank: &Bank, n: usize) -> Self {
        let mut graph = Self::new(n);
        for e in &bank.edges {
            graph.push(Edge {
                start: e.start,
                method: e.group.method(),
                base: e.group.base,
                size: e.group.inner.size() + 5,
                access: e.costs.clone(),
            });
        }
        graph
    }
    fn minimum(&self) -> usize {
        let mut sizes = vec![1];
        for ids in &self.incoming[1..] {
            sizes.push(
                ids.iter()
                    .map(|&id| {
                        let e = &self.edges[id];
                        sizes[e.start] + e.size
                    })
                    .min()
                    .unwrap(),
            );
        }
        *sizes.last().unwrap()
    }
    fn solve(
        &self,
        w: &Weights,
        cap: usize,
        width: usize,
        allow: impl Fn(usize) -> bool,
    ) -> Vec<PathCost> {
        let mut dp = vec![vec![Node {
            size: 1,
            cost: w.total as u128,
            id: 0,
            parent: 0,
        }]];
        for ids in &self.incoming[1..] {
            let mut next = vec![];
            for &id in ids.iter().filter(|&&id| allow(id)) {
                let e = &self.edges[id];
                let local = e.cost(w);
                for (parent, p) in dp[e.start].iter().enumerate() {
                    if p.size + e.size > cap {
                        break;
                    }
                    next.push(Node {
                        size: p.size + e.size,
                        cost: p.cost + local,
                        id,
                        parent,
                    });
                }
            }
            next.sort_by_key(|p| (p.size, p.cost));
            let mut best = u128::MAX;
            next.retain(|p| {
                if p.cost < best {
                    best = p.cost;
                    true
                } else {
                    false
                }
            });
            if width > 1 && next.len() > width {
                next = (0..width)
                    .map(|i| next[i * (next.len() - 1) / (width - 1)])
                    .collect();
            }
            dp.push(next);
        }
        dp.last()
            .unwrap()
            .iter()
            .map(|node| {
                let mut ids = vec![];
                let mut p = node;
                while p.size > 1 {
                    ids.push(p.id);
                    p = &dp[self.edges[p.id].start][p.parent];
                }
                ids.reverse();
                PathCost {
                    size: node.size,
                    cost: node.cost,
                    ids,
                }
            })
            .collect()
    }
    fn enumerate(&self, w: &Weights, end: usize) -> Vec<(usize, u128)> {
        if end == 0 {
            return vec![(1, w.total as u128)];
        }
        let mut out = vec![];
        for &id in &self.incoming[end] {
            let e = &self.edges[id];
            for (s, c) in self.enumerate(w, e.start) {
                out.push((s + e.size, c + e.cost(w)))
            }
        }
        out
    }
}
#[derive(Clone, Copy)]
struct Node {
    size: usize,
    cost: u128,
    id: usize,
    parent: usize,
}
struct PathCost {
    size: usize,
    cost: u128,
    ids: Vec<usize>,
}
fn intervals(n: usize, max: usize, old: bool) -> impl Iterator<Item = (usize, usize)> {
    (1..=n).flat_map(move |end| {
        (1..=end.min(max))
            .filter(move |&k| !old || k == n || (k.is_power_of_two() && end % k == 0))
            .map(move |k| (end - k, end))
    })
}
fn naive(data: &[Vec<u8>], side: u32, max: usize) -> Result<Bank> {
    let mut bank = Bank {
        edges: vec![],
        incoming: vec![vec![]; data.len() + 1],
    };
    for (start, end) in intervals(data.len(), max, false) {
        let mut pixels = data[start..end].to_vec();
        for method in CANDIDATES {
            for base in 0..if method == Method::Delta {
                end - start
            } else {
                1
            } {
                pixels.swap(0, base);
                let inner = method.encode_square(&pixels, &vec![vec![]; pixels.len()], side)?;
                pixels.swap(0, base);
                let group = Group { inner, base };
                let costs = (0..pixels.len())
                    .map(|j| Ok(group.access(j)?.0))
                    .collect::<Result<_>>()?;
                bank.incoming[end].push(bank.edges.len());
                bank.edges.push(search::Edge {
                    start,
                    group,
                    costs,
                });
            }
        }
    }
    Ok(bank)
}
fn validate(data: &[Vec<u8>], side: u32, max: usize) -> Result<()> {
    let (old, t) = timed(|| Bank::build(data, side))?;
    let (all, u) = timed(|| naive(data, side, max))?;
    let g = Graph::original(&all, data.len());
    let mut checks = 0;
    for (_, w) in bench::workloads(data.len(), 41)? {
        let exact = g.enumerate(&w, data.len());
        let paths = g.solve(&w, usize::MAX, 0, |_| true);
        for p in paths {
            let best = exact
                .iter()
                .filter(|x| x.0 <= p.size)
                .map(|x| (x.1, x.0))
                .min()
                .unwrap();
            assert_eq!(best, (p.cost, p.size));
            let bytes = Layout::pack(
                &p.ids
                    .iter()
                    .map(|&id| &all.edges[id].group)
                    .collect::<Vec<_>>(),
            );
            assert_eq!(bytes.len(), p.size);
            assert_eq!(Layout::parse(&bytes)?.full()?, data);
            checks += 1;
        }
    }
    println!(
        "{},{},{},{},{},{},{}",
        old.edges.len(),
        g.edges.len(),
        Graph::original(&old, data.len()).minimum(),
        g.minimum(),
        checks,
        t,
        u
    );
    Ok(())
}
pub(crate) fn run(args: &[String]) -> Result<()> {
    if let [mode, rest @ ..] = args
        && mode == "cold"
    {
        return file::cold(rest);
    }
    let [mode, root, name, count, side, max, rest @ ..] = args else {
        return Err("phase41 mode root group n side maximum [options]".into());
    };
    let n = count.parse::<usize>()?;
    let side = side.parse::<u32>()?;
    let max = max.parse::<usize>()?;
    if !(4..=128).contains(&n)
        || !(1..=8).contains(&max)
        || !matches!(side, 64 | 96 | 128 | 256 | 384 | 512 | 1024 | 1536)
    {
        return Err("invalid geometry".into());
    }
    let data = (0..n)
        .map(|i| fs::read(Path::new(root).join(format!("{name}-{i}.rgb"))))
        .collect::<std::io::Result<Vec<_>>>()?;
    if data.iter().any(|x| x.len() != 3 * (side as usize).pow(2)) {
        return Err("bad image".into());
    }
    match mode.as_str() {
        "reference" if n <= 8 && rest.len() == 1 => reference::run(&data, rest[0].parse()?),
        "profile" if rest.len() == 2 => profile::run(
            &data,
            side,
            max,
            &rest[0],
            &bench::workloads(n, rest[1].parse()?)?[3].1,
        ),
        "panel" if rest.len() == 2 => {
            panel::run(&data, side, max, rest[0].parse()?, Path::new(&rest[1]))
        }
        "validate" if n == 4 => validate(&data, side, max),
        _ => Err("bad mode".into()),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cached_matches_every_edge() -> Result<()> {
        let data = (0..4)
            .map(|i| {
                (0..12288)
                    .map(|j| ((j + i % 3) % 251) as u8)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let bank = naive(&data, 64, 4)?;
        for keep in [true, false] {
            let mut c = Cache::build(&data, 64, 4, false, keep)?;
            assert!(c.hits > 0);
            for (id, e) in bank.edges.iter().enumerate() {
                assert_eq!(c.graph.edges[id].access, e.costs);
                let p = PathCost {
                    size: e.group.inner.size() + 6,
                    cost: 0,
                    ids: vec![id],
                };
                assert_eq!(c.pack(&p)?, Layout::pack(&[&e.group]));
            }
        }
        Ok(())
    }
    #[test]
    fn boundaries_and_oracle() -> Result<()> {
        let a = intervals(8, 8, false).collect::<Vec<_>>();
        for pair in [(0, 3), (3, 4), (4, 6), (6, 8)] {
            assert!(a.contains(&pair))
        }
        assert_eq!(a.len(), 36);
        assert_eq!(intervals(8, 2, false).count(), 15);
        let data = (0..4).map(|i| vec![i % 3; 12288]).collect::<Vec<_>>();
        validate(&data, 64, 4)
    }
}
