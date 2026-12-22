"""Run milestone workers from the repository root, never replacing earlier outputs."""
import csv
import hashlib
import random
import subprocess
import sys
from contextlib import ExitStack
from tempfile import TemporaryDirectory
from collections import defaultdict
from pathlib import Path

stage, dest = sys.argv[1:]
out = Path(dest)
out.mkdir()
binary = Path("experiments/target/release/aleapix-experiments")
groups = defaultdict(list)
for r in csv.DictReader(open("results/phase4/manifest.csv")):
    groups[r["group"]].append(r)
seeds = {r["group"]:r["seed"] for r in csv.DictReader(open("results/phase4/worker.csv"))}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def worker(mode, group, *args):
    rows = groups[group]
    root = Path("datasets/p31" if rows[0]["split"] not in ("confirmation", "scale") else "datasets/p4-confirm")
    if rows[0]["split"] in ("fresh","stress"):
        root=Path("datasets/p41")
    for r in rows:
        if digest(root / r["file"]) != r["pixel_sha256"]:
            raise ValueError(group)
    cmd = [binary, "phase41", mode, root, group, str(len(rows)), rows[0]["side"], "8", *args]
    return subprocess.check_output(cmd, text=True).strip().splitlines()


def run():
    if stage == "A":
        with (out/"oracle.csv").open("x") as f:
            print("group,original,expanded,old_min,new_min,checks,original_us,expanded_us",file=f)
            for g, rows in groups.items():
                if len(rows)==4:
                    print(g,*worker("validate",g),sep=",",file=f)
    elif stage == "B":
        with (out/"reference.csv").open("x") as f:
            print("group,scenario,method,n,base,prob,size,cap,base_cost,ec,spread,feasible,tried,full_us,limited_us",file=f)
            for g, rows in groups.items():
                if len(rows)<=8:
                    for line in worker("reference",g,seeds[g]):
                        print(g,line,sep=",",file=f)
    elif stage == "C":
        panel = ["development-photos-64","test-brightness-96","test-mixed-128","confirmation-mixed-2",
                 "development-duplicate-64","test-ui-128","scale-mixed-16","scale-mixed-32"]
        jobs = [(i,g,m) for i in range(3) for g in panel
                for m in ("original","aligned","aligned-drop","naive","retain","drop","prune")]
        random.Random(4103).shuffle(jobs)
        checks = {}
        with (out/"performance.csv").open("x") as f:
            print("trial,group,mode,minimum,size,ec,encode,build,search,pack,calls,hits,build_rss,search_rss,peak,parse,full,et,sha",file=f)
            for i,g,m in jobs:
                line, = worker("profile",g,m,seeds[g])
                print(i,g,line,sep=",",file=f,flush=True)
                family = m in ("original","aligned","aligned-drop")
                key = (g,family,m=="prune" and len(groups[g])>8)
                if checks.setdefault(key,line.split(",")[-1]) != line.split(",")[-1]:
                    raise ValueError((g,m,"layout changed"))
    elif stage in ("D","pilot"):
        if stage=="D":
            for r in csv.DictReader(open("datasets/p41/manifest.csv")):
                groups[r["group"]].append(r)
                seeds[r["group"]]=r["seed"]
        order=sorted(groups) if stage=="D" else ["development-photos-64","development-mixed-128","scale-mixed-16"]
        random.Random(4104).shuffle(order)
        with (out/"manifest.csv").open("x") as f:
            fields=list(next(iter(groups.values()))[0])
            writer=csv.DictWriter(f,fields+["license","seed"])
            writer.writeheader()
            for g in order:
                writer.writerows(dict(r,seed=seeds[g]) for r in groups[g])
        headers={
            "workers":"minimum,build,calls,hits,edges,peak",
            "samples":"scenario,weights,shuffled,stale,counts,ns",
            "choices":"scenario,method,pct,id,cost,search",
            "profiles":"id,size,metadata,layout,pack,parse,full,open,open_reads,open_seek,access,payload,reads,memory,file,seek",
            "cold":"method,id,index,open,total,bytes,reads,sha"
        }
        with ExitStack() as stack:
            files={k:stack.enter_context((out/(k+".csv")).open("x")) for k in headers}
            for k,f in files.items():
                print("group,"+headers[k],file=f)
            for g in order:
                with TemporaryDirectory() as d:
                    dest=Path(d,"case")
                    worker("panel",g,seeds[g],dest)
                    for k,f in files.items():
                        for line in (dest/k).read_text().splitlines():
                            print(g,line,sep=",",file=f)
                        f.flush()
    else:
        raise ValueError(stage)


def source_hashes():
    paths=sorted(Path("experiments/src").rglob("*.rs"))+[binary,Path(__file__),Path("experiments/prepare41.py"),Path("experiments/assets41.sha256"),Path("experiments/Cargo.toml"),Path("experiments/Cargo.lock")]
    return "".join(f"{digest(p)}  {p}\n" for p in paths)


snapshot=source_hashes()
(out/"sha256.txt").write_text(snapshot)
run()
if source_hashes()!=snapshot:
    raise RuntimeError("measurement source changed")
(out/"STATUS").write_text("complete\n")
