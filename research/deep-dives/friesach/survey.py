#!/usr/bin/env python3
"""Read-only Friesach inventory and stratified audio survey; Python -I compatible."""

import csv, math, pathlib, re, struct, wave, collections, json
import numpy as np
import soundfile as sf

ROOT = pathlib.Path.home() / "programs/GrandOrgue/Organs"
DATA = ROOT / "Data - Friesach"
ODF = ROOT / "Friesach.organ"
OUT = pathlib.Path(__file__).resolve().parent


def chunks(path):
    with path.open("rb") as f:
        head = f.read(12)
        if len(head) < 12 or head[:4] != b"RIFF" or head[8:12] != b"WAVE":
            raise ValueError("not RIFF/WAVE")
        size = struct.unpack_from("<I", head, 4)[0] + 8
        pos = 12
        found = []
        while pos + 8 <= size:
            f.seek(pos)
            h = f.read(8)
            if len(h) < 8:
                break
            tag = h[:4]
            n = struct.unpack("<I", h[4:])[0]
            if pos + 8 + n > size:
                raise ValueError("chunk beyond RIFF extent")
            if tag == b"smpl":
                d = f.read(min(n, 36))
                loops = struct.unpack_from("<I", d, 28)[0] if len(d) >= 36 else 0
                f.seek(pos + 8)
                rec = []
                for i in range(loops):
                    b = f.read(24)
                    if len(b) < 24:
                        break
                    rec.append(struct.unpack("<6I", b))
                found += [(x[2], x[3], x[4], x[5]) for x in rec]
            pos += 8 + n + (n & 1)
        return found


def parse_odf():
    text = ODF.read_text(encoding="utf-8-sig", errors="replace")
    sections = []
    name = ""
    for line in text.splitlines():
        m = re.match(r"^\[([^]]+)\]", line)
        if m:
            if name:
                sections.append((name, lines))
            name = m.group(1)
            lines = []
        elif name and "=" in line:
            k, v = line.split("=", 1)
            lines.append((k, v))
    if name:
        sections.append((name, lines))
    rows = []
    for sec, lines in sections:
        vals = dict(lines)
        if not sec.startswith("Rank"):
            continue
        for k, v in lines:
            m = re.fullmatch(r"Pipe(\d+)", k)
            if not m or not v.lower().endswith(".wav"):
                continue
            n = m.group(1)
            prefix = "Pipe" + n
            rel = []
            for key, val in lines:
                q = re.fullmatch(prefix + r"Release(\d+)", key)
                if q:
                    rel.append((int(q.group(1)), val))
            maxpress = []
            for key, val in lines:
                q = re.fullmatch(prefix + r"Release(\d+)(?:MaxKeyPressTime)", key)
                if q:
                    maxpress.append((int(q.group(1)), val))
            rows.append((sec, vals.get("Name", ""), int(n), v, len(rel), rel, maxpress))
    return rows


files = sorted(DATA.rglob("*.wav"))
errors = []
inventory = []
ext = collections.Counter()
layouts = collections.Counter()
loops = 0
loopfiles = 0
for p in files:
    try:
        info = sf.info(str(p))
        fmt = (info.channels, info.subtype, info.samplerate, info.frames)
        ls = chunks(p)
        loops += len(ls)
        loopfiles += bool(ls)
        family = p.relative_to(DATA).parts[0]
        inventory.append(
            (
                family,
                p.relative_to(DATA).as_posix(),
                fmt[0],
                fmt[1],
                fmt[2],
                fmt[3],
                fmt[3] / fmt[2],
                p.stat().st_size,
                len(ls),
                json.dumps(ls, separators=(",", ":")),
            )
        )
        ext[(family, *fmt[:3])] += 1
        layouts[(fmt[0], fmt[1], fmt[2])] += 1
    except Exception as e:
        errors.append((str(p.relative_to(DATA)), str(e)))
with (OUT / "wav-inventory.csv").open("w", newline="") as f:
    w = csv.writer(f)
    w.writerow(
        [
            "family",
            "path",
            "channels",
            "bits",
            "sample_rate",
            "frames",
            "duration_s",
            "bytes",
            "loop_count",
            "loops_start_end_fraction_playcount",
        ]
    )
    w.writerows(inventory)

odf = parse_odf()
with (OUT / "odf-pipes.csv").open("w", newline="") as f:
    w = csv.writer(f)
    w.writerow(
        [
            "rank_section",
            "rank_name",
            "pipe_number",
            "attack_path",
            "release_count",
            "release_paths",
            "release_max_keypress_ms",
        ]
    )
    for sec, name, n, path, nr, rel, mp in odf:
        w.writerow([sec, name, n, path, nr, json.dumps(rel), json.dumps(mp)])

# Deterministic, bounded sample: at most 5 attack files per rank, spread over pitch.
byrank = collections.defaultdict(list)
for row in odf:
    sec, name, n, path, nr, rel, mp = row
    if "\\A" in path and path.lower().endswith(".wav"):
        byrank[(sec, name)].append(row)
pitchrows = []
for (sec, name), rs in sorted(byrank.items()):
    rs = sorted(rs, key=lambda x: x[2])
    chosen = (
        [
            rs[round(i * (len(rs) - 1) / min(4, len(rs) - 1))]
            for i in range(min(5, len(rs)))
        ]
        if len(rs) > 1
        else rs
    )
    for r in chosen:
        relpath = r[3].replace("\\", "/")
        p = DATA / relpath.removeprefix("Data - Friesach/")
        try:
            x, sr = sf.read(str(p), dtype="float32", always_2d=True)
            x = x.mean(axis=1)
            # Downsample by integer factor to <=12 kHz, bounded segment [0.25, 2.25] seconds.
            dec = max(1, sr // 12000)
            z = x[int(0.25 * sr) : int(min(2.25, len(x) / sr) * sr) : dec]
            fs = sr / dec
            if len(z) < int(fs * 0.5):
                raise ValueError("short usable segment")
            z = z - np.mean(z)
            nfft = 1 << (len(z) - 1).bit_length()
            spec = np.abs(np.fft.rfft(z * np.hanning(len(z)), n=nfft))
            freqs = np.fft.rfftfreq(nfft, 1 / fs)
            # Harmonic product over plausible fundamental range; refine each peak quadratically.
            lo = max(1, int(40 * nfft / fs))
            hi = min(len(spec) - 1, int(1600 * nfft / fs))
            candidates = []
            for k in range(lo, hi):
                score = sum(
                    math.log(float(spec[min(len(spec) - 1, h * k)]) + 1e-20)
                    for h in range(1, 7)
                )
                candidates.append((score, k))
            _, k = max(candidates)
            delta = (
                0.5
                * (math.log(spec[k - 1] + 1e-20) - math.log(spec[k + 1] + 1e-20))
                / (
                    math.log(spec[k - 1] + 1e-20)
                    - 2 * math.log(spec[k] + 1e-20)
                    + math.log(spec[k + 1] + 1e-20)
                )
            )
            f0 = (k + delta) * fs / nfft
            midi = 69 + 12 * math.log2(f0 / 440)
            cents = 100 * (midi - round(midi))
            # Stability estimate: independent 0.5 s frames, same harmonic score, report robust spread.
            estimates = []
            for start in range(0, len(z) - int(0.5 * fs) + 1, int(0.5 * fs)):
                a = z[start : start + int(0.5 * fs)]
                nn = 1 << (len(a) - 1).bit_length()
                sp = np.abs(np.fft.rfft(a * np.hanning(len(a)), n=nn))
                ff = np.fft.rfftfreq(nn, 1 / fs)
                valid = np.flatnonzero(
                    (ff >= max(40, f0 * 0.75)) & (ff <= min(1600, f0 * 1.25))
                )
                if len(valid):
                    estimates.append(ff[valid[np.argmax(sp[valid])]])
            pitchrows.append(
                [
                    sec,
                    name,
                    r[2],
                    relpath,
                    len(x) / sr,
                    round(f0, 3),
                    round(cents, 2),
                    len(estimates),
                    round(float(np.std(estimates)), 3) if estimates else "",
                    round(float(np.max(np.abs(x))), 5),
                    round(float(np.sqrt(np.mean(x * x))), 5),
                    "",
                ]
            )
        except Exception as e:
            pitchrows.append(
                [sec, name, r[2], relpath, "", "", "", 0, "", "", "", str(e)]
            )
with (OUT / "pitch-sample.csv").open("w", newline="") as f:
    w = csv.writer(f)
    w.writerow(
        [
            "rank_section",
            "rank_name",
            "pipe_number",
            "attack_path",
            "duration_s",
            "f0_hz_hps",
            "nearest_et_cents",
            "stability_frames",
            "frame_peak_frequency_sd_hz",
            "peak",
            "rms",
            "error",
        ]
    )
    w.writerows(pitchrows)
summary = {
    "wav_count": len(files),
    "wav_ok": len(inventory),
    "wav_errors": len(errors),
    "directories": len(set(x[0] for x in inventory)),
    "format_counts": {str(k): v for k, v in layouts.items()},
    "loop_file_count": loopfiles,
    "loop_region_count": loops,
    "odf_attack_pipe_entries": len(odf),
    "odf_rank_sections": len(byrank),
    "release_entry_total": sum(x[4] for x in odf),
    "pitch_sample_rows": len(pitchrows),
    "pitch_errors": sum(bool(x[-1]) for x in pitchrows),
    "errors": errors[:100],
}
(OUT / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")
print(json.dumps(summary, indent=2))
