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

## Pre-R (done)

R-PRE-0 repos, R-PRE-1 upstream inventory, R-PRE-2 crate map + provenance + overlap + merge dry run. The A/B/C columns in the preserved inventory group historical changes. The foundation uses GPUI Fast 0.1.20, Kit 0.12.0 and gpui-pre 0.3.15 together.

## R-LATEST-LEDGER

Assign IDs to every active RustUI change and wrapper dependency in four groups:

1. Inventory every patch in patches/. All 187 approved patches are active, including block 0.1.6 and cosmic-text 0.19.0. List each candidate, proposed, parked or retired patch once as “not in v0.6.0”, with no test required.
2. Inventory every modified or RustUI-only file in owned GPUI crates and changed vendored folders.
3. Compare public items in the owned source with the pristine package. Identify each RustUI-added API that RustUI calls, including gpui::fast_draw_first_enabled and gpui::popup::PopupConstraintAdjustment. Record the call sites.
4. Trace exact upstream API items used by each wrapper file in crates/rustui, apps/rustui-lab, apps/latency-ref, apps/rustui-playground and examples/. Group by components, accessibility, theme, text, layout, runtime, preview, macros and apps.

For each item record the test ID, command, current v0.6.0 result, and kind (behaviour, performance, visual or platform). Mark missing coverage “NEW: <test name>”. A shared behavioural test explicitly asserts every covered behaviour and lists its item IDs in a comment. Record evidence with each disposition. Keep uncertainty visible as unverified.

**Test first.** Before migration, run the covering test successfully on v0.6.0. Write missing tests there first. Where practical demonstrate failure with the RustUI change removed. Compilation alone provides no behavioural evidence. Performance items use their own measured metric, with A/A first and five pairs under [MEASUREMENT_RULES.md](../perf/MEASUREMENT_RULES.md).

Close an item on the latest trio only when its test passes. For retained or adapted items, run with the port. Prefer upstream: solved-upstream requires the same test passing without the RustUI change and NEUTRAL or GAIN against the RustUI implementation on the same metric over five pairs for measured items. Otherwise retain or adapt. For obsolete behaviour prove absence or unreachability, test that condition, and cite the evidence before retiring a test. Account for every item.

## Integration branch r-latest (from main)

Batches merge into r-latest. Main keeps the v0.6.0 product until final validation.

## R-LATEST-0 Foundation + R-LATEST-1 Build

Use one ticket branch, r-latest-foundation. Several two-hour tickets may push checkpoints before it compiles. Keep each modified package's current path and package name. This includes owned Fast, base, component, kit-assets, gpui, web and wgpu crates and modified vendor copies. Use the crate map and ledger to distinguish modified packages from unmodified platform dependencies. For a modified copy currently under vendor/, resolve the ordinary-source location and Cargo wiring before editing it: never hand-edit vendor/.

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

Disable replay and replay verification for each migrated package at every caller in [PATCH-REPLAY.md](latest/PATCH-REPLAY.md), including CI, scripts/check.sh and release scripts. Keep patches/ read-only. Foundation tickets may change these steps. Preserve source authentication and ordinary build, behaviour and performance checks.

Build makes the minimum source changes for all workspace targets to build and tests to run. Cite a ledger item or upstream API change for each edit. Merge into r-latest only at that point. Record every remaining failing test by name and ledger ID as the known-failure list.

## R-LATEST-2…n Batches

| Batch | Area |
| --- | --- |
| R-LATEST-2 | Rendering + Stage G damage/scroll shift |
| R-LATEST-3 | Frame scheduling + G5 latency profile + display sync |
| R-LATEST-4 | Editor/text: borrow-text, Enter cheap-first, L9 highlighter, P-series |
| R-LATEST-5 | Accessibility (AccessKit), input and IME |
| R-LATEST-6 | Widgets, theme, RTL and visuals: calendar, select, slider, tree, menus, dialogs |
| R-LATEST-7 | Platform builds: Linux, Windows, web |

Each batch requires a passing full build, passing area and ledger tests, and evidence for every item it closes. Compare failing test identities to the previous r-latest commit: the list can only shrink. Every previously closed optimization must measure NEUTRAL or GAIN vs v0.6.0 on its own metric. Measure and record optimizations awaiting their batch without blocking on them. Keep unrelated repairs in their own batch.

## R-LATEST-V Final validation vs v0.6.0

Blocking, never waived. The known-failure list is empty, every active item has a passing test on the latest trio, and zero items are unverified. Prove functional parity with scripts/check.sh, Metal proofs, scene tests and external consumer defaults. For every screen-oracle difference identify the upstream commit or ledger item, present side-by-side light and dark comparisons vs v0.6.0 and obtain owner visual approval. Prove platform parity. Require NEUTRAL or GAIN against v0.6.0 on every scene and every proven optimization's own metric. Verify vendor origins, counts and checksums, disable replay for all migrated packages and check no patch applies twice.

The owner approves public API changes (including Kit's chrono → jiff transition, since RustUI directly pins chrono =0.4.45), toolchain changes, visuals/defaults, performance exceptions and the final real merge commit from r-latest to main. A performance exception cannot waive final validation or admit a regression. That merge replaces the transitional GPUI section of AGENTS.md with the ordinary-source rules for main and retires patch-only rules permanently.

Only then proceed in order through R-DOC, R-SYNTAX, R-RENDER, R1–R6, Stage B, G2-8d and deep G / GX. For later upstream releases merge each next vendor-crates commit into its existing path with `-X subtree=<path>`.

## R-DOC — Zero whole-document copies per ordinary key

**Goal.** Implement the document-model work defined in
[R-BACKLOG.md, R-DOC](R-BACKLOG.md#r-doc--one-document-model), with zero
whole-document copies for an ordinary key. R-DOC begins after R-LATEST-V.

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
