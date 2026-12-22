"""Repeat Robust with both workers using Encoder::write_to."""
import csv,os,random,subprocess,sys
from pathlib import Path
names=["trio-unrelated","trio-similar","trio-near","trio-mixed","game-sprites","game-skins","ui-theme","products-variants","noise","burst-exposure","scale-128"]
groups={g:[] for g in names}
for r in csv.DictReader(open("results/phase4_2/D/manifest.csv")):
    if r["group"] in groups:groups[r["group"]].append(r)
jobs=[(g,m,t) for g in names for m in ("phase5","bounded") for t in range(2)]
random.Random(5102).shuffle(jobs)
with Path(sys.argv[1]).open("x") as f:
    print("mode,trial,group,profile,n,side,size,metadata,encode_us,open_us,indexed_us,random_us,verify_us,mean_payload,expected_bytes",file=f)
    for g,m,t in jobs:
        exe=os.environ.get("ALEAPIX_BASELINE","/tmp/aleapix-phase5-benchmark") if m=="phase5" else "target/release/examples/benchmark"
        rows=groups[g]
        line=subprocess.check_output([exe,"datasets/p42",g,str(len(rows)),rows[0]["side"],"robust"],text=True).strip()
        print(m,t,line,sep=",",file=f,flush=True)
