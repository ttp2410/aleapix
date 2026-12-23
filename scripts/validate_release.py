"""Run local release gates and preserve status/logs without publication."""
import subprocess
from pathlib import Path
import sys

out = Path(sys.argv[1])
out.mkdir(parents=True)
commands = {
    "fmt": ["cargo", "fmt", "--all", "--check"],
    "clippy": ["cargo", "clippy", "--workspace", "--all-targets", "--all-features", "--locked", "--offline", "--", "-D", "warnings"],
    "test-debug": ["cargo", "test", "--workspace", "--locked", "--offline"],
    "test-release": ["cargo", "test", "--workspace", "--release", "--locked", "--offline"],
    "doc": ["cargo", "doc", "--workspace", "--no-deps", "--locked", "--offline"],
    "build-release": ["cargo", "build", "--workspace", "--release", "--locked", "--offline"],
}
failed = []
with (out / "validation.tsv").open("x") as statuses:
    for name, cmd in commands.items():
        with (out / (name + ".log")).open("x") as log:
            result = subprocess.run(cmd, stdout=log, stderr=subprocess.STDOUT)
        print(name, result.returncode, sep="\t", file=statuses, flush=True)
        print(name, result.returncode, flush=True)
        if result.returncode:
            failed.append(name)
if failed:
    raise SystemExit("Failed: " + ", ".join(failed))
