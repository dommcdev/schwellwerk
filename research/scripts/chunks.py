import pathlib
import re
import struct

import soundfile as sf

root = pathlib.Path.home() / "programs/GrandOrgue/Organs"
data = root / "Data - Friesach"
for folder in ["HW Principal 8", "HW Rohrflote 8", "HW Trompete 8"]:
    for kind in ["A0", "R0", "R1", "R2", "R3"]:
        p = data / folder / kind / "060-c.wav"
        b = p.read_bytes()
        pos = 12
        sm = []
        while pos + 8 <= len(b):
            tag = b[pos : pos + 4]
            size = struct.unpack_from("<I", b, pos + 4)[0]
            dat = b[pos + 8 : pos + 8 + size]
            if tag == b"smpl" and len(dat) >= 36:
                n = struct.unpack_from("<I", dat, 28)[0]
                for j in range(n):
                    a = 36 + j * 24
                    sm.append(struct.unpack_from("<6I", dat, a))
            pos += 8 + size + (size % 2)
        print(
            folder,
            kind,
            "samples",
            sf.info(str(p)).duration,
            "bytes",
            len(b),
            "smpl",
            sm,
        )
# ODF full-path relevant metadata target pipe key 25 (midi60 index pipe 25)
s = (root / "Friesach.organ").read_text(encoding="utf-8-sig")
for name, folder in [
    ("Principal", "HW Principal 8"),
    ("Flute", "HW Rohrflote 8"),
    ("Reed", "HW Trompete 8"),
]:
    target = f"Pipe025=Data - Friesach\\{folder}\\A0\\060-c.wav"
    block = next(
        section
        for section in re.split(r"(?m)^\[", s)
        if section.startswith("Rank") and target in section.splitlines()
    )
    for line in block.splitlines():
        if line.startswith(("Pipe025=", "Pipe025Release", "Pipe025AttackCount=")):
            print(name, line)
