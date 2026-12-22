"""Run one numbered milestone into a fresh directory from the repository root."""
import csv
import hashlib
import random
import subprocess
import sys
import tempfile
from collections import defaultdict
from pathlib import Path

stage, dest = sys.argv[1:]
out = Path(dest)
out.mkdir()
binary = Path("experiments/target/release/aleapix-experiments")
digest = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
groups = defaultdict(list)
for row in csv.DictReader(open("results/phase4_1/D/manifest.csv")):
    groups[row["group"]].append(row)
rng = random.Random(4201)
headers = {
    "deploy":"method,scenario,pattern,count,size,metadata,prob,minimum,ec,encode_us,peak,open_us,sample_us,lookup_us,decode_us,elapsed_us,bytes,reads,seeks,init_bytes,init_reads,p50,p95,rss",
    "memory":"pool,policy,status,input,scratch,payload,evictions,calls,recompress,build_us,search_us,pack_us,encode_us,peak,size,ec,verify_peak,sha",
    "audit":"scenario,pct,minimum,cap,uniform,aware,storage,independent,robust,winner,size,gate,selective,moved_uniform,moved_robust,groups,build_us,uniform_us,aware_us,ind_us,rank_us,screen_us",
}


def worker(g, mode, *args):
    rows = groups[g]
    x = rows[0]
    root = Path("datasets", {"fresh":"p41","stress":"p41","confirmation":"p4-confirm",
                "scale":"p4-confirm","practical":"p42"}.get(x["split"],"p31"))
    for i,r in enumerate(rows):
        if digest(root/f"{g}-{i}.rgb") != r["pixel_sha256"]:
            raise ValueError(g)
        if mode=="deploy" and args[0].startswith("source") and digest(root/f"{g}-{i}.src")!=r["original_sha"]:
            raise ValueError("wrong source")
    cmd = [binary,"phase42",mode,root,g,str(len(rows)),x["side"],x["seed"],*args]
    return subprocess.check_output(cmd,text=True).strip().splitlines()


def run(mode,jobs):
    with (out/(mode+".csv")).open("x") as f:
        header = "group,split,trial,"+headers[mode]
        print(header,file=f)
        for g,trial,args in jobs:
            for line in worker(g,mode,*args):
                row = f'{g},{groups[g][0]["split"]},{trial},{line}'
                if len(row.split(",")) != len(header.split(",")):
                    raise ValueError(row)
                print(row,file=f)
            f.flush()


def main():
    if stage in ("A","pilot"):
        names = list(groups) if stage=="A" else ["development-photos-64","scale-mixed-32"]
        rng.shuffle(names)
        run("audit",[(g,0,[]) for g in names])
    elif stage=="B":
        panel=["test-brightness-96","scale-mixed-32","fresh-scale128","fresh-near","fresh-large"]
        jobs=[(g,t,[m,"dual"]) for g in panel for t in range(2)
              for m in ("length","retain","16","32","64","128")]
        jobs.extend((g,t,["64",p]) for g in panel for t in range(2)
                    for p in ("aware","uniform","selective"))
        rng.shuffle(jobs)
        run("memory",jobs)
    elif stage in ("C","D","small"):
        names=["development-photos-64"]
        methods=["png","png-code","webp","rgb-zstd","zip","tar","uniform","aware","robust","selective","caller","sidecar"]
        if stage!="C":
            manifest=Path("datasets/p42/manifest.csv")
            (out/"manifest.csv").write_bytes(manifest.read_bytes())
            names=[]
            for r in csv.DictReader(manifest.open()):
                g=r["group"]
                if g not in names:
                    names.append(g)
                groups[g].append(r)
            if stage=="small":
                names=["trio-unrelated","trio-near"]
            methods+=["source","source-zip","source-tar"]
            headers["embedded-audit"]=headers["audit"]
            run("embedded-audit",[(g,0,[]) for g in names])
        jobs=[(g,t,m,s) for g in names for m in methods for s in ("uniform","first80")
              for t in range(3 if g.startswith("trio-") else 1)]
        rng.shuffle(jobs)
        with (out/"deploy.csv").open("x") as f,(out/"fresh.csv").open("x") as cold:
            header="group,trial,"+headers["deploy"]
            print(header,file=f)
            print("group,trial,scenario,index,elapsed_us,peak,sha",file=cold)
            for g,t,m,s in jobs:
                with tempfile.TemporaryDirectory() as d:
                    path=Path(d,"deploy")
                    scope="loops" if g.startswith("trio-") or stage=="C" or (t==0 and len(groups[g])==4 and int(groups[g][0]["side"])<=256) else "basic"
                    for line in worker(g,"deploy",m,s,path,scope):
                        row=f"{g},{t},{line}"
                        if len(row.split(","))!=len(header.split(",")):
                            raise ValueError(row)
                        print(row,file=f)
                    f.flush()
                    if m=="robust":
                        print(g,t,s,(path/"observation.csv").read_text().strip(),sep=",",file=cold)
    else:
        raise ValueError(stage)


paths = [binary,Path("experiments/Cargo.lock"),Path("experiments/Cargo.toml"),Path("experiments/run42.py")]
paths += sorted(Path("experiments/src").rglob("*.rs"))
(out/"sha256.txt").write_text("".join(f"{digest(p)}  {p}\n" for p in paths))
main()
(out/"STATUS").write_text("complete\n")
