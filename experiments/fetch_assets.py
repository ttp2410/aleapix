"""Download and verify the pinned Phase 2.1 source assets."""
import csv
import hashlib
from pathlib import Path
import sys
import urllib.request

if len(sys.argv) not in (2, 3):
    raise SystemExit("usage: python3 experiments/fetch_assets.py <asset-directory> [heldout.tsv]")

root = Path(sys.argv[1])
root.mkdir(parents=True, exist_ok=True)
manifest_name = sys.argv[2] if len(sys.argv) == 3 else "assets.tsv"
with Path(__file__).with_name(manifest_name).open() as manifest:
    for entry in csv.DictReader(manifest, delimiter="\t"):
        path = root / entry["file"]
        if path.exists() and hashlib.sha256(path.read_bytes()).hexdigest() == entry["sha256"]:
            continue
        with urllib.request.urlopen(entry["url"], timeout=60) as response:
            data = response.read()
        if hashlib.sha256(data).hexdigest() != entry["sha256"]:
            raise ValueError(f"SHA-256 mismatch for {path}")
        path.write_bytes(data)
