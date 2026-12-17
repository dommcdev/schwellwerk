#!/usr/bin/env python3
"""Reproducible descriptive analysis of the ROAM-JIL Part 1 SOFA file.

Requires Python 3, numpy, scipy, and netCDF4. Run from repository root:
  acoustics-work/.venv/bin/python acoustics-work/analyze_sofa.py
"""

from pathlib import Path
import hashlib
import json

import numpy as np
from netCDF4 import Dataset
from scipy.signal import butter, sosfiltfilt

ROOT = Path(__file__).resolve().parent
SOFA = ROOT / "ROAM-JIL-Omnidirectional.sofa"
OUT = ROOT / "analysis.json"
EXPECTED_MD5 = "bfa34477ad59db9e763b9fe9d6e80c0e"


def sha256(path):
    h = hashlib.md5()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def finite_list(a):
    return [float(x) if np.isfinite(x) else None for x in np.asarray(a).ravel()]


def decay_metrics(x, fs):
    """Peak-aligned energy ratios and Schroeder 20 dB decay interval (linear fit -5 to -25 dB)."""
    x = np.asarray(x, dtype=np.float64)
    peak = int(np.argmax(np.abs(x)))
    x = x[peak:]
    e = x * x
    total = float(e.sum())
    if total <= 0:
        return {
            "peak_sample": peak,
            "early_10ms_pct": None,
            "early_50ms_pct": None,
            "decay_20db_s": None,
        }
    cumulative = np.cumsum(e[::-1])[::-1]
    edc = np.maximum(cumulative / total, np.finfo(float).tiny)
    db = 10.0 * np.log10(edc)
    t = np.arange(len(db)) / fs

    def early(ms):
        n = min(len(e), max(1, round(ms * fs / 1000)))
        return 100.0 * float(e[:n].sum() / total)

    mask = (db <= -5) & (db >= -25)
    if mask.sum() >= 10:
        slope, intercept = np.polyfit(t[mask], db[mask], 1)
        t20 = -20.0 / slope if slope < 0 else None
    else:
        t20 = None
    return {
        "peak_sample": peak,
        "early_10ms_pct": early(10),
        "early_50ms_pct": early(50),
        "decay_20db_s": float(t20) if t20 is not None else None,
    }


def main():
    md5 = sha256(SOFA)
    if md5 != EXPECTED_MD5:
        raise SystemExit(f"MD5 mismatch: got {md5}, expected {EXPECTED_MD5}")
    with Dataset(SOFA) as d:
        fs = float(np.asarray(d.variables["Data.SamplingRate"][:]).ravel()[0])
        ir = np.asarray(d.variables["Data.IR"][:], dtype=np.float64)
        delay = np.asarray(d.variables["Data.Delay"][:], dtype=np.float64)
        src = np.asarray(d.variables["SourcePosition"][:], dtype=np.float64)
        rec = np.asarray(d.variables["ReceiverPosition"][:], dtype=np.float64)
        vars_meta = {
            k: {
                "dimensions": list(v.dimensions),
                "shape": list(v.shape),
                "dtype": str(v.dtype),
                "attributes": {a: str(getattr(v, a)) for a in v.ncattrs()},
            }
            for k, v in d.variables.items()
        }
        global_meta = {a: str(getattr(d, a)) for a in d.ncattrs()}
        dims = {k: len(v) for k, v in d.dimensions.items()}

    # Band-limited decay is reported only where the digital filter is valid.
    bands = [
        (125, 250),
        (250, 500),
        (500, 1000),
        (1000, 2000),
        (2000, 4000),
        (4000, 8000),
    ]
    results = []
    for m in range(ir.shape[0]):
        for r in range(ir.shape[1]):
            x = ir[m, r]
            row = {
                "source_index_M": m,
                "receiver_index_R": r,
                "source_position_raw": finite_list(src[m]),
                "receiver_position_raw": finite_list(rec[r, :, m]),
                "delay_raw": float(delay[m, r]),
                "peak_sample": int(np.argmax(np.abs(x))),
                "peak_time_s": float(np.argmax(np.abs(x)) / fs),
                "peak_abs": float(np.max(np.abs(x))),
                "rms": float(np.sqrt(np.mean(x * x))),
                "decay": decay_metrics(x, fs),
                "bands": {},
            }
            for lo, hi in bands:
                if hi >= fs / 2:
                    continue
                sos = butter(4, [lo, hi], btype="bandpass", fs=fs, output="sos")
                try:
                    y = sosfiltfilt(sos, x)
                    row["bands"][f"{lo}-{hi}Hz"] = decay_metrics(y, fs)
                except ValueError:
                    row["bands"][f"{lo}-{hi}Hz"] = None
            results.append(row)

    # Pair summaries: median over the 108 source-receiver combinations.
    metrics = ["early_10ms_pct", "early_50ms_pct", "decay_20db_s"]
    summary = {}
    for metric in metrics:
        values = [z["decay"][metric] for z in results if z["decay"][metric] is not None]
        summary[metric] = {
            "n": len(values),
            "median": float(np.median(values)) if values else None,
            "p10": float(np.percentile(values, 10)) if values else None,
            "p90": float(np.percentile(values, 90)) if values else None,
        }
    band_summary = {}
    for band in results[0]["bands"]:
        band_summary[band] = {}
        for metric in metrics:
            values = [
                z["bands"][band][metric]
                for z in results
                if z["bands"][band] and z["bands"][band][metric] is not None
            ]
            band_summary[band][metric] = {
                "n": len(values),
                "median": float(np.median(values)) if values else None,
                "p10": float(np.percentile(values, 10)) if values else None,
                "p90": float(np.percentile(values, 90)) if values else None,
            }

    output = {
        "provenance": {
            "file": SOFA.name,
            "bytes": SOFA.stat().st_size,
            "md5": md5,
            "expected_md5": EXPECTED_MD5,
        },
        "global_attributes": global_meta,
        "dimensions": dims,
        "sampling_rate_hz": fs,
        "duration_s": ir.shape[-1] / fs,
        "variables": vars_meta,
        "signal_summary": {
            "pair_count": len(results),
            "finite_samples": int(np.isfinite(ir).sum()),
            "total_samples": int(ir.size),
            "global_abs_peak": float(np.max(np.abs(ir))),
            "pair_peak_time_s_min": float(min(x["peak_time_s"] for x in results)),
            "pair_peak_time_s_max": float(max(x["peak_time_s"] for x in results)),
            "data_delay_min_max_raw": [float(np.min(delay)), float(np.max(delay))],
            "early_and_decay_allband": summary,
            "band_summaries": band_summary,
        },
        "pairs": results,
        "method_notes": [
            "Energy windows and Schroeder decay are aligned to each response's absolute-amplitude peak, not Data.Delay.",
            "Early percentages are fractions of total sampled response energy; they are not calibrated direct/reverberant ratios.",
            "20 dB decay interval is fitted from the -5 to -25 dB segment of an energy-decay curve; it is not an official room rating.",
            "Band results use fourth-order Butterworth SOS forward-backward filtering; endpoint effects may bias estimates.",
            "Source indices M encode SOFA measurements, not necessarily unique physical loudspeaker locations.",
            "Data.IR has no declared units in this file; no absolute SPL is inferred.",
        ],
    }
    OUT.write_text(json.dumps(output, indent=2) + "\n")
    print(
        json.dumps(
            {
                "md5": md5,
                "dimensions": dims,
                "fs": fs,
                "duration_s": ir.shape[-1] / fs,
                "summary": summary,
                "bands": band_summary,
            },
            indent=2,
        )
    )


if __name__ == "__main__":
    main()
