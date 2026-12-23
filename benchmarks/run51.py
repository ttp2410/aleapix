"""Matched isolated benchmark workers on frozen practical collections."""
import csv,subprocess,random,hashlib,sys,os
from pathlib import Path
from collections import defaultdict
out=Path(sys.argv[1]);out.mkdir()
groups=defaultdict(list)
for r in csv.DictReader(open("results/phase4_2/D/manifest.csv")):groups[r["group"]].append(r)
names=["trio-unrelated","trio-similar","trio-near","trio-mixed","game-sprites","game-skins","ui-theme","products-variants","noise","burst-exposure","scale-128"]
jobs=[]
for g in names:
    for p in ("fast","balanced","compact","aware","robust"):
        for mode in ("phase5","bounded","webp"):
            for t in range(2):jobs.append((g,p,mode,64,t))
for g in ("trio-near","burst-exposure","scale-128"):
    for mode,budget in [("disabled",64),("length",64),("retain",64),("bounded",16),("bounded",32),("bounded",128)]:
        for t in range(2):jobs.append((g,"robust",mode,budget,t))
random.Random(5101).shuffle(jobs)
worker="""import subprocess,resource,sys
p=subprocess.run(sys.argv[1:],text=True,capture_output=True)
print(p.stdout.strip())
print(p.stderr.strip())
print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)
sys.exit(p.returncode)
"""
with (out/"raw.csv").open("x") as f:
    print("mode,budget,trial,group,profile,n,side,size,metadata,encode_us,open_us,indexed_us,random_us,verify_us,mean_payload,expected_bytes,compressions,hits,evictions,recompressions,peak_payload,peak_scratch,build_us,search_us,serialize_us,write_us,rss",file=f)
    for g,p,mode,b,t in jobs:
        rows=groups[g]
        for r in rows:assert hashlib.sha256(Path("datasets/p42",r["file"]).read_bytes()).hexdigest()==r["pixel_sha256"]
        args=["datasets/p42",g,str(len(rows)),rows[0]["side"],p]
        if mode=="phase5":cmd=[os.environ.get("ALEAPIX_BASELINE","/tmp/aleapix-phase5-benchmark"),*args]
        else:cmd=["target/release/examples/benchmark51",*args,mode,"webp" if mode=="webp" else "original",str(b)]
        result=subprocess.run([sys.executable,"-c",worker,*cmd],capture_output=True,text=True)
        if result.returncode:raise RuntimeError((cmd,result.stdout,result.stderr))
        lines=result.stdout.splitlines()
        stats=lines[1] if mode!="phase5" else ",".join([""]*10)
        print(mode,b,t,lines[0],stats,lines[-1],sep=",",file=f,flush=True)
(out/"STATUS").write_text("complete\n")
