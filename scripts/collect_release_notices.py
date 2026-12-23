"""Copy available Cargo package license texts and notices to a distribution staging directory."""
import json
import shutil
import subprocess
import sys
from pathlib import Path

dest = Path(sys.argv[1])
dest.mkdir(parents=True, exist_ok=True)
meta = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--offline", "--format-version", "1"], text=True))
with (dest / "inventory.tsv").open("w") as report:
    print("package\tversion\tdeclared_license\tnotice_files", file=report)
    for p in sorted(meta["packages"], key=lambda p: (p["name"], p["version"])):
        if not p["source"]:
            continue
        root = Path(p["manifest_path"]).parent
        # Preserve upstream license/notice file contents and relative names,
        # including vendored source files' separate notices.
        files = []
        for f in root.rglob("*"):
            if f.is_file() and (f.name.lower().startswith(("license", "licence", "copying", "copyright", "notice", "authors")) or any(part.lower() == "licenses" for part in f.relative_to(root).parts[:-1])):
                files.append(f)
        if p["license_file"]:
            files.append(root / p["license_file"])
        files = sorted(set(files))
        for src in files:
            target = dest / f"{p['name']}-{p['version']}" / src.relative_to(root)
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, target)
        print(p["name"], p["version"], p["license"] or "", "; ".join(str(f.relative_to(root)) for f in files), sep="\t", file=report)
