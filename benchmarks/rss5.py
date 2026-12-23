"""Measure per-child peak RSS on macOS in fresh Python workers."""
import csv, pathlib, subprocess, sys
out=pathlib.Path(sys.argv[1])
worker="import subprocess,resource,sys;subprocess.run(sys.argv[1:],check=True,stdout=subprocess.DEVNULL);print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)"
with out.open("x") as f:
    writer=csv.writer(f);writer.writerow(["group","profile","peak_rss_bytes"])
    for group,n,side in [("trio-near",3,256),("burst-exposure",4,512),("scale-128",128,64)]:
        for profile in ("fast","balanced","compact","aware","robust"):
            result=subprocess.run([sys.executable,"-c",worker,"target/release/examples/benchmark","datasets/p42",group,str(n),str(side),profile],capture_output=True,text=True,check=True)
            writer.writerow([group,profile,int(result.stdout.strip())]);f.flush()
