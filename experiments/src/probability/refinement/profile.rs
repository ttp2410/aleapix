use super::*;
use sha2::{Digest, Sha256};

pub(super) fn run(data: &[Vec<u8>], side: u32, max: usize, mode: &str, w: &Weights) -> Result<()> {
    let begin = Instant::now();
    let (bytes, minimum, build, search_us, pack, calls, hits, rss_build, rss_search) =
        if matches!(mode, "original" | "naive") {
            let (b, build) = timed(|| {
                if mode == "original" {
                    Bank::build(data, side)
                } else {
                    naive(data, side, max)
                }
            })?;
            let rss_build = peak_bytes()?;
            let ((min, p), s) = timed(|| {
                let states = search::frontier(&b, w, &vec![true; b.edges.len()]);
                let min = states[0].size;
                Ok((
                    min,
                    search::budget(&states, min * 105 / 100).unwrap().clone(),
                ))
            })?;
            let rss_search = peak_bytes()?;
            let (bytes, pack) = timed(|| Ok(b.pack(&p)))?;
            let calls = b
                .edges
                .iter()
                .map(|e| e.group.inner.payload_count())
                .sum::<usize>();
            (bytes, min, build, s, pack, calls, 0, rss_build, rss_search)
        } else {
            let (mut c, build) = timed(|| {
                Cache::build(
                    data,
                    side,
                    max,
                    mode.starts_with("aligned"),
                    !mode.ends_with("drop"),
                )
            })?;
            let rss_build = peak_bytes()?;
            let ((min, p), s) = timed(|| {
                let min = c.graph.minimum();
                let cap = min * 105 / 100;
                let width = if data.len() > 8 { 32 } else { 0 };
                let paths = c.graph.solve(
                    w,
                    if mode == "prune" { cap } else { usize::MAX },
                    width,
                    |_| true,
                );
                Ok((
                    min,
                    paths.into_iter().rev().find(|x| x.size <= cap).unwrap(),
                ))
            })?;
            let rss_search = peak_bytes()?;
            let (bytes, pack) = timed(|| c.pack(&p))?;
            (
                bytes, min, build, s, pack, c.calls, c.hits, rss_build, rss_search,
            )
        };
    let elapsed = begin.elapsed().as_secs_f64() * 1e6;
    let peak = peak_bytes()?;
    let (layout, parse) = timed(|| Layout::parse(&bytes))?;
    let (decoded, full) = timed(|| layout.full())?;
    assert_eq!(decoded, data);
    let mut ec = 0u128;
    let mut et = 0.;
    for (i, x) in data.iter().enumerate() {
        let (g, j) = layout.locate(i)?;
        ec += (g.access(j)?.0 + 1 + 5 * layout.0.len()) as u128 * w.values[i] as u128;
        let (d, t) = timed(|| layout.decode(i))?;
        assert_eq!(d, *x);
        et += t * w.values[i] as f64;
    }
    println!(
        "{mode},{minimum},{},{},{elapsed},{build},{search_us},{pack},{calls},{hits},{rss_build},{rss_search},{peak},{parse},{full},{},{:x}",
        bytes.len(),
        ec as f64 / w.total as f64,
        et / w.total as f64,
        Sha256::digest(bytes)
    );
    Ok(())
}
