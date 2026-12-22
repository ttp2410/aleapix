"""Generate RGB inputs for the refinement study. Requires Pillow 13."""
import csv
import hashlib
import io
import random
import sys
import tarfile
from pathlib import Path

from PIL import Image, ImageDraw

out = Path(sys.argv[1])
out.mkdir()
seed = 31026
rng = random.Random(seed)
digest = lambda data: hashlib.sha256(data).hexdigest()
archive = Path("datasets/flower_photos.tgz")
if digest(archive.read_bytes()) != "4c54ace7911aaffe13a365c34f650e71dd5bf1be0a58b464e5a7183e3e595d9c":
    raise ValueError("flower archive mismatch")
photos = {}
with tarfile.open(archive, "r|gz") as stream:
    for member in stream:
        if member.name.endswith(".jpg"):
            photos[member.name.split("/",1)[1]] = stream.extractfile(member).read()
        if member.name.endswith("LICENSE.txt"):
            credits = stream.extractfile(member).read().decode().splitlines()
credits = {line.split()[0]:line for line in credits if " CC-BY by " in line}
pool = sorted(photos.keys() & credits.keys())
rng.shuffle(pool)
used = set()
rows = []
owners = {}


def save(split, group, category, i, image, source, sha, credit, transform):
    pixels = image.tobytes()
    for identity in (source, sha, digest(pixels)):
        if owners.setdefault(identity, split) != split:
            raise ValueError("split overlap " + source)
    filename = f"{group}-{i}.rgb"
    (out / filename).write_bytes(pixels)
    rows.append(dict(split=split, group=group, category=category, index=i, side=image.width,
                     file=filename, pixel_sha256=digest(pixels), source=source,
                     source_sha256=sha, attribution=credit, transform=transform))


def next_photo(side):
    while pool:
        name = pool.pop()
        data = photos[name]
        identity = Path(name).stem.split("_")[0]
        if identity in used or digest(data) in used:
            continue
        used.update([identity, digest(data)])
        image = Image.open(io.BytesIO(data)).convert("RGB").resize((side, side), Image.Resampling.LANCZOS)
        return image, name, digest(data), credits[name]
    raise ValueError("no sources")


def generated(category, side, key, i):
    rand = random.Random(key)
    color = tuple(rand.randrange(35,210) for _ in range(3))
    image = Image.new("RGB", (side,side), (233,239,246))
    draw = ImageDraw.Draw(image)
    if category == "noise":
        return Image.frombytes("RGB", image.size, random.Random(key+i).randbytes(side*side*3))
    if category == "texture":
        tile = Image.frombytes("RGB", (13,13), rand.randbytes(507))
        for x in range(-i,side,13):
            for y in range(0,side,13):
                image.paste(tile,(x,y))
    if category == "ui":
        draw.rectangle((0,0,side,11),fill=color)
        for y in range(16,side-6,9):
            draw.rectangle((4,y,rand.randint(side//2,side-2),y+3),fill=(85,92,103))
        draw.rectangle((2,13+i*5,9,18+i*5),fill=color)
    if category == "sprite":
        draw.polygon([(7,0),(14,10),(10,9),(7,14),(4,9),(0,10)],fill=color)
        draw.rectangle((5,5,9,8),fill="black")
        image=image.crop((0,0,16,16)).resize((side,side),Image.Resampling.NEAREST)
        image=image.rotate(90*(i%4))
    if category == "product":
        # Studio-style product illustration with a changing label.
        draw.rounded_rectangle((side//3,12,2*side//3,side-7),7,fill=color)
        draw.rectangle((side//2-6,5,side//2+6,12),fill="black")
        draw.rectangle((side//3,side//2,2*side//3,side//2+12),fill=(255,215-i*20,125))
    return image


categories = "photos unrelated duplicate mixed shift local brightness color noise texture ui sprite product".split()
for split in ("development","validation","test"):
    for rep,side in enumerate((64,96,128)):
        for j,category in enumerate(categories):
            n=(4,6,8)[(j+rep)%3]
            group=f"{split}-{category}-{side}"
            key=rng.getrandbits(48)
            for i in range(n):
                transform=f"seed={key} i={i}"
                if category in categories[8:]:
                    image=generated(category,side,key,i)
                    source=f"generated-{key}"
                    sha=digest(generated(category,side,key,0).tobytes())
                    credit="original procedural fixture"
                else:
                    if i==0 or category in ("photos","unrelated") or (category=="mixed" and i>=n//2):
                        base,source,sha,credit=next_photo(side)
                    image=base.copy()
                    transform=f"Lanczos {side} RGB"
                    if category=="unrelated" and i%2:
                        image=generated("noise",side,key,i)
                        source=f"noise-{key}-{i}"
                        sha=digest(image.tobytes())
                        credit="original procedural fixture"
                        transform=f"noise seed={key+i}"
                    if category=="shift":
                        x=2*i
                        image.paste(base.crop((x,0,side,side)),(0,0))
                        image.paste(base.crop((0,0,x,side)),(side-x,0))
                        transform+=f" circular left {x}"
                    if category=="local" and i:
                        ImageDraw.Draw(image).rectangle((4*i,2,4*i+9,9),fill=(211,57,12))
                        transform+=f" patch x={4*i} y=2 w=10 h=8 RGB=211/57/12"
                    if category in ("brightness","color"):
                        offsets=(i*3,)*3 if category=="brightness" else (i*4,-i*3,i)
                        image=image.point([max(0,min(255,v+d)) for d in offsets for v in range(256)])
                        transform+=f" saturating {offsets}"
                save(split,group,category,i,image,source,sha,credit,transform)

for folder,manifest in [("phase2_1","existing"),("phase3-held","held")]:
    for row in csv.DictReader(open(f"results/phase3/{manifest}.csv")):
        image=Image.open(Path("datasets")/folder/row["file"]).convert("RGB")
        if digest(image.tobytes())!=row["pixel_sha256"]:
            raise ValueError("historical mismatch")
        save("legacy",row["collection"],row["collection"],int(row["index"]),image,
             folder+"/"+row["file"],row["source_sha256"],"see Phase 3 asset manifests","unchanged")
with (out/"manifest.csv").open("w",newline="") as f:
    writer=csv.DictWriter(f,fieldnames=rows[0],lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
print(len(rows), "instances")
