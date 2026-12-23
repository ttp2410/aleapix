"""Run isolated Phase 3.1 cases. Keep all trial data and reject reused outputs."""
import csv
import hashlib
import random
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

package = Path(__file__).resolve().parent
binary = package / "target/release/aleapix-experiments"
modes = """png zstd legacy sample_only center bands sides random large refined
legacy-adaptive refined-pairs refined-fours refined-adaptive oracle oracle-all""".split()


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(root, out):
    sources = sorted((package / "src").glob("*.rs")) + [
        package / name for name in ("Cargo.toml", "Cargo.lock", "assets.tsv", "heldout.tsv",
                                    "prepare31.py", "run31.py", "fetch_assets.py")]
    fingerprint = "".join(f"{sha(p)}  {p.relative_to(package)}\n" for p in sources)
    (out / "sources.sha256").write_text(fingerprint)
    (out / "binary.sha256").write_text(sha(binary) + "\n")
    manifest = root / "manifest.csv"
    (out / "manifest.csv").write_bytes(manifest.read_bytes())
    groups = defaultdict(list)
    owners = {}
    with manifest.open() as stream:
        for row in csv.DictReader(stream):
            if sha(root / row["file"]) != row["pixel_sha256"]:
                raise ValueError(row["file"])
            for key in ["source", "source_sha256", "pixel_sha256"]:
                if owners.setdefault(row[key], row["split"]) != row["split"]:
                    raise ValueError("leakage")
            groups[row["group"]].append(row)
    jobs = [(group, mode) for group in groups for mode in modes]
    random.Random(31026).shuffle(jobs)
    with (out / "raw.csv").open("w") as stream:
        stream.write("group,mode,trial,bytes,metadata,reference,groups,sampling,encode,parse,full,singles,rss,sha256\n")
        for index, (group, mode) in enumerate(jobs):
            rows = groups[group]
            if index % 50 == 0:
                print(index, "/", len(jobs), group, mode, flush=True)
            command = [binary, "phase31", root, group, str(len(rows)), rows[0]["side"], mode]
            trials = subprocess.check_output(command, text=True).splitlines()
            if len(trials) != 7:
                raise ValueError("missing trials")
            for trial in trials:
                stream.write(f"{group},{mode},{trial}\n")
            stream.flush()
    if any(sha(p) != line.split()[0] for p, line in zip(sources, fingerprint.splitlines())):
        raise ValueError("source changed during run")


if __name__ == "__main__":
    root, out = map(Path, sys.argv[1:])
    out.mkdir()
    status = out / "status.txt"
    status.write_text("running\n")
    try:
        run(root, out)
    except Exception as error:
        status.write_text(f"failed\n{error}\n")
        raise
    status.write_text("success\n")
