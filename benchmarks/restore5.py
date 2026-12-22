"""Rebuild the frozen Phase 5 baseline into a new directory."""
from pathlib import Path
import subprocess, sys, tarfile, shutil
out=Path(sys.argv[1]).resolve()
out.mkdir()
with tarfile.open("results/phase5_1/phase5-source.tar.gz") as archive:
    archive.extractall(out,filter="data")
subprocess.run(["cargo","build","--release","--locked","-p","aleapix-core","--example","benchmark"],cwd=out,check=True)
shutil.copy2(out/"target/release/examples/benchmark",out/"phase5-benchmark")
