"""Hash lossless native PNG evidence without modifying the capture files."""

import hashlib
import json


def sha256_file(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def png_manifest(directory, expected_size):
    # Pillow is only required for pixel tooling, not for running other tools.
    from PIL import Image

    frames = {}
    for path in sorted(directory.glob("*.png")):
        with path.open("rb") as stream:
            header = stream.read(26)
            stream.seek(0)
            png_sha256 = hashlib.file_digest(stream, "sha256").hexdigest()
            stream.seek(0)
            with Image.open(stream, formats=["PNG"]) as image:
                if len(header) != 26 or header[24] != 8 or image.n_frames != 1:
                    raise ValueError(f"expected a single 8-bit native PNG: {path}")
                if image.size != expected_size:
                    raise ValueError(f"{path}: expected {expected_size}, got {image.size}")
                rgba = image.convert("RGBA").tobytes()
                frames[path.stem] = {
                    "file": path.name, "size": list(image.size), "png_sha256": png_sha256,
                    "rgba_sha256": hashlib.sha256(rgba).hexdigest(),
                }
    return frames


def compare_manifest(reference_path, capture):
    raw = reference_path.read_bytes()
    reference = json.loads(raw)
    expected = reference["rgba_sha256"]
    actual = capture["rgba_sha256"]
    return {
        "reference_manifest_sha256": hashlib.sha256(raw).hexdigest(),
        "same_clock": reference["clock_source_sha256"] == capture["clock_source_sha256"],
        "different_frames": sorted(name for name in expected.keys() & actual.keys()
                                   if expected[name] != actual[name]),
        "missing_frames": sorted(expected.keys() - actual.keys()),
        "extra_frames": sorted(actual.keys() - expected.keys()),
    }
