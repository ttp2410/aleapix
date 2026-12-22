"""Reweight indexed profiles, audit controls and export paired comparisons."""
import csv
import gzip
import math
import random
import sys
from collections import defaultdict
from pathlib import Path
from statistics import mean, median

root = Path(sys.argv[1])
if (root / "STATUS").read_text().strip() != "complete" or not __debug__:
    raise RuntimeError("requires complete run and enabled assertions")


def read(name):
    with (root / (name+".csv")).open() as f:
        yield from csv.DictReader(f)


def numbers(s, cast=int):
    return list(map(cast, s.split("|")))


def profile(p, w):
    total = sum(w)

    def expected(values):
        return sum(a*b for a, b in zip(values, w, strict=True))/total

    access = numbers(p["access"])
    times = [numbers(t, float) for t in p["times"].split("/")]
    assert all(len(t) == 5 for t in times)
    ordered = sorted((t, weight) for weight, ts in zip(w, times) for t in ts)

    def quantile(q):
        mass = 0
        for t, weight in ordered:
            mass += weight
            if mass*100 >= q*total*5:
                return t

    size = int(p["size"])
    assert max(access) <= size and int(p["metadata"])+int(p["reference"]) <= size
    return dict(size=size, metadata=int(p["metadata"]), reference=int(p["reference"]),
                ratio=raw/size, savings=1-size/raw, ec=expected(access),
                avg=mean(access), worst=max(access), refs=expected(numbers(p["refs"])),
                images=expected(numbers(p["frames"])), et=expected(list(map(mean, times))),
                p50=quantile(50), p95=quantile(95), parse=mean(numbers(p["parse_us"], float)),
                full=mean(numbers(p["full_us"], float)))


def export(name, rows):
    with (root / (name+".csv")).open("w") as f:
        writer = csv.DictWriter(f, rows[0])
        writer.writeheader()
        writer.writerows(rows)


workers = {r["group"]: r for r in read("worker")}
manifest = defaultdict(list)
for r in read("manifest"):
    manifest[r["group"]].append(r)
assert workers.keys() == manifest.keys()
plans = {(r["group"], r["id"]): r for r in read("plans")}

# Reconstruct serialized lengths from request costs and input identities.
for (g, _), plan in plans.items():
    groups = plan["groups"].split("|")
    directory = 1 + 5*len(groups)
    size = metadata = directory
    reference = start = 0
    access = numbers(plan["access"])
    refs = numbers(plan["refs"])
    images = numbers(plan["frames"])
    for spec in groups:
        width, codec, swap = spec.split(":")
        k, base = int(width), int(swap)
        end = start + k
        keys = [r["pixel_sha256"] for r in manifest[g][start:end]]
        dedup = codec == "deduplicated_zstd"
        collective = codec == "collective_zstd"
        delta = codec == "reference_delta"
        count = 1 if collective else len(set(keys)) if dedup else k
        header = 24 + 8*(count+1) + (4*k if dedup else 0)
        metadata += header
        chunks = [x-directory-header for x in access[start:end]]
        assert 0 <= base < k and (delta or base == 0)
        assert refs[start:end] == [int(delta and j != base) for j in range(k)]
        assert images[start:end] == [k if collective else 1+r for r in refs[start:end]]
        if collective:
            assert len(set(chunks)) == 1
            chunks = chunks[:1]
        if dedup:
            mapping = dict(zip(keys, chunks, strict=True))
            assert [mapping[x] for x in keys] == chunks
            chunks = list(mapping.values())
        if delta:
            reference += chunks[base]
            chunks = [x if j == base else x-chunks[base] for j, x in enumerate(chunks)]
        assert min(chunks) > 0
        size += header + sum(chunks)
        start = end
    assert start == len(manifest[g]) == len(access)
    assert (size, metadata, reference) == tuple(int(plan[k]) for k in ("size","metadata","reference"))

choices = defaultdict(dict)
for r in read("choices"):
    choices[r["group"], r["scenario"]][r["method"], int(r["param"])] = r
fixed = ["png", "zstd", "legacy", "legacy-adaptive", "refined-adaptive", "oracle-all", "storage"]
controls = ["uniform", "codec_uniform", "partition_uniform", "reference_uniform"]
checks = []
cases = []
fronts = []
output = gzip.open(root/"metrics.csv.gz", "wt")
writer = None
for sample in read("sampling"):
    g, scenario = sample["group"], sample["scenario"]
    split = manifest[g][0]["split"]
    w = numbers(sample["weights"])
    n = len(w)
    counts = numbers(sample["counts"])
    assert n == len(manifest[g]) and sum(counts) == 100000
    assert all(a or not b for a, b in zip(w, counts))
    errors = [abs(a/sum(w)-b/100000) for a, b in zip(w, counts)]
    checks.append(dict(group=g, scenario=scenario, n=n, max_error=max(errors),
                       tv=sum(errors)/2, ns=float(sample["ns"])))
    raw = n*3*int(manifest[g][0]["side"])**2
    minimum = int(workers[g]["minimum"])
    cache = {}
    static = choices[g, "fixed"]
    dynamic = choices[g, scenario]
    assert dynamic["lambda", 0]["id"] == static["storage", 0]["id"]

    def metric(r, pct):
        global writer
        key = (g, r["id"])
        if key not in cache:
            cache[key] = profile(plans[key], w)
        m = r["method"]
        cap = minimum*(100+pct)//100 if pct is not None else None
        cost = float(r["search_us"]) + float(r["pack_us"])
        if m not in fixed[:-1]:
            cost += float(workers[g]["build_us"])
        row = dict(split=split, group=g, scenario=scenario, method=m, param=r["param"],
                   cap=cap, feasible=None if cap is None else int(cache[key]["size"] <= cap),
                   id=r["id"], **cache[key], encode=cost)
        if writer is None:
            writer = csv.DictWriter(output, row)
            writer.writeheader()
        writer.writerow({k: round(v, 8) if isinstance(v, float) else v for k, v in row.items()})
        return row

    for (m, j), r in dynamic.items():
        if m in ("lambda", "frontier"):
            row = metric(r, None)
            if m == "frontier":
                fronts.append(row)
    for pct in (0, 1, 5, 10, 20):
        case = {m: metric(static[m, 0], pct) for m in fixed}
        case.update({m: metric(static[m, pct], pct) for m in controls})
        case["independent"] = min((case["png"], case["zstd"]), key=lambda r: r["size"])
        case["blind"] = min((r for r in case.values() if r["feasible"]), key=lambda r: r["ec"])
        for m in ["aware", "shuffled", "stale", "codec", "partition", "reference"] + (["exhaustive"] if n == 4 else []):
            case[m] = metric(dynamic[m, pct], pct)
            assert case[m]["feasible"]
        a = case["aware"]
        if n == 4:
            assert (a["size"], a["ec"]) == (case["exhaustive"]["size"], case["exhaustive"]["ec"])
        if scenario == "uniform":
            assert a["id"] == case["uniform"]["id"]
        if n <= 8:
            assert a["ec"] <= case["uniform"]["ec"]
        cases.append((split, g, scenario, pct, case))
output.close()
assert len(checks) == 9*len(workers)
epsilon = math.sqrt(math.log(40*sum(r["n"] for r in checks))/200000)
print("sampling", epsilon, max(r["max_error"] for r in checks), max(r["tv"] for r in checks),
      median(r["ns"] for r in checks))
assert max(r["max_error"] for r in checks) <= epsilon
export("calibration", checks)
print("layouts, pixel checks, exhaustive cases", len(plans),
      sum(6*(2*len(manifest[g])+1) for g, _ in plans), sum("exhaustive" in c for *_, c in cases))

rng = random.Random(402)
summary = []
for split in sorted({s for s, *_ in cases}):
    for pct in (0, 1, 5, 10, 20):
        selected = [(g, sc, c) for s, g, sc, p, c in cases if s == split and p == pct]
        for sc in ["pooled"] + sorted({x for _, x, _ in selected}):
            subset = [(g, c) for g, x, c in selected if x != "uniform" and sc == "pooled" or x == sc]
            for m in [*fixed, "independent", "blind", *controls, "shuffled", "stale", "codec", "partition", "reference", "aware"]:
                pairs = [(g, c[m], c["aware"]) for g, c in subset if c[m]["feasible"]]
                stats = dict(split=split, pct=pct, scenario=sc, method=m, eligible=len(pairs), total=len(subset))
                lo = hi = gain = None
                if pairs:
                    stats.update({k: mean(b[k] for _, b, _ in pairs) for k in
                                  ("size","metadata","ec","avg","worst","refs","images","et","p50","p95","encode","parse","full")})
                    gain = 100*(1-sum(a["ec"] for _, _, a in pairs)/sum(b["ec"] for _, b, _ in pairs))
                    if sc == "pooled" and m in ("blind", "uniform"):
                        clusters = defaultdict(lambda: [0, 0])
                        for g, b, a in pairs:
                            clusters[g][0] += a["ec"]
                            clusters[g][1] += b["ec"]
                        pool = list(clusters.values())
                        boot = []
                        for _ in range(2000):
                            x, y = zip(*rng.choices(pool, k=len(pool)))
                            boot.append(100*(1-sum(x)/sum(y)))
                        boot.sort()
                        lo, hi = boot[49], boot[1949]
                stats.update(gain=gain, low=lo, high=hi)
                summary.append({k: round(v, 5) if isinstance(v, float) else v for k, v in stats.items()})
summary.sort(key=lambda r: -len(r))
export("summary", summary)

import matplotlib.pyplot as plt

by_group = defaultdict(list)
for row in fronts:
    if row["split"] == "confirmation" and row["scenario"] == "zipf2":
        by_group[row["group"]].append(row)
group = max(sorted(by_group), key=lambda g: len(by_group[g]))
fig, axes = plt.subplots(1, 3, figsize=(12, 4), layout="constrained")
for ax, key, label in zip(axes, ["ec", "et", "encode"], ["Expected bytes", "Expected decode (µs)", "Attributed encode (µs)"]):
    points = sorted((r["size"], r[key]) for r in by_group[group])
    ax.scatter(*zip(*points), color="#d87530")
    envelope = []
    for x, y in points:
        if not envelope or y < envelope[-1][1]:
            envelope.append((x, y))
    ax.step(*zip(*envelope), where="post", color="#126664")
    ax.set(xlabel="Archive bytes", ylabel=label)
    ax.ticklabel_format(useOffset=False)
    ax.tick_params(axis="x", labelrotation=25)
fig.suptitle(group + " · Zipf 2 · observed minima among byte-frontier layouts")
fig.savefig(root/"frontier.png", dpi=160)

fig, axes = plt.subplots(1, 2, figsize=(10, 4), layout="constrained")
for ax, split in zip(axes, ["test", "confirmation"]):
    for method, color in zip(["aware", "uniform", "blind", "storage"],
                             ["#126664", "#d87530", "#584492", "#677582"]):
        rows = [r for r in summary if r["split"] == split and r["scenario"] == "pooled"
                and r["method"] == method]
        ax.plot([r["pct"] for r in rows], [r["ec"]/1000 for r in rows], "o-",
                color=color, label=method, alpha=0.85)
    ax.set(xlabel="Storage allowance (%)", ylabel="Expected kB per request", title=split.title())
    ax.legend()
fig.savefig(root/"budgets.png", dpi=160)
