"""Reconstruct the exact C/D measurement sources before the reference-only follow-up."""
import hashlib
import shutil
import subprocess
import sys
from pathlib import Path

dest=Path(sys.argv[1]).resolve()
dest.mkdir()
shutil.copytree("experiments",dest/"experiments",ignore=shutil.ignore_patterns(
    "target","__pycache__","ablation.rs","phase42.rs","measured42.py","bases42.py"))
subprocess.run(["patch","-p0","-i",str(Path("experiments/measured42.patch").resolve())],
               cwd=dest/"experiments",check=True)
for line in Path("results/phase4_2/D/sha256.txt").read_text().splitlines():
    sha,name=line.split(maxsplit=1)
    if "target/" not in name and hashlib.sha256((dest/name).read_bytes()).hexdigest()!=sha:
        raise ValueError(name)
