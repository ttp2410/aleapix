"""Summarize matched trial counts and distributions."""
from pathlib import Path
import csv, math, statistics as st, sys
from collections import defaultdict
root=Path(sys.argv[1])
assert (root/"STATUS").read_text().strip()=="complete"
rows=list(csv.DictReader((root/"raw.csv").open()))
groups=defaultdict(list)
for r in rows:groups[r["mode"],r["profile"],r["budget"]].append(r)
with (root/"summary.csv").open("w") as f:
    writer=csv.writer(f);writer.writerow(["mode","profile","budget","trials","encode_median_us","encode_p95_us","encode_sd_us","size_median","open_median_us","indexed_median_us","random_median_us","verify_median_us","rss_median"])
    for (m,p,b),v in sorted(groups.items()):
        e=sorted(float(x["encode_us"]) for x in v)
        writer.writerow([m,p,b,len(v),st.median(e),e[math.ceil(.95*len(e))-1],st.stdev(e),*[st.median(float(x[k]) for x in v) for k in ("size","open_us","indexed_us","random_us","verify_us","rss")]])
old={(r["group"],r["profile"],r["trial"]):r for r in rows if r["mode"]=="phase5"}
for r in rows:
    if r["mode"] in ("bounded","retain","disabled","length"):
        a=old[r["group"],r["profile"],r["trial"]]
        assert r["size"]==a["size"] and abs(float(r["expected_bytes"])-float(a["expected_bytes"]))<1e-8
