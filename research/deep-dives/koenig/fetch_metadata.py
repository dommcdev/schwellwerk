#!/usr/bin/env python3
"""Fetch and verify only small metadata for the versioned Koenig Zenodo record."""

import argparse
import hashlib
import json
from pathlib import Path
from urllib.request import urlopen

RECORD = "20445756"
API = f"https://zenodo.org/api/records/{RECORD}"


def fetch(url):
    with urlopen(url, timeout=60) as response:
        return response.read()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, default=Path("/tmp/opencode/koenig"))
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)

    payload = fetch(API)
    metadata = json.loads(payload)
    (args.output / "record.json").write_bytes(payload)
    print("Version DOI:", metadata.get("doi"))
    for item in metadata.get("files", []):
        print(
            f"Manifest: {item['key']} | {item['size']} bytes | {item.get('checksum')}"
        )

    item = next(item for item in metadata["files"] if item["key"] == "README.md")
    body = fetch(item["links"]["self"])
    digest = hashlib.md5(body).hexdigest()
    expected = item["checksum"].removeprefix("md5:")
    if digest != expected:
        raise SystemExit(f"README MD5 mismatch: expected {expected}, got {digest}")
    (args.output / "dataset-README.md").write_bytes(body)
    print(f"README.md: {len(body)} bytes; MD5 verified ({digest})")
    print("Archive intentionally not downloaded.")
    print("README documents PR_data: 6 x 15,360,000, duration 300 s.")
    print("Implied rate from those dimensions: 51,200 samples/s/channel.")


if __name__ == "__main__":
    main()
