"""Re-evaluate the Phase 4.1 choices against the actual request vectors."""
import csv
import gzip
import math
import random
import sys
from collections import defaultdict
from functools import lru_cache
from pathlib import Path
from statistics import mean,median

root=Path(sys.argv[1])
if not __debug__ or any((root/s/"STATUS").read_text().strip()!="complete" for s in "ABCD"):
    raise RuntimeError("successful stages and enabled assertions required")


def read(name):
    with (root/(name+".csv")).open() as f:
        yield from csv.DictReader(f)


def save(name,rows):
    with (root/(name+".csv")).open("w") as f:
        writer=csv.DictWriter(f,rows[0])
        writer.writeheader()
        writer.writerows(rows)


def vector(s,typ=int):
    return list(map(typ,s.split("|")))


manifest=defaultdict(list)
for r in read("D/manifest"):
    manifest[r["group"]].append(r)
workers={r["group"]:r for r in read("D/workers")}
profiles={(r["group"],r["id"]):r for r in read("D/profiles")}
samples={(r["group"],r["scenario"]):r for r in read("D/samples")}
assert workers.keys()==manifest.keys() and len(samples)==9*len(workers)
for r in csv.DictReader(open("results/phase4/sampling.csv")):
    new=samples[r["group"],r["scenario"]]
    assert all(new[k]==r[k] for k in ("weights","shuffled","stale"))
errors=[]
for r in samples.values():
    w=vector(r["weights"])
    counts=vector(r["counts"])
    assert sum(counts)==100000 and all(a or not b for a,b in zip(w,counts,strict=True))
    errors.extend(abs(x/sum(w)-y/100000) for x,y in zip(w,counts))
bound=math.sqrt(math.log(40*len(errors))/200000)
assert max(errors)<=bound
print("sampling",len(errors),max(errors),bound,median(float(r["ns"]) for r in samples.values()))
print("layouts, comparisons",len(profiles),sum(9*len(manifest[g])+4 for g,i in profiles))

@lru_cache(maxsize=2000)
def detail(g,s,i):
    w=vector(samples[g,s]["weights"])
    p=profiles[g,i]
    def weighted(values):
        return sum(a*b for a,b in zip(w,values,strict=True))/sum(w)
    def times(k):
        return [vector(t,float) for t in p[k].split("/")]
    file=times("file")
    ordered=sorted((t,a) for ts,a in zip(file,w) for t in ts)
    def q(pct):
        mass=0
        for t,a in ordered:
            mass+=a
            if mass*100>=sum(w)*3*pct:
                return t
    assert len(w)==len(manifest[g]) and all(len(t)==3 for t in file)
    return dict(size=int(p["size"]),metadata=int(p["metadata"]),ec=weighted(vector(p["access"])),
                payload=weighted(vector(p["payload"])),reads=weighted(vector(p["reads"])),
                memory=weighted(map(mean,times("memory"))),file=weighted(map(mean,file)),
                p50=q(50),p95=q(95),seek=weighted(map(mean,times("seek"))),
                open=float(p["open"]),parse=float(p["parse"]),full=float(p["full"]),pack=float(p["pack"]))


cases=defaultdict(dict)
front=defaultdict(list)
out=gzip.open(root/"metrics.csv.gz","wt")
writer=None
for r in read("D/choices"):
    g,s,m,b,i=(r[k] for k in ("group","scenario","method","pct","id"))
    if not i:
        assert m=="content"
        continue
    d=detail(g,s,i)
    w=vector(samples[g,s]["weights"])
    assert int(r["cost"])==sum(a*b for a,b in zip(w,vector(profiles[g,i]["access"]),strict=True))
    if m=="frontier":
        front[g].append(d)
        continue
    cap=int(workers[g]["minimum"])*(100+int(b))//100
    assert d["size"]<=cap
    cases[g,s,int(b)][m]=d
    row=dict(group=g,scenario=s,pct=b,method=m,id=i,cap=cap,**d)
    if writer is None:
        writer=csv.DictWriter(out,row)
        writer.writeheader()
    writer.writerow(row)
out.close()
assert len(cases)==45*len(workers)
# Historical controls are fixed prior layouts rescored under the new byte cap.
oldmin={r["group"]:int(r["minimum"]) for r in csv.DictReader(open("results/phase4/worker.csv"))}
old=defaultdict(dict)
with gzip.open("results/phase4/metrics.csv.gz","rt") as f:
    for r in csv.DictReader(f):
        if r["cap"] and r["method"] in ("png","zstd","legacy","legacy-adaptive","refined-adaptive","oracle-all","uniform","aware","storage"):
            g=r["group"]
            b=next(p for p in (0,1,5,10,20) if int(r["cap"])==oldmin[g]*(100+p)//100)
            old[g,r["scenario"],b][r["method"]]=(int(r["size"]),float(r["ec"]))
rows=[]
for (g,s,b),c in cases.items():
    split=manifest[g][0]["split"]
    base=int(workers[g]["minimum"])
    assert c["storage"]["size"]==base
    assert len(c)>=9
    if s=="uniform":
        assert c["aware"]==c["uniform"]
    if len(manifest[g])<=8:
        assert c["aware"]["ec"]<=min(v["ec"] for v in c.values())+1e-8
    cap=base*(100+b)//100
    h=old[g,s,b]
    controls=[(v["ec"],m) for m,v in c.items() if m in ("storage","uniform","partition_uniform","content")]
    controls.extend((v,"old-"+m) for m,(size,v) in h.items() if size<=cap and m!="aware")
    blind,source=min(controls)
    rows.append(dict(group=g,split=split,scenario=s,pct=b,minimum=base,prior_min=oldmin.get(g),
                     prior_ec=h.get("aware",(None,None))[1],prior_uniform=h.get("uniform",(None,None))[1],
                     blind=blind,winner=source,content=c.get("content",{}).get("ec"),
                     **{m:c[m]["ec"] for m in ("uniform","aware","partition","partition_uniform","reference","beam","stale","shuffled","storage")},
                     file=c["aware"]["file"],uniform_file=c["uniform"]["file"],
                     size=c["aware"]["size"],reads=c["aware"]["reads"],payload=c["aware"]["payload"]))
save("paired",rows)
rng=random.Random(4105)
summary=[]
def gain(v,a,b):
    return 100*(1-sum(r[a] for r in v)/sum(r[b] for r in v))

for split in sorted({r["split"] for r in rows}):
    for b in (0,1,5,10,20):
        panel=[r for r in rows if r["split"]==split and r["pct"]==b]
        for s in ["pooled",*sorted({r["scenario"] for r in panel})]:
            v=[r for r in panel if (s=="pooled" and r["scenario"]!="uniform") or r["scenario"]==s]
            val=dict(split=split,pct=b,scenario=s,n=len(v),content_infeasible=sum(r["content"] is None for r in v),
                     hits=sum(r["aware"]<=.9*r["blind"] for r in v),
                     **{k:mean(r[k] for r in v) for k in ("minimum","size","aware","uniform","blind","storage","payload","reads","file","uniform_file")},
                     **{"gain_"+k:gain(v,"aware",k) for k in ("uniform","blind","storage","stale","shuffled")},
                     ref_gain=gain(v,"reference","uniform"),partition_gain=gain(v,"partition","partition_uniform"),
                     file_gain=gain(v,"file","uniform_file"),low=None,high=None)
            if s=="pooled":
                groups=defaultdict(list)
                for r in v:
                    groups[r["group"]].append(r)
                pairs=[(sum(r["aware"] for r in a),sum(r["uniform"] for r in a)) for a in groups.values()]
                boot=[]
                for _ in range(2000):
                    x,y=zip(*rng.choices(pairs,k=len(pairs)))
                    boot.append(100*(1-sum(x)/sum(y)))
                boot.sort()
                val.update(low=boot[49],high=boot[1949])
            summary.append(val)
save("summary",summary)

ref=defaultdict(dict)
for r in read("B/reference"):
    ref[r["group"],r["scenario"]][r["method"]]=r
stats=[]
for m in next(iter(ref.values())):
    v=[(c[m],c["oracle"]) for c in ref.values() if c[m]["feasible"]=="1"]
    stats.append(dict(method=m,count=len(v),total=len(ref),matches=sum(a["base"]==b["base"] for a,b in v),
                      **{k:100*(sum(float(a[k]) for a,b in v)/sum(float(b[k]) for a,b in v)-1) for k in ("ec","size")}))
save("references",stats)
perf=defaultdict(list)
for r in read("C/performance"):
    perf[r["mode"]].append(r)
data=[]
for m,v in perf.items():
    encode=sorted(float(r["encode"]) for r in v)
    data.append(dict(mode=m,n=len(v),q1=encode[5],q3=encode[17],
                     **{k:median(float(r[k]) for r in v) for k in ("encode","build","search","pack","peak","calls","hits")},
                     ec=mean(float(r["ec"]) for r in v)))
save("performance",data)

import matplotlib.pyplot as plt
fig,axes=plt.subplots(2,2,figsize=(12,8),layout="constrained")
group=max(sorted(g for g in front if g.startswith("fresh-")),key=lambda g:len(front[g]))
def draw(ax,points,xlabel,ylabel,title):
    efficient=[]
    for x,y in sorted(points):
        if not efficient or y<efficient[-1][1]:
            efficient.append((x,y))
    ax.scatter(*zip(*points),color="#b45b24")
    ax.step(*zip(*efficient),where="post",color="#155c58")
    ax.set(xlabel=xlabel,ylabel=ylabel,title=title)
for ax,k,label in zip(axes[0],["ec","file"],["Expected bytes","Warm file access (µs)"]):
    draw(ax,[(r["size"],r[k]) for r in front[group]],"Stored bytes",label,group+" · Zipf 2")
for ax,k,d,x in zip(axes[1],["encode","peak"],[1000,2**20],["Median encode (ms)","Median peak RSS (MiB)"]):
    points=[(r[k]/d,r["ec"]) for r in data]
    draw(ax,points,x,"Mean expected bytes","Isolated modes · seeded 90% · 5%")
    ax.set_xscale("log")
    ax.margins(x=.22,y=.38)
    for (a,b),r in zip(points,data):
        dx,dy={"aligned":(-10,30),"aligned-drop":(17,-26),"original":(14,23),
               "drop":(-6,-32),"retain":(-30,26),"prune":(24,42),"naive":(8,20)}[r["mode"]]
        ax.annotate(r["mode"],(a,b),xytext=(dx,dy),textcoords="offset points",fontsize=9,
                    ha="center",arrowprops=dict(arrowstyle="-",lw=.65,color="#456"))
fig.savefig(root/"frontiers.png",dpi=150)

# Amortize one measured index open over a controlled number of subsequent accesses.
frequency=[]
for requests in (1,10,100,1000):
    for split in ("test","confirmation","fresh","stress"):
        for m in ("uniform","aware"):
            v=[c[m] for (g,s,b),c in cases.items() if manifest[g][0]["split"]==split and s!="uniform" and b==5]
            frequency.append(dict(requests=requests,split=split,method=m,
                                  us=mean(d["open"]/requests+d["file"] for d in v),
                                  api_bytes=mean(d["metadata"]/requests+d["payload"] for d in v)))
save("frequency",frequency)
