# Stage R addons

Dec 1, 2026 · Adil Bouzoubaa · Updated Dec 2, 2026 (Parts 0 and 5–8 added); updated Dec 6, 2026 (Part 9 added)

This document combines these parts, with nothing left out:

- **Part 0 — Reading map:** the whole document by priority, by category and by concept, plus the places where parts overlap or disagree.
- **Part 1 — Ticket R-PLAN:** the full ticket that adds feature sub-stages R1–R6 to Stage R of the RustUI roadmap.
- **Part 2 — How the R-PLAN ticket and the rustui2 report fit together:** a cross-reference table, plus notes on order, naming and points to keep consistent.
- **Part 3 — rustui2: building the merged framework:** the full report on the GPUI Fast + GPUI Kit + RustUI merge and the lessons taken from Makepad and Robius.
- **Part 4 — Upstream releases since RustUI's pins:** GPUI Fast 0.1.15–0.1.20 and GPUI Kit 0.10–0.12 (13–30 Nov 2026), and what they change in Stage R.
- **Part 5 — GPU work across Metal, DirectX, Vulkan and wgpu:** how to make GPU work cheaper on every graphics API, how to measure it, and tickets GX-0 to GX-15.
- **Part 6 — xgpui: what RustUI can borrow:** a study of the xgpui GPUI fork (1 Dec 2026), how it compares to RustUI, and nine ideas to borrow, best first.
- **Part 7 — Stage R decisions and backlog from other chats:** how the fork decision was reached, recommended order and exit gates, the R-DOC / R-SYNTAX / R-RENDER backlog, the upstream-to-spec pipeline run in Chorus, the Slint/egui reasoning, and the threading verdict.
- **Part 8 — GPUI Fast on the GPU:** how GPUI Fast paints a frame today (commit `f0a91cf`), where the GPU still does extra work, when its savings switch off, 13 ranked techniques, new 2024–2026 techniques, Liquid Glass and Slug explained, what not to adopt, a suggested order, linked sources and a glossary.

- **Part 9 — GPU architecture refinements and partial presentation:** owned-source audit, Stage G paint/present distinction, retained GPU records, compositor tiles, Metal corrections, native text, platform charter and measurement crosswalk.

Naming: "Stage R" in the ticket and "rustui2" in the report are the same work: GPUI Fast and GPUI Kit merged into RustUI as RustUI-owned code. "The last pre-merge release" in the ticket is "frozen RustUI" in the report.


---

# Part 0 — Reading map: by priority, by category, by concept

Added 2 Dec 2026. This part restructures the document without moving or changing any existing text. Parts keep their numbers, because the text cross-references them ("Part 3 §4b", "section 5.8b"). Use the three maps below to read the document by priority, by category or by concept. The last section lists places where parts overlap or disagree, so nothing is decided twice.

## 0.1 By priority (what comes first)

| Priority | What | Where |
| --- | --- | --- |
| **P0 — Before Stage R** | Finish Stage P; release v0.6.0 with the performance playbook; build the upstream-to-spec pipeline | 7.2, 7.4; Part 4 (inputs for the first sync); Part 6 item 3 (`release-sync` example) |
| **P1 — Measurement foundation** (can start now; measurement only) | GPU time and power per frame; count-based benches; warm headless bench (exists); main-lag meter and slow-frame detection (T0) | 5.12, GX-0; Part 8 ranked row 1 and order step 1; 6.3 item 4; 7.3; Part 3 §4b T0, 7.6 |
| **P2 — R0 pure merge** | Fork from the pinned 0.1.14 / 0.9.1, merge crate by crate, NEUTRAL vs v0.6.0 everywhere, keep platform code, fork lightly | Part 1 rule 1; Part 2; Part 3 §4 steps 1–4, E0; Part 4 §4 (merge base); 7.2 exit gates |
| **P3 — Biggest wins after R0** | R-DOC (no whole-document copies); command identity + cached layers → G2-8d early damage; paint only what changed (back buffer, buffer age, compositor tiles); R1 debug overlay | 7.3; 6.3 items 1–2; 5.3d–e, GX-2/3; Part 8 ranked rows 2–3, new technique 1, order steps 3–4; Part 1 R1 |
| **P4 — Cheap GPU wins** | Lower frame rate for small animations; Private compressed atlases; scene clean-up pass; instance-struct diet | Part 8 order step 2; 5.10; 5.4e, GX-8; 5.4d, GX-6 |
| **P5 — macOS 27 look, before or with Stage B** | Depth for every shape + opaque segments for rounded boxes; cheaper shadows; then Stage B; system glass (NSGlassEffectView) for chrome | Part 8 ranked row 4, order step 5, ranked row 11; 5.3a–c, GX-4/5; 7.2 (R before B) |
| **P6 — Latency** | CAMetalDisplayLink deadlines / late latching (G5); display-link comparison (E3); drawable count; render thread only if T0 proves the need | Part 8 ranked row 5, order step 6; Part 3 E3, §4b; Part 4 (0.1.20 frame scheduling); 5.5, GX-9; 7.6 |
| **P7 — Feature sub-stages** | R2 reactive properties (gated), R3 bindings, R4 theme hot reload, R5 AccessKit, R6 software fallback | Part 1; 7.5; Part 2 |
| **P8 — Editor and text** | R-SYNTAX, R-RENDER; hybrid CoreText + SDF; GPU SDF generation; Slug / HarfBuzz GPU text for zoom and big fonts; shaping fast paths and SIMD UTF-16 | 7.3; Part 3 §4c, §5, E7–E9; 5.8b, GX-13–15; Part 8 ranked row 10, new techniques "Text from outlines", order step 9 |
| **P9 — Structural renderer work (fork only)** | GPU-kept shape data; mesh-shader text runs; one-draw GPU binning; Rive-style paths; specialized shaders; fewer batch breaks; Metal 4; threading T1–T8 | Part 8 ranked rows 6–9, 12, order steps 7–8; 5.6, 5.7; Part 3 §4b |
| **P10 — Platform ports** | Windows `Present1` dirty/scroll rects, flip model; Linux damage present, power mode; device-loss recovery; WARP / lavapipe / vello_cpu; per-platform workgroup sizes; Arabic RTL | 5.3e, 5.13 port items, 5.8a; R6 (Part 1); 6.3 items 6, 8; Part 8 ranked row 13; Part 4 (Kit RTL) |
| **Conditional / later** | Blur pyramid, lower shading rate under blur, immutable instance blocks, Fenwick index, Robius services, live preview, remote inspection | Part 3 §3, §3b, E11–E14; Part 8 new techniques; 5.8 |
| **Do not adopt** | Splash runtime, turtle layout, full Makepad renderer, egui immediate mode, full Vello renderer, MetalFX interpolation, MSAA, indirect command buffers, linear-light blending by default, wide-gamut and custom shader pipeline for now, tile diffing for damage | Part 3 §3b "Don't borrow"; 7.5; Part 8 "What not to adopt"; 6.4; 5.8a |

**Dec 6 priority refinement (Part 9):** after R-LATEST-V and subject to existing dependencies, measure first, audit paint/presentation and retained instance uploads, test small qualified improvements, then conditional structural experiments. This refines rather than replaces the order above; platform implementation deferrals remain.

## 0.2 By category

| Category | Where |
| --- | --- |
| Decisions, order and rules | 7.1, 7.2; Part 1 §1 (hard rules); Part 2 (order between tracks); Part 3 §4 (moving to rustui2) |
| The merge itself (R0) | Part 1 rule 1; Part 3 §4; Part 4 §4; 7.2 |
| Upstream tracking | Part 4; 7.4; Part 6 item 3; Part 8 "Context: where upstream GPUI is going" |
| Feature sub-stages R1–R6 | Part 1 §3; Part 2; 7.5 |
| Stage R backlog from Stage P | 7.3 |
| CPU work (invalidation, typing, allocation) | Part 3 §4 "Where the room for optimization is", §6 E1 and "Reading the typing profile"; 7.3; 7.5 "Speed reality" |
| GPU work: how GPUI Fast paints today | Part 8 "How one frame reaches the screen", "The shaders", "Where the GPU still does extra work", "When GPUI Fast's savings switch off" |
| GPU work: techniques and tickets | Part 5 (GX-0–GX-15); Part 8 "Better techniques, ranked", "New techniques", "Suggested order" |
| Compute shaders and threadgroups | 5.8, 5.8a, 5.8b |
| Text | Part 3 §4c, §5; 5.8b; Part 8 shaders table, ranked row 10, "Text from outlines", "Mesh shaders for text"; 6.3 item 6 |
| Frame pacing and latency | Part 3 §4b "Display link", E3; Part 4 (0.1.20); 5.5; Part 8 concept 11, ranked row 5; 7.6 |
| Threading | Part 3 §4b (T0–T8); 7.6; Part 8 ranked row 9 |
| Battery and power | 5.10; Part 8 new techniques (compositor tiles, lower frame rate, compressed atlases); 6.3 item 8c |
| Measurement and tools | 5.12; Part 3 §6; 6.3 items 4–5; 7.3 "Measurement tools ready"; Part 8 ranked row 1, order step 1 |
| Theme and Stage B | Part 1 R4; Part 8 ranked row 11, "Lower shading rate where it is blurred", Rio glass example, "Explained further: Native Liquid Glass"; 7.2 |
| Accessibility and agents | Part 1 R5; Part 3 §3b; 7.5 "AccessKit is more than accessibility"; 6.3 item 7 |
| Platform ports and software rendering | Part 1 R6; 5.0 backend table, 5.3e, 5.9, 5.11, 5.13; 6.3 item 8; Part 8 ranked row 13 |
| Studies of other projects | Part 3 (Makepad, Robius); Part 6 (xgpui); 7.5 (Slint, egui); Part 8 (Firefox, Skia, Rive, HarfBuzz, onedraw, Vello) |
| Additional GPU architecture / partial presentation | Part 9 §§9.2–9.12; GX-2/3, P7-02, P7-06, GX-7/8/12, P7-04/05, E3/GX-9, GX-13–15 |

## 0.3 By concept

| Concept | Explained in | Used in |
| --- | --- | --- |
| Damage and partial redraw | Part 8 concept 10; 5.1 | 5.3d (strategies A/B/C), 5.3e, GX-2/3; Part 8 ranked rows 2–3; 6.3 items 1–2; G2-8d |
| Opaque vs blended, depth buffer, hidden-surface removal | Part 8 concepts 3–5 | 5.3a–b, GX-4/5; Part 8 frame steps 5–7, ranked row 4, "Depth for every draw" |
| Tile-based GPUs (TBDR), load/store, memoryless | Part 8 concept 5; 5.2 | 5.4a–c, GX-7; Part 8 frame step 5 |
| SDF and analytic coverage | Part 8 concept 6 | Part 8 shaders table; 5.3b; Part 3 §4c; 5.8b |
| Slug (text and paths from curves) | Part 8 "Explained further: What Slug is" | Part 8 shaders table (path), ranked row 10, "Text from outlines"; Part 3 §3b caution, §4c |
| Liquid Glass (system glass) | Part 8 "Explained further: Native Liquid Glass" | Part 8 ranked row 11, Rio example; Stage B |
| Any GPU term | Part 8 Glossary | Whole document |
| Instances and uploads | Part 8 concept 7 | 5.4d, GX-6; Part 8 ranked row 6, "Mesh shaders for text"; Part 3 §5 (instance upload) |
| Atlases and texture storage | Part 8 concept 8 | 5.4e–f, GX-8; Part 8 "Compressed atlases"; Part 3 §4c |
| Drawables, compositor, direct-to-display | Part 8 concept 9 | 5.5; Part 8 frame step 8, new technique 1, "What not to adopt" (two drawables) |
| Display link, deadline, latency | Part 8 concept 11 | Part 3 §4b; Part 4; 5.5; Part 8 ranked row 5; 7.6 |
| Retained vs immediate mode | Part 8 concept 12; 7.5 | Part 8 "When GPUI Fast's savings switch off"; R2 |
| Threadgroups and hardware group width | 5.8a | 5.8, 5.8b, GX-11, GX-15 |
| Paired measurements (five pairs) | Part 1 rule 4; Part 3 §6 | Every ticket; 5.12; Part 8 "Suggested order" |
| Paint vs present vs scanout; compositor ownership | Part 9 §§9.2, 9.5 | GX-2/3, P7-02; do not reimplement Stage G |
| GPU-resident damage-proportional records | Part 9 §9.4 | G2-8d-0, GX-6, P7-06 |
| Native fast paths and six-platform measurement charter | Part 9 §§9.1, 9.10 | Existing platform roadmap; deferred ports documented only |

## 0.4 Overlaps and disagreements between parts

These notes connect the parts. They don't change the text; where a choice is needed, the owner decides.

| # | Topic | What the parts say | How to read them together |
| --- | --- | --- | --- |
| 1 | Which GPUI Fast is described | Part 8 reads GPUI Fast at commit `f0a91cf` (1 Dec 2026). RustUI is pinned to 0.1.14 (Part 4); Part 3 read RustUI's own code | Part 8 describes **upstream today**, not necessarily RustUI's copy. Before acting on a Part 8 gap, check it in RustUI's code (same rule as Part 1 rule 6) |
| 2 | Display link | Part 3: RustUI uses `CVDisplayLink`. Part 4: 0.1.20 replaced CAMetalDisplayLink with CADisplayLink. Part 8 frame step 1: `f0a91cf` uses the view's CADisplayLink on macOS 14+, CVDisplayLink below. Part 8 ranked row 5 recommends CAMetalDisplayLink deadlines | Consistent history: upstream moved to CADisplayLink. E3 (Part 3) should compare all three: CVDisplayLink, CADisplayLink (upstream, Makepad-style pinned rate) and CAMetalDisplayLink with deadlines |
| 3 | Two vs three drawables | 5.5 and GX-9 propose testing 2 vs 3. Part 8 "What not to adopt": two drawables cause compositor stalls (Apple forums) | Keep 3 as the default. Run GX-9 only as a measured check, and lower latency by drawing later (Part 8 ranked row 5) |
| 4 | Opaque pass and depth | 5.3a proposes an opaque/translucent split; 5.4b proposes memoryless attachments. Part 8 shows GPUI Fast **already** has a front-to-back opaque pass with a memoryless Depth32Float buffer, but only for square, solid, borderless quads | GX-4 and GX-5 mean **widening** the existing path (opaque segments, depth for every draw, Part 8 ranked row 4), not building it. Keep a switch to turn depth off for A/B (Part 8, Skia `fAvoidDepth`) |
| 5 | Partial redraw options | 5.3d: A persistent texture + copy, B Load + scissor, C buffer age. Part 8: option A back buffer (scissor + Load + full copy), option B Core Animation tiles; it notes Stage G may already cover part of this | Part 8 option A = 5.3d A+B; Part 8 option B (compositor tiles) is an extra route. GX-2 (audit what Stage G does) is the same check as Part 8 order step 3. Fullscreen stays Direct in all cases |
| 6 | Software fallback | R6 (Part 1): use the OS driver (WARP / lavapipe); "do NOT write a custom CPU renderer". 7.5: custom renderer replaced by R6. Part 8 ranked row 13: vello_cpu | vello_cpu is a library, not a custom renderer, but experimental. Keep R6 as written; list vello_cpu in R6's code findings as an alternative to evaluate |
| 7 | When GPU tickets run | Part 5: all GX tickets after R0 and after the Part 4 renderer comparison. Part 8 order: steps 1–7 can run before R (some before or with Stage B); step 8 is fork-only | Measurement (GX-0 = Part 8 step 1) can run any time. Steps that change renderer code follow the R-before-or-after decision in 7.2; under the current recommendation they run after R0 |
| 8 | Slug | Part 3 §3b cautions: check Slug's patent and licence status. Part 8 sources: Slug algorithm now in the public domain (Mar 2026); Part 8 "Explained further": dedicated to the public domain effective 17 March 2026 | Part 8 answers the caution. Confirm it before shipping Slug-based text |
| 9 | Small-animation frame rate | 5.10 and Part 8: let caret and spinner run at 30 Hz or less. Part 3 E3: Makepad pins the link at the panel maximum to avoid a 30 Hz throttle | Not a conflict: pin the rate during drag and scroll; lower it for slow animations. Measure both in E3 |
| 10 | Atlas storage | 5.4e and GX-8: Private atlases. Part 8: atlases are Shared today; "Compressed atlases" | Same idea; GX-8 is that ticket |
| 11 | Render thread | Part 3 §4b T3, 7.6 (only if T0 proves the need), Part 8 ranked row 9 | Same item; 7.6's condition applies |

**Part 9 superseding clarifications:** macOS drawable buffer age is not a guaranteed public contract; Stage G already conditionally partial-paints RustUI; tile shaders do not expose discard_tile or a dirty input mask; memoryless is single-pass; half precision and batching are measured choices, not mandates. Original historical text remains. See §9.12 for the full ticket crosswalk.

### Part 5 tickets ↔ Part 8 rows

| Part 5 | Part 8 | Note |
| --- | --- | --- |
| GX-0 | Ranked row 1, order step 1 | Same work; Part 8 adds the scene list (caret, spinner, streaming table, drag, scroll; fullscreen and windowed) |
| GX-1 | — | R1 overlay mode; no Part 8 equivalent |
| GX-2, GX-3 | Ranked rows 2–3; new technique 1; order steps 3–4 | Part 8 adds compositor tiles |
| GX-4, GX-5 | Ranked row 4; "Depth for every draw"; order step 5 | Part 8 adds images with no alpha to the opaque path, and sorting opaque draws |
| GX-6 | Ranked row 6; "Mesh shaders for text" | Part 8 goes further: keep shape data on the GPU |
| GX-7 | Frame step 5 (depth already memoryless) | Audit the remaining passes |
| GX-8 | "Compressed atlases" | Same |
| GX-9 | Ranked row 5; "What not to adopt" (two drawables) | See note 3 |
| GX-10 | Ranked row 12 (Metal 4) | Related: both cut encode and setup cost |
| GX-11, GX-13–15 | Ranked row 10; "Text from outlines" | Compute and text paths |
| GX-12 | Ranked row 7 | Both reduce per-pixel shader cost |
| 5.6.3 (bind once, index many) | Ranked row 8 | Same idea |
| 5.10 | "Lower frame rate per animation" | Same idea |
| — | Scene optimizer; onedraw; Rive paths; rasterization rate map; NSGlassEffectView; HarfBuzz GPU; vello_cpu | New in Part 8 |

---

# Part 1 — Ticket R-PLAN

| Field | Value |
| --- | --- |
| Ticket | R-PLAN — Add Stage R feature sub-stages (R1–R6) to the RustUI roadmap |
| Type | Documentation only. Do NOT change any code, Cargo.toml, build script, or test. |
| Branch | `docs/stage-r-features` (one branch, one PR) |
| Time limit | 2 hours. If you cannot finish, stop, commit what is done, and report what is missing. |

## 0. Context (read first, do not skip)

Stage R = fork GPUI Fast and GPUI Kit and merge them into RustUI as RustUI-owned code (no patches, no hooks). After Stage R, RustUI owns all rendering, layout, element and widget code, so features that today would need patches become normal code changes.

This ticket adds 6 features to Stage R as sub-stages that run AFTER the merge:

| Sub-stage | Content |
| --- | --- |
| R0 | Pure fork + merge (already planned — see rule 1) |
| R1 | Debug overlay |
| R2 | Fine-grained reactive properties (gated by a profiling check) |
| R3 | `Binding<T>` two-way binding helpers |
| R4 | Theme hot reload (dev) + compile-time theme (release) |
| R5 | AccessKit integration + `rustui-tools a11y-dump` |
| R6 | Software rendering fallback for Windows and Linux (WARP / lavapipe) |

Order R1 → R6 is fixed. R1 comes first because it is the tool used to verify R2–R6.

## 1. Hard rules for the plan you write

1. R0 stays a PURE merge. Write this explicitly in the roadmap: **"R0 adds no features. R0 is done only when paired measurements on all existing scenarios show NEUTRAL (or GAIN) vs the last pre-merge release."** If R0 tickets already exist in `docs/ROADMAP.md`, do not change them. If none exist, add one placeholder line for R0 and do not detail it.
2. No R1–R6 work may start before R0 is done.
3. Every R ticket you list must fit the existing ticket rules: max 2 hours, one branch + one PR. UI tickets need side-by-side screenshots (RustUI vs reference, light and dark) plus owner visual approval — Codex never self-approves visuals.
4. Every feature that can touch frame time must list its paired-measurement check (5 matched off/on pairs, verdicts GAIN / NEUTRAL / REGRESSION / INCONCLUSIVE). A REGRESSION blocks merge of that ticket.
5. Debug-only features (R1, R4 dev mode) must be compiled out of release builds by a cargo feature. "Off at runtime" is not enough for release.
6. Do not guess what the code contains. For every "check the code" item below, look in the repo and write the finding in the spec (file path + what you found). If you cannot find it, write "NOT FOUND" — do not invent.
7. Keep all platform code. Nothing in this plan deletes Windows or Linux code.

## 2. Files to create / edit

| Action | File | What |
| --- | --- | --- |
| EDIT | `docs/ROADMAP.md` | In the Stage R section, add sub-stages R0–R6 with one-paragraph summaries, the fixed order, the "R0 pure merge" rule, and the full ticket list (IDs below). |
| CREATE | `docs/stage-r/R1-debug-overlay.md` | R1 spec |
| CREATE | `docs/stage-r/R2-reactive-properties.md` | R2 spec |
| CREATE | `docs/stage-r/R3-binding-helpers.md` | R3 spec |
| CREATE | `docs/stage-r/R4-theme-hot-reload.md` | R4 spec |
| CREATE | `docs/stage-r/R5-accesskit.md` | R5 spec |
| CREATE | `docs/stage-r/R6-software-fallback.md` | R6 spec |

Each spec file uses exactly these sections:

```
## Goal (2–3 sentences, plain English)
## Why it matters for RustUI / Chorus
## Code findings (what exists today in the merged code — rule 6)
## Design
## Cost rules (per-frame cost, release-build cost)
## Tickets (ID, title, scope, done criteria — each ≤ 2h)
## Measurements (paired checks required)
## Owner checks (things only the owner can verify)
## Out of scope
```

## 3. Feature specs — content to write

### R1 — Debug overlay

**Goal:** a layer drawn on top of the running app that shows what the engine does, live.

**Toggle:** Cmd+Shift+D (check the code for shortcut conflicts; if taken, propose another and write it down).

**Cargo feature:** `debug-overlay`. Not in release builds. When the feature is compiled in but the overlay is off: one branch per frame, nothing else.

**Modes** (each can be toggled separately):

- **a. Repaint flashing** — every redrawn region flashes a semi-transparent color for ~150 ms. Source of truth: the damage regions Stage G actually submitted (not the view tree). Full-window redraws flash a different color so they stand out.
- **b. Frame HUD** — corner panel: frame time, FPS, split into render / layout / prepaint / paint / GPU submit. A red bar marks frames over one refresh interval (16.67 ms at 60 Hz, 8.33 ms at 120 Hz — read the real display rate). Keep the last 120 frames as a mini graph.
- **c. Redraw reasons** — per frame: which entities/views called `notify()`, how many times, and from which call site (`#[track_caller]` location). Sorted by count.
- **d. Counters** — draw calls, quads, text runs, atlas uploads, damage rect count + area.
- **e. Layout boxes** — outline every element with size and padding. Check the code for the existing GPUI inspector: if it already does this, REUSE it and write that down.
- **f. Hover inspector** — element type, ID, theme tokens used, accessibility node (once R5 exists; until then show "n/a").

**Tickets:**

| ID | Title |
| --- | --- |
| R1-1 | Overlay layer + toggle + cargo feature + HUD (mode b) |
| R1-2 | Repaint flashing (mode a) wired to Stage G damage output |
| R1-3 | Redraw reasons (mode c) + counters (mode d) |
| R1-4 | Layout boxes + hover inspector (modes e, f) — reuse existing inspector if present |

**Measurements:** build with feature off vs current → must be NEUTRAL (proves zero cost).

**Rule to write in the spec:** never take performance measurements with the overlay ON.

**Owner checks:** visual approval of overlay look; confirm flashing matches expectations during drag, scroll, typing.

### R2 — Fine-grained reactive properties

**Goal:** when one value changes (a number, a color, a text), update only the element that uses it — no full view `render()`, and no layout if the size did not change.

**GATE (first ticket, mandatory): R2-0 Profiling check.**

- Profile 4 scenarios: scroll, drag, typing, log append (append-only panel).
- Measure the share of frame time spent in `render()` + layout.
- Write the result table in the spec.
- Rule: if `render()` + layout is under 20% of frame time in ALL 4 scenarios → R2 is marked "DEFERRED — low potential" and R2-1+ tickets are not started. Owner decides after.

**Design** (write it out):

- `Signal<T>` type: value stored in a slotmap (no hashing), version counter.
- Elements can bind a style property or text to a Signal instead of a plain value.
- Setting a Signal marks only bound elements dirty, with a dirty kind:
    - `PaintOnly` (color, opacity, text with same measured size)
    - `Layout` (size may change → relayout that subtree only)
- `PaintOnly` changes feed their element bounds directly into Stage G as damage rects (this is the main win: exact damage without diffing).
- Coexists with `notify()`: `notify()` still works everywhere. Signals are opt-in.
- No per-frame allocation. Dirty list is a reused `Vec`, cleared each frame.

**Example to include in the spec:** a status-bar counter bound to `Signal<u32>`; setting it redraws only the counter's rectangle; the rest of the view does not `render()`.

**Tickets:**

| ID | Title |
| --- | --- |
| R2-0 | Profiling gate (above) |
| R2-1 | `Signal<T>` core + dirty tracking (no element integration yet) + unit tests |
| R2-2 | Bind text + color + opacity; `PaintOnly` path into Stage G damage |
| R2-3 | Layout-dirty path (subtree relayout) |
| R2-4 | Convert one real Chorus/UI Studio hot spot (status counter or log line count) |

**Measurements:** R2-2, R2-3, R2-4 each need paired checks on the 4 gate scenarios. Use R1 repaint flashing to confirm only the bound element redraws (screenshot in PR).

### R3 — `Binding<T>` helpers

**Goal:** wire a control to state in one line. Today: create entity, subscribe, write, call `cx.notify()`. Target: `checkbox(binding)`.

**Design:**

- `Binding<T>` = handle to state + getter + setter (a "lens"). Setter writes the value and calls `notify()` exactly once.
- If R2 is active, Binding can also target a `Signal<T>` (then no `notify()`, `PaintOnly`).
- Helpers for: checkbox, switch/toggle, slider, text input, select/dropdown.
- No per-frame allocation (closures stored once, not rebuilt every render if avoidable — check the code and document what is possible).

The spec must include a before/after code example for a checkbox and a slider.

**Tickets:**

| ID | Title |
| --- | --- |
| R3-1 | `Binding<T>` core + checkbox + switch |
| R3-2 | slider + text input + select |
| R3-3 | Convert 3 existing call sites in RustUI examples to show the reduction |

**Measurements:** R3-3 paired check (expect NEUTRAL).

**Owner checks:** API approval before R3-2 starts.

### R4 — Theme hot reload

**Goal:** change a theme value, save the file, see it in the running app in under 1 second, without restart and without losing screen state. Release builds read no theme file.

**Scope:** THEME DATA ONLY (colors, fonts, spacing, radius, shadows). Not Rust UI code.

**Design:**

- One theme struct, same in both modes. Only how it is filled changes.
- Dev mode (cargo feature `hot-reload`): read theme file at startup; watch it (`notify` crate); debounce 100 ms; parse OFF the main thread; swap the theme on the next frame; trigger one full repaint. If the file is invalid: keep the old theme, log the error with line/column, show it in the R1 HUD if present.
- Release mode (feature off): `build.rs` reads the theme JSON at compile time and generates Rust constants. Zero file access, zero parsing at startup.
- Test: generated constants == parsed file (same values), run in `check.sh`.
- Work happens once per file change, never per frame.
- Must apply to the current theme file (`macos27.json`). Write in the spec: when the Stage B theme engine lands, it must use this same loading path.

**Tickets:**

| ID | Title |
| --- | --- |
| R4-1 | `build.rs` codegen for release + equality test |
| R4-2 | Dev watcher + off-thread parse + swap + error handling |

**Measurements:** startup time paired check, release build (expect NEUTRAL or GAIN).

**Owner checks:** edit a radius/color live and confirm update < 1 s.

### R5 — AccessKit

**Goal:** RustUI exposes a tree of UI nodes (role, name, bounds, state, actions) to the OS.

**Uses:** VoiceOver / Voice Control / Full Keyboard Access; automated UI tests by name instead of pixels; AI agents operating Chorus; tree diffs between versions.

**Design:**

- Crates: `accesskit` + `accesskit_macos` (macOS now). Keep the Windows and Linux adapters in the plan, wired behind `cfg`, tested in their platform stages.
- Each element adds its node during prepaint/paint. `NodeId` derived from the stable element id (must be stable across frames).
- Send incremental `TreeUpdate` with ONLY changed nodes.
- Lazy: adapter stays inactive until an assistive tool requests the tree (check how `accesskit_macos` activates and document it).
- Actions routed back into RustUI: Click, Focus, SetValue, Increment/Decrement.
- Focus changes reported to AccessKit.

**First widgets (R5-2):** button, text field, checkbox, list item, label. Others later, a few per ticket, listed in the spec.

**Tool:** `rustui-tools a11y-dump` — prints the current tree as indented text and as JSON (role, name, bounds, state). Stable output order so two dumps can be diffed.

**Tickets:**

| ID | Title |
| --- | --- |
| R5-1 | AccessKit plumbing + lazy activation + incremental updates |
| R5-2 | 5 core widgets with role/name/state/actions |
| R5-3 | `rustui-tools a11y-dump` (text + JSON, diffable) |
| R5-4+ | Remaining GPUI Kit widgets, max ~4 widgets per ticket (list them all) |

**Measurements:** paired check with VoiceOver OFF (must be NEUTRAL) and with VoiceOver ON (record cost; REGRESSION allowed only if owner approves, written in PR).

**Owner checks:** VoiceOver reads "Run, button" etc.; macOS Accessibility Inspector shows correct tree.

### R6 — Software rendering fallback

**Goal:** RustUI still opens and works on Windows/Linux machines without a usable GPU (virtual machines, remote desktops, servers, broken drivers). Do NOT write a custom CPU renderer. Use the software driver the OS already provides.

**Code findings first:** list which renderer backend the merged code uses on Windows and on Linux (DirectX 11? Vulkan via blade? wgpu?) with file paths.

**Design per backend** (write only the ones that match the findings):

- Windows DirectX 11: if hardware device creation fails or only the "Microsoft Basic Render Driver" exists, create the device with the WARP adapter (`D3D_DRIVER_TYPE_WARP` / `IDXGIFactory4::EnumWarpAdapter`).
- Linux Vulkan: if no hardware device exists, accept a CPU device (`VK_PHYSICAL_DEVICE_TYPE_CPU` — Mesa lavapipe/llvmpipe).
- If wgpu: request adapter with `force_fallback_adapter = true` on failure.
- Log one clear warning: "No GPU found — using software rendering (slower)."
- Expose `is_software_rendering()` so the app can lower effects (e.g. disable blur/shadows) — document which effects to lower.
- Write in the spec: Stage G damage tracking matters most here, because fewer redrawn pixels = much less CPU work.

**Tickets:**

| ID | Title |
| --- | --- |
| R6-1 | Windows WARP fallback + warning + `is_software_rendering()` |
| R6-2 | Linux lavapipe fallback + warning |
| R6-3 | Effect lowering when software rendering is active |

**Done criteria:** app launches and is usable in a Windows VM with no GPU passthrough and in a Linux VM using lavapipe. If no VM is available to you: STOP and report — do not mark done without the VM test.

**Measurements:** frame time on software path recorded (no pass/fail), plus paired check on macOS proving NEUTRAL (R6 must not touch the macOS path).

## 4. Done criteria for this ticket

- `docs/ROADMAP.md` Stage R section updated (R0–R6, order, rules, full ticket list).
- 6 spec files created with all required sections filled.
- Every "Code findings" section has real file paths or "NOT FOUND".
- No code changes in the diff (docs only). Verify with `git diff --stat`.
- PR opened from `docs/stage-r-features`.

## 5. Report format (reply with exactly this)

1. PR link + branch
2. `git diff --stat` output
3. Code findings summary (one line per feature: what exists, what is NOT FOUND)
4. Any rule you could not follow and why
5. Open questions for the owner (max 5)

---

# Part 2 — How the R-PLAN ticket and the rustui2 report fit together

The ticket's sub-stages and the report's plans are separate tracks that touch the same code. This table shows where each R item connects to Part 3, so the two never contradict each other.

| R item | Related parts of the report (Part 3) | How they connect |
| --- | --- | --- |
| R0 Pure merge | §4 "What goes into rustui2", "Moving from RustUI to rustui2" steps 1–4; §6 E0 | Same rule in both: the merge adds no features and must be NEUTRAL against frozen RustUI (the last pre-merge release) in all bench scenes before anything else starts. Approved patches become plain code; Linux, Windows, web and wgpu code is kept. |
| R1 Debug overlay | §4b T0 (main-lag meter, input delay) and T8 (watchdogs); §3b "Remote UI interface and Storybook"; §6 E1 profiling | The HUD's render / layout / prepaint / paint / submit split is the same split as the "layer tax" check in §4. R1's counters and redraw reasons help read the typing profile (E1). Watchdogs (T8) log stalls; the overlay shows them live. |
| R2 Reactive properties | §4 "Where the room for optimization is" (one invalidation system); §6 E1 and "Reading the typing profile" | R2-0's 20% gate is the same question as the report's "layer tax" check: if `render()` + layout are small, the merge's invalidation win is small too. `PaintOnly` damage rects feed Stage G directly. |
| R3 `Binding<T>` | §4 "one copy of component state" | Not covered by the report. It fits the merge goal of removing duplicate state between RustUI and Kit components. |
| R4 Theme hot reload | §3b "Splash live editing" → dev-only preview (spec tiers H1/H2); §3 "Fast dev build profile"; Master Specification Appendix A (AOT-native theme fast path) | Same split as the report: live editing only in dev builds, compiled data in release. R4 covers theme data; the report's live preview covers values and structure in `preview/composition.rs`. |
| R5 AccessKit | §1 Accessibility row; §3 "Remote UI inspection" (Adopt); §3b "One accessibility tree for screen readers, tests and agents"; §4b T5 (accessibility snapshots) | `rustui-tools a11y-dump` is the report's "agents and tests read the live tree" idea. Once the threading plan moves the app off the main thread (T4/T5), macOS accessibility questions must be answered from a snapshot the app thread publishes. |
| R6 Software fallback | §4 "Shared core, per-platform backends"; Costs; §1 Platform layer | Matches the rule to keep all platform code and give each OS its own backend. Stage G damage tracking matters most on the software path. |

Order between the tracks:

1. **R0 first, alone.** It is the same work as report §4 steps 1–4 and E0.
2. **After R0:** R1 → R6 in the ticket's fixed order. The report's experiments (E1–E14) and threading stages (T0–T8) can run alongside them, with T0 and E1 early because they also guide R2-0.
3. **Measurements:** both use the same five-pair rule (GAIN / NEUTRAL / REGRESSION / INCONCLUSIVE), and a REGRESSION blocks a merge. Never measure with the R1 overlay on.

Points to keep consistent:

- **R1 hotkey vs the threading plan:** once T4 moves the app to its own thread, the overlay toggle and HUD run on the app thread; the main-thread menu or shortcut handling only sends the toggle command.
- **R4 file watching vs the task pool:** R4's off-main-thread parse should use the two-lane task pool from §4b (T7) once it exists.
- **R5 activation vs snapshots:** when the app thread is separate (T4), lazy AccessKit activation still starts on the main thread, which then reads the app thread's published tree.
- **R6 vs effect lowering in the report:** the report's blur-pyramid idea (§3b) and SDF text work (§4c) should also check `is_software_rendering()`.

---

# Part 3 — rustui2: building the merged framework


## Summary

Verdict: build **rustui2**, a new repo where GPUI, GPUI Kit and RustUI are merged into one framework, with RustUI's approved patches turned into normal code. RustUI is frozen as a fallback; at MVP it becomes `rustui0` and rustui2 takes the name `rustui`. Every change in rustui2 is still proven with the five-pair rule against frozen RustUI. From Makepad, borrow its threading model, CPU-side caches and developer tools, and use its distance-field text only in a hybrid with CoreText. From Robius, take the native-service crates. Inline assembly is allowed, but only where an intrinsics version has already won and `asm!` beats it again.

What I studied: Makepad `main` at commit `506ec05` (31 Oct 2026), Robrix `87385e1` (14 Nov), the Robius monorepo `729692c` (12 Nov), Zed's upstream GPUI `f4fe0be` (22 Nov), RustUI `g-integration` at `eb950f97` (21 Nov, includes PX-2 latency work) and `main` at `2160ef0b`, plus the *RustUI Unified Master Specification* (22 Nov 2026).

Top findings:

- **Makepad limits CPU work, not GPU work.** `redraw_area()` only queues a retained draw list to be re-recorded; the Metal backend still re-encodes the whole window pass with per-draw scissors. There is no framebuffer damage tracking. Your Stage G covers ground Makepad does not.
- **Makepad uses no SIMD in its UI hot paths.** Its speed comes from instanced quads, retained draw lists, caches with byte budgets, and cheap hashing. SIMD and `asm!` appear only in compression, AI kernels and one FPCR register access.
- **Your own data points away from SIMD.** In the PX-2 run, drag spends about half of process CPU in the kernel (5.5 s system of 11.0 s total), and typing spends \~13.9 ms CPU per present while draw + present is only \~0.83 ms. The big costs sit outside pixel loops.
- **Makepad's text path conflicts with your fidelity contract.** It renders glyphs from SDF/MSDF atlases with its own shaper, not CoreText. The Master Specification requires certified visual match to AppKit; GPUI's CoreText rasterizer is the right base.
- **Three ideas are worth adopting soon:** Robrix-style scroll anchors, Makepad's display link pinned to the panel's maximum rate (a suspect for hover and drag missing 120 Hz), and a dev-only live preview that edits values and structure without Cargo (your spec's H1/H2 tiers).
- **Robius is low-risk to adopt** behind an optional adapter, but most crates are git-only (version 0.3.1) and their callbacks arrive on OS threads.

Scope: macOS on Apple Silicon first. Web/Wasm is out of scope, as asked.

## 1. Makepad: how it actually works

Makepad is a GPU-first, mostly self-contained engine: its own script/design language (Splash), shader compiler, text stack, layout, a11y tree and platform layer. Its main speed lever is **not re-recording UI that did not change**; the GPU still redraws the whole window each frame it paints.

| Area | How it works, in simple words | Source |
| --- | --- | --- |
| Redraw limiting | `redraw_area(area)` finds the area's retained draw list and queues it for the next draw. During drawing, a view whose list is not queued and already has items is skipped (`begin_maybe` returns early). So only changed lists are re-recorded on the CPU. | [cx\_api.rs L2472](https://github.com/makepad/makepad/blob/506ec05/platform/src/cx_api.rs#L2472), [draw\_list\_2d.rs L129](https://github.com/makepad/makepad/blob/506ec05/draw/src/draw_list_2d.rs#L129) |
| GPU submission | One walk of the draw tree per pass writes commands for the HAL; the Metal backend encodes every draw of the pass, with a scissor per draw call. No dirty-rectangle present. It commits a command buffer about every 2 ms of encoding so the GPU is not left waiting. | [frame\_build.rs L1](https://github.com/makepad/makepad/blob/506ec05/platform/src/frame_build.rs#L1), [metal/frame.rs L24, L193](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/backend/apple/metal/frame.rs#L24) |
| Instancing | Almost every widget is drawn by a quad shader. Consecutive draws with the same shader append instances to one draw call; `ManyInstances` batches large runs. Newer code adds immutable, ref-counted instance blocks shared across frames, with one GPU buffer per block. | [draw\_quad.rs](https://github.com/makepad/makepad/blob/506ec05/draw/src/shader/draw_quad.rs), [shared\_instances.rs](https://github.com/makepad/makepad/blob/506ec05/platform/src/shared_instances.rs) |
| View caching | A `View` can be `optimize: DrawList` (retained list) or `Texture` (rendered to an offscreen texture). `cache_bg` renders an expensive background once and redraws it only when its inputs change, or at most `cache_bg_hz` times a second if it animates. | [view.rs L29, L98–116](https://github.com/makepad/makepad/blob/506ec05/widgets/core/src/view.rs#L29) |
| Glass / blur | A window builds its Gaussian blur pyramid only on frames where a glass surface asked for it. Disjoint glass surfaces share one pyramid; a new one is made only when content sits between them in the blur footprint. | [gauss\_view.rs L1–27](https://github.com/makepad/makepad/blob/506ec05/widgets/core/src/gauss_view.rs#L1), [backdrop.rs L1–3](https://github.com/makepad/makepad/blob/506ec05/widgets/core/src/backdrop.rs#L1) |
| Shaders and design language | Widgets and shaders are written in Splash inside `script_mod!` blocks. An in-tree compiler turns shader IR into Metal, HLSL, GLSL, SPIR-V or WGSL. On macOS the generated Metal source is compiled at runtime (`newLibraryWithSource`, sync and async). | [splash.md](https://github.com/makepad/makepad/blob/506ec05/splash.md), [platform/shader/src](https://github.com/makepad/makepad/tree/506ec05/platform/shader/src), [metal/pipeline.rs L294](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/backend/apple/metal/pipeline.rs#L294) |
| Live editing | The hot-reload scanner reads `script_mod!` blocks from Rust files; a DSL edit is re-run and re-applied to live widgets without a Cargo build. `makepad run` also patches compiled Rust functions (its "Relax" toolchain). Studio, a Storybook catalogue and a remote `ui` interface let tools and agents inspect the running UI. | [live\_reload.rs L56, L645](https://github.com/makepad/makepad/blob/506ec05/platform/src/live_reload.rs#L56), [README](https://github.com/makepad/makepad/blob/506ec05/README.md), [docs/agents/app-remote.md](https://github.com/makepad/makepad/blob/506ec05/docs/agents/app-remote.md) |
| Text | In-tree rustybuzz shaping with an LRU shaping cache; a layout cache capped at about 4 MB; glyphs rendered as SDF or MSDF into atlases, and very large glyphs drawn from curves ("Slug"). Pure-LTR text skips the BiDi pass. Not CoreText. | [shaper.rs L31](https://github.com/makepad/makepad/blob/506ec05/draw/src/text/shaper.rs#L31), [layouter.rs L29](https://github.com/makepad/makepad/blob/506ec05/draw/src/text/layouter.rs#L29), [rasterizer.rs](https://github.com/makepad/makepad/blob/506ec05/draw/src/text/rasterizer.rs), [slug\_atlas.rs](https://github.com/makepad/makepad/blob/506ec05/draw/src/text/slug_atlas.rs) |
| Layout | "Turtle" layout: one pass that places children while drawing (Fit / Fill / fixed, flow directions, a grid). No separate layout tree. | [turtle.rs](https://github.com/makepad/makepad/blob/506ec05/draw/src/turtle.rs) |
| Events and input | Widgets get `handle_event`; pointer hits are tested against the `Area` rectangles recorded during the last draw. No separate hit tree to maintain. | [event/finger.rs L1929](https://github.com/makepad/makepad/blob/506ec05/platform/src/event/finger.rs#L1929) |
| Frame pacing | One `NSView` display link per window (macOS 14+). The frame-rate range is pinned to the panel maximum, because an unconstrained link throttles a "static" window to 30 Hz. The link pauses after idle vsyncs; a timer covers occluded windows. | [appkit/app.rs L1320–1366](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/backend/apple/appkit/app.rs#L1320) |
| Memory | Explicit budgets: retained-instance and recording-buffer reservations, layout cache byte cap, a process memory watchdog. All HAL maps use FxHash; the comment says SipHash cost \~4% of main-thread encode samples. | [retained\_instances.rs](https://github.com/makepad/makepad/blob/506ec05/platform/src/retained_instances.rs), [memory\_watchdog.rs](https://github.com/makepad/makepad/blob/506ec05/platform/src/memory_watchdog.rs), [hal/src/lib.rs L12](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/lib.rs#L12) |
| Binary size, compile time | Nearly every dependency is vendored as an in-tree path crate (smallvec, bitflags, zune, rustybuzz…). Release uses incremental builds with LTO off; a comment reports a widget edit rebuild going from 30 s to 11 s on Mac. A separate `small` profile uses `opt-level = 'z'`, full LTO, one codegen unit. No published size numbers. | [Cargo.toml profiles](https://github.com/makepad/makepad/blob/506ec05/Cargo.toml), [platform/Cargo.toml](https://github.com/makepad/makepad/blob/506ec05/platform/Cargo.toml) |
| Platform layer | A HAL crate sits below `Cx`: the app writes fire-and-forget commands once per loop turn; the HAL answers only with events. Backends: Metal + AppKit/UIKit, D3D11, GL, Vulkan, Android. | [hal/src/lib.rs L1–10](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/lib.rs#L1), [backend/apple](https://github.com/makepad/makepad/tree/506ec05/platform/hal/src/backend/apple) |
| Accessibility | Every widget describes itself into one semantic tree per window; screen readers, remote agents and automation all read that same tree. AppKit gets an `NSAccessibility` mirror. | [libs/a11y lib.rs](https://github.com/makepad/makepad/blob/506ec05/libs/a11y/src/lib.rs), [appkit/a11y.rs](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/backend/apple/appkit/a11y.rs) |
| Virtual lists | `PortalList` keeps variable row heights in a Fenwick tree, so "which row is at this scroll offset" is O(log n). | [portal\_list.rs L358](https://github.com/makepad/makepad/blob/506ec05/widgets/core/src/portal_list.rs#L358) |

### Weaknesses and maturity

- **Huge, moving scope.** The repo holds \~9,800 Rust files and \~4.9 M lines, including AI models, maps, music and a window manager. Hard to fork or track.
- **API churn.** The 1.x `live_design!` API was replaced by 2.0's `script_mod!`/Splash. Robrix builds against a personal fork branch, not a release ([Robrix Cargo.toml L17](https://github.com/project-robius/robrix/blob/87385e1/Cargo.toml#L17)).
- **Silent failure modes in Splash.** Its own guide lists widgets that "silently fail", `as int` producing NaN, and layouts that collapse to zero ([splash.md](https://github.com/makepad/makepad/blob/506ec05/splash.md)).
- **No published benchmarks.** The website claims native speed but gives no numbers ([makepad.nl](https://makepad.nl)).
- **Text looks different from AppKit.** SDF/MSDF glyphs have no hinting or LCD treatment; that is fine for a custom look, wrong for a certified macOS match.
- **Runtime shader compile.** Generated Metal source is compiled on the device, which costs startup time and is a design-time-only feature in your spec's terms.

### Threads

Makepad's main thread does not draw the UI: it only runs the AppKit loop. The app (events, widgets, layout, drawing) runs on a `makepad-app` thread; Metal encoding runs on a HAL backend thread; `commit` runs on a submit thread; shader compiles and GPU frees run on an alloc thread. A two-lane task pool keeps long jobs from delaying short ones, and watchdogs report UI stalls and GPU hangs. Full map and the rustui2 adoption plan: section 4b.

Also found: an Animator with visual states, keyframes and transitions ([animator.rs](https://github.com/makepad/makepad/blob/506ec05/widgets/core/src/animator.rs)).

## 2. Robius: what it adds

Robius is not a renderer. It is (a) a set of small native-service crates that work with any Rust UI, and (b) real apps on Makepad that show how to build a complex, async, data-heavy UI. Its rendering and text are Makepad's, so section 1 applies.

### Native-service crates

All live in one workspace, version 0.3.1, consumed by git ([robius Cargo.toml](https://github.com/project-robius/robius/blob/729692c/Cargo.toml), [README](https://github.com/project-robius/robius/blob/729692c/README.md)).

| Crate | macOS backend | Use for RustUI |
| --- | --- | --- |
| robius-theme | `AppleInterfaceStyle` + change notification; no extra deps on macOS | Light/dark signal for the theme resolver (Stage B, spec §05) |
| robius-file-picker | `NSOpenPanel` / `NSSavePanel` via `rfd` | Stage D open/save dialogs |
| robius-open | `NSWorkspace.openURL` | Links, `mailto:`, custom schemes |
| robius-share | `NSSharingServicePicker` | Share sheet |
| robius-directories | Apple standard directories | Settings, caches, logs |
| robius-authentication | `LAContext` (Touch ID + password) | Optional, e.g. protecting secrets in Chorus |
| robius-speech | `SFSpeechRecognizer` + `AVAudioEngine` | Optional dictation |
| robius-location | `CLLocationManager` | Probably not needed |
| robius-web-auth-session | iOS only | Not for macOS |

Threading caveat: the theme callback "runs on whichever thread the system reports changes on" and may fire inside `subscribe` itself, so the app must forward it to the UI thread ([theme lib.rs L15–23](https://github.com/project-robius/robius/blob/729692c/crates/theme/src/lib.rs#L15)). On Android, Robius needs `robius-use-makepad` (or equivalent) for the JNI context ([theme README L73](https://github.com/project-robius/robius/blob/729692c/crates/theme/README.md#L73)); on macOS no glue is needed.

### Robrix: patterns worth copying

Robrix is a Matrix chat client, about 100,000 lines of Rust ([repo](https://github.com/project-robius/robrix/tree/87385e1)).

- **Scroll anchors.** Before applying a timeline update, Robrix records several on-screen items by stable event ID, with their pixel offset from the viewport top, whether they had non-zero height, and how they were laid out. After the update it finds them again and restores the first one that still exists, so the view does not jump when older messages load or groups collapse ([scroll\_anchors.rs](https://github.com/project-robius/robrix/blob/87385e1/src/home/scroll_anchors.rs), used at [room\_screen.rs L1927–2024](https://github.com/project-robius/robrix/blob/87385e1/src/home/room_screen.rs#L1927)).
- **Async boundary.** Network and database work runs on Tokio; results come back to the UI through `Cx::post_action` plus `SignalToUI::set_ui_signal()` (about 250 call sites). This is the same "owner executor" rule your spec §12 requires.
- **Upstream pressure.** Robrix pins a Makepad fork branch and a matrix-sdk fork branch ([Cargo.toml L17, L190](https://github.com/project-robius/robrix/blob/87385e1/Cargo.toml#L17)). A flagship app needing forks is a signal of how much fork maintenance a framework of this type causes.

### Moly

Moly is an LLM client on Makepad and Robius ([moly-ai/moly-ai](https://github.com/moly-ai/moly-ai)). Its reusable part, Moly Kit, wraps the framework-agnostic `aitk` crate in Makepad widgets such as a chat view ([Moly Kit docs](https://moly-ai.github.io/moly-ai)). The pattern to copy is that split: AI state and clients outside the UI crate, thin widgets on top. Chorus can do the same with RustUI.

### Maturity

Useful and actively maintained (commits in November 2026), but pre-1.0, git dependencies only, and coupled to forks in its showcase app.

## 3. Idea-by-idea comparison with RustUI

Of 22 ideas, 7 are worth adopting, 8 worth adapting and 7 to skip. The best value for RustUI is in snappiness and build speed, not raw GPU throughput, because GPUI Fast and Stage G already cover most of the rendering wins. RustUI facts below are from `g-integration` (`eb950f97`). Benefit key: **CPU** = less CPU per frame, **Latency** = input to screen, **Battery** = GPU/energy, **Build** = faster to develop with.

| Idea (from) | What it does | Benefit | Cost to adopt | Verdict | Why |
| --- | --- | --- | --- | --- | --- |
| Scroll anchors (Robrix) | Keep a stable item at the same pixel offset when rows are inserted above or resized | Latency, UX | Low: RustUI-owned list code | Adopt | `KeyedList` already has stable ids but no anchor; Chorus logs and chats need it |
| Pinned display-link rate + idle pause (Makepad) | Pin the frame-rate range to the panel max so a "static" window is not throttled; pause the link when idle | Latency, Battery | Low: one patch in `rustui-gpui-fast-macos` | Adopt | RustUI paces with `CVDisplayLink` and sets no frame-rate range; hover and drag are not yet at true 120 Hz, so rule this out first |
| Precompiled Metal shaders (opposite of Makepad) | Ship a `.metallib` instead of compiling shader source at launch | Launch time | Low: RustUI enables `runtime_shaders` today | Adopt | `build.rs` already supports both paths; measure cold start to first frame |
| Robius native services | File picker, open URL, share, directories, theme signal | Build | Low: optional `rustui-platform-robius` adapter | Adopt | Saves Stage D work; relay callbacks to the GPUI thread |
| Remote UI inspection + catalogue (Makepad Studio / Storybook) | Agents and tests read the live widget tree and act on it | Build | Medium | Adopt | Reuse the AccessKit tree RustUI already builds; dev-only, local socket |
| Fast dev build profile (Makepad) | Release-speed binary with incremental on, LTO off | Build | Low: Cargo profile | Adopt | Makepad reports widget-edit rebuilds 30 s → 11 s; measure yours |
| FxHash on hot maps (Makepad) | Cheap hashing for small integer keys | CPU | Low | Adopt | Makepad measured SipHash at \~4% of encode; audit RustUI-owned maps with a profiler first |
| Live preview without Cargo (Makepad Splash) | Edit values and structure in a running preview | Build | Medium: extend `preview/composition.rs` | Adapt | Allowed only as dev-only H1/H2 tiers in your spec §16; production stays compiled |
| Shaping fast paths (Makepad) | Skip BiDi for pure-LTR runs; LRU shaping cache; byte-capped layout cache | CPU | Medium: text code is shared with Kit | Adapt | Typing costs \~13.9 ms CPU per present but only \~0.83 ms in draw + present; profile first |
| Variable-height index (Makepad Fenwick tree) | O(log n) "row at offset" for variable rows | CPU | Medium | Adapt | Only if Chorus lists move to variable heights; `KeyedList` uses fixed `row_height` |
| Shared, lazy blur pyramid (Makepad) | Build blur only when glass is visible; share it between surfaces | Battery | High | Adapt | RustUI uses native `NSVisualEffectView` for windows; only matters if in-content glass is added |
| Immutable shared instance blocks (Makepad) | Upload static instance data once, reuse across frames | CPU, Battery | High: renderer patch | Adapt | Candidate for the 10,000-line editor; prove instance upload is a real cost first |
| Background caching `cache_bg` (Makepad) | Render an expensive static background to a texture once | Battery | Medium | Adapt | GPUI Fast already has scroll-layer tile caches; use only for measured costly surfaces |
| Declarative visual states (Makepad Animator) | States (hover, pressed…) with defined transitions | Build | Medium | Adapt | A thin API on GPUI springs; useful for UI Studio |
| Memory budgets + watchdog (Makepad) | Byte caps on caches; warn or abort on runaway growth | Reliability | Low | Adapt | Long Chorus sessions; add caps to RustUI-owned caches |
| Retained draw lists (Makepad) | Skip re-recording unchanged UI | CPU | — | Skip | GPUI Fast retained views already do this |
| GPU full-pass re-encode (Makepad) | Redraw all of a pass with scissors | — | — | Skip | Stage G damage tracking already halves GPU work for typing/drag |
| Quad instancing / `ManyInstances` (Makepad) | Fewer draw calls for repeated quads | CPU | Medium | Skip | GPUI batches by primitive kind; your T20 quad-sort V2 showed no gain |
| SDF/MSDF as the only text path (Makepad) | Scalable glyph atlases | — | High | Skip | Small text must match AppKit; use the CoreText + SDF hybrid instead (section 4c) |
| Splash runtime language in production (Makepad) | UI defined by an interpreted script | — | High | Skip | Spec ADR forbids runtime widget generation |
| Turtle one-pass layout (Makepad) | Layout while drawing | — | Very high | Skip | Would replace Taffy and GPUI Fast layout caching; no measured need |
| Makepad 2 ms encode slices | Commit command buffers during long encodes | — | Low | Skip | RustUI draw + present is \~0.4–2.3 ms per frame; nothing to slice |

## 3b. What to borrow, and how

Most of it can be borrowed legally: Makepad is MIT (some crates "MIT OR Apache-2.0"; [LICENSE](https://github.com/makepad/makepad/blob/506ec05/LICENSE)), and Robrix and Robius are MIT. Code can be copied if its copyright notice is kept. There are three ways to borrow: use as a dependency, port the code, or reimplement the idea.

### Use as a dependency

| What | Gives RustUI | When |
| --- | --- | --- |
| robius-file-picker, robius-open, robius-share, robius-directories | Native dialogs, links, share sheet, app folders on every platform | Stage D, behind an optional adapter |
| robius-theme | Light/dark signal for the theme resolver | Stage B |
| robius-authentication, robius-speech | Touch ID / password; dictation | Later, optional |
| Makepad `sdfer` crate (standalone, MIT) | Distance fields for the hybrid text path | Text work (section 4c) |

### Port the code

| What (source) | Where it goes in RustUI | Effort |
| --- | --- | --- |
| Scroll anchors ([Robrix scroll\_anchors.rs](https://github.com/project-robius/robrix/blob/87385e1/src/home/scroll_anchors.rs)) | `List`, `KeyedList`, `Table`; Chorus logs and chats | Small: rewrite for GPUI |
| Fenwick height index ([portal\_list.rs](https://github.com/makepad/makepad/blob/506ec05/widgets/core/src/portal_list.rs#L358)) | Variable-height virtual lists | Small |
| Display link pinned to 120 Hz ([appkit/app.rs L1320](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/backend/apple/appkit/app.rs#L1320)) | macOS platform crate | Small |
| Thread split: app, render, submit, alloc, task pool, watchdogs | Platform and renderer crates (section 4b) | Large |
| Blur pyramid built only when needed and shared ([gauss\_view.rs](https://github.com/makepad/makepad/blob/506ec05/widgets/core/src/gauss_view.rs), [backdrop.rs](https://github.com/makepad/makepad/blob/506ec05/widgets/core/src/backdrop.rs)) | Renderer, if in-content glass is added | Medium |
| Stem darkening and SDF shader math ([draw\_text.rs](https://github.com/makepad/makepad/blob/506ec05/draw/src/shader/draw_text.rs)) | SDF text shader | Small–medium |
| Memory budgets and watchdog ([memory\_watchdog.rs](https://github.com/makepad/makepad/blob/506ec05/platform/src/memory_watchdog.rs)) | Caches, long Chorus sessions | Small |
| Fast release Cargo profile ([Cargo.toml](https://github.com/makepad/makepad/blob/506ec05/Cargo.toml)) | Dev loop | Trivial |

### Reimplement the idea

| Idea | RustUI version |
| --- | --- |
| Splash live editing | Dev-only live preview (spec tiers H1/H2) on `preview/composition.rs`; release stays compiled |
| Remote UI interface and Storybook | Agents and tests read and drive the live accessibility tree; fits Chorus agents |
| One accessibility tree for screen readers, tests and agents | Expose RustUI's AccessKit tree the same way |
| Animator states | `.states(normal, hover, pressed…)` API on top of GPUI springs |
| Shaping cache with a size limit; skip right-to-left processing for left-to-right text | RustUI text system, guided by the typing profile |
| FxHash on hot maps | Audit maps the profiler flags |
| Shared instance blocks | Static editor content, only if profiling shows upload cost |
| HAL contract: commands down, events up | The thin platform contract for Windows, Linux and web backends |
| One shader source → Metal, HLSL, SPIR-V, WGSL | Helps the cross-platform goal, since GPUI keeps separate shaders per backend; later |
| Moly's split (AI logic in `aitk`, thin widgets on top) | Chorus agent logic outside the UI crate |

### Don't borrow

- Splash as a production runtime: the spec forbids building widgets at runtime.
- Turtle layout: it would replace Taffy and GPUI Fast's layout caching with no measured need.
- Makepad's full-window GPU redraw: Stage G is already ahead.
- The whole Makepad renderer next to GPUI's.

Caution: before using Makepad's "Slug" curve renderer for very large text, check the Slug algorithm's patent and licence status; not verified here.

Best first three: scroll anchors, the display-link fix, and the Robius file picker, open and theme crates. All are small, low-risk and visible in Chorus.

## 4. rustui2: the merged framework

rustui2 starts as a full copy of RustUI, with history, after the current optimizations and the Native widget engine land. From day one, GPUI and Kit are ordinary RustUI code: no patch files, no vendoring rule. The main gains are in CPU work across layers and in the platform code, not in GPU rendering.

### What goes into rustui2

| RustUI folder | In rustui2? |
| --- | --- |
| 13 `crates/rustui-gpui-*` crates | Yes, as normal workspace members |
| `patches/approved/` (126 patch files: GPUI Fast, Kit 0.9, cosmic-text, block…) | Yes, already applied; they become plain code |
| `patches/proposed/`, `candidate-*` | No; each one is re-done as a measured change |
| `patches/parked/`, `retired/` | No |
| Linux, Windows, web and wgpu code | **Kept**: rustui2 targets every platform. Platform code stays behind `cfg(target_os)` and Cargo features, so it costs nothing on macOS builds |

### Where the room for optimization is

| Area | Measured today | Room | What the merge allows |
| --- | --- | --- | --- |
| Typing CPU | \~13.9 ms CPU per keystroke; draw + present \~0.83 ms | Large | Redesign the editor path across RustUI, Kit and GPUI |
| Hover and drag CPU | \~2.7 ms per frame at 120 Hz on hover; drag about half kernel time | Medium–large | One invalidation system instead of three; one copy of component state |
| Input latency | \~25 ms input to screen | Some (floor about 2 refreshes, \~17 ms) | Shorter event path; app off the main thread (section 4b) |
| GPU | Sub-millisecond; halved by damage tracking | Small | — |
| Binary size, build time | Not measured | Medium | Optional Kit components behind features |

Changes that were too large for patches and now become possible: one invalidation system, one copy of component state, per-platform backends behind a thin contract, and an editor-specific text path. Whole-program optimization does not need the merge: test `lto = "fat"` and `codegen-units = 1` early (E5).

Check the "layer tax" first: timing markers around RustUI build, Kit render and GPUI layout/prepaint/paint, plus allocations per frame. If RustUI and Kit take most of a frame, the merge has large room.

### Shared core, per-platform backends

| Layer | Shared or per platform | Optimized there |
| --- | --- | --- |
| RustUI API, state, invalidation, layout, components | Shared | The big CPU wins help every platform |
| Renderer core: scene, batching, damage planning | Shared | Damage tracking and caching |
| GPU backend | Per platform: Metal on macOS; Windows and Linux to be chosen | Native GPU API tuning |
| Shell: windows, input, display timing | Per platform: AppKit, Win32, Wayland/X11 | Pacing and input latency |
| Text rendering | Per platform for native small text (CoreText, DirectWrite…); SDF shared for zoom and large text (section 4c) | Native fidelity |

macOS is the first backend to tune; the others follow the same contract.

### Moving from RustUI to rustui2

1. Finish the RustUI optimizations and the Native widget engine, then tag the final state (for example `v0.5.x-final`).
2. Create rustui2 with full history: `git clone --mirror` RustUI, then `git push --mirror` to rustui2. Old commits stay reachable, so git pins and `blame` keep working.
3. Update `AGENTS.md`: remove the vendoring/patch rule; keep the five-pair measurement rule; add "platform code only behind the shell/render contract".
4. First PR changes nothing but the workspace layout. Run all bench scenes: NEUTRAL against frozen RustUI everywhere before real work starts.
5. Write the MVP definition now. Example: Chorus runs on rustui2, all tests and components pass, no REGRESSION in any scene, threading stages T0–T3 done.
6. At MVP, rename `rustui` → `rustui0` first, then `rustui2` → `rustui`. GitHub's redirect for the old name stops once the new repo takes it, which is what you want.
7. If RustUI is on crates.io, keep the crate name and publish rustui2 as a new version (0.6 or 1.0).

### Costs to manage

- **Upstream fixes become manual ports.** Watch Zed GPUI and Longbridge releases for input, IME, accessibility and macOS fixes.
- **Visual fidelity must be re-certified** when renderer or text internals change.
- **Keep frozen RustUI buildable** as the measurement baseline until rustui2 passes MVP.

## 4b. Threading model, adopted from Makepad

rustui2 adopts Makepad's thread split: the main thread only runs the OS window system, and the app, rendering and GPU submission each get their own thread. In GPUI today, one main thread does events, app logic, layout, paint, Metal encoding and present, so a slow frame delays the next input event.

### Makepad's three rules

From its AppKit shell ([appkit/mod.rs L1–14](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/backend/apple/appkit/mod.rs#L1)):

1. The main thread never takes the app's lock, and the app thread never calls AppKit. Neither waits for the other.
2. Commands to AppKit ride the main dispatch queue, which also runs during live resize, menu tracking and modal panels. Input goes into an inbox the app thread drains.
3. Synchronous AppKit questions are answered from snapshots. Example: the IME's caret question reads `ime_rect`, published by the app thread ([classes.rs L624](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/backend/apple/appkit/classes.rs#L624)).

### Target threads

| Thread | Owns | Never does | Makepad source |
| --- | --- | --- | --- |
| Main (shell) | `NSApp` loop, windows, display links, menus, cursor, clipboard, dialogs | Run RustUI logic or encode Metal | [appkit/app.rs](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/backend/apple/appkit/app.rs#L1) |
| App | GPUI `App`, RustUI state, events, layout, paint, building the `Scene` | Call AppKit | [app\_main.rs L101](https://github.com/makepad/makepad/blob/506ec05/platform/src/app_main.rs#L101) |
| Render | `Scene` → Metal commands, `nextDrawable`, present | Touch app state | [hal/src/lib.rs L3](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/lib.rs#L3) |
| Submit | `commit`, waiting for scheduling | Anything else | [metal/device.rs L478](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/backend/apple/metal/device.rs#L478) |
| Alloc | Shader compiles, freeing Metal objects | Anything else | [metal/device.rs L506](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/backend/apple/metal/device.rs#L506) |
| Task pool, 2 lanes | Short jobs (icons) and long jobs (decode, indexing) kept apart | Block the app thread | [thread.rs L1–17](https://github.com/makepad/makepad/blob/506ec05/platform/src/thread.rs#L1) |
| Watchdogs | Main-lag meter, UI stall sampler, GPU hang detector | Abort the app | [main\_lag.rs](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/backend/apple/appkit/main_lag.rs), [ui\_hang.rs](https://github.com/makepad/makepad/blob/506ec05/platform/src/thread/ui_hang.rs), [metal/timing.rs L280](https://github.com/makepad/makepad/blob/506ec05/platform/hal/src/backend/apple/metal/timing.rs#L280) |

### Hard parts in GPUI

| Problem | Fix |
| --- | --- |
| GPUI's `App` must stay on one thread | Move the whole `App` to the app thread |
| Foreground executor runs on the main queue | Give the app thread its own run loop; point the dispatcher at it |
| AppKit callbacks (input, resize, frame request) arrive on main | Main turns them into inbox messages |
| Synchronous questions: IME caret and character index, accessibility, menu validation | App thread publishes snapshots after each frame; main reads them |
| Live resize must not show stretched content | App and render keep drawing at the new size; `presentsWithTransaction` only during resize, tested carefully |
| `Scene` and glyph atlas shared with render | Double-buffer the `Scene`; lock the atlas or pass per-frame upload lists |

### Stages

| # | Stage | Success criterion |
| --- | --- | --- |
| T0 | Measure: main-lag meter (4 ms timer in all run-loop modes) and input delay (event timestamp → handler start) | Baselines for typing, hover, drag, resize |
| T1 | Alloc thread: shader compiles and frees off main | Main-thread time per frame drops; no REGRESSION |
| T2 | Submit thread: `commit` off main | Same; presented frame timing unchanged |
| T3 | Render thread: encode and present off main | Main busy time drops by the encode time; pixel-identical output |
| T4 | App thread: move `App` and executor; commands and inbox | All tests pass; input delay stays low during slow frames |
| T5 | Snapshots: IME, accessibility, menus | Arabic and Japanese IME and VoiceOver work; no main-thread waits |
| T6 | Live resize and menu tracking | UI keeps animating while resizing or with a menu open |
| T7 | Two-lane task pool | A thumbnail arrives on time during a long job |
| T8 | Watchdogs | A forced 200 ms stall is logged with a stack |

T4 is the large step, likely several days; every other stage stands alone. On other platforms only the shell and render threads change (Win32 message thread and D3D/Vulkan; Wayland/X11 and Vulkan/GL); app, pool and watchdogs stay the same.

Risks: hidden AppKit calls in GPUI or Kit code (cursor, clipboard, open URL) must become commands; snapshots are one frame old, so the IME window can lag a frame; debugging is harder, which is why the watchdogs come early.

### Display link

A display link is a timer tied to the screen: each refresh it says "draw now".

- RustUI uses `CVDisplayLink` (deprecated since macOS 15). It fires on a CoreVideo thread, and RustUI then hops to the main thread through a dispatch source ([display\_link.rs](https://github.com/abouzoubaa/rustui/blob/eb950f97/crates/rustui-gpui-fast-macos/src/display_link.rs)). That hop can add delay and jitter, and it tells macOS nothing about the frame rate the window wants.
- Makepad uses `NSView.displayLink` (macOS 14+) on the run loop, sets `preferredFrameRateRange` to 120/120/120 and pauses it when idle. Its comment says an unpinned link lets macOS drop a "static" window to 30 Hz.

In PX-2 hover, RustUI was asked to draw about 7,198 times in 60 s, so ticks already arrive at \~120 Hz. The open question is whether every frame reaches the screen at 8.3 ms intervals. E3 tests it with `MTLDrawable.presentedTime`; this is a hypothesis, not a finding.

## 4c. Text: CoreText and distance fields together

Use two glyph paths in one text system, chosen per text run: CoreText for certified small UI text, Makepad-style distance fields (SDF) for large text, zoom and size animation. Steady drawing speed is about equal (both draw atlas quads); SDF wins when sizes change, CoreText wins on exact macOS look.

| Situation | Glyph path | Why |
| --- | --- | --- |
| Normal UI text at 100% zoom | CoreText atlas | Exact AppKit look |
| About 20 pt and up, zoomed canvases, node graph, minimap | SDF/MSDF | One field for many sizes |
| During a zoom or size animation | SDF while moving, CoreText when it stops | Smooth motion, sharp final frame |
| Editor and logs, ASCII monospace | Built-in layout from cached advances; other lines go to CoreText | Skips CoreText for the commonest text; verified against CoreText on a test corpus |

Makepad builds small-text SDF from a bitmap at 32 px/em minimum ([raster.rs L210](https://github.com/makepad/makepad/blob/506ec05/libs/font_core/src/raster.rs#L210)) and turns MSDF off at 20 px/em and below ([raster.rs L255](https://github.com/makepad/makepad/blob/506ec05/libs/font_core/src/raster.rs#L255)). To make SDF closer to macOS at 11–17 pt, in order of expected effect:

1. Snap the baseline to whole pixel rows; quarter-pixel horizontal placement like CoreText.
2. Set SF Pro's optical-size axis to the point size and apply its tracking table.
3. Size-dependent stem darkening, calibrated to CoreText ink density (target ±2%).
4. Separate contrast for dark-on-light and light-on-dark text.
5. Edge ramp exactly one pixel wide, using the screen-space gradient of the distance.
6. Build the field at the real size below 32 px/em, so it is drawn 1:1 (costs more atlas entries).
7. Average 4 samples per pixel (2×2), as Makepad already does for large text.

Proof: a text fidelity bench renders 11–24 pt, three weights, light and dark, Latin, digits and Arabic with both paths, and compares ink density, stroke width and an image-similarity score per size. Also measure glyph-creation µs, cold start on a 10,000-line file, frame times in a 13 → 20 pt zoom, and atlas memory.

### Is SDF faster than CoreText?

Not for normal still text; it matters when sizes change.

| Cost | When | CoreText path | SDF path (with fix 6) |
| --- | --- | --- | --- |
| Creating a glyph image | First use of a letter at a size | One CoreText bitmap draw | Bitmap draw plus a distance-field step: a bit more work |
| Drawing each frame | Every frame | One textured quad per glyph | The same |
| Shader work per pixel | Every frame, on the GPU | Simple texture read | A little more maths; 4 reads with fix 7 |
| Number of glyph images | — | Per letter, per size, per 4 horizontal positions (95 code characters at 13 pt ≈ 380) | Per letter, per size (≈ 95) |

SDF clearly wins during a zoom or size animation: CoreText must create images for every in-between size, while SDF uses its shared field until the motion stops. Drawing is not today's bottleneck either: in typing, draw + present is \~0.83 ms of \~13.9 ms.

## 5. SIMD and inline assembly: where they can pay

In this stack, hand-written SIMD can only win in a few CPU loops over large, regular data; most frame cost is elsewhere. Two facts from your own runs set the limit: in the PX-2 drag scene about half of process CPU is kernel time (5.5 s system of 11.0 s), and typing costs \~13.9 ms CPU per present while draw + present is only \~0.83 ms ([PX-2-latency.md](https://github.com/abouzoubaa/rustui/blob/eb950f97/docs/perf/PX-2-latency.md)). Makepad, for comparison, has no SIMD in its UI paths at all. So the first job is a profile, not assembly.

### Candidates on Apple Silicon (NEON)

| Candidate | Why it might pay | How to prove it | Likely outcome |
| --- | --- | --- | --- |
| UTF-8 → UTF-16 conversion before CoreText line layout | `layout_line` builds a `CFAttributedString` and converts UTF-8 ranges to UTF-16 for every laid-out line ([text\_system.rs L543](https://github.com/abouzoubaa/rustui/blob/eb950f97/crates/rustui-gpui-fast-apple/src/text_system.rs#L543)); long lines in the editor and logs make this a byte-heavy loop | Microbench on real lines captured from the 10,000-line editor; then typing and log scenes, five pairs | Best SIMD candidate; a NEON transcoder (simdutf-style) should beat scalar clearly on ASCII-heavy lines; the scene gain depends on E1's profile share |
| ASCII / pure-LTR scan | One 16-byte NEON compare decides "all ASCII", letting BiDi and complex shaping be skipped (Makepad skips BiDi for pure-LTR text) | Count lines that take the fast path; typing scene pairs | Good, but the gain comes from skipped work more than from SIMD |
| Hashing layout and glyph cache keys | Keys are hashed many times per frame | Profiler share first; then FxHash vs an AES- or CRC-instruction hash in a microbench | Small; pick a better hash in Rust, no `asm!` needed |
| Rectangle math for damage and hit testing | Stage G unions and intersects many rects; `bounds_tree` queries test boxes | Test four boxes per NEON op; measure damage-planner CPU in drag and hover | Possible if the planner shows up in the profile |
| Glyph bitmap post-processing | Emoji glyphs are swapped RGBA → BGRA pixel by pixel ([text\_system.rs L535](https://github.com/abouzoubaa/rustui/blob/eb950f97/crates/rustui-gpui-fast-apple/src/text_system.rs#L535)) | Count calls per frame | Cold path: runs once per new glyph; skip |
| Instance buffer upload | Scene primitives are written with one `copy_nonoverlapping` per kind ([metal\_renderer.rs L1747](https://github.com/abouzoubaa/rustui/blob/eb950f97/crates/rustui-gpui-fast-apple/src/metal_renderer.rs#L1747)) | — | Already a `memcpy`, which macOS implements with tuned NEON; nothing to gain |
| Image decode and resize (avatars, previews) | Pixel-heavy | Compare with Apple's Accelerate (vImage) | Use vImage, not hand-written code |

### Where it will not help

- **Kernel and driver time**: drawable acquisition, IOSurface and WindowServer messaging. Fix these with fewer presents and less blocking, not with faster loops.
- **GPU work**: blending, blur and rasterization run on the GPU; CPU SIMD does not touch them.
- **Glyph rasterization**: CoreText does it inside the system; your fidelity contract requires keeping it.
- **Layout** (Taffy, flexbox): branchy tree code; caching and skipping work win.
- **Allocation, cache misses, `objc_msgSend`**: data layout and batching win.

### Rules for SIMD and asm!

1. Write the plain Rust loop first and check it with `cargo asm`; LLVM often vectorizes it already.
2. Next, `std::arch::aarch64` intrinsics in a `#[cfg(target_arch = "aarch64")]` function, with a scalar fallback behind the same signature. NEON is always present on `aarch64-apple-darwin`, so no runtime check is needed there; other targets use the fallback.
3. Prove both paths give identical output with property tests on random and real inputs.
4. Use `asm!` only for a loop where intrinsics already won and the compiler's instruction scheduling is the remaining gap, and keep it only if it beats the intrinsics version with a scene-level GAIN. It blocks inlining and optimization around it, so it can easily lose.
5. No undocumented Apple instructions (AMX): private hardware is outside your spec's "no private APIs" rule.

### The three levels, with an example

Checking whether 16 bytes of text are all ASCII:

```rust
// Level 1: plain Rust; LLVM often turns this into NEON by itself
bytes.iter().all(|b| *b < 0x80)

// Level 2: NEON intrinsics; you pick the instructions,
// the compiler still handles registers, inlining and scheduling
let v = vld1q_u8(ptr);
vmaxvq_u8(v) < 0x80

// Level 3: asm!; you write every instruction and register by hand
```

Each level must beat the one before. Intrinsics come before `asm!` because the compiler can still inline and optimize around them; `asm!` is a black box (no inlining, no reordering across it), easy to get wrong and hard to review, and M1 cores already reorder instructions themselves.

## 6. Research plan

Fifteen experiments of a day or less, in order of expected payoff. Profiling comes first because every later choice depends on where CPU time really goes. Unless stated, "five pairs" means your rule: one release build, alternating off/on, 60 s after warmup, process CPU per attempted present, verdict GAIN / NEUTRAL / REGRESSION / INCONCLUSIVE ([MEASUREMENT\_RULES.md](https://github.com/abouzoubaa/rustui/blob/eb950f97/docs/perf/MEASUREMENT_RULES.md)).

| # | Experiment | Measurement | Success criterion |
| --- | --- | --- | --- |
| E0 | Set up rustui2 (section 4, steps 1–4) | Five pairs, rustui2 vs frozen RustUI, all four scenes; binary size; clean build time | NEUTRAL in all scenes; sizes recorded |
| E1 | Profile typing: where do 13.9 ms CPU per present go? | `samply` or Instruments Time Profiler on the typing scene, all threads | At least 80% of CPU assigned to named functions; top 10 list written |
| E2 | Profile kernel time in drag and hover | Instruments System Trace: syscalls, `mach_msg`, drawable waits | At least 70% of system time explained; one fix idea per cause |
| E3 | NSView display link with frame-rate range pinned to 120 Hz vs `CVDisplayLink` | `MTLDrawable.presentedTime` intervals: p50, p95, share at 8.3 ms; plus five pairs | Hover and drag present at ≥115 fps p50, no CPU REGRESSION |
| E4 | Precompiled `.metallib` vs `runtime_shaders` | Launch to first presented frame, 10 alternating cold launches | Median at least 20 ms faster, else drop |
| E5 | Release profile: `lto = "fat"`, `codegen-units = 1` | Five pairs, all scenes; binary size; build time | GAIN in ≥2 scenes and no REGRESSION |
| E6 | Robrix-style scroll anchors in `KeyedList` | Prepend 200 rows above the viewport; pixel position of the anchor row before and after; five pairs on log scene | 0 px movement; CPU NEUTRAL or better |
| E7 | Shaping fast path (pure-LTR skip, line cache hit rate), guided by E1 | Fast-path hit rate; five pairs on typing and log | GAIN on typing |
| E8 | SIMD UTF-8 → UTF-16 before CoreText, guided by E1 | Microbench on captured editor lines; output identical to scalar; five pairs | ≥2× microbench and GAIN on typing or log |
| E9 | `asm!` version of E8's loop, only if E8 won | Microbench vs intrinsics; five pairs | Beats intrinsics with scene GAIN; else keep intrinsics |
| E10 | Hash audit of hot maps found in E1 | Profiler share before/after; five pairs | GAIN or remove the change |
| E11 | Robius spike: file picker, open URL, theme signal behind `rustui-platform-robius` | Playground test; callback reaches GPUI thread; theme switch keeps state | Works on macOS 27, no new crate in the default build |
| E12 | Dev-only live preview (spec tier H1): edit a token in the running Playground | Edit-to-presented-frame time; text draft and focus kept | Under 100 ms, no Cargo run, state preserved |
| E13 | Remote inspection of the AccessKit tree over a local socket | An agent reads the tree and clicks a button in a test | Same result as the GPUI test window |
| E14 | Fenwick height index, only if Chorus needs variable-height rows | Time to jump to row 50,000 in a 100,000-row list | Under 1 ms, no visible jump |

Deferred until a product need exists: shared/lazy blur pyramid (needs in-content glass), immutable instance blocks for the editor (needs E1 to show upload cost), background texture caching.

The threading stages T0–T8 (section 4b) run alongside E1–E14 once E0 is done; T0 should come first because its main-lag and input-delay numbers guide E3 and the later stages.

### Reading the typing profile (E1)

Typing produces \~8.6 frames a second at \~13.9 ms CPU each, but draw + present is only \~0.83 ms, so \~13 ms per keystroke goes elsewhere. The 13.9 ms counts all threads between keystrokes, so some of it may not be keystroke work. Record 60 s of the typing scene with `samply` (release build, `debug = "line-tables-only"`), open the inverted flame graph, and act on anything above \~15%.

| Biggest share | Seen in the profile | What happens | Next step | Success |
| --- | --- | --- | --- | --- |
| CoreText layout | `layout_line`, `CTLineCreateWithAttributedString`, `CTTypesetter…` | Each laid-out line is converted UTF-8 → UTF-16 and shaped by CoreText | Re-lay out only the edited line; editor fast path for ASCII monospace (E7); SIMD conversion (E8); `asm!` only if E8 won (E9) | CoreText share drops; typing GAIN |
| Tree-sitter | `ts_parser_parse`, `ts_query_cursor_exec` | Full re-parse or highlighting all 10,000 lines | `tree.edit()` before parsing; highlight only the \~50 visible lines | Tree-sitter share drops sharply; typing GAIN |
| Timers or background threads | Work off the main thread, also present in the idle scene | Cursor blink, log writer, file watchers counted between keystrokes | Not a typing cost; fix separately for battery | Idle CPU drops |
| Hashing or allocation | `core::hash::sip`, `hashbrown…insert`, `malloc`, `free`, `memmove` | New hashes and buffers every frame | FxHash for internal keys; reuse buffers with `clear()` (E10) | Under \~5% combined; GAIN or NEUTRAL, else revert |

## Sources

Source code read directly (file links in the sections point to these commits):

- [Makepad `506ec05`](https://github.com/makepad/makepad/tree/506ec05) (31 Oct 2026), including [AGENTS.md](https://github.com/makepad/makepad/blob/506ec05/AGENTS.md), [README.md](https://github.com/makepad/makepad/blob/506ec05/README.md) and [splash.md](https://github.com/makepad/makepad/blob/506ec05/splash.md)
- [Robrix `87385e1`](https://github.com/project-robius/robrix/tree/87385e1) (14 Nov 2026)
- [Robius `729692c`](https://github.com/project-robius/robius/tree/729692c) (12 Nov 2026)
- [Zed GPUI `f4fe0be`](https://github.com/zed-industries/zed/tree/f4fe0be/crates/gpui) (22 Nov 2026)
- [RustUI `g-integration` `eb950f97`](https://github.com/abouzoubaa/rustui/tree/eb950f97) (21 Nov 2026) and `main` `2160ef0b` (20 Nov 2026), including [ROADMAP.md](https://github.com/abouzoubaa/rustui/blob/eb950f97/docs/ROADMAP.md) and [AGENTS.md](https://github.com/abouzoubaa/rustui/blob/eb950f97/AGENTS.md)

Documents and pages:

- *RustUI Unified Master Specification — Native Fidelity*, master edition, 22 Nov 2026 (attached PDF, 110 pages): §05 GPUI integration, §08 performance, §10 ADR, §12 components and state, §16 live development, §18 rendering, §20 roadmap and risks
- Earlier review *Makepad & Robius: What RustUI should borrow* (21 Nov 2026, attached)
- [makepad.nl](https://makepad.nl)
- [Moly AI repository](https://github.com/moly-ai/moly-ai) and [Moly Kit documentation](https://moly-ai.github.io/moly-ai)

---

# Part 4 — Upstream releases since RustUI's pins (13–30 Nov 2026)

GPUI Fast and GPUI Kit both published significant releases on 30 November 2026. RustUI's dependency pins were checked in [`p-integration` Cargo.toml](https://github.com/abouzoubaa/rustui/blob/p-integration/Cargo.toml).

| Library | RustUI uses | Latest upstream |
| --- | --- | --- |
| GPUI Fast | 0.1.14 | **0.1.20** |
| GPUI Kit | 0.9.1 | **0.12.0** |

Source and checks: the release notes below come from the upstream review pasted on 1 Dec 2026. The tags and their dates were confirmed against the upstream git repositories (GPUI Fast v0.1.15 13 Nov, v0.1.16 16 Nov, v0.1.19 23 Nov, v0.1.20 30 Nov; GPUI Kit v0.10.0 16 Nov, v0.11.0 23 Nov, v0.12.0 30 Nov). The release-note text itself was not re-read from the release pages for this document.

## 1. GPUI Fast

**0.1.20 — 30 November**

- macOS replaces CAMetalDisplayLink with CADisplayLink for frame scheduling.
- Reuses existing scenes when dynamic textures change.
- Avoids unnecessary layout recalculations when measurements remain unchanged.
- Incorporates new Zed layout caching and animation improvements.
- Fixes font fallback crashes, hover state, accessibility focus and macOS dead-key input.
- Windows: renders the first frame after idle without waiting for VSync.
- Upstream headless benchmark: median 1.53% fewer instructions/frame across 65 scenarios. Not yet a RustUI measurement.

[Release](https://github.com/longbridge/gpui-fast/releases/tag/v0.1.20)

**0.1.19 — 23 November (includes 0.1.17–18 changes)**

- **Major renderer redesign:** geometry clipping, faster path drawing, better batching, less redundant GPU pixel work and improved shadows.
- Faster sorting of graphical primitives.
- SVG transformations can animate without rebuilding views.
- Scrollable list layers repaint only visible rows; fewer cached layout nodes retained for off-screen rows.
- Prevents expensive caching of layers that change frequently.
- Reduces dynamic texture upload copies.
- Native macOS view composition and improved WebView clipping.
- Windows receives partial redraw for software rendering and redundant drawing elimination.

[Release](https://github.com/longbridge/gpui-fast/releases/tag/v0.1.19)

**0.1.15–16 — 13–16 November**

- More efficient layer caching retries.
- Fixes truncated text, list sizing after resize, unexpected macOS menu deadlocks and pointer hover.
- Adds better native dragging, font smoothing, emoji fallback and OpenGL compatibility.

[0.1.15](https://github.com/longbridge/gpui-fast/releases/tag/v0.1.15) · [0.1.16](https://github.com/longbridge/gpui-fast/releases/tag/v0.1.16)

## 2. GPUI Kit

**0.12.0 — 30 November**

- Editor: line backgrounds, gutter icons and placement, spacer rows, custom hover and context menus, improved hit testing and find/replace.
- Spell-checking for text fields.
- Faster DataTable rendering, eliminating repeated column calculations and cell-ID allocations.
- Faster candlestick charts and improved Markdown caching.
- More accessibility, keyboard navigation and improved popup positioning.
- Stable Rust WASM builds without web threads; Fast-only builds no longer need to compile upstream GPUI.
- WebView migrates to Wry 0.57.3.

[Release](https://github.com/longbridge/gpui-kit/releases/tag/v0.12.0)

**0.11.0 — 23 November**

- Faster wrapping of large and Unicode documents.
- Improved large-document scrolling precision and accessibility memory consumption.
- Editor fold-all/unfold-all and customizable gutter styling.
- Better text/Markdown layout reuse, particularly relevant to Chorus chats.
- Diff improvements, selectable text, scrollbar positioning, IME and WebView corrections.
- Changes date/time types from chrono to jiff; X11 becomes optional.

[Release](https://github.com/longbridge/gpui-kit/releases/tag/v0.11.0)

**0.10.0 — 16 November**

- Right-to-left layout and reduced-motion support.
- Unicode grapheme-aware cursor movement and deletion.
- Improved selection, completion menus, IME and Markdown.
- Removes unnecessary table redraws and row layout calculations.
- Keyboard tab navigation, search-match highlighting and new component options.

[Release](https://github.com/longbridge/gpui-kit/releases/tag/v0.10.0)

## 3. Recommendation

Finish Stage P and preserve v0.6.0 exactly as planned. Then audit and integrate these upstream improvements in Stage R. The new GPU rendering pipeline and macOS frame scheduling changes overlap directly with the Stage G optimizations; compare them with RustUI's existing implementation rather than blindly replacing it. GPUI Kit's RTL support is particularly valuable for Arabic applications.

## 4. What this changes in Stage R and in Parts 1–3

| Upstream change | Affects | What to do |
| --- | --- | --- |
| Six GPUI Fast and three GPUI Kit releases since the pins | **R0** (pure merge) | Decide the merge base first: fork from the pinned 0.1.14 / 0.9.1 (R0 stays a pure merge of today's RustUI), then bring upstream changes in as separate, measured tickets. Do not mix an upgrade into R0, or its NEUTRAL check can no longer be trusted. |
| Fast 0.1.19 renderer redesign (clipping, batching, less GPU pixel work, faster primitive sorting) | Stage G; Part 3 §3 (instancing, quad sort) | Compare against Stage G damage tracking with the five-pair rule, scene by scene; keep whichever wins per area. |
| Fast 0.1.20 macOS frame scheduling via CADisplayLink | Part 3 §4b "Display link", experiment E3 | Upstream now paces macOS frames with `CADisplayLink` (replacing `CAMetalDisplayLink`); RustUI still uses `CVDisplayLink`. Measure upstream's approach in E3 alongside Makepad's pinned-rate `NSView.displayLink`. |
| Fast 0.1.20 scene reuse and skipped layout when measurements are unchanged; Zed layout caching | R2 gate (R2-0), Part 3 §4 "Where the room is" | Run R2-0 after these land, since they may lower the `render()` + layout share. |
| Fast 0.1.19 list layers repaint only visible rows | Part 3 scroll anchors, `KeyedList` | Check that anchors still hold with visible-row repaint. |
| Fast fixes: accessibility focus, dead-key input, font fallback crashes, menu deadlocks | R5, Part 3 §4b T5 (IME, accessibility snapshots) | Port these fixes early; they touch the same code as the threading plan. |
| Fast: Windows partial redraw for software rendering; first frame after idle without VSync | **R6** software fallback | Reuse instead of writing new; confirms Stage G-style damage matters most on software paths. |
| Kit 0.10 right-to-left layout and grapheme-aware cursor | Arabic support; Part 3 §4c text | High value for Arabic apps; test with the text fidelity bench (Arabic rows). |
| Kit 0.11 faster wrapping of large documents, Markdown layout reuse | Chorus chats and logs; Part 3 §6 E1 typing profile | Measure on the typing and log scenes. |
| Kit 0.11 chrono → jiff; X11 optional | Build, public API | Breaking change for date/time types; plan a migration ticket. Keep X11 code (rule 7: keep all platform code), behind its feature. |
| Kit 0.12 more accessibility, keyboard navigation | R5 | Reuse its accessibility work in R5-4+ widget tickets. |
| Kit 0.12 faster DataTable, Markdown caching | Chorus tables and chats | Measure on table and chat scenes. |
| Kit 0.12 stable-Rust WASM builds; Fast-only builds no longer compile upstream GPUI | Build time; web (deferred) | Lower build time after the merge; web stays deferred. |
| Upstream benchmark: median 1.53% fewer instructions/frame | All | Not a RustUI result. Only RustUI's own paired measurements count. |

---

# Part 5 — GPU work across Metal, DirectX, Vulkan and wgpu

Added 2 Dec 2026. This part shows how to make RustUI's GPU work cheaper on every graphics API it targets. It also explains where GPU work matters for RustUI and where it does not. It ends with a ticket list (GX-0 to GX-15) that plugs into Stage R and the performance playbook.

## 5.0 Summary

- **GPU time is not RustUI's bottleneck today.** On macOS the GPU takes well under 1 ms per frame, and damage tracking already halved it (Part 3 §4). Making the GPU faster will not fix the ~25 ms input latency or the ~13.9 ms typing CPU.
- **GPU work still matters in five places:** battery (every touched pixel costs DRAM traffic and energy), high-resolution and high-refresh displays, weak GPUs (Intel iGPUs, old Windows laptops, VMs), the software fallback (R6), where the "GPU" is the CPU, and any future compute work (blur, SDF text, image resize).
- **A UI is limited by pixels and memory traffic, not by math.** The biggest wins come from touching fewer pixels, reading and writing fewer bytes, and not waiting on the GPU. Faster shader math comes last.
- **The rules are the same on every API; only the names differ.** Section 5.11 maps each technique to Metal, D3D11, D3D12, Vulkan and wgpu.
- **Measure first (GX-0).** No GPU ticket starts before there is a GPU-time and GPU-power baseline per scene.

### Which backend each platform uses (to confirm in R6 code findings)

| Platform | Upstream GPUI backend | Note |
| --- | --- | --- |
| macOS | Metal | RustUI's tuned backend today |
| Windows | Direct3D 11 + DirectWrite | Zed moved from Vulkan (Blade) to D3D11 for compatibility; D3D11 also exists in Windows VMs |
| Linux | wgpu (over Vulkan or GL) | Zed replaced Blade with wgpu on 13 Feb 2026 |

GPUI Fast may differ from Zed here; R6's "code findings" step must confirm the real backends with file paths. Everything below is written so it applies whichever backend is found.

## 5.1 Where a frame's GPU cost comes from

A UI frame passes through these steps. Each one has its own cost type.

| Step | What happens | Cost grows with | Typical UI waste |
| --- | --- | --- | --- |
| 1. Encode (CPU) | Build command buffers, bind pipelines, set buffers | Number of draw calls and state changes | Re-binding the same pipeline; many tiny draws |
| 2. Upload | Copy instance data, glyphs, images to GPU memory | Bytes copied | Fat instance structs; re-uploading unchanged data |
| 3. Vertex | Place quads on screen | Number of instances | Small in UIs |
| 4. Raster + fragment | Run the pixel shader for every covered pixel | **Pixels covered × shader cost** | Large rounded panels running SDF math on every interior pixel; big shadows |
| 5. Blend | Mix with what is already there | Pixels with blending on | Blending on for fully opaque quads |
| 6. Load / store | Read the old image in, write the new one out | **Full surface size**, every pass | Loading a whole window to change a 4 px caret |
| 7. Present + compose | OS compositor puts the window on screen | Window size, layer count | Compositor redraws the whole window when one rect changed |

Steps 4, 6 and 7 scale with pixel count. That is where a UI's GPU work goes.

### A concrete number

A 16-inch MacBook Pro panel is 3456 × 2234 = 7.7 million pixels. In BGRA8 that is about **31 MB per full write**. At 120 Hz, writing it once per frame is **~3.7 GB/s**, before blending reads, load actions and the compositor's own read. Memory bandwidth is not the limit (an M1 Pro has 200 GB/s). Energy is: DRAM traffic is one of the most power-hungry things a GPU does.

The caret shows the scale. A blinking caret is about 2 × 18 points, so 4 × 36 = 144 pixels at 2× scale. Redrawing the full window for it touches **~50,000× more pixels** than needed. That one ratio is why Stage G damage tracking is the biggest GPU win RustUI has, and why the rest of this part focuses on not wasting pixels.

## 5.2 Know the two GPU families

Every rule below depends on which kind of GPU runs the code.

| | Tile-based (TBDR) | Immediate-mode (IMR) |
| --- | --- | --- |
| Who | Apple (all M-series, A-series), Qualcomm Adreno, Arm Mali, PowerVR | Nvidia, AMD, Intel desktop and laptop GPUs (with large caches) |
| How it draws | Splits the screen into small tiles; draws each tile fully in fast on-chip memory, then writes it out once | Draws triangles in order straight to memory (through caches) |
| Overdraw cost | Mostly shader time; blending happens on-chip | Shader time **and** memory traffic |
| Expensive | Starting/ending render passes (load and store whole surfaces) | Overdraw, blending, bandwidth |
| Free if used right | Memoryless attachments, MSAA resolve on-chip, hidden-surface removal for opaque pixels | Early depth reject when opaque things are drawn front-to-back |

RustUI's first target (Apple Silicon) is tile-based. Windows and Linux machines are mostly immediate-mode. Android, iOS and Windows-on-Arm (Adreno) are tile-based again. So each platform port must re-check which family it is on.

## 5.3 Touch fewer pixels

### a. Opaque and translucent pipelines (all APIs)

Most UI backgrounds (panels, sidebars, editor background, list rows) are fully opaque. If the quad pipeline has blending on for everything, the GPU must treat every pixel as translucent.

- **On Apple GPUs:** hidden-surface removal skips pixels covered by later opaque pixels, but only when the pixel is opaque, blending is off and the shader does not `discard`. Blending on for an opaque panel disables this.
- **On desktop GPUs:** draw opaque quads front-to-back with a depth buffer (depth = draw order), so pixels hidden behind them are rejected before the shader runs. Then draw translucent quads back-to-front with depth test on and depth write off. Firefox's WebRender renders this way.

Concrete change: two quad pipelines, `quad_opaque` (blend off) and `quad_alpha` (blend on). The batcher picks one per quad: opaque if background alpha = 1, no rounded corners at that pixel and no border alpha. Rounded corners lead to the next point.

### b. Split big rounded rectangles (all APIs)

A rounded-rectangle shader computes a distance field for every pixel to get smooth corners. For a 1000 × 800 panel with an 8 px radius, over 99% of pixels are interior and need none of that math.

Split such quads into a plain interior rectangle (opaque pipeline, cheapest shader) plus four corner pieces and edge strips (SDF pipeline). Do it only above a size threshold (for example 64 × 64 px), since small buttons gain nothing.

### c. Cheaper shadows (all APIs)

GPUI draws shadows with an analytic blurred-box shader over a quad larger than the element. For a big window-level shadow, that runs a costly formula over a large area, including the part hidden under the opaque element itself.

Options, in order of effort:

1. **Skip the hidden interior.** When the element on top is opaque, the shadow's interior is never seen. Draw the shadow as a ring (four strips) around the element.
2. **Cache shadows as 9-slice textures.** A shadow depends only on radius, blur and color. Render it once into a small atlas texture and stretch it like a 9-slice image. That costs one texture read per pixel instead of the formula.
3. **Lower quality on software rendering** (R6 effect lowering): smaller blur, or no shadow.

GPUI Fast 0.1.19 already mentions "improved shadows" and "less redundant GPU pixel work". Compare with that first (Part 4), then add only what is still missing.

### d. Never load a full surface for a small change

This is the most important item for Stage G on every platform. Metal, Vulkan and DXGI swap chains rotate between 2–3 images, so the image you get this frame does **not** hold last frame's picture. Partial redraw needs one of three strategies:

| Strategy | How | GPU cost per frame | Notes |
| --- | --- | --- | --- |
| A. Persistent texture + full copy | Draw damage into your own full-size texture, then copy all of it to the drawable | Small draw + **full-surface copy** (~31 MB read + 31 MB write) | Simple; the copy erases much of the saving |
| B. Load + scissor | Load the drawable, draw only inside the damage rect | On tile GPUs, Load can read the **whole surface** into tile memory and store it all back | Measure; may be no better than A |
| C. Buffer age (per-image damage history) | Remember the damage of the last N frames; for the image you got, redraw the union of everything changed since it was last shown | Only damaged pixels; no full copy | Best in theory. Linux names it `EGL_EXT_buffer_age`; Metal and DXGI flip model need you to track it yourself |

**Superseded by Part 9 §9.5 (strategy C on macOS):** tracking a drawable identity alone is not evidence that clean pixels are preserved on acquire. Do not assume CAMetalLayer buffer age or use dirty-only copy into an arbitrary drawable. Audit documented native contracts elsewhere.

**Ticket GX-2 first writes down which strategy Stage G actually uses** (file paths), then measures memory traffic with GPU counters. If it is A or B, strategy C is the next big battery win for typing and caret blink.

### e. Tell the compositor what changed

Even when RustUI redraws a small rect, the OS compositor may still re-compose the whole window. Some platforms let you pass the damage on:

| Platform | API | What it gives |
| --- | --- | --- |
| Windows (DXGI 1.2+) | `IDXGISwapChain1::Present1` with `DXGI_PRESENT_PARAMETERS` dirty rects **and a scroll rect + offset** | DWM composes only the dirty rects; the scroll rect lets the OS shift old content, matching Stage G's "scroll shift" idea. Flip model only for scroll; not for MSAA swap chains |
| Linux Wayland | `wl_surface.damage_buffer` | Compositor redraws only damaged areas |
| Linux Vulkan / EGL | `VK_KHR_incremental_present`, `EGL_KHR_swap_buffers_with_damage` | Same idea at the swap-chain level |
| wgpu | No damage-present API as far as I know | The Linux path may need a small Wayland/Vulkan hook; check wgpu's current release first |
| macOS | No per-rect present for `CAMetalLayer` | The workaround is layers: put fast-changing things (caret, drag item, spinners) on their own small layer, as Stage G already does for drag |

For Windows this is low-cost and high-value: Stage G already computes damage and scroll rects, and `Present1` takes exactly those. It belongs in the Windows port, together with the GPUI Fast 0.1.19 Windows partial-redraw work.

## 5.4 Move fewer bytes

### a. Render-pass load and store actions

On every API, each render target in a pass has a "load" rule (what to do with old content) and a "store" rule (keep the result or not).

| Target | Load | Store | Why |
| --- | --- | --- | --- |
| Drawable, full redraw | Clear or DontCare | Store | Never Load what you will overwrite |
| Drawable, partial redraw | See 5.3d | Store | |
| MSAA color (path rendering) | Clear | **Resolve only** (no Store of the MSAA image) | Resolve on-chip; the MSAA image never touches memory |
| Depth / stencil | Clear | DontCare | Needed only during the pass |
| Intermediate (blur, path atlas) | Clear or DontCare | Store only if read later | |

Names per API: Metal `MTLLoadAction` / `MTLStoreAction`; Vulkan `loadOp` / `storeOp` (or `VkRenderingAttachmentInfo` with dynamic rendering); D3D12 render-pass `BEGINNING_ACCESS` / `ENDING_ACCESS`; D3D11 has none, so use `DiscardView` on targets you don't need to keep; wgpu `LoadOp::Clear/Load` and `StoreOp::Store/Discard`.

### b. Memoryless (tile-only) attachments

On tile GPUs, MSAA images and depth/stencil buffers used only inside one pass don't need real memory at all:

- Metal: `MTLStorageModeMemoryless`
- Vulkan: `VK_IMAGE_USAGE_TRANSIENT_ATTACHMENT_BIT` + `VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT`
- wgpu: not exposed directly; `StoreOp::Discard` lets the driver skip the store

If RustUI's path renderer uses a 4× MSAA texture (check the code), a memoryless MSAA target with on-chip resolve removes both its memory and its bandwidth.

### c. Fewer render passes

Each extra pass costs a full load/store round-trip on tile GPUs. Typical pass-splitters in a UI: paths drawn to an intermediate texture between other draws, blur, layer caches. Rule: **draw all intermediates for the frame first, then do one main pass** that only samples them. Don't interleave "main pass → path pass → main pass again".

### d. Smaller instance data

Every quad sends its instance struct to the GPU each frame it is drawn. Colors stored as four `f32` (16 bytes) can be four `u8` (4 bytes, `unorm8x4`) with no visible change for UI colors. Four border colors drop from 64 to 16 bytes. Bounds can often be `f16` or `i16` in device pixels.

Ticket GX-6: print `size_of` for each primitive struct, write the numbers down, shrink the biggest, then measure upload bytes and CPU per frame. This saves CPU too (less to write) and vertex-fetch bandwidth.

### e. Keep GPU-only data in GPU-only memory

- On Apple Silicon, memory is unified: CPU-written buffers (instances, uniforms) should be `Shared` and written in place, with no blit.
- Render targets and atlases the GPU reads often should be `Private`. Apple GPUs apply lossless compression to private textures, which cuts read bandwidth. Upload glyphs through a small shared staging buffer and a blit, for dirty atlas regions only.
- D3D11: use `D3D11_MAP_WRITE_NO_OVERWRITE` on a ring buffer, and `WRITE_DISCARD` only when wrapping. Vulkan/wgpu: persistently mapped ring buffers, or `queue.write_buffer` with staging handled by wgpu.

### f. Image and texture formats

- Monochrome glyphs: single-channel `R8`/`A8` atlas (GPUI already does this; keep it).
- Static images (icons, illustrations): compressed formats. ASTC on Apple and mobile, BC7 on desktop. That is 4–8× less memory and bandwidth than RGBA8.
- Images drawn smaller than their size (avatars, thumbnails): generate mipmaps or downscale once on upload. Sampling a 1024 px image into a 32 px avatar wastes bandwidth and looks aliased.

## 5.5 Don't wait on the GPU, and don't make it wait

| Rule | Metal | D3D11 / DXGI | Vulkan | wgpu |
| --- | --- | --- | --- | --- |
| 2–3 frames in flight, never block on the GPU in a frame | Semaphore + `addCompletedHandler`; no `waitUntilCompleted` | `SetMaximumFrameLatency` + frame-latency waitable object | Fences per frame | `desired_maximum_frame_latency` |
| Acquire the screen image as late as possible | Encode offscreen work first, call `nextDrawable` just before the final pass | Wait on the latency waitable object before input sampling, not after | `vkAcquireNextImageKHR` late | `get_current_texture` late |
| Lowest-latency present mode | `displaySyncEnabled = false` (G5 owner session), `maximumDrawableCount` 2 vs 3 | Flip model (`FLIP_DISCARD`), `ALLOW_TEARING` for VRR | `MAILBOX` or `FIFO_RELAXED`; `VK_KHR_present_wait` for timing | `PresentMode::Mailbox` / `FifoRelaxed` |
| No GPU → CPU readback in a frame | No reading a texture back mid-frame | No `Map` with READ on a resource in flight | No waiting on a fence for this frame | No `map_async` + `poll(Wait)` on the frame path |

**Drawable count, 2 vs 3:** 2 gives one frame less latency but stutters if a frame runs late; 3 is smoother with a frame more latency. Test both under the latency profile (G5) with the five-pair rule. Don't assume.

**Late acquire and late latching (G5):** acquiring the drawable late lets the app sample input later, which directly supports the "one refresh interval" latency target.

## 5.6 Fewer draw calls and state changes (CPU side of GPU work)

These save CPU encode time, which is RustUI's real bottleneck.

1. **Batch by pipeline.** One draw per (pipeline, texture) run, already done by GPUI. The T20 quad-sort V2 showed no gain, so don't redo it.
2. **Create pipelines ahead of time.** Pipeline creation can take milliseconds and causes first-use stutter. Create all at startup or on a background thread (alloc thread, Part 3 §4b T1), and cache compiled results: Metal `MTLBinaryArchive` (plus E4's precompiled `.metallib`), Vulkan `VkPipelineCache`, D3D12 `ID3D12PipelineLibrary`, wgpu `PipelineCache` (Vulkan backend only).
3. **Bind once, index many.** Put all atlas textures in one array (Metal argument buffers, Vulkan descriptor indexing, D3D12 descriptor heaps, wgpu `binding_array` where supported), so a batch doesn't break when the glyph atlas page changes.
4. **Indirect draws for stable content (later).** If a list's quads don't change, keep them in a GPU buffer and draw them with one indirect call. This is the GPU form of Makepad's "shared instance blocks" (Part 3 §3, deferred until E1 shows upload cost).
5. **Metal residency sets** (macOS 15+) cut per-frame resource tracking cost. Keep the older path as a fallback, per the macOS-version fallback rule.

## 5.7 Cheaper shader work (last, and only after 5.3–5.6)

**Part 9 update:** the following shader suggestions are candidates for measured, fidelity-preserving specialization, not universal mandates. See §9.8; no blanket half, discard or branch rule.

- **Half precision on Apple and mobile.** Use `half` for colors and coverage in MSL fragment shaders. Apple GPUs run 16-bit math faster and with fewer registers, which lets more threads run at once (the same occupancy lesson as the CUDA video, Part 5.8). HLSL: `min16float`. WGSL: `f16` needs the `shader-f16` feature, so keep an `f32` fallback.
- **No `discard`** in common shaders. It disables early depth reject and Apple's hidden-surface removal. Output alpha 0 instead, or split the quad (5.3b).
- **Uniform branches are fine, per-pixel divergent branches are not.** A branch on "quad kind" is the same for the whole quad, so it is cheap. A branch on pixel position inside a quad can split the 32-thread group into two passes.
- **Avoid uber-shaders that carry every feature.** One shader handling gradient + border + corner + shadow pays the register cost of all of them on every pixel. Split hot simple cases (solid opaque quad) into their own small pipeline.

## 5.8 Compute work: the threadgroup lesson, done right

This is where the CUDA video's lesson (threads per block) applies. It only matters for compute shaders.

### Where RustUI could use compute

| Job | Why GPU compute | Note |
| --- | --- | --- |
| Blur / glass (in-content) | Downsample-then-blur (dual Kawase) is far cheaper than a full-res Gaussian | Only if in-content glass is added (Part 3: deferred) |
| SDF glyph generation for the hybrid text path (Part 3 §4c) | Jump-flooding algorithm builds distance fields fast for large glyphs | CPU (`sdfer`) is fine for small counts; measure |
| Image downscale for avatars and previews | Parallel per pixel | On macOS prefer vImage / MPS, not hand-written code |
| GPU path rasterization (later) | Large vector graphics, node-graph canvases | Big project; only with a product need |

### Rules for every API

| Rule | Metal | D3D (HLSL) | Vulkan (GLSL/SPIR-V) | wgpu (WGSL) |
| --- | --- | --- | --- | --- |
| Set group size | `threadsPerThreadgroup` at dispatch | `[numthreads(x,y,z)]` | `local_size_x/y/z` | `@workgroup_size(x,y,z)` |
| Change size without rewriting | Any value at dispatch | Compile variants | Specialization constants | `override` constants |
| Hardware group width | `threadExecutionWidth` (32 on Apple) | `WaveGetLaneCount()` (32 or 64) | `subgroupSize` (8–128) | `subgroup_size` (with `SUBGROUP` feature) |
| Fast group operations | `simd_sum`, `simd_shuffle` | `WaveActiveSum` | `subgroupAdd` | `subgroupAdd` |

1. **Default to 64 threads per group** (8 × 8 for images). It is a whole multiple of the 8-, 16-, 32- and 64-wide groups most GPUs use. On 128-wide hardware (some Adreno modes) it fills only half a group, so the sweep must check that case (5.8a).
2. **Sweep and keep the winner per platform.** Run 32, 64, 128, 256, 512 and 1024 on each target GPU; pick by GPU time. `rustui-tools gpu-sweep` (GX-11) automates this.
3. **Bigger isn't better.** Large groups and heavy shared memory (Metal max 32 KB per threadgroup) mean fewer groups fit at once on a core. That is the video's 1,024-thread slowdown.
4. **Read memory in order.** Neighbouring threads should read neighbouring addresses. For images, use 2D groups matching the image layout.
5. **Fragment shaders may be just as good on tile GPUs.** For full-screen image effects on Apple, a fragment pass can use tile memory (and tile shaders) that compute cannot. Measure both before choosing compute.

## 5.8a Threadgroup size in detail

This expands the rules above. It applies to **compute shaders only**: vertex and fragment shaders (how RustUI draws quads, text and shadows) don't expose a group size, because the driver groups their threads itself.

### Hardware group width by vendor

GPUs run threads in fixed-width groups (Apple: SIMD-group, Nvidia: warp, AMD: wavefront, Vulkan: subgroup, D3D: wave). A threadgroup is cut into these groups. If the threadgroup is not a whole multiple of the width, the last group runs with idle lanes.

| Vendor | Hardware group width | Where RustUI meets it |
| --- | --- | --- |
| Apple (M-series, A-series) | 32 | macOS, iOS |
| Nvidia | 32 | Windows, Linux desktops and laptops |
| AMD | 64 (GCN); 32 or 64 (RDNA) | Windows, Linux |
| Intel | 8, 16 or 32 (chosen by the compiler per shader) | Most Windows and Linux laptops |
| Arm Mali | 16 (Valhall and later; older chips narrower) | Android |
| Qualcomm Adreno | 64 or 128 | Android, Windows-on-Arm |

No single size wins everywhere. 64 is the safest start, and a per-device sweep picks the real value.

### Limits you must read at runtime

| API | Hardware width | Max threads per group | Note |
| --- | --- | --- | --- |
| Metal | `pipeline.threadExecutionWidth` | `pipeline.maxTotalThreadsPerThreadgroup` (up to 1024) | The max is **per pipeline**: a shader using many registers may allow fewer than 1024. Read it after creating the pipeline |
| D3D11 | — | 1024 (`cs_5_0`) | No way to query the wave width |
| D3D12 | `WaveLaneCountMin/Max` (SM 6.0) | 1024 | SM 6.6 `[WaveSize(n)]` can require a width |
| Vulkan | `subgroupSize` | `maxComputeWorkGroupInvocations` | `VK_EXT_subgroup_size_control` can fix the width |
| wgpu | `subgroup_min_size/max_size` (`SUBGROUP` feature) | `max_compute_invocations_per_workgroup`, **default 256** | 512 and 1024 are refused unless higher limits are requested at device creation |

The wgpu default of 256 matters: a sweep up to 1024 that works on Metal fails on wgpu unless RustUI requests higher limits, and some devices can't grant them.

### How each API changes the size

| API | When the size is fixed | Cheapest way to try several sizes |
| --- | --- | --- |
| Metal | At dispatch time | Pass any size to `dispatchThreads`; Apple GPUs accept non-uniform grids, so no bounds check is needed in the shader |
| D3D11 / D3D12 | When the HLSL is compiled | Precompile 3 variants (64, 128, 256) with DXC, pick one at startup |
| Vulkan | At pipeline creation | Specialization constants for `local_size_x/y` |
| wgpu | At pipeline creation | WGSL `override` constants in `@workgroup_size` |

Outside Metal, the grid is `ceil(width / group) × ceil(height / group)`, and the shader must skip threads that fall past the image edge.

### Why bigger groups can be slower

This is the CUDA video's 1,024-thread result, in GPU-neutral terms. Each GPU core has a fixed number of registers, a fixed amount of threadgroup memory and a fixed number of group slots. A large group that uses many registers or a lot of threadgroup memory means fewer groups fit on the core at once, so the core has less work to switch to while it waits on memory. Rule: start small (64), grow only if the sweep says so, and keep threadgroup memory per group well under the limit (Metal: 32 KB).

### Per-platform setting in RustUI

Make the group size data, not a constant in shader code:

1. `rustui-tools gpu-sweep` (GX-11) runs each compute kernel at every allowed size on the current device and writes the winner to `gpu-tuning.toml`, keyed by backend + vendor ID + device ID + kernel name.
2. Release builds embed the file at compile time (same `build.rs` approach as R4's compile-time theme), so nothing is read from disk at startup.
3. At startup, RustUI looks up the current device. If it's not in the table, it uses **64** (8 × 8 for 2D kernels). The chosen value is applied through the dispatch size (Metal), a precompiled variant (D3D), a specialization constant (Vulkan) or an `override` constant (wgpu).
4. The R1 HUD shows the chosen size per kernel, so a wrong pick is visible.

### Candidate kernels in Stage R and later

| Kernel | Status |
| --- | --- |
| SDF/MSDF glyph generation | Planned path, section 5.8b (GX-13 to GX-15) |
| Blur / glass pyramid | Only if in-content glass is added (Part 3: deferred) |
| GPU path rasterization | Only with a product need (large vector canvases, node graphs) |
| Tile diffing (compare old and new frame tiles on the GPU to find damage) | **Not recommended.** Stage G already knows damage from the scene, which is exact and free; pixel diffing costs a full-frame read. Keep only as a debug check that Stage G's damage is complete |

### Performance-playbook line (for every platform port)

"Re-measure compute workgroup sizes on each new platform port with `rustui-tools gpu-sweep`, add the winners to `gpu-tuning.toml`, and never assume another platform's best size."

## 5.8b Compute for the SDF text path (Part 3 §4c)

The Makepad-style SDF text path is RustUI's best use of compute shaders, but only for **creating** glyph distance fields, never for drawing them.

- **Creating distance fields** (once per new glyph and size) is real, per-pixel parallel work: a good compute job.
- **Drawing text** each frame stays a normal fragment shader that samples the atlas. Compute doesn't help there.
- **Makepad builds its fields on the CPU** (Part 3: from a bitmap, via `sdfer`). GPU generation would be RustUI's own addition. Start on the CPU, and move to the GPU only where measurements show glyph creation hurts.

### When the GPU wins

Only when many glyphs are created at once:

- cold start on a 10,000-line file
- each new size during a zoom (13 → 20 pt)
- large Arabic or CJK text appearing at once

For the 1–5 new glyphs per keystroke, the CPU is fine. Sending such a tiny job to the GPU costs more than it saves.

### How to make the compute shader fast

1. **One dispatch per frame for all pending glyphs.** One glyph is tiny (a 32×32 field is 16 groups of 64 threads) and would leave the GPU mostly idle. Put all pending glyphs in one table buffer; each threadgroup looks up which glyph and which tile it handles. This matters more than anything else on this list.
2. **Compute exact distance from the outlines,** not from a bitmap. Each thread handles one texel and measures its distance to the glyph's curves. MSDF needs the outlines anyway, and the result is more accurate than working from a bitmap.
3. **Load each glyph's curves into threadgroup memory once.** About 200 curves ≈ 5 KB, well under Metal's 32 KB limit. All 64 threads then read curves from on-chip memory instead of main memory.
4. **Skip far-away curves per tile.** Each 8×8 tile only needs curves within the distance range (for example ±4 px). This often removes most of the work for complex glyphs such as Arabic ligatures.
5. **Threadgroup size: default 8×8 (64),** then sweep 8×4, 16×8 and 16×16 with `rustui-tools gpu-sweep` (GX-11). On Apple, 8×4 is exactly one 32-thread SIMD-group.
6. **Write straight into the atlas.** Run a compute pass before the main render pass, in the same command buffer. There's no CPU wait and no readback, and the render pass isn't split (rule 5.4c).
7. **Math in `f32`, storage in 8 bits.** Curve math needs full precision. Store `R8` for SDF, or `RGBA8` for MSDF with a true SDF in alpha (MTSDF).
8. **Do the cheap per-glyph steps on the CPU.** MSDF edge coloring and reading the curves happen once per glyph and can run on the task pool (Part 3 §4b, T7).

**Related, but not compute:** when a zoom stops, CoreText must create sharp bitmaps for the final size. Run that burst on the task pool and keep showing the SDF glyphs until the bitmaps are ready. That avoids a hitch at the end of the zoom.

### How to prove it

| Check | Measurement | Purpose |
| --- | --- | --- |
| Glyph creation time | µs per glyph, CPU vs batched GPU, for 1, 10, 100 and 1,000 pending glyphs | Sets the switch-over point (for example "GPU only above 32 pending glyphs") |
| Cold start | 10,000-line file, launch to first full frame, five pairs | Scene-level GAIN |
| Zoom | Frame time p50/p95 during a 13 → 20 pt zoom, five pairs | No hitch during or at the end of motion |
| Correctness | GPU field vs CPU reference: max difference ≤ 1/255; text fidelity bench (Latin, digits, Arabic) | Same output as the CPU path |

Tickets GX-13 to GX-15 (section 5.13) run after the CPU SDF path exists.

## 5.9 Software rendering (R6): when the "GPU" is the CPU

On WARP (Windows) and lavapipe/llvmpipe (Linux), every pixel is computed on CPU cores. Every rule above becomes 10–100× more important, and pixel count is everything.

- **Damage tracking + compositor damage (5.3d, 5.3e) first.** GPUI Fast 0.1.19 already adds Windows partial redraw for software rendering (Part 4); reuse it.
- **Turn off:** MSAA (use analytic anti-aliasing only), blur, large shadows (use 9-slice shadows or none), any intermediate pass.
- **Cap the frame rate** at 60 Hz (or 30 Hz for animations) when `is_software_rendering()` is true. A CPU rasterizer at 120 Hz takes CPU from the app.
- **Opaque pipeline split (5.3a) matters greatly**: llvmpipe also benefits from early depth reject.
- **Record frame time on the software path** (R6 measurement) per scene. No pass/fail, but it becomes the baseline for later tickets.

## 5.10 Battery and power

- **Don't wake the GPU for nothing.** Present-skip and display-link pause when idle are already in place; keep them.
- **Caret blink:** damage only the caret rect, use a CA layer or tiny present, and stop the timer when the window is hidden or unfocused (already on the battery ticket list).
- **Lower the refresh rate when calm.** On ProMotion, set `preferredFrameRateRange` to 120 Hz during scroll and drag, and let it drop for slow animations (spinner, caret). Makepad pins to the panel maximum to avoid a 30 Hz throttle (Part 3 E3), so measure both.
- **Pick the low-power GPU** on dual-GPU machines: DXGI `DXGI_GPU_PREFERENCE_MINIMUM_POWER`, wgpu `PowerPreference::LowPower`. On Intel Macs, set `NSSupportsAutomaticGraphicsSwitching` and prefer the integrated GPU.
- **Judge battery tickets by energy, not GPU milliseconds.** At low load the GPU lowers its clock, so the same work can show *more* GPU ms while using *less* power. Use GPU power (mW) × time as the verdict metric for battery tickets.

## 5.11 Cross-API cheat sheet

| Concept | Metal | D3D11 | D3D12 | Vulkan | wgpu |
| --- | --- | --- | --- | --- | --- |
| Load/store per pass | `MTLLoadAction` / `MTLStoreAction` | `ClearRenderTargetView` / `DiscardView` | Render pass begin/end access | `loadOp` / `storeOp` | `LoadOp` / `StoreOp` |
| Tile-only memory | `Memoryless` | — | — | `TRANSIENT` + `LAZILY_ALLOCATED` | — (`StoreOp::Discard`) |
| Partial present | Separate layers | `Present1` dirty + scroll rects | `Present1` | `VK_KHR_incremental_present` | — |
| Frame latency | `maximumDrawableCount`, semaphore | `SetMaximumFrameLatency` + waitable | Same (DXGI) | Fences, `present_wait` | `desired_maximum_frame_latency` |
| Pipeline cache | `MTLBinaryArchive` | (driver) | `ID3D12PipelineLibrary` | `VkPipelineCache` | `PipelineCache` (Vulkan) |
| GPU timestamps | `gpuStartTime`/`gpuEndTime`, counter sample buffers | `D3D11_QUERY_TIMESTAMP` + `DISJOINT` | Timestamp query heap | `vkCmdWriteTimestamp` | `TIMESTAMP_QUERY` feature |
| Compute group size | `threadsPerThreadgroup` | `numthreads` | `numthreads` | `local_size` / spec. constants | `@workgroup_size` / `override` |
| 16-bit math | `half` | `min16float` | `min16float` / `float16_t` (SM 6.2) | `float16_t` (`shaderFloat16`) | `f16` (`shader-f16`) |
| Software device | — | WARP | WARP | lavapipe (`CPU` device type) | `force_fallback_adapter` |
| Profiler | Xcode GPU capture, Instruments Metal System Trace, Metal HUD | RenderDoc, PIX (limited), vendor tools | PIX, RenderDoc | RenderDoc, Nsight, RGP | Backend's tool |

## 5.12 How to measure GPU work

Every GX ticket follows the five-pair rule. GPU tickets add these metrics:

| Metric | How | Used for |
| --- | --- | --- |
| GPU ms per frame, p50 / p95 | Command-buffer GPU start/end times (Metal) or timestamp queries (others), logged per frame | Speed tickets |
| GPU power (mW) and energy | `sudo powermetrics --samplers gpu_power -i 1000` on macOS; vendor tools elsewhere | **Battery tickets (main verdict)** |
| Memory read/write bytes | Xcode GPU counters (memory bandwidth), RenderDoc / PIX elsewhere | 5.3d, 5.4 tickets |
| Pixels shaded, overdraw | R1 overdraw heatmap (GX-1), GPU counters | 5.3 tickets |
| Upload bytes per frame | RustUI-side counter | 5.4d |
| Quick live check | `MTL_HUD_ENABLED=1` (Metal HUD) | Sanity only, never for verdicts |

Rules:

- Never judge GPU work by wall-clock frame time. CPU and GPU overlap.
- Take GPU captures (Xcode, RenderDoc) only to understand a frame, never as a benchmark: captures change timing.
- Measure with the R1 overlay **off** (existing rule), and with Metal HUD off.
- Record display size and scale factor with every result. GPU numbers on a 1080p external display don't transfer to a 5K panel.

## 5.13 Tickets GX-0 to GX-15

All run **after R0**, and after the Part 4 comparison of GPUI Fast 0.1.19's renderer redesign, so no ticket redoes upstream work. Same ticket rules: max 2 hours, one branch + one PR, five-pair measurement, a REGRESSION blocks merge, visual changes need side-by-side screenshots and owner approval.

| ID | Title | Platform | Measurement | Done when / expected |
| --- | --- | --- | --- | --- |
| GX-0 | GPU baseline: per-frame GPU ms + GPU power per scene (typing, hover, drag, scroll, log, idle) | macOS | GPU ms p50/p95, mW, memory bytes | Table written to `docs/perf/GX-0-gpu-baseline.md`. **Blocks all other GX tickets** |
| GX-1 | R1 overlay: overdraw heatmap mode + GPU ms in the HUD | All | Feature off = NEUTRAL | Heatmap shows the layer count per pixel; screenshot in PR |
| GX-2 | Audit partial-redraw strategy (5.3d): which of A/B/C Stage G uses, with file paths; memory traffic per typing frame | macOS | Memory bytes per frame | Written finding; if A or B, open GX-3 |
| GX-3 | Buffer-age partial redraw (strategy C) | macOS first | Memory bytes, mW, five pairs on typing/caret/idle | GAIN on energy in typing; pixel-identical output |
| GX-4 | Opaque / translucent pipeline split (5.3a) | All | Pixels shaded, GPU ms, mW | GAIN or NEUTRAL; identical screenshots |
| GX-5 | Rounded-rect interior split + shadow interior skip (5.3b, 5.3c) | All | GPU ms on large panels; mW | GAIN on hover/scroll scenes; owner visual approval |
| GX-6 | Instance-struct diet (5.4d): print sizes, shrink largest | All | Upload bytes, CPU per frame | Fewer bytes; CPU GAIN or NEUTRAL |
| GX-7 | Load/store + memoryless audit for every pass and target (5.4a–c) | macOS, then each port | Memory bytes | Table of every pass with its actions; fixes only where bytes drop |
| GX-8 | Private storage + lossless compression for atlases; dirty-region uploads | macOS | Memory bytes, upload bytes | NEUTRAL or GAIN |
| GX-9 | Drawable count 2 vs 3 + late drawable acquire, under G5 profile | macOS | Input-to-photon latency, frame drops | Owner picks per profile from data |
| GX-10 | Pipeline precreation + binary archive (5.6.2) with E4 | macOS | Cold start to first frame; first-use stalls | No first-use stall in a scripted UI tour |
| GX-11 | `rustui-tools gpu-sweep`: run each compute kernel at every size the device allows (32–1024; wgpu default max 256), write winners to `gpu-tuning.toml`, embed it at build time, default 64 (5.8a) | All | GPU timestamps | Tool and table exist; the R1 HUD shows the chosen size; used by any future compute ticket |
| GX-12 | Half precision in fragment shaders (5.7) | macOS | GPU ms, mW; fidelity bench | GAIN on energy and no visible change (text fidelity bench passes) |
| GX-13 | SDF glyph creation baseline on the CPU (`sdfer`), after the CPU SDF path exists (5.8b) | macOS | µs per glyph for 1/10/100/1,000 glyphs; cold start; zoom | Baseline table written; decides whether GX-14 is needed |
| GX-14 | Batched GPU SDF/MSDF generation from outlines, one dispatch per frame, written straight into the atlas, with the measured CPU/GPU threshold (5.8b) | macOS | Same as GX-13; GPU vs CPU field difference | GAIN on cold start or zoom; max difference ≤ 1/255; fidelity bench passes |
| GX-15 | Threadgroup sweep (8×4 to 16×16) + per-tile curve culling for GX-14 (5.8b) | macOS, then each port | `gpu-sweep` table; µs per glyph | Fastest size recorded per GPU; culling GAIN or removed |

Platform-port items (not tickets yet; they go into the **performance playbook**, one line each per platform):

- Windows: flip-model swap chain, `Present1` with dirty and scroll rects, frame-latency waitable object, WARP fallback (R6-1), check `DiscardView` use.
- Linux: wgpu present mode and frame latency, Wayland `damage_buffer` or Vulkan incremental present, lavapipe fallback (R6-2).
- Android / iOS / Windows-on-Arm: tile-GPU rules (5.2, 5.4) apply again, so re-run GX-7 there.
- Every port: re-run GX-0 baseline and GX-11 sweep on that platform's GPUs, and add the winners to `gpu-tuning.toml` (5.8a).

### Where GX fits with Stage R

| GX | Connects to | How |
| --- | --- | --- |
| GX-1 | R1 debug overlay | Adds mode **g. Overdraw heatmap** and a GPU-ms line to the HUD |
| GX-2, GX-3 | Stage G, G2-8d (early damage) | Makes damage pay off in memory traffic, not only shader work |
| GX-4, GX-5 | R6 effect lowering | Same code paths decide "cheap mode" on software rendering |
| GX-9 | G5 latency, Part 3 E3 display link | Same latency harness |
| GX-10 | Part 3 E4 precompiled shaders, T1 alloc thread | Pipeline creation moves to the alloc thread |
| GX-11 | Part 3 §4c SDF text, blur pyramid | Any compute kernel is sized by the sweep tool |
| GX-13 – GX-15 | Part 3 §4c hybrid CoreText + SDF text, T7 task pool | GPU generation only where the CPU baseline shows glyph creation hurts (cold start, zoom) |

### Expected payoff, plainly

- **Biggest:** GX-2/GX-3 (partial redraw that really saves memory traffic) and the Windows `Present1` dirty rects. These help battery on every platform and are essential on software rendering.
- **Medium:** GX-4 and GX-5 on large, layered windows (Chorus fullscreen with sidebars and panels), especially on Intel and AMD GPUs.
- **Small but cheap:** GX-6, GX-8, GX-12.
- **Conditional:** GX-14 and GX-15 pay off only for cold start and zoom; GX-13 decides whether they are worth doing.
- **Not a latency fix:** none of these lowers the ~25 ms input latency much. That stays with G5, the display link (E3) and the threading plan (T0–T4).

## 5.14 Sources for Part 5

- Apple, *Setting load and store actions* and *Metal Best Practices Guide: Load and Store Actions* (developer.apple.com)
- Apple WWDC20 *Optimize Metal Performance for Apple silicon Macs* and WWDC21 *Create image processing apps powered by Apple silicon* (TBDR, tile memory, memoryless attachments, half precision)
- Microsoft, *DXGI 1.2 presentation improvements: flip model, dirty rectangles, scrolled areas* and `IDXGISwapChain1::Present1` / `DXGI_PRESENT_PARAMETERS` reference (learn.microsoft.com)
- Zed commit `af8ea0d` "gpui: Remove blade, reimplement linux renderer with wgpu" (13 Feb 2026)
- Zed blog, *Windows progress report* (DirectX 11 backend)
- Let's Get Rusty, *Optimizing Rust Code on a GPU* (CUDA Oxide; threads-per-block tuning on Jetson)

---

# Part 6 — xgpui: what RustUI can borrow

Added 2 Dec 2026. Source: [gpui-luma-dev/xgpui](https://github.com/gpui-luma-dev/xgpui) at commit `5d5c93b` (1 Dec 2026), cloned and read directly. Claims were checked against the code; corrections to the first draft are marked **Checked:**.

## 6.0 Summary

xgpui isn't a competitor to RustUI. It solves a different problem (rich pixels for graphics-heavy apps), but it has several ideas worth borrowing. The best two, an identity and revision on every drawn item and cached layer pixels, feed directly into Stage G's early damage (G2-8d) and the drag and animation layers.

## 6.1 What xgpui is

- **A fork of Zed's GPUI**, captured through gpui-unofficial **1.30.2** (`upstream.json`, `docs/upstream/1.30.2-*`). License Apache-2.0. Updated almost daily: 10–44 commits a day in late November 2026, with date-based release tags (latest `release-2026-12-01-5d5c93b394d4`).
  - **Checked:** crates are versioned separately rather than as one "6.0.0" release. In `upstream.json`, core `xgpui` is 5.1.0 and the highest, `xgpui-macos`, is 6.1.0.
- **Agent-driven workflow.** A strict `AGENTS.md` governs the repo, the release tooling expects `codex/*` branches, and nearly all commits come from one maintainer at a very high rate. That fits "an AI agent does most of the work"; the repo doesn't say so in those words.
- **Goal:** graphics-heavy apps such as photo editors (README). It adds custom shaders, wide-gamut (Display P3) color, backdrop blur, layer effects (opacity, blend, filters), zero-copy GPU interop, Parley text with right-to-left support, variable fonts, SVG, curves and a 2D canvas.
- **Each addition is a separate opt-in crate** under `extensions/crates/` (`xgpui-canvas`, `xgpui-color`, `xgpui-curve`, `xgpui-gamut`, `xgpui-gpu-interop`, `xgpui-media`, `xgpui-parley`, `xgpui-shader`, `xgpui-shell`, `xgpui-svg`).
- **Its widget kit, xgpui-luma, is a separate project** with "lookless" controls: no built-in look ([xgpui-luma.dev](https://xgpui-luma.dev)).

## 6.2 How it compares to RustUI

| | xgpui | RustUI |
| --- | --- | --- |
| Base | Zed GPUI (gpui-unofficial 1.30.2) | Longbridge GPUI Fast 0.1.14 + GPUI Kit 0.9.1 |
| Goal | Richer pixels: color, effects, interop | Speed, low latency, low battery, macOS 27 look |
| Damage tracking | No | Yes (Stage G) |
| Frame pacing / latency target | No | Yes (G5, one-refresh target) |
| Fullscreen direct-to-display | No | Planned |
| Theme engine | No (lookless) | Stage B |
| Platforms | macOS, iOS, Windows, Linux, web | macOS first, all kept |

- **Code can't be copied across directly**, because the bases differ. The rule from Part 3 applies: turn upstream changes into plain-English specs and implement them in RustUI.
- **On speed, RustUI is ahead.** xgpui trades speed for features when needed.
  - **Checked:** the "36 → 46 ms" figure is real but narrow. In `xgpui-parley`, the glyph-atlas memory cap cut a stress case (48 px paragraph, scale 2, all subpixel placements) from 409 MiB to 56 MiB, and that case's third-cycle CPU draw p95 rose from 36.06 ms to 46.58 ms. The normal quantized case did not slow down (p95 1.43 → 1.32 ms). (`extensions/crates/xgpui-parley/README.md`)

## 6.3 Worth borrowing, best first

| # | Idea | Where in xgpui | Use in RustUI |
| --- | --- | --- | --- |
| 1 | **An identity and revision on every drawn item.** Each scene primitive gets a "command identity" (`next_command_identity()`) that survives when GPUI reuses a cached view; animations get a new revision when they change. The renderer then knows exactly which items changed. | `gpui/crates/gpui/src/scene.rs` | The base for **G2-8d (early damage)** and for caching drag and animation layers. Also the natural input for R2 `PaintOnly` damage and GX-3 buffer-age redraw |
| 2 | **Cached layer pixels.** A subtree is drawn once to a texture and reused while its revisions are unchanged. | Scene and renderer layer code | Matches the **drag and animation layers** in the merge plan. Use the same rule as Makepad's `cache_bg`: cache only surfaces measured as costly |
| 3 | **Upstream import tool** `tools/release-sync` (Rust; replaced their Python scripts). Three-way review (old upstream, fork, new upstream); only files the fork never changed are replaced automatically; edited files must be ported by hand. Writes a per-release accounting, API ledger and comparison JSON. | `tools/release-sync/`, `docs/upstream/<version>-accounting.md`, `-api-ledger.md`, `-comparison.json` | Exactly what Stage R needs for tracking GPUI Fast and GPUI Kit after the merge (Part 4). A good hard test case for **Chorus** |
| 4 | **Benchmarks that count instead of time.** `#[gpui::bench]` plus `bench_metrics` count CPU instructions, heap allocations and context switches. | `gpui/crates/gpui/src/bench_metrics.rs`, `app/bench_context.rs`, `gpui-platform/benches/` | Counts are far less noisy than wall time, so fewer paired runs are needed and Codex tickets finish faster. Add to **`rustui-tools`**, next to the five-pair rule (counts as a first filter, five pairs for the verdict) |
| 5 | **Lab registry.** `labs.toml` lists every demo and probe, `just labs` opens a menu, and CI checks the list. `AGENTS.md` requires every new UI feature to appear in a lab. | `apps/xgpui-ext-lab/labs.toml`, `tools/lab/` | Makes **screenshot-approval tickets** easier: each UI ticket names its lab view, so the owner opens the exact screen to approve |
| 6 | **Right-to-left text with Parley** | `extensions/crates/xgpui-parley` | Arabic support for the **localization stage**. Compare with GPUI Kit 0.10's RTL layout (Part 4) and keep CoreText for certified small text (Part 3 §4c) |
| 7 | **Features already in Zed's GPUI:** AccessKit accessibility, a frame-time debug overlay, a hang detector, hot reload | `gpui/crates/gpui/src/_accessibility.rs` and others | Use Zed's versions as the **spec** for R1 (overlay), R4 (hot reload), R5 (AccessKit) and T8 (watchdogs) instead of designing from scratch. Check first whether GPUI Fast already has them |
| 8 | **For later platform ports and the performance playbook** | | |
| 8a | GPU device-loss recovery with backoff, and env vars that fake a loss for tests (`XGPUI_FAULT_GPU_LOSS_AFTER=<seconds>`, `XGPUI_FAULT_GPU_RECOVERY=fail`) | `gpui-linux/src/linux/gpu_recovery.rs`, `gpui-windows/src/gpu_fault.rs` | Add to R6 and each port; the fake-loss env vars make it testable in CI |
| 8b | Fence-based freeing of GPU resources on Windows | `gpui-windows` renderer | Windows port; same idea as the alloc thread (Part 3 §4b T1) |
| 8c | Reading the Linux power-saver mode (UPower power-profiles-daemon) as a `PowerMode` | `gpui-linux/src/linux/power.rs` | Lower the frame rate or effects when the battery is low (section 5.10). The macOS equivalent is Low Power Mode (`isLowPowerModeEnabled`) |
| 9 | **For UI Studio:** `xgpui-canvas` has a 2D camera and a median-split BVH for rectangle queries and hit-testing | `extensions/crates/xgpui-canvas/` | Node graphs and canvases in UI Studio. **Checked:** level of detail (thumbnail LOD) and cached canvas layers are listed as follow-ups in its README, not built yet |

## 6.4 Skip for now

Wide-gamut color, the custom shader pipeline and curves. They add cost to every frame, and the theme stage must add none. Revisit wide-gamut only if a product need appears (for example image previews in Chorus).

## 6.5 Where Part 6 fits with Stage R

| xgpui idea | Connects to | Order |
| --- | --- | --- |
| 1 Command identity + revision | G2-8d, R2 `PaintOnly`, GX-3 | First spec, right after R0 (G2-8d is the planned return point after Stage R) |
| 2 Cached layer pixels | Drag and animation layers, Part 3 `cache_bg` | With item 1 |
| 3 `release-sync` | Part 4 upstream tracking, Chorus | Before the first post-merge upstream import |
| 4 Count-based benches | `rustui-tools`, five-pair rule | Early: it speeds up every later ticket |
| 5 Lab registry | Screenshot-approval tickets, Storybook idea (Part 3 §3b) | With R1 |
| 6 Parley RTL | Localization stage, Part 3 §4c text bench | Localization stage |
| 7 Zed features as spec | R1, R4, R5, T8 | Each R ticket's "Code findings" step |
| 8 Device loss, fences, power mode | R6, performance playbook | Platform ports |
| 9 Canvas BVH | UI Studio | UI Studio rewrite |

Next step: one Codex prompt that turns items 1 and 2 into a spec for the damage-tracking work (G2-8d).

---

# Part 7 — Stage R decisions and backlog from other chats

Added 2 Dec 2026. This part gathers Stage R content from other Claude chats (21 Nov – 2 Dec 2026) that Parts 1–6 didn't yet include. Each item names its source chat. Where a later decision replaced an earlier view, the later one is marked as current.

## 7.1 How the fork decision was reached

| When | View | Status |
| --- | --- | --- |
| Late Nov (*RustUI ticket workflow review*) | "Not now": a fork loses free upstream updates and means maintaining all platform code. Proposed a middle path where RustUI-owned **new files** inside the vendored crates are edited directly and patches are kept only for small hooks. Decide later with an "upgrade cost" number (patches carried, 92 at the time, and the time to rebase onto GPUI Fast 0.2.x) | Replaced |
| Late Nov (*RustUI GitHub repository access*) | Merge justified only if all hold: ≥10% GAIN on a visible scene that no reversible patch can reach; upstream stops tracking Zed or blocks an essential change; patch upkeep > ~1 day/month; owner accepts owning the macOS platform layer. Suggested a "lab fork with a patch funnel" | Replaced |
| 22 Nov | Owner decision: the merged framework is a committed project (rustui2), not a lab | Current (Part 3) |
| 29 Nov | Owner decision: Stage R, fork GPUI Fast and GPUI Kit and merge into RustUI, no patches, no hooks | **Current** |

Two points from that history still hold:

- **Layers themselves cost almost nothing.** Rust optimizes across crates, and wrapper calls are inlined. RustUI's ~0.6 ms over raw GPUI is real work (theme, styling, editor), not layering. Stage R's gain comes from **redesigns that cross RustUI, Kit and GPUI Fast at once** (R-DOC, R-SYNTAX, R-RENDER, early damage G2-8d), not from removing layers.
- **The price of the fork is upstream tracking.** That's why the upstream-to-spec pipeline (7.4) must exist before R0 starts.

## 7.2 Recommended order and exit gates

Source: *RustUI ticket workflow review* (1–2 Dec). The owner's 29 Nov note left "B or R first" undecided; the recommendation below is **R before B**.

**Why R before B:** Stage B restyles every component, and Stage R moves and reshapes those same components (Kit merged into RustUI). B first means writing the theme engine twice. The only reason for B first is if Chorus needs the macOS 27 look soon, since B shows visible results quickly and R doesn't.

**Why G2-8d after R:** early damage needs hooks deep in GPUI's view caching. As patches that's fragile; after R it's ordinary code. Building it before R means building it twice.

**Order:**

1. Finish Stage P (P3b timing budgets, v0.6.0 release ticket with the performance playbook).
2. Release **v0.6.0** from `main` as the stable fallback (the future `rustui0`), with all of G5 and P inside.
3. **Build the upstream-to-spec pipeline** (7.4) before forking, so the first sync works from day one.
4. **Stage R:** R0 pure merge first, then R-DOC as the first backlog ticket (7.3), then R1 → R6 (Part 1).
5. **Stage B** on the merged code.
6. **G2-8d**, then the other G items that need deep access.

**R0 exit gates:**

- all tests pass;
- performance equal to v0.6.0 by paired measurements (NEUTRAL or GAIN, Part 1 rule 1);
- platform code kept;
- **fork lightly:** keep upstream's file layout and names where possible, and add RustUI code in new files, so upstream specs stay easy to apply.

**Ticket shape:** R is the biggest and riskiest stage so far. Split R0 like G5: merge crate by crate and measure after each step, never one big move.

**Consistency note:** "Stage R starting with R-DOC" (Stage P chats) and "R0 first, then R1 → R6" (Part 1) fit together. R0 is always first. R-DOC is the first backlog ticket after R0 and doesn't depend on the R1 overlay, so it can run before or alongside R1. The owner picks.

## 7.3 Stage R backlog from Stage P: R-DOC, R-SYNTAX, R-RENDER

Source: *RustUI ticket workflow review*, tickets P4-2 to P4-4 (Dec 2026). Codex recorded these in `docs/stage-r/R-BACKLOG.md` during P4-3a (draft PR #208), each with goal, scope, acceptance metrics and fork rationale.

### Why they exist: the typing evidence

- Each keystroke in the 10,000-line editor (~248 KB of text) made about **10 whole-document copies**: conversions between string types, 2 full rebuilds just to check "did the text change?", and 5 copies in the binding code generated by RustUI's macro. Real apps inherit those, not just the Lab. That is ~2.5 MB per key plus buffer growth, matching the 3.7–5.8 MB measured.
- Removing about half of them (P4-2, `RUSTUI_P4_EDITOR_BORROW_TEXT`, opt-in, merged as #207) cut memory requests by **45%** over 200 keys with identical behavior, but gave **no CPU gain**: on an M1, the copies cost well under 1% of the ~18 ms keystroke.
- **It's still wrong:** the cost grows with the **document size**, not the edit. A 5 MB file would mean ~50 MB of copies per key.

### The three tickets

| Ticket | Goal and scope | Acceptance | Why it needs the fork |
| --- | --- | --- | --- |
| **R-DOC** | One authoritative rope model. The editor, the owner binding and the syntax worker share **versioned, read-only snapshots** (sharing costs a pointer). Changes travel as edit transactions (range, inserted/deleted text, revision) delivered as deltas. The full string is built only on explicit request. Revision checks replace whole-document equality. Covers external text changes, undo/redo, IME, Unicode, selection, read-only mode and observers. Replaces Kit's `InputState::value()` materialization and the binding macro's document clones | **Zero whole-document copies per ordinary key**; allocation bytes per key scale with the edit, not the document | Changes RustUI's public binding API, the binding macro and GPUI Kit's text input together |
| **R-SYNTAX** | Revision-coalesced background parsing; persistent parse scratch where supported; a strategy for delimiter edits (opening/closing comments and strings) based on the P4-3 edit-type matrix. Colouring stays off the input path with no stale results. Also receives anything P4-4 (Enter without a synchronous full parse) can't do with a small hook, such as shared tree access between Kit's highlighter and input | Measure **ordinary edits separately from delimiter edits**, which legitimately invalidate large syntax regions (owner's note) | Syntax state is shared across Kit's highlighter, input and RustUI's binding |
| **R-RENDER** | Buffer reuse across frames for prepaint, scene primitives, sprite gathering/sorting and highlight style arrays, with retained-memory limits | Warm bench plus native smoothness checks | Deep inside GPUI Fast and Kit; patch-heavy today |

### Measurement tools ready for them

- **Warm headless bench (P4-3a):** 63.7–64.9× faster than the fresh-context bench (2,000 keys in ~5.3 s instead of 339 s), A/A NEUTRAL, work counts matched key for key, live-heap growth 1.08 MB against a 2 MB limit.
- **Two numbers per key** (owner's correction): **Immediate** CPU (key to frame built) and **Total** CPU (including all background work finishing). That stops a change looking faster just by moving work off the timer.
- **Compare identical edit sequences**, not identical state across different successive keys.

## 7.4 Upstream-to-spec pipeline (prerequisite for R0)

Source: *RustUI ticket workflow review* (late Nov). The owner's approach: **port intent, not code.**

### Tool parts

1. **Clean upstream copy:** a vendor branch holding untouched GPUI Fast and Kit, one commit per upstream version. Never edited.
2. **Diff report:** for example `upstream_diff 0.1.14 0.1.20`, listing every upstream change grouped as bug fix / performance / feature / refactor, with files touched and size.
3. **Path map:** records where upstream files live in RustUI after the merge (e.g. upstream `kit/src/input/state.rs` → `rustui/src/editor/state.rs`), updated whenever code moves.
4. **Ledger per upstream release:** every change marked adopted / not affected / skipped, with the reason and the upstream commit link (keeps Apache/MIT attribution).

### Diff → spec → RustUI code, with proof

1. **Spec per change:** type, the problem in plain English, expected behavior, edge cases, upstream commit link.
2. **Keep the tests, not just the words:** an upstream test that was added or changed is translated into a RustUI test, because plain English loses exact numbers, odd cases and macOS quirks.
3. **Bug fixes start with a failing test in RustUI.** It fails → implement the fix. It passes → mark "not affected" and skip.
4. **Second-agent check:** a separate agent compares the spec with the diff ("does the spec say everything the code change does?").
5. **Triage:** pure refactors and renames get "no behavior change → skip".
6. **Performance changes** go through the five-pair rule, because "make X faster" means nothing without a measurement.

xgpui's `tools/release-sync` (Part 6, item 3) is a working example of the three-way review and ledgers. Part 4 lists the first real input: GPUI Fast 0.1.15–0.1.20 and GPUI Kit 0.10–0.12.

### Chorus as the runner

The upstream syncs will run inside Chorus, as a hard, repeatable test of its capabilities:

| Chorus layer | Upstream sync |
| --- | --- |
| MissionSpec | "Bring GPUI Fast 0.1.14 → 0.1.20 improvements into RustUI" |
| RunSpec | One per upstream change: the plain-English spec |
| HarnessSpec | Rules: failing test first, second-agent spec check, five paired measurements for performance |
| ProofPacket | The RustUI test that failed and now passes, the ledger entry, measurements, PR link |

Why it's a good benchmark: upstream already wrote the fix, so there is an answer key; it repeats every release; and it covers reading code, writing specs and tests, implementing, verifying and honestly saying "not affected".

**Scores per run:** % of changes triaged correctly; % of specs passing the second-agent check; % of bug-fix tests that reproduced the bug; % adopted without human fixes; time and cost per change.

**First mission:** a small slice, about **10 upstream bug fixes**.

## 7.5 Slint and egui review: what was taken, covered and skipped

Source: *RustUI Stage R reflection* (1 Dec). Part 1 holds the resulting R1–R6 ticket. This adds the reasoning and the items not taken.

### Speed reality

Only one feature makes RustUI faster:

- **R2 reactive properties** saves CPU inside a view that did change, for example a status counter or a log line count ticking in a big view. It doesn't help GPU work (Stage G covers that) or editor typing (text layout dominates). Hence the R2-0 gate: build it only if `render()` + layout ≥ 20% of frame time in a key scenario.
- **Maybe, small: precomputed layout for static parts** (Slint-style). Toolbars and fixed panels keep their layout result instead of running Taffy each frame. Not a ticket. Only if layout shows clearly in profiles (R2-0 measures that share).
- **Everything else is developer comfort, not speed:** binding helpers, hot reload, the debug overlay (it finds slow spots, it doesn't remove them). AccessKit adds a small cost.

### Already covered (no work)

- **Big widget library:** GPUI Kit already has tables, docking, color pickers and charts.
- **Auto-IDs for temporary state:** GPUI already has `window.use_keyed_state`.

### Skipped

- **Full egui immediate mode.** It rebuilds and redraws everything whenever anything changes (a blinking caret redraws the whole window), the opposite of damage tracking and the battery goals. egui does sleep when idle. Take its **ergonomics** (binding helpers, overlay), not its engine.
- **A custom software renderer** (Slint-style). Months of work with no gain on macOS. **Replaced** after the owner's question about GPU-less Windows and Linux PCs by R6: use the OS's software driver (WARP, lavapipe), which takes days, not months. Real cases are VMs, remote desktops, servers and broken drivers; most "no GPU" PCs actually have integrated graphics.

### Debug overlay: smallest useful first version

1. Repaint flashing
2. Frame-timing HUD with a red bar for missed frames
3. "Why it redrew" counter

These three cover Stage G, latency and battery work right away. Layout boxes and the hover inspector follow (R1-4). The overlay waits for Stage R because it needs paint timing, damage regions and `notify()` sources, which today means patches and hooks. It is also a good first test that the merged code is easy to work in.

### AccessKit is more than accessibility

It gives RustUI a machine-readable description of the UI (role, name, state, position of every element):

1. **UI tests by name** ("click Save") instead of pixel coordinates; today Codex relies on screenshots and Python scripts.
2. **AI agents operating apps,** including agents driving the Chorus cockpit.
3. **Built-in macOS features:** Voice Control, Full Keyboard Access, Switch Control.
4. **Dev tools:** `rustui-tools a11y-dump`, diffed between versions; find unnamed widgets and untranslated labels before localization.
5. **UI Studio:** an inspector showing role and state with no extra code.

It is proven in egui, Slint, Bevy and Xilem.

## 7.6 Threading: verdict before the fork decision

Source: *RustUI ticket workflow review* (late Nov), reviewing the Makepad thread split (Part 3 §4b). The owner deferred the threading decision until current RustUI work is finished; this is input for that decision.

**For speed: mostly no.**

1. A keystroke is a chain (key → state → layout → paint → encode → GPU), and threads don't shorten a chain; they add hand-off delays. Encode is only **0.14 ms**.
2. The main thread is already light: **3.5 ms per key vs AppKit's 4.2 ms**, and it waits on macOS only **0.03 ms** per key (median).
3. Splitting work doesn't reduce total CPU; it adds syncing and scene copies. Battery doesn't improve. The real CPU cost (the highlighter) already runs on background threads, and G5-L9 cut it by doing less work (−37% process CPU per key).
4. Makepad has this design, and its keystroke path is slower (it waits for the next refresh).

**Where it is genuinely right: smoothness under load.** No freezes when one frame takes 50 ms, and the UI keeps animating during live resize and menu tracking (macOS blocks GPUI's main thread then).

**Costs:** T4 (moving GPUI's `App` off the main thread) was "effectively a fork". **After R0 that objection goes away**, but the work is still large. Snapshots one frame old can make the IME candidate window lag, a real risk for **Arabic** input.

**Recommendation:**

- **Now (cheap):** T0 slow-frame detection on hover, drag, scroll and resize (the main-lag meter exists from G5-L5), and T8 watchdog logging a stack for any main-thread stall over 100 ms.
- **Only if T0 proves the need:** T3 render thread, when real workloads exceed the 8.3 ms frame budget on the main thread.
- **T4–T6 only if** freezes during resize or with menus open become a real problem in Chorus. Test Arabic and Japanese IME before adopting (T5).

## 7.7 Sources for Part 7

Claude chats (claude.ai):

- *RustUI ticket workflow review* (through 2 Dec 2026): fork trade-off and middle path, upstream-to-spec pipeline and Chorus mapping, R-before-B order and exit gates, Stage P → Stage R backlog (R-DOC, R-SYNTAX, R-RENDER), threading verdict
- *RustUI Stage R reflection* (1 Dec 2026): Slint and egui review, debug overlay, AccessKit, software fallback, R-PLAN prompt
- *RustUI GitHub repository access* (22 Nov – 1 Dec 2026): merge-justification conditions, rustui2 report (Part 3), this document's Parts 1–4

---

# Part 8 — GPUI Fast on the GPU: how it paints, and how to paint faster

2 Dec 2026 · Adil Bouzoubaa

## Summary

GPUI Fast already paints like a small game engine: one render pass per frame, shapes drawn by math in shaders, a depth trick that skips pixels hidden under opaque rectangles, and cached GPU tiles for scrolling. Its big wins are on the CPU side (retained views, scroll layers). On the GPU side, three costs remain on every frame, even when only one label changed: every pixel of the window is painted again, every shape is sent to the GPU again, and macOS recomposites the whole window.

So the best next gains come from doing less GPU work per frame, not from switching renderer. After two rounds of research, the top six for RustUI are:

1. **Measure GPU time and power first.** Read each command buffer's GPU start and end time, so every idea can pass your 5-pair GAIN/NEUTRAL/REGRESSION rule.
2. **Let macOS composite the scroll tiles.** Turn GPUI Fast's 512 px tiles into Core Animation layers, as Firefox does. A pure scroll then moves layers and the app paints nothing.
3. **Paint only the pixels that changed.** Redraw only the damaged rectangle into a kept back buffer, or split the window into layers so only the changed one is updated.
4. **Give every shape a depth value, and cut rounded boxes into an opaque middle plus thin edges.** Chrome's Skia Graphite gained about 15% on an M3 with depth for every draw; GPUI Fast uses it only for square, solid boxes.
5. **Clean up the scene before drawing.** Drop shapes hidden under opaque ones, merge same-colour neighbours. A 2026 study got 18.7% average faster rasterization in Chrome with four such rules.
6. **Draw just in time, and slower when it does not matter.** Use CAMetalDisplayLink deadlines (macOS 14+) for drag and scroll, and let the spinner and caret run at 30 Hz or less so ProMotion can lower the refresh rate.

For text and vector shapes, the strongest new options are HarfBuzz 14's GPU text library (Slug-based, Metal shaders included, no atlas) and Rive's one-pass path method. For Stage B, macOS 26+ offers NSGlassEffectView, so RustUI can get real Liquid Glass from the system instead of drawing its own blur. Every concept used in this doc is explained in plain words in the next section, and listed in the Glossary at the end.

## Key concepts in plain words

Everything in this doc rests on a dozen ideas. Each is explained here once, with a concrete example.

### 1. Who does what in a frame

The CPU decides what to draw: it walks the UI and writes a list of shapes ("a grey box at x=10, y=20, 200 × 40", "the letter A in white at x=14"). The GPU decides the colour of every pixel: it runs a small program, a shader, once per pixel each shape covers. The display shows the result. Example: a window of 3456 × 2234 pixels has about 7.7 million pixels; if the GPU repaints all of them for a caret blink, that is 7.7 million shader runs for one changed line.

### 2. Painting a pixel costs work, and painting it twice costs double

Shading a pixel means running the shader for it. Overdraw means a pixel is shaded more than once in the same frame: the window background, then a panel on top, then a card on the panel, then text on the card. Only the top layer is visible, but the GPU may have paid for all four. Most of the ideas in this doc are ways to shade fewer pixels.

### 3. Opaque vs blended

An opaque shape hides everything under it completely (a solid grey box). A blended shape mixes its colour with what is already there: soft antialiased edges, rounded corners, shadows, transparent colours, text. Blending needs the colour underneath, so the GPU must draw the layers below first. Opaque shapes are cheap; blended shapes force overdraw.

### 4. The depth trick (depth buffer, early rejection)

Games use a depth buffer: one extra number per pixel saying "how close is what I drew here". If a pixel is already covered by something closer, the GPU skips the shader for anything behind it. GPUI uses this for 2D: it draws opaque boxes first and gives each one a depth matching its paint order. Example: a sidebar background covers 300 × 1000 pixels; the window background behind it is never shaded there. Today this works only for square, solid, borderless boxes, which is why rounded cards miss out.

### 5. Apple GPUs work in tiles (TBDR)

Apple Silicon GPUs cut the screen into small tiles and finish one tile at a time in fast on-chip tile memory, writing to main memory only at the end. This is called tile-based deferred rendering (TBDR). Two consequences: blending and depth tests are cheap because they happen on chip, and the GPU removes hidden pixels of opaque shapes by itself (hidden surface removal) — but only for shapes drawn without blending. A memory-only buffer, like GPUI's depth buffer, can even be memoryless: it lives only on chip and costs no RAM.

### 6. Shapes drawn by math (SDF and analytic coverage)

GPUI does not build triangles for a rounded box. It draws a plain rectangle and, for each pixel, the shader computes the signed distance to the rounded shape: negative inside, positive outside, near zero on the edge (an SDF, signed distance field). From that distance it computes coverage: how much of the pixel the shape covers, 0 to 1. That gives smooth antialiased edges at any size with no extra memory. Paths (charts, vector icons) use the same idea with curves: count how many curve edges lie to the left of the pixel (winding) to know if it is inside.

### 7. Instances and the instance buffer

Instead of one draw command per box, GPUI sends one draw for many boxes: a single rectangle plus a list of per-box data (position, colour, corner radii). Each entry is an instance; the list lives in the instance buffer. Today the whole list is rebuilt and copied every frame, even when 99% of it is the same as last frame.

### 8. Atlases

Text and icons are rasterized once into small images packed into one big texture, the atlas (like a sheet of stickers). Drawing the letter "A" then means copying its patch from the atlas. Fast for small text; but every new size needs a new patch, so zooming text keeps filling the atlas.

### 9. Drawables, presenting, and the compositor

The GPU paints into a drawable, a screen-sized image owned by the window's CAMetalLayer. Presenting hands it to macOS. Three drawables rotate (triple buffering) so the GPU can paint the next while one is shown. macOS's WindowServer is the compositor: it combines all windows and layers into the final screen image. If an app's window is one big layer, any change makes the WindowServer recombine that whole layer. A fully opaque, fullscreen window can skip that step: direct-to-display.

### 10. Damage and partial redraw

Damage is the area that actually changed since the last frame (the caret's 2 × 20 pixels, one price cell). Partial redraw means painting only the damage. CAMetalLayer has no built-in way to present only part of a frame, so you either keep your own back buffer and copy it, or split the window into several layers so macOS updates only the changed one.

### 11. Frame timing: display link, deadline, latency

A display link is a timer tied to the screen refresh (every 8.33 ms at 120 Hz). Latency is the time from your key press or mouse move to the photons on screen. Starting to draw too early adds latency; too late misses the refresh. A deadline (targetTimestamp) tells you the latest safe moment to finish. ProMotion screens can lower their refresh rate to save power when nothing needs 120 Hz.

### 12. Retained vs immediate mode

Immediate mode rebuilds the whole UI description every frame. Retained mode keeps what did not change and rebuilds only the rest. GPUI is immediate mode; GPUI Fast adds retention on the CPU side (views reused, layout kept, scroll tiles cached). The open question in this doc is how to carry that retention through to the GPU.

## How one frame reaches the screen

A frame runs in eight steps, all on the main thread, from a display tick to a queued present. Studied at gpui-fast commit `f0a91cf` (1 Dec 2026). Paths are under `crates/`.

1. **A tick wakes the window.** macOS 14+ uses the view's CADisplayLink; older systems use a shared CVDisplayLink (`gpui_apple/src/display_link.rs`, `gpui_macos/src/window.rs` FrameSource). Nothing is drawn unless the window is dirty. After a key press, `draw_after_input` draws at once instead of waiting up to one refresh.
2. **The CPU builds the scene.** Retained views are reused, spliced or rebuilt; the result is flat arrays of primitives: quads, shadows, paths, underlines, mono sprites (text), poly sprites (images, emoji), surfaces (video), native-view holes. A uniform grid gives each primitive its draw order, replayed for unchanged bounds (`gpui/src/fast/bounds_tree.rs`).
3. **Scroll tiles are rasterized first.** Each scroll layer is cut into 512 × 512 device-pixel tiles. Only missing or changed tiles are drawn, in their own command buffer committed before the frame. Budget: 64 MB per window, unused layers dropped after 120 frames (`gpui_apple/src/fast/layers/`).
4. **All shapes are written to one GPU buffer.** Every primitive of the frame is copied into one shared, write-combined MTLBuffer from a pool (it doubles when full, up to 256 MB). It is returned to the pool when the GPU finishes (`write_instances`, `InstanceBufferWriter` in `metal_renderer.rs`).
5. **One render pass opens.** Target: the drawable (BGRA8Unorm, optional Display P3), cleared. A Depth32Float depth buffer is Memoryless on Apple GPUs, so it lives only in on-chip tile memory and costs no RAM bandwidth.
6. **Opaque pass, front to back.** Every quad that is a solid, fully opaque, square, borderless rectangle is drawn first, newest first, writing depth. No blending.
7. **Main pass, in paint order.** Batches are drawn in order with depth testing on. Each quad gets its own depth; other batches take the depth of the quads before them. A pixel already covered by a later opaque rectangle fails the depth test and is never shaded. One instanced draw per batch (4 vertices × N instances); a new batch starts at each change of type or atlas texture.
8. **Present.** `presentDrawable` is queued on the command buffer, then committed. The layer keeps up to 3 drawables. An opaque window with no native views is eligible for direct-to-display. During live resize and while native views show, it presents inside the Core Animation transaction instead, so the window and its content move together.

GPUI Fast's own additions on top of upstream GPUI here are steps 2–3 (retention, scroll tiles), rounded clips for nested content, native window composition (one CAMetalLayer per GPUI surface, sharing the device and atlas), and dynamic texture uploads. The opaque depth pass and the analytic path shader came with the upstream Zed code it imported.

## The shaders

Every shape is a screen rectangle (two triangles) whose fragment shader computes coverage with math, so edges stay sharp at any scale and no geometry is built on the CPU. All live in `gpui_apple/src/shaders.metal` (1,355 lines).

| Primitive | How the pixel is computed | Cost notes |
| --- | --- | --- |
| Quad (box, card, border) | Signed distance to a rounded rectangle; separate inner distance for borders; dashed borders; solid, linear-gradient (with 4×4 Bayer dither) or pattern fills; Oklab colour mixing | A "simple" flag returns the colour at once for plain solid quads; complex ones run the full branchy path |
| Opaque quad | Flat colour, writes depth | Cheapest; only square, solid, borderless, alpha = 1 |
| Shadow | Blurred rounded rectangle with an erf approximation (Evan Wallace's method), one draw, no blur pass | Constant cost per pixel, no matter the blur radius |
| Path (charts, icons drawn as vectors) | Slug-style analytic coverage: curves are binned into tiles on the CPU with a "backdrop" winding count; each pixel casts a left and an up ray, counts crossings, weights the nearest one | Exact antialiasing, no MSAA, no stencil; cost grows with curves per tile. Tessellated shapes cached (2,048 shapes / 16 MB) |
| Text (mono sprite) | Glyph rasterized once by CoreText into an A8Unorm atlas, with subpixel-x variants; shader samples alpha × colour | Cheap; grayscale AA only on Metal (no subpixel/LCD sprites) |
| Image, emoji (poly sprite) | Sampled from a BGRA8Unorm atlas; optional rounded corners, grayscale, opacity | Always blended, even fully opaque photos |
| Surface (video) | Two CVMetalTexture planes (Y and CbCr) converted to RGB in the shader | Zero-copy from CoreVideo |
| Scroll tile | Drawn as a normal poly sprite whose texture id points to a tile | Composite costs one textured quad per visible tile |

Atlases start at 1024 × 1024 and grow up to 16384, packed with etagere's bucketed allocator. Blending is standard "source over" done on gamma-encoded values (the target is BGRA8Unorm, not an sRGB format), the same as most native macOS drawing.

## Where the GPU still does extra work

**Superseded for owned RustUI with Stage G enabled:** the upstream full-window shading observation below does not describe all RustUI frame modes. See Part 9 §§9.2–9.5 for the verified opt-in partial-paint/shift/skip paths, fallbacks and the remaining presentation-copy audit.

The CPU side of GPUI Fast is incremental; the GPU side mostly is not. Each gap below is read from the code, with the cost it causes.

| Gap | Evidence in the code | What it costs |
| --- | --- | --- |
| Every frame shades the whole window | The pass always uses `MTLLoadAction::Clear` and redraws every batch; CAMetalLayer has no partial present | A blinking caret on a fullscreen 16-inch M1 Max (3456 × 2234) still shades about 7.7 million pixels per frame |
| Every shape is uploaded again | `write_instances` copies all primitives of the scene into a fresh pooled buffer each frame, even ranges reused from the last frame | CPU copy + memory traffic grow with window size, not with what changed |
| The opaque path is narrow | `is_opaque_rectangle` needs solid fill, alpha 1, no rounded corners, no border; images never qualify | With a macOS 27 look (rounded cards, bordered panels) almost nothing is opaque, so almost every pixel is blended and shaded in layers |
| Big blended fragments | Large rounded panels, glass-like fills and gradients run the full quad shader on every pixel of the box, though only the edges need the distance math | Wasted ALU on interior pixels |
| Batches break often | A new draw starts at every change of primitive type or atlas texture, and the viewport is reset per batch for depth | Many small draws in text-heavy, mixed UIs |
| One thread does it all | Scene building, tile rasterizing, encoding and presenting run on the main thread | Input handling waits behind GPU encoding |
| Pacing, not deadlines | CADisplayLink only paces; the renderer grabs the next of 3 drawables and presents at once | No known "finish by" time, so a frame can sit in the queue for an extra refresh |
| Scroll repaint frames are heavy | A layer repaint paints five viewports of content; lists have layers turned off (`LIST_LAYERS`) | 5–6.5 ms repaint frames vs 0.6 ms normal, per GPUI Fast's own numbers |

Most of these are known trade-offs, not bugs: GPUI Fast's rule is that a retained frame must equal the frame drawn from scratch, byte for byte, and keeping the renderer simple is part of how it proves that.

Three more gaps showed up while comparing GPUI Fast with other renderers:

- **Atlases skip Apple's free compression.** Scroll tiles are Private textures, which Apple GPUs compress losslessly; the text and image atlases are Shared (`metal_atlas.rs`), so every glyph read uses full memory bandwidth.
- **Text is sent glyph by glyph.** Each glyph is a full sprite record (bounds, transform, clip, colour, atlas tile). A line of 80 characters is 80 records, every frame, even if the line did not change.
- **Small animations run at full refresh.** A spinner or a blinking caret drives the display link at the screen's maximum rate, so a ProMotion screen cannot drop to a lower, cheaper refresh rate.

## When GPUI Fast's savings switch off

The gaps above are about painting. These are moments when GPUI Fast falls back to drawing everything from scratch, or drops its scroll tiles; each one sends the full cost back to the GPU.

| Moment | What happens | Evidence | Why it matters for RustUI |
| --- | --- | --- | --- |
| While anything is dragged | Retention is turned off: every view is rebuilt every frame | `cx.has_active_drag()` in `fast/retained.rs`; architecture doc | Drag is your most critical target, and it is exactly when GPUI Fast saves nothing |
| Window refresh, resize, focus change, inspector, first frame after accessibility turns on | Every view drawn from scratch; scroll layers dropped on resize | architecture doc, "When nothing is retained" | Live resize repaints everything every frame |
| Scroll content not over one solid opaque colour | Scroll layer bypassed (gradient, translucent window, rounded corner inside the viewport) | architecture doc, "The same pixels" | A macOS 27 look with glass or gradient sidebars would turn scroll tiles off |
| Focused text input, popovers or anchored elements inside the scrolled content | Scroll layer bypassed | architecture doc, "Positions that application code sees" | Forms and editors scroll without tiles |
| A scroll container nested inside another layer, a fast scrollbar drag, or a jump to an item | Scroll layer bypassed for that frame | `fast/layers/policy.rs` | Jumps cost a full repaint, then a layer repaint on the next frame |
| Lists (`uniform_list`, `list`) | No scroll layers at all (`LIST_LAYERS` off) | architecture doc, "Lists" | Big tables, logs and chat lists get no tile savings |
| Paths (charts, sparklines) in scrolled content | Never put in tiles; redrawn over the tiles every frame | architecture doc, "Paths" | Chart-heavy views keep full path cost while scrolling |
| Content that changes on most frames | Layer demoted to bypass | `fast/layers/policy.rs` | A live trading table scrolls without tiles |

Not studied in this doc: the Linux (wgpu) and Windows (Direct3D 11) renderers, the CoreText glyph-rasterizing cost, and the CPU-side path binning.

## Better techniques, ranked

Ranked by expected value for RustUI on Apple Silicon. Gains are estimates to be proven with your 5-pair rule, not measured results.

| # | Technique | What it does, in simple terms | Expected gain | Effort | Watch out for |
| --- | --- | --- | --- | --- | --- |
| 1 | GPU timing per frame | Read `GPUStartTime` / `GPUEndTime` on each command buffer, and counter samples per pass. Log them next to CPU frame time | Makes every other row measurable | Low | Do this first |
| 2 | Damage-limited redraw, option A: back buffer | Keep a private window-size texture. Each frame: scissor to the damage rectangle, Load instead of Clear, draw only primitives that touch it (the bounds grid already knows), then copy the back buffer to the drawable | A caret blink shades a few hundred pixels instead of ~7.7 million; big battery win on near-idle screens | Medium | The copy is still full-window (~31 MB per frame at 3456 × 2234); must stay pixel-identical to a full redraw |
| 3 | Damage-limited redraw, option B: Core Animation tiles | Split the window into a grid of CALayers backed by IOSurfaces; redraw and mark changed only the tiles that changed. Firefox and Chrome both did this on macOS for partial present | Saves GPU and WindowServer work; the best battery option | High | Not for fullscreen: keep Direct mode there, as you already decided |
| 4 | Opaque segments for rounded and bordered boxes | Cut a rounded card into an opaque middle (goes to the opaque pass) plus thin edge strips (blended, with the distance math). Also send images with no alpha channel to an opaque path | Far fewer blended pixels in a macOS 27 style UI | Medium | Seams between segments; check with the pixel oracle |
| 5 | CAMetalDisplayLink deadlines | macOS 14+ gives each update a drawable, a `targetTimestamp` to finish by and a `targetPresentationTimestamp`. Start building the frame as late as is safe (late latching for drag and scroll) | Lower and steadier input-to-photon time | Low–medium | Keep CVDisplayLink for macOS 13 and below |
| 6 | Shape data kept on the GPU | Keep instance data per retained view in a GPU arena; for reused views, copy the range on the GPU (blit) or point to it, and upload only rebuilt views | Upload cost follows what changed, like the CPU side already does | Medium–high | Ranges shift when a spliced view changes size |
| 7 | Specialized quad pipelines | Split the one big quad shader into small variants (plain, rounded, border/dash, gradient) with Metal function constants | Less branching and register use per pixel | Low–medium | More pipeline switches; measure both ways |
| 8 | Fewer batch breaks | Put atlas pages in a texture array or an argument buffer, so text and icons on different pages share one draw; merge batches whose bounds do not overlap | Fewer draw calls in text-heavy screens | Medium | Order must stay correct where shapes overlap |
| 9 | Render thread | The main thread hands the finished scene to a render thread that writes buffers, encodes and presents (your planned Makepad-style model) | Input never waits behind GPU encoding | High | Atlas and tile caches must be shared safely |
| 10 | Slug for large or zooming text | Draw glyphs straight from their outlines with the same Slug-style shader GPUI Fast already uses for paths; no atlas entry per size | Smooth zoom and size animations with no glyph re-rasterizing | Medium | Keep the CoreText atlas for small UI text, which matches the system look best |
| 11 | Native Liquid Glass for Stage B | Put NSGlassEffectView (macOS 26+) under transparent GPUI regions, using GPUI Fast's native composition; fall back to NSVisualEffectView | Real system glass at no GPU cost to you | Medium | A transparent layer loses direct-to-display; use it only in chrome areas |
| 12 | Metal 4 command model | MTL4CommandBuffer, argument tables, residency sets and command allocators cut CPU encoding cost. Needs Apple7+ (M1 qualifies) | Small for UI, which has few draws | Medium | Needs macOS 26+; keep the Metal 3 path |
| 13 | vello_cpu as software fallback | Use Linebender's CPU renderer (SIMD, multithreaded) for your planned GPU-less Windows/Linux fallback | Covers Stage R's software-rendering requirement | Medium | Still experimental; its sibling vello_hybrid was at 0.0.6 in Jan 2026 |

## New techniques found in 2024–2026 work

These come from other renderers (Firefox, Chrome, Rive, HarfBuzz, small GPU-driven libraries) and Apple's docs, not from GPUI Fast. Each one names a part of GPUI Fast it could replace or extend.

| Technique | Who uses it, with what proof | How it applies to GPUI Fast | Expected effect |
| --- | --- | --- | --- |
| Hand scroll tiles to the OS compositor | Firefox WebRender's native compositor: tiles become OS layers. On Windows it cut package power from ~3.8 W to ~2.2 W and GPU use from ~71% to ~8%. Firefox 149 added a new "layer compositor" on macOS in 2026 | GPUI Fast already has 512 px scroll tiles and one CAMetalLayer per surface. Make each tile an IOSurface-backed CALayer; a pure scroll then just moves layers, and the app draws nothing | Scrolling and static frames cost almost no app GPU time; biggest battery win |
| Depth for every draw + reorder opaque draws | Skia Graphite (Chrome on Mac since July 2025): every draw gets a painter's-order z; opaque draws are re-sorted to cut state changes. About +15% MotionMark on an M3 | GPUI uses depth only for square opaque quads. Give sprites, images and segmented rounded boxes a z too, and sort the opaque ones by pipeline and texture | Fewer batches and less overdraw |
| Single-pass path coverage in tile memory | Rive Renderer: coverage accumulated in pixel local storage (raster order groups on Metal), no separate "cover" step, fully batchable. Interior triangulation took one file from 375 to 525 fps on Apple Silicon | Replace the per-pixel curve loop in `path_tile_fragment` for big or many paths (charts, sparklines, vector icons) | Faster charts; one draw for all paths |
| GPU-driven 2D renderer (one draw call) | onedraw (Metal, 2025): a compute pass bins SDF shapes into screen tiles; one draw renders everything; blending happens in the shader | Upload the scene once, let the GPU bin it, then draw quads, text and shadows in one call | CPU encode near zero; draws drop to one. Must be measured: Apple GPUs already bin in hardware |
| Text from outlines, ready-made | HarfBuzz 14 (Apr 2026) ships libharfbuzz-gpu: Slug-based glyph rendering with Metal shaders included, no atlas, small-size antialiasing added in April 2026 | Use it for large, zooming or animated text, and for big Arabic/CJK fonts that bloat the atlas | No glyph re-rasterizing on zoom; less atlas memory |
| Mesh shaders for text | AMD GPUOpen: a whole string drawn with one mesh-shader dispatch; only the string is uploaded. Metal has mesh shaders since Metal 3 (M1 included) | GPUI uploads one large sprite record per glyph. Upload a compact glyph run instead (glyph id + advance) and build the quads on the GPU | Much smaller per-frame uploads in text-heavy views |
| Lower shading rate where it is blurred | Apple's MTLRasterizationRateMap is meant for "areas affected by blur effects"; Apple's demo scene saw 31% shorter frames | If Stage B draws its own blur or glass, shade those regions at a lower rate | Cheaper custom glass and blur |
| Compressed atlases | Apple GPUs compress Private textures losslessly, which saves bandwidth and power. GPUI Fast's tiles are already Private, but its sprite atlases are Shared | Upload glyphs and images with a blit into a Private atlas | Less memory bandwidth on every text-heavy frame |
| Lower frame rate per animation | Apple: dropping one secondary animation from 60 to 30 fps saved up to 20% of battery drain | Let the spinner, caret and progress bars ask for 30 Hz or less via `preferredFrameRateRange`, so ProMotion can drop the whole screen's refresh | Battery, with no visible loss |
| A scene optimizer before drawing | 2026 study of Chrome: four rewrite rules for wasteful draw sequences gave 18.7% average faster rasterization on Graphite/Metal, up to 3.58× | Add a cheap pass over GPUI's scene: drop shapes fully hidden by opaque ones, merge same-colour neighbours, turn masks into clips | Less GPU work for free, in most real screens |

Today a 32 px scroll makes GPUI Fast composite its cached tiles into a full new frame, and macOS then recomposites that whole window. With compositor tiles, the app only moves layers and paints the few tiles entering at the edge; macOS reuses everything else.

## Where each finding came from

Three sources fed this doc, and they carry different weight.

| Source | What it gave | How sure |
| --- | --- | --- |
| Reading GPUI Fast's code (commit `f0a91cf`) | How a frame is built and painted; every gap in "Where the GPU still does extra work" | Checked line by line in the code |
| Web research, 2024–2026 | Everything in "New techniques found"; Slug, Metal 4, CAMetalDisplayLink deadlines, NSGlassEffectView, Core Animation partial updates, the two-drawable warning | From the linked pages; numbers are other projects' results, not RustUI's |
| Standard graphics practice | Back buffer + scissor, opaque segments for rounded boxes, specialized shaders, merging batches, GPU timestamps; the "What not to adopt" reasoning | Well-known techniques; none measured in RustUI yet |

## Context: where upstream GPUI is going

These facts do not change the painting itself, but they matter for Stage R.

- **Zed keeps Metal on macOS.** When Zed replaced its Linux backend (Blade) with wgpu in Feb 2026, it kept the Metal renderer on macOS for performance and hardware support. The wgpu switch gave about 20% less CPU time on Linux, with similar GPU time.
- **Zed is putting less time into GPUI as a standalone framework in 2026**, focusing on its own needs; a community edition (gpui-ce) was started. Reported by a Korean developer blog, not by Zed directly. This supports your plan to own the renderer in the rustui2 fork.
- **Zed already enabled direct-to-display** by marking the Metal layer opaque for non-transparent windows (zed#44334); GPUI Fast inherits it.
- **Another Rust app already uses system glass with Metal.** The Rio terminal's window crate puts its CAMetalLayer on top of an NSGlassEffectView (macOS 26), with a fallback when the class is missing — a working pattern for Stage B.
- **Newer Apple chips compress more for free.** M5 adds texture compression for reads and writes in render and blit work, so the same RustUI build gets cheaper on newer Macs without code changes.
- **Skia added an option to avoid the depth buffer** (`fAvoidDepth`, Milestone 152), falling back to analytic paths. Depth is a gain on most hardware, but even Skia keeps a way to turn it off: RustUI should keep one too, for A/B measurement.

## Explained further: Liquid Glass and Slug

Two follow-up questions answered in the same study chat (2 Dec 2026), not in its document.

### Native Liquid Glass (ranked row 11, Stage B)

- **What it is:** Liquid Glass is Apple's see-through, blurred "glass" look. In macOS 26, AppKit added ready-made views that draw it: `NSGlassEffectView` and `NSGlassEffectContainerView`. macOS itself paints the blurred background behind them, so the app runs no blur shader at all.
- **What it offers:** only a corner radius, a tint colour and a style with two cases. The look can't be tuned further.
- **How Rio does it:** Rio is a terminal written in Rust, with a Metal renderer like GPUI's. In glass mode, its window's content view is an `NSGlassEffectView`, and Rio's own drawing view (WinitView) sits inside it. Rio marks its `CAMetalLayer` as not opaque, so it composites on top of the glass.
- **In plain terms:** the glass view is at the bottom, Rio's Metal view is inside it and draws text and UI, and wherever Rio's pixels are transparent the system glass shows through.
- **For RustUI Stage B:** use the same pattern, or use GPUI Fast's native composition to put a glass view only under the sidebar or toolbar. Keep `NSVisualEffectView` as the fallback below macOS 26; Rio also falls back when the class doesn't exist.
- **Cost:** a transparent layer can't use direct-to-display, so keep glass to the window chrome. It is not an option in fullscreen, where Direct mode was chosen.

### What Slug is (ranked row 10, "Text from outlines")

- **The idea:** a way to draw text and vector shapes straight from their curves on the GPU, instead of from pre-made bitmaps of each letter, with full resolution independence. Eric Lengyel invented it in 2016.
- **How it works:** each letter is one rectangle. For each pixel inside it, the shader casts an imaginary ray to the left and one upward, and counts the curve edges each crosses. An odd count means inside, an even count outside. A crossing very close to the pixel counts partly, which gives smooth edges.
- **Licence:** it was patented until 2038, but Lengyel dedicated the patent to the public domain permanently, effective 17 March 2026. This answers the patent caution in Part 3 §3b (see Part 0, note 8).
- **Already in GPUI Fast:** its path shader (charts, vector icons) is an adapted version; the code comment says "adapted from Slug".
- **Ready to use:** HarfBuzz 14 ships GPU text rasterization based on Slug, with no intermediate bitmap atlas and with Metal shaders included.
- **Where it helps:** large, zooming or animated text, and big Arabic fonts that fill the glyph atlas. For small UI text, the current bitmap approach is cheaper and matches the macOS look better.

## What not to adopt, and why

These look attractive but would cost more than they return for a UI made of boxes, text and icons.

- **A full Vello (GPU compute) renderer.** Vello shines on heavy vector art with thousands of complex paths. GPUI's instanced distance-field quads are already close to the minimum work for rectangles and text, and its path shader already uses the same tile-and-coverage idea. Study Vello's sparse-strip design for the path pipeline and the software fallback, not as a replacement.
- **MetalFX frame interpolation.** It invents frames between real ones, which adds at least one frame of delay. That is the opposite of your one-refresh latency target.
- **MSAA.** Every GPUI shader already computes exact edge coverage; MSAA would multiply memory and bandwidth for no visible gain.
- **Two drawables instead of three.** It looks like less latency, but developers on Apple's forums report that two drawables fight the macOS compositor and cause stalls. Lower latency by drawing later (row 5), not by starving the queue.
- **Indirect command buffers and GPU-driven culling.** Built for scenes with tens of thousands of draws; a UI frame has tens to hundreds, and the CPU already culls.
- **Linear-light blending by default.** It is more "correct", but text and thin lines then look lighter than native macOS apps. Keep gamma blending; consider linear only for gradients and image scaling.

## Suggested order for RustUI

Start with measurement, then cut shaded pixels, then latency, then structure. Each step is one ticket family, proven with 5 matched off/on pairs (GAIN / NEUTRAL / REGRESSION / INCONCLUSIVE) on GPU time and package power, not only CPU time.

1. **GPU timing and power** (ranked row 1). Add GPU frame time and energy to `rustui-tools`. Scenes: caret blink, spinner, streaming table, drag, scroll, each fullscreen and windowed. Nothing below is judged without it.
2. **Cheap wins, one ticket each:** lower frame rate for small animations; Private compressed atlases; a scene clean-up pass (drop hidden shapes, merge neighbours). Small code, measurable quickly.
3. **Paint only what changed** (ranked row 2). Your Stage G partial redraw and present-skip may already cover part of this; first check what still shades the full window per frame. Keep Direct mode in fullscreen.
4. **Native compositor tiles** (new technique 1). Turn the 512 px scroll tiles into Core Animation layers so scrolling moves layers instead of repainting. This also delivers most of ranked row 3. Windowed mode only; fullscreen stays Direct.
5. **Depth for every shape + opaque segments** (ranked row 4, new technique 2). Before or with Stage B, because the macOS 27 look puts rounded corners everywhere.
6. **CAMetalDisplayLink deadlines** (ranked row 5). Fold into G5 late latching; CVDisplayLink below macOS 14.
7. **Specialized shaders and fewer batch breaks** (ranked rows 7–8). Keep only what wins.
8. **Stage R structural work:** GPU-kept shape data (row 6), render thread (row 9), mesh-shader text runs, one-draw GPU binning, Rive-style paths, Metal 4 (row 12), vello_cpu fallback (row 13). These change renderer structure, so they belong in the fork, where upstream-compatible patches no longer matter.
9. **Feature-driven, when a real screen needs it:** HarfBuzz GPU text for zoom and big fonts; system glass for Stage B chrome; lower shading rate for any custom blur.

## Sources for Part 8

- [longbridge/gpui-fast](https://github.com/longbridge/gpui-fast) source at commit `f0a91cf`, including `docs/architecture.md`, `metal_renderer.rs`, `shaders.metal`, `fast/frame.rs`, `fast/layers/`, `display_link.rs`, `window.rs`
- [GPUI Fast README](https://raw.githubusercontent.com/longbridge/gpui-fast/main/README.md) — benchmark claims
- [Zed: *Leveraging Rust and the GPU to render user interfaces at 120 FPS*](https://zed.dev/blog/videogame) — origin of the quad, shadow (Evan Wallace) and sprite design
- [*Slug algorithm now in public domain* (Hackaday, Mar 2026)](https://hackaday.com/2026/03/20/slug-algorithm-for-on-gpu-rendering-of-fonts-with-bezier-curves-now-in-public-domain) and [*A decade of Slug*](https://mathewsachin.github.io/blog/2026/03/18/decade-of-slug.html)
- [Vello sparse strips (vello_cpu, vello_hybrid)](https://skia.googlesource.com/external/github.com/linebender/vello/+/refs/heads/main/sparse_strips) and [vello_hybrid on lib.rs](https://lib.rs/crates/vello_hybrid)
- [Apple: *Discover Metal 4* (WWDC25)](https://developer.apple.com/videos/play/wwdc2025/205/), [*Understanding the Metal 4 core API*](https://developer.apple.com/documentation/metal/understanding-the-metal-4-core-api.md), [Metal feature set tables](https://developer.apple.com/metal/feature-sets/)
- [Apple: CAMetalDisplayLink](https://developer.apple.com/documentation/quartzcore/cametaldisplaylink.md) and [CAMetalDisplayLink.Update](https://developer.apple.com/documentation/quartzcore/cametaldisplaylink/update.md)
- [Apple: *Tailor your apps for Apple GPUs and TBDR*](https://developer.apple.com/tutorials/data/documentation/metal/tailor-your-apps-for-apple-gpus-and-tile-based-deferred-rendering.md)
- [Apple forums: *Running 120Hz with low latency on M1 Max*](https://developer.apple.com/forums/thread/763426) — two vs three drawables
- [Mozilla bug 1491456: tiling the window into CALayers for partial present](https://bugzilla.mozilla.org/show_bug.cgi?id=1491456), and [Chromium: Mac delegated rendering](https://chromium.org/developers/design-documents/chromium-graphics/mac-delegated-rendering)
- [Apple: *Build an AppKit app with the new design* (WWDC25), NSGlassEffectView](https://developer.apple.com/la/videos/play/wwdc2025/310/) and [NSGlassEffectContainerView](https://developer.apple.com/documentation/appkit/nsglasseffectcontainerview.md)

Second research round:

- [*Introducing Skia Graphite* (Google, Chrome blog)](https://blog.google/chromium/introducing-skia-graphite-chromes/) and [Skia release notes](https://github.com/google/skia/blob/main/RELEASE_NOTES.md) — depth for every draw, `fAvoidDepth`
- [Mozilla bug 1602803: native compositor power on Windows](https://bugzilla.mozilla.org/show_bug.cgi?id=1602803); [bug 1617498: WebRender native compositor](https://bugzilla.mozilla.org/show_bug.cgi?id=1617498); [bug 2017791: layer compositor on macOS](https://bugzilla.mozilla.org/show_bug.cgi?id=2017791); [bug 1494775: picture caching](https://bugzilla.mozilla.org/show_bug.cgi?id=1494775)
- [Rive Renderer, Khronos talk slides](https://www.khronos.org/developers/linkto/rive-render-for-webgl) and [Rive commit: interior triangulation for PLS](https://skia.googlesource.com/external/github.com/rive-app/rive-cpp/+/0b1562d6e58b6d4c9f3caaf09b9e139732f673ea%5E%21/)
- [onedraw: GPU-driven 2D SDF renderer](https://github.com/Geolm/onedraw)
- [HarfBuzz 14 release (Phoronix)](https://www.phoronix.com/news/HarfBuzz-14.0-Released) and [hb-gpu pull request](https://github.com/harfbuzz/harfbuzz/pull/5878)
- [AMD GPUOpen: font rendering with mesh shaders](https://gpuopen.com/learn/mesh_shaders/mesh_shaders-font_and_vector_art_rendering_with_mesh_shaders), and [Apple: Metal mesh shaders (WWDC22)](https://developer.apple.com/videos/play/wwdc2022/10162)
- [Apple: MTLRasterizationRateMap](https://developer.apple.com/documentation/metal/mtlrasterizationratemap.md), and [WebGPU issue 450 (31% frame-time figure)](https://github.com/gpuweb/gpuweb/issues/450)
- [Apple: *Optimizing texture data*](https://developer.apple.com/documentation/metal/optimizing-texture-data.md), and [Apple tech talk: M5 GPU](https://developer.apple.com/videos/play/tech-talks/111431/)
- [Apple: *Power down: improve battery consumption* (WWDC22)](https://developer.apple.com/videos/play/wwdc2022-10083)
- [*Optimizing Skia rasterization in Chrome* (arXiv 2603.23696)](https://arxiv.org/html/2603.23696v1)
- [Zed replaces Blade with wgpu on Linux](https://news.lavx.hu/article/zed-editor-replaces-blade-with-wgpu-for-linux-rendering); [Korean blog on GPUI's direction](https://wikidocs.net/blog/@jaehong/7620/); [zed#44334 direct-to-display](https://git.secluded.site/zed/commit/098adf3bdd9b875b8dcf360888d1aa0068265005)
- [rio-window `glass.rs` (NSGlassEffectView + CAMetalLayer)](https://docs.rs/crate/rio-window/0.5.0-alpha.1/source/src/platform_impl/macos/glass.rs)

## Glossary

Every term used in Part 8, in plain words (51 terms, from the original document). The key concepts above explain the most important ones with examples.

| Term | Meaning in plain words |
| --- | --- |
| Antialiasing (AA) | Softening a shape's edge pixels so it does not look jagged; GPUI computes it exactly per pixel |
| Atlas | One big texture holding many small images (glyphs, icons), like a sticker sheet |
| Back buffer | A private image you keep between frames, so you can repaint only part of it |
| Batch | A group of shapes drawn with one draw call; a new batch starts when the shape type or texture changes |
| Blending | Mixing a shape's colour with what is already on screen, for transparency and soft edges |
| Blit | A fast GPU copy from one image or buffer to another |
| Command buffer | The list of GPU work for one frame, sent to the GPU in one go |
| Compositor | The system part (WindowServer on macOS) that combines windows and layers into the final screen image |
| Core Animation layer (CALayer) | A rectangle of content that macOS composites; moving or changing one layer does not touch others |
| Coverage | How much of a pixel a shape covers, from 0 (none) to 1 (full) |
| Damage | The part of the window that changed since the last frame |
| Deadline (targetTimestamp) | The latest moment a frame must be finished to make the next screen refresh |
| Depth buffer | One number per pixel saying how close the drawn thing is; lets the GPU skip hidden pixels |
| Direct-to-display | macOS showing a fullscreen opaque app's image without recompositing it; lowest latency and power |
| Display link | A timer tied to the screen refresh (CADisplayLink, CVDisplayLink, CAMetalDisplayLink) |
| Draw call | One command asking the GPU to draw a batch of shapes |
| Drawable | The screen-sized image the GPU paints into, then hands to macOS |
| Fragment shader | The small GPU program that computes one pixel's colour |
| Frame pacing | Spacing frames evenly so motion looks smooth |
| Hidden surface removal (HSR) | Apple GPU hardware skipping pixels covered by opaque shapes; does not work for blended shapes |
| Imageblock / tile memory | Fast on-chip memory where an Apple GPU keeps a tile's pixels while working on it |
| Immediate mode | Rebuilding the whole UI description every frame |
| Instance / instance buffer | Per-shape data (position, colour, radius) for one draw that paints many shapes; the buffer holding it |
| IOSurface | A shareable image in memory that both your app and the WindowServer can use, the basis of layer-based compositing |
| Late latching | Reading input as late as possible before drawing, to cut latency |
| Latency (input-to-photon) | Time from an input event to the changed pixels on screen |
| Lossless texture compression | Apple GPU hardware storing Private textures compressed, with no quality loss, saving bandwidth |
| Memoryless | A texture that lives only in on-chip tile memory and never uses RAM |
| Mesh shader | A GPU stage that creates geometry itself, e.g. all glyph quads of a string from a short list |
| Metal 4 | Apple's 2025 Metal API with cheaper command encoding (argument tables, residency sets, command allocators) |
| MSAA | Multi-sample antialiasing: shading several samples per pixel; not needed when coverage is computed exactly |
| Opaque | Fully hiding what is under it; cheap to draw and lets the GPU skip hidden pixels |
| Overdraw | Shading the same pixel more than once in one frame |
| Partial redraw | Repainting only the damaged area instead of the whole window |
| Pixel local storage (PLS) / raster order groups | Letting a shader read and update a pixel's own data in tile memory, in draw order; used by Rive for one-pass paths |
| Present | Handing a finished drawable to macOS to show |
| ProMotion | Apple's variable-refresh screens (up to 120 Hz) that slow down when nothing needs speed |
| Rasterization rate map | A Metal map that shades some screen areas at lower resolution, e.g. under blur |
| Render pass | One stretch of drawing into a target, from clear to store |
| Retained mode | Keeping unchanged UI work between frames and rebuilding only what changed |
| Scene | GPUI's per-frame list of all shapes to draw, in paint order |
| Scissor | A rectangle that limits drawing to one area |
| Shader | A small program that runs on the GPU |
| SDF (signed distance field) | A function giving each pixel's distance to a shape's edge, negative inside; used to draw smooth shapes |
| Slug | Eric Lengyel's algorithm for drawing glyphs and paths straight from their curves on the GPU; public domain since Mar 2026 |
| Sparse strips | Vello's newer method that stores only the pixel strips along shape edges; powers vello_cpu and vello_hybrid |
| TBDR (tile-based deferred rendering) | How Apple GPUs work: finish the screen one small tile at a time in on-chip memory |
| Tile (scroll tile) | In GPUI Fast, a cached 512 × 512 image of scrolled content, reused while scrolling |
| Triple buffering | Rotating three drawables so the GPU can paint one while another is shown |
| Winding | Counting curve crossings around a pixel to know if it is inside a path |
| WindowServer | The macOS process that composites all windows to the screen |


---

# Part 9 — GPU architecture refinements: damage-proportional rendering and partial presentation

2026-12-06 · Owner manifesto and technical review. Documentation-only proposal; no implementation, performance verdict, or change to operating defaults. Current-state code references are pinned to [foundation 44f728296](https://github.com/abouzoubaa/rustui2/tree/44f7282966fd8b7150868d0edd8cfcf91810912b). Recheck at execution time; R-FIX-1 remains active separately.

## 9.1 Goal and non-negotiable constraints

RustUI2 aims to surpass competing UI frameworks in speed, responsiveness, resource usage and energy efficiency on macOS, Windows, Linux, iOS/iPadOS, Android and WebAssembly. This is a **strategic objective, not a measured claim of current superiority**. GPUI Fast is our accelerated foundation, not a competitor to remove. Use one SwiftUI-like public RustUI API, one canonical component implementation and one state model; own all active modifications as ordinary source. A portable core handles scene identity, damage, measurement and text/layout contracts, with native fast paths in each backend. Preserve native OS-version visual fidelity, accessibility, RTL/LTR, ligatures, native IME, selection, and every original performance gate. Where widgets have no historic OS-native counterpart, apply that OS's native design language. Preparation of theme data should be performed at build time where feasible; runtime changes and startup are separate from steady-state drawing. Web may use one compiled appearance. Existing platform implementation deferrals (including wasm after MVP) remain; nothing here authorizes a port or changes the Stage R sequence.

R0 migration and R-LATEST-V remain mandatory before new product optimization experiments. All R-FIX, R-PERF, R-TOOLS and R-UNIFY work and owner decisions stay intact. No lost tests, relaxed work budgets, rebaselined visuals, masked cost, or exceptions. This section refines existing GX/P7/E/T tickets instead of duplicating them.

## 9.2 Painting, presentation and scanout are different

Imagine a 1000 × 1000 pixel editor window. A blinking 2 × 20 pixel caret damages 40 pixels (actual dirty bounds may include old/new positions and AA margins).
1. Painting produces the correct changed pixels in a retained GPU-accessible texture. Stage G already implements partial painting and retains everything else.
2. Presentation publishes the completed content to the operating system. On the existing retained-texture path this can still require a full-window copy/composite into a drawable, even when only 40 pixels were painted.
3. Scanout is the display controller reading the composited image to drive the physical panel. The OS/driver controls panel self refresh and partial update opportunities; RustUI cannot directly write arbitrary physical screen pixels.

Apple Silicon uses unified memory. A private Metal texture is GPU-accessible in unified system memory, not a separate discrete VRAM pool. An uncompressed 3840 × 2160 BGRA8 image is 33,177,600 bytes (about 33 MB decimal); a full-image copy logically reads and writes that amount (~66 MB combined). Do not infer physical DRAM traffic from those numbers: compression, caching, blending, WindowServer and scanout alter actual traffic. No measured 60× saving is established. A full-image copy is not proven to explain historical input latency. Earlier approximately 50 ms observations remain unsourced for this document unless the exact Stage P/PX-2 evidence and latency definition are located; do not use that value as a baseline or acceptance target.

The engineering opportunity is to make CPU changes, GPU uploads, painting and presentation cost follow *what changed*, not window size, while preserving the existing Direct path and every Stage G proof.

## 9.3 Audited current state and implemented-versus-new matrix

Paths below refer to owned source at the pinned foundation, not an assumed upstream state. “Implemented but unqualified” means implementation exists but the relevant performance, platform or owner gate is not independently closed. “Implemented and verified” is bounded to the cited correctness or isolated evidence only, never blanket Stage R validation.

| Item | Status | Current finding / evidence | Related work |
| --- | --- | --- | --- |
| Procedural vertices | IMPLEMENTED BUT UNQUALIFIED | [shaders.metal:81–94](../../crates/rustui-gpui-fast-apple/src/shaders.metal#L81) uses vertex_id and instance ID, with repeated procedural unit-quad patterns | Preserve; GX-6 |
| Instanced drawing and scene batching | IMPLEMENTED BUT UNQUALIFIED | [metal_renderer.rs:1088](../../crates/rustui-gpui-fast-apple/src/metal_renderer.rs#L1088), texture binds at 1320/1382; native ordering tests in RENDERING.md | P7-05 |
| Rounded box and analytic coverage/shadows | IMPLEMENTED BUT UNQUALIFIED | [shaders.metal](../../crates/rustui-gpui-fast-apple/src/shaders.metal) quad/shadow paths; ordinary analytic shadow does not require a general blur pass; Levien visual gate remains open | GX-4/5, P7-04 |
| Rounded interior split | IMPLEMENTED AND VERIFIED (isolated correctness/GPU comparison only) | [R-PERF-1c](latest/LEDGER.md#r-perf-1c-rounded-quad-split); default interior and four strips, diagnostic unsplit/cached variants off, native light/dark/replay comparisons; retain exact original ledger verdicts | GX-4/5 |
| Memoryless depth | IMPLEMENTED BUT UNQUALIFIED | [metal_renderer.rs:1048](../../crates/rustui-gpui-fast-apple/src/metal_renderer.rs#L1048) Apple GPU memoryless, non-Apple private fallback; depth Clear and DontCare at 1527–1530 | GX-7 |
| Stage G partial painting and shift | IMPLEMENTED AND VERIFIED (native pixel controls; energy unqualified) | [frame.rs:60](../../crates/rustui-gpui-fast-apple/src/fast/damage/frame.rs#L60) six modes; [RENDERING.md](latest/RENDERING.md) L-0119–L-0125 and 4,500 scroll-frame controls | GX-2/3 |
| Stage G default | IMPLEMENTED BUT UNQUALIFIED | [frame.rs:30–52](../../crates/rustui-gpui-fast-apple/src/fast/damage/frame.rs#L30): RUSTUI_DAMAGE=1 / verify enable; other values Off. Opt-in does not mean universally enabled. Do not change default in docs ticket | GX-2, R-LATEST-V |
| Retained texture to drawable | IMPLEMENTED BUT UNQUALIFIED | [frame.rs:822–902](../../crates/rustui-gpui-fast-apple/src/fast/damage/frame.rs#L822) Direct versus retained/copy/partial/shift paths, Same skips rendering; [metal_renderer.rs:1515–1523](../../crates/rustui-gpui-fast-apple/src/metal_renderer.rs#L1515) Store and Clear/Load | GX-2/3, P7-02 |
| Instance upload | IMPLEMENTED BUT UNQUALIFIED | [metal_renderer.rs:1649](../../crates/rustui-gpui-fast-apple/src/metal_renderer.rs#L1649) write_instances; audit exact bytes for retained, partial and direct paths before changing | GX-6, P7-06 |
| Atlas | IMPLEMENTED BUT UNQUALIFIED | [metal_atlas.rs:189–193](../../crates/rustui-gpui-fast-apple/src/metal_atlas.rs#L189) Shared or Managed; private/compressed atlas experiment not implemented by this observation | GX-8, P7-05 |
| Recycling | IMPLEMENTED BUT UNQUALIFIED | [metal_renderer.rs:759](../../crates/rustui-gpui-fast-apple/src/metal_renderer.rs#L759) completion handler; distinguish GPU completion from ownership by WindowServer | GX-6/9 |
| Display link | IMPLEMENTED AND VERIFIED (sync observation only) | [display_link.rs:45–51](../../crates/rustui-gpui-fast-apple/src/display_link.rs#L45), [R-LATEST-3](latest/RENDERING.md#r-latest-3-combined-measurement): CADisplayLink on macOS 14+, CVDisplayLink fallback; all displayed samples aligned in combined capture, A/A and performance not qualified | E3, GX-9 |
| GPU-resident retained records | ALREADY PLANNED | P7-06/G2-8d-0, only if measured upload bottleneck | §9.4 |
| Independently published compositor tiles | ALREADY PLANNED / NEW EXPERIMENT (extend existing P7-02 from scrolling to window damage) | Public API publication and release contract unresolved; no claim current implementation | §9.5 |
| Private atlas, argument buffers, shader specialization, selective half | ALREADY PLANNED | GX-8, P7-05, P7-04/GX-12 | §9.6–9.8 |
| Native tile shaders for bounded effects | NEW EXPERIMENT | NOT FOUND as a qualified general damage solution; conditional on cost | §9.6 |
| Dirty-only updates of arbitrary acquired CAMetalLayer drawable | REJECTED | Contents are not guaranteed to be the immediate preceding presented frame | §9.5 |
| Input tile mask through visibilityResultBuffer / discard_tile() | REJECTED | Occlusion result output, not tile scheduling input; no documented discard_tile operation | §9.6 |
| Memoryless intermediate sampled in next render pass | REJECTED | Does not retain contents after pass | §9.6 |
| Universal GPU shaping, strict 2/3-flight mandate, all-glyph single draw | REJECTED | Native text correctness, ordering and latency require measured conditional approaches | §9.8–9.9 |

Stage G modes must retain their separate meanings: Direct renders fresh to a drawable; Retained primes the persistent backing; Copy transfers valid backing for a required new presentation; Same skips an unchanged frame before drawable acquisition; Partial uses Load and a damage scissor; Shift uses verified scroll reuse and repairs revealed regions. Recheck the planner's compatibility/fallback conditions, size/scale/attachment changes, atlas observations, large/complex damage and fullscreen Direct before enabling new optimizations. A full-window redraw can still occur on fallbacks. No assertion that only 40 actual hardware pixels or tiles are transferred in a real scene.

## 9.4 P7-06 / GX-6 / G2-8d-0 — GPU-resident instance records

**Priority high, conditional on GX-0b/E1 upload profiling.** Audit actual write_instances calls and bytes for every frame mode; distinguish scene-building CPU costs from copying, driver state and GPU consumption. Use command identity and revision from G2-8d-0 so retained views and text can keep stable ranges in GPU-accessible arenas. Compare immutable per-view/scene-segment blocks, stable record IDs, incremental range uploads, dense dynamic/static separation, GPU blit or direct reference of reused ranges, and instance-struct diet (GX-6). Batch/compact dirty ranges; avoid copying unchanged geometry, transforms, clip/style and glyph sprite records. Cache per-line glyph runs where equivalent. A full buffer rebuilt each frame under a new API is not the goal.

Design for splices, variable-sized ranges, revision/epoch, free-list reuse, bounded fragmentation, memory growth, compaction, resize and atlas/resource invalidation. Synchronize recycling with GPU consumption and resource ownership; do not alias live ranges. Preserve order for overlapping geometry and alpha, opaque/depth relationships, clip, paint/replay and damage identities. Keep portable command representation and backend-specific buffers. Avoid complex indirection for simple four-vertex quads unless measured.

Experiment: current writer vs candidate with one feature flag; record bytes uploaded and copied per operation, changed vs unchanged records, range counts, host encode/copy and GPU cost, allocations, peak fragmentation/memory, real latency and total energy. Test sparse edits, dynamic UI changes, large scenes and full-damage fallbacks. Acceptance: original parity and performance gates plus qualified improvement in cost proportionality; no unqualified timing claim. Keep existing writer as fallback. Owner approves structural work following measurement.

## 9.5 GX-2/GX-3 and P7-02 — partial presentation, not a new painter

**Priority high investigation, structural implementation conditional.** Audit current Stage G modes, whole-window copies and CPU/GPU/compositor consequences. Compare full render, retained picture + full copy, skip, shifts, sparse/disjoint damage, multiple dirty regions and high-damage thresholds. A CAMetalLayer drawable is a pooled swapchain resource; its clean pixels cannot be assumed to represent the immediately prior frame. A dirty-only copy into it is unsafe. Per-drawable damage histories and buffer age are valid only where the backend provides a documented retained-content/age guarantee; otherwise copy/paint complete contents or choose a different path. Part 5.3d strategy C is not assumed available on macOS.

**Compositor-retained tiles prototype** (P7-02 extends the existing scroll tile idea, not a duplicate damage system):
- Stage G outputs exact damage; convert to dirty tile indices using old/new bounds, antialias, clipping and filter/shadow halos.
- Maintain a window grid of independently retained CALayers with IOSurface-compatible published GPU textures; render only changed tiles or their subregions. Batch correct CA transactions (disable unintended implicit animation); publish completed surfaces, keep clean layers unchanged. Do not assume in-place mutation automatically invalidates a layer.
- Compare 128/256/512 *device-pixel* sizes and adaptive policy. Tile dimensions are not assumed hardware tile sizes. Test coalesced patches and sparse region strategies, cost of layer count, per-tile render passes/submissions, memory, CPU encode and duplicate primitive processing. A single procedural quad is only four vertices; chopping backgrounds indiscriminately into many quads is not an optimization.
- Keep exact integer pixel alignment and UVs, correct frame/scale/coordinate transforms, clip and transparency ordering and color space/HDR. Test resize, multi-monitor/scale changes, fractional coordinates, native-view integration, menus/overlays, occlusion, window movement and animation. No seams. If splitting layers requires overlapping content, preserve blending/order; avoid changing color or compositing semantics.
- Explore surface-backed scroll tiles where applicable, using existing scroll layer policy and damage identity. Fullscreen and direct-to-display path remain Direct; tiled windowed composition is not universally faster. Add adaptive fallback for layer/compositor overhead, large damage, resize, memory pressure or unsupported features.
- Keep surface pools bounded. Published IOSurface-backed textures must not be written while the compositor may sample them. GPU command completion means writes finished; it is not proof that Core Animation/WindowServer released that surface. Do not presume MTLSharedEvent automatically synchronizes CA, IOSurface unlock is a GPU fence, or a two-surface rotation alone prevents races. Establish supported publication, release and reuse lifetime protocol; immutable published surfaces and retirement/pooling if supported. No private OS API or guessed guarantees.
- **Open questions:** public CALayer/IOSurface-compatible content publication, correct GPU-to-compositor synchronization, release observability, whether and when clean layers are reused, and the compositor's actual device/window behavior. Mark UNRESOLVED until established by authoritative Apple docs and source of production implementations such as Chromium/Firefox. Do not claim compositor performs only changed tiles or physical scanout only dirty pixels.
- On Windows, audit documented flip-model Present1 dirty/scroll rectangles and exact swapchain-content semantics; on Linux, audit native damage/swapchain support and compositor behavior, not presumed Vulkan/wgpu retention. iOS/iPadOS and Android need platform-specific backend qualification; wasm/WebGPU is documented as future/deferred, not run in Stage R.

**Decision gate:** measure GX-2 bandwidth and total-system cost first; prototype only if upload/copy/compositor evidence shows meaningful opportunity, not merely energy alone. Reference is *existing partial painting*, not a strawman full redraw. Capture total GPU and CPU time, bytes/counters, layer commit cost, WindowServer load, memory and energy/op, p50/p95/p99 actual presentation latency. Pixel parity against independent full redraw including seams/halo/transparent content and native input. A/B compositor grids vs existing retained/direct modes; compare both fullscreen and windowed where applicable. Keep existing default if results are neutral/negative/inconclusive or correctness/ownership unsolved. Owner approves prototype and any default change. No unsupported numeric promise such as 60× bandwidth reduction.

## 9.6 GX-7 — TBDR attachments, passes, tile-local effects

Apple GPUs use tile-based rendering. Keep transient data on chip where valid; memoryless is strictly for attachment contents within the same render pass, not retained offscreens, persistent caches, a texture sampled by a later pass, or scanout. Depth/stencil may be discarded when no later consumer exists (existing memoryless depth on Apple GPUs). Do not mandate Clear on all attachments; preserve persistent color with Load/Store when damage redraw needs previous pixels. DontCare must not invalidate pixels subsequently presented. Audit each attachment (producer/consumer, lifetime, dimensions/format/MSAA, usage, storage, load/store/resolve, bytes and dependency); compare full vs partial damage and native fallbacks. Scissor prevents out-of-region fragments but is not an API guarantee of zero tile memory or vertex cost; attachment load/store is not programmed per tile. Metal visibilityResultBuffer records query results from passing fragments, NOT a dirty-tile mask controlling a render pass. There is no documented discard_tile() operation; early-exiting a tile shader saves its own work, not prior scheduled geometry/tiles.

Fuse compatible render/compute operations only when the measured bandwidth and correctness improve; ordinary rounded clip/shadow coverage already uses analytic math, no automatic need for a new pass or uber-shader. Explore bounded tile-local blending, clip/rounded coverage and shadows only for a proven hot effect. Check actual GPU family/OS capabilities (tile functions introduced on supported earlier Apple GPUs; no blanket M1-only or A14+ assumption). Imageblocks are tile local. Backdrop blur or neighborhood convolution requires cross-tile halo handling, valid larger intermediate textures, or correctly designed separate passes; compare separable, downsampled/blur pyramid, variable radius, cached shadows and native system glass where visual contract permits. Memoryless cannot be written in pass 1 and sampled in pass 2. Preserve painter ordering, depth, blend and gamma policy. Do not introduce arbitrary MRT formats, MSAA or full-screen composites without proof.

Acceptance: attachment audit table and counter/timing/energy qualification against existing analytic paths at matched visual workload. Keep portable fallback; no change if savings unqualified. See GX-4/5, P7-04, GX-12, optional conditional blur techniques.

## 9.7 P7-05, GX-10, P7-09, P7-07/08 — resource binding and submission

Audit actual texture/atlas page transitions, pipeline switches, draw counts, CPU encoder/driver cost and GPU utilization. Evaluate texture arrays versus argument buffers (bind once/index many) for compatible glyph/image pages with capability-based fallback. Preserve separate glyph/image blend pipelines and paint order, clip boundaries and resource residency/lifetimes; reuse tables and update dirty entries, no giant rebuild each frame. Argument buffers need explicit residency and correct resource usage; no automatic guarantee of one draw for all widgets. Merge batches only when overlap/order and clipping equivalence proven. GPU sorting/culling is not automatically cheaper than CPU damage culling.

Keep earlier decision not to adopt indirect command buffers for routine UI. If high draw/encode workload proves actual opportunity, compare direct instancing, retained CPU-encoded ICBs and optional GPU-driven binning/culling under one isolated feature flag; never reorder overlapping alpha draws incorrectly. No universal 100–200 draw limit or rule that CPU encode must exceed GPU draw time. P7-07 mesh shaders only for measured large geometry/glyph/charts case, with feature fallback; procedural instancing is already efficient for ordinary widgets. P7-08 Rive-style paths remain separate measured work. GX-10/E4 pipeline precreation and binary caching; P7-09 Metal argument tables/allocators/residency sets where OS and GPU support exist, older path retained. No universal Metal 4 migration or toolchain change. Measure cold/first-use stalls separately from steady state.

Acceptance: fewer costly state changes or encode/copy work, qualified total latency/energy and identical output; maintain original ticket gates. Owner approves architecture only after measured win.

## 9.8 GX-4/5, P7-04, GX-12, GX-8, GX-13–15 — shapes, precision, atlas and text

**Shapes:** Preserve procedural instanced SDF/analytic rounded box and path rendering. Maintain verified rounded opaque interior/edge split and depth shortcuts. Expand opaque coverage only for actual opaque interiors/borders/images, verify painter order, seams, clipped alpha and overlapping translucent content. Do not tessellate rounded widgets on CPU just to match a proposed geometry design. Conditional mesh shaders for complex geometry only as P7-07/08.

**Shaders:** specialize simple solid, rounded/border, gradient, image, text and optional expensive effect via function constants or separate pipelines as measured; compare branching, register occupancy and cost of additional pipeline switches. Half precision selectively for colors/suitable coverage, f32 where necessary for coordinate transforms, curve math, subpixel and HDR/precision-sensitive ops. No universal half-everywhere, branchless, no-discard or alpha=0 replacement rule: measure cost and prove blend/depth/fidelity parity. No universal register count, occupancy %, draw count or bandwidth limits; use GPU counters and actual bottleneck.

**Atlas:** current Shared/Managed path already batches glyphs in atlases. GX-8 tests GPU-private/compressed texture storage, texture arrays / argument buffer binding, staged/batched dirty uploads with correct lifetime and residency; small updates may favor Shared; measure cache misses, uploads and first glyph latency, format/compression quality, eviction and memory budget. Preserve exact pixels. Distinguish native glyph bitmap from scalable fields.

**Text:** preserve native CPU shaping, bidi paragraph/cluster context, fallback, ligature positioning, caret/selection, accessibility, wrapping, emoji/color fonts and Arabic/Japanese IME. Current R-FIX-1 and remaining correctness gates must finish before new text architecture. Do not port all layout/shaping to GPU. For small standard UI text retain native rasterized bitmap atlas and fractional glyph positions required for native fidelity. No blanket snapping or one draw for all text regardless of ordering/clipping. Hybrid SDF/MSDF/outline/Slug path for large text, zoom, canvas/node graph labels and animated scale only if exact contracts permit; GPU-assisted batched field generation from outlines conditional on measured CPU/GPU crossover, accurate curve math in f32 and compact validated storage, existing bounded atlas/cache and eviction. Keep CPU edge-color/outline preparation once per glyph when cheaper. Consider GPU-resident glyph-run records (P7-06/P7-07) rather than resending each sprite. Validate every language/ligature/combining/variable font/emoji/caret/selection/hit/IME test and native metrics, no baselining away defects. GX-13 CPU field baseline, GX-14 GPU batch, GX-15 supported group/curve culling sweep; keep their original precision/visual gates and objective.

## 9.9 E3/GX-9, GX-6, T0–T8 — scheduling and memory

Measure input event arrival → layout → paint → encode → submit → GPU start/end → drawable acquisition/queue → actual first presented image with *correct text AND caret*. Record p50/p95/p99, dropped/unmatched inputs, missed deadlines, scheduling gaps, compositor, refresh rate, wait/idle and queue depth. Actual presentedTime and independent refresh evidence per RENDERING.md; independent high-speed camera/photodiode where practical to distinguish presented timestamp and physical input-to-photon. Existing 14.4 ms typing-to-screen median gate (not a new P99 limit), original A/A, P3b and visual/work controls unchanged. No historical 50 ms attribution to copy/queue without exact artifact. Do not assume a fixed 60 Hz refresh or next-vsync guarantee.

Evaluate CADisplayLink, CAMetalDisplayLink deadline-aware scheduling and older supported fallback; preserve prior upstream observations and G5. Late input sampling/late drawable acquire only when correct region, selection/caret, state and deadline all preserved. Distinguish drawable pool depth from number of submitted/in-flight frames; keep 3 default until qualified owner decision, measure two/three/adaptive without rigid law. Avoid tiny isolated typed-character command buffers bypassing correct scene/layout and unsupported queue priority APIs. Full affected region must be correct when shown. Avoid unnecessary waits/spin polling; use appropriate completion and event/fence APIs, correct pass/queue dependencies (GPU producer completion distinct from CA release). Track errors and recover correctly. Render thread/parallel work only if T0 reveals bottleneck; no speculative threading or redundant queue.

Audit persistent shared/write-combined buffer pools, ring arenas, heaps and pipeline precreation. Reuse allocations and records with bounded memory and correct GPU lifetime. Untracked hazard tracking only for explicitly owned synchronization with proven correctness; never globally. GPU-private vs shared depends on access and workload, not “zero memcpy” guarantee. Measure real memory/CPU/GPU and energy. Demand-driven idle/no-change frames; adaptive slow-animation refresh/wakeups versus full-rate drag/scroll/typing with actual responsiveness. Native theme and startup preparation separately measured.

## 9.10 Measurement, qualification and platform charter

P1M-01/GX-0 and GX-0b measure before implementation. Use exact pinned source/binary SHA, compiler/toolchain and features, frozen v0.6.0 and pre-ticket references, identical hardware/OS/display/scale/theme/inputs, warmup/thermal conditions/no competing builds, original measurement rules. Qualify A/A; five matched A/B pairs; preserve raw data and counts. No retry of qualified regression merely to obtain favorable result. Report GAIN, NEUTRAL, owner-approved NEUTRAL-OR-BETTER, REGRESSION, INCONCLUSIVE or PENDING honestly; no change to original thresholds. Modes disabled must have no unexpected overhead. Isolate each proposed change; prove independently rather than several simultaneous switches.

Required metrics: CPU phase and operations/work counts, input processing, encode, GPU elapsed times and reliable device-supported counters, bytes uploaded/copied and external memory traffic (when supported), draw calls, pipeline switches, cache hit/miss, render passes/tile storage, memory footprint/peak and allocations, package/CPU/GPU power and energy/op, WindowServer/compositor cost, idle wakeups, sustained temperatures/thermal throttling, actual p50/p95/p99 presentation latency, missed/dropped/unmatched frames and correct text/caret. Separate logical transferred bytes from measured physical traffic, application GPU time from total system energy. Do not invent universal 1–2 GB/frame, register, GPU utilization or tile occupancy thresholds.

Scenarios: idle/caret, spinner/animation, middle Enter, opening/closing delimiters, native mixed bidi and IME, scroll/reversal/jump, drag, log append, editor, dense grid/streaming table, form, image gallery, vector canvas and charts, split views, gradients/glass/rounded clipping/shadows, sparse/disjoint and high damage, resize, fullscreen/direct vs windows, native overlays, multiple monitors/scale/color/HDR, cold startup/first-use glyphs, device loss/memory pressure. Test native appearance/settings changes, contrast/font scale, accessibility. Pixel oracle independent full redraw, preserved historical hashes and owner approval for intentional visual changes; all nine work scenes/injected controls, L-0202, API/dependency gates and native IME remain mandatory.

Platform applicability:
| Target | Strategy | Qualification / limits |
| --- | --- | --- |
| macOS | Metal/TBDR and native CA, current direct/retained modes | Existing macOS support and current open gates; Intel/older paths retain correct fallback |
| Windows | Owned DirectX backend, documented dirty/scroll rects, flip model; native DirectWrite | Test actual backend capabilities, display/idle/redraw, GPU energy and correct lifetime; no false claim all new paths exist |
| Linux | Owned WGPU/native supported graphics backend; compositor damage where documented; Cosmic native shaping | Audit Wayland/X11, device/fallback and actual guarantees |
| iOS/iPadOS | Future owned native Metal backend, tile GPU/native appearance and input | Needs port and real-device qualification; no current support claim |
| Android | Future supported Vulkan/wgpu/native compositor path, tile GPU | Needs port and real-device qualification; no current support claim |
| wasm | Future portable WebGPU/available graphics path, compiled appearance allowed | Deferred per Stage R/MVP; design documented only, no new web checks or coding now |

Competitive benchmarking charter: design equivalent workload suite in documentation now; full comparative campaign after MVP (owner decision), independent same-hardware measurements and qualified pairs. Compare RustUI2, v0.6.0, GPUI Fast baseline, Makepad, Slint, SwiftUI/AppKit and relevant native equivalents, Qt Quick, egui/iced, Flutter and other platform rivals as appropriate. Do not treat upstream GPUI as a replacement for our owned framework. Potential reference workload starter: [workbench_mem_bench](https://github.com/mizugeek/workbench_mem_bench); audit license, actual implementations, feature/visual equivalence, raw artifacts and methodology before reuse; no current ranking from RSS or different-device data. Compare equivalent native visual and functional quality, interaction/accessibility, startup vs steady-state, latency, CPU/GPU/energy/memory. No superiority claim until independently reproduced on all claimed platforms.

## 9.11 Primary references and unresolved questions

- [Apple GPUs and TBDR](https://developer.apple.com/documentation/metal/tailor-your-apps-for-apple-gpus-and-tile-based-deferred-rendering)
- [Metal Shading Language Specification](https://developer.apple.com/metal/Metal-Shading-Language-Specification.pdf)
- [Memoryless storage](https://developer.apple.com/documentation/metal/mtlstoragemode/memoryless)
- [Visibility result buffer](https://developer.apple.com/documentation/metal/mtlrenderpassdescriptor/visibilityresultbuffer)
- [Argument buffers](https://developer.apple.com/documentation/metal/improving-cpu-performance-by-using-argument-buffers)
- [Fence synchronization](https://developer.apple.com/documentation/metal/synchronizing-passes-with-a-fence)
- [GPU performance profiling](https://developer.apple.com/documentation/xcode/optimizing-gpu-performance)
- [CAMetalLayer](https://developer.apple.com/documentation/quartzcore/cametallayer)
- [CAMetalDisplayLink](https://developer.apple.com/documentation/quartzcore/cametaldisplaylink)
- [Apple tile shading](https://developer.apple.com/videos/play/tech-talks/604/)
- [Apple scissor test](https://developer.apple.com/documentation/metal/mtlrendercommandencoder/setscissorrect%28_%3A%29)

Production references consulted: [Apple IOSurface](https://developer.apple.com/documentation/iosurface) establishes shareable framebuffer storage; [Metal texture creation with IOSurface](https://developer.apple.com/documentation/metal/mtldevice/maketexture%28descriptor%3Aiosurface%3Aplane%3A%29) establishes a texture backed by that surface. [Chromium CALayer tree header (pinned)](https://chromium.googlesource.com/chromium/src/+/710f585b392510b7a66772926386193fffc82965/ui/accelerated_widget_mac/ca_renderer_layer_tree.h) describes reuse of CALayers with IOSurface contents; [Chromium renderer implementation](https://chromium.googlesource.com/chromium/src/+/master/ui/accelerated_widget_mac/ca_renderer_layer_tree.mm) assigns IOSurface contents to CALayer. This corroborates feasibility of publishing surfaces but is not a documented synchronization/release guarantee for RustUI. Audit the implementation and Firefox NativeLayerCA before choosing a production protocol.

Unresolved: IOSurface/CALayer public publication/release contract, GPU-to-compositor synchronization, whether unchanged content and direct mode can be retained without extra WindowServer cost, buffer-age guarantees per native backend. Consult authoritative Apple docs plus production open-source Chromium/Firefox compositor paths before specifying lifetime implementation; mark UNRESOLVED if not demonstrated. Do not ship an experiment relying on private API, undocumented behavior or assumption. Windows and Linux owned backend code audit remains pending for these specific new proposals; do not infer Metal mechanisms exist verbatim.

## 9.12 Crosswalk and proposed sequencing (no active ticket schedule change)

This Part is the normative clarification for future GPU experiments; older wording is preserved for provenance. No new GX identifiers needed at this stage. Keep IMPLEMENTATION-PLAN and R-PLAN synchronized when the active R-FIX branch is integrated; the active ticket modifies both plan files, so this isolated ADDONS revision deliberately leaves them untouched to avoid competing edits. Apply narrow acceptance clarifications, not a second implementation roadmap.

| Existing ticket | Clarification / extra acceptance | Priority, dependencies |
| --- | --- | --- |
| P1M-01/GX-0, GX-0b, E1/T0 | Full CPU/GPU/bandwidth/energy/latency audit and instrumented counters, exact frozen binaries | First, quiet-machine qualification |
| GX-2 | Audit *paint vs present*, six modes and defaults, full copies and fallback; actual system cost | First after measurement |
| GX-3, P7-02 | Existing retained path and conditional independently retained compositor surface grid, lifetime proof, tile sizes/adaptive/direct fallback, cross-platform contracts | Conditional on GX-2; owner decision |
| G2-8d-0, GX-6, P7-06 | Stable command identity/revision, retained GPU ranges, dirty-only upload and instance diet, bounded lifetime | Conditional on measured upload cost |
| GX-4/5 | Preserve proven rounded split; measured opaque/analytic effects; native visual proof | Existing order |
| GX-7 | Attachment lifetime audit, safe pass fusion/memoryless, tile-local optional effects | Audit then measured experiment |
| GX-8 | Private/compressed atlas/staged uploads, cache/latency/fidelity | Small experiment |
| P7-05 | Texture arrays vs argument buffers, resource residency and order | Small experiment |
| P7-04/GX-12 | Specialized shaders and selective half precision, no blanket discard/branch rules | Small experiment |
| GX-10/E4, P7-09 | Native Metal pipeline caching/command model/residency, fallback | Conditional on startup/encode cost |
| P7-07/08, GX-11 | Mesh/path/compute and tuning only proven workloads | Conditional |
| GX-13–15 | Hybrid native text and large/zoomable outline fields, no GPU shaping replacement | After text correctness; conditional |
| E3/GX-9, T0–T8 | Deadline-aware scheduling, separate queue depth from drawable count, synchronized reuse, responsive/idle energy | Measured, keep existing gates |
| Platform ports, R4/R5, competitive suite | Native fidelity and appearance/accessibility benchmarks, all six platform goals; implementation deferrals unchanged | Full comparative campaign after MVP (owner decision) |

Recommendation: after R-LATEST-V, first establish measurement evidence, then GX-2 and P7-06 upload audits; test small high-value GX-8/P7-05/P7-04/GX-12 candidates, then conditional structural experiments (compositor tiles and GPU-resident instance arenas) based on measured bottlenecks. Preserve current R-UNIFY requirements and all existing dependencies. Do not replace the 14.4 ms gate or accept regressions. This is a proposal for owner confirmation, not authorization to implement or merge.
