"""Prepare local practical fixtures. Source files remain outside Git."""
import csv
import hashlib
import io
import random
import sys
import urllib.request
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageOps

assets = Path(sys.argv[1])
assets.mkdir(exist_ok=True)
sources = {}
for i,key in enumerate(("1470770903676-69b98201ea1c","1500534623283-312aade485b7","1470252649378-9c29740c9fa8","1469474968028-56623f02e42e","1542831371-29b0f74f9713","1497366754035-f200968a6e72","1524805444758-089113d48a6d","1546868871-7041f2a55e12","1525966222134-fcfa99b8ae77","1560343090-f0409e92791a")):
    sources[f"photo{i}"] = ("https://images.unsplash.com/photo-"+key+"?w=1600&fit=max&fm=jpg&q=90","Unsplash License")
for name in ["Painting","Tooltips","Undo%20Redo","Window%20Options"]:
    sources[name] = ("https://media.githubusercontent.com/media/emilk/egui/0.31.1/crates/egui_demo_lib/tests/snapshots/demos/"+name+".png","egui MIT")
for name in ["1f600","1f602","1f603","1f604","1f605","1f606","1f607","1f608","1f4f7","1f4c1","1f5a8","1f4ce"]:
    sources[name] = ("https://raw.githubusercontent.com/twitter/twemoji/v14.0.2/assets/72x72/"+name+".png","Twitter and other contributors CC BY 4.0")
for name in ["enemyFlyingAlt_1","enemyFlyingAlt_2","enemySwimming_1","enemySwimming_2","enemyWalking_1","enemyWalking_2"]:
    sources[name] = ("https://raw.githubusercontent.com/godotengine/godot-demo-projects/master/2d/dodge_the_creeps/art/"+name+".png","Kenney CC0")
name="Muybridge_Buffalo_galloping.gif"
h=hashlib.md5(name.encode()).hexdigest()
sources["buffalo"]=(f"https://upload.wikimedia.org/wikipedia/commons/{h[0]}/{h[:2]}/{name}","Eadweard Muybridge public domain")
sources["coil"]=("https://www.cs.columbia.edu/CAVE/databases/SLAM_coil-20_coil-100/coil-20/coil-20-proc.zip","Columbia COIL-20 rights retained, no specific open license, local study only")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def fetch(key):
    path=assets/key
    if not path.exists():
        req=urllib.request.Request(sources[key][0],headers={"User-Agent":"Aleapix/0.42 (image set research)"})
        with urllib.request.urlopen(req,timeout=45) as response:
            data=response.read()
        if key=="coil":
            with zipfile.ZipFile(io.BytesIO(data)) as archive:
                print(archive.namelist()[:3])
        else:
            Image.open(io.BytesIO(data)).verify()
        path.write_bytes(data)
    return sha(path.read_bytes())


with ThreadPoolExecutor(4) as pool:
    jobs={k:pool.submit(fetch,k) for k in sources}
    for k,job in jobs.items():
        if job.exception():
            print(k,job.exception())
hashes={k:job.result() for k,job in jobs.items()}
pins={k:h for h,k in (line.split() for line in Path("experiments/assets42.sha256").read_text().splitlines())}
if hashes!=pins:
    raise ValueError("source mismatch")
prior=list(csv.DictReader(open("results/phase4_1/D/manifest.csv")))
old={r[k] for r in prior for k in ("source_sha256","pixel_sha256")}
if old.intersection(hashes.values()):
    raise ValueError("reused source")
out=Path(sys.argv[2])
out.mkdir()
archive=zipfile.ZipFile(assets/"coil")
cases=[
    ("trio-unrelated",256,["photo0","photo4","photo6"]),
    ("trio-similar",128,["obj1__0","obj1__2","obj1__4"]),
    ("trio-near",256,["photo1"]*3),
    ("trio-mixed",256,["photo2","photo2","photo7"]),
    ("game-sprites",64,[k for k in sources if k.startswith("enemy")]),
    ("game-skins",128,["enemyWalking_1"]*8),
    ("game-expressions",64,[f"1f60{i}" for i in "02345678"]),
    ("game-tiles",64,["tile"]*16),
    ("burst-movement",256,["buffalo"]*16),
    ("burst-exposure",512,["photo3"]*4),
    ("burst-shift",1024,["photo5"]*4),
    ("products-views",128,[f"obj5__{i}" for i in range(0,72,9)]),
    ("products-variants",256,["photo7"]*4),
    ("products-different",256,["photo6","photo7","photo8","photo9"]),
    ("ui-screens",256,["Painting","Tooltips","Undo%20Redo","Window%20Options"]),
    ("ui-icons",64,["1f4f7","1f4c1","1f5a8","1f4ce"]),
    ("ui-theme",256,["Painting"]*4),
    ("noise",128,["random"]*8),
    ("control-photos",512,[f"photo{i}" for i in range(8)]),
]
cases += [(f"scale-{n}",64,[f"obj{2+i//72}__{i%72}" for i in range(n)]) for n in (32,64,128)]
with (out/"manifest.csv").open("x") as f:
    writer=csv.writer(f)
    writer.writerow("group,split,index,side,seed,file,pixel_sha256,raw_bytes,original_size,original_sha,original_width,original_height,source,source_sha256,url,license,operation".split(","))
    for j,(g,side,keys) in enumerate(cases):
        for i,k in enumerate(keys):
            seed=42000+j
            op=""
            original=None
            if k in ("random","tile"):
                url,license_name="local generator","procedural"
                if k=="tile":
                    image=Image.new("RGB",(16,16),(66,109,166))
                    pen=ImageDraw.Draw(image)
                    pen.rectangle((0,10,15,15),fill=(104,75,44))
                    pen.rectangle((0,9,15,10),fill=(68,165,78))
                    pen.rectangle((7,5,8,8),fill=(113,71,45))
                    pen.rectangle((4+i%4,1+i//4,11,6),fill=(55+i*5,124,40))
                    op="procedural pixel tree"
                    image=image.resize((side,side),Image.Resampling.NEAREST)
                else:
                    image=Image.frombytes("RGB",(side,side),random.Random(seed*1000+i).randbytes(side*side*3))
                    op="seed*1000+index random RGB"
                source_hash=sha(image.tobytes())
            else:
                obj=k.startswith("obj")
                url,license_name=sources["coil" if obj else k]
                original=archive.read(f"coil-20-proc/{k}.png") if obj else (assets/k).read_bytes()
                source_hash=sha(original)
                source=Image.open(io.BytesIO(original))
                if k=="buffalo":
                    source.seek(i)
                    op=f"animation frame {i}"
                rgba=source.convert("RGBA")
                rgb=Image.new("RGB",source.size,"white")
                rgb.paste(rgba,mask=rgba.getchannel("A"))
                image=rgb.resize((side,side),Image.Resampling.LANCZOS)
            if g=="trio-near":
                image.paste((30,64,80),(20*i,32,20*i+12,44))
                op=f"12px navy patch at {i*20},32"
            if g in ("game-skins","products-variants"):
                image=image.point([min(255,v+i*12) for v in range(256)]+list(range(256))*2)
                op=f"red +{12*i}"
            if g=="burst-exposure":
                image=image.point(lambda v:min(255,v+6*i))
                op=f"all channels +{6*i}"
            if g=="burst-shift":
                image=ImageChops.offset(image,i,i)
                op=f"cyclic xy shift {i}"
            if g=="ui-theme":
                if i>=2:
                    image=ImageOps.invert(image)
                image.paste((60,95,110),(12,20+(i%2)*20,96,32+(i%2)*20))
                op=f"invert={i>=2} selection row {i%2}"
            if op:
                buf=io.BytesIO()
                image.save(buf,format="PNG",compress_level=9)
                original=buf.getvalue()
            pixels=image.tobytes()
            if {source_hash,sha(original),sha(pixels)} & old:
                raise ValueError("historical overlap")
            stem=f"{g}-{i}"
            (out/(stem+".src")).write_bytes(original)
            (out/(stem+".rgb")).write_bytes(pixels)
            writer.writerow([g,"practical",i,side,seed,stem+".rgb",sha(pixels),len(pixels),len(original),
                             sha(original),*Image.open(io.BytesIO(original)).size,k,source_hash,url,license_name,
                             "white matte Lanczos RGB8 "+op])
