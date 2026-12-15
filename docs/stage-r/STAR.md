# STAR — Stage R Status and Roadmap

Owner: Adil Bouzoubaa. Status snapshot: 6 December 2026, 14:30 UTC. This is a shared execution checklist, not a replacement for [IMPLEMENTATION-PLAN.md](IMPLEMENTATION-PLAN.md), [R-PLAN.md](R-PLAN.md), [ADDONS.md](ADDONS.md), [the migration ledger](latest/LEDGER.md) or [KNOWN-FAILURES.md](latest/KNOWN-FAILURES.md). Current Stage R candidate at [PR #23 / 3cd7909b](https://github.com/abouzoubaa/rustui2/pull/23), not merged. Foundation is 44f72829. Update this file with the corresponding milestone evidence in every applicable ticket/PR; don't rewrite historical results. Where status differs from the latest exact-head evidence, reconcile it before claiming completion.

## Chronological critical path — what closes next

The proposed explicit PATCH-CLOSURE checkpoint is mapped to existing LEDGER-2b/3 work; it makes the owner's ordinary-source requirement visible, rather than introducing a second migration plan. The sequence below is for review and does not authorize a merge or weaken any existing gate. Integrate only after owner-approved criteria.

| Order | Milestone | Status | Completion condition |
| --- | --- | --- | --- |
| 1 | Foundation, owned imports and patch inventory | ✅ Established | Initial history, dependencies, provenance and build acceptance recorded; not final migration validation |
| 2 | R-FIX-1 / 1f | 🔧 Open | Correct bidi paragraph context, all shaping counted, runnable consumer tests, approved final pixels, clean exact-head CI/review |
| 3 | R-FIX-2 | ⬜ Pending | Active locally modified cosmic-text source becomes owned ordinary code; full source/behavior/graph equivalence |
| 4 | **PATCH-CLOSURE — ALL historical patches into regular source** | **CLOSED** on 14 Dec 2026. [PR #37](https://github.com/abouzoubaa/rustui2/pull/37) merged into `r-latest-foundation` at [`74962b2a`](https://github.com/abouzoubaa/rustui2/commit/74962b2ad6fc44d7579200cc8ed49084129fee80) with parents `a1e644ad` and `ec3619fe`. [Post-merge CI 49228128263](https://github.com/abouzoubaa/rustui2/actions/runs/49228128263) passed on macOS, Linux and Windows. PATCH-AUDIT-D5 **FAIL**, with the [residual carried forward](latest/PATCH-AUDIT-RESIDUAL.md) ([audit disposition](IMPLEMENTATION-PLAN.md#patch-audit-and-patch-closure)). PATCH-CLOSURE-1 implemented in [PR #30](https://github.com/abouzoubaa/rustui2/pull/30), merged at `5340b5fc`. [PC-2](https://github.com/abouzoubaa/rustui2/pull/31) merged at `53dfba259` with 16 recorded dispositions (3 integrated, 8 superseded, 3 already-present and 2 vendor-only with owned verification owed). The 40 ambiguous prior rows remain in the frozen residual. [PC-3](IMPLEMENTATION-PLAN.md#patch-closure-3-and-remaining-closure-work) merged at `a1e644ad` in PR #36, verified or integrated 7/45 paths and recorded eight separate R-UNIFY obligations. [PC-4](IMPLEMENTATION-PLAN.md#patch-closure-4-serial-checkpoint) verified or integrated 5/30 queued paths. [PC-5](IMPLEMENTATION-PLAN.md#patch-closure-5-serial-checkpoint) verified owned replacements for 4/25 paths and preserved the four vendor-only findings. [PC-6](IMPLEMENTATION-PLAN.md#patch-closure-6-serial-checkpoint) integrated 1/21 paths and moved three vendor-only paths to the existing deferred phase. [PC-7](IMPLEMENTATION-PLAN.md#patch-closure-7-serial-checkpoint) verified 1/16 actionable paths. [PC-8](IMPLEMENTATION-PLAN.md#patch-closure-8-serial-checkpoint) completed five proof actions and moved two paths to one deferred obligation. [PC-9](IMPLEMENTATION-PLAN.md#patch-closure-9-serial-checkpoint) records the G5 editor opt-ins, the native bidi proofs and the live formatting. On 13 Dec 2026 Adil accepted the [shipping-binary proof](IMPLEMENTATION-PLAN.md#pc-9-shipping-binary-evidence) in place of five matched pairs for paths 35, 36, 38, 42, 44, 45 and 59 at PATCH-CLOSURE phase close. The proof covers only the tested macOS arm64 Playground release build. It establishes neither whole-binary equivalence nor Linux or Windows verification. Enabled-observer timing remains **OWED**. It does not block phase close and is required before relying on these diagnostics for performance decisions. On 14 Dec 2026 Adil accepted [path 39](IMPLEMENTATION-PLAN.md#path-39-phase-close-exception) for PATCH-CLOSURE phase close only. The shipping override was absent and all three AppKit checks passed on the tested macOS arm64 builds. Five matched off/on timing pairs on a real display remain **MEASUREMENT-OWED** and mandatory for release qualification. Both initial sessions were **INCONCLUSIVE**. The second passed the quiet gate and stopped after the first control warmup at 59.70% background load. The [PC-9 plan](IMPLEMENTATION-PLAN.md#patch-closure-9-serial-checkpoint) now calls for a clean local account pilot before the full measurement. Session 6 was **INCONCLUSIVE** at the first identical-build control. The 60-second background sampler is prepared. The side-by-side control check and Adil’s review are pending before a full run. [Path 60](IMPLEMENTATION-PLAN.md#dependency-decisions-for-adil-at-phase-close) is **OWNED-REPLACEMENT**, accepted by Adil on 2026-12-14 at `e7617111`. [PR #38](https://github.com/abouzoubaa/rustui2/pull/38) merged into foundation at `1b1f86d24c9d95100cc6c52a640b6512cfb50798` with parents `74962b2a` and `d1f07a24`. [Post-merge CI 49335933404](https://github.com/abouzoubaa/rustui2/actions/runs/49335933404) passed on hosted macOS Source, Linux and Windows, with $0 NoMac spend. Path 60 is resolved on foundation. The 18/18 real-Metal `path_60_coverage` rerun remains required before release. R-LATEST-V remains open. Adil decided [native-path sequencing by transfer](IMPLEMENTATION-PLAN.md#r-unify-transfer-checklist) on 14 Dec 2026. Calendar 21/28, Date Picker 23/30 and Select 24/26/31/33 count as TRANSFERRED for R-LATEST-V and remain OPEN in R-UNIFY, blocking its completion and release. [METAL-FIX](IMPLEMENTATION-PLAN.md#metal-fix-and-ci-r2-qualification) merged into foundation at [`e7c3df94`](https://github.com/abouzoubaa/rustui2/commit/e7c3df9487be887dd0464b2030774f8400d5a6cd). Foundation Source **PASS** on that SHA ([run 48674703364](https://github.com/abouzoubaa/rustui2/actions/runs/48674703364/job/149609562959)). The no-upload performance result is **INCONCLUSIVE** due to host noise and the measurement is **DEFERRED (owed)** as a release blocker. [CI-R2](IMPLEMENTATION-PLAN.md#ci-r2--nomac-source-fallback) qualified the owner-approved NoMac fallback for one exact commit and merged into foundation at [`561f022c`](https://github.com/abouzoubaa/rustui2/commit/561f022cce695060f61b2464ac4600d5852cb819). Hosted Source cancellations remain infrastructure evidence. The Block replay fixture is **OUTSTANDING**. See the [CI-R2 Source policy](latest/CI-SOURCE.md). | Audit every one of 187 paths (148 unique content groups plus 39 duplicates), exact disposition and owned path/test, integrate remaining active patches, prove no active replay or double application; enumerate outstanding verification only |
| 5 | Remaining release blockers and R-PERF-1g | ⬜ Pending | Resolve inherited macOS release failures and all outstanding performance regressions |
| 6 | R-MEASURE-1 / 2 and owner native session | ⬜ Pending | Qualified baseline and paired CPU/GPU/energy/latency, native input and visual checks; no open original gates |
| 7 | R-LATEST-V | **OPEN.** Performance parked. All 35 historical Base cases are open and unrun (0 run). [LEDGER-3](latest/public-api/CONSUMER-CASES.md#batch-4-results) has 43 local runtime passes and 93 unverified cases, excluding the PATH-003 control. Visual and input sign-offs remain open. | Zero unverified ledger entries, zero unresolved failures, final exact-head acceptance and owner-approved main merge |
| 8 | R-UNIFY | ⬜ Pending · [Eight transferred paths OPEN](IMPLEMENTATION-PLAN.md#r-unify-transfer-checklist) | One canonical public RustUI API and state/implementation per component; no regression |
| 9 | R-DOC and remaining phases 3–10 | ⬜ Pending | Native features, editor, performance/GPU, platform/tooling and MVP per roadmap |
| 10 | Upstream update pipeline and deferred platform/competitive qualification | ⬜ Pending | After MVP as documented; six-platform leadership goal remains |

Patch integration itself finishes before final performance qualification; proof of every item closes before R-LATEST-V. No reliable completion date or exact completed patch count until the ledger disposition audit. Each next Codex prompt must name current STAR milestone, verified progress, outstanding work, why the next ticket is necessary, and which milestone it closes.

Source on foundation `5340b5fc` is **NOT ACQUIRED** due to hosted macOS capacity in all three attempts of run 48589479667. **Owner decision.** Adil approved merging PC-2 into foundation after exact-head PR CI and review, then requiring Source, Linux and Windows to pass on the resulting foundation merge commit. [Run 48589479667](https://github.com/abouzoubaa/rustui2/actions/runs/48589479667) · [Gate order](IMPLEMENTATION-PLAN.md#owner-approved-pc-2-gate-order)

**OUTSTANDING.** The legacy Block replay fixture fails checksum setup. The source-release gate excludes the fixture. A later deferred release gate still invokes the check. **NOT PASSED.** The check is retained. The helper, test, source, patch and metadata are byte-identical between foundation `5340b5fc` and PC-2. [Source exclusion](../../scripts/verify-release.sh#L35) · [Deferred invocation](../../scripts/verify-release.sh#L201) · [Ledger evidence](latest/LEDGER.md#legacy-block-replay-qualification) · [Qualification disposition](IMPLEMENTATION-PLAN.md#outstanding-qualification-blocker)

[PR #39](https://github.com/abouzoubaa/rustui2/pull/39) merged into `r-latest-foundation` at `556d7f253d2ebfb9ee4ef51b65051c6c85a077bc` with parents `1b1f86d2` and `b84f38fe`. On [push run 49383936991](https://github.com/abouzoubaa/rustui2/actions/runs/49383936991), [attempt 1 Source](https://github.com/abouzoubaa/rustui2/actions/runs/49383936991/job/151989866215) was cancelled before GitHub assigned a hosted `macos-15` runner and ran 0 steps. [Attempt 2 Source](https://github.com/abouzoubaa/rustui2/actions/runs/49383936991/job/152006107987) passed on NoMac with the owner-approved exact foundation ref and merge SHA. The authorization variables were cleared on assignment. Linux and Windows passed. **NoMac charge UNVERIFIED.** Check the balance before any further paid run. [Ledger receipt](latest/LEDGER.md#pr-39-foundation-receipt)

## Detailed status by area

- ✅ Completed/verified for stated scope | 🟡 Implemented, validation pending | 🔧 Current blocker/work | ⬜ Pending | ⏸ Conditional/deferred | 🔒 Owner decision

**Position today:** 14/21 migration milestones implemented, 7/21 validated (last reported Stage R count). This is NOT the overall percentage of RustUI2. Phase 1 migration is still open. The eventual framework has many more phases.

## A. Foundation preparation — Phase 0
- ✅ R-PRE-0: preserve RustUI v0.6.0 and copy full history, tags, LFS, notices and license/secret checks into RustUI2.
- ✅ R-PRE-1: pristine Fast/Kit vendor branches, categorized 411 upstream commits (146 Fast, 265 Kit).
- ✅ R-PRE-2: 37 upstream crate branches, 51-row source map, zero unexplained files, ancestry dry run.
- ✅ R-LATEST-PLAN: latest-first migration and architecture/branch discipline.
- ✅ R-LATEST-0/1: import Fast 0.1.20 and Kit 0.12.0, owned source and manifest integration, workspace builds.
- ✅ Base/Component macro replacement, inspector reflection controls and public API snapshots.
- ✅ R-CONSOLIDATE: PRs #11–20 integrated into foundation only via #22.
- ✅ R-OWN-ADAPTERS: Windows DirectWrite and Linux WGPU owned adapters, provenance/graph checks, PR #24 merged foundation.
- ✅ Archive old Zed engine (never delete history); four checked graphs have zero Zed engine.
- 🟡 Final dependency and external-consumer checks repeat at migration acceptance. Wasm is static graph only, not a validated platform.

## B. Transform ALL historical RustUI patches into ordinary source — a core goal
- ✅ LEDGER-1: inventory recorded **187 approved patch paths, 148 unique content groups + 39 duplicate paths, 314 changed Rust files**. These are inventory counts, not verified completion counts.
- ✅ LEDGER-2a: macro decision, reproducible public API snapshots and consumer cases.
- 🟡 LEDGER-2b: map every historical patch to owned Fast/Kit/RustUI source or rigorously proven upstream equivalent, including affected wrappers and dependency changes.
- 🟡 LEDGER-3: for every item, establish tagged v0.6.0 behavior/optimization, port as normal source, attach exact test IDs and evidence. [Consumer pilot](latest/public-api/CONSUMER-CASES.md#external-consumer-pilot), [batch 1](latest/public-api/CONSUMER-CASES.md#batch-1-results), [batch 2](latest/public-api/CONSUMER-CASES.md#batch-2-results), [batch 3](latest/public-api/CONSUMER-CASES.md#batch-3-results) and [batch 4](latest/public-api/CONSUMER-CASES.md#batch-4-results) passed 43/136 runtime cases locally on macOS arm64. PATH-003 is a separate compile control.
- 🟡 All historical Stage G/P gains and all earlier features must survive; partial source integration alone is not proof.
- 🔧 R-FIX-1: restore missing historical bidi patch behavior, currently in progress.
- ⬜ R-FIX-2: import active patched cosmic-text 0.19.0 as ordinary owned source. Audit all other active modified dependencies.
- ⬜ Prove that no migrated fix is applied twice or relies on runtime patch replay. Preserve original patch files only as immutable history/provenance.
- ⬜ Complete ledger dispositions: verified port, verified upstream equivalent, or explicit owner-approved decision backed by evidence. **Zero unverified entries** before R-LATEST-V.
- ⬜ Final audit: every one of the 187 original patch paths accounted for, behavioral contracts, exact work budgets, visual and performance gains retained.
- 🔒 Retire patch-only rule on main only after R-LATEST-V approval.

**This is not completed yet.** The current bidi work exists because a historical patch's behavior was lost during the port. No feature optimization should bypass this obligation.

[Current implementation plan](https://github.com/abouzoubaa/rustui2/blob/3cd7909b027872d5e4f5015487a87e9bee9b7437/docs/stage-r/IMPLEMENTATION-PLAN.md) · [Patch ledger](https://github.com/abouzoubaa/rustui2/blob/3cd7909b027872d5e4f5015487a87e9bee9b7437/docs/stage-r/latest/LEDGER.md)

## C. Migration implementation and validation (Phase 1)

- ✅ R-LATEST-2: renderer adopted; clipping, batching, opaque/depth and scroll layers. Stage G damage/scroll native full-redraw parity tests passed.
- 🟡 R-LATEST-2: isolated GPU/energy comparisons and shadow visual approval remain open.
- ✅ R-LATEST-3: CADisplayLink + G5 scheduling, CVDisplayLink fallback, verified display-sync capture and historical source controls.
- 🟡 Actual input-to-present latency, energy and qualified paired timing still required.
- 🟡 R-LATEST-4: editor/text migration, shaping, syntax, wrap/fold/display map, borrow-text and scoped work; current bidi and performance blockers.
- 🟡 R-LATEST-5: accessibility, focus/tab navigation and IME implementation; native Arabic/Japanese IME and release focus still open.
- 🟡 R-LATEST-6: widgets, select/slider/tree/menus/dialogs/popups, color picker, theme, RTL and shared Root. Visual and timing gates remain.
- ✅ R-LATEST-6a: calendar/date picker compatibility, chrono public range with jiff internal behavior and extreme/boundary tests.
- ✅ R-LATEST-7: hosted Linux and Windows builds/tests and Wayland/X11 controls; Zed archived.
- ⬜ Interactive Windows direct redraw, idle/first paint and native visual session.

## D. Performance recovery and workflow acceleration
- ✅ R-PERF-1c: keep measured faster rounded-quad split; unsplit/cached modes diagnostic only.
- 🟡 R-PERF-1d/e/f: recover editor first-paint efficiency; reduced shaping setup, font/style lookup and allocation work. Earlier caret reveal preserved.
- ✅ L-0202 owner approved exact typing counts: 451 views, 4,045 layouts, 6,760 prepaints, 223 frames; all nine injected negative controls retained.
- ✅ R-PERF-2: calendar performance recovered; equivalent navigation CPU gains ~36–38%.
- ✅ R-PERF-3: log append five pairs neutral (+0.45% CPU), 141/141 native Metal frames.
- 🔧 R-PERF-1g remains: confirmed middle Enter regression; original P3b 11/14 latest qualified result, string-close Immediate/Total pending, reassess all open relative rows (typing, start/middle/end Enter, block/string close, scroll and log as applicable). All 14 ceilings mandatory.

- ✅ WAL / R-TOOLS-1–5: workflow tools, build/reference/fixture caches, pinned Cargo screening, CI register, locks, evidence archives, PNG and zero-selection checks.
- ✅ R-TOOLS-6 audit performed: discovered real bidi defect; CI simplification not equivalent, left old checks active; red PR #21 not merged.
- ⏸ Blaze/Cranelift and speculative compiler changes not adopted; Ultrafast unavailable; optional CI split deferred. No change to original acceptance toolchain.
- ✅ Green consolidation CI and local acceptance on #22: 1,936 checks, 0 failures, seven ignored; source/API/dependency gates. That was integration evidence, not full migration acceptance.

## E. [PC-3 and PC-4](IMPLEMENTATION-PLAN.md#patch-closure-3-and-remaining-closure-work) — R-FIX-1f status snapshot
- ✅ R-FIX-1/1a: diagnosed missing per-cluster direction and scoped required shaping producers/consumers.
- ✅ R-FIX-1b/1c: import adapters, restore original PR #21 geometry contract, establish native producer tests.
- ✅ R-FIX-1d: glyph placement in DirectWrite, wrapped-row alignment and hitboxes, intrinsic sizing, correct decorations.
- ✅ R-FIX-1e: both extraction tests red→green (lost soft wraps and descending RTL slice panic); proven zero-width-tab ordering cause fixed; all 28 "office" words and tab stops match focused native geometry.
- 🔧 R-FIX-1f: preserve *paragraph-level* bidi context across soft wraps on Apple/Windows; count every actual shaping operation.
- 🔧 Kit fixture: select real non-zero tests with shipped dependency graph unchanged; direct clamp/truncation/selection/editor-host caret/shimmer/accessibility/IME/adjacent tab-ligature regressions.
- 🔧 Verify the three new Fast API signatures and compatibility.
- 🔒 Final Arabic/Japanese preedit triptychs against v0.6.0/foundation/candidate; approve only correct final SHA, preserve old hashes.
- ⬜ Exact-head macOS/Linux/Windows CI, clean independent review and all local gates.

[PR #23](https://github.com/abouzoubaa/rustui2/pull/23) at 3cd7909b: Linux/Windows green; source CI cancelled; review has two open findings. **NOT DONE. No merge exception.**

## F. Final migration blockers and measurement (Phase 1M)

- ⬜ API report explanations — [Corrected option A, Adil, 2026-12-15, PR #40 only](latest/LEDGER.md#pr-40-owner-decisions). [381 D1-GUIDED](latest/public-api/PR40-MIGRATION.md) (1 compile-verified, 380 untested), 3 separate D3 switches (untested actions, no renames or runtime claim), 110 other passes. [248 carried usages](latest/KNOWN-FAILURES.md#pr-40-unverified-api-blockers) (109 originally OPEN plus guidance owed for 88 tested and 51 derived, not tested) and 267 addition groups remain UNVERIFIED and block R-LATEST-V. No standing waiver. New or unmatched final-head differences stay OPEN. Chorus out of scope. PR #40 on hold, no merge approved.
- ⬜ R-FIX-2: cosmic-text source ownership and complete patch/graph equivalence.
- 🔧 R-AX-FOCUS: local pass on `e5caea5b` for the native window and panel.
- 🔧 R-FMT-WORKSPACE: fixed locally at `839d7dea1` with pinned rustfmt across the 21 inherited files.
- 🔧 R-APPLE-CLIP-FIXTURE: local pass on `e5caea5b` after PC-9 fixture recovery.

All three await full `verify-release.sh macos` at phase close. [Local receipts](latest/KNOWN-FAILURES.md#local-macos-release-blocker-receipts)
- ⬜ R-PERF-1g: close all editor timing regressions; no deferred visible work or hidden counters.
- ⬜ R-MEASURE-1:
  • P1M-01/GX-0: GPU time/p95, power, memory traffic by workload, fullscreen/windowed.
  • P1M-02: count-based benches, instructions, allocations, context switches.
  • P1M-03/T0: main-thread lag, input delay and slow-frame baseline.
- ⬜ R-MEASURE-2:
  • P1M-04/E1: typing CPU profile, ≥80% named functions.
  • P1M-05/E2: drag/hover kernel profile, ≥70% system time explained.
  • P1M-06: binary size and clean-build time baseline.
- ⬜ Quiet-Mac session: restarted, AC power, no concurrent builds/agents; qualify A/A and five matched pairs. All 14 P3b original ceilings, every open relative timing, actual first-correct-text-plus-caret presented latency (14.4 ms median), GPU/energy.
- 🔒 Owner native session: Arabic/Japanese input sources, candidate panel, caret and selection, Windows interactive DirectX and first paint, approved light/dark visuals and Levien shadow appearance.
- ⬜ R-LATEST-V: all patch ledger items verified, known failures empty, full release/source, API gate/report and external consumer, four dependency graphs zero Zed, all original behavior, visual and performance gates pass. Separate later qualification jobs: `macos-and-web-builds` **NOT RUN** and `native-mvp-smoke` **NOT RUN** ([qualification jobs](IMPLEMENTATION-PLAN.md?plain=1#L593), [blocking gate](R-PLAN.md?plain=1#L175)).
- 🔒 Owner approves final migration merge into main (PR #8 is still draft; main untouched). Verify main afterward.

## G. One integrated framework — Phase 1U, R-UNIFY
- ⬜ U-0: component audit A thin wrappers / B RustUI behavior / C RustUI-only / D Kit-only; exact component-family count.
- ⬜ U-1: one runtime initialization and one Root.
- ⬜ U-2: remove whole-crate engine/toolkit re-exports, named public API only, owner approves compatibility changes.
- ⬜ U-3: one native theme system and watcher; eliminate duplicate theme bridge.
- ⬜ U-4…U-n: unify each component family; no duplicate implementation/state, keep Kit internal. Kit-only widgets exposed only after individual owner approval.
- ⬜ U-Z: close with public API snapshot, feature/ledger tests, zero Zed graphs, no behavioral, visual or performance regression.

Two owned internal layers (Fast engine and Kit toolkit) remain; applications use ONLY the SwiftUI-like RustUI public API. Not a second competing wrapper architecture.

## H. Editor architecture — Phase 3
- ⬜ R-DOC: one rope document, immutable versioned snapshots, delta transactions, undo/redo/external edits/IME/selection/read-only/observers; zero whole-document copies per ordinary key.
- ⬜ R-SYNTAX: revision-coalesced background parsing, reusable scratch/tree, delimiter strategy, no stale highlighting.
- ⬜ R-RENDER: reuse prepaint, scene/sprite/sort/style buffers with bounded retention.
Gate: immediate AND total CPU, allocation bytes per key, native visual/smoothness; no regressions.

R-DOC follows R-UNIFY. Owner may choose it before or alongside R1.

## I. Framework features (Phase 4, R1–R6)

- ⬜ R-SPECS: complete code-based specs with scope, tests, measurable gate, owner checks.
- ⬜ R1 — debug overlay (compiled out of release):
  • R1-1 HUD/frame breakdown/FPS.
  • R1-2 damage/repaint flashing, R1-3 redraw reasons and counters, R1-4 layout/hover inspector.
  • GX-1 overdraw and GPU HUD; P4-01 Lab registry and CI coverage.
- ⬜ R2 — fine-grained reactivity:
  • R2-0 profile render/layout first; if <20% all four key scenes, defer.
  • R2-1 signals/dirty kind/zero allocations; R2-2 paint-only bindings directly into damage; R2-3 subtree relayout; R2-4 convert real hotspot.
- ⬜ R3 — two-way Binding<T>:
  • R3-1 core, checkbox/switch and owner API approval; R3-2 slider/text/select; R3-3 three example conversions.
- ⬜ R4 — theme:
  • R4-1 compile release themes into constants; R4-2 development hot reload with state retained and invalid-file fallback; E12 live UI preview (<100 ms goal).
- ⬜ R5 — native accessibility:
  • R5-1 audit existing AccessKit/incremental activation, R5-2 core widgets, R5-3 a11y-dump, R5-4+ all widgets; E13 dev-only agent inspection/control of accessibility tree.
- ⬜ R6 — software fallback:
  • R6-0 actual backend audit; R6-1 Windows WARP/device loss; R6-2 Linux lavapipe/llvmpipe/wgpu fallback/device loss; R6-3 lower expensive effects and refresh.
  • Real VM tests mandatory; no custom CPU renderer.

## J. Measured quick wins (Phase 5)
- ⬜ GX-0b: in-app GPU counters tied to CPU phases (prerequisite for GX).
- ⬜ T8: main-thread watchdog, prove actual stall reporting.
- ⬜ E3: G5/native display-link scheduling, deadline/late latch, compare accepted policies. Respect recorded upstream CAMetalDisplayLink exclusion unless evidence justifies owner reconsideration.
- ⬜ P5-01: adaptive animation/idle refresh, full speed during drag/scroll. P5-02 Low Power Mode.
- ⬜ GX-8: private/compressed atlas, staged dirty uploads.
- ⬜ P5-03: occlusion culling, merge safe opaque neighbors, clips.
- ⬜ GX-6: smaller instance records; GX-7 load/store/pass/lifetime audit.
- ⬜ GX-9: 2 vs 3 drawables/actual in-flight queue, keep default unless owner approves.
- ⬜ GX-10/E4: precompiled/cached pipelines, first-use/startup.
- ⬜ E5: measured release LTO/profile experiment vs clean/dev build; pinned toolchain remains.
- ⬜ E10: profile-driven hash map optimizations.
- ⬜ P5-04 cache caps/memory watchdog; P5-05 layer tax/allocations; P5-06 savings-off audit (drag, resize, focus, complex scroll); P5-07 optional Kit components; P5-08 compressed static icons and image sizing/mipmaps.

## K. Native visual engine (Phase 6 / Stage B)
- ⬜ GX-4 widen existing opaque depth pass; preserve rounded split.
- ⬜ GX-5 analytic/9-slice shadow experiments only with pixel/energy proof.
- ⬜ B-01 precompiled native widget/theme engine, platform/OS-version tokens; native fidelity, runtime appearance/settings.
- ⬜ B-02 native Liquid Glass in supported chrome with fallback, opaque content/direct fullscreen retained.
- ⬜ B-03 optional system light/dark signal; B-04 visual states, animations/springs, reduced motion.
- ⬜ B-05 native fidelity re-certification against AppKit (and platform-native equivalents as ports land); owner visuals, no performance regressions.

## L. Deep GPU optimization / partial presentation (Phase 7)

- ⬜ G2-8d-0: stable command identity and revision across retained views.
- ⬜ G2-8d: early damage; make work proportional to changes.
- ⬜ P7-01: cached pixels for costly drag/animation surfaces.
- ⬜ GX-2: audit existing Stage G modes, partial *painting* vs full-window presentation copy, all fallback paths and total-system bandwidth.
- ⬜ GX-3: retain existing correctness-proven partial painting, optimize present path only with documented backend guarantees. Fullscreen Direct preserved.
- ⬜ P7-02: conditional compositor-retained IOSurface/CALayer tiles. Test independent tile publication/lifetime, 128/256/512 sizes, adaptive fallback, seam-free visuals, WindowServer overhead and total energy.
- ⬜ P7-03: fix measured retention/scroll savings-off cases.
- ⬜ P7-04/GX-12: specialized pipelines and selective half precision (not blanket mandates).
- ⬜ P7-05: atlas texture arrays/argument buffers, resource residency, fewer batch breaks without changing painter order.
- ⬜ P7-06: GPU-resident stable instance/glyph records; upload only altered ranges, bounded arenas and synchronized retirement.
- ⬜ P7-07: conditional GPU glyph-run/mesh techniques; P7-08 Rive-style vector paths; P7-09 resource residency sets, fallback.
- 🟡 R-DOCS-GPU: I wrote complete ADDONS Part 9, including all GPU discussions and corrected Metal assumptions; [draft PR #25](https://github.com/abouzoubaa/rustui2/pull/25). Plan synchronization waits for PR #23, so no conflicting changes.

## M. Advanced text, editor and input (Phase 8)
- ⬜ P8-01 native text fidelity benchmark (font sizes, weights, languages, zoom, atlas and cold start).
- ⬜ P8-02 hybrid native bitmap small text + SDF/MSDF for larger/zoomed text, all seven fidelity safeguards; no blanket pixel snaps.
- ⬜ P8-03 ASCII monospace fast path with native equivalence.
- ⬜ E7 cache/fast pure-LTR shaping; E8 SIMD UTF-8→UTF-16/ASCII scan and only measured intrinsics; E9 assembly conditional.
- ⬜ GX-11 supported GPU kernel/group-size sweep and portable tuning.
- ⬜ GX-13 CPU field baseline; GX-14 batched GPU SDF/MSDF generation; GX-15 group and curve culling.
- ⬜ P8-04 large/zoom text from outlines (Slug/HarfBuzz or existing path shader, verify license).
- ⬜ P8-05 improve RTL via measured native alternatives, preserve Arabic/Japanese IME.
- ⬜ E6 stable scroll anchor, no visual jump after prepending data.

## N. Platform expansion and product tooling (Phase 9)
- ⬜ E11 optional Robius services adapter: file picker, URL, sharing, directories, theme; optional authentication/speech if needed.
- ⬜ Stage D: native dialogs/services; Stage H localization.
- ⬜ Windows: flip model, Present1 dirty/scroll rects, frame pacing, GPU preference, recovery and WARP.
- ⬜ Linux: Wayland/X11, wgpu present modes, documented incremental presentation/damage and power profiles, software fallback.
- ⬜ iOS/iPadOS, Android, Windows-on-Arm: backend/port work, native visual/input/accessibility and GPU tuning. Re-run GX-0/7/11 on every applicable platform.
- ⏸ WebAssembly/WebGPU deferred until after MVP; retain portable architecture and static dependency guard. [Deferred syntax and IME-mirror obligations](IMPLEMENTATION-PLAN.md#deferred-phase-obligations).
- ⬜ UI Studio: 2D camera, BVH hit testing, Lab registry/Storybook.
- ⬜ Chorus integration: agent/business logic outside UI framework; accessibility-driven agents.
- ⬜ P9-UP: individually expose approved Kit features (spell-check, reduced motion, editor gutter/backgrounds/folding, selectable text, completion, DataTable/charts, native views, LiveRegion, synthesized italic, popover bounds, roving radio focus, menus), tests/screenshots/owner approval.

## O. MVP, release and upstream independence

- ⬜ Phase 10: Chorus runs on RustUI2, all components/tests pass, no regression vs v0.6.0, T0 complete and T1–T3 either implemented or justified closed.
- 🔒 Owner approves rename rustui → rustui0, rustui2 → rustui; version/release/tag and optional crates.io publishing.
- ⬜ Phase 2 (after MVP): P2-01 upstream release-sync three-way review, P2-02 path map, P2-03 per-release ledger, P2-04 spec/translated tests for each change, P2-05 independent spec review, P2-06 Chorus mission/proof/cost tracking, P2-07 release watch, P2-08 MVP-definition review.

## P. Conditional research (not automatic implementation)
- ⏸ T1 alloc, T2 submit, T3 render thread only if T0 proves main-thread cost; T4 app thread/T5 snapshots/T6 resize/menu/T7 two-lane pool only if real freezes and IME correctness proven.
- ⏸ Slint-style precomputed layout (R2-0), E14 Fenwick index for variable-height lists.
- ⏸ Background layer caching only measured costly surfaces; blur pyramid / lower shading rate only meaningful custom blur.
- ⏸ GPU-driven ICBs/onedraw binning only if encoding remains a measured bottleneck; Metal 4 if worthwhile; keep older fallback.
- ⏸ One shader source across APIs only when ports require; GPU path rasterization only large vector workloads; vello_cpu only if OS software fallback insufficient.
- ⏸ Optional authentication/speech, measured assembly and wide gamut only on demonstrated product need.
- 🚫 No wholesale Makepad/egui/Vello renderer replacement, runtime Splash language, speculative turtle layout, full-frame tile diffing, all-SDF text, mandatory dual/triple buffering, MetalFX interpolation, arbitrary MSAA, private Apple APIs or unconditional GPU culling. Keep original documented not-adopted decisions.

## Q. Final manifesto — competitive leadership
- ⬜ Design an equivalent workload benchmark suite now; full comparative campaign after MVP (pending owner decision).
- ⬜ Compare independently on identical hardware/workload/fidelity: native SwiftUI/AppKit and platform equivalents, Qt, Flutter, Makepad, Slint, egui/iced and GPUI Fast baseline.
- ⬜ Prove superior responsiveness, GPU/CPU time, memory and energy, startup/steady state, native accessibility, input and visual quality across macOS, Windows, Linux, iOS/iPadOS, Android and wasm. No unsupported superiority claim.

## STAR rules (every future update)
- Every original patch must become owned ordinary code or proven equivalent, not remain an unverified replay.
- Never remove/relax checks or thresholds; preserve frozen evidence. A/A + five matched pairs, INCONCLUSIVE/PENDING never count as a pass.
- One ticket/PR, pinned Cargo, all code/tests/related docs together, one Mac measurement at a time, independent exact-head review.
- No automatic merge of unresolved work, no premature rebaseline; owner decides visuals, defaults, public API, releases and merges.
- Update progress only from concrete exact-head evidence. Distinguish current Stage R counts from the complete product roadmap.

**Bottom line:** we are still finishing the foundation migration and validating every historical patch. The deep innovation program is ahead, and every major milestone is now explicitly visible in STAR.
