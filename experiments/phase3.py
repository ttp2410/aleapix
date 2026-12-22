"""Run one isolated Rust process per collection, layout and strategy."""
import csv
import hashlib
import math
from pathlib import Path
import random
import subprocess
import sys

PACKAGE = Path(__file__).resolve().parent
BINARY = PACKAGE / "target/release/aleapix-experiments"
SEED = 0x414C455033
METHODS = ["independent_png", "independent_zstd", "collective_zstd",
           "reference_delta", "deduplicated_zstd"]


def write_csv(path, records):
    with path.open("w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=list(records[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(records)


def percentile(values, fraction):
    return sorted(values)[math.ceil(len(values) * fraction) - 1]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(existing, held, out):
    sources = sorted((PACKAGE / "src").glob("*.rs")) + [
        PACKAGE / name for name in ("Cargo.toml", "Cargo.lock", "assets.tsv",
                                    "heldout.tsv", "fetch_assets.py", "phase3.py")]
    provenance = "".join(f"{digest(p)}  {p.relative_to(PACKAGE)}\n" for p in sources)
    (out / "sources.sha256").write_text(provenance)
    (out / "binary.sha256").write_text(digest(BINARY) + "\n")
    jobs = []
    seen = set()
    for split, root, count in [("existing", existing, 10), ("held", held, 3)]:
        manifest = root / "manifest.csv"
        (out / f"{split}.csv").write_bytes(manifest.read_bytes())
        with manifest.open() as stream:
            rows = list(csv.DictReader(stream))
        names = sorted({r["collection"] for r in rows})
        hashes = {r["pixel_sha256"] for r in rows}
        if seen & hashes or len(names) != count or len(rows) != count * 8:
            raise ValueError("split overlap or invalid dataset membership")
        seen.update(hashes)
        for name in names:
            for width in (8, 4, 2):
                for mode in (["png", "zstd"] if width == 8 else []) + ["oracle", "heuristic"]:
                    jobs.append((split, root, name, width, mode))
    random.Random(SEED).shuffle(jobs)
    summary, raw, individual = [], [], []
    for sequence, (split, root, name, width, mode) in enumerate(jobs):
        print(sequence + 1, len(jobs), name, width, mode, flush=True)
        process = subprocess.run([BINARY, "phase3", root, name, mode, str(width)],
                                 check=True, stdout=subprocess.PIPE, text=True)
        key = dict(split=split, collection=name, width=width, strategy=mode)
        samples = [[] for _ in range(8)]
        enc, dec, peaks = [], [], []
        for row in csv.reader(process.stdout.splitlines()):
            trial, size, metadata, reference, choices, candidates, encode, full, singles, rss = row
            enc.append(float(encode))
            dec.append(float(full))
            peaks.append(int(rss))
            for order, item in enumerate(singles.split("|")):
                i, elapsed, cost, refs, processed = item.split(":")
                samples[int(i)].append(float(elapsed))
                raw.append(dict(**key, case_order=sequence, trial=trial, encode_us=encode,
                                full_us=full, order=order, image=i, single_us=elapsed))
                if trial == "1":
                    individual.append(dict(**key, image=i, logical_bytes=int(cost),
                                           references=refs, images_processed=processed))
        if len(enc) != 31 or any(len(v) != 31 for v in samples) or min(peaks) <= 0:
            raise ValueError("incomplete measurements")
        for entry in individual[-8:]:
            times = samples[int(entry["image"])]
            entry.update(median_us=percentile(times, .5), p95_us=percentile(times, .95))
        if mode == "oracle":
            minimum = 0
            for costs, choice in zip(candidates.split("|"), choices.split("|"), strict=True):
                sizes = list(map(int, costs.split("/")))
                if len(sizes) != 5 or sizes[METHODS.index(choice)] != min(sizes):
                    raise ValueError("incorrect exhaustive selection")
                minimum += min(sizes)
            if minimum + (0 if width == 8 else 1 + 32 // width) != int(size):
                raise ValueError("incorrect layout size")
        pooled = sum(samples, [])
        summary.append(dict(**key, stored_bytes=int(size), metadata_bytes=metadata,
                            reference_bytes=reference, choices=choices, group_costs=candidates,
                            encode_us=percentile(enc, .5), full_us=percentile(dec, .5),
                            single_us=percentile(pooled, .5), single_p95_us=percentile(pooled, .95),
                            mean_access_bytes=sum(v["logical_bytes"] for v in individual[-8:]) / 8,
                            peak_rss_bytes=max(peaks)))
    for entry in summary:
        group = [x for x in summary if x["collection"] == entry["collection"]]
        independent = min(x["stored_bytes"] for x in group if x["strategy"] in ("png", "zstd"))
        oracle = next(x["stored_bytes"] for x in group if x["strategy"] == "oracle"
                      and x["width"] == entry["width"])
        size = entry["stored_bytes"]
        if size < oracle:
            raise ValueError("size below oracle")
        entry.update(best_independent_bytes=independent, oracle_bytes=oracle,
                     savings_pct=round(100 * (1 - size / independent), 5),
                     oracle_gap_pct=round(100 * (size / oracle - 1), 5))
    write_csv(out / "summary.csv", summary)
    write_csv(out / "timings.csv", raw)
    write_csv(out / "individual.csv", individual)


if __name__ == "__main__":
    existing, held, out = map(Path, sys.argv[1:])
    out.mkdir()
    status = out / "status.txt"
    status.write_text("running\n")
    try:
        run(existing, held, out)
    except Exception as error:
        status.write_text(f"failed\n{error}\n")
        raise
    status.write_text("success\n")
