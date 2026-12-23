"""Recreate the pre-4.1 experiments package in a new root and verify every measured source."""
from pathlib import Path
import hashlib
import shutil
import subprocess
import sys

dest=Path(sys.argv[1]).resolve()
if Path("experiments/phase41.patch").exists():
    import tempfile
    from freeze41 import restore
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp,"prior")
        restore(root)
        subprocess.run([sys.executable,"experiments/freeze4.py",dest],cwd=root,check=True)
    raise SystemExit
dest.mkdir()
for name in ["experiments","results"]:
    shutil.copytree(name,dest/name,ignore=shutil.ignore_patterns("target","refinement","phase4_1","__pycache__","*41.py","*41.rs","assets41.sha256","phase4.patch","freeze4.py","PHASE_4_1_REVIEW.md"))
subprocess.run(["patch","-p0","-i",str(Path("experiments/phase4.patch").resolve())],cwd=dest/"experiments",check=True)
for row in Path("results/phase4/sha256.txt").read_text().splitlines():
    digest,path=row.split()
    if "target/" not in path and hashlib.sha256((dest/path).read_bytes()).hexdigest()!=digest:
        raise ValueError(path)
