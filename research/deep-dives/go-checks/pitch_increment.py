#!/usr/bin/env python3
"""Reproduce GrandOrgue's 13-bit resampling increment pitch-grid arithmetic."""

import math

UPSAMPLE_FACTOR = 1 << 13


def quantized_increment(rate: float) -> int:
    # C++ roundf for positive values: halfway away from zero.
    return math.floor(rate * UPSAMPLE_FACTOR + 0.5)


def cents(rate: float) -> float:
    return 1200.0 * math.log2(rate)


for label, rate in (
    ("unity", 1.0),
    ("44100/96000", 44100.0 / 96000.0),
    ("48000/96000", 48000.0 / 96000.0),
):
    inc = quantized_increment(rate)
    actual = inc / UPSAMPLE_FACTOR
    step = cents((inc + 1) / inc)
    print(
        f"{label:14} requested={rate:.9f} increment={inc:5d} "
        f"actual={actual:.9f} rate_error={cents(actual / rate):+.6f} c "
        f"adjacent_step={step:.6f} c"
    )
