"""Add source-disjoint confirmation groups and scaling pilots."""
import csv
import hashlib
import io
import random
import sys
import tarfile
from pathlib import Path

from PIL import Image, ImageChops

out = Path(sys.argv[1])
out.mkdir()
rng = random.Random(401)
prior = list(csv.DictReader(open("results/phase3_1/manifest.csv")))
used = {Path(r["source"]).stem.split("_")[0] for r in prior}
used.update(r["source_sha256"] for r in prior)


def sha(data):
    return hashlib.sha256(data).hexdigest()


archive = Path("datasets/flower_photos.tgz")
if sha(archive.read_bytes()) != "4c54ace7911aaffe13a365c34f650e71dd5bf1be0a58b464e5a7183e3e595d9c":
    raise ValueError("wrong archive")
photos = {}
with tarfile.open(archive, "r|gz") as stream:
    for member in stream:
        if member.name.endswith(".jpg"):
            photos[member.name.split("/", 1)[1]] = stream.extractfile(member).read()
        if member.name.endswith("LICENSE.txt"):
            credits = stream.extractfile(member).read().decode().splitlines()
credits = {line.split()[0]: line for line in credits if " CC-BY by " in line}
pool = sorted(photos.keys() & credits.keys())
rng.shuffle(pool)


def fresh(side):
    while pool:
        key = pool.pop()
        identity = Path(key).stem.split("_")[0]
        digest = sha(photos[key])
        if identity in used or digest in used:
            continue
        used.update((identity, digest))
        im = Image.open(io.BytesIO(photos[key])).convert("RGB")
        return im.resize((side, side), Image.Resampling.LANCZOS), key, digest
    raise RuntimeError("exhausted sources")


cases = [("confirmation", kind, j, 8, 128) for j in range(3)
         for kind in ("unrelated", "shift", "edits", "mixed")]
cases += [("scale", "mixed", n, n, 384 if n == 4 else 64) for n in (4, 16, 32, 64, 128)]
with (out / "manifest.csv").open("w") as f:
    writer = csv.writer(f)
    writer.writerow(prior[0].keys())
    for split, kind, j, count, side in cases:
        group = f"{split}-{kind}-{j}"
        for i in range(count):
            k = i % 8
            if not k or kind == "unrelated" or (kind == "mixed" and k in (3, 4, 6)):
                original, key, digest = fresh(side)
            image = original.copy()
            op = f"Lanczos {side} RGB"
            if kind == "shift":
                image = ImageChops.offset(image, i, 0)
                op += f" offset {i}"
            elif (kind == "edits" and i) or (kind == "mixed" and k in (2, 5)):
                x = 3 * k
                image.paste((255, 0, 0), (x, x, x+8, x+8))
                op += f" red square at {x}"
            name = f"{group}-{i}.rgb"
            data = image.tobytes()
            (out / name).write_bytes(data)
            writer.writerow([split, group, kind, i, side, name, sha(data), key, digest, credits[key], op])
