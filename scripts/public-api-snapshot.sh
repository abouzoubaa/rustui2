#!/usr/bin/env bash
set -euo pipefail

tool_version=0.52.0
nightly=nightly-2026-09-01
target=aarch64-apple-darwin
release_commit=b9a7a5040188eb7ff44677c3e7476fdb8022e594
repo="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
snapshots="$repo/docs/stage-r/latest/public-api"
source_root="$repo"
usage() {
  echo 'Usage: scripts/public-api-snapshot.sh --gate | --report <file> | --write <clean-v0.6.0-worktree>' >&2
  exit 2
}
case "${1:-}" in
  --gate) [[ $# == 1 ]] || usage ;;
  --report|--write) [[ $# == 2 ]] || usage ;;
  *) usage ;;
esac
mode="$1"
if [[ "$mode" == --write ]]; then
  source_root="$(cd -- "$2" && pwd -P)"
  [[ "$(git -C "$source_root" rev-parse HEAD)" == "$release_commit" &&
     "$(git -C "$source_root" rev-parse 'v0.6.0^{commit}')" == "$release_commit" &&
     -z "$(git -C "$source_root" status --porcelain --untracked-files=all)" ]] ||
    { echo 'Baseline creation requires a clean v0.6.0 worktree.' >&2; exit 1; }
fi
if [[ "$mode" == --report ]]; then
  report="$(cd -- "$(dirname -- "$2")" && pwd -P)/$(basename -- "$2")"
fi

printf 'cargo-public-api %s | %s | %s\n' "$tool_version" "$nightly" "$target" >&2
printf '%s\n' 'rustui: default, test-support, p2-counters-test-support' \
  'gpui-fast: default, test-support; gpui-base: fast; gpui-component: fast-rust; gpui-kit-assets: fast' >&2
[[ "$(cargo "+$nightly" public-api --version)" == "cargo-public-api $tool_version" ]] ||
  { echo "Install cargo-public-api with cargo install --locked --version $tool_version cargo-public-api." >&2; exit 1; }

scratch="$(mktemp -d "${TMPDIR:-/tmp}/rustui-public-api.XXXXXXXX")"
trap 'rm -rf -- "$scratch"' EXIT
cd -- "$source_root"
export LC_ALL=C
cache="${CARGO_TARGET_DIR:-$HOME/.cache/rustui-target}"
mkdir -p -- "$cache"
cache="$(cd -- "$cache" && pwd -P)"
# Keep the JSON owned by the current invocation and share compiler artifacts.
export CARGO_BUILD_BUILD_DIR="$cache/public-api-build"
export CARGO_TARGET_DIR="$scratch/target"
export RUSTDOCFLAGS='-Z unstable-options --output-format json'
unset CARGO_ENCODED_RUSTDOCFLAGS RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
cargo_doc() {
  cargo "+$nightly" doc -Z build-dir --lib --no-deps --target "$target" --locked --offline "$@"
}
snapshot() {
  local crate="$1" config="$2" lib="$3" features="$4"
  local json="$CARGO_TARGET_DIR/$target/doc/$lib.json"
  {
    printf '# cargo-public-api %s | %s | %s | %s | features: %s\n' \
      "$tool_version" "$nightly" "$target" "$crate" "$features"
    cargo "+$nightly" public-api --color never --rustdoc-json "$json" | sort
  } > "$scratch/$crate-$config.txt"
}

case "$mode" in
  --gate) cargo_doc -p rustui ;;
  --report) cargo_doc -p gpui-fast -p gpui-base -p gpui-component -p gpui-kit-assets ;;
  --write) cargo_doc -p rustui -p gpui-fast -p gpui-base -p gpui-component -p gpui-kit-assets ;;
esac
fast_features=default,font-kit,wayland,windows-manifest,windows-manifest-provided-by-host,x11
if [[ "$mode" != --report ]]; then snapshot rustui default rustui none; fi
if [[ "$mode" != --gate ]]; then
  snapshot gpui-fast default gpui "$fast_features"
  snapshot gpui-base fast gpui_base gpui-fast
  snapshot gpui-component fast-rust gpui_component gpui-fast,tree-sitter,tree-sitter-rust
  snapshot gpui-kit-assets fast gpui_kit_assets gpui-fast
fi
if [[ "$mode" == --gate ]]; then
  cargo_doc -p rustui --features rustui/test-support
else
  # Select rustui to enable the feature on its Fast dependency in the root lock.
  cargo_doc -p rustui -p gpui-fast --features rustui/test-support
  snapshot gpui-fast test-support gpui default,font-kit,proptest,test-support,wayland,windows-manifest,windows-manifest-provided-by-host,x11
fi
if [[ "$mode" != --report ]]; then
  snapshot rustui test-support rustui test-support
  cargo_doc -p rustui --features rustui/p2-counters,rustui/test-support
  snapshot rustui p2-counters-test-support rustui p2-counters,test-support
fi

case "$mode" in
  --write) cp -- "$scratch/"*.txt "$snapshots/" ;;
  --gate)
    result=0
    for file in "$scratch/"*.txt; do
      diff -u --label "baseline/${file##*/}" --label "current/${file##*/}" \
        "$snapshots/${file##*/}" "$file" || result=1
    done
    exit "$result"
    ;;
  --report)
    python3 - "$snapshots" "$scratch" "$report" <<'PY'
from collections import Counter, defaultdict
from pathlib import Path
import re
import sys

baseline, current, output = map(Path, sys.argv[1:])
# Pair signature differences only for a unique qualified declaration on
# both sides. Overloads or ambiguous impl entries remain additions/removals.
declaration = re.compile(
    r"\b(fn|struct|enum|union|type|trait|const|static|mod|macro)\s+"
    r"([\w:]+(?:<[^ ]+>)?::[\w]+|[\w]+)"
)

def group(lines):
    items = defaultdict(list)
    for line in lines:
        match = declaration.search(line)
        if match and "::" in match[2]:
            items[match.groups()].append(line)
    return items

with output.open("w", encoding="utf-8") as report:
    for file in sorted(current.glob("*.txt")):
        old = Counter((baseline / file.name).read_text().splitlines()[1:])
        new = Counter(file.read_text().splitlines()[1:])
        removed = sorted((old - new).elements())
        added = sorted((new - old).elements())
        if not removed and not added:
            continue
        removed_items, added_items = group(removed), group(added)
        print(f"## {file.stem}", file=report)
        print("Changed items", file=report)
        for key in sorted(removed_items.keys() & added_items.keys()):
            before, after = removed_items[key], added_items[key]
            if len(before) == len(after) == 1:
                print(f"- {before[0]}\n+ {after[0]}", file=report)
                removed.remove(before[0])
                added.remove(after[0])
        print("Added items", *added, sep="\n", file=report)
        print("Removed items", *removed, sep="\n", file=report)
PY
    ;;
esac
