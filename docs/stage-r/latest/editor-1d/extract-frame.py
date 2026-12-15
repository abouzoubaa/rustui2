"""Reconstruct and verify one captured RGBA frame (Python 3.14+, standard library)."""

import argparse
import hashlib
import json
import struct
import zlib
from compression import zstd
from pathlib import Path
from zipfile import ZipFile


def png_chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


def extract(bundle, sequence, stage, key, output):
    with ZipFile(bundle) as archive:
        manifest = json.loads(archive.read("frames.json"))
        width, height = manifest["width"], manifest["height"]
        length = width * height * 4
        frame = 0
        for recorded_stage, recorded_key, blob, rgba, *_ in manifest["sequences"][sequence]:
            delta = zstd.decompress(archive.read(f"xor/{blob}.zst"))
            if len(delta) != length or hashlib.sha256(delta).hexdigest() != blob:
                raise ValueError("invalid frame delta")
            frame ^= int.from_bytes(delta, "little")
            if (recorded_stage, recorded_key) != (stage, key):
                continue
            pixels = frame.to_bytes(length, "little")
            if hashlib.sha256(pixels).hexdigest() != rgba:
                raise ValueError("reconstructed RGBA digest differs from the Metal readback")
            stride = width * 4
            rows = b"".join(b"\0" + pixels[i:i + stride] for i in range(0, length, stride))
            header = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
            output.write_bytes(b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", header)
                               + png_chunk(b"IDAT", zlib.compress(rows)) + png_chunk(b"IEND", b""))
            return
    raise ValueError("the requested stage and key are absent")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", type=Path)
    parser.add_argument("sequence", help="e.g. after-borrow or tag-copy")
    parser.add_argument("stage", choices=["initial", "first", "settled"])
    parser.add_argument("key", type=int)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    extract(args.bundle, args.sequence, args.stage, args.key, args.output)
