mod adaptive;
mod codec;
mod dataset;
mod probability;
mod refine;

use codec::{Archive, Method};
use dataset::{COUNT, Collection, PIXEL_BYTES, Result};
use sha2::{Digest, Sha256};
use std::{fmt::Write as _, fs, hint::black_box, path::Path, time::Instant};

const TRIALS: usize = 31;
const ORDER_SEED: u64 = 0x416c65615f323031;

// SplitMix64 with Fisher-Yates; the order is independent of system RNG state.
fn shuffle<T>(items: &mut [T], state: &mut u64) {
    for index in (1..items.len()).rev() {
        *state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut value = *state;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
        value ^= value >> 31;
        items.swap(index, (value % (index as u64 + 1)) as usize);
    }
}

fn timed<T>(operation: impl FnOnce() -> Result<T>) -> Result<(T, f64)> {
    let start = Instant::now();
    let output = black_box(operation()?);
    Ok((output, start.elapsed().as_secs_f64() * 1_000_000.0))
}

fn percentile(values: &[f64], fraction: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted[((fraction * sorted.len() as f64).ceil() as usize).saturating_sub(1)]
}

#[derive(Debug, PartialEq, Eq)]
struct Storage {
    size: usize,
    metadata: usize,
    reference: usize,
    payload_count: usize,
    access: Vec<(usize, usize, usize)>,
}

impl Storage {
    fn read(archive: &Archive) -> Result<Self> {
        Ok(Self {
            size: archive.size(),
            metadata: archive.metadata_size(),
            reference: archive.reference_size(),
            payload_count: archive.payload_count(),
            access: (0..COUNT)
                .map(|i| archive.retrieval_cost(i))
                .collect::<Result<_>>()?,
        })
    }
}

#[derive(Default)]
struct Samples {
    storage: Option<Storage>,
    encode: Vec<f64>,
    full: Vec<f64>,
    single: [Vec<f64>; COUNT],
}

struct Trial<'a> {
    collection: &'a Collection,
    method: Method,
    round: usize,
    sequence: usize,
}

impl Trial<'_> {
    fn record(
        &self,
        csv: &mut String,
        operation: &str,
        index: &str,
        order: usize,
        value: f64,
    ) -> Result<()> {
        if self.round > 0 {
            writeln!(
                csv,
                "{},{},{operation},{index},{},{},{order},{value:.3}",
                self.collection.name,
                self.method.name(),
                self.round,
                self.sequence
            )?;
        }
        Ok(())
    }

    fn measure(&self, samples: &mut Samples, csv: &mut String, state: &mut u64) -> Result<()> {
        let (archive, encode) = timed(|| self.method.encode(self.collection))?;
        let storage = Storage::read(&archive)?;
        if let Some(previous) = &samples.storage {
            if *previous != storage {
                return Err("archive storage changed between repetitions".into());
            }
        } else {
            samples.storage = Some(storage);
        }
        let (decoded, full) = timed(|| archive.decode_all())?;
        if decoded != self.collection.pixels {
            return Err("full reconstruction mismatch".into());
        }
        drop(decoded);
        if self.round > 0 {
            samples.encode.push(encode);
            samples.full.push(full);
        }
        self.record(csv, "encode", "", 0, encode)?;
        self.record(csv, "decode_all", "", 1, full)?;
        let mut indices: Vec<_> = (0..COUNT).collect();
        shuffle(&mut indices, state);
        for (order, index) in indices.into_iter().enumerate() {
            let (pixels, elapsed) = timed(|| archive.decode_one(index))?;
            if pixels != self.collection.pixels[index] {
                return Err(format!("image {index} reconstruction mismatch").into());
            }
            if self.round > 0 {
                samples.single[index].push(elapsed);
            }
            self.record(csv, "decode_one", &index.to_string(), order + 2, elapsed)?;
        }
        Ok(())
    }
}

fn storage(samples: &Samples) -> &Storage {
    samples.storage.as_ref().unwrap()
}
fn savings(size: usize, baseline: usize) -> f64 {
    100.0 * (1.0 - size as f64 / baseline as f64)
}

fn write_reports(
    output: &Path,
    collections: &[Collection],
    measurements: &[Samples],
    timings: &str,
) -> Result<()> {
    let mut summary = String::from(
        "collection,method,image_count,raw_pixel_bytes,original_file_bytes,stored_bytes,metadata_bytes,reference_bytes,payload_count,compression_ratio,savings_vs_original_pct,savings_vs_independent_pct,savings_vs_independent_zstd_pct,encode_median_us,encode_p95_us,decode_all_median_us,decode_all_p95_us,decode_one_median_us,decode_one_p95_us,mean_retrieval_bytes,max_additional_references,exact_images,expected_images,status\n",
    );
    let mut individual = String::from(
        "collection,method,image_index,logical_retrieval_bytes,additional_references,images_processed,median_us,p95_us,exact\n",
    );
    let mut report = format!(
        "# Phase 2.1 baseline refinement\n\n{TRIALS} measured rounds plus one warm-up, shuffled case and target order (seed `{ORDER_SEED:#018x}`). All reconstruction checks passed. Timings use in-memory wall-clock microseconds. Savings use Independent Zstandard unless stated otherwise. Original encoding measures packaging source PNGs.\n\n| Collection | Method | Stored bytes | Metadata bytes | Ratio | Savings vs Independent Zstd | Encode median (µs) | Full decode median (µs) | Single decode median (µs) | Single p95 (µs) | Mean retrieval bytes |\n| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n"
    );
    for (group, collection) in collections.iter().enumerate() {
        let start = group * Method::ALL.len();
        let original = storage(&measurements[start]).size;
        let independent = storage(&measurements[start + Method::Independent as usize]).size;
        let independent_zstd =
            storage(&measurements[start + Method::IndependentZstd as usize]).size;
        let original_files: usize = collection.sources.iter().map(Vec::len).sum();
        let raw = COUNT * PIXEL_BYTES;
        for (method, samples) in Method::ALL
            .iter()
            .zip(&measurements[start..start + Method::ALL.len()])
        {
            let s = storage(samples);
            let mut pooled = Vec::new();
            for (index, times) in samples.single.iter().enumerate() {
                let (bytes, refs, processed) = s.access[index];
                writeln!(
                    individual,
                    "{},{},{index},{bytes},{refs},{processed},{:.3},{:.3},true",
                    collection.name,
                    method.name(),
                    percentile(times, 0.5),
                    percentile(times, 0.95)
                )?;
                pooled.extend_from_slice(times);
            }
            let mean_access = s.access.iter().map(|a| a.0).sum::<usize>() as f64 / COUNT as f64;
            let max_refs = s.access.iter().map(|a| a.1).max().unwrap();
            let ratio = raw as f64 / s.size as f64;
            let against_zstd = savings(s.size, independent_zstd);
            let encode = percentile(&samples.encode, 0.5);
            let full = percentile(&samples.full, 0.5);
            let single = percentile(&pooled, 0.5);
            let single_p95 = percentile(&pooled, 0.95);
            writeln!(
                summary,
                "{},{},{COUNT},{raw},{original_files},{},{},{},{},{ratio:.6},{:.4},{:.4},{against_zstd:.4},{encode:.3},{:.3},{full:.3},{:.3},{single:.3},{single_p95:.3},{mean_access:.2},{max_refs},{COUNT},{COUNT},ok",
                collection.name,
                method.name(),
                s.size,
                s.metadata,
                s.reference,
                s.payload_count,
                savings(s.size, original),
                savings(s.size, independent),
                percentile(&samples.encode, 0.95),
                percentile(&samples.full, 0.95)
            )?;
            writeln!(
                report,
                "| {} | {} | {} | {} | {ratio:.3} | {against_zstd:.2}% | {encode:.1} | {full:.1} | {single:.1} | {single_p95:.1} | {mean_access:.0} |",
                collection.name,
                method.name(),
                s.size,
                s.metadata
            )?;
        }
    }
    report.push_str("\nAll negative savings and larger-than-raw representations are retained above and in the CSV. See `source-digests.tsv`, `run-config.txt`, `dataset-manifest.csv`, `assets.tsv`, `individual.csv` and `timings.csv` for provenance and raw measurements.\n");
    fs::write(output.join("summary.csv"), summary)?;
    fs::write(output.join("individual.csv"), individual)?;
    fs::write(output.join("timings.csv"), timings)?;
    fs::write(output.join("report.md"), report)?;
    Ok(())
}

fn source_digests() -> String {
    let mut manifest = String::from("file\tsha256\n");
    for (name, bytes) in [
        ("Cargo.toml", include_bytes!("../Cargo.toml").as_slice()),
        ("Cargo.lock", include_bytes!("../Cargo.lock").as_slice()),
        ("assets.tsv", include_bytes!("../assets.tsv").as_slice()),
        ("src/codec.rs", include_bytes!("codec.rs").as_slice()),
        ("src/dataset.rs", include_bytes!("dataset.rs").as_slice()),
        ("src/main.rs", include_bytes!("main.rs").as_slice()),
    ] {
        writeln!(manifest, "{name}\t{:x}", Sha256::digest(bytes)).unwrap();
    }
    manifest
}

fn benchmark(dataset_root: &Path, output: &Path) -> Result<()> {
    let collections = dataset::load(dataset_root)?;
    let cases = collections.len() * Method::ALL.len();
    let mut measurements: Vec<_> = (0..cases).map(|_| Samples::default()).collect();
    let mut timings = String::from(
        "collection,method,operation,image_index,trial,case_order,operation_order,elapsed_us\n",
    );
    let mut state = ORDER_SEED;
    for round in 0..=TRIALS {
        let mut order: Vec<_> = (0..cases).collect();
        shuffle(&mut order, &mut state);
        eprintln!("Round {round}/{TRIALS} (0 = warm-up), {cases} cases");
        for (sequence, case) in order.into_iter().enumerate() {
            let collection = &collections[case / Method::ALL.len()];
            let method = Method::ALL[case % Method::ALL.len()];
            let trial = Trial {
                collection,
                method,
                round,
                sequence,
            };
            trial
                .measure(&mut measurements[case], &mut timings, &mut state)
                .map_err(|error| {
                    format!("round {round}, {}/{method:?}: {error}", collection.name)
                })?;
        }
    }
    write_reports(output, &collections, &measurements, &timings)?;
    fs::copy(
        dataset_root.join("manifest.csv"),
        output.join("dataset-manifest.csv"),
    )?;
    fs::write(output.join("assets.tsv"), include_bytes!("../assets.tsv"))?;
    let digests = source_digests();
    fs::write(output.join("source-digests.tsv"), &digests)?;
    let executable = fs::read(std::env::current_exe()?)?;
    fs::write(
        output.join("run-config.txt"),
        format!(
            "trials={TRIALS}\nwarmups=1\norder_seed={ORDER_SEED:#018x}\ncollections={}\nmethods={}\nzstd_level={}\nsource_manifest_sha256={:x}\nexecutable_sha256={:x}\nbuild_profile={}\n",
            collections.len(),
            Method::ALL.len(),
            codec::LEVEL,
            Sha256::digest(digests.as_bytes()),
            Sha256::digest(executable),
            if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            }
        ),
    )?;
    Ok(())
}

// Run directories are immutable: refuse to reuse an existing directory. A success
// status is written only after every measurement and artifact has been published.
fn run(dataset_root: &Path, output: &Path) -> Result<()> {
    fs::create_dir(output).map_err(|error| {
        format!(
            "cannot create fresh result directory {}: {error}",
            output.display()
        )
    })?;
    fs::write(output.join("status.txt"), "running\n")?;
    match benchmark(dataset_root, output) {
        Ok(()) => {
            fs::write(output.join("status.tmp"), "success\n")?;
            fs::rename(output.join("status.tmp"), output.join("status.txt"))?;
            Ok(())
        }
        Err(error) => {
            fs::write(output.join("failure.txt"), format!("{error}\n"))?;
            fs::write(output.join("status.txt"), "failed\n")?;
            Err(error)
        }
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd,rest @ ..] if cmd=="phase42"=> probability::refinement::practical::run(rest),
        [cmd,rest @ ..] if cmd=="phase41"=> probability::refinement::run(rest),
        [cmd,rest @ ..] if cmd=="phase4"=> probability::run(rest),
        [cmd,root,group,n,side,mode] if cmd=="phase31"=>refine::worker(Path::new(root),group,n.parse()?,side.parse()?,mode),
        [cmd,root,assets] if cmd=="prepare-held" => dataset::prepare_held(Path::new(root), Path::new(assets)),
        [cmd, root, group, selector, width] if cmd == "phase3" => adaptive::measure(Path::new(root),group, selector,width.parse()?),
        [command, root, assets] if command == "prepare" => dataset::prepare(Path::new(root), Some(Path::new(assets))),
        [command, root] if command == "prepare" => dataset::prepare(Path::new(root), None),
        [command, root, output] if command == "run" => run(Path::new(root), Path::new(output)),
        _ => Err("usage: aleapix-experiments prepare <new-dataset-dir> [asset-dir] | run <dataset-dir> <new-results-dir>".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_run_and_existing_report_are_not_success() {
        let root = std::env::temp_dir().join(format!("aleapix-run-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let missing = root.join("missing");
        let first = root.join("first");
        assert!(run(&missing, &first).is_err());
        assert_eq!(
            fs::read_to_string(first.join("status.txt")).unwrap(),
            "failed\n"
        );
        assert!(!first.join("summary.csv").exists());
        let existing = root.join("existing");
        fs::create_dir(&existing).unwrap();
        fs::write(existing.join("status.txt"), "success\n").unwrap();
        fs::write(existing.join("summary.csv"), "old results\n").unwrap();
        assert!(run(&missing, &existing).is_err());
        assert_eq!(
            fs::read_to_string(existing.join("summary.csv")).unwrap(),
            "old results\n"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn shuffle_reproducible_and_permutation() {
        let mut a: Vec<_> = (0..60).collect();
        let mut b = a.clone();
        let mut seed_a = ORDER_SEED;
        let mut seed_b = ORDER_SEED;
        shuffle(&mut a, &mut seed_a);
        shuffle(&mut b, &mut seed_b);
        assert_eq!(a, b);
        assert_ne!(a, (0..60).collect::<Vec<_>>());
        a.sort_unstable();
        assert_eq!(a, (0..60).collect::<Vec<_>>());
    }
}
