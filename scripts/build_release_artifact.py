"""Package and verify the locally built macOS AArch64 experimental CLI."""
import hashlib
import os
import platform
import shutil
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

if platform.system() != "Darwin" or platform.machine() != "arm64":
    raise SystemExit("This artifact recipe requires the verified macOS arm64 host")
binary, notices, output = (Path(arg).resolve() for arg in sys.argv[1:])
if output.exists():
    raise FileExistsError(output)
version = "v0.1.0-alpha.1"
stem = f"aleapix-{version}-macos-aarch64"
with tempfile.TemporaryDirectory() as temporary:
    directory = Path(temporary) / stem
    directory.mkdir()
    shutil.copy2(binary, directory / "aleapix")
    for name in ("LICENSE-MIT", "LICENSE-APACHE"):
        shutil.copyfile(name, directory / name)
    shutil.copytree(notices, directory / "third-party-notices")
    shutil.copyfile("docs/releases/v0.1.0-alpha.1.md", directory / "RELEASE_NOTES.md")
    (directory / "README.txt").write_text(
        "Aleapix Experimental Alpha 0.1.0-alpha.1\n"
        "macOS arm64; local validation artifact.\n"
        "Run ./aleapix --help. Archive formats ALP 0.1 and 0.2 are experimental.\n"
        "See RELEASE_NOTES.md and bundled license and dependency notices.\n"
    )
    with tarfile.open(output, "x:gz") as tar:
        tar.add(directory, arcname=stem)
    extracted = Path(temporary) / "extracted"
    extracted.mkdir()
    with tarfile.open(output) as tar:
        tar.extractall(extracted, filter="data")
    executable = extracted / stem / "aleapix"
    assert hashlib.sha256(executable.read_bytes()).digest() == hashlib.sha256(binary.read_bytes()).digest()
    subprocess.run(["codesign", "--verify", str(executable)], check=True)
    env = dict(os.environ, ALEAPIX_SMOKE_BINARY=str(executable))
    subprocess.run(["cargo", "test", "--release", "--locked", "--offline", "-p", "aleapix-cli", "--test", "release_smoke", "--", "--nocapture"], env=env, check=True)
print(hashlib.sha256(output.read_bytes()).hexdigest(), output.name)
