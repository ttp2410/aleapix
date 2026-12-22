"""Generate additional valid ALP seeds from the checked-in 0.1 fixture."""
import hashlib
import struct
from pathlib import Path

root = Path(__file__).resolve().parents[1]
out = root / "fuzz/corpus/release"
out.mkdir(exist_ok=True)
old = root / "crates/aleapix-core/tests/golden.alp"
base = old.read_bytes()
# Reuse the golden independent Zstandard frame for the reference and residual.
frame = base[128:]
entry = struct.Struct("<IIBBHQIII")
def make(entries, frames):
    table = b"".join(entry.pack(*e) for e in entries)
    offset = 48 + len(table) + 48 * len(frames)
    for f in frames:
        table += struct.pack("<QQ", offset, len(f)) + hashlib.sha256(f).digest()
        offset += len(f)
    return b"ALP\x00\x00\x01\x00\x00" + struct.pack("<II", len(entries), len(frames)) + hashlib.sha256(table).digest() + table + b"".join(frames)

(out / "reference.alp").write_bytes(make([
    (2,1,3,2,0,1,0,0,0),
    (2,1,3,4,0,9,1,0,0),
], [frame,frame]))
(out / "dedup.alp").write_bytes(make([
    (2,1,3,5,0,1,0,0,0),
    (2,1,3,5,0,8,0,0,0),
], [frame]))
for name in ("golden.alp", "golden-webp.alp"):
    (out / name).write_bytes((root / "crates/aleapix-core/tests" / name).read_bytes())
(out / "truncated.alp").write_bytes(base[:-1])
