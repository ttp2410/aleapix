use super::*;

pub(super) struct Edge {
    pub start: usize,
    pub group: Group,
    pub costs: Vec<usize>,
}
pub(super) struct Bank {
    pub edges: Vec<Edge>,
    pub incoming: Vec<Vec<usize>>,
}
impl Bank {
    pub fn build(images: &[Vec<u8>], side: u32) -> Result<Self> {
        let n = images.len();
        let mut bank = Self {
            edges: vec![],
            incoming: vec![vec![]; n + 1],
        };
        for end in 1..=n {
            for len in 1..=8.min(end) {
                if !(len.is_power_of_two() && end % len == 0 || len == n) {
                    continue;
                }
                let start = end - len;
                let mut pixels = images[start..end].to_vec();
                let sources = vec![vec![]; len];
                for method in CANDIDATES {
                    let bases = if method == Method::Delta { len } else { 1 };
                    for base in 0..bases {
                        if n > 8 && base != 0 && base != len - 1 {
                            continue;
                        }
                        pixels.swap(0, base);
                        let inner = method.encode_square(&pixels, &sources, side)?;
                        pixels.swap(0, base);
                        let group = Group { inner, base };
                        let costs = (0..len)
                            .map(|i| Ok(group.access(i)?.0))
                            .collect::<Result<_>>()?;
                        bank.incoming[end].push(bank.edges.len());
                        bank.edges.push(Edge {
                            start,
                            group,
                            costs,
                        });
                    }
                }
            }
        }
        Ok(bank)
    }
    pub fn pack(&self, path: &State) -> Vec<u8> {
        Layout::pack(
            &path
                .ids
                .iter()
                .map(|&i| &self.edges[i].group)
                .collect::<Vec<_>>(),
        )
    }
}

#[derive(Clone, Debug)]
pub(super) struct State {
    pub size: usize,
    pub cost: u128,
    pub ids: Vec<usize>,
}
impl State {
    fn root(w: &Weights) -> Self {
        Self {
            size: 1,
            cost: w.total as u128,
            ids: vec![],
        }
    }
    fn extend(&self, id: usize, e: &Edge, w: &Weights) -> Self {
        let mut ids = self.ids.clone();
        ids.push(id);
        let local: u128 = e
            .costs
            .iter()
            .zip(&w.values[e.start..])
            .map(|(&c, &p)| c as u128 * p as u128)
            .sum();
        Self {
            size: self.size + 5 + e.group.inner.size(),
            cost: self.cost + 5 * w.total as u128 + local,
            ids,
        }
    }
}

pub(super) fn frontier(bank: &Bank, w: &Weights, allowed: &[bool]) -> Vec<State> {
    let mut dp = vec![vec![State::root(w)]];
    for ids in &bank.incoming[1..] {
        let mut next = vec![];
        for &id in ids {
            if !allowed[id] {
                continue;
            }
            let edge = &bank.edges[id];
            for prev in &dp[edge.start] {
                next.push(prev.extend(id, edge, w));
            }
        }
        next.sort_by_key(|s| (s.size, s.cost));
        let mut best = u128::MAX;
        next.retain(|s| {
            if s.cost >= best {
                return false;
            }
            best = s.cost;
            true
        });
        if w.values.len() > 8 && next.len() > 32 {
            let last = next.len() - 1;
            next = (0..32).map(|i| next[i * last / 31].clone()).collect();
        }
        dp.push(next);
    }
    dp.pop().unwrap()
}

pub(super) fn budget(states: &[State], limit: usize) -> Option<&State> {
    states.iter().rev().find(|s| s.size <= limit)
}

// Enumerate paths without prefix pruning for small-instance cross-checks.
pub(super) fn exhaustive(bank: &Bank, w: &Weights) -> Vec<State> {
    fn visit(bank: &Bank, w: &Weights, end: usize) -> Vec<State> {
        if end == 0 {
            return vec![State::root(w)];
        }
        let mut paths = vec![];
        for &id in &bank.incoming[end] {
            let e = &bank.edges[id];
            for prior in visit(bank, w, e.start) {
                paths.push(prior.extend(id, e, w));
            }
        }
        paths
    }
    visit(bank, w, w.values.len())
}

pub(super) fn restriction(bank: &Bank, base: &State, mode: &str) -> Vec<bool> {
    let mut allowed = vec![false; bank.edges.len()];
    if mode == "partition" {
        // Freeze the minimum-size (then uniform cost) codec/base on each interval.
        for ids in &bank.incoming {
            for &id in ids {
                let edge = &bank.edges[id];
                let best = ids
                    .iter()
                    .filter(|&&i| bank.edges[i].start == edge.start)
                    .min_by_key(|&&i| {
                        let e = &bank.edges[i];
                        (e.group.inner.size(), e.costs.iter().sum::<usize>())
                    })
                    .unwrap();
                allowed[*best] = true;
            }
        }
    } else {
        for &id in &base.ids {
            let edge = &bank.edges[id];
            for &j in &bank.incoming[edge.start + edge.costs.len()] {
                let other = &bank.edges[j];
                allowed[j] = other.start == edge.start
                    && match mode {
                        "codec" => {
                            other.group.method() != Method::Delta
                                || other.group.base == edge.group.base
                        }
                        "reference" => other.group.method() == edge.group.method(),
                        _ => false,
                    };
            }
        }
    }
    allowed
}
