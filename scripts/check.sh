#!/usr/bin/env bash
set -euo pipefail

repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repository_root"
if [[ "$(uname -s)" == Darwin ]] && ! python3 scripts/rustui_native.py --held; then
  exec python3 scripts/rustui_native.py -- /bin/bash "$repository_root/scripts/check.sh" "$@"
fi
. "$repository_root/scripts/pinned-toolchain.sh"
if [[ $# -eq 1 && "$1" == "--perf" ]]; then
  exec python3 scripts/perf/timing_budgets.py
fi
"$RUSTC" -vV | head -1 || true

pinned_cargo fmt --check -p rustui -p rustui-core -p rustui-i18n -p rustui-lab -p rustui-macros -p rustui-playground -p rustui-rgpe
pinned_cargo check --workspace --all-targets --locked --offline
pinned_cargo clippy --workspace --all-targets --locked --offline -- -D warnings
test_status=0
run_test_group() {
  local label="$1" rc
  shift
  if "$@"; then
    return 0
  else
    rc=$?
    printf '%s failed (exit %s)\n' "$label" "$rc" >&2
    if [[ $test_status -eq 0 ]]; then test_status=$rc; fi
  fi
}

run_test_group "Workspace libraries" pinned_cargo test --no-fail-fast --workspace --lib --locked --offline
RUSTUI_P2_COUNTERS=1 run_test_group "Work-counter assertions" pinned_cargo test -p rustui --features p2-counters --test work_count_scene --locked --offline

if [[ "$(uname -s)" == Darwin ]]; then
  run_test_group "Native rendering fixtures" pinned_cargo test --no-fail-fast -p rustui --test gpui_bidi_input_hit --test rendering_parity --locked --offline
  run_test_group "RTL expanded tab stops" pinned_cargo test -p rustui --test gpui_bidi_cluster_controls --locked --offline -- --exact tab_stops::tests::rtl_glyphs_move_with_expanded_tab_stops
  RUSTUI_G5_PROFILE=1 run_test_group "Editor first-paint guards" pinned_cargo test -p rustui-lab --lib --features headless-bench --locked --offline first_paint_tests -- --test-threads=1
fi

# Each workload runs in its own process. Stage its allocator inputs before building.
run_work_budgets() (
  budget_fixture="$(mktemp -d "${TMPDIR:-/tmp}/rustui-work-budgets.XXXXXXXX")" || exit $?
  trap 'rm -rf "$budget_fixture"' EXIT
  python3 scripts/stage_work_budget_fixture.py "$budget_fixture" || exit $?
  CARGO_TARGET_DIR="$(python3 -c 'import os; print(os.path.abspath(os.environ.get("CARGO_TARGET_DIR", "target/headstart")))')" || exit $?
  export CARGO_TARGET_DIR
  cd "$budget_fixture" || exit $?
  pinned_cargo --config "source.vendored-sources.directory='$budget_fixture/budget-vendor'" test -p rustui-lab --lib --features p2-counters --no-run --locked --offline --message-format=json-render-diagnostics |
    python3 "$repository_root/scripts/check_work_budgets.py" --cargo-artifacts
)
run_test_group "Work budgets" run_work_budgets
exit "$test_status"
