"""Compile Kit's real lib.rs and run matching libtest IDs in an isolated workspace."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tomllib

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "scripts"))
from stage_work_budget_fixture import stage

CARGO = [ROOT / "scripts/with-pinned-toolchain", "cargo"]


def inline(value):
    if isinstance(value, dict):
        return "{ " + ", ".join(f"{k} = {inline(v)}" for k, v in value.items()) + " }"
    return json.dumps(value)


def prepare(dest, package):
    dest.mkdir()
    stage(ROOT, dest)
    lock = tomllib.loads((ROOT / "crates/rustui-gpui-base/Cargo.lock").read_text())
    def unpack(name):
        pkg, = (p for p in lock["package"] if p["name"] == name)
        dirname = f'{name}-{pkg["version"]}'
        cache = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")) / "registry/cache"
        archive = next(cache.glob(f"*/{dirname}.crate"), None)
        if archive is None:
            raise FileNotFoundError(f"Seed {dirname}.crate in {cache} from the registry before the offline build")
        if hashlib.sha256(archive.read_bytes()).hexdigest() != pkg["checksum"]:
            raise ValueError(f"checksum mismatch for {archive}")
        with tarfile.open(archive) as source:
            source.extractall(dest, filter="data")
        return dirname

    archive_name = unpack("indoc")
    histogram = unpack("hdrhistogram")
    fast = dest / "crates/rustui-gpui-fast/Cargo.toml"
    fast.write_text(fast.read_text().replace("[dependencies.hdrhistogram]", f'[dependencies.hdrhistogram]\npath = "../../{histogram}"'))
    # A workspace member with the real library as its test target avoids resolving
    # excluded packages' unrelated bench, example and optional language dependencies.
    member = dest / "crates" / (package + "-unit-tests")
    member.mkdir()
    owned = ROOT / "crates" / ("rustui-" + package)
    (member / "src").symlink_to(owned / "src", target_is_directory=True)
    manifest = tomllib.loads((owned / "Cargo.toml").read_text())
    features = ["gpui-fast", "test-support"]
    lines = ['[package]', f'name = "{member.name}"', 'version = "0.1.0"', 'edition = "2024"',
             '[lib]', f'name = "{package.replace("-", "_")}"', 'path = "src/lib.rs"', '[features]',
             f'default = {inline(features)}']
    for feature in sorted(set(manifest["features"]) | set(features)):
        if feature != "default":
            lines.append(f'{json.dumps(feature)} = []')
    selected = {"image", *features}
    for section, deps in [
        ("dependencies", manifest["dependencies"]),
        *((f'target.{json.dumps(cfg)}.dependencies', target["dependencies"])
          for cfg, target in manifest["target"].items() if "dependencies" in target),
    ]:
        lines.append(f"[{section}]")
        for name, spec in deps.items():
            spec = dict(spec)
            if spec.pop("optional", False) and name not in selected:
                continue
            if name == "gpui-fast":
                spec.setdefault("features", []).extend(manifest["dev-dependencies"]["gpui-fast"]["features"])
            lines.append(f"{name} = {inline(spec)}")
    lines.extend(["[dev-dependencies]", f'indoc = {{path = "../../{archive_name}"}}'])
    lines.append('gpui_fast_platform = {package = "gpui-fast-platform", path = "../rustui-gpui-fast-platform", features = ["font-kit", "runtime_shaders", "bench-support", "wayland", "x11", "multithreaded"]}')
    for cfg, target in manifest["target"].items():
        if deps := target.get("dev-dependencies"):
            lines.append(f'[target.{json.dumps(cfg)}.dev-dependencies]')
            lines.extend(f"{name} = {inline(spec)}" for name, spec in deps.items())
    lines.extend(["[lints]", "workspace = true"])
    (member / "Cargo.toml").write_text("\n".join(lines) + "\n")
    workspace = dest / "Cargo.toml"
    workspace.write_text(workspace.read_text().replace("exclude = [", f'exclude = [\n    "{archive_name}", "{histogram}",').replace('\nmembers = [', f'\nmembers = [\n    "crates/{member.name}",'))
    subprocess.run(CARGO + ["update", "-p", "gpui-base", "--offline"], cwd=dest, check=True)


def run(dest, package, selectors):
    os.environ.setdefault("CARGO_TARGET_DIR", str(Path.home() / ".cache/rustui-target"))
    if not dest.exists():
        prepare(dest, package)
    build = subprocess.run(CARGO + ["test", "-p", package + "-unit-tests", "--lib", "--no-run",
                                    "--locked", "--offline", "--message-format=json-render-diagnostics"],
                           cwd=dest, stdout=subprocess.PIPE, text=True, check=True)
    binary, = (a["executable"] for line in build.stdout.splitlines()
               if (a := json.loads(line)).get("executable"))
    listing = subprocess.check_output([binary, "--list"], cwd=dest, text=True).splitlines()
    (dest / "libtest-ids.txt").write_text("\n".join(listing) + "\n")
    for selector in selectors:
        selected = [line for line in listing if line.endswith(": test") and selector in line[:-6]]
        if not selected:
            raise ValueError(f"no test IDs for {selector}")
        print("\n".join(selected), flush=True)
        subprocess.run([binary, selector, "--test-threads=1", "--nocapture"], cwd=dest, check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("package", choices=["gpui-base"])
    parser.add_argument("filters", nargs="+")
    args = parser.parse_args()
    run(args.fixture.resolve(), args.package, args.filters)
