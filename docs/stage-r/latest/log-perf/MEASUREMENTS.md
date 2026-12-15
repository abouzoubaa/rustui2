# Log append against v0.6.0

The five-pair result is **NEUTRAL** and satisfies NEUTRAL-OR-BETTER. Median paired changes were +0.447% CPU and +0.257% wall p10. Log append met its paired timing, absolute timing and 141-frame pixel gates on the PR #15 product source. The decision rule required no profiling or source fix.

## Reference and controls

The original release Lab ran `headless log 2000` on each frozen binary. Every operation starts with a prepared fixture, appends one line, draws, and verifies the append. Setup, warmup and verification are outside the operation timer. Each arm reports median process CPU over 20 batches of 100 appends and nearest-rank p10 wall per append. One 200-operation warmup preceded each binary’s A/A. Qualified pairs alternate order. Both arms used the pinned compiler, the shipping G5 profile, damage off and the default display-sync setting. The recorded Mac, AC power and thermal checks qualified before and after the comparison. [Raw batch summaries, machine identity, flags and A/A arms](log-pairs.json)

| Reference | Commit | Plain release executable SHA-256 |
| --- | --- | --- |
| v0.6.0 | `b9a7a5040188eb7ff44677c3e7476fdb8022e594` | `63aaba79f0f1e1b51f5f4dab920b726143b31c36c7df44bfc22bb78e23aa58f6` |
| R-PERF-3 base | `9dbffeb0e89bffd7f6ee585eb9e0732874849cf3` | `3d4e68f3f3384a038030e279779a9890f742b7c0dc3b746cb69055e650c980a6` |

The compiler identified itself as `rustc 1.100.1 (20ddd0171 2026-11-25)`. The tagged binary matches the [previously frozen v0.6.0 reference](../editor-1f/builds.json). The plain candidate was built with the original locked, offline Cargo bench command. The separate `rustui-tools ref` receipt verified the symbolicated Lab and F0 binaries at `094409e61`. Its product source and lock match the base. The headless executable digests in this table identify the scored arms. The existing `run_headless.capture` parser produced the per-arm summaries. `scripts/rustui-tools report` rendered the five paired CPU and wall changes.

| Identical-binary control | CPU change | Wall p10 change | Result |
| --- | ---: | ---: | --- |
| v0.6.0 | -0.453% | -0.449% | NEUTRAL |
| PR #15 head | -0.019% | -0.216% | NEUTRAL |

## Matched appends

| Pair | Order | Tag CPU ms | Branch CPU ms | CPU change | Tag wall p10 ms | Branch wall p10 ms | Wall change |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | tag → branch | 0.55868 | 0.56301 | +0.775% | 0.519584 | 0.525166 | +1.074% |
| 2 | branch → tag | 0.55513 | 0.55776 | +0.474% | 0.515709 | 0.519125 | +0.662% |
| 3 | tag → branch | 0.55763 | 0.55868 | +0.188% | 0.518375 | 0.518708 | +0.064% |
| 4 | branch → tag | 0.55748 | 0.55997 | +0.447% | 0.518958 | 0.520292 | +0.257% |
| 5 | tag → branch | 0.55932 | 0.55854 | -0.139% | 0.520000 | 0.519125 | -0.168% |

## Independent acceptance checks

The unmodified P3b suite passed **11/14** workloads. The log row was **PASS** at 0.5570 ms CPU per append (limit 0.5879775) and 0.5165 ms wall p10 (limit 0.5398225). `newline-middle.immediate` exceeded its original ceilings with 0.8542 ms CPU (limit 0.8505) and 0.7922 ms wall p10 (limit 0.7718545). String-close Immediate and Total remain PENDING because their CPU controls moved −6.28% and −4.71%. The gate exited 1 on the qualified middle Enter regression. [All 14 rows and their A/A controls](p3b.json) · [Middle Enter Immediate limits](../../../../perf/timing-budgets.toml#L47-L51)

The independent retained-layer and full-redraw Metal windows compared all 141 frames, including promotion, two scroll directions and the following appends. The focused filter selected one test. The editor pixel command selected one test for each of its three filters and matched all eleven full-frame references. Work-budget verification exercised the 3,300-row log expectation and rejected 3,333 rows after the injected append. Both typing modes retained the owner’s exact 223 frames, 451 views, 4,045 layout nodes and 6,760 prepaints. All nine injected-work controls rejected extra work. [Verifier totals](checks.json)

`scripts/check.sh` exited 0 with 1,936 passed, 0 failed and 7 ignored across all groups. This includes 1,918 Rust tests, nine successful work budgets and nine injected-work rejections. The public API gate and Fast/Kit report both exited 0. The four locked graphs each contain one owned Fast 0.1.20 engine and zero Zed engines. This run reproduced all 703,427 bytes of the published report. [Fast/Kit API differences](../calendar-perf/fast-kit-api.txt.gz)

Relative editor timings, GPU and energy parity, live text-plus-caret latency and the remaining WAL milestones keep their existing acceptance requirements.
