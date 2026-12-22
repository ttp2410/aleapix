"""Fetch pinned sources and normalize new confirmation inputs. No images are redistributed."""
import csv
import hashlib
import sys
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from PIL import Image

root = Path(sys.argv[1])
root.mkdir(exist_ok=True)
sources = {}
for i,key in enumerate(("1470770841072-f978cf4d019e","1518837695005-2083093ee35b","1470071459604-3b5ec3a7fe05","1441974231531-c6227db76b6e","1500530855697-b586d89ba3ee","1501785888041-af3ef285b470","1542291026-7eec264c27ff","1523275335684-37898b6baf30","1505740420928-5e560c06d30e","1526170375885-4d8ecf77b99f")):
    sources[f"photo{i}"] = ("https://images.unsplash.com/photo-"+key+"?w=1600&fit=max&fm=jpg&q=90", "Unsplash License")
for name in ["Panels","Scrolling","Table","TextEdit"]:
    sources[name] = ("https://media.githubusercontent.com/media/emilk/egui/0.31.1/crates/egui_demo_lib/tests/snapshots/demos/"+name+".png","egui contributors MIT")
for name in ["1f50d","1f512","1f514","1f4e7"]:
    sources[name] = ("https://raw.githubusercontent.com/twitter/twemoji/v14.0.2/assets/72x72/"+name+".png","Twitter and other contributors CC BY 4.0")
for name in ["playerGrey_up1","playerGrey_up2","playerGrey_walk1","playerGrey_walk2"]:
    sources[name] = ("https://raw.githubusercontent.com/godotengine/godot-demo-projects/master/2d/dodge_the_creeps/art/"+name+".png","Kenney Abstract Platformer CC0")
name="Muybridge_race_horse_animated.gif"
h=hashlib.md5(name.encode()).hexdigest()
sources["horse"]=(f"https://upload.wikimedia.org/wikipedia/commons/{h[0]}/{h[:2]}/{name}","Eadweard Muybridge public domain")


def fetch(key):
    p=root/key
    if not p.exists():
        req=urllib.request.Request(sources[key][0],headers={"User-Agent":"Aleapix/0.41 (image-set research)"})
        with urllib.request.urlopen(req,timeout=45) as response:
            data=response.read()
        p.write_bytes(data)
    with Image.open(p) as im:
        im.verify()
    return hashlib.sha256(p.read_bytes()).hexdigest()


with ThreadPoolExecutor(4) as executor:
    tasks={k:executor.submit(fetch,k) for k in sources}
    for k,t in tasks.items():
        if t.exception():
            print(k,t.exception())
hashes={k:t.result() for k,t in tasks.items()}
expected={k:h for h,k in (line.split() for line in Path("experiments/assets41.sha256").read_text().splitlines())}
if hashes != expected:
    raise ValueError("source hash mismatch")
prior=list(csv.DictReader(open("results/phase4/manifest.csv")))
if set(hashes.values()) & {r["source_sha256"] for r in prior}:
    raise ValueError("historical source")
out=Path(sys.argv[2])
out.mkdir()
cases=[
    ("unrelated",512,["photo0","photo1","photo2","photo3"]),
    ("product",256,["photo6","photo7","photo8","photo9"]),
    ("near",1024,["photo4"]*4),
    ("mixed",256,["photo5"]*3+["photo6","photo8","photo8","photo1","photo1"]),
    ("screens",256,["Panels","Scrolling","Table","TextEdit"]),
    ("icons",256,["1f50d","1f512","1f514","1f4e7"]),
    ("sprites",256,["playerGrey_up1","playerGrey_up2","playerGrey_walk1","playerGrey_walk2"]),
    ("burst",256,["horse"]*8),
    ("large",1536,["photo5"]*4),
]
for n in [16,32,64,128]:
    cases.append((f"scale{n}",256,["horse"]*n))
for k in [1,2,4,8]:
    cases.append((f"duplicates{k}",256,["photo2"]*k+["photo3"]*(8-k)))
with (out/"manifest.csv").open("x") as f:
    writer=csv.writer(f)
    writer.writerow([*prior[0],"license","seed"])
    for kind,side,keys in cases:
        g="fresh-"+kind
        split="fresh" if kind in ("unrelated","product","near","mixed","screens","icons","sprites","burst") else "stress"
        for i,k in enumerate(keys):
            image=Image.open(root/k)
            frame=i%image.n_frames if k=="horse" else 0
            image.seek(frame)
            rgba=image.convert("RGBA")
            rgb=Image.new("RGB",image.size,"white")
            rgb.paste(rgba,mask=rgba.getchannel("A"))
            rgb=rgb.resize((side,side),Image.Resampling.LANCZOS)
            if kind in ("near","large") and i:
                rgb.paste((15,30,60),(10*i,10*i,10*i+24,10*i+24))
            pixels=rgb.tobytes()
            sha=hashlib.sha256(pixels).hexdigest()
            if any(r["pixel_sha256"]==sha for r in prior):
                raise ValueError("historical pixels")
            file=f"{g}-{i}.rgb"
            (out/file).write_bytes(pixels)
            url,license_name=sources[k]
            op=f"frame {frame} white matte Lanczos RGB {side}"
            if kind in ("near","large") and i:
                op+=f" navy 24px patch at {10*i}"
            writer.writerow([split,g,kind,i,side,file,sha,k,hashes[k],url,op,license_name,41100+cases.index((kind,side,keys))])
