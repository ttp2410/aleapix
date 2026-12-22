"""Measure a frozen subset and join the original Phase 4.2 first80 comparisons."""
import csv
import subprocess
import random
from pathlib import Path
import sys
import hashlib
from collections import defaultdict

out=Path(sys.argv[1])
out.mkdir()
groups=defaultdict(list)
for r in csv.DictReader(open("results/phase4_2/D/manifest.csv")):
    groups[r["group"]].append(r)
names=["trio-unrelated","trio-similar","trio-near","trio-mixed","game-sprites","game-skins","ui-theme","products-variants","noise","burst-exposure","scale-128"]
jobs=[(g,p,t) for g in names for p in ["fast","balanced","compact","aware","robust"] for t in range(2)]
random.Random(5100).shuffle(jobs)
binary=Path("target/release/examples/benchmark")
with (out/"raw.csv").open("x") as f:
    print("trial,group,profile,n,side,size,metadata,encode_us,open_us,indexed_us,random_us,verify_us,mean_payload,expected_bytes",file=f)
    for g,p,t in jobs:
        rows=groups[g]
        for r in rows:
            assert hashlib.sha256(Path("datasets/p42",r["file"]).read_bytes()).hexdigest()==r["pixel_sha256"]
        cmd=[binary,"datasets/p42",g,str(len(rows)),rows[0]["side"],p]
        line=subprocess.check_output(cmd,text=True).strip()
        print(t,line,sep=",",file=f,flush=True)
with (out/"historical.csv").open("x") as f:
    rows=[r for r in csv.DictReader(open("results/phase4_2/measurements.csv")) if r["group"] in names and r["scenario"]=="first80" and r["pattern"]=="once"]
    writer=csv.DictWriter(f,rows[0]);writer.writeheader();writer.writerows(rows)
paths=[Path("Cargo.lock"),binary,*sorted(Path("crates").rglob("*.rs"))]
(out/"sha256.txt").write_text("".join(f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p}\n" for p in paths))
(out/"STATUS").write_text("complete\n")
