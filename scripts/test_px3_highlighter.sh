#!/usr/bin/env bash
set -euo pipefail
repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repository_root"
. scripts/pinned-toolchain.sh
export CARGO_TARGET_DIR="$HOME/.cache/rustui-target"
fixture="$(mktemp -d "${TMPDIR:-/tmp}/rustui-editor-oracles.XXXXXXXX")"
trap 'rm -rf -- "$fixture"' EXIT
python3 scripts/stage_editor_oracles.py "$fixture"
export RUSTUI_G5_L9_SCOPED=1
run_oracles() {
    local package="$1" features="$2" group
    shift 2
    local args=(--manifest-path "$fixture/$package/Cargo.toml" --lib --no-default-features
                --features "$features" --offline)
    pinned_cargo test "${args[@]}" -- --list > "$fixture/$package.tests"
    for group in "$@"; do
        if ! grep -F "$group" "$fixture/$package.tests" > /dev/null; then
            echo "Missing $package oracle group $group" >&2
            return 1
        fi
    done
    pinned_cargo test "${args[@]}" -- --test-threads=1 "$@"
}
run_oracles component gpui-fast,tree-sitter-rust,gpui-fast/test-support \
    px3_ draw_first_folds scoped_fold_tests fold_end_tests mapped_colors worker_parity_tests
run_oracles base gpui-fast,test-support \
    longest_line_reuse_tests visible_row_reuse display_map::text_wrapper::tests \
    render_local_foregrounds_keep_reused_leaf_geometry
if [[ "$(uname -s)" == Darwin ]]; then
    run_oracles native-text "" font_resolution:: truncation::
fi
