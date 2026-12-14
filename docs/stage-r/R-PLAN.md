# Stage R plan

Stage R develops in the public `abouzoubaa/rustui2` repository. Its frozen start
is RustUI v0.6.0, commit `b9a7a5040188eb7ff44677c3e7476fdb8022e594`, marked by
the annotated `r-base-v0.6.0` tag. `abouzoubaa/rustui` remains the stable fallback;
this work does not push to it or change its branches, tags, or settings.

Every ticket is bounded to **at most two hours**, with one branch and one PR.
Split work further before starting if it cannot fit that limit. Push committed
WIP before stopping. Read and address every PR review comment, including
`@codex review`; the owner merges R-PRE-0 and approves visuals and defaults.
Preserve all license, notice, and copyright files and all platform code,
including Linux, Windows, web, and wgpu.

For implementation tickets, acceptance is evidence against the frozen v0.6.0
baseline under [the measurement rules](../perf/MEASUREMENT_RULES.md).
Require NEUTRAL or GAIN in each affected scene; REGRESSION or INCONCLUSIVE
does not complete the gate. Keep controls, raw measurements, and unmeasured
endpoints explicit. A proposed gate below is not a claim that it has passed.

## Workflow

Follow the [AGENTS.md routine-merge rule](../../AGENTS.md#git) for PR review, merge commits, and verification on main.

Scratch branches are never merged into main. Vendor branches are never merged directly through standalone PRs; their commits may be incorporated only through approved foundation and upstream integration tickets, preserving verified ancestry.

## Stage order
Each ticket's scope, done-when gate and reasons are in [IMPLEMENTATION-PLAN.md](IMPLEMENTATION-PLAN.md); this table is the order.

| Phase | Ordered work |
| --- | --- |
| Phase 0 Pre-R (done) | R-PRE-0, R-PRE-1, R-PRE-2, R-LATEST-PLAN |
| Phase 1M Baselines on v0.6.0 (measurement only, alongside Phase 1) | P1M-01 GPU time/power/memory per scene (Instruments, powermetrics), P1M-02 count-based benches reusing upstream's instruction-count harness and adding allocations and context switches, P1M-03 T0 main-lag and input delay reusing GPUI Fast's input-latency histograms and frame telemetry, P1M-04 E1 typing profile, P1M-05 E2 kernel profile, P1M-06 binary size and clean build time |
| Phase 1 R-LATEST | R-LATEST-LEDGER, r-latest branch, R-LATEST-0 Foundation + R-LATEST-1 Build, R-LATEST-2 rendering + Stage G, R-LATEST-3 frame scheduling (RustUI's G5 path vs upstream CADisplayLink, CAMetalDisplayLink excluded), R-LATEST-4 editor/text, R-LATEST-5 accessibility/input/IME, R-LATEST-6 widgets/theme/RTL/visuals, R-LATEST-6a calendar and date picker (public chrono API, internal jiff boundary), R-LATEST-7 platform builds and remaining Zed-engine replacement, R-PERF-1 headless regressions, R-PERF-2 calendar navigation, R-PERF-1f middle Enter editor redesign, R-TOOLS-1 workflow acceleration, R-PERF-3, R-TOOLS-2 build acceleration, R-TOOLS-3 verification tooling, R-TOOLS-4 remaining workflow trials, R-TOOLS-5 historical CI coverage, R-LATEST-V final validation and owner-approved merge into main |
| Phase 1U R-UNIFY | U-0 API snapshot; U-1 runtime ownership; U-2 public boundary (owner approval); U-3 one theme; U-4…U-n component families; U-Z closing check |
| Phase 3 Editor redesign | R-DOC, R-SYNTAX, R-RENDER |
| Phase 4 Features R1→R6 (fixed order) | R-SPECS, R1-1…R1-4, GX-1, P4-01 lab registry; R2-0 gate, R2-1…R2-4; R3-1…R3-3; R4-1, R4-2, E12; R5-1 (audit of the existing AccessKit integration), R5-2…R5-4+, E13; R6-0…R6-3 |
| Phase 5 Measured quick wins | GX-0b, T8, E3, P5-01, P5-02, GX-8, P5-03 (port Windows occlusion culling to Metal), GX-6, GX-7, GX-9, GX-10 + E4, E5, E10, P5-04, P5-05, P5-06, P5-07, P5-08 |
| Phase 6 Stage B | GX-4, GX-5, B-01 theme engine, B-02 system glass, B-03 light/dark signal, B-04 visual states, B-05 fidelity re-certification |
| Phase 7 Damage and deep renderer | G2-8d-0, G2-8d, P7-01, GX-2, GX-3, P7-02 compositor tiles, P7-03, P7-04, GX-12, P7-05, P7-06, P7-07, P7-08, P7-09 |
| Phase 8 Text and editor depth | P8-01, P8-02, P8-03, E7, E8, E9 (conditional), GX-11, GX-13, GX-14, GX-15, P8-04, P8-05, E6 |
| Phase 9 Platforms and services | E11, Stage D, Stage H, Windows port, Linux port, tile-GPU ports, UI Studio, P9-UP |
| Phase 10 MVP and rename | Owner-managed repository rename at MVP |
| Phase 2 Upstream pipeline (after MVP) | P2-01 release-sync tool, P2-02 path map, P2-03 per-release ledger, P2-04 spec per change with tests (failing test first for bug fixes), P2-05 second-agent spec check, P2-06 Chorus mission (≈10 bug fixes first), P2-07 weekly release watch, P2-08 MVP definition |
| Conditional (start only when measured) | T1–T7, R2 beyond its gate, E14, blur pyramid, GPU-kept shape data, one-draw binning, Metal 4, indirect draws, vello_cpu, wide gamut |

The December 3 slider decision adopts Kit’s minimum-relative step grid in L-0046. With minimum 5 and step 10, pointer, keyboard and accessibility select 35 for the corresponding step. The v0.6.0 accessibility fixture retains its historical result of 40. L-0191 preserves date-only chrono bindings across the internal jiff conversion and protects representational limits from late write-back.

Complete the six Phase 1M measurements in two tickets before R-LATEST-V, only when the Mac is free. Group P1M-01 through P1M-03 in the first ticket and P1M-04 through P1M-06 in the second. Until MVP, add one line per new GPUI Fast or Kit release beyond 0.1.20 or 0.12.0 to [UPSTREAM-WATCH.md](UPSTREAM-WATCH.md), with its version, date and summary. Porting starts after MVP.

The A/B/C columns in the preserved inventory group historical changes. The foundation uses GPUI Fast 0.1.20 and Kit 0.12.0 directly. GPUI Fast is the sole UI engine on every platform; Zed-engine crates are not an alternative or fallback. GPUI Fast’s own non-engine helper crates remain allowed. See the [approved plan](IMPLEMENTATION-PLAN.md#gpui-fast-only-on-every-platform-owner-requirement-3-dec-2026) and [dependency audit](latest/FAST-KIT-ONLY.md).

## R-LATEST-LEDGER

Assign IDs to every active RustUI change and wrapper dependency in four groups:

1. Inventory every patch in patches/. All 187 approved patches are active, including block 0.1.6 and cosmic-text 0.19.0. List each candidate, proposed, parked or retired patch once as “not in v0.6.0”, with no test required.
2. Inventory every modified or RustUI-only file in owned GPUI crates and changed vendored folders.
3. Compare public items in the owned source with the pristine package. Identify each RustUI-added API that RustUI calls, including gpui::fast_draw_first_enabled and gpui::popup::PopupConstraintAdjustment. Record the call sites.
4. Trace exact upstream API items used by each wrapper file in crates/rustui, apps/rustui-lab, apps/latency-ref, apps/rustui-playground and examples/. Group by components, accessibility, theme, text, layout, runtime, preview, macros and apps.

- **LEDGER-1** (done, PR #5): dependency audit, approved patches and changed files.
- **LEDGER-2a**: Fast macro decision, reproducible public API snapshots, re-export uses and consumer cases.
- **LEDGER-2b**: inventory group iii in R-LATEST-1. Inventory group iv in the batch that touches each wrapper file. Assign the component audit A–D and U-4…U-n family count to R-UNIFY U-0.
- **LEDGER-3**: each R-LATEST batch adds its tests and records their passing v0.6.0 baseline before porting. R-LATEST-V adds the consumer test crate and runs the release pipeline’s existing fresh external-consumer check.

Begin the pristine foundation after LEDGER-2a and complete outstanding LEDGER-2b/3 work within each relevant migration batch before accepting it. Keep the v0.6.0 baseline and run each covering test there before porting the item.

For each item record the test ID, command, current v0.6.0 result, and kind (behaviour, performance, visual or platform). Mark missing coverage “NEW: <test name>”. A shared behavioural test explicitly asserts every covered behaviour and lists its item IDs in a comment. Record evidence with each disposition. Keep uncertainty visible as unverified.

**Test first.** Before migration, run the covering test successfully on v0.6.0. Write missing tests there first. Where practical demonstrate failure with the RustUI change removed. Compilation alone provides no behavioural evidence. Performance items use their own measured metric, with A/A first and five pairs under [MEASUREMENT_RULES.md](../perf/MEASUREMENT_RULES.md).

Close an item on the latest Fast and Kit base only when its test passes. For retained or adapted items, run with the port. Prefer upstream: solved-upstream requires the same test passing without the RustUI change and NEUTRAL or GAIN against the RustUI implementation on the same metric over five pairs for measured items. Otherwise retain or adapt. For obsolete behaviour prove absence or unreachability, test that condition, and cite the evidence before retiring a test. Account for every item.

## Integration branch r-latest (from main)

Batches merge into r-latest. Main keeps the v0.6.0 product until final validation.

## R-LATEST-0 Foundation + R-LATEST-1 Build

Use one ticket branch, r-latest-foundation. The native all-targets build passes. Track outstanding tests and work budgets in the [foundation checkpoint](latest/FOUNDATION.md) and [known failures](latest/KNOWN-FAILURES.md). Several two-hour tickets may push checkpoints before it compiles. Keep each modified package's current path and package name. This includes owned Fast, base, component, kit-assets, gpui, web and wgpu crates and modified vendor copies. Use the crate map and ledger to distinguish modified packages from unmodified platform dependencies. For a modified copy currently under vendor/, resolve the ordinary-source location and Cargo wiring before editing it: never hand-edit vendor/.

For each modified package, make two commits:

1. Pristine import. Apply the AGENTS.md archive rule once for files present at pre-reset-2026-11. Prepare archive copies before the import so they cannot alter the imported subtree. Use the latest verified vendor-crates commit as the second parent. Run the following with P set to the existing package path and latest set to its vendor commit:

   ```sh
   git merge -s ours --no-commit --allow-unrelated-histories "$latest"
   git rm -r -q "$P"
   git read-tree --prefix="$P/" -u "$latest"
   git commit
   test "$(git rev-parse "HEAD:$P")" = "$(git rev-parse "$latest^{tree}")"
   test "$(git rev-parse HEAD^2)" = "$(git rev-parse "$latest")"
   ```

2. Manifest adaptation. Change only Cargo.toml files for RustUI package identity, sibling paths, features and workspace settings. List every changed line in the commit message. Preserve imported source bytes in both commits.

Run cargo vendor for unmodified dependencies, including unmodified Fast Linux, Windows, wgpu and web packages. Update the release verifier's package count and checksums against the resolved graph. For block and cosmic-text keep the tested RustUI change when the graph retains its version. If it moves, port the change as a tested ledger item.

Disable replay and replay verification for each migrated package at every caller in [PATCH-REPLAY.md](latest/PATCH-REPLAY.md), including CI, scripts/check.sh and release scripts. Keep patches/ read-only. Foundation tickets may change these steps. Preserve source authentication and ordinary build, behaviour and performance checks. No check is removed. If a migration check becomes obsolete, replace it with an equivalent test in the same PR and show both checks. [PATCH-AUDIT residual](latest/PATCH-AUDIT-RESIDUAL.md)

Apply the audited Kit feature configuration and eliminate macOS Zed-engine edges in R-LATEST-0. Preserve all functions and record graph and test evidence; install the dependency guard specified in the approved plan. In the manifest-only commit, Base and Component switch `gpui_macros` to `gpui-fast-macros =0.1.20` and keep the inspector feature mapping. Build both with inspector enabled and in debug mode, and test a reflected StyledExt method through the inspector reflection API (L-0178). “Public API snapshot unchanged” means `scripts/public-api-snapshot.sh --gate` exits 0. Every migration PR also attaches `--report` output and explains each Fast and Kit difference with a ledger item or owner decision.

Build makes the minimum source changes for all workspace targets to build and tests to run. Cite a ledger item or upstream API change for each edit. Merge into r-latest only at that point. Record every remaining failing test by name and ledger ID as the known-failure list.

## R-LATEST-2…n Batches

| Batch | Area |
| --- | --- |
| R-LATEST-2 | Rendering + Stage G damage/scroll shift. Score each scene across renderers. An individual ledger item needs its own isolated measurement and passing behavioral and visual tests. [Native proof and measurement status](latest/RENDERING.md). |
| R-LATEST-3 | Frame scheduling, G5 latency profile and display sync. Compare RustUI’s G5 path with upstream CADisplayLink. Exclude CAMetalDisplayLink. Prove [all six G5 source cases](latest/KNOWN-FAILURES.md#mandatory-r-latest-3-release-source-acceptance) on Fast 0.1.20 and retain their v0.6.0 references. |
| R-LATEST-4 | Editor/text: borrow-text, Enter cheap-first, L9 highlighter, P-series and the plain CoreText Hebrew edge hit (L-0102). [Port and tests](latest/LEDGER.md#r-latest-4-editor-and-text). Exact typing and log budgets remain open. |
| R-LATEST-5 | Accessibility (AccessKit), input and IME. Kit opens a dialog on its first eligible child. Native Arabic and Japanese input-source and candidate-panel checks remain pending. [Ledger](latest/LEDGER.md#r-latest-5-accessibility-input-and-ime) |
| R-LATEST-6 | Widgets, theme, RTL and visuals: select, slider, tree, menus, dialogs. Reuse the shared root, restore color-picker focus, and reduce editor fold and Fast scene-batch work. Both exact typing gates remain open (L-0202) because the tagged and migrated typing frames differ. Warm typing was neutral in round 2. In the focused follow-up, warm Total is neutral and Immediate is inconclusive. [P3b and paired performance](latest/LEDGER.md#focused-matched-headless-comparisons) still block acceptance. Owner visual review stays open. |
| R-LATEST-6a | Calendar and date picker. Keep the public chrono API. Kit uses civil jiff dates where representable and checked chrono navigation elsewhere, with one picker and calendar grid. [Tests](latest/LEDGER.md#r-latest-6a-calendar). Both [calendar timing regressions](latest/KNOWN-FAILURES.md#calendar-timing-blockers-for-r-latest-v) block R-LATEST-V. |
| R-LATEST-7 | Hosted Linux and Windows builds, workspace tests and automated Fast controls pass. Interactive Windows redraw and first paint after idle remain pending. Retired Zed-engine folders are archived and the locked platform graphs use GPUI Fast only, including the deferred wasm32 graph. [Platform verification](latest/KNOWN-FAILURES.md#r-latest-7-native-platforms) |

R-LATEST-2 rendering and R-LATEST-3 frame scheduling are implementation-complete. Their performance gates remain open. Run the deterministic Lab work budgets, warm headless bench and `scripts/check.sh --perf` on every porting ticket. Use the original v0.6.0 baseline for the headless comparison, with A/A first and five matched pairs, including typing. Reserve live GPU, energy and latency measurements for the quiet-Mac baseline tickets and R-LATEST-V, on a freshly restarted Mac on mains power with no other sessions or agents. Keep display qualification, A/A, five matched pairs, the 14.4 ms typing median and the ±3% thresholds. A performance ledger item stays open until its isolated comparison passes. [Measurement evidence](latest/RENDERING.md#r-latest-3-combined-measurement)


R-LATEST-3 retains these six acceptance tests, with tagged controls and equivalent assertions on the live Fast 0.1.20 paths.

- `test_exact_pool_and_scope_tests_and_default_off`
- `test_candidate_surface_coalescing_state`
- `test_cpu_admission_precedes_all_runtime_scene_builds`
- `test_draw_first_is_queued_after_local_edit_before_legacy_effects`
- `test_runtime_selection_and_generation_safe_handoff`
- `test_order_source_drain_dirty_retry_and_legacy_capacity`


Each batch requires a passing full build, passing area and ledger tests, and evidence for every item it closes. Compare failing test identities to the previous r-latest commit: the list can only shrink. Record deterministic behaviour and work counts on each batch. The two baseline tickets and R-LATEST-V provide the NEUTRAL or GAIN evidence against v0.6.0 on each optimization’s own metric. Keep unrelated repairs in their own batch.

## R-PERF-1 Headless regressions before final validation

PR #9 entered the foundation under the owner’s integration exception. Resolve [every open P3b and paired result](latest/KNOWN-FAILURES.md#r-perf-1-blockers-for-r-latest-v) before R-LATEST-V. Kit’s earlier caret reveal accounts for the five additional first-paint shapes on middle Enter. Measure the foreground cost and log append independently. [R-PERF-1 ledger](latest/LEDGER.md#r-perf-1-foreground-editing-and-log-append) Keep the original absolute ceilings and qualify all cases with A/A and five alternating matched pairs.

R-PERF-1 compares each open headless workload against both v0.6.0 and the pre-ticket platform head. The two exact typing-work budgets retain their original counts until pixel, text and caret parity is demonstrated and the owner approves a change. R-PERF-1c found the shipping rounded split faster on the GPU for the first painted typing frame. Both unsplit quads and the cached Metal interior remain opt-in diagnostics. Any default change requires qualified CPU, GPU and energy evidence with pixel and damage parity. Energy per operation remains pending. R-PERF-1d traced the earlier caret reveal to source rows and gutter labels and removed an unused tab-stop shape from each tab-free edit. Its matched timing gate and L-0202 visual decision are tracked in the [editor first-paint ledger](latest/LEDGER.md#r-perf-1d-editor-first-paint). [Rounded-quad measurements and startup pixels](latest/LEDGER.md#r-perf-1c-rounded-quad-split) R-PERF-1e reduced row lookup allocations and gutter probe work. Middle Enter Immediate still measured 0.8715 ms/key against the 0.831 target in five qualified pairs. The original typing-work, middle Enter, block-close, string-close and log gates still apply. [Source-row and gutter results](latest/editor-1e/MEASUREMENTS.md)

## R-PERF-2 Calendar navigation before final validation

Ordinary and extended calendar navigation regressed against v0.6.0 by 47% and 52% CPU. Investigate layout and prepaint first. Preserve the full public chrono range and clear both paired performance gates before R-LATEST-V. [Original calendar timing](latest/LEDGER.md#r-latest-6a-calendar-timing) · [R-PERF-2 paired results](latest/calendar-perf/MEASUREMENTS.md#reusing-immutable-day-identities)

## R-PERF-1f Middle Enter editor redesign

The immutable-font and adjacent-span changes preserve the earlier reveal on all eleven compared frames. Both equal-action calendar workloads earned GAIN. Editor timing and the original ceilings remain separate gates. [R-PERF-1f results](latest/editor-1f/MEASUREMENTS.md#final-editor-gates)

Keep the earlier caret reveal on middle Enter. For the two cold visible source rows, measure native attribute and setup costs, reuse shaped text only on an exact match, and bound cache retention. Test invalidation when the font-registration epoch changes. Verify that first-paint work does not move to a later frame. R-PERF-3 tests log append independently of the editor. Apply the five-pair NEUTRAL-OR-BETTER rule separately to each row. Both final calendar workloads qualify on their original inputs. Test shared calendar actions independently. All 14 P3b limits, every outstanding relative timing row and the text-plus-caret live gate must pass before the main merge. [Original calendar classifications and additional acceptance](latest/calendar-perf/MEASUREMENTS.md#r-perf-1f-acceptance-of-the-existing-calendar-pairs)

## R-TOOLS-1 Workflow acceleration

Use targeted Cargo screening, stable work-budget staging and verified frozen references to shorten iteration. Resolve all open editor gates before R-LATEST-V. [Commands and cache inputs](latest/LEDGER.md#r-tools-1-workflow-acceleration)

## R-TOOLS-2 Build acceleration

Measure the native edit loop with pinned Cargo and isolated experimental targets. Keep the existing compiler, acceptance commands and scoring binaries. [WAL build-loop ledger](latest/LEDGER.md#r-tools-2-build-acceleration)

On 5 Dec 2026 the owner accepted the L-0202 indent-guide difference against v0.6.0 and approved the two exact typing work-count updates. At that checkpoint log append, the remaining first-paint and timing rows, and the text-plus-caret presentation gate blocked final validation. [L-0202 owner decision](latest/KNOWN-FAILURES.md#owner-decisions)

## R-PERF-3 Log append

Log append met its v0.6.0 timing and pixel requirements on the existing renderer. Eleven of 14 P3b workloads passed. Middle Enter Immediate exceeded both ceilings. String-close Immediate and Total remain PENDING after unstable CPU controls. [R-PERF-3 results](latest/log-perf/MEASUREMENTS.md)

## R-TOOLS-3 Verification tooling

Use the exact-head CI register, shared host lock, guarded test selection and canonical reference cache. Preserve lossless frames and the original Cargo, source, API and scored product gates. Keep historical checks until the owner approves a change supported by equivalent coverage. [Workflow and audit](latest/LEDGER.md#r-tools-3-verification-tooling)

## R-TOOLS-4 Native workflow handoff

Use pinned Cargo for Lab screening. The WAL handoff records the verified standalone dependency fixture, compiler and cache trials, exact coverage proposal, reference reuse, and remaining decisions. [Results and evidence index](latest/LEDGER.md#r-tools-4-native-workflow-handoff)

## R-LATEST-V Final validation vs v0.6.0

Match each input ID to the first presented drawable containing both the expected text revision and caret revision using the existing G5 `addPresentedHandler` callback and the drawable’s `presentedTime`. Measure typing, middle Enter, block close, string close and caret-only navigation. Report p50, p95 and counts of dropped and unmatched events. Qualify A/A and run five matched pairs against v0.6.0. Retain the 14.4 ms typing median and all CPU, GPU and energy parity gates. [Presentation hook](../../crates/rustui-gpui-fast-apple/src/fast/present_order.rs#L90-L125)

Blocking, never waived. The known-failure list is empty, every active item has a passing test on the latest Fast and Kit base, and zero items are unverified. For the empty-known-failures criterion, Adil excludes only the three transferred R-UNIFY reproducers (2026-12-14). They stay open in R-UNIFY. Prove functional parity with scripts/check.sh, Metal proofs, scene tests and external consumer defaults. For every screen-oracle difference identify the upstream commit or ledger item, present side-by-side light and dark comparisons vs v0.6.0 and obtain owner visual approval. Prove platform parity for in-scope builds. The dependency guard must reject any remaining Zed-engine crate in every supported platform graph; deferred web execution is not a completed runtime check. Confirm the public API snapshot matches the approved baseline with `scripts/public-api-snapshot.sh --gate`. Require NEUTRAL or GAIN against v0.6.0 on every scene and every proven optimization's own metric. Verify vendor origins, counts and checksums, disable replay for all migrated packages and check no patch applies twice. For R-LATEST-V, only Calendar 21/28, Date Picker 23/30 and Select 24/26/31/33 qualify as **TRANSFERRED** and leave the unverified active count. Each must have a written requirement, a tracked reproducer or acceptance test, R-UNIFY as its owning phase and Adil’s sign-off (option A, 14 Dec 2026). All eight stay OPEN and block R-UNIFY completion and release. Adil accepted Path 60 as **OWNED-REPLACEMENT** on 2026-12-14. [PR #38](https://github.com/abouzoubaa/rustui2/pull/38) merged into foundation at `1b1f86d24c9d95100cc6c52a640b6512cfb50798` with parents `74962b2a` and `d1f07a24`. [Post-merge CI 49335933404](https://github.com/abouzoubaa/rustui2/actions/runs/49335933404) passed on hosted macOS Source, Linux and Windows, with $0 NoMac spend. Path 60 is resolved on foundation. The 18/18 real-Metal `path_60_coverage` rerun remains required before release.

The owner approves public API changes (including any future change to the public chrono date types), toolchain changes, visuals/defaults, performance exceptions and the final real merge commit from r-latest to main. Main CI must also succeed before that merge. A performance exception cannot waive final validation or admit a regression. That merge replaces the transitional GPUI section of AGENTS.md with the ordinary-source rules for main and retires patch-only rules permanently.

After final validation, complete Phase 1U before R-DOC, in the stage order above. For later upstream releases merge each next vendor-crates commit into its existing path with `-X subtree=<path>`.

## R-UNIFY — One owned framework

Follow the [approved Phase 1U architecture](IMPLEMENTATION-PLAN.md#phase-1u--r-unify-one-framework-owner-approved-3-dec-2026): one public RustUI API; owned internal GPUI Fast engine and Kit toolkit crates with upstream ancestry preserved; one implementation per component; RustUI-owned startup, Root and theme; Kit-only widgets internal until approved. Every ticket preserves the API snapshot except explicitly owner-approved U-2 changes, passes ledger tests, visual and behaviour gates, and NEUTRAL or GAIN performance checks. Confirm the absence of Zed-engine dependencies across supported graphs and that archived folders remain unused.

## R-DOC — Zero whole-document copies per ordinary key

**Goal.** Implement the document-model work defined in
[R-BACKLOG.md, R-DOC](R-BACKLOG.md#r-doc--one-document-model), with zero
whole-document copies for an ordinary key. R-DOC begins in Phase 3.

**Tickets (each ≤ 2 h).** Split the linked backlog work into independently
testable specifications and bounded implementation tickets; keep its detailed
scope in the backlog rather than duplicating it here.

**Acceptance gates.** Meet the linked R-DOC behavior and allocation criteria,
prove zero whole-document copies per ordinary key, and pass the shared source,
P3a/P3b, scene, screen, Metal, and external-consumer gates against v0.6.0.

## R-SYNTAX — Syntax work

**Goal.** Complete the syntax work specified in
[R-BACKLOG.md, R-SYNTAX](R-BACKLOG.md#r-syntax--coalesce-syntax-work-by-revision)
after R-DOC, preserving the backlog as the scope and acceptance source.

**Tickets (each ≤ 2 h).** Specify and implement one bounded backlog change per
ticket. Start each bug fix with a failing RustUI test and retain the upstream
pipeline's second-agent specification check where applicable.

**Acceptance gates.** Meet the linked R-SYNTAX criteria and pass the shared
source, P3a/P3b, Metal, scene, screen-oracle, and consumer-default gates, with
NEUTRAL or GAIN against v0.6.0. Do not use this plan to relax the backlog's tests.

## R-RENDER — Render work

**Goal.** Complete the render work specified in
[R-BACKLOG.md, R-RENDER](R-BACKLOG.md#r-render--reuse-render-buffers)
after R-SYNTAX, keeping detailed scope and criteria in that backlog.

**Tickets (each ≤ 2 h).** Use bounded, separately measured rendering changes
with explicit lifetime and correctness tests.

**Acceptance gates.** Meet the linked R-RENDER criteria and pass the shared
source, identical P3a counts, P3b timing, Metal, scene, screen-oracle, and
consumer-default gates; require NEUTRAL or GAIN against v0.6.0.

## R1–R6 — Fixed implementation order

Run **R1 → R2 → R3 → R4 → R5 → R6** in this order. Each stage
requires bounded tickets, the shared acceptance gates, measured NEUTRAL or GAIN against
v0.6.0, and owner approval for visuals/defaults.

### R1 — Debug overlay

**Goal.** Add a debug overlay on the merged code so rendering and interaction
diagnostics can be inspected during development.

**Tickets (each ≤ 2 h).** Separate the overlay specification, bounded diagnostic
views, and validation. The owner approves its visual presentation and default.

**Acceptance gates.** Cover diagnostic correctness and lifecycle behavior with
tests, preserve ordinary application behavior, and pass the shared gate set.

### R2 — Reactive properties, gated by R2-0

**Goal.** Introduce reactive properties on the merged ownership and scheduling
model. **R2-0 must be accepted before any reactive-property implementation.**

**Tickets (each ≤ 2 h).** R2-0 specifies the semantics, boundaries, tests, and
acceptance decision; later tickets implement one approved slice at a time.

**Acceptance gates.** Record the R2-0 decision, verify update ordering,
subscription lifetimes and public compatibility, and pass the shared gate set.

### R3 — Binding<T>

**Goal.** Deliver the planned typed `Binding<T>` work after R2, preserving
observable application behavior across state propagation.

**Tickets (each ≤ 2 h).** Specify compatibility first, then implement and test
bounded binding changes and consumer integration.

**Acceptance gates.** Verify reads, writes, observer delivery and teardown,
preserve external-consumer defaults, and pass the shared gate set.

### R4 — Theme hot reload

**Goal.** Add theme hot reload after R3 with predictable publication and repaint
behavior on the merged code.

**Tickets (each ≤ 2 h).** Split theme publication, bounded consumer integration,
and visual validation into separately reviewable work.

**Acceptance gates.** Test reload and retained-state behavior, pass the shared
gate set, and obtain the owner's visual and default decisions.

### R5 — AccessKit

**Goal.** Complete the AccessKit stage after R4 while preserving portable
platform code and tested native interaction semantics.

**Tickets (each ≤ 2 h).** Specify semantics and map one bounded accessibility
surface per implementation ticket, with focused behavior checks.

**Acceptance gates.** Verify semantics, focus and action behavior, preserve the
existing scene/screen results, and pass the shared gate set.

### R6 — Software fallback

**Goal.** Add the software fallback after R5 without removing existing platform
or GPU implementations.

**Tickets (each ≤ 2 h).** Specify fallback selection and compatibility, then
implement bounded paths and correctness checks. The owner selects defaults.

**Acceptance gates.** Verify fallback selection, scene correctness and measured
costs, retain the Metal and platform proofs, and pass the shared gate set.

## Stage B — Native widget and theme engine

**Goal.** Build the native widget / theme engine and the **macOS 27 look** on the
merged code.

**Tickets (each ≤ 2 h).** Specify and implement one bounded widget/theme slice
per ticket, retaining upstream layout and adding RustUI code in new files.

**Acceptance gates.** Pass the shared gate set and behavior tests, retain all
platform implementations, and provide side-by-side RustUI/macOS 27 references
in light and dark appearances. The owner approves visuals and defaults.

## G2-8d — Early damage, then deep G and GX GPU work

**Goal.** Address **G2-8d early damage first**, then the other deep G items and
GX GPU tickets on the merged code.

**Tickets (each ≤ 2 h).** Give each damage/G/GX change a separate specification,
bounded implementation, and measured comparison. Do not skip ahead of G2-8d or
combine unrelated GPU changes into one ticket.

**Acceptance gates.** Pass the shared gate set, including Metal presentation
proofs, scene tests and the screen oracle. Use the measurement rules' actual
presentation endpoints and NEUTRAL/GAIN verdicts against v0.6.0; the owner
approves any default change.

At MVP, the owner handles the planned repository renames (rustui → rustui0, then rustui2 → rustui). Preserve public license attribution and platform code. Do not register a self-hosted runner on the public repository.

## R-TOOLS-5 Historical CI coverage

Use the tagged assertion crosswalk to review the proposed split of the source job. Preserve the original historical selectors, live product checks and acceptance gates. [Coverage, costs and owner decision](latest/R-TOOLS-5-CI-COVERAGE.md)

## R-CONSOLIDATE and proposed post-consolidation order

R-CONSOLIDATE collects PRs #11–#20 into one review candidate targeting
`r-latest-foundation`, starting at PR #20 head
`0a9171afce6d7c688524424077628d20e563a219`. No merge is authorized by this
ticket. Main and PR #8 remain untouched; PRs #11–#20 stay open until the owner
approves a later merge and their closure as superseded. Codex owns the candidate
and its related docs, Claude writes prompts, and Abium reviews. Only the owner
approves merges. Preserve ADDONS.md, owner decisions, original tests,
optimizations, historical proof and every migration gate.

The following sequence is a **proposal**, not authorization to implement or a
claim that any gate has passed:

1. **R-FIX-1** — restore mixed-direction plain-line caret and hit-testing behavior
   found by PR #21, retaining tagged, wrapped-row and pure RTL controls.
2. **R-FIX-2** — move patched cosmic-text into ordinary owned source with
   provenance, approved bidi behavior and historical replay preserved.
3. **R-PERF-1g** — resolve the remaining editor performance rows under their
   original ceilings, A/A controls and five matched pairs.
4. **R-MEASURE-1** — complete P1M-01 through P1M-03 against v0.6.0.
5. **R-MEASURE-2** — complete P1M-04 through P1M-06 against v0.6.0.
6. **Owner native session** — resolve native/manual and visual decisions,
   including outstanding input, presentation, GPU and energy evidence.
7. **R-LATEST-V** — verify every migration gate and obtain owner approval for
   integration into main; green consolidation CI alone does not close it.

[Consolidation register and evidence](latest/LEDGER.md#r-consolidate-register).
[All retained blockers](latest/KNOWN-FAILURES.md).

R-FIX-1 stopped at the plain-line producer boundary. The owner must approve carrying native direction and cluster metadata into plain layouts before the proposed sequence can advance. [Witness and red tests](latest/LEDGER.md#r-fix-1-scope-stop)

The R-FIX-1b owner decision splits the adapter import from the behavior restoration.
The first PR owns the two 0.1.20 adapters and verifies dependency and feature equivalence.
The second uses the approved cluster payload and Kit tab-stop shift on PR #23.
R-OWN-ADAPTERS updates the current Windows test fixture and consumer lock in PR #24.
Ownership acceptance requires its exact-head native CI, release checks and review.
[Preflight and fixture evidence](latest/LEDGER.md#r-fix-1b-adapter-ownership-preflight)

R-FIX-1c qualified and merged the adapter PR into foundation. The three inherited full-release blockers remain mandatory. [Qualification](https://github.com/abouzoubaa/rustui2/pull/24#issuecomment-7452509222).

PR #23 carries the mixed-direction repair on the qualified foundation. Closing R-FIX-1 requires the platform controls, P3 work counts, release gates and review of the same candidate. R-FIX-2 has owner authorization to relocate cosmic-text 0.19.0. The [ownership ledger](latest/LEDGER.md#r-fix-2--cosmic-text-source-ownership) records the candidate and its acceptance gates.

R-FIX-1c stopped on a consumer outside the approved map. Authorizing row-aware interactive hitboxes and the related retained measurements is an open owner decision. PR #23 stays a draft. [Scope finding](https://github.com/abouzoubaa/rustui2/pull/23#discussion_r4815420181)

R-FIX-1d authorizes the four consumer fixes, a native DirectWrite geometry oracle, a test-binary manifest and an OFL Arabic fixture. The owner still needs to decide how to handle the two preedit surfaces with changed mixed-direction tab placement. Continue tracking all inherited release and performance gates.

R-FIX-1e authorizes wrapped-row and cluster-offset consumers. PR #23 carries the extraction and tab-placement repairs. Per-consumer regressions, owner review of two preedit triptychs and the inherited full-release gates are open. [Consumer audit and geometry](latest/r-fix-1e/README.md)

R-FIX-1f retains native paragraph clusters through fallback reflow and exercises Kit’s complete library test target. The owner authorized the mechanical calendar test conversion. Final visual approval and all release, CI and independent review gates remain mandatory. [Implementation and Kit inventory](latest/LEDGER.md#r-fix-1f-paragraph-reflow-and-kit-selection)

R-INTEGRATE-1 submits the combined foundation candidate for exact-head review. Visual, API and merge approval are pending. All remaining migration gates stay open. [Candidate scope and blockers](latest/LEDGER.md#r-integrate-1-foundation-candidate)

PATCH-CLOSURE-1 merged at `5340b5fc` in PR #30. Foundation Source is **NOT ACQUIRED** on all three attempts. Adil approved requiring all three hosted checks on the PC-2 foundation merge commit after exact-head PR checks and review. PATCH-CLOSURE-2 guards the manual legacy archive replay. The first 16 ordered paths have dispositions in the ledger. The paired L-0035 and L-0036 platform feature is opt-in and leaves the default dependency graphs unchanged. PC-3 follows PC-2 with 45 paths remaining under the existing migration gate. [Gate order](IMPLEMENTATION-PLAN.md#owner-approved-pc-2-gate-order) · [Outstanding qualification blocker](IMPLEMENTATION-PLAN.md#outstanding-qualification-blocker) [Implementation sequence](IMPLEMENTATION-PLAN.md?plain=1#L677) · [Foundation CI](https://github.com/abouzoubaa/rustui2/actions/runs/48589479667)
