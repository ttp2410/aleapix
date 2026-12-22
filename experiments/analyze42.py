"""Recompute Phase 4.2 comparisons from the archived stage outputs."""
import csv
import sys
import random
from collections import defaultdict
from pathlib import Path
from statistics import mean,median

root=Path(sys.argv[1])
if not __debug__ or any((root/k/"STATUS").read_text().strip()!="complete" for k in "ABCD"):
    raise RuntimeError("complete measurements and assertions required")


def read(name):
    with (root/(name+".csv")).open() as f:
        return list(csv.DictReader(f))


def save(name,rows):
    with (root/(name+".csv")).open("w") as f:
        w=csv.DictWriter(f,rows[0])
        w.writeheader()
        w.writerows(rows)


def groups(rows,*fields):
    d=defaultdict(list)
    for r in rows:
        d[tuple(r[k] for k in fields)].append(r)
    return d


def gain(v,a,b):
    return 100*(1-sum(float(x[a]) for x in v)/sum(float(x[b]) for x in v))


rng=random.Random(4202)
a=read("A/audit")
d=read("D/embedded-audit")
manifest=groups(read("D/manifest"),"group")
extra={g:8*len(x)+1 for (g,),x in manifest.items()}
prior={(r["group"],r["scenario"],r["pct"]):r for r in csv.DictReader(open("results/phase4_1/paired.csv"))}
assert len(a)==len(prior) and len(d)==45*len(extra)
for r in a:
    old=prior[r["group"],r["scenario"],r["pct"]]
    for m in ("aware","uniform","storage"):
        assert abs(float(old[m])-float(r[m]))<1e-6
for r in a+d:
    h=extra.get(r["group"],0)
    assert int(r["size"])<=int(r["cap"])==(int(r["minimum"])+h)*(100+int(r["pct"]))//100-h
    assert float(r["robust"])<=min(float(r["uniform"]),float(r["aware"]))
    r["useful"]=float(r["aware"])<=.99*float(r["uniform"])
    for m in ("aware","uniform","storage","robust","selective","moved_robust","moved_uniform"):
        r[m]=float(r[m])+h
policies=[]
for label,data in [("historical",a),("practical",d)]:
    for (split,pct),v in sorted(groups(data,"split","pct").items())+[(("all","all"),data)]:
        for sc in ("pooled","uniform","first80","rotated90","random","zipf2","sparse"):
            x=[r for r in v if (r["scenario"]!="uniform" if sc=="pooled" else r["scenario"]==sc)]
            boot=[]
            if sc=="pooled":
                pairs=[(sum(y["robust"] for y in z),sum(y["uniform"] for y in z))
                       for z in groups(x,"group").values()]
                for _ in range(2000):
                    left,right=zip(*rng.choices(pairs,k=len(pairs)))
                    boot.append(100*(1-sum(left)/sum(right)))
                boot.sort()
            policies.append(dict(panel=label,split=split,pct=pct,scenario=sc,n=len(x),
                aware=gain(x,"aware","uniform"),robust=gain(x,"robust","uniform"),
                selective=gain(x,"selective","uniform"),moved=gain(x,"moved_robust","moved_uniform"),
                losses=sum(y["aware"]>y["uniform"] for y in x),
                rescued=sum(y["robust"]<y["aware"] for y in x),
                skipped=sum(y["gate"]=="0" for y in x),
                fp=sum(y["gate"]=="1" and not y["useful"] for y in x),
                fn=sum(y["gate"]=="0" and y["useful"] for y in x),
                useful=sum(y["useful"] for y in x),
                low=boot[49] if boot else None,high=boot[1949] if boot else None))
save("policies",policies)

b=read("B/memory")
assert len(b)==90
for r in b:
    if r["status"]!="ok":
        assert int(r["scratch"])>int(r["pool"])*2**20
    elif r["pool"].isdigit():
        assert int(r["scratch"])+int(r["payload"])<=int(r["pool"])*2**20
for x in groups([r for r in b if r["status"]=="ok" and r["policy"]=="dual"],"group").values():
    assert len({r["sha"] for r in x})==1
memory=[]
for (pool,policy),v in groups(b,"pool","policy").items():
    ok=[r for r in v if r["status"]=="ok"]
    memory.append(dict(pool=pool,policy=policy,n=len(ok),errors=len(v)-len(ok),
        **{k:median(float(r[k]) for r in ok) for k in ("encode_us","search_us","peak","scratch","payload","evictions","recompress")},
        max_peak=max(int(r["peak"]) for r in ok)))
save("memory",memory)

raw=read("D/deploy")
index={(r["group"],r["scenario"],int(r["pct"])):r for r in d}
measurements=[]
budgets=[]
for (g,s,m,pattern),v in groups(raw,"group","scenario","method","pattern").items():
    assert len(v)==(3 if g.startswith("trio-") else 1)
    assert len({r["size"] for r in v})==1
    p=extra[g]
    r=v[0]
    assert int(r["prob"])==(0 if m in ("caller","png-code") else p)
    if m in ("uniform","aware","robust","selective","sidecar"):
        internal=index[g,s,5]
        assert int(r["size"])<=int(internal["cap"])+p
        assert abs(float(r["ec"])-internal["robust" if m=="sidecar" else m])<1e-5
    if m.startswith("source"):
        task="B"
    elif not int(r["prob"]):
        task="caller"
    else:
        task="A"
    n=int(r["count"])
    measurements.append(dict(group=g,scenario=s,method=m,pattern=pattern,task=task,
        trials=len(v),**{k:median(float(x[k]) for x in v) for k in ("size","metadata","ec","encode_us","open_us","peak","rss","p50","p95")},
        **{k:median(float(x[k])/n for x in v) for k in ("elapsed_us","sample_us","lookup_us","decode_us","bytes","reads","seeks")}))
    if task=="A" and pattern=="once":
        for pct in [0,1,5,10,20]:
            z=index[g,s,pct]
            cap=int(z["cap"])+p
            if m in ("uniform","aware","robust","selective","sidecar"):
                size=int(z["size"])+p if m in ("robust","sidecar") else (int(r["size"]) if pct==5 else None)
                ec=z["robust" if m=="sidecar" else m]
                feasible=True
            else:
                size=int(r["size"])
                ec=float(r["ec"])
                feasible=size<=cap
            budgets.append(dict(group=g,scenario=s,method=m,pct=pct,cap=cap,size=size,ec=ec,feasible=int(feasible)))
save("measurements",measurements)
save("budgets",budgets)
assert len(groups(measurements,"group","scenario","method"))==len(extra)*2*15
summary=[]
for (task,m,pattern),v in sorted(groups(measurements,"task","method","pattern").items()):
    summary.append(dict(task=task,method=m,pattern=pattern,n=len(v),
        **{k:mean(r[k] for r in v) for k in ("size","ec","bytes","reads","elapsed_us","rss","encode_us")},
        fits=sum(r["feasible"] for r in budgets if r["pct"]==5 and r["method"]==m) if task=="A" else None))
save("summary",summary)
winners=[]
for (g,s),v in groups([r for r in measurements if r["task"]=="A" and r["pattern"]=="once"],"group","scenario").items():
    internal=next(r for r in v if r["method"]=="robust")
    external=[r for r in v if r["method"] in ("png","webp","zip","tar","rgb-zstd")]
    row=dict(group=g,scenario=s)
    for key in ("size","ec","elapsed_us"):
        best=min(external,key=lambda r:r[key])
        row[key]=internal[key]
        row[key+"_baseline"]=best["method"]
        row[key+"_external"]=best[key]
        row[key+"_gain"]=100*(1-internal[key]/best[key])
    winners.append(row)
save("winners",winners)

import matplotlib.pyplot as plt
fig,axes=plt.subplots(2,2,figsize=(12,8),layout="constrained")
points=[r for r in summary if r["task"]=="A" and r["pattern"]=="once"]
for ax,key,label,scale in zip(axes.flat,("ec","elapsed_us","encode_us","rss"),("Expected logical kB","One request (µs)","Encode + write (ms)","Process peak (MiB)"),(1000,1,1000,2**20)):
    coords=sorted((r["size"]/1000,r[key]/scale,r["method"]) for r in points)
    frontier=[]
    for x,y,name in coords:
        if not frontier or y<frontier[-1][1]:
            frontier.append((x,y))
        ax.scatter(x,y,s=35,label=name)
    ax.step(*zip(*frontier),where="post",color="#536972",linewidth=1)
    ax.set(xlabel="Deployment kB",ylabel=label)
    ax.margins(.14)
    if key=="ec":
        ax.legend(fontsize=8,ncol=2)
fig.suptitle("Normalized pixels · practical panel means · internal 5% cap and unrestricted alternatives")
fig.savefig(root/"frontiers.png",dpi=160)

bases=read("bases/raw")
assert len(bases)==len(d)
for r in bases:
    z=index[r["group"],r["scenario"],int(r["pct"])]
    assert abs(float(r["uniform"])-z["uniform"])<1e-5
    assert int(r["size"])<=int(r["cap"]) and float(r["reference"])<=float(r["uniform"])
    r["robust"]=z["robust"]
    r["shifted"]=z["moved_robust"]
    r["shifted_uniform"]=z["moved_uniform"]
effects=[]
for pct in (0,1,5,10,20):
    v=[r for r in bases if r["scenario"]!="uniform" and int(r["pct"])==pct]
    for name,subset in list(groups(v,"group").items())+[(("all",),v)]:
        rest=[r for r in v if r["group"]!=name[0]]
        effects.append(dict(group=name[0],pct=pct,reference=gain(subset,"reference","uniform"),
                            combined=gain(subset,"robust","uniform"),shift=gain(subset,"shifted","shifted_uniform"),
                            leave_out=gain(rest,"robust","uniform")))
save("effects",effects)

# Join each cold child to the returned source hash and the measured trial.
cold=read("D/fresh")
assert len(cold)==60
for r in cold:
    assert r["sha"]==manifest[r["group"],][int(r["index"])]["pixel_sha256"]
for r in raw:
    if r["method"]=="robust":
        assert int(r["init_bytes"])==int(r["metadata"])
    if r["method"]=="source":
        assert int(r["size"])==sum(int(x["original_size"]) for x in manifest[r["group"],])+extra[r["group"]]
assert len(raw)==3330
