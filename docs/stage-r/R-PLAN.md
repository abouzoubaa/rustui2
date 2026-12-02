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

Scratch branches are never merged into main. Vendor branches are never merged directly through standalone PRs; their commits may be incorporated only through approved R0 and upstream integration tickets, preserving verified ancestry.

## Pre-R0 — Repositories and upstream-to-spec pipeline

**Goal.** Establish the separate public development repository with the complete
authorized history, then define how upstream changes become reviewable RustUI
specifications before implementation.

**Tickets (each ≤ 2 h).** R-PRE-0 is this repository bootstrap and plan only:
copy `main`, `p-integration`, `g5-integration`, all original tags, and required LFS
objects; add the start tag and work-in-progress README. **The next ticket is
R-PRE-1: diff inventory only.** It does not implement or adopt upstream changes.
Subsequent bounded pipeline tickets establish pristine upstream mirror branches,
a categorized diff inventory, an upstream-to-RustUI path map, and a tracking
ledger. Produce one specification per change with its tests; a bug fix starts
with a failing RustUI test. A second agent checks each specification before its
implementation ticket starts. Keep pristine mirrors separate from ordinary
RustUI implementation code and record provenance and disposition in the ledger.

The first pipeline inputs are **GPUI Fast 0.1.15–0.1.20** and
**GPUI Kit 0.10.0–0.12.0**. These are inventory/specification inputs, not upgrades
authorized by R-PRE-0 or R0. R-PRE-0 creates no upstream mirrors, diff inventory,
or GPUI code changes.

**Acceptance gates.** Complete the security disposition before any history
transfer; preserve the original scanner output and stop for any genuine or
uncertain credential. Revalidate the exact initial destination lease, PUBLIC
visibility, v0.6.0 baseline, all transferred refs and LFS objects, default `main`,
a fresh checkout, identical license-file counts/content, and source checks/CI.
List every workflow/script line changed for repository routing; only necessary
repository names and URLs may change in this ticket. The two native macOS jobs
remain unchanged and are reported as **not run: no self-hosted runner**; never
register a runner on this public repository. Later pipeline tickets require a
complete categorized inventory, traceable path map/ledger, tests in each spec,
and the second-agent spec check before adopting the corresponding change.

## R0 — Pure merge of the pinned code

**Goal.** Merge the pinned **GPUI Fast 0.1.14 / GPUI Kit 0.9.1** into RustUI as
ordinary code, crate by crate. R0 adds no features and mixes in no upgrade.

**Tickets (each ≤ 2 h).** Use one bounded crate or crate slice per ticket and
finish its gates before the next step. Fork lightly: retain upstream layout
and names, and put RustUI-specific code in new files. Preserve dependency
boundaries, provenance, licenses, platform code, public behavior, and shipping
defaults throughout the merge.

**Acceptance gates after every step.** Pass `scripts/check.sh`, keep P3a counts
identical, pass the P3b timing gate, and retain Metal proofs, scene tests, the
screen oracle, and external-consumer checks with shipping defaults. Compare
with v0.6.0 under [MEASUREMENT_RULES.md](../perf/MEASUREMENT_RULES.md), requiring
NEUTRAL or GAIN in every affected scene. Missing or inconclusive evidence leaves
the step open; owner approval remains required for visuals and defaults.

## R-DOC — Zero whole-document copies per ordinary key

**Goal.** Implement the document-model work defined in
[R-BACKLOG.md, R-DOC](R-BACKLOG.md#r-doc--one-document-model), with zero
whole-document copies for an ordinary key. The owner chooses whether R-DOC
runs before or alongside R1, after R0.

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

Run **R1 → R2 → R3 → R4 → R5 → R6** in this order. R-DOC's placement relative
to R1 is the owner's decision above; it does not reorder R1–R6. Each stage
requires bounded tickets, the R0 gate set, measured NEUTRAL or GAIN against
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

## Upstream changes — Separate measured tickets after R0

**Goal.** Adopt selected upstream changes after R0 through the upstream-to-spec
pipeline, with each change traceable to its source and RustUI acceptance proof.

**Tickets (each ≤ 2 h).** Take one specified change per ticket, use its path map
and ledger entry, and obtain the second-agent spec check. Start a bug fix with
a failing RustUI test. Never mix an upgrade into R0 or an unrelated feature.

**Acceptance gates.** Pass the change's specified tests and the shared gate set,
record NEUTRAL or GAIN against v0.6.0 under the measurement rules, update the
ledger with disposition/provenance, and obtain owner visual/default approval
where applicable. Leave uncertain or regressing changes unadopted.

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

## What changes from Stage P rules

- The patch-only rule ends **inside rustui2 after R0**. R0's controlled merge
  establishes ordinary code; retain upstream layout/names and use new files
  for RustUI-specific additions.
- Upstream tracking moves to the pristine-mirror → inventory → path-map/ledger
  → per-change specification/tests → second-agent spec-check pipeline.
- rustui2 is **public from day one**. Preserve license attribution and platform
  code, review every published change, and register no self-hosted runner here.
- At MVP, the owner renames **rustui → rustui0**, then **rustui2 → rustui**.
  These are future owner actions; R-PRE-0 changes neither repository name nor
  the stable fallback's settings.
