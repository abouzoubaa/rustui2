# RustUI Stage R — Implementation Plan and Roadmap

Owner: Adil Bouzoubaa · Architecture approved 3 Dec 2026. The current migration decisions, gates and verification status are maintained in this repository.

**Companion document:** [docs/stage-r/ADDONS.md](ADDONS.md) ("Stage R addons", Parts 0–8) holds the reasoning, evidence and technical detail behind every ticket here, plus a GPU [glossary](ADDONS.md#glossary) (51 terms). This plan says what to do and when; the addons say why and how. Before starting a ticket, read the addons section named in its row or in the traceability index. New research goes into the addons first; this plan only gets the resulting ticket change. The companion is a historical reference. Later owner decisions and the current ledger, known failures and gates in this repository take precedence.

## Summary

Stage R runs in phases 0 to 10, with baseline phase 1M alongside phase 1: rustui2 first moves to the latest GPUI Fast 0.1.20, GPUI Kit 0.12.0, with GPUI Fast as the only UI engine on every platform, and every feature in the two source files then lands on that validated base. The two sources are the handoff for this reviewer role and "Stage R addons" Parts 0–8. Every item they contain appears in the traceability index below, mapped to a ticket and phase, or to a written reason why it is conditional or not adopted. The end state is one framework: rustui is the only public API, over two internal layers that rustui2 owns, the GPUI Fast engine and the toolkit taken from GPUI Kit (architecture approved 3 Dec 2026).

Three decisions shape the order:

- **Latest-first (owner, 3 Dec 2026).** The old plan (R0 pure merge of the pinned 0.1.14 / 0.9.1) is replaced by the R-LATEST migration. Part 4's upstream improvements arrive with the base and are judged inside the migration batches, under the prefer-upstream-when-proven rule.
- **R before B, G2-8d after B** (Part 7.2). Features that need deep GPUI access wait until GPUI is ordinary RustUI source.
- **Measure before changing.** Measurement-only work (GPU baseline, count-based benches, main-lag baselines, typing and kernel profiles) runs first, on the v0.6.0 code, so every later gate has a baseline. Only one Codex session measures on the Mac at a time.

How to read it: phases run top to bottom; "(addons X)" points to the section of ADDONS.md with the details; ticket IDs from the sources are kept (R1-1, GX-4, E3, T0); items that had no ID get a phase-prefixed ID here (for example P5A-03). The index shows where every source item lands.

## Ground rules for every ticket

These rules come from the handoff, Part 1 §1, Part 5.12 and AGENTS.md, and they bind every ticket below.

| Area | Rule |
| --- | --- |
| Ticket shape | Max 2 hours, one branch + one PR, push WIP before stopping, explicit stop rule, report as DONE / NOT DONE / GIT. |
| Merging | Routine merge by Codex only when all criteria pass, CI is green and every review finding is resolved; real merge commits only, never squash or rebase; CI re-verified on the new main commit. |
| Owner approval | Architecture, public API, toolchain, visual or default changes, performance exceptions, releases, repo settings, the r-latest → main merge. |
| Measurement | MEASUREMENT\_RULES.md: identical-binary A/A first; five matched pairs; GAIN (all ≤ −3%), NEUTRAL (all within ±3%), REGRESSION (all > +3%), else INCONCLUSIVE. A REGRESSION blocks and is never retried away; INCONCLUSIVE is never a pass. |
| What to measure | Warm headless bench and work counts, not live-app CPU (macOS background noise). Realistic inputs, total cost (Immediate + Total CPU per key), not per frame only. Battery tickets are judged by energy (mW × time); GPU never by wall-clock frame time. Record display size and scale with every GPU result. |
| Instruments off | Never measure with the R1 overlay, Metal HUD or a GPU capture active. |
| Defaults | New behaviour sits behind an env switch, OFF by default; the owner decides adoption. Budgets are recalibrated only after a default change and only with owner approval. |
| Visuals | Side-by-side screenshots, RustUI vs reference, light and dark; Codex never self-approves visuals. |
| macOS versions | Minimum macOS 13. Any macOS 14+ (or 15+, 26+) technique keeps a working fallback. |
| Platforms | Linux, Windows, web and wgpu code is never deleted. Web/Wasm is deferred: no tickets run or report web checks until after MVP. |
| Dev-only code | Debug features (R1, R4 dev mode, live preview) are compiled out of release by a cargo feature, not just switched off at runtime. |
| Code facts | Never guess what the code contains: every "check the code" step writes a file path and a finding, or NOT FOUND. |
| Source of change | On r-latest and after it: ordinary source, no new patch files; patches/ stays read-only history. On main until R-LATEST-V: the patch-only rule. |

## Roadmap overview

*Roadmap diagram: see the PDF or the live plan (phases 0–10 plus 1M baselines and 1U R-UNIFY, each with its gate).*

Read it top to bottom: each phase closes on the gate at its right. Phase 1M only measures the v0.6.0 code and runs beside Phase 1. Phase 5 tickets may interleave with Phase 4 when the Mac is free for measuring.

The same roadmap is on a shared whiteboard: [RustUI Stage R roadmap](https://claude.ai/artifact/Xj5Jv7StXjVr3moG8UkjB5).

## Upstream check (3 Dec 2026)

All 411 upstream commits since RustUI's pins (146 in GPUI Fast 0.1.15–0.1.20, 265 in GPUI Kit 0.10–0.12) were reviewed, and the 0.1.20 source was read where it mattered. The phase order holds; the items below were adjusted in place.

| Topic | What 0.1.20 / 0.12.0 actually has | Effect on this plan |
| --- | --- | --- |
| Opaque pass | Rounded and bordered boxes already split into an opaque middle plus four strips (#66811: −47% to −70% GPU time on an Intel GPU) | GX-5 interior split done upstream; GX-4 narrowed |
| Shadows | Raph Levien's approximation, not Evan Wallace's (−30% shadow GPU time) | GX-5 measured against Levien |
| List layers | LIST\_LAYERS on, visible-row repaint, demotion of busy layers | Lists stay in the P5-06 audit as a measurement; a fix ticket only if they still cost |
| Display link | CAMetalDisplayLink tried and replaced by CADisplayLink: drawables 3–5 frames ahead, frozen windows after display changes | Excluded from E3; R-LATEST-3 is the main risk to the 14.4 ms typing result |
| Overdraw culling | Windows culls everything under opaque boxes and images (no-GPU case: 5.7× overdraw, \~300 ms per present before) | P5-03 ports it to Metal; R6-1 shrinks |
| Layout | Layout nodes and measured text kept between frames | R2 more likely deferred; Slint idea likely solved |
| Telemetry and benches | Input-latency histograms, frame telemetry, instruction-count bench harness | P1M-02, P1M-03 and the R1 HUD reuse them |
| Accessibility | AccessKit built in; visible-only clicks; LiveRegion; many disabled, focus and naming fixes | R5 re-scoped to audit and gaps; many RustUI patches likely solved upstream |
| Dates | Kit calendar and Fast scheduler moved to jiff | R-LATEST-6a retains public chrono dates and uses jiff internally |
| gpui-pre | Kit 0.12 lets GPUI Fast builds skip upstream GPUI | Zed-engine crates leave every supported graph before R-LATEST-V (macOS in R-LATEST-0, others in R-LATEST-7) |

Ledger hotspots, where RustUI's own changes meet upstream rewrites: frame scheduling (G5 patches vs CADisplayLink), the editor (fold caches, Enter cheap-first and visible-row reuse vs Kit's soft wrap, display-map versions and parse budgets), the calendar, right-to-left (Kit's global direction), and accessibility semantics. Note: the renderer redesign is tagged 0.1.18 and shipped with 0.1.19.

## Phase details

Each phase lists its tickets in run order, each ≤ 2 hours, with the gate that closes the phase. Tickets marked (owner) stop for an owner decision before merging.

Until MVP, add one line per new GPUI Fast or Kit release beyond 0.1.20 or 0.12.0 to [UPSTREAM-WATCH.md](UPSTREAM-WATCH.md), with its version, date and summary. Porting starts after MVP.

### Phase 0 — Repos and upstream data (done)

| Ticket | What it delivered |
| --- | --- |
| R-PRE-0 | Public rustui2 with rustui history to v0.6.0, tag r-base-v0.6.0, LFS objects, secret scan, license notices kept. |
| R-PRE-1 | Pristine vendor/gpui-fast and vendor/gpui-kit branches; 411-commit categorized inventory (146 Fast, 265 Kit). |
| R-PRE-2 | 37 vendor-crates branches (crates.io content), verified crate map (51 rows, 0 unexplained files), nearest-package overlap, two-merge ancestry dry run (3 and 5 conflicts vs 10 without ancestry). |

### Phase 1M — Baselines on v0.6.0 (measurement only, runs alongside Phase 1)

Complete the six Phase 1M measurements in two tickets before R-LATEST-V, only when the Mac is free. Group P1M-01 through P1M-03 in the first ticket and P1M-04 through P1M-06 in the second.

These give every later gate a v0.6.0 number. They change no GPUI code on main, so the patch-only rule is respected.

1. **P1M-01 GX-0 external baseline** (addons 5.12, Part 8 ranked row 1). GPU ms p50/p95 (Instruments Metal System Trace), GPU power (powermetrics gpu\_power) and memory traffic per scene: typing, hover, drag, scroll, log, idle, caret blink, spinner, streaming table; fullscreen and windowed; display size and scale recorded. Output: docs/perf/GX-0-gpu-baseline.md.
2. **P1M-02 Count-based benches** (xgpui idea 4): reuse upstream's bench harness (instructions per frame, gpui-bench-compare) and add heap allocations and context switches per scene, as the first filter before five pairs.
3. **P1M-03 T0 baselines:** main-lag meter (exists since G5-L5) and input delay (event timestamp → handler start) for typing, hover, drag, scroll, resize; slow-frame counts; reads GPUI Fast's own input-latency histograms and frame telemetry (profiler) instead of new tooling.
4. **P1M-04 E1 typing profile** with samply (release, line tables): ≥ 80% of CPU in named functions, top 10 written, read with the Part 3 E1 table.
5. **P1M-05 E2 kernel profile** of drag and hover (System Trace): ≥ 70% of system time explained, one fix idea per cause.
6. **P1M-06 Binary size and clean build time** of v0.6.0, the baseline for E5 and for optional Kit components.

### Phase 1 — R-LATEST migration (owner decision: latest-first)

1. **R-LATEST-PLAN:** roadmap rewrite, dependency resolution against RustUI's real lockfile, patch-replay and vendoring inventory, AGENTS.md branch rules.
2. **R-LATEST-LEDGER** records each active RustUI change with its test ID. Shared tests assert each covered item.

   - **LEDGER-1** (done, PR #5): dependency audit, approved patches and changed files.
   - **LEDGER-2a**: Fast macro decision, reproducible public API snapshots, re-export uses and consumer cases.
   - **LEDGER-2b**: inventory group iii in R-LATEST-1. Inventory group iv in the batch that touches each wrapper file. Assign the component audit A–D and U-4…U-n family count to R-UNIFY U-0.
   - **LEDGER-3**: each R-LATEST batch adds its tests and records their passing v0.6.0 baseline before porting. R-LATEST-V adds the consumer test crate and runs the release pipeline’s existing fresh external-consumer check.

   Begin the pristine foundation after LEDGER-2a. Outstanding LEDGER-2b/3 work belongs in the migration PRs before the relevant areas can pass acceptance. A foundation checkpoint may contain verified imports and manifest wiring before compatibility work makes the workspace build. [Checkpoint details](latest/FOUNDATION.md).

3. **R-LATEST-0/1 Foundation + Build** on branch r-latest-foundation: per package, a pristine import commit with the latest vendor-crates commit as second parent, then a manifest-only commit; re-vendor unmodified packages; patch replay disabled for migrated packages; minimum changes to build; known-failure list. Acceptance includes every "GPUI Fast only, on every platform" check below and an unchanged public API snapshot (any difference needs owner approval). In the manifest-only commit, Base and Component switch `gpui_macros` to `gpui-fast-macros =0.1.20` and keep the inspector feature mapping. Build both with inspector enabled and in debug mode, and test a reflected StyledExt method through the inspector reflection API (L-0178).
4. **R-LATEST-2 Rendering + Stage G.** Upstream renderer redesign (tagged 0.1.18, released in 0.1.19: clipping, batching, depth-buffer overdraw cut with rounded-box splitting, Levien shadows, faster primitive sort, list layers on, scene reuse) judged against Stage G damage and scroll shift with GX-0 metrics; keep the winner per area. Separate the whole-renderer result per scene from isolated per-area comparisons. An upstream equivalent needs its own qualified comparison plus behavior and visual parity. See the [native evidence and outstanding comparisons](latest/RENDERING.md).
5. **R-LATEST-3 Frame scheduling.** Upstream CADisplayLink (0.1.20, which replaced CAMetalDisplayLink after it scheduled drawables 3–5 frames ahead) vs RustUI's G5 patches (view display link, native scheduler, late drawable, immediate present) and display sync; the highest risk to the 14.4 ms result; CVDisplayLink fallback below macOS 14 kept; typing-to-screen target 14.4 ms median. All [six release-source cases](latest/KNOWN-FAILURES.md#mandatory-r-latest-3-release-source-acceptance) require equivalent live Fast 0.1.20 tests and the tagged controls.

R-LATEST-2 rendering and R-LATEST-3 frame scheduling are implementation-complete. Their performance gates remain open. Run the deterministic Lab work budgets, warm headless bench and `scripts/check.sh --perf` on every porting ticket. Use the original v0.6.0 baseline for the headless comparison, with A/A first and five matched pairs, including typing. Reserve live GPU, energy and latency measurements for the quiet-Mac baseline tickets and R-LATEST-V, on a freshly restarted Mac on mains power with no other sessions or agents. Keep display qualification, A/A, five matched pairs, the 14.4 ms typing median and the ±3% thresholds. A performance ledger item stays open until its isolated comparison passes. [Measurement evidence](latest/RENDERING.md#r-latest-3-combined-measurement)

6. **R-LATEST-4 Editor and text.** [Port and deterministic tests](latest/LEDGER.md#r-latest-4-editor-and-text). Exact typing and log budgets remain open. Include the plain CoreText Hebrew edge hit (L-0102), borrow-text (1.99 MB/key), Enter cheap-first (0.22 ms CPU), L9 scoped re-scan (−37% CPU), P-series; Kit's rewritten soft wrap, display-map versions, fold changes, injection parse budgets and Markdown layout reuse (0.11/0.12), which collide with RustUI's fold caches, Enter cheap-first and visible-row reuse, measured on typing and log scenes; upstream font-fallback and truncated-text fixes.
7. **R-LATEST-5 Accessibility, input, IME.** Restore RustUI’s list and tree semantics, disabled states and window-owned Tab traversal. Adopt Kit’s first eligible dialog child while retaining focus trapping, text delivery and restoration. Arabic and Japanese preedit and UTF-16 caret geometry are covered by an editor fixture. Complete the native input-source and candidate-panel check before acceptance. See the [accessibility and IME ledger](latest/LEDGER.md#r-latest-5-accessibility-input-and-ime).
8. **R-LATEST-6 Widgets, theme, RTL, visuals.** Reuse the shared root during idle and restore color-picker keyboard and hex editing. Round 2 retains fold endpoint rows and reduces copies during Fast scene batching. The Metal typing oracle matched text and caret state in both typing modes. The pixels differ from v0.6.0, so both exact typing gates (L-0202) and owner visual review remain open. Warm typing was neutral in round 2. The focused follow-up profiles [foreground shaping and scroll/log replay](latest/LEDGER.md#focused-foreground-and-renderer-profiles). Warm Total remains neutral and Immediate is inconclusive. The paired comparisons and P3b ceilings still gate acceptance. See the [native checks](latest/LEDGER.md#r-latest-6-widgets-theme-rtl-and-root). Select, slider, tree, menus, dialogs, popups; RustUI's RTL patches adapted to Kit 0.10's global layout direction. Calendar and date picker form their own batch, R-LATEST-6a: Kit moved them to jiff and added keyboard day selection, colliding with 6 RustUI patches (date limits, keyboard, RTL, French/Arabic, localization), and the owner requires RustUI to keep chrono at its public boundary. The picker keeps Kit’s calendar grid and uses checked chrono navigation outside jiff’s range. Both chrono extrema and all four jiff-boundary transitions have test-window coverage. The [ordinary and extended calendar timing regressions](latest/KNOWN-FAILURES.md#calendar-timing-blockers-for-r-latest-v) block R-LATEST-V. Also upstream RTL (Kit 0.10), grapheme cursor, popup positioning, menu deadlock and hover fixes. The owner must approve screen-oracle differences.
9. **R-LATEST-7 Platform builds.** Linux uses Wayland by default and keeps X11 optional. The hosted Linux and Windows workspace suites and automated Fast controls pass. The interactive Windows redraw and first-paint checks remain pending. Retired Zed-engine folders are archived, and the locked platform graphs use only GPUI Fast, including the deferred wasm32 graph. [Platform verification](latest/KNOWN-FAILURES.md#r-latest-7-native-platforms)
10. **R-PERF-1 Headless regressions.** Resolve [all PR #9 performance blockers](latest/KNOWN-FAILURES.md#r-perf-1-blockers-for-r-latest-v) before R-LATEST-V. Kit reveals two source rows and three gutter labels one frame earlier on middle Enter. Preserve the first painted caret revision and measure shaping and drawing separately from the parser. Log append has its own work and pixel controls. Prove all open rows with the original P3b ceilings, A/A and five alternating pairs. The owner’s foundation merge exception for PR #9 leaves these gates active. R-PERF-1c found the shipping rounded split faster on the GPU for the first painted typing frame. Both unsplit quads and the cached Metal interior remain opt-in diagnostics. Any default change requires qualified CPU, GPU and energy evidence with pixel and damage parity. Energy per operation remains pending. R-PERF-1d traced the earlier caret reveal to source rows and gutter labels and removed an unused tab-stop shape from each tab-free edit. Its matched timing gate and L-0202 visual decision are tracked in the [editor first-paint ledger](latest/LEDGER.md#r-perf-1d-editor-first-paint). [Rounded-quad measurements and startup pixels](latest/LEDGER.md#r-perf-1c-rounded-quad-split) R-PERF-1e reduced row lookup allocations and gutter probe work. Middle Enter Immediate still measured 0.8715 ms/key against the 0.831 target in five qualified pairs. The original typing-work, middle Enter, block-close, string-close and log gates still apply. [Source-row and gutter results](latest/editor-1e/MEASUREMENTS.md)
11. **R-PERF-2 Calendar navigation.** Investigate the measured ordinary (+47% CPU) and extended-year (+52% CPU) regressions against v0.6.0, starting with layout and prepaint. Preserve the public chrono range. Both workloads must qualify A/A and clear the original paired performance gate before R-LATEST-V. [Original calendar timing](latest/LEDGER.md#r-latest-6a-calendar-timing) · [R-PERF-2 paired results](latest/calendar-perf/MEASUREMENTS.md#reusing-immutable-day-identities)
12. **R-PERF-1f Middle Enter editor redesign.** Keep the earlier caret reveal on middle Enter. For the two cold visible source rows, measure native attribute and setup costs, reuse shaped text only on an exact match, and bound cache retention. Test invalidation when the font-registration epoch changes. Verify that first-paint work does not move to a later frame. R-PERF-3 tests log append independently of the editor. The five-pair NEUTRAL-OR-BETTER rule applies separately to each row. Both final calendar rows meet it on the original inputs. Require an independent comparison on common calendar navigation keys. Retain all 14 absolute ceilings, all open relative rows and the text-plus-caret presentation gate before merging into main. [Calendar acceptance](latest/calendar-perf/MEASUREMENTS.md#r-perf-1f-acceptance-of-the-existing-calendar-pairs) The two native input changes preserve the compared pixels. The independent equal-action calendar comparisons earned GAIN. [Measured editor gates](latest/editor-1f/MEASUREMENTS.md#final-editor-gates)
13. **R-TOOLS-1 Workflow acceleration.** Use the content-keyed work-budget fixture and verified frozen references for local iteration. Keep the original Cargo acceptance gates. [Commands and cache inputs](latest/LEDGER.md#r-tools-1-workflow-acceleration)
14. **R-PERF-3 Log append.** PR #15’s product source met the paired log timing, both original log ceilings and the 141-frame Metal redraw requirement. Keep the outstanding absolute and relative timing, GPU/energy and presented text-plus-caret gates before R-LATEST-V. The remaining WAL milestones have separate follow-up tickets. [Measurements](latest/log-perf/MEASUREMENTS.md)
15. **R-TOOLS-2 Build acceleration.** Compare cold, warm and edited native build loops from one source snapshot. Keep the pinned compiler and original Cargo acceptance and scoring paths. [WAL build-loop ledger](latest/LEDGER.md#r-tools-2-build-acceleration)
16. **R-TOOLS-3 Verification tooling.** Cover the CI register, measurement locks, PNG evidence, cache canonicalization, zero-selected-test guard and historic-check equivalence. [Workflow and historical coverage audit](latest/LEDGER.md#r-tools-3-verification-tooling).
17. **R-TOOLS-4 Remaining workflow trials.** Verify the isolated build inputs, compare applicable build tools on the five Lab tests, and hand off the coverage proposal and reuse measurements. [Results and open decisions](latest/LEDGER.md#r-tools-4-native-workflow-handoff).
18. **R-TOOLS-5 Historical CI coverage.** Audit the exact tagged assertions, exercise live owned tests with the pinned compiler, and retain the historical selectors and cost evidence. The job boundary awaits owner approval. [Coverage and proposed split](latest/R-TOOLS-5-CI-COVERAGE.md)
19. **R-LATEST-V Final validation** (owner): full functional, visual, platform and performance parity vs v0.6.0; empty known-failure list; zero unverified ledger items; AGENTS.md switch retires the patch-only rule on main; no Zed-engine crate in the macOS, Linux, Windows or wasm32 dependency graph. After main CI succeeds and the owner approves the validated migration, r-latest merges into main. Match each input ID to the first presented drawable containing both the expected text revision and caret revision using the existing G5 `addPresentedHandler` callback and the drawable’s `presentedTime`. Measure typing, middle Enter, block close, string close and caret-only navigation. Report p50, p95 and counts of dropped and unmatched events. Qualify A/A and run five matched pairs against v0.6.0. Retain the 14.4 ms typing median and all CPU, GPU and energy parity gates. [Presentation hook](../../crates/rustui-gpui-fast-apple/src/fast/present_order.rs#L90-L125)

Gate: rustui2 main runs the latest upstream with every v0.6.0 behaviour and gain, NEUTRAL or GAIN on every scene. The owner chose the Kit minimum-relative slider step (L-0046) and a private chrono ↔ jiff boundary (L-0191). A binding containing an extreme chrono year keeps its value. The native workspace builds. The extreme-year keyboard regressions pass. The remaining [known failures](latest/KNOWN-FAILURES.md) still block final validation. “Public API snapshot unchanged” means `scripts/public-api-snapshot.sh --gate` exits 0. Every migration PR also attaches `--report` output and explains each Fast and Kit difference with a ledger item or owner decision. No check is removed. If a migration check becomes obsolete, replace it with an equivalent test in the same PR and show both checks.

**Pinned validation at `1b1f86d2` (14 Dec 2026).** On macOS arm64, `public-api-snapshot.sh --gate` passed with an empty diff. `--report` completed and recorded internal Fast and Kit API differences. The default-feature consumer passed the pinned release compile check. The fresh external build initially failed because Headstart selected the historical Kit 0.9 catalog for the live 0.12.0 source. It passed after the launcher selected the verifier from the active Cargo graph. The PR #39 correction sends verifier output to stderr and verifies the pinned Git imports locally for offline builds. The fresh build passed with empty archive caches and network access denied, and every line of Cargo JSON stdout parsed. The comprehensive LEDGER-3 consumer fixture is still missing. See the [API and consumer receipt](latest/LEDGER.md#r-latest-v-api-and-consumer-receipt) for commands, per-case scope and raw logs in `target/api-consumer-check/`. See the [PR #40 owner decisions](#pr-40-owner-decisions) and [migration note](latest/public-api/PR40-MIGRATION.md).

**Base dependency work parked (Adil, option B, 14 Dec 2026).** The 35 historical Base cases stay **OPEN** and unverified under R-LATEST-V. No waiver, R-UNIFY transfer or retry was approved. Preserve the [parked evidence](latest/KNOWN-FAILURES.md#base-dependency-work-parked) in `target/base-35-final/`.

**R-LATEST-V OPEN.** Performance is parked. The 35 historical Base cases remain open and unrun (0 run). [LEDGER-3](latest/public-api/CONSUMER-CASES.md#runtime-set-summary) has 48 inventory entries covered locally across 39 distinct behaviors, with 88 unverified cases, excluding the PATH-003 control. Visual and input sign-offs remain open. [Deferred-item rulings](#r-latest-v-deferred-gate-readings) · [PR #39 foundation receipt](latest/LEDGER.md#pr-39-foundation-receipt)

### GPUI Fast only, on every platform (owner requirement, 3 Dec 2026)

GPUI Fast is RustUI2's only UI engine on every platform, and the migration must not bring the Zed engine (gpui-pre) back anywhere. gpui-kit-assets 0.12.0 declares `default = ["gpui-pre"]`, and its `gpui-fast` feature does not turn that default off, so RustUI's current `features = ["gpui-fast"]` line alone would pull gpui-pre in.

1. **Audit (R-LATEST-LEDGER):** every direct and transitive GPUI Kit dependency and its enabled Cargo features, gpui-kit-assets included, on v0.6.0 and on the planned latest graph.
2. **Configure (R-LATEST-0):** gpui-kit-assets with `default-features = false` and `features = ["gpui-fast"]`, plus any other feature the audit shows RustUI needs. Each other Kit dependency gets the same treatment only where its own audit justifies it.
3. **Verify:** `cargo tree --target aarch64-apple-darwin -e normal,features -i <gpui-pre package>` for every workspace default member and app shows no path; from R-LATEST-7 the same check covers the Linux, Windows and wasm32 graphs. Any remaining path is either removed or explained with code evidence before an owner decision.
4. **Other targets:** GPUI Fast is the only UI engine on every platform (owner decision, 3 Dec 2026). Zed-engine crates (gpui-pre and its engine crates) are never an alternative or fallback: on Linux, Windows and the wasm32 build graph they are replaced by GPUI Fast's own platform crates in R-LATEST-7, and their old source folders are archived, not deleted. GPUI Fast's own gpui-pre-\* helper crates (collections, sum-tree, util and others) are part of GPUI Fast and stay. Web execution stays deferred until MVP.
5. **No lost function:** icons, images, widgets, accessibility and every existing behaviour still work: full check.sh, Playground stories rendered, side-by-side screenshots of icons and images (light and dark), accessibility tests. A dependency is never removed by disabling a function RustUI uses.
6. **Record and guard:** the dependency graph before and after, package counts and test results go into the ledger. A check in scripts/check.sh fails if a Zed-engine crate appears in the macOS graph, and from R-LATEST-7 also in the Linux, Windows or wasm32 graph. R-LATEST-V repeats checks 3 to 6 and fails if any Zed-engine crate remains in any of those graphs.

### Phase 1U — R-UNIFY: one framework (owner-approved 3 Dec 2026)

R-UNIFY starts only after R-LATEST-V passes and finishes before R-DOC. It changes structure, not behaviour: every R-UNIFY PR must keep the v0.6.0 public API snapshot unchanged (except the U-2 boundary change, which needs explicit owner approval) and pass the same visual, behaviour and performance gates as Phase 1.

**Architecture rules (the six approved decisions):**

1. One public API: `rustui`. Apps never import the engine or the toolkit directly.
2. Two internal layers that rustui2 owns: the GPUI Fast engine and the toolkit taken from GPUI Kit. Kit stays in its own internal crates; it is not merged into `rustui`.
3. U-2 removes `pub use gpui;` and `pub use gpui_component;` from `rustui`. Anything an app still needs is re-exported by name, one item at a time.
4. The Zed-engine folders are archived (moved to `archive/`, kept in git history), never deleted.
5. Order: R-LATEST-V → R-UNIFY → R-DOC.
6. Kit-only widgets (category D) stay internal until the owner approves each one for the public API.

**Component categories** (assigned per component in R-UNIFY U-0):

- **A — thin wrapper:** RustUI only forwards to a Kit widget. Keep the RustUI name, forward to the internal toolkit.
- **B — RustUI behaviour on top:** Kit widget plus RustUI logic. Keep one copy of the state, in RustUI.
- **C — RustUI's own:** no Kit widget. Stays as it is; only imports change.
- **D — Kit-only:** Kit has it, RustUI does not expose it. Internal until approved (rule 6).

**Tickets:**

- **U-0** — complete the component audit and count the U-4…U-n families. Confirm the public API snapshot from LEDGER-2a still matches main; no code change.
- **U-1** — runtime ownership: one init path and one Root, owned by `rustui`; Kit init runs inside it.
- **U-2** — public boundary: remove the whole-crate re-exports, add named re-exports; snapshot diff shown to the owner, merge only after explicit approval.
- **U-3** — one theme system: retire the two-system bridge (`adapters/themes.rs`), keep the theme watcher working.
- **U-4 … U-n** — one PR per component family (categories A and B), each with its tests from the ledger. The exact count comes from LEDGER-2.
- **U-Z** — closing check: re-run the GPUI Fast-only check on the macOS, Linux, Windows and wasm32 graphs (GPUI Fast's helper crates are allowed) and confirm the Zed-engine folders archived in R-LATEST-7 are still unused.

**Gate for every R-UNIFY PR:** GPUI Fast is the only engine in every platform graph; the public API snapshot is unchanged (or owner-approved for U-2); every ledger test passes; no performance REGRESSION under MEASUREMENT\_RULES.

[Native RustUI Calendar layout](#r-unify-native-calendar-layout) · [Native RustUI Date Picker popup alignment](#r-unify-native-date-picker-popup-alignment) · [Native RustUI Select direction propagation](#r-unify-native-select-direction-propagation)

### Phase 3 — Editor redesign (R-DOC first; R-DOC may run before or alongside R1, owner picks)

(addons 7.3)

1. **R-DOC:** one rope model with versioned read-only snapshots shared by editor, owner binding and syntax worker; edit transactions as deltas; full string only on explicit request; revision checks replace equality; covers external changes, undo/redo, IME, Unicode, selection, read-only, observers; replaces Kit InputState::value() materialization and the binding macro's clones. Gate: zero whole-document copies per ordinary key; allocation bytes per key scale with the edit.
2. **R-SYNTAX:** revision-coalesced background parsing, persistent parse scratch, delimiter-edit strategy from the P4-3 matrix, shared tree access between highlighter and input, no stale colouring. Gate: ordinary edits and delimiter edits measured separately.
3. **R-RENDER:** buffer reuse across frames for prepaint, scene primitives, sprite gathering and sorting, highlight style arrays, with retained-memory limits. Gate: warm bench plus native smoothness checks.

All three are measured with Immediate and Total CPU per key, identical edit sequences, on the warm headless bench.

### Phase 4 — Features R1 → R6 (fixed order; R1 first because it verifies R2–R6)

**R-SPECS (docs):** (addons Part 1 §3, 7.5) write docs/stage-r/R1…R6 spec files with the nine required sections (Goal; Why it matters; Code findings with file paths or NOT FOUND; Design; Cost rules; Tickets; Measurements; Owner checks; Out of scope), against the migrated code. Code findings use Zed's existing AccessKit, frame-time overlay, hang detector and hot reload as reference specs (xgpui idea 7) and check whether GPUI Fast already has them.

**R1 Debug overlay** (cargo feature debug-overlay, compiled out of release; one branch per frame when compiled in but off; toggle Cmd+Shift+D or a documented free shortcut). First version = flashing, HUD and redraw reasons (Part 7.5).

| Ticket | Scope | Done when |
| --- | --- | --- |
| R1-1 | Overlay layer, toggle, feature, HUD: frame time, FPS, render / layout / prepaint / paint / GPU submit split, red bar over one refresh interval at the real display rate, 120-frame graph | Feature-off build NEUTRAL vs current |
| R1-2 | Repaint flashing from the damage Stage G actually submitted; full-window redraws in a second colour; \~150 ms | Owner confirms flashing during drag, scroll, typing |
| R1-3 | Redraw reasons (notify() sources with #\[track\_caller\], counts, sorted) + counters (draw calls, quads, text runs, atlas uploads, damage rect count and area) | Screenshot in PR |
| R1-4 | Layout boxes (reuse the GPUI inspector if present) + hover inspector (type, ID, theme tokens, accessibility node; n/a until R5) | Owner visual approval |
| GX-1 | Overdraw heatmap mode + GPU ms in the HUD | Feature off NEUTRAL; heatmap screenshot |
| P4-01 | Lab registry (labs.toml, CI check; every UI ticket names its lab view), from xgpui idea 5 | Every Playground story registered |

Rule written into the spec: never measure with the overlay on. After the threading split (T4), the toggle only sends a command from the main thread to the app thread.

**R2 Reactive properties**

| Ticket | Scope | Done when |
| --- | --- | --- |
| R2-0 (gate) | Share of frame time in render() + layout for scroll, drag, typing, log append (run on the latest base, after upstream scene reuse and layout skipping) | If < 20% in all four: R2 marked DEFERRED, owner decides. Also decides the Slint-style precomputed static layout idea |
| R2-1 | Signal\<T> in a slotmap with version counter; dirty kinds PaintOnly / Layout; reused dirty Vec; unit tests | No per-frame allocation |
| R2-2 | Bind text, colour, opacity; PaintOnly bounds feed Stage G damage directly | Five pairs on the 4 scenes; R1 flashing shows only the bound element |
| R2-3 | Layout-dirty path, subtree relayout only | Five pairs on the 4 scenes |
| R2-4 | Convert one real hot spot (status counter or log line count) | Five pairs; R1 screenshot |

**R3 Binding\<T>** (setter writes and calls notify() once; targets a Signal when R2 is active; closures stored once)

| Ticket | Scope | Done when |
| --- | --- | --- |
| R3-1 | Binding\<T> core + checkbox + switch, before/after examples for checkbox and slider in the spec | Owner approves the API before R3-2 |
| R3-2 | Slider, text input, select/dropdown | Tests pass |
| R3-3 | Convert 3 example call sites | Five pairs NEUTRAL |

**R4 Theme hot reload** (theme data only; same struct in both modes; applies to macos27.json; Stage B must use the same loading path)

| Ticket | Scope | Done when |
| --- | --- | --- |
| R4-1 | build.rs codegen of theme constants for release; equality test (constants == parsed file) in check.sh | Startup five pairs NEUTRAL or GAIN |
| R4-2 | Dev feature hot-reload: notify watcher, 100 ms debounce, off-main parse (task pool once T7 exists), swap next frame, one full repaint; invalid file keeps old theme and logs line/column (shown in R1 HUD) | Owner sees a radius/colour change in < 1 s |
| E12 | Dev-only live preview (spec tier H1) on preview/composition.rs, no Cargo run | Edit to presented frame < 100 ms, state kept |

**R5 AccessKit** (accesskit + accesskit\_macos; Windows and Linux adapters wired behind cfg; lazy activation; stable NodeId from element id; incremental TreeUpdate; Click, Focus, SetValue, Increment/Decrement; focus reported)

| Ticket | Scope | Done when |
| --- | --- | --- |
| R5-1 | Audit the AccessKit integration GPUI Fast and Kit already ship (RustUI already calls gpui::accesskit): lazy activation, incremental updates, gaps such as ScrollIntoView; adopt Kit's LiveRegion for status announcements | VoiceOver-off five pairs NEUTRAL |
| R5-2 | Button, text field, checkbox, list item, label | Owner hears "Run, button"; Accessibility Inspector tree correct |
| R5-3 | rustui-tools a11y-dump: indented text + JSON, stable order, diffable | Two dumps diff cleanly |
| R5-4+ | All remaining Kit widgets, ≤ 4 per ticket, list written in the spec; reuse Kit 0.12 accessibility work | VoiceOver-on cost recorded; any REGRESSION needs owner approval |
| E13 | Remote inspection of the AccessKit tree over a local socket (dev only): an agent reads the tree and clicks by name | Same result as the GPUI test window |

**R6 Software fallback** (use the OS driver, never a custom CPU renderer)

| Ticket | Scope | Done when |
| --- | --- | --- |
| R6-0 | Code findings: real backends per platform with paths (Windows D3D11 + DirectWrite expected; Linux wgpu expected); vello\_cpu listed as an alternative to evaluate | Findings written |
| R6-1 | Windows WARP when hardware device creation fails or only the Basic Render Driver exists; one warning; is\_software\_rendering() | App usable in a Windows VM without GPU passthrough |
| R6-2 | Linux lavapipe/llvmpipe (VK\_PHYSICAL\_DEVICE\_TYPE\_CPU) or wgpu force\_fallback\_adapter, per findings; wgpu's GLES 3.0 path (no compute or storage buffers needed) on llvmpipe as a second route | App usable in a Linux VM on lavapipe |
| R6-3 | Effect lowering when software: no MSAA, blur, large shadows (9-slice or none), cap 60 Hz (30 Hz animations), opaque pipeline split; blur pyramid and SDF text check the flag too | Software-path frame time recorded; macOS five pairs NEUTRAL |

No VM available → stop and report; never mark R6 done without the VM test. Device-loss recovery with fake-loss env vars (xgpui 8a) is added to R6-1/R6-2.

Gate for Phase 4: every R ticket passed its paired checks; the owner approved overlay visuals, the R3 API and R5 screen-reader output.

### Phase 5 — Measured quick wins (may interleave with Phase 4 when the Mac is free for measuring)

| Ticket | Scope | Done when |
| --- | --- | --- |
| GX-0b | In-app GPU timing: GPUStartTime / GPUEndTime per command buffer, counter samples per pass, logged next to CPU frame time, shown in the R1 HUD | Blocks every later GX ticket |
| T8 | Watchdog: any main-thread stall > 100 ms logged with a stack | A forced 200 ms stall is logged |
| E3 | Frame pacing: RustUI's G5 path vs upstream CADisplayLink, rate pinned to 120/120/120 during drag and scroll, idle pause, late latching from CADisplayLink's targetTimestamp. CAMetalDisplayLink is excluded: upstream found drawables scheduled 3–5 frames ahead and a frozen-window bug after display changes; presentedTime p50/p95 and share at 8.3 ms; macOS 13 fallback kept | Hover and drag ≥ 115 fps p50, no CPU REGRESSION; owner picks the default |
| P5-01 | Let ProMotion lower the display rate when only small animations run (upstream already caps each animation's renders with with\_max\_fps and re-renders spinners only when their glyph changes): preferredFrameRateRange ≤ 30 Hz for caret, spinner, progress; pinned rate during drag and scroll; caret timer stops when hidden or unfocused | Energy GAIN, no visible loss |
| P5-02 | macOS Low Power Mode (isLowPowerModeEnabled) lowers frame rate and effects | Energy GAIN in Low Power Mode |
| GX-8 | Private, losslessly compressed text and image atlases; dirty-region uploads through a staging blit | Memory bytes NEUTRAL or GAIN |
| P5-03 | Port GPUI Fast's Windows occlusion culling (#149: skips everything hidden under opaque boxes and fully opaque images) to Metal; then merge same-colour neighbours and turn masks into clips | GPU ms GAIN, identical screenshots |
| GX-6 | Instance-struct diet: print size\_of per primitive, shrink the largest (unorm8x4 colours, smaller bounds) | Upload bytes down; CPU GAIN or NEUTRAL |
| GX-7 | Load/store and memoryless audit of every pass and target | Table of every pass; fixes only where bytes drop |
| GX-9 | Drawable count 2 vs 3 plus late drawable acquire, under the G5 profile | Data for the owner; 3 stays default unless data says otherwise |
| GX-10 + E4 | Pipeline precreation (alloc thread later), MTLBinaryArchive, precompiled .metallib vs runtime\_shaders | Cold start ≥ 20 ms faster, no first-use stall; else dropped |
| E5 | Release profile lto = "fat" (today "thin", codegen-units = 1) plus a fast dev profile (incremental, LTO off) for widget-edit rebuilds | GAIN in ≥ 2 scenes, no REGRESSION; rebuild time recorded |
| E10 | Hash audit of hot maps flagged by E1; FxHash for small integer keys | GAIN or reverted |
| P5-04 | Memory budgets on RustUI-owned caches + process memory watchdog for long Chorus sessions | Caps enforced in a test |
| P5-05 | Layer tax: timing markers around RustUI build, Kit render, GPUI layout / prepaint / paint, plus allocations per frame (feeds R2-0) | Table per scene |
| P5-06 | (addons Part 8 "When GPUI Fast's savings switch off") Savings-off audit: measure each case where GPUI Fast drops retention or scroll tiles (drag, refresh/resize/focus, non-opaque scroll content, focused input or popovers in scrolled content, nested layers, fast scrollbar drag, jump to item, lists (layers are on upstream: measure only), paths over tiles, content changing every frame) | Ranked list with costs; feeds Phase 7 |
| P5-07 | Optional Kit components behind cargo features | Binary size and build time vs P1M-06 |

Also in Phase 5: **P5-08** compressed formats (ASTC/BC7) for static icons and a one-time downscale or mipmaps for images drawn smaller than their size; done when memory bytes are NEUTRAL or GAIN with identical screenshots.

### Phase 6 — Stage B: native widget and theme engine, macOS 27 look (after R; before G2-8d)

1. **GX-4** Widen the existing opaque pass (0.1.18 already draws solid quads front to back into a memoryless Depth32Float buffer and splits rounded and bordered boxes into an opaque middle plus four strips): fully opaque borders, images without alpha on the opaque path, depth for every draw, opaque draws sorted by pipeline and texture; a switch to turn depth off for A/B (Skia fAvoidDepth). Gate: GAIN or NEUTRAL, identical screenshots.
2. **GX-5** Shadow interior skip (ring) and 9-slice cached shadows, measured against upstream's Levien shadow approximation (already −30% shadow GPU time); the rounded-rect interior split is already upstream. Gate: GAIN on hover/scroll; owner visual approval.
3. **B-01 Theme engine** on the R4 loading path (dev reload, compile-time release), macOS 27 tokens, native widget engine; side-by-side screenshots light and dark.
4. **B-02 System glass** (addons Part 8 "Explained further: Native Liquid Glass"): NSGlassEffectView (macOS 26+) under transparent chrome regions only, NSVisualEffectView fallback, following the rio-window pattern (GPUI's CAMetalLayer marked non-opaque inside the glass view; fallback when the class is missing); content areas stay opaque so direct-to-display is kept. Limits: the system view exposes only a corner radius, a tint colour and two styles, so the macOS 27 look cannot be tuned beyond them; no glass in fullscreen, where Direct mode is used.
5. **B-03 Light/dark signal** from robius-theme behind an optional adapter, callbacks forwarded to the UI thread.
6. **B-04 Visual states** (normal, hover, pressed, disabled…) with defined transitions on GPUI springs, respecting Kit 0.10 reduced motion.
7. **B-05 Fidelity re-certification** against AppKit after renderer and text changes.

Gate: owner visual approval for every component, NEUTRAL or GAIN on every scene. B may come before R only if Chorus needs the macOS 27 look first (owner).

### Phase 7 — Damage and deep renderer work (after Stage B)

| Ticket | Scope | Done when |
| --- | --- | --- |
| G2-8d-0 | (addons 6.3 items 1–2) Spec: a command identity on every scene primitive that survives view reuse, plus a revision when it changes (xgpui idea 1); input for early damage, R2 PaintOnly and GX-3 | Spec merged |
| G2-8d | Early damage built on that identity | Five pairs GAIN on typing/hover energy; pixel-identical output |
| P7-01 | Cached layer pixels for drag and animation layers (xgpui idea 2), only for surfaces measured as costly (Makepad cache\_bg rule) | GAIN on the measured surface |
| GX-2 | (addons 5.3d) Audit which partial-redraw strategy is in use (A persistent texture + copy, B load + scissor, C buffer age) with memory bytes per typing frame | Written finding |
| GX-3 | Buffer-age partial redraw (C), or Part 8's back buffer (A + B) if C is not possible; fullscreen stays Direct | Energy GAIN on typing/caret/idle; pixel-identical |
| P7-02 | (addons Part 8 "New techniques", row 1) Compositor tiles: GPUI Fast's 512 px scroll tiles become IOSurface-backed CALayers, so a pure scroll moves layers; windowed only | Scroll energy GAIN |
| P7-03 | Fix the costly savings-off cases ranked by P5-06 (for example retention during drag, layers for lists, tiles over non-opaque content, paths in tiles, live resize), one ticket each | Each its own five pairs |
| P7-04 | Specialized quad pipelines with Metal function constants; no discard in common shaders; no per-pixel divergent branches | GPU ms GAIN, identical screenshots |
| GX-12 | Half precision in fragment shaders | Energy GAIN; text fidelity bench passes |
| P7-05 | Fewer batch breaks: atlas pages in a texture array or argument buffer (bind once, index many); merge non-overlapping batches | Draw calls down; GAIN or NEUTRAL |
| P7-06 | GPU-kept shape data per retained view (upload only rebuilt views; GPU copy of reused ranges). Includes Makepad's immutable instance blocks. Starts only if GX-0b / E1 show upload cost | Upload bytes follow what changed |
| P7-07 | Mesh-shader text runs: upload glyph id + advance, build quads on the GPU | Upload bytes GAIN in text-heavy views |
| P7-08 | Rive-style single-pass path coverage for charts, sparklines and vector icons | Chart scene GAIN |
| P7-09 | Metal residency sets (macOS 15+) with fallback | NEUTRAL or GAIN |

### Phase 8 — Text, editor and input depth

1. **P8-01 Text fidelity bench:** 11–24 pt, three weights, light and dark, Latin, digits, Arabic; ink density, stroke width, image similarity per size; glyph creation µs; cold start on a 10,000-line file; frame times in a 13 → 20 pt zoom; atlas memory.
2. **P8-02 Hybrid CoreText + SDF** (addons Part 3 §4c): CoreText for certified small text; SDF/MSDF (sdfer crate, Makepad stem darkening and SDF math) for ≥ 20 pt, zoomed canvases, node graph, minimap; SDF while a size animates, CoreText when it stops (end-of-zoom CoreText burst on the task pool). The seven SDF fidelity fixes in order: baseline snap + quarter-pixel x; SF Pro optical size + tracking; size-dependent stem darkening (±2% ink); separate contrast for dark-on-light and light-on-dark; one-pixel edge ramp; real-size fields below 32 px/em; 2 × 2 sampling.
3. **P8-03 Editor ASCII monospace path:** layout from cached advances, other lines to CoreText, verified against CoreText on a corpus.
4. **E7** Shaping fast paths: skip BiDi for pure-LTR runs, LRU shaping cache, byte-capped layout cache; fast-path hit rate reported.
5. **E8** NEON UTF-8 → UTF-16 before CoreText line layout and a 16-byte ASCII scan (plain Rust first, then intrinsics with scalar fallback, property tests). **E9** asm! only if E8 won and asm beats the intrinsics with a scene GAIN. Rect maths with NEON only if the damage planner shows in profiles; image decode and resize through vImage; no AMX.
6. **GX-11** (addons 5.8, 5.8a) rustui-tools gpu-sweep: every compute kernel at every allowed group size (wgpu default max 256), winners in gpu-tuning.toml embedded at build time, default 64 (8 × 8), chosen size shown in the R1 HUD.
7. (addons 5.8b) **GX-13** CPU SDF creation baseline for 1/10/100/1,000 glyphs; **GX-14** batched GPU SDF/MSDF from outlines, one dispatch per frame, written straight into the atlas, curves in threadgroup memory, f32 maths / 8-bit storage, CPU edge colouring on the task pool; **GX-15** group-size sweep (8 × 4 to 16 × 16) + per-tile curve culling. Gate: GAIN on cold start or zoom, max difference ≤ 1/255.
8. **P8-04 Text from outlines for large and zooming text** (addons Part 8 "Explained further: What Slug is"): HarfBuzz 14 GPU text (Slug-based, Metal shaders) or GPUI Fast's own Slug path shader, also for big Arabic and CJK fonts. Slug licence: the inventor dedicated the patent to the public domain, effective 17 March 2026 (Hackaday, Mar 2026); the owner confirms once (decision 14).
9. **P8-05 RTL:** Parley (xgpui) compared with Kit 0.10 RTL using the fidelity bench's Arabic rows; CoreText kept for small certified text; Arabic and Japanese IME tested.
10. **E6 Scroll anchors** (Robrix) in List, KeyedList and Table, checked with upstream visible-row repaint: 0 px movement after prepending 200 rows, CPU NEUTRAL or better.

### Phase 9 — Platforms, native services, product tools

- **E11 Robius adapter** (optional rustui-platform-robius): file picker, open URL, share sheet, standard directories, theme signal; callbacks relayed to the GPUI thread; no new crate in the default build. Serves Stage D dialogs. Authentication and speech later, optional.
- **Stage D** (native dialogs and services) and **Stage H** (localization), as AGENTS.md defines them, on the migrated base.
- **Windows port:** flip-model swap chain (FLIP\_DISCARD), Present1 with dirty and scroll rects, frame-latency waitable object, DiscardView on unneeded targets, low-power GPU preference, fence-based freeing of GPU resources, device-loss recovery, WARP (R6-1).
- **Linux port:** wgpu present mode and frame latency, Wayland damage\_buffer or VK\_KHR\_incremental\_present (small hook if wgpu lacks it), power-profiles PowerMode, lavapipe (R6-2).
- **Tile-GPU ports** (Android, iOS, Windows on Arm): re-run GX-7. **Every port:** re-run GX-0 and GX-11, add winners to gpu-tuning.toml. Platform stages J–N follow AGENTS.md.
- **UI Studio:** 2D canvas camera and median-split BVH for hit-testing (xgpui idea 9); lab registry and Storybook view (Phase 4).
- **Chorus guidance:** keep agent logic outside the UI crate with thin widgets on top (Moly / aitk split); Chorus agents drive the app through the AccessKit tree (R5, E13).

Also in Phase 9: **P9-UP** exposes new upstream Kit features through RustUI's public API (spell-checking, reduced motion, editor gutter and line backgrounds, fold-all, selectable text, completion menus, DataTable and chart improvements, native views composited into the scene, LiveRegion, synthesized italic, Popover boundary, RadioGroup roving focus, Shift+F10 menus), one ticket per feature, each with screenshots and owner approval.

### Phase 10 — MVP and rename

1. **MVP gate:** Chorus runs on rustui2; all tests and components pass; no REGRESSION in any scene vs v0.6.0; T0 done, and T1–T3 either done or closed by T0 evidence (owner decides, see conditional items).
2. **Rename** (owner): abouzoubaa/rustui → rustui0 first, then rustui2 → rustui (GitHub's old-name redirect ends on purpose).
3. **Release** (owner): version and tag; crates.io only if RustUI is published there (the workspace is publish = false today).

### Phase 2 — Upstream pipeline (after MVP)

(addons 7.4 and 6.3 item 3)

1. **P2-01 release-sync tool** modelled on xgpui tools/release-sync: three-way review (old upstream, RustUI, new upstream); untouched files replaced automatically; edited files listed for porting; per-release accounting, API ledger, comparison JSON. Merges use the vendor-crates branches with -X subtree.
2. **P2-02 Path map** (upstream file → RustUI path), regenerated whenever code moves.
3. **P2-03 Ledger per release:** every change adopted / not affected / skipped, with reason and upstream link (attribution kept).
4. **P2-04 Spec per change:** type, problem, expected behaviour, edge cases, link; upstream tests translated into RustUI tests; bug fixes start with a failing RustUI test (passes → "not affected"); refactors and renames triaged as skip; performance changes go through five pairs.
5. **P2-05 Second-agent spec check** against the diff.
6. **P2-06 Chorus mission** (MissionSpec / RunSpec / HarnessSpec / ProofPacket), first mission ≈ 10 upstream bug fixes; scores: triage accuracy, spec-check pass rate, reproduced bugs, adopted without human fixes, time and cost per change.
7. **P2-07 Release watch:** GPUI Fast and GPUI Kit releases (and Zed GPUI for fixes worth porting) checked weekly for input, IME, accessibility and macOS fixes.
8. **P2-08 MVP definition** reviewed against the Phase 10 release.

## Traceability index

Every item in both source files maps to a ticket here, or to the conditional or not-adopted lists with a reason. Pure background (Makepad facts, Robius maturity, decision history) is marked "reference". Each heading below names the part of [ADDONS.md](ADDONS.md); the section numbers in each row (5.3a, §4c, 7.3, item 6…) are the addons' own, so "reference" items are read there.

### Handoff

| Item | Where |
| --- | --- |
| Reviewer job: verify on GitHub, plain numbers, one prompt at a time, Sol or Astra, weigh Abium's critiques | Applies to every ticket |
| Standing rules (2 h tickets, env switches OFF by default, macOS 13 fallback, measurement verdicts, one measurer on the Mac) | Ground rules |
| Patch-only rule until R0 | Ground rules: patch-only on main until R-LATEST-V, then retired |
| v0.6.0 gains (G5 14.4 ms, L9 −37%, Enter 0.22 ms, borrow-text 1.99 MB/key) and defaults | R-LATEST-3/4 gates; R-LATEST-V |
| Measurement toolkit (warm bench, external driver, P3a/P3b, PLAYBOOK) | Used by every gate; P1M-02 adds count benches |
| Lessons (live-app CPU unreliable, realistic benchmarks, total cost, tree.edit() is not a reparse, recalibrate after default changes) | Ground rules; R-SYNTAX |
| Owner session: display sync off (tearing, power), damage tracking (power), refresh-slot coalescing (trackpad) | Owner decisions |
| Self-hosted Mac runner for the two native CI jobs | Owner decisions |
| Pre-R0 pipeline, first input 0.1.15–0.1.20 / 0.10–0.12 | R-PRE-1/2 done; latest-first absorbs that input; Phase 2 for later releases |
| R0 pure merge from 0.1.14 / 0.9.1 | Replaced by Phase 1 (owner decision 3 Dec) |
| R-DOC, R-SYNTAX, R-RENDER | Phase 3 |
| R1–R6 | Phase 4 |
| Upstream changes as measured tickets | Phase 1 batches for 0.1.15–0.1.20 / 0.10–0.12; Phase 2 afterwards |
| Stage B; G2-8d; GX tickets | Phases 6; 7; 1M, 5, 6, 7, 8 |
| rustui2 private until MVP | Superseded: public from day one (owner) |
| Rename rustui → rustui0, rustui2 → rustui | Phase 10 |

### Part 0 — overlaps resolved (addons 0.4, note numbers)

| # | Topic | Resolution in this plan |
| --- | --- | --- |
| 1 | Part 8 reads upstream, not RustUI | Moot after Phase 1: RustUI's GPUI is upstream latest; still check each gap in code first |
| 2 | Display link history | E3 compares RustUI's G5 path with upstream CADisplayLink; CAMetalDisplayLink excluded on upstream evidence |
| 3 | Two vs three drawables | 3 stays default; GX-9 is a measured check only |
| 4 | Opaque pass already exists | GX-4/GX-5 widen it; depth-off switch kept |
| 5 | Partial redraw options | GX-2 audit, then GX-3 (C) or back buffer; compositor tiles P7-02; fullscreen Direct |
| 6 | Software fallback vs vello\_cpu | R6 as written; vello\_cpu evaluated in R6-0 findings |
| 7 | When GPU tickets run | Measurement any time (P1M-01); renderer changes after Phase 1 |
| 8 | Slug licence | Public domain since 17 March 2026 (addons Part 8 "Explained further"); owner confirms in P8-04 (decision 14) |
| 9 | Small-animation rate vs pinned rate | P5-01 lowers slow animations; E3 pins during drag and scroll |
| 10 | Atlas storage | GX-8 |
| 11 | Render thread | T3 conditional on T0 evidence |

### Parts 1 and 2 — R-PLAN and how the tracks fit

| Item | Where |
| --- | --- |
| R0 placeholder and "R0 adds no features" rule | Became R-LATEST-V's parity gate |
| Spec files with nine sections; ROADMAP edit | R-SPECS; R-LATEST-PLAN |
| R1 modes a–f, cargo feature, toggle, never measure with overlay on | R1-1 to R1-4 |
| R2 gate, Signal\<T>, PaintOnly / Layout, status-bar example | R2-0 to R2-4 |
| R3 Binding\<T>, helpers, before/after examples, API approval | R3-1 to R3-3 |
| R4 codegen, dev watcher, error handling, Stage B uses same path | R4-1, R4-2, B-01 |
| R5 plumbing, five widgets, a11y-dump, remaining widgets, VoiceOver on/off checks | R5-1 to R5-4+ |
| R6 findings, WARP, lavapipe, effect lowering, VM tests | R6-0 to R6-3 |
| R1 toggle on app thread after T4; R4 parse on T7 pool; R5 activation reads T5 snapshots; R6 flag checked by blur and SDF text | Notes in R1, R4-2, R5-1 specs; R6-3 |

### Part 3 — Makepad, Robius, rustui2 report

| Item | Where |
| --- | --- |
| §1 Makepad internals, weaknesses, maturity; §2 Robius maturity | Reference |
| Scroll anchors | E6 (Phase 8) |
| Pinned display-link rate + idle pause | E3 |
| Precompiled Metal shaders | GX-10 + E4 |
| Robius native services | E11, B-03 |
| Remote UI inspection + catalogue | E13, P4-01 |
| Fast dev build profile | E5 |
| FxHash on hot maps | E10 |
| Live preview without Cargo (H1/H2) | E12 |
| Shaping fast paths | E7 |
| Fenwick variable-height index | E14 (conditional) |
| Shared lazy blur pyramid | Conditional |
| Immutable shared instance blocks | P7-06 (conditional on upload cost) |
| Background caching (cache\_bg) | P7-01 rule; conditional beyond that |
| Declarative visual states (Animator) | B-04 |
| Memory budgets + watchdog | P5-04 |
| Retained draw lists; full-pass re-encode; ManyInstances; SDF-only text; Splash runtime; turtle layout; 2 ms encode slices | Not adopted |
| Dependencies: robius file-picker, open, share, directories, theme, authentication, speech; sdfer | E11, B-03, P8-02 |
| Ports: scroll anchors, Fenwick, display link, thread split, blur pyramid, stem darkening + SDF maths, memory watchdog, fast profile | E6, E14, E3, T-stages, conditional, P8-02, P5-04, E5 |
| Reimplement: live preview, remote UI, shared a11y tree for agents, Animator, shaping cache, FxHash, instance blocks, HAL contract, one shader source, Moly split | E12, E13, R5, B-04, E7, E10, P7-06, Phase 9 ports, conditional, Chorus guidance |
| §4 rustui2 contents, history, AGENTS.md update, frozen fallback | Phase 0 and Phase 1 (rustui v0.6.0 untouched) |
| One invalidation system; one copy of component state | R-DOC, R2, R3 |
| Shared core with per-platform backends (thin contract) | Phase 9 ports |
| Editor-specific text path | Phase 3, P8-03 |
| Layer tax check | P5-05 |
| Optional Kit components behind features | P5-07 |
| Upstream fixes become manual ports; visual re-certification; keep frozen RustUI buildable | Phase 2; B-05; rustui v0.6.0 untouched |
| MVP definition; rename; crates.io | P2-08, Phase 10 |
| §4b T0 to T8 and the hard parts (App on one thread, executor, callbacks, snapshots, live resize, shared Scene and atlas) | T0 P1M-03; T8 Phase 5; T1–T7 conditional |
| §4c hybrid text, seven fixes, fidelity proof | P8-01, P8-02, P8-03 |
| §5 SIMD: UTF-8 → UTF-16, ASCII scan, hashing, rect maths, glyph post-processing (skip), instance upload (skip), vImage, rules incl. no AMX | E8, E9, E10, Phase 8 item 5 |
| §6 E0 | Replaced by R-LATEST-V parity |
| E1, E2 | P1M-04, P1M-05 (re-run after Phase 1) |
| E3, E4, E5, E10 | Phase 5 |
| E6, E7, E8, E9, E14 | Phase 8 |
| E11 | Phase 9 |
| E12, E13 | Phase 4 |
| Deferred: blur pyramid, instance blocks, background caching | Conditional list |

### Part 4 — upstream releases (arrive with the latest base; judged in Phase 1)

| Upstream change | Judged in |
| --- | --- |
| Fast 0.1.20: CADisplayLink scheduling | R-LATEST-3, E3 |
| Fast 0.1.20: scene reuse on texture change, skipped layout when sizes are unchanged, Zed layout caching and animation | R-LATEST-2; R2-0 runs after them |
| Fast 0.1.20: font fallback crash, hover, accessibility focus, dead-key fixes | R-LATEST-4, R-LATEST-5, R-LATEST-6 |
| Fast 0.1.20: Windows first frame after idle without VSync | R-LATEST-7 |
| Fast 0.1.19: renderer redesign, faster primitive sort, layer caching rules, fewer texture upload copies | R-LATEST-2 vs Stage G |
| Fast 0.1.19: SVG transforms animate without rebuilds; list layers repaint visible rows; native view composition; WebView clipping | R-LATEST-2, R-LATEST-6; E6 check |
| Fast 0.1.18: Windows partial redraw for software rendering | R-LATEST-7, reused by R6 |
| Fast 0.1.15–16: layer caching retries, truncated text, list sizing, menu deadlocks, hover, native dragging, font smoothing, emoji fallback, OpenGL | R-LATEST-2, 4, 6, 7 |
| Kit 0.12: editor features, spell-checking, faster DataTable, charts, Markdown caching, accessibility, keyboard navigation, popup positioning, Wry 0.57.3, Fast-only builds | R-LATEST-4/5/6; P9-UP exposes new features through RustUI's API after R-LATEST-V |
| Kit 0.11: large and Unicode wrapping, scroll precision, accessibility memory, fold-all, gutter styling, text/Markdown reuse, diff, selectable text, IME, chrono → jiff, X11 optional | R-LATEST-4/5/6/7; the owner retained the public chrono API |
| Kit 0.10: RTL layout, reduced motion, grapheme cursor, selection, completion menus, fewer table redraws, tab navigation | R-LATEST-5/6; B-04 uses reduced motion |
| Kit 0.12 stable-Rust WASM builds | Web deferred; build time noted in P5-07 |
| Upstream −1.53% instructions/frame claim | Not a RustUI result; only RustUI pairs count |

P9-UP (added to Phase 9): expose new Kit features through RustUI's public API, one ticket per feature, each with screenshots and owner approval.

### Part 5 — GPU work across APIs

| Item | Where |
| --- | --- |
| 5.0–5.2 backend table, cost model, TBDR vs IMR | Reference; R6-0 confirms backends |
| 5.3a opaque / translucent; 5.3b rounded-rect split; 5.3c shadows | GX-4, GX-5 |
| 5.3d partial redraw A/B/C; 5.3e compositor damage per platform | GX-2, GX-3, P7-02; Phase 9 ports |
| 5.4a load/store; 5.4b memoryless; 5.4c fewer passes | GX-7 |
| 5.4d instance diet; 5.4e private storage; 5.4f ASTC/BC7 icons, mipmaps for downscaled images | GX-6, GX-8, P5-08 |
| 5.5 frames in flight, late acquire, present modes, no readback | GX-9, E3; ports |
| 5.6.1 batch by pipeline (T20 showed no gain: not redone) | Reference |
| 5.6.2 pipelines ahead of time + caches | GX-10 |
| 5.6.3 bind once, index many | P7-05 |
| 5.6.4 indirect draws for stable content | Conditional |
| 5.6.5 residency sets | P7-09 |
| 5.7 half precision, no discard, branches, no uber-shaders | GX-12, P7-04 |
| 5.8 / 5.8a compute rules, group widths, runtime limits, per-platform table | GX-11 |
| 5.8b compute for SDF text | GX-13 to GX-15 |
| 5.9 software rendering rules | R6-3 |
| 5.10 battery: idle, caret, refresh rate, low-power GPU, energy verdict | P5-01, P5-02; ports; ground rules |
| 5.11 cheat sheet | Reference for ports |
| 5.12 GPU metrics and rules | Ground rules, P1M-01, GX-0b |
| GX-0 to GX-15 | P1M-01/GX-0b, GX-1 (Ph 4), GX-2/3 (Ph 7), GX-4/5 (Ph 6), GX-6–10 (Ph 5), GX-11, GX-13–15 (Ph 8), GX-12 (Ph 7) |
| Platform-port items (Windows, Linux, tile GPUs, every port) | Phase 9 |

P5-08 (added to Phase 5): compressed formats (ASTC/BC7) for static icons and a one-time downscale or mipmaps for images drawn smaller, measured in memory bytes.

### Part 6 — xgpui (addons 6.3, item numbers)

| Idea | Where |
| --- | --- |
| 1 command identity + revision | G2-8d-0 |
| 2 cached layer pixels | P7-01 |
| 3 release-sync tool | P2-01 |
| 4 count-based benches | P1M-02 |
| 5 lab registry | P4-01 |
| 6 Parley RTL | P8-05 |
| 7 Zed features as specs | R-SPECS, T8 |
| 8a device-loss recovery + fault env vars; 8b fence freeing; 8c power mode | R6-1/R6-2; Windows port; P5-02 + Linux port |
| 9 canvas camera + BVH | Phase 9 UI Studio |
| 6.4 wide gamut, custom shaders, curves | Not adopted for now |

### Part 7 — decisions and backlog

| Item | Where |
| --- | --- |
| 7.1 how the fork decision was reached; layers cost almost nothing; price of the fork is upstream tracking | Reference; Phase 2 |
| 7.2 order (R before B, G2-8d after R), exit gates, fork lightly, crate-by-crate | Phase order; R-LATEST keeps paths and names; per-package commits |
| 7.3 R-DOC, R-SYNTAX, R-RENDER, typing evidence, tools ready | Phase 3 |
| 7.4 pipeline tools, spec per change, Chorus runner and scores | Phase 2 |
| 7.5 speed reality, Slint precomputed layout, egui and custom renderer skipped, overlay first version, AccessKit uses | R2-0, R1, R5, not-adopted list |
| 7.6 threading verdict: T0 and T8 now, T3 if needed, T4–T6 only for real freezes, IME risk | P1M-03, T8, conditional list |

### Part 8 — GPUI Fast on the GPU

| Item | Where |
| --- | --- |
| Key concepts, frame steps, shaders, source weights, upstream context | Reference |
| Gaps: full-window shading, re-upload, narrow opaque path, big blended fragments, batch breaks, one thread, pacing without deadlines, heavy scroll repaints, shared atlases, glyph-by-glyph text, full-rate small animations | GX-3, P7-06, GX-4/5, P7-04, P7-05, T3, E3, P5-06, GX-8, P7-07, P5-01 |
| Savings-off moments (drag, refresh/resize/focus, non-opaque scroll, inputs/popovers, nested/fast/jump, lists, paths, changing content) | P5-06 audit, P7-03 fixes |
| Ranked 1 GPU timing; 2 back buffer; 3 CA tiles; 4 opaque segments; 5 deadlines; 6 GPU-kept data; 7 specialized pipelines; 8 fewer breaks; 9 render thread; 10 Slug text; 11 Liquid Glass; 12 Metal 4; 13 vello\_cpu | GX-0b; GX-3; P7-02; GX-4; E3; P7-06; P7-04; P7-05; T3 (cond.); P8-04; B-02; conditional; R6-0 |
| New: OS compositor tiles; depth for every draw; Rive paths; onedraw; HarfBuzz GPU text; mesh-shader text; lower shading rate; compressed atlases; per-animation frame rate; scene optimizer | P7-02; GX-4; P7-08; conditional; P8-04; P7-07; conditional; GX-8; P5-01; P5-03 |
| What not to adopt (Vello, MetalFX, MSAA, two drawables, ICB culling, linear blending default) | Not-adopted list |
| Suggested order steps 1–9 | Phases 5, 6, 7, 8 follow it |
| Added 4 Dec: Liquid Glass explained (system view limits, Rio pattern, no fullscreen) | B-02 |
| Added 4 Dec: Slug explained (curves on the GPU; public domain since 17 March 2026; GPUI Fast's path shader is adapted from it) | P8-04; decision 14 |
| Added 4 Dec: glossary (51 terms) and linked sources | Reference (addons Part 8 "Glossary" and "Sources for Part 8") |

## Conditional and not-adopted items

Conditional items start only when their trigger is measured; not-adopted items stay out unless the owner reopens them.

| Conditional item | Starts only if | Source |
| --- | --- | --- |
| T1 alloc thread, T2 submit thread, T3 render thread | T0 shows main-thread frames over the 8.3 ms budget in real workloads | Part 3 §4b, 7.6 |
| T4 app thread, T5 snapshots, T6 live resize and menus, T7 two-lane pool | Freezes during resize or open menus are a real Chorus problem; Arabic and Japanese IME pass with one-frame-old snapshots | Part 3 §4b, 7.6 |
| R2-1 to R2-4 | R2-0 finds render() + layout ≥ 20% in a key scenario | Part 1 |
| Precomputed layout for static parts (Slint idea) | Layout still shows in R2-0 after upstream keeps layout nodes and measured text between frames (likely solved upstream) | 7.5 |
| E14 Fenwick height index | Chorus lists move to variable row heights | Part 3 |
| Shared lazy blur pyramid; lower shading rate under blur (rasterization rate map) | In-content glass or a custom blur is added | Part 3, Part 8 |
| Immutable instance blocks / GPU-kept shape data | GX-0b or E1 shows instance upload is a real cost | Part 3, Part 8 |
| Background texture caching beyond P7-01 | A surface is measured as costly | Part 3 |
| Indirect draws for stable lists | Upload cost proven and P7-06 insufficient | 5.6.4 |
| onedraw-style one-draw GPU binning | CPU encode stays significant after P7-05 | Part 8 |
| Metal 4 command model | Encode cost matters; macOS 26+ path with Metal 3 kept | Part 8 row 12 |
| One shader source → Metal, HLSL, SPIR-V, WGSL | Ports need it | Part 3 §3b |
| GPU path rasterization | A product needs large vector canvases | 5.8a |
| vello\_cpu as software renderer | WARP / lavapipe fall short in R6 | Part 8 row 13 |
| robius-authentication (speech: Kit's SystemRecognizer) | Chorus needs Touch ID or dictation | Part 3 |
| E9 asm! | E8 intrinsics won and asm beats them with a scene GAIN | Part 3 §5 |
| Wide gamut colour | A product need, such as Chorus image previews | Part 6 |

| Not adopted | Why |
| --- | --- |
| Splash runtime language in production | Spec forbids building widgets at runtime |
| Turtle one-pass layout | Would replace Taffy and layout caching with no measured need |
| Whole Makepad renderer; full-pass re-encode with scissors | Stage G damage is already ahead |
| Retained draw lists | GPUI Fast retained views already do this |
| ManyInstances quad instancing | GPUI batches by kind; T20 quad sort showed no gain |
| SDF/MSDF as the only text path | Small text must match AppKit; hybrid used instead |
| Makepad 2 ms encode slices | Draw + present is only \~0.4–2.3 ms |
| egui immediate mode engine | Redraws everything, against damage and battery goals; ergonomics taken instead |
| Custom CPU software renderer | Replaced by R6 (OS drivers) |
| Full Vello compute renderer | Instanced SDF quads are already near minimal for UI |
| MetalFX frame interpolation | Adds at least a frame of latency |
| MSAA | Shaders already compute exact coverage |
| Two drawables by default | Compositor stalls reported; draw later instead |
| Indirect command buffers and GPU culling | UI frames have tens to hundreds of draws |
| Linear-light blending by default | Text looks lighter than native; maybe for gradients and image scaling only |
| Tile diffing to find damage | Stage G knows damage exactly; diffing costs a full-frame read (debug check only) |
| Custom shader pipeline, curves (xgpui) | Per-frame cost; the theme adds none |
| Undocumented Apple instructions (AMX) | Outside the no-private-API rule |
| robius-location; robius-web-auth-session | Not needed; iOS only |

## Owner decisions and sessions

These 16 points need the owner; Codex stops and reports when it reaches one.

| # | Decision | When |
| --- | --- | --- |
| 1 | Batch gates on r-latest vs the final parity gate (temporary regressions allowed only on r-latest) | Before R-LATEST-0 |
| 2 | Interactive navigation of chrono dates beyond Kit’s jiff civil limits. Public chrono types are retained. | R-LATEST-4 to 6 |
| 3 | Toolchain: rust-toolchain 1.100.1 vs workspace rust-version 1.98.0 vs upstream MSRV | R-LATEST-PLAN |
| 4 | Every visual difference and default change found in Phase 1 | R-LATEST-6, R-LATEST-V |
| 5 | The r-latest → main merge | R-LATEST-V |
| 6 | R-DOC before or alongside R1 | Start of Phase 3 |
| 7 | R2 deferred if R2-0 finds < 20% | R2-0 |
| 8 | R3 API approval before R3-2; R5 VoiceOver-on cost; R1 overlay look | Phase 4 |
| 9 | Display-link default after E3; drawable count after GX-9 | Phase 5 |
| 10 | Owner session at the Mac: display sync off (tearing and power), damage tracking (power), refresh-slot coalescing (trackpad) | Any time; needed for those defaults |
| 11 | Self-hosted Mac runner for macos-and-web-builds and native-mvp-smoke. On a public repo it must not run pull requests from forks | Any time |
| 12 | Stage B before R features only if Chorus needs the macOS 27 look first | Before Phase 4 |
| 13 | Threading T4–T6 go / no-go | After T0 evidence |
| 14 | Slug licence confirmation for outline text: evidence found (patent dedicated to the public domain, effective 17 March 2026); owner confirms in one line | P8-04 |
| 15 | MVP definition and rename timing | P2-08, Phase 10 |
| 16 | Each upstream feature newly exposed through RustUI's API | P9-UP |

**Approved 3 Dec 2026 (architecture):** the owner approved all six decisions of the architecture proposal — one public API over two internal layers rustui2 owns; Kit kept in separate internal crates; whole-crate re-exports removed in U-2; Zed-engine folders archived, not deleted; R-UNIFY after R-LATEST-V and before R-DOC; Kit-only widgets internal until approved. GPUI Fast is the only UI engine on every platform.

## Risks

| Risk | How the plan handles it |
| --- | --- |
| The latest base does not compile with RustUI for a while | Foundation and build on one branch with checkpoints; merge into r-latest only when it builds; known-failure list |
| A regression cannot be pinned to one upstream release | 411-commit inventory and vendor-crates history allow bisecting to one upstream commit |
| A RustUI fix silently lost in migration | Ledger with a test per item, proven on v0.6.0 first; zero unverified items at R-LATEST-V |
| Patches applied twice | Patch replay disabled per migrated package; checked at R-LATEST-V. [PATCH-AUDIT residual](latest/PATCH-AUDIT-RESIDUAL.md) |
| Upstream redid a RustUI optimization worse or better | Prefer upstream only when five pairs show NEUTRAL or GAIN and the item's test passes without RustUI's change |
| Noisy measurements on the Mac | Warm headless bench, counts first, A/A controls, one measurer at a time |
| Future upstream releases get hard to absorb | Paths and names kept, upstream ancestry recorded, release-sync tool, Chorus mission |
| Threading breaks IME or accessibility | T4–T6 only with a proven need and Arabic and Japanese IME tests first |
| Public repo plus a self-hosted runner | Runner restricted to trusted events |
| Scope creep from the many ideas | Conditional and not-adopted lists; every ticket ≤ 2 h with a stop rule |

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

The local release probe on `e5caea5b` did not reproduce R-AX-FOCUS or R-APPLE-CLIP-FIXTURE. R-FMT-WORKSPACE was fixed locally by pinned rustfmt at `839d7dea1`. The workspace format check, matching `check.sh` selection and both provenance checks passed after formatting. Final closure of all three requires the full `verify-release.sh macos` at phase close. [Local receipts](latest/KNOWN-FAILURES.md#local-macos-release-blocker-receipts)

PR #23 carries the mixed-direction repair on the qualified foundation. Closing R-FIX-1 requires the platform controls, P3 work counts, release gates and review of the same candidate. R-FIX-2 has owner authorization to relocate cosmic-text 0.19.0. The [ownership ledger](latest/LEDGER.md#r-fix-2--cosmic-text-source-ownership) records the candidate and its acceptance gates.

R-FIX-1c stopped on a consumer outside the approved map. Authorizing row-aware interactive hitboxes and the related retained measurements is an open owner decision. PR #23 stays a draft. [Scope finding](https://github.com/abouzoubaa/rustui2/pull/23#discussion_r4815420181)

R-FIX-1d authorizes the four consumer fixes, a native DirectWrite geometry oracle, a test-binary manifest and an OFL Arabic fixture. The owner still needs to decide how to handle the two preedit surfaces with changed mixed-direction tab placement. Continue tracking all inherited release and performance gates.

R-FIX-1e authorizes wrapped-row and cluster-offset consumers. PR #23 carries the extraction and tab-placement repairs. Per-consumer regressions, owner review of two preedit triptychs and the inherited full-release gates are open. [Consumer audit and geometry](latest/r-fix-1e/README.md)

R-FIX-1f retains native paragraph clusters through fallback reflow and exercises Kit’s complete library test target. The owner authorized the mechanical calendar test conversion. Final visual approval and all release, CI and independent review gates remain mandatory. [Implementation and Kit inventory](latest/LEDGER.md#r-fix-1f-paragraph-reflow-and-kit-selection)

R-INTEGRATE-1 collects PRs #23, #26 and #27 into one foundation review candidate. The preedit visual decision, additive Fast API decision, merge approval and all remaining Stage R gates are open. [Candidate scope and blockers](latest/LEDGER.md#r-integrate-1-foundation-candidate)


### PATCH-AUDIT and PATCH-CLOSURE

PATCH-AUDIT-D5 failed on foundation `974951e8`. Adil approved carrying the [frozen residual](latest/PATCH-AUDIT-RESIDUAL.md) into PATCH-CLOSURE with the existing gates intact.

PATCH-CLOSURE-1 reviews build and release reachability and guards the existing replay entry points so only isolated fixtures can receive patch writes. PC-2 and later tickets retain and integrate the 61 outstanding patch paths unless verified already present or superseded. Retirement requires a specific owner decision. The blocking migration and duplicate-replay gates remain at R-LATEST-V.

PATCH-CLOSURE-1 merged at `5340b5fc` in PR #30. Linux and Windows passed on that foundation. PATCH-CLOSURE-2 guards the manual legacy archive replay and records 16/16 ordered backlog dispositions. The paired L-0035 and L-0036 feature is opt-in, with identical default dependency graphs. The batch has 3 integrated, 8 superseded, 3 already-present and 2 vendor-only postimages. The two vendor-only syntax paths still owe owned verification. The 40 ambiguous prior rows remain in the frozen residual. PC-3 follows with 45 paths remaining. [PC-2 ledger](latest/LEDGER.md#patch-closure-2--manual-replay-guard-and-ordered-backlog) · [Foundation CI](https://github.com/abouzoubaa/rustui2/actions/runs/48589479667)

#### Owner-approved PC-2 gate order

Source on foundation `5340b5fc` is **NOT ACQUIRED** due to hosted macOS capacity in all three attempts of run 48589479667. **Owner decision.** Adil approved merging PC-2 into foundation after exact-head PR CI and review, then requiring Source, Linux and Windows to pass on the resulting foundation merge commit. [Run 48589479667](https://github.com/abouzoubaa/rustui2/actions/runs/48589479667) · [PC-2 PR](https://github.com/abouzoubaa/rustui2/pull/31)

#### Outstanding qualification blocker

**OUTSTANDING.** The legacy Block replay fixture fails checksum setup. The source-release gate excludes the fixture. A later deferred release gate still invokes the check. **NOT PASSED.** The check is retained. The helper, test, source, patch and metadata are byte-identical between foundation `5340b5fc` and PC-2. [Source exclusion](../../scripts/verify-release.sh#L35) · [Deferred invocation](../../scripts/verify-release.sh#L201) · [Ledger evidence](latest/LEDGER.md#legacy-block-replay-qualification)

#### Active Block2 callbacks

Row B remains **OPEN**. The AppKit sheet callback is **PROVEN-LOCAL** on macOS arm64. The existing `rendering_parity` selector opened a real `Window::prompt` sheet, ended it through AppKit and received response `1001` within five seconds. The Metal completion callback stays **ACTIVE-UNPROVEN**. The pixel tests exercise it indirectly and have no direct assertion that the captured buffer returns to the pool. Adil parked the probe on 2026-12-14. [Test and receipt](latest/LEDGER.md#block2-active-callback-coverage)

### METAL-FIX and CI-R2 qualification

1. METAL-FIX orders pending Metal texture uploads before a later renderer can sample them. The two-renderer regression test holds the peer frame unsubmitted while the reader checks the exact pixels. The setup-failure test confirms the pending upload is preserved. PR #34 passed hosted Source, Linux, Windows and review on its final head and merged into foundation at [`e7c3df94`](https://github.com/abouzoubaa/rustui2/commit/e7c3df9487be887dd0464b2030774f8400d5a6cd). Foundation Source **PASS** on that SHA ([run 48674703364](https://github.com/abouzoubaa/rustui2/actions/runs/48674703364/job/149609562959)). Linux and Windows also passed in the same run. The no-upload performance result is **INCONCLUSIVE** due to host noise. The measurement is **DEFERRED (owed)** to the existing performance-qualification phase as a release blocker. [Adil's 10 December 2026 decision](https://github.com/abouzoubaa/rustui2/pull/34#issuecomment-7604269877).
2. CI-R2 passed exact-head review and NoMac qualification on `96f4bdcf`. PR #33 merged into foundation at [`561f022c`](https://github.com/abouzoubaa/rustui2/commit/561f022cce695060f61b2464ac4600d5852cb819). Source, Linux and Windows passed on both hosted foundation runs. [NoMac qualification](https://github.com/abouzoubaa/rustui2/actions/runs/48689640444) · [Foundation push](https://github.com/abouzoubaa/rustui2/actions/runs/48694504788) · [Foundation PR #8](https://github.com/abouzoubaa/rustui2/actions/runs/48694515430)
3. PC-2 merged into foundation at `53dfba259` in PR #31. Both foundation runs passed Source, Linux and Windows. Its 16 recorded dispositions and the open release blockers carry forward. [Foundation push](https://github.com/abouzoubaa/rustui2/actions/runs/48814239746) · [Foundation PR #8](https://github.com/abouzoubaa/rustui2/actions/runs/48814253802)

[Metal upload order and regression tests](latest/LEDGER.md#metal-fix--pending-texture-upload-ordering)

### CI-R2 — NoMac Source fallback

Source defaults to the free GitHub-hosted macOS runner. Adil’s 14 December 2026 standing approval lets Codex operate the [NoMac fallback](latest/CI-SOURCE.md#standing-nomac-fallback) for eligible Source runs after confirmed hosted runner non-acquisition. The exact ref and SHA controls, one paid retry per SHA, $10 prepaid ceiling and disabled auto-top-up apply. The procedure is recorded locally at `54906435`, not on foundation. Adoption is pending the PR, and dashboard read access for credit checks still needs confirmation. The workflow reports the runner used. Fork PR Source jobs stay hosted under the repository approval and exact-head review policy. Foundation `5340b5fc` Source was not acquired in run 48589479667 attempts 1–3. PR #31's run 48619218427 has the same infrastructure disposition. A foundation push now queues the existing hosted checks on the merge SHA. The historical Block replay fixture remains **OUTSTANDING**, and the deferred release check retains it. [CI-R2 Source policy and receipts](latest/CI-SOURCE.md)

### Stage R execution and validation cadence

Before drafting new tickets, read the [owner-approved execution and validation plan](CI-VALIDATION-PLAN.md). Starting with PC-4, reuse the existing native RustUI2 Codex thread, work one ticket at a time on one phase branch, and use focused checks for each ticket. Run routine full three-platform CI and the exact-head review on one phase-close PR. Preserve post-merge verification, R-LATEST-V and all release gates.

### PATCH-CLOSURE-3 and remaining closure work

PC-3 adds the existing RTL expanded-tab regression to the macOS Source selection and verifies or integrates 7 of the 45 paths remaining after PC-2. PC-4 carries the 30 unresolved paths in frozen order, starting with path 17. The remaining native popup re-entry and focused accessibility checks are recorded in the ledger. Path 20 adds a test-window accessibility opt-in at creation and preserves the ordinary window's inactive default. Path 21 is owed in R-UNIFY. Path 22's 38 calendar translations have an owned replacement. Adil approved excluding the defective assignments to 101 unrelated keys on 11 December 2026. Path 23 remains outstanding in R-UNIFY by Adil’s 11 December 2026 decision. The Kit Date Picker supplies an extra mirror to a positioner that already resolves logical edges against the application direction. Paths 24 and 26 carry their Select direction requirement into R-UNIFY. The owned Select already mirrors its trigger title and caret in paths 25 and 32. At PC-3 close, paths 27 and 34 still needed the repeated-request cache proof. PC-4 records the shared proof below. Path 43 confirms standalone renderers leave presentation ordering unregistered until the renderer is given a wake callback. Preserve the frozen PATCH-AUDIT-D5 failure and residual, the outstanding Block replay check, and the owed METAL-FIX performance measurement.

After PATCH-CLOSURE, resolve the remaining migration release and performance blockers before R-LATEST-V final acceptance. The existing migration gates still apply. [PC-3 ledger](latest/LEDGER.md#patch-closure-3--macos-rtl-and-ordered-dispositions)

#### R-UNIFY native calendar layout

For the native RustUI Calendar, place navigation buttons outside the header flow and give each month heading an equal-width cell in multi-month view. A geometry test must assert both properties. Submit light and dark side-by-side screenshots for owner approval in R-UNIFY. This requirement carries the path 21 behavior, including its identical path 28 copy. The Kit Calendar stays as shipped and PC-4 does not port this layout. [PC-3 ledger](latest/LEDGER.md#patch-closure-3--macos-rtl-and-ordered-dispositions) · Adil, 11 December 2026.

#### R-UNIFY native Date Picker popup alignment

The native RustUI Date Picker must align the popup to the trigger’s leading edge for the picker’s resolved direction. In an RTL application with the picker set to RTL, widening a trigger by 80 px while keeping its left edge fixed must shift the popup exactly 80 px with the right edge. Geometry coverage must preserve the working LTR-app cases with both LTR and explicitly RTL pickers and exercise an explicit LTR picker in an RTL app. The tracked two-width `date_picker_popup_tracks_the_trigger_leading_edge` test comes from `target/patch-closure-3/path-23-reproducer.diff`. This requirement also carries the identical path 30 copy. [PC-3 ledger](latest/LEDGER.md#patch-closure-3--macos-rtl-and-ordered-dispositions) · Adil, 11 December 2026.

#### R-UNIFY native Select direction propagation

Apply the native RustUI Select’s resolved per-control direction to its popup search field and option rows as well as the outer popup edge. In an LTR app, explicit RTL must move the search prefix and option content to the right side. Explicit LTR must keep the existing left-side geometry. The tracked `searchable_select_propagates_the_control_direction` test extends `target/patch-closure-3/path-24-reproducer.diff` to assert editable text alignment and option content alignment in both directions. Its baseline failed both inner assertions for control-only RTL. This carries paths 24 and 26 and their duplicate paths 31 and 33 into R-UNIFY. [PC-3 ledger](latest/LEDGER.md#patch-closure-3--macos-rtl-and-ordered-dispositions) · Adil, 11 December 2026.

### PATCH-CLOSURE-4 serial checkpoint

[PC-3](https://github.com/abouzoubaa/rustui2/pull/36) merged at `a1e644ada0890ba3cb16906bf9b0b843c225a4ea`. The foundation push passed Source, Linux and Windows. PC-4 accounts for all 30 queued paths. It verifies or integrates 5/30 and carries the other 25 in frozen order to PC-5 on the same phase branch. The macOS focus forwarder is integrated for both windows and panels. Two Select patch copies share one isolated cache-hit proof. The view-size sampler and trace-cleanup dispositions cite the owned rendering tests. [Foundation push](https://github.com/abouzoubaa/rustui2/actions/runs/48846560042) · [PC-4 ledger](latest/LEDGER.md#patch-closure-4--serial-checkpoint)

#### R-UNIFY transfer checklist

**Native-path sequencing DECIDED by transfer (Adil, option A, 14 Dec 2026).** R-UNIFY owns the eight items below. Under the [R-LATEST-V rule](R-PLAN.md#L175), each counts as **TRANSFERRED** only with its written requirement, tracked test, R-UNIFY ownership and this sign-off. Every row stays **OPEN** and blocks R-UNIFY completion and release. [Path 60 is resolved on foundation](#path-60-foundation-receipt). The [phase order](#phase-1u--r-unify-one-framework-owner-approved-3-dec-2026) is unchanged.

| Path | Requirement | Tracked shipping assertion | R-UNIFY |
| --- | --- | --- | --- |
| [21](latest/LEDGER.md#L2146) | [Calendar](#r-unify-native-calendar-layout) · Equal-width headings and independent navigation in both directions. | [`multi_month_heading_geometry`](../../crates/rustui/tests/native_release_controls/calendar_date_picker.rs#L540-L553) | OPEN |
| [28](latest/LEDGER.md#L2153) | [Calendar](#r-unify-native-calendar-layout) · Identical to path 21. | [`multi_month_heading_geometry`](../../crates/rustui/tests/native_release_controls/calendar_date_picker.rs#L540-L553) | OPEN |
| [23](latest/LEDGER.md#L2148) | [Date Picker](#r-unify-native-date-picker-popup-alignment) · The popup follows the resolved leading edge as the trigger widens. | [`date_picker_popup_tracks_the_trigger_leading_edge`](../../crates/rustui/tests/native_release_controls/calendar_date_picker.rs#L452-L456) | OPEN |
| [30](latest/LEDGER.md#L2155) | [Date Picker](#r-unify-native-date-picker-popup-alignment) · Identical to path 23. | [`date_picker_popup_tracks_the_trigger_leading_edge`](../../crates/rustui/tests/native_release_controls/calendar_date_picker.rs#L452-L456) | OPEN |
| [24](latest/LEDGER.md#L2149) | [Select](#r-unify-native-select-direction-propagation) · Place the search prefix, editable text and option content on the control’s leading side. | [`searchable_select_propagates_the_control_direction`](../../crates/rustui/tests/native_release_controls/select_rtl.rs#L308-L317) | OPEN |
| [26](latest/LEDGER.md#L2151) | [Select](#r-unify-native-select-direction-propagation) · Propagate the control override to both the search input and the option renderer in an LTR app. | [`searchable_select_propagates_the_control_direction`](../../crates/rustui/tests/native_release_controls/select_rtl.rs#L308-L317) | OPEN |
| [31](latest/LEDGER.md#L2156) | [Select](#r-unify-native-select-direction-propagation) · Identical to path 24. | [`searchable_select_propagates_the_control_direction`](../../crates/rustui/tests/native_release_controls/select_rtl.rs#L308-L317) | OPEN |
| [33](latest/LEDGER.md#L2158) | [Select](#r-unify-native-select-direction-propagation) · Identical to path 26. | [`searchable_select_propagates_the_control_direction`](../../crates/rustui/tests/native_release_controls/select_rtl.rs#L308-L317) | OPEN |

Adil’s 2026-12-14 clarification excludes only the three tracked R-UNIFY reproducers from the R-LATEST-V failure count. They remain open in R-UNIFY. Each duplicate shares its original’s requirement and assertion. Select paths 24 and 26 have distinct patches but the same observable direction contract. The assertion checks the search prefix, typed glyph and option content separately for LTR and control-only RTL. The [three shipping failures](latest/KNOWN-FAILURES.md#r-unify-shipping-reproducers) are ignored in ordinary runs and never count as passes. Exercise these assertions against the native controls and enable them when the controls land.

Local reference only, pending merge — `r-unify-select` at `2cff8ce6` has the corresponding tests of the same names, plus `explicit_ltr_in_rtl_app` and `search_editor_follows_control_direction`. They do not establish a pass on foundation.

**Path 60 merge exception (Adil, option A, 14 Dec 2026).** Only the PATCH-CLOSURE merge into `r-latest-foundation` may proceed with [Path 60](#dependency-decisions-for-adil-at-phase-close) **OUTSTANDING** (0/17 tests run). Path 60 still blocks R-LATEST-V and release. No test or verification requirement is waived.

The Path 60 status in this checkpoint is superseded by the [foundation receipt](#path-60-foundation-receipt).

At PATCH-CLOSURE phase close, open one phase PR and qualify its pinned head with full macOS Source, Linux and Windows checks and an exact-head review. After Adil approves the merge, verify the actual foundation merge SHA and its post-merge CI. Continue to the existing migration release and performance qualification before R-LATEST-V final acceptance. PATCH-AUDIT-D5 remains **FAIL** with its frozen residual. The Block replay fixture remains **OUTSTANDING**, the METAL-FIX performance measurement remains **OWED**, and owned syntax verification remains owed. [Validation plan](CI-VALIDATION-PLAN.md) · [D5 residual](latest/PATCH-AUDIT-RESIDUAL.md)

- **Release owed — Path 60, real Metal.** Run `python3 scripts/rustui_native.py -- scripts/with-pinned-toolchain cargo test -p rustui --test path_60_coverage --locked --offline -- --test-threads=1 --nocapture` before release. Require 18/18 passing on real Metal, with zero ignored and zero filtered. Source CI retains its existing test selection.

### PATCH-CLOSURE-5 serial checkpoint

PC-5 verified owned replacements for 4 of the 25 paths carried from PC-4. The locked native probes cover AppKit popup re-entry and closure, input-scope frame ownership, presented timestamps from both native link modes, and fold-publication wake attribution. PC-6 continues the same phase branch with 21 paths in frozen order. [PC-5 ledger](latest/LEDGER.md#patch-closure-5--serial-checkpoint)

The four vendor-only findings remain open. The real cursor blink produces a generic wake. The shared native syntax-context test proves reuse and reparsing for paths 53 and 57. The named native editor is exposed as a text area in both macOS window classes. Deferred syntax and historical accessibility adapter equivalence are still owed. [Owned syntax test](../../crates/rustui/tests/native_release_controls.rs) · [PC-5 ledger](latest/LEDGER.md#patch-closure-5--serial-checkpoint)

The eight R-UNIFY obligations remain separate from verified work, under the [eight-path transfer](#r-unify-transfer-checklist). PATCH-AUDIT-D5 remains **FAIL** with its frozen residual. The Block replay fixture remains **OUTSTANDING**, the METAL-FIX performance measurement remains **OWED**, and deferred syntax verification remains owed. Phase-close and release acceptance proceed under the existing cadence and gates. [D5 residual](latest/PATCH-AUDIT-RESIDUAL.md) · [Validation plan](CI-VALIDATION-PLAN.md)

### PATCH-CLOSURE-6 serial checkpoint

PC-6 integrated 1 of the 21 remaining paths and moved three vendor-only paths into the existing deferred phase. The 17 OUTSTANDING paths carry into PC-7 in frozen order on the same phase branch. Path 48 now assigns wake cause 9 to timer-driven cursor visibility changes in owned Base. The native trace showed four alternating transitions in each of the shipping, profile-off and forced input-scope modes, with cause 5 before the fix and cause 9 afterward. [PC-6 ledger](latest/LEDGER.md#patch-closure-6--serial-checkpoint)

The eight R-UNIFY obligations stay separate under the existing [R-UNIFY sequence](#patch-closure-4-serial-checkpoint). Adil [decided the sequencing by transfer](#r-unify-transfer-checklist) on 14 Dec 2026. PATCH-AUDIT-D5 remains **FAIL** with its frozen residual. The legacy Block replay fixture remains **OUTSTANDING**, and the METAL-FIX performance measurement remains **OWED**. The existing phase-close, release and acceptance gates still apply.

#### Deferred phase obligations

These are part of the [existing post-MVP platform phase](STAR.md#n-platform-expansion-and-product-tooling-phase-9). Paths 53, 57 and 58 retain their vendor-only dispositions. Paths 52 and 56 remain outstanding in this deferred phase. All five are outside the active PATCH-CLOSURE queue.

- **Paths 53 and 57, one canonical group `01e34f34`.** Deferred syntax equivalence proof is owed once for the shared syntax-context clock. Native cache reuse and reparsing were verified in PC-5. The separately recorded syntax obligation for paths 8 and 12 remains owed.
- **Path 58.** Verify that the Web IME mirror sets `aria-label` for a named control and clears the prior label when no name is supplied. The PC-5 native AX proof remains recorded separately.

- **Paths 52 and 56, one canonical group `22ccf3cf`.** The Kit stack’s v2 layer restores the registry hash from before v1. Carry forward one deferred proof for syntax query behavior, timing and diff preparation. The PC-7 native background-executor test remains evidence for native scheduling. [Kit stack v1](../../patches/approved/kit09/kit09-stack.json#L729) · [Registry reversal in v2](../../patches/approved/kit09/kit09-stack.json#L747)

- **Paths 51, 54 and 55.** One deferred Web equivalence follow-up covers wrapped mixed-direction logical ranges and row-local carets and clicks for 51 and 55, and fallback mixed-text hit testing after expanded tabs for 54. PC-9 verifies the native portions independently. The deferred proof remains **OWED**.

#### Dependency decisions for Adil at phase close

- **Path 60 was OUTSTANDING at the PATCH-CLOSURE merge.** PATCH-CLOSURE closed on foundation at `74962b2a` under the merge-only exception. **R-LATEST-V remains open. R-UNIFY has not started.** Adil approved the Fast dependency on `criterion` 0.8.2 in the trial. The [locked Apple test build](latest/LEDGER.md#path-60-apple-test-compilation) resolved offline with `hdrhistogram` 7.6.0 but failed to compile. The test target lacks three fonts and the CoreVideo `CVBase` feature. The restored fixtures also use incompatible path and shadow APIs. No runner was produced (0/17). Whether the shared lock needs the Criterion dependency and whether the shipping graph stays identical remain unverified. Neither the shared lock nor vendor changed. The private Apple target remained unverified at that checkpoint.
  1. PC-9 recovered the two original fixtures byte-for-byte from the v0.6.0 tree at `b9a7a5040188eb7ff44677c3e7476fdb8022e594`. They are `crates/rustui-gpui-fast-apple/src/fast/layers/fixtures/occluders.rs` and `crates/rustui-gpui-fast-apple/src/fast/layers/fixtures/rounded_clip.rs`. The two test attributes at `crates/rustui-gpui-fast-apple/src/fast/layers/tests.rs:30` and `:1011` now resolve to the recovered modules. Pinned rustfmt verified syntax and formatting. Compilation and execution of the 17 private tests remain owed.
  2. The earlier standalone Apple lock trial first stopped at anyhow 1.0.105. Vendor has 1.0.104. Resolving against the current vendor tree would first change that package's version and checksum in the Apple fixture lock. The exact proposed lock and path-attribute diff is in `target/patch-closure-9/path-60-proposed-only.diff`. The single approved trial reached the next locked dependency, smallvec 1.16.6. Vendor has 1.16.5 and 1.16.3. Cargo exited 101 before any of the 17 selected fixture tests ran, and both trial edits were reverted. The later isolated regeneration stopped because vendor lacks hdrhistogram 7, an optional dependency of owned GPUI Fast. Cargo produced no lock diff. No private selector ran in those trials.
  3. The disposable workspace in `target/patch-closure-9/path-60-harness/workspace/` copied the main lock, Cargo configuration, members and owned path dependencies. Only the copied root manifest moved Apple from `exclude` to `members`. Under the native lock, pinned Cargo 1.100.1 ran `cargo test --offline --locked -p gpui-fast-apple --lib --features test-support,font-kit,runtime_shaders --no-run --message-format=json-render-diagnostics` once. Resolution exited 101 because the main lock and vendor tree lack `hdrhistogram` 7, required during resolution of `gpui-fast` 0.1.20 for `gpui-fast-apple` 0.1.20. No runner was built. The shared lock and vendor SHA-256 values matched before and after (`protected-before.txt` and `protected-after.txt` in the harness directory).

The Path 60 status in this checkpoint is superseded by the [foundation receipt](#path-60-foundation-receipt).

- **Path 47 standalone Component test lock.** The standalone test lock pins jiff 1.0.0, while vendor has 1.1.0. PC-9 uses the pinned workspace for focused behavior checks. Keep the standalone dependency decision separate from those results.

#### Path 60 foundation receipt

**OWNED-REPLACEMENT.** Adil accepted the evidence at `e7617111225c62557d252da2fb27c1ecf5d47643` on 2026-12-14. [PR #38](https://github.com/abouzoubaa/rustui2/pull/38) merged into foundation at `1b1f86d24c9d95100cc6c52a640b6512cfb50798` with parents `74962b2a` and `d1f07a24`. [Post-merge CI 49335933404](https://github.com/abouzoubaa/rustui2/actions/runs/49335933404) passed on hosted macOS Source, Linux and Windows, with $0 NoMac spend. Path 60 is resolved on foundation. The 18/18 real-Metal `path_60_coverage` rerun remains required before release. **R-LATEST-V remains open.** The macOS workspace target [`path_60_coverage`](../../crates/rustui/tests/path_60_coverage.rs) passed all 18 tests using pinned Cargo with `--locked --offline`. It runs the 13 unchanged shared pixel tests, four owned mirrors of the occluder calculation and assertions, and the historical palette test. The Apple M1 Max produced 15 Metal readbacks, including `[0,128,0,255]` at the historical palette footer `(32,63)`. The [PATH-60-B mapping](../../target/patch-closure-9/path-60-coverage/MAPPING.md) records the original assertions. Its one partial assertion is covered by the [historical palette test](../../crates/rustui/tests/path_60_coverage.rs#L59). [Tracked target receipt](latest/LEDGER.md#path-60-owned-workspace-test-target)
- Source CI checks and lints the integration target through `scripts/check.sh` and selects other test targets for execution. The Apple standalone lock is out of sync with the vendor tree (known example: anyhow 1.0.105 locked vs 1.0.104 vendored). Full resolution was not checked.

### PATCH-CLOSURE-7 serial checkpoint

PC-7 verified an owned replacement for 1 of 16 actionable paths. Path 50’s editor observer removal is present in owned code, with the editor and highlighter behavior covered by focused tests. The 15 remaining actionable paths carry into PC-8 in frozen order. Path 60 stays separate on the [dependency decision list](#dependency-decisions-for-adil-at-phase-close). [PC-7 ledger](latest/LEDGER.md#patch-closure-7--serial-checkpoint)

The Path 60 status in this checkpoint is superseded by the [foundation receipt](#path-60-foundation-receipt).

The hot-path preflight measured 36.54% background load against the 30% ceiling. Paired qualification and production frame edits remain pending. The eight [R-UNIFY obligations](#patch-closure-4-serial-checkpoint) and the [deferred-phase obligations](#deferred-phase-obligations) retain separate records. PATCH-AUDIT-D5 remains **FAIL** with its frozen residual, the Block replay fixture remains **OUTSTANDING**, and the METAL-FIX performance measurement remains **OWED**. R-LATEST-V and phase-close qualification remain open.

### PATCH-CLOSURE-8 serial checkpoint

PC-8 completed five focused proof actions in the 15-path queue. Paths 52 and 56 now share one existing deferred-phase obligation. Thirteen active dispositions remain for PC-9 in frozen order. Path 60 stays OUTSTANDING on the separate dependency decision list. [PC-8 ledger](latest/LEDGER.md#patch-closure-8--serial-checkpoint)

The Path 60 status in this checkpoint is superseded by the [foundation receipt](#path-60-foundation-receipt).

The [eight R-UNIFY obligations](#patch-closure-4-serial-checkpoint) and [deferred-phase obligations](#deferred-phase-obligations) remain separate. PATCH-AUDIT-D5 remains **FAIL** with its frozen residual, the legacy Block replay fixture remains **OUTSTANDING**, and the METAL-FIX performance measurement remains **OWED**. R-LATEST-V and phase-close gates remain open.

#### PC-8 timing handoff

At the PC-8 checkpoint, Adil’s timing decision was pending for eight paths. Paths 35, 36, 38 and 59 cover the per-frame recorder and its phase, gap, loss and flush contracts. Path 39 covers synchronized display scheduling. Paths 42 and 44 cover prebuild and list paint accounting. Path 45 covers full observer separation and overhead. At that checkpoint each was OUTSTANDING and needed five matched pairs. See the [PC-9 decision](#pc-9-shipping-binary-evidence) for the current requirements.

#### PC-8 handoff to PC-9

- **Path 47.** Decide how the historical Component trim and Rust-empty switches must behave. The native scoped-index output comparison has passed.
- **Paths 51, 54 and 55.** Decide how to carry the remaining historical auxiliary backend/API obligations after the named native Bidi proofs. The current patch dispositions remain open.
- **Path 61.** All 39 tagged before/after Rust targets canonicalize identically. Decide whether to normalize the five live files with formatting drift and how to record the five absent historical paths. The owned files and historical paths remain unchanged.


### PATCH-CLOSURE-9 serial checkpoint

#### MEASUREMENT-OWED

On 13 Dec 2026 Adil accepted the [shipping-binary proof](#pc-9-shipping-binary-evidence) in place of five matched pairs for paths 35, 36, 38, 42, 44, 45 and 59 at PATCH-CLOSURE phase close. On 14 Dec 2026 Adil accepted [path 39](#path-39-phase-close-exception) for PATCH-CLOSURE phase close only. The shipping override was absent and all three AppKit checks passed on the tested macOS arm64 builds. Five matched off/on timing pairs on a real display remain **MEASUREMENT-OWED** and mandatory for release qualification. Paths 35, 36, 38 and 59 restore the shared phase, frame, loss and buffered-exit records. Path 39 restores the opt-in AppKit display-sync policy. Paths 42 and 44 restore frame-cause, deferred-build and list-offset records. Path 45 compiles the new hooks out of ordinary release builds. The existing Metal capture stream retains its own controls and loss counter. [PC-9 ledger](latest/LEDGER.md#patch-closure-9--serial-checkpoint)

The frozen default and diagnostic Lab builds and the per-path comparison script live under `target/patch-closure-9/`. Keep Codex idle during the shared native-lock session. Run the five matched off/on pairs for each change with the existing 30% background ceiling and record the identical-arm controls and every pair. For the seven accepted paths, enabled-observer timing remains required before performance use and does not block phase close. The METAL-FIX performance measurement remains separately **OWED** as a release blocker.

The first frozen quiet-Mac session stopped **INCONCLUSIVE** at 53.44% background load against the 30% ceiling, before the first warmup. A second session passed the three-sample quiet gate and stopped immediately after the first control warmup at 59.70%. No control completed in either session. All eight measurements remain **OWED**. Use the local clean-account runbook at `target/patch-closure-9/clean-account/RUNBOOK.md` for a single warmup pilot, then a fresh preflight and the frozen full session after a pilot pass. Ingest the checksum-verified pilot and full evidence under separate session numbers. The pilot qualifies background load for that warmup. Session 6 stopped **INCONCLUSIVE** during the first identical-build control. Its first pair exceeded the five-point balance limit on the before samples. [Session 6 reconstruction](../../target/patch-closure-9/sampler-precision/ANALYSIS.md)

#### Historical control evidence before the phase-merge exception

**PC-9 control validation remains inconclusive.** The `window-60-v1` comparison stopped during window 3 when excluded CPU exceeded measured host busy by 3.099 percentage points. The driver saved only completed windows. Timing suggests a 10-second slice, but the rejected call's raw endpoints and slice index are missing. All 14 saved readings replay exactly. The two complete 60-second windows measured 208.414% and 36.271% of one core. Both exceeded 30% and their 172.143-point gap exceeded the five-point limit.

The [offline reconstruction](../../target/patch-closure-9/sampler-precision/RECONSTRUCT-60.md) proposes retaining rejected endpoints and reducing timing skew without changing the metric. Neither change is implemented. Alignment alone cannot remove whole-second kernel quantization or recover the rejected reading. The 30% ceiling and five-point rule remain unchanged. **All eight measurements remain OWED. No run until Adil approves.** At that checkpoint, phase close was blocked on path 39 timing and the [Path 60 dependency decision](#dependency-decisions-for-adil-at-phase-close). [Session ledger](latest/LEDGER.md#path-60-trial-and-quiet-mac-session)

#### Path 39 phase-close exception

**Adil, 14 Dec 2026.** All four conditions passed for the tested macOS arm64 builds. This exception applies only to PATCH-CLOSURE phase close. Five matched off/on pairs on a real display remain **OWED (0/5)** and mandatory for release qualification. No timing run is authorized by this decision.

1. **Shipping override PROVEN ABSENT.** Replaying the [machine-code comparison](#pc-9-shipping-binary-evidence) on the existing Playground release executables (`7e79f4ea…` and `d8a7c358…`) reproduced the normalized instructions and call sequences for all 26 selected macOS functions, including window creation, overlay setup and fullscreen callbacks. Neither build compiled the observer module or added a display-sync setter. The pre-existing Metal getter remains. This finding covers only the path 39 addition.
2. **Windowed PASS.** With `GPUI_FAST_NO_DISPLAY_SYNC=1`, the real AppKit window’s base and both GPUI overlay layers reported `displaySyncEnabled` flags `000`.
3. **Fullscreen PASS.** All three flags read `111` after native fullscreen entry. Both modes require this result.
4. **Transitions PASS.** Will-enter, did-enter, will-exit, did-exit and the next main-queue turn yielded `111 → 111 → 111 → 000 → 000`. With the override off, all six states including windowed were `111`.

The [standalone test](../../apps/rustui-lab/tests/path39/run.py) links the GPUI libraries of the release Lab build with `frame-observation`. It reads Metal flags after each AppKit notification and checks the native fullscreen state. See [the ledger](latest/LEDGER.md#path-39-functional-evidence) for the earlier smoke’s limits and the raw evidence.

#### Path 39 identical-build control

**Prepared, results pending Adil’s review.** Adil authorized one real-display control on the idle Mac in `rustui2measure`. The `window-60-v2` bundle runs the frozen observed hover build twice with `GPUI_FAST_NO_DISPLAY_SYNC=0`. It preserves the v1 accounting and saves rejected counters after each window. Both arms’ raw readings are saved before balance checks. Stop after this attempt, including on failure. The five scored pairs are **not approved**. The [phase-close exception](#path-39-phase-close-exception) leaves the release measurement owed.

| Background check | Window and rejection rule | Local v2 source |
| --- | --- | --- |
| Quiet gate | Three consecutive 60 s readings below 30% within 90 minutes. A reading ≥30% resets the streak. | `support.py:68–81` |
| Launch | One fresh 60 s reading strictly below 30%. | `path39.py:54–59` |
| Warmup and both arms | Before and after each workload, and over each full arm, accept 0–30% inclusive over 60 s. The 20 s warmup has no internal load reading. | `frozen/measure.py:60–104,121–128` |
| Balance | Each corresponding whole-arm, before and after gap must be ≤5 percentage points. No additional sample. | `frozen/measure.py:129–146` |

Invalid readings, including negative residuals, stop the control. No 10 s diagnostic slice participates. The [local runbook and v1 cross-reference](../../target/patch-closure-9/sampler-precision/window-60-v2/PREP.md) cover the unchanged checks in `repo/scripts/perf/run_relative.py:59–68,199–203` and `relative_cpu.py:114–171,196–211`. Ingest once into `target/patch-closure-9/path39-control-1/` for review.

#### PC-9 shipping binary evidence

**Adil’s decision, 13 Dec 2026.** For each path below, the shipping-binary proof replaces the five matched timing pairs as PATCH-CLOSURE phase-close evidence. The proof covers only the tested macOS arm64 Playground release build. It establishes neither whole-binary equivalence nor Linux or Windows verification.

| Build | Commit | Executable SHA-256 |
|---|---|---|
| Baseline | `51221220433ecfd722074479531ded92b8f1ae5a` | `7e79f4ea34d763de5424d3af4aca809165edadd81f9f6d2fd96079ec7e78594e` |
| Candidate | `c724783a9634b4617f209053a772263582d1ea61` | `d8a7c3588bcc8f2df29d17e30ab15154a6b578b3702972df59cbd30b0c16d839` |

| Path | PC-9 addition | Binary result | Phase-close evidence |
|---|---|---|---|
| 35 | Extra setup, build, layout, prepaint and paint records | PROVEN ABSENT | ACCEPTED |
| 36 | Shared draw and present recorder and per-window gaps | PROVEN ABSENT | ACCEPTED |
| 38 | Shared bounded queue and loss counter | PROVEN ABSENT | ACCEPTED |
| 42 | Immediate-input cause tracking and deferred-build logging | PROVEN ABSENT | ACCEPTED |
| 44 | UniformList paint-offset observer | PROVEN ABSENT | ACCEPTED |
| 45 | New shared and AppKit hooks behind `frame-observation` | PROVEN ABSENT | ACCEPTED |
| 59 | Shared buffered recorder and exit flush | PROVEN ABSENT | ACCEPTED |

The feature graphs and 563 compilation units matched. All 628 selected functions and callers matched after address and source-line normalization. Twelve other functions changed size for unexplained reasons outside these observer paths. The existing Metal logger and phase clocks remain. The [per-path findings](../../target/patch-closure-9/shipping-binary-proof/FINDINGS.md) and [comparison method](../../target/patch-closure-9/shipping-binary-proof/METHOD.md) cover this executable only.

Enabled-observer timing remains **OWED**. It does not block phase close and is required before relying on these diagnostics for performance decisions. Path 39 retains its timing requirement regardless of this evidence. METAL-FIX and caret affinity remain separate measurement obligations. No release gate has been cleared.

#### Other dispositions

Path 47 wires the supported G5 Component fold trim and Rust injection shortcuts as explicit opt-ins. The fold test compares both routes with a full sibling scan. Paths 51, 54 and 55 record the native replacements and share one [deferred bidi obligation](#deferred-phase-obligations). Path 61 formats five live files. The five other targets moved to the inactive engine archive under the owner-approved R-LATEST-7 migration. Path 60 remains on the [dependency decision list](#dependency-decisions-for-adil-at-phase-close).

The Path 60 status in this checkpoint is superseded by the [foundation receipt](#path-60-foundation-receipt).

The [eight R-UNIFY obligations](#patch-closure-4-serial-checkpoint) remain separate from the native proofs. [Adil’s eight-path transfer](#r-unify-transfer-checklist), PATCH-AUDIT-D5 **FAIL** with the frozen residual, the legacy Block replay fixture **OUTSTANDING**, deferred syntax verification, and all phase-close and release gates stay recorded. The combined phase candidate still needs the pinned full macOS Source, Linux and Windows jobs and exact-head review, followed by checks on the approved foundation merge SHA.


### R-LATEST-V deferred gate readings

Adil’s 2026-12-14 rulings settle the nine items below and preserve each existing gate. **RELEASE** identifies an explicit release obligation. [STAR.md:119](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/STAR.md#L119) records the “full release/source” requirement.

| Item | Classification | Controlling wording at foundation `1b1f86d2` | Disposition |
|---|---|---|---|
| Path 39 display-sync timing | **RELEASE** | [IMPLEMENTATION-PLAN.md:829](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/IMPLEMENTATION-PLAN.md#L829) — “Five matched off/on pairs on a real display remain **OWED (0/5)** and mandatory for release qualification.” | The plan assigns the display experiment’s remaining timing to release. The exception covers PATCH-CLOSURE phase close only. |
| Enabled-observer timing (35/36/38/42/44/45/59) | **CONDITIONAL** | [IMPLEMENTATION-PLAN.md:872](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/IMPLEMENTATION-PLAN.md#L872) — “It does not block phase close and is required before relying on these diagnostics for performance decisions.” [R-PLAN.md:175](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/R-PLAN.md#L175) — “Require NEUTRAL or GAIN against v0.6.0 on every scene and every proven optimization's own metric.” | Timing is required before relying on these seven observers for performance decisions, including any R-LATEST-V decision. There is no standalone observer-timing gate. (Owner ruling 2026-12-14.) |
| METAL-FIX performance | **OPEN · PARKED PERFORMANCE** | [IMPLEMENTATION-PLAN.md:691](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/IMPLEMENTATION-PLAN.md#L691) — “The measurement is **DEFERRED (owed)** to the existing performance-qualification phase as a release blocker.” [R-PLAN.md:175](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/R-PLAN.md#L175) — “Require NEUTRAL or GAIN against v0.6.0 on every scene and every proven optimization's own metric.” | The shipped METAL-FIX path belongs in the parked performance comparison. The measurement remains owed for release. (Owner ruling 2026-12-14.) |
| Web 53/57 — syntax-context clock | **OPEN · WEB PHASE** | [IMPLEMENTATION-PLAN.md:768](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/IMPLEMENTATION-PLAN.md#L768) records the existing post-MVP platform phase. [IMPLEMENTATION-PLAN.md:770](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/IMPLEMENTATION-PLAN.md#L770) — “Deferred syntax equivalence proof is owed once for the shared syntax-context clock.” [R-PLAN.md:175](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/R-PLAN.md#L175) — “deferred web execution is not a completed runtime check.” | The syntax-context clock proof is deferred to the planned Web phase. No Web parity is claimed. (Owner ruling 2026-12-14.) |
| Web 58 — IME mirror | **OPEN · WEB PHASE** | [IMPLEMENTATION-PLAN.md:771](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/IMPLEMENTATION-PLAN.md#L771) — “Verify that the Web IME mirror sets `aria-label` for a named control and clears the prior label when no name is supplied.” [R-PLAN.md:175](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/R-PLAN.md#L175) — “Prove platform parity for in-scope builds.” | The IME mirror proof is deferred to the planned Web phase. No Web parity is claimed. (Owner ruling 2026-12-14.) |
| Web 51/55 — wrapped mixed-direction geometry | **OPEN · WEB PHASE** | [IMPLEMENTATION-PLAN.md:775](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/IMPLEMENTATION-PLAN.md#L775) — “One deferred Web equivalence follow-up covers wrapped mixed-direction logical ranges and row-local carets and clicks for 51 and 55, and fallback mixed-text hit testing after expanded tabs for 54.” [R-PLAN.md:175](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/R-PLAN.md#L175) — “deferred web execution is not a completed runtime check.” | The wrapped mixed-direction geometry proof is deferred to the planned Web phase. No Web parity is claimed. (Owner ruling 2026-12-14.) |
| Web 54 — mixed-text hit testing after tabs | **OPEN · WEB PHASE** | [IMPLEMENTATION-PLAN.md:775](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/IMPLEMENTATION-PLAN.md#L775) — “PC-9 verifies the native portions independently. The deferred proof remains **OWED**.” [R-PLAN.md:175](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/R-PLAN.md#L175) — “Prove platform parity for in-scope builds.” | The mixed-text hit-testing proof is deferred to the planned Web phase. No Web parity is claimed. (Owner ruling 2026-12-14.) |
| Legacy Block fixture and replay | **OPEN WHERE ACTIVE COVERAGE IS UNPROVEN** | [IMPLEMENTATION-PLAN.md:687](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/IMPLEMENTATION-PLAN.md#L687) — “The source-release gate excludes the fixture. A later deferred release gate still invokes the check.” [verify-release.sh:199–201](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/scripts/verify-release.sh#L199-L201) — `python3 scripts/apply_block_stack_symbol_patch.py --verify`. [R-PLAN.md:175](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/R-PLAN.md#L175) — “disable replay for all migrated packages and check no patch applies twice.” | Require proof for anything still active on foundation. The historical Block replay remains a separate release check. (Owner ruling 2026-12-14.) |
| D5 frozen audit residual | **OPEN WHERE ACTIVE COVERAGE IS UNPROVEN** | [PATCH-AUDIT-RESIDUAL.md:3](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/latest/PATCH-AUDIT-RESIDUAL.md#L3) — “The approval preserves the audit result and every accepted gate.” [R-PLAN.md:175](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/R-PLAN.md#L175) — “every active item has a passing test on the latest Fast and Kit base, and zero items are unverified.” | Require proof for anything still active on foundation. The D5 audit finding remains recorded. (Owner ruling 2026-12-14.) |
| Apple standalone test lock | **SEPARATELY TRACKED** | [LEDGER.md:2434](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/latest/LEDGER.md#L2434) — “The Apple standalone lock is out of sync with the vendor tree (known example: anyhow 1.0.105 locked vs 1.0.104 vendored). Full resolution was not checked.” [R-PLAN.md:175](https://github.com/abouzoubaa/rustui2/blob/1b1f86d24c9d95100cc6c52a640b6512cfb50798/docs/stage-r/R-PLAN.md#L175) — “Verify vendor origins, counts and checksums”. | The lock blocks acceptance only when an in-scope check uses it. (Owner ruling 2026-12-14.) |

## PR 40 owner decisions

**Corrected option A · Adil, 2026-12-15 · PR #40 only · Fast 0.1.20 / Kit 0.12.0.** This supersedes the API-B-6 dispositions below for the saved comparison through `rustui::gpui` and `rustui::gpui_component`.

- **D1-GUIDED** keeps 381 tested source incompatibilities with [migration actions](latest/public-api/PR40-MIGRATION.md). One replacement is compile-verified (EVIDENCED) and 380 suggestions are UNTESTED. Count each IntoElement conflict once. No shims.
- **CARRIED** includes the other 88 D1 tested failures and all 51 D2 failures (derived, not tested, default PathId/PathVertex). These [139 usages](latest/public-api/PR40-MIGRATION.md#migration-guidance-owed-carried-open-for-r-latest-v) retain their IDs and failure evidence. Migration guidance is owed for each. Together with 109 originally OPEN usages they make **248 carried usages**.
- **D3** keeps [three separate silent-switch notes](latest/public-api/PR40-MIGRATION.md#silent-switches) for `text_scale_factor`, `as_bool` and `row_count`. The three untested actions are separate from D1. Compiler resolution changed. API-B-5 found zero affected RustUI callers. No renames or runtime-equivalence claim.

The [742 usages](latest/public-api/PR40-MAPPING.md#api-b-7-corrected-option-a) also include 110 other passes with no decision. Count the 78 report-row proofs separately. The [248 usages and 267 addition groups](latest/KNOWN-FAILURES.md#pr-40-unverified-api-blockers) remain OPEN, UNVERIFIED and **block closing R-LATEST-V**. There is no standing waiver. New or unmatched final-head differences stay OPEN under [IP line 126](IMPLEMENTATION-PLAN.md?plain=1#L126). Chorus is out of scope. PR #40 is on hold. No merge is approved.

### Historical API-B-6 decisions (superseded by corrected option A)

```text
Owner decisions (Adil, 2026-12-15, PR #40 ONLY, Fast 0.1.20 / Kit 0.12.0 upgrade):
D1 — the 469 tested failing usage probes are accepted as source-incompatible changes of rustui::gpui /
     rustui::gpui_component, each with a documented migration action. IntoElement conflicts count once. No shims.
D2 — the 51 derived failures (E0425 on PathId/PathVertex, default configuration) are accepted on the same
     terms, labelled "derived, not tested", recorded separately from D1.
D3 — the 3 silent switches (text_scale_factor, as_bool, row_count) are each documented individually. No
     renames. Compiler-proven switch; 0 affected RustUI callers (API-B-5); runtime impact not proven.
D4 — exception for this PR only: the 109 OPEN usages and the 267 addition groups with no conflict found
     are carried forward as named items, UNVERIFIED, and still block closing R-LATEST-V.
Scope limits: not a general rule; no later PRs; doesn't cover any new or unmatched difference in the
final-head report (those stay OPEN under IP:126). Chorus out of scope. No merge approved; PR #40 on hold.
```
