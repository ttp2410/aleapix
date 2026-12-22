"""Validate the raw Phase 3.1 results and derive collection and split summaries."""
from collections import defaultdict
import csv
import math
from pathlib import Path
from statistics import median
import sys

root = Path(sys.argv[1])


def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream))


def write(name, rows):
    with (root / name).open("w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=list(rows[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def stats(values, prefix):
    ordered = sorted(values)
    def rank(p):
        return ordered[math.ceil(len(values)*p)-1]
    return {prefix+"_median": median(ordered), prefix+"_p95": rank(.95),
            prefix+"_iqr": round(rank(.75)-rank(.25), 4)}


def percentage(a, b):
    return round(100*(a/b-1), 5)


assert (root / "status.txt").read_text().strip() == "success"
manifest = defaultdict(list)
for row in read(root / "manifest.csv"):
    manifest[row["group"]].append(row)
trials = defaultdict(list)
for row in read(root / "raw.csv"):
    trials[row["group"], row["mode"]].append(row)
assert len(trials) == 16*len(manifest)
historical = {(r["collection"], r["strategy"]): int(r["stored_bytes"])
              for r in read(root.parent / "phase3/summary.csv") if r["width"] == "8"}
summary = []
for (group, mode), rows in sorted(trials.items()):
    source = manifest[group][0]
    n, side = len(manifest[group]), int(source["side"])
    assert [int(r["trial"]) for r in rows] == list(range(1, 8))
    for field in ["bytes", "metadata", "reference", "groups", "sha256"]:
        assert len({r[field] for r in rows}) == 1
    single, access = [], []
    for row in rows:
        targets = [x.split(":") for x in row["singles"].split("|")]
        assert sorted(int(t[0]) for t in targets) == list(range(n))
        single.extend(float(t[1]) for t in targets)
        access.extend(int(t[2]) for t in targets)
    groups = rows[0]["groups"].split("|")
    members = [int(g.split(":")[0]) for g in groups]
    assert sum(members) == n
    start = 0
    meta = 0 if len(groups)==1 else 1+4*len(groups)
    for count, entry in zip(members, groups):
        method = entry.split(":")[1]
        chunks = 1 if method == "collective_zstd" else count
        if method == "deduplicated_zstd":
            chunks = len({x["pixel_sha256"] for x in manifest[group][start:start+count]})
            meta += 4*count
        meta += 24 + 8*(chunks+1)
        start += count
    assert meta == int(rows[0]["metadata"])
    def size(strategy):
        return int(trials[group, strategy][0]["bytes"])
    archive = size(mode)
    independent = min(size("png"), size("zstd"))
    oracle = size("oracle-all")
    whole = size("oracle")
    assert oracle <= archive and whole <= independent
    if mode in ("png","zstd","legacy","oracle") and source["split"] == "legacy":
        assert archive == historical[group, "heuristic" if mode=="legacy" else mode]
    record = dict(split=source["split"], group=group, category=source["category"],
                  side=side, count=n, mode=mode, groups=rows[0]["groups"], bytes=archive,
                  metadata=meta, reference=int(rows[0]["reference"]), ratio=round(n*side*side*3/archive,6),
                  best_independent=independent, oracle=oracle, whole_oracle=whole,
                  savings_pct=-percentage(archive, independent), gap_pct=percentage(archive, oracle),
                  vs_independent_pct=percentage(archive, independent),
                  hit=int(archive==oracle), whole_hit=int(archive==whole),
                  peak_rss=max(int(r["rss"]) for r in rows), access_B=round(sum(access)/len(access),3))
    for op in ("sampling","encode","parse","full"):
        record.update(stats([float(r[op]) for r in rows], op))
    record.update(stats(single,"single"))
    summary.append(record)
write("summary.csv",summary)


def aggregate(rows):
    size = sum(x["bytes"] for x in rows)
    best = sum(x["best_independent"] for x in rows)
    optimum = sum(x["oracle"] for x in rows)
    whole = sum(x["whole_oracle"] for x in rows)
    result = dict(cases=len(rows), bytes=size, independent=best, oracle=optimum,
                  savings=-percentage(size,best), gap=percentage(size,optimum),
                  whole_gap=percentage(size,whole), hits=sum(x["hit"] for x in rows),
                  whole_hits=sum(x["whole_hit"] for x in rows),
                  worst_gap=max(x["gap_pct"] for x in rows),
                  worst_vs_independent=max(x["vs_independent_pct"] for x in rows),
                  metadata=sum(x["metadata"] for x in rows),
                  peak_MiB=round(max(x["peak_rss"] for x in rows)/1048576,2),
                  retrieval_B=round(sum(x["access_B"]*x["count"] for x in rows)/sum(x["count"] for x in rows),2))
    raw = [r for x in rows for r in trials[x["group"],x["mode"]]]
    for op in ("sampling","encode","parse","full"):
        result.update(stats([float(r[op]) for r in raw], op))
    result.update(stats([float(t.split(":")[1]) for r in raw for t in r["singles"].split("|")],"single"))
    return result


aggregates=[]
for split in ("development","validation","test","legacy"):
    panel=[r for r in summary if r["split"]==split]
    for dimension in ("all","category","side","count"):
        cells=defaultdict(list)
        for row in panel:
            cells[row.get(dimension,"all"),row["mode"]].append(row)
        for (value,mode),rows in cells.items():
            aggregates.append(dict(split=split,dimension=dimension,value=value,mode=mode,**aggregate(rows)))
write("aggregates.csv",aggregates)
