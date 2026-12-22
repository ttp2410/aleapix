"""Fixed factorial reference stress test. Only deterministic synthetic RGB inputs."""
from pathlib import Path
import csv
import hashlib
import random
import subprocess
import sys
import tempfile

out=Path(sys.argv[1])
out.mkdir()
binary=Path("experiments/target/release/aleapix-experiments")
with tempfile.TemporaryDirectory() as directory, (out/"vectors.csv").open("x") as manifest, (out/"measurements.csv").open("x") as f:
    writer=csv.writer(manifest)
    writer.writerow("group,index,seed,side,pixel_sha256".split(","))
    print("group,scenario,method,n,base,prob,size,cap,base_cost,ec,spread,feasible,tried,full_us,limited_us",file=f)
    for n in (4,8):
        for texture in ("flat","random"):
            for changed in (0,1,25,100):
                g=f"{texture}-{changed}-{n}"
                base=bytes(49152) if texture=="flat" else random.Random(411).randbytes(49152)
                for i in range(n):
                    size=len(base)*changed//100 if i else 0
                    data=random.Random(411+i).randbytes(size)+base[size:]
                    Path(directory,f"{g}-{i}.rgb").write_bytes(data)
                    writer.writerow([g,i,411+i,128,hashlib.sha256(data).hexdigest()])
                cmd=[binary,"phase41","reference",directory,g,str(n),"128","8","411"]
                for line in subprocess.check_output(cmd,text=True).splitlines():
                    print(g,line,sep=",",file=f)
(out/"STATUS").write_text("complete\n")
