use super::*;
use sha2::{Digest, Sha256};

pub(super) fn run(data: &[Vec<u8>], side: u32, seed: u64, mode: &str, policy: &str) -> Result<()> {
    let limit = match mode {
        "retain" => usize::MAX,
        "length" => 0,
        "16" | "32" | "64" | "128" => mode.parse::<usize>()? << 20,
        _ => return Err("unknown pool".into()),
    };
    let input = data.len() * data[0].len();
    let reserve = data.len().min(8) * data[0].len();
    if limit > 0 && limit < reserve {
        println!(
            "{mode},{policy},scratch_exceeds_pool,{input},{reserve},0,0,0,0,0,0,0,0,0,0,0,0,-"
        );
        return Ok(());
    }
    let cases = bench::workloads(data.len(), seed)?;
    let w = &cases[3].1;
    let t = Instant::now();
    let (mut c, build) = timed(|| Cache::limited(data, side, 8, false, limit))?;
    let g = &c.graph;
    let ((p, cost), search) = timed(|| {
        let min = g.minimum();
        let cap = min * 105 / 100;
        let top = min * 120 / 100;
        let uniform = if policy == "aware" {
            vec![]
        } else {
            solve(g, &cases[0].1, top, false)
        };
        let u = pick(&uniform, cap);
        let need = match policy {
            "dual" | "aware" => true,
            "uniform" => false,
            "selective" => screen(g, w, u.unwrap()),
            _ => return Err("unknown policy".into()),
        };
        let aware = if need {
            solve(g, w, top, false)
        } else {
            vec![]
        };
        let a = pick(&aware, cap);
        let ind = if policy == "dual" {
            solve(g, &cases[0].1, top, true)
        } else {
            vec![]
        };
        let p = if policy == "dual" {
            choose(g, w, cap, &[u, a, uniform.first(), ind.first()])
                .unwrap()
                .1
        } else {
            a.or(u).unwrap()
        };
        let cost = numerator(g, w, p);
        Ok((
            PathCost {
                size: p.size,
                cost,
                ids: p.ids.clone(),
            },
            cost as f64 / w.total as f64,
        ))
    })?;
    let calls = c.calls;
    let (bytes, pack) = timed(|| c.pack(&p))?;
    let elapsed = t.elapsed().as_secs_f64() * 1e6;
    let peak = peak_bytes()?;
    verify(&c.graph, w, &p, &bytes, data)?;
    println!(
        "{mode},{policy},ok,{input},{},{},{},{calls},{},{build},{search},{pack},{elapsed},{peak},{},{cost},{},{:x}",
        c.scratch_bytes,
        c.peak_payload,
        c.evicted,
        c.calls - calls,
        bytes.len(),
        peak_bytes()?,
        Sha256::digest(bytes)
    );
    Ok(())
}

#[test]
fn evict_and_reconstruct() -> Result<()> {
    let data = (0..4).map(|i| vec![i; 12288]).collect::<Vec<_>>();
    assert!(Cache::limited(&data, 64, 4, false, 1).is_err());
    let mut c = Cache::limited(&data, 64, 4, false, 4 * 12288 + 200)?;
    assert!(c.evicted > 0);
    let w = Weights::new(vec![1, 0, 2, 1])?;
    let p = &solve(&c.graph, &w, usize::MAX, false)[0];
    let mut full = Cache::build(&data, 64, 4, false, true)?;
    let calls = c.calls;
    assert_eq!(c.pack(p)?, full.pack(p)?);
    for (id, e) in full
        .graph
        .edges
        .iter()
        .enumerate()
        .map(|(id, e)| (id, e.size))
        .collect::<Vec<_>>()
    {
        let one = PathCost {
            size: 1 + e,
            cost: 0,
            ids: vec![id],
        };
        assert_eq!(c.pack(&one)?, full.pack(&one)?);
    }
    assert!(c.calls > calls);
    Ok(())
}
