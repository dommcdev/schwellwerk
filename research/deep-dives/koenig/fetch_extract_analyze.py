#!/usr/bin/env python3
"""Range-fetch Koenig's two small metrics MAT members and summarize them."""

import argparse
import struct
import urllib.request
import zlib
from pathlib import Path

import numpy as np
from scipy.io import loadmat
from scipy.stats import pearsonr, t

URL = "https://zenodo.org/api/records/20445756/files/Archive.zip/content"
ARCHIVE_SIZE = 14914825360


def fetch_range(start, length):
    end = start + length - 1
    request = urllib.request.Request(
        URL,
        headers={"Range": f"bytes={start}-{end}", "Accept-Encoding": "identity"},
    )
    with urllib.request.urlopen(request, timeout=120) as response:
        expected = f"bytes {start}-{end}/{ARCHIVE_SIZE}"
        if response.status != 206 or response.headers.get("Content-Range") != expected:
            raise RuntimeError(
                f"Unexpected range response: {response.status}, "
                f"{response.headers.get('Content-Range')!r}"
            )
        data = response.read(length + 1)
        if len(data) != length:
            raise RuntimeError(f"Short range body: expected {length}, got {len(data)}")
        return data


def find_members():
    tail = fetch_range(ARCHIVE_SIZE - 512, 512)
    locator_pos = tail.rfind(b"PK\x06\x07")
    if locator_pos < 0:
        raise RuntimeError("ZIP64 locator not found in archive tail")
    zip64_offset = struct.unpack_from("<4sIQI", tail, locator_pos)[2]
    zip64 = fetch_range(zip64_offset, 56)
    if zip64[:4] != b"PK\x06\x06":
        raise RuntimeError("Invalid ZIP64 end record")
    fields = struct.unpack_from("<4sQ2H2I4Q", zip64)
    directory_size, directory_offset = fields[-2:]
    directory = fetch_range(directory_offset, directory_size)
    members = {}
    pos = 0
    while pos < len(directory):
        if directory[pos : pos + 4] != b"PK\x01\x02":
            raise RuntimeError(f"Invalid central directory entry at {pos}")
        fields = struct.unpack_from("<4s6H3I5H2I", directory, pos)
        name_size, extra_size, comment_size = fields[10:13]
        name_start = pos + 46
        name = directory[name_start : name_start + name_size].decode()
        extra = directory[name_start + name_size : name_start + name_size + extra_size]
        compressed_size, uncompressed_size, local_offset = (
            fields[8],
            fields[9],
            fields[-1],
        )
        zip64_values = []
        extra_pos = 0
        while extra_pos < len(extra):
            tag, size = struct.unpack_from("<HH", extra, extra_pos)
            value = extra[extra_pos + 4 : extra_pos + 4 + size]
            extra_pos += 4 + size
            if tag == 1:
                value_pos = 0
                for original in (uncompressed_size, compressed_size, local_offset):
                    if original == 0xFFFFFFFF:
                        zip64_values.append(
                            struct.unpack_from("<Q", value, value_pos)[0]
                        )
                        value_pos += 8
                break
        value_pos = 0
        if uncompressed_size == 0xFFFFFFFF:
            uncompressed_size = zip64_values[value_pos]
            value_pos += 1
        if compressed_size == 0xFFFFFFFF:
            compressed_size = zip64_values[value_pos]
            value_pos += 1
        if local_offset == 0xFFFFFFFF:
            local_offset = zip64_values[value_pos]
        members[name] = (
            fields[4],
            fields[7],
            compressed_size,
            uncompressed_size,
            local_offset,
        )
        pos += 46 + name_size + extra_size + comment_size
    return members


def extract_member(member, info, output):
    method, expected_crc, compressed_size, uncompressed_size, local_offset = info
    local = fetch_range(local_offset, 30)
    if local[:4] != b"PK\x03\x04":
        raise RuntimeError(f"Invalid local header for {member}")
    name_size, extra_size = struct.unpack_from("<HH", local, 26)
    compressed = fetch_range(
        local_offset + 30 + name_size + extra_size, compressed_size
    )
    if method == 8:
        data = zlib.decompress(compressed, -15)
    elif method == 0:
        data = compressed
    else:
        raise RuntimeError(f"Unsupported ZIP compression method {method}")
    actual_crc = zlib.crc32(data) & 0xFFFFFFFF
    if len(data) != uncompressed_size or actual_crc != expected_crc:
        raise RuntimeError(
            f"Integrity mismatch for {member}: size {len(data)}/{uncompressed_size}, "
            f"CRC {actual_crc:08x}/{expected_crc:08x}"
        )
    path = output / Path(member).name
    path.write_bytes(data)
    print(f"{member}: {len(data)} bytes; CRC32 verified ({actual_crc:08x})")
    return path


def summarize(path):
    mat = loadmat(path, squeeze_me=True, struct_as_record=False)
    struct = mat["data_proc"]
    data = {
        name: np.asarray(getattr(struct, name), dtype=float).reshape(-1)
        for name in struct._fieldnames
    }
    for field in (
        "Ppall_mean",
        "Ppall_std",
        "Pgrv_mean",
        "Pgrv_std",
        "Pf_mean",
        "Pf_std",
        "PRTgrv_mean",
        "PRTf_mean",
        "PRTft",
        "t10grv",
        "t10ft",
        "t10rad",
        "PRTrad",
        "Prad",
        "F1",
    ):
        values = data[field]
        print(
            f"{field}: n={np.isfinite(values).sum()} "
            f"mean={np.nanmean(values):.9g} min={np.nanmin(values):.9g} "
            f"max={np.nanmax(values):.9g}"
        )
    for label, values in (
        ("Pgrv_mean - Pf_mean", data["Pgrv_mean"] - data["Pf_mean"]),
        ("t10ft - t10grv", data["t10ft"] - data["t10grv"]),
        ("t10rad - t10ft", data["t10rad"] - data["t10ft"]),
        ("PRTf_mean - PRTgrv_mean", data["PRTf_mean"] - data["PRTgrv_mean"]),
    ):
        print(
            f"{label}: mean={np.mean(values):.9g} min={np.min(values):.9g} max={np.max(values):.9g}"
        )
        half_width = (
            t.ppf(0.975, len(values) - 1)
            * np.std(values, ddof=1)
            / np.sqrt(len(values))
        )
        print(
            f"  mean 95% t interval: "
            f"[{np.mean(values) - half_width:.9g}, {np.mean(values) + half_width:.9g}]"
        )
    return data


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, default=Path("/tmp/opencode/koenig"))
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    members = find_members()
    data_path = extract_member(
        "MetricsExtracted/data_proc.mat",
        members["MetricsExtracted/data_proc.mat"],
        args.output,
    )
    key_path = extract_member(
        "MetricsExtracted/MaxNegKeyVelocities.mat",
        members["MetricsExtracted/MaxNegKeyVelocities.mat"],
        args.output,
    )
    print("\nPer-entry data_proc summaries:")
    data = summarize(data_path)
    key_mat = loadmat(key_path, squeeze_me=True)
    velocity = np.asarray(key_mat["MaxNegVelocity_m_s"], dtype=float)
    finite = velocity[np.isfinite(velocity)]
    column_means = np.nanmean(velocity, axis=0)
    print(
        f"\nMaxNegVelocity_m_s: shape={velocity.shape}, finite={finite.size}, "
        f"NaN={np.isnan(velocity).sum()}, range={finite.min():.9g}..{finite.max():.9g} m/s"
    )
    print(
        "Per-column trial-mean velocity: "
        f"mean={np.mean(column_means):.9g}, "
        f"range={column_means.min():.9g}..{column_means.max():.9g} m/s"
    )
    print("\nExploratory entry-level Pearson correlations (Fisher 95% intervals):")
    correlations = (
        ("mean key velocity", column_means, "t10rad", data["t10rad"]),
        ("mean key velocity", column_means, "PRTrad", data["PRTrad"]),
        ("Pgrv_mean", data["Pgrv_mean"], "t10grv", data["t10grv"]),
        ("Pf_mean", data["Pf_mean"], "PRTrad", data["PRTrad"]),
    )
    for x_name, x, y_name, y in correlations:
        result = pearsonr(x, y)
        fisher_z = np.arctanh(result.statistic)
        margin = 1.96 / np.sqrt(len(x) - 3)
        interval = np.tanh([fisher_z - margin, fisher_z + margin])
        print(
            f"{x_name} vs {y_name}: r={result.statistic:.6f}, "
            f"95%=[{interval[0]:.6f}, {interval[1]:.6f}], p={result.pvalue:.6g}"
        )


if __name__ == "__main__":
    main()
