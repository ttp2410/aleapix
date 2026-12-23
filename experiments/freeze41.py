"""Recreate the historical workers in a fresh destination."""
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys


def restore(dest):
    dest.mkdir()
    for name in ["experiments","results"]:
        shutil.copytree(name,dest/name,ignore=shutil.ignore_patterns(
            "target","practical","phase4_2","*42.py","*42.rs","assets42.sha256",
            "__pycache__","phase41.patch","measured42.patch","freeze41.py","PHASE_4_2_REVIEW.md"))
    subprocess.run(["patch","-p0","-i",str(Path("experiments/phase41.patch").resolve())],
                   cwd=dest/"experiments",check=True)
    for line in Path("results/phase4_1/D/sha256.txt").read_text().splitlines():
        digest,path=line.split(maxsplit=1)
        if "target/" in path:
            continue
        if Path(path).is_absolute():
            path="experiments/"+Path(path).name
        if hashlib.sha256((dest/path).read_bytes()).hexdigest()!=digest:
            raise ValueError(path)


if __name__=="__main__":
    restore(Path(sys.argv[1]).resolve())
