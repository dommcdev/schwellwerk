import os
import pathlib
import subprocess
import tempfile

import numpy as np
import soundfile as sf

root = pathlib.Path.home() / "programs/GrandOrgue/Organs"
data = root / "Data - Friesach"
odf = root / "Friesach.organ"
# targeted set: principal/flute/reed mid-C representative
stops = {
    "Principal": "HW Principal 8",
    "Flute": "HW Rohrflote 8",
    "Reed": "HW Trompete 8",
}
for label, folder in stops.items():
    p = data / folder / "A0" / "060-c.wav"
    print("\n", label, p)
    info = sf.info(str(p))
    print(info)
    x, sr = sf.read(str(p), dtype="float32", always_2d=True)
    print(
        "duration",
        len(x) / sr,
        "peak",
        np.max(np.abs(x)),
        "rms",
        np.sqrt(np.mean(x * x)),
    )
    # attack envelope 10-90%; consecutive 10ms RMS windows
    mono = x.mean(axis=1)
    win = max(1, int(sr * 0.01))
    rms = np.sqrt(np.mean(mono[: len(mono) // win * win].reshape(-1, win) ** 2, axis=1))
    peak = rms.max()
    ix = np.where(rms >= peak * 0.1)[0]
    i90 = np.where(rms >= peak * 0.9)[0]
    print("rise 10 to 90 ms", ((i90[0] - ix[0]) * 10 if len(ix) and len(i90) else None))
    # spectrum from 0.5 to 2.5 seconds, dominant peak + harmonics
    seg = mono[int(0.5 * sr) : int(min(2.5, len(mono) / sr) * sr)]
    n = len(seg)
    spec = np.abs(np.fft.rfft(seg * np.hanning(n)))
    fr = np.fft.rfftfreq(n, 1 / sr)
    inds = np.where((fr > 100) & (fr < 1500))[0]
    f = fr[inds[np.argmax(spec[inds])]]
    midi = 69 + 12 * np.log2(f / 440)
    print("pitch", f, "midi", midi, "deviation cents", 100 * (midi - round(midi)))
    # fluctuation segments
    frames = np.array(
        [
            np.sqrt(np.mean(seg[i : i + int(0.05 * sr)] ** 2))
            for i in range(0, len(seg) - int(0.05 * sr), int(0.01 * sr))
        ]
    )
    print("RMS CV percent", np.std(frames) / np.mean(frames) * 100)
    print(
        "harmonics dBc",
        [
            (
                k,
                round(
                    20
                    * np.log10(
                        (spec[np.argmin(abs(fr - k * f))] + 1e-15)
                        / (spec[np.argmin(abs(fr - f))] + 1e-15)
                    ),
                    1,
                ),
            )
            for k in range(1, 9)
        ],
    )
    # FLAC test
    with tempfile.NamedTemporaryFile(suffix=".flac") as tf:
        subprocess.run(["flac", "-f", "-s", "-o", tf.name, str(p)], check=True)
        ratio = os.path.getsize(tf.name) / p.stat().st_size
    print("flac ratio", ratio)
