"""Run one serial release worker per collection into a fresh directory."""
import csv
import hashlib
import random
import subprocess
import sys
import tempfile
from collections import defaultdict
from contextlib import ExitStack
from pathlib import Path

out = Path(sys.argv[1])
out.mkdir()
status = out / "STATUS"
status.write_text("incomplete\n")
binary = Path("experiments/target/release/aleapix-experiments")
headers = {
    "worker": "minimum,build_us,rss_bytes,edges,seed",
    "choices": "scenario,method,param,id,search_us,pack_us",
    "plans": "id,size,metadata,reference,groups,access,refs,frames,parse_us,full_us,times",
    "sampling": "scenario,weights,shuffled,stale,counts,ns",
}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def sources():
    paths = list(Path("experiments/src").rglob("*.rs"))
    paths += list(Path("experiments").glob("Cargo.*"))
    paths += [Path("experiments", name) for name in ("prepare4.py", "prepare31.py", "run4.py")]
    return "".join(f"{sha(p)}  {p}\n" for p in sorted(paths + [binary]))


def run():
    snapshot = sources()
    (out / "sha256.txt").write_text(snapshot)
    groups = defaultdict(list)
    owners = {}
    rows = []
    for manifest, root in [("results/phase3_1/manifest.csv", Path("datasets/p31")),
                           ("datasets/p4-confirm/manifest.csv", Path("datasets/p4-confirm"))]:
        for r in csv.DictReader(open(manifest)):
            if sha(root / r["file"]) != r["pixel_sha256"]:
                raise ValueError(r["file"])
            for field in ("pixel_sha256", "source_sha256", "source"):
                if owners.setdefault(r[field], r["split"]) != r["split"]:
                    raise ValueError(r[field])
            g = r["group"]
            if r["file"] != f"{g}-{len(groups[g])}.rgb" or int(r["index"]) != len(groups[g]):
                raise ValueError(g)
            groups[g].append((root, r["side"]))
            rows.append(r)
    with (out / "manifest.csv").open("w") as f:
        writer = csv.DictWriter(f, rows[0].keys())
        writer.writeheader()
        writer.writerows(rows)
    order = sorted(groups)
    random.Random(4001).shuffle(order)
    with ExitStack() as stack:
        files = {k: stack.enter_context((out / (k+".csv")).open("w")) for k in headers}
        for k, f in files.items():
            f.write("group," + headers[k] + "\n")
        for i, g in enumerate(order):
            (root, side), = set(groups[g])
            seed = str(41000 + i)
            with tempfile.TemporaryDirectory() as tmp:
                dest = Path(tmp, "run")
                subprocess.run([binary, "phase4", root, g, str(len(groups[g])), side, dest, seed], check=True)
                for k, f in files.items():
                    for line in (dest / k).read_text().splitlines():
                        f.write(g + "," + line + (","+seed if k == "worker" else "") + "\n")
                    f.flush()
    if sources() != snapshot:
        raise ValueError("source changed during run")


try:
    run()
except BaseException:
    status.write_text("failed\n")
    raise
status.write_text("complete\n")
