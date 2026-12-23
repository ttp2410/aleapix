"""Supplementary reference ablation using the frozen practical panel."""
from pathlib import Path
import csv
import hashlib
import subprocess
import sys
from collections import defaultdict

root=Path(sys.argv[1])
out=root/"bases"
out.mkdir()
groups=defaultdict(list)
for row in csv.DictReader((root/"D/manifest.csv").open()):
    groups[row["group"]].append(row)
binary=Path("experiments/target/release/aleapix-experiments")
with (out/"raw.csv").open("x") as f:
    print("group,scenario,pct,uniform,reference,size,cap,uniform_layout,reference_layout",file=f)
    for g,v in groups.items():
        for r in v:
            if hashlib.sha256(Path("datasets/p42",r["file"]).read_bytes()).hexdigest()!=r["pixel_sha256"]:
                raise ValueError(g)
        cmd=[binary,"phase42","bases","datasets/p42",g,str(len(v)),v[0]["side"],v[0]["seed"]]
        for line in subprocess.check_output(cmd,text=True).splitlines():
            print(g,line,sep=",",file=f)
paths=[binary,Path("experiments/bases42.py"),*sorted(Path("experiments/src").rglob("*.rs"))]
(out/"sha256.txt").write_text("".join(f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p}\n" for p in paths))
(out/"STATUS").write_text("complete\n")
