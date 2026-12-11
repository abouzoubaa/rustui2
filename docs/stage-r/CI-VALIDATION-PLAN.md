# Stage R validation cadence and time savings

Planning note · 11 December 2026 · RustUI2

**Status: planning guidance, not an acceptance-policy amendment.** Use the no-policy-change practices below for future tickets. Any move, removal, substitution or change in timing of an existing required check requires Adil's explicit approval and a versioned gate mapping before implementation. Until then CI, required platforms, merge conditions, the frozen migration gate and NoMac approval rules stay as configured. Mac-first is a delivery goal, not a waiver of cross-platform migration evidence.

## Apply now without changing checks

- Choose the smallest authorized scope and exact base. List touched files, shared interfaces, direct consumers, feature flags and affected platforms before implementation. Group dependent edits and canonical duplicate patch records; do not reopen the exhaustive PATCH-AUDIT. Missing retained evidence needs targeted review, not a new inventory.
- During development run targeted formatting, compilation and focused tests, including before/after proof for a bug. Finish code, tests and related docs together before the final review-ready push. Avoid trigger churn from minor intermediate changes, but keep required WIP pushes and clean timebox stop boundaries.
- Work independently in isolated branches/worktrees and build outputs while hosted CI runs. Shared source contracts, manifests, generated code and fixture writers have one owner. Leave one quiet native slot without competing builds. Keep manual handoffs and one routine foundation merge at a time; no new merge Action or dashboard.
- Verify exact-head CI and review before merge and required checks on the actual foundation merge SHA afterward. Make one evidence report per ticket. Different head, feature set, platform or base is not automatically equivalent. Treat cancellations, skipped jobs and inconclusive performance as non-passes.
- On a real failure, capture the failing command and test; correct the proven cause before retesting. Do not blind-rerun. Host-capacity interruptions use only the [existing exact-ref/SHA fallback policy](latest/CI-SOURCE.md), not an automatic paid rerun.

## Candidate validation cadence for owner review

| Moment | Evidence that belongs here | When to keep or escalate broader checks |
| --- | --- | --- |
| Development | Focused checks and red-to-green bug proof | Widen locally when interfaces, dependencies, consumers or contracts change |
| Ticket / exact candidate | Review, affected tests and compilation, direct consumers and required regression proof | Shared code, Cargo/routing/features, build tooling, shared fixtures, or uncertain impact require the relevant platform coverage before merge. Docs-only and genuinely macOS-isolated cases qualify for a narrower proposal only after isolation is established. Changes to native behavior, visuals, input or hot paths still owe their relevant real evidence here |
| Phase / pinned integrated revision | Full relevant macOS, Linux and Windows qualification, cross-platform smoke, cumulative historical comparisons whose purpose is phase acceptance | A failed or missing required phase result blocks acceptance and dependent work. R-LATEST-V and all existing original controls remain intact |
| Release | Packaging and qualification on the release revision, native input, accessibility, visual sign-off, and required performance, energy and latency evidence | Web/Wasm stays deferred per roadmap. Existing mandatory tests, thresholds and release blockers are retained |

Do not implement a blanket platform skip or record an unexecuted test as passing. A phase run verifies the cumulative revision; it does not retroactively discharge a ticket-specific regression check.

## Measure and propose before changing schedules

1. **Remove duplicate waiting only with evidence.** Compare the foundation push and PR #8 event, exact head, base, GitHub integration tree and required check context. PC-2 ran the same three named jobs on both [push](https://github.com/abouzoubaa/rustui2/actions/runs/48814239746) and [PR #8](https://github.com/abouzoubaa/rustui2/actions/runs/48814253802). That alone does not establish equivalent proof. Preserve main-integration evidence; if distinct and needed only for that transition, propose waiting for PR #8 there rather than on every foundation merge.
2. **Separate current behavior from frozen historical evidence.** Inventory slow controls such as v0.6.0 baselines and historical Fast/Kit replay. Keep active replay protections and current-code regression tests. For a historical control, propose reuse only if every proof input matches (source, patch, fixture, script, dependency and toolchain, runner environment where relevant); rerun on any relevant change or uncertainty and freshly at its named phase/release gate. Keep the Block fixture check OUTSTANDING and METAL-FIX performance owed.
3. **Avoid duplicated builds.** Time toolchain/dependency preparation, cache restore and compilation independently. Validate cache identity against runner/arch, compiler, Cargo.lock, features, profile and all build inputs. Combine build/test steps only when they produce equivalent evidence; preserve clean-build and release checks. Never confuse a cache hit with test evidence.
4. **Rank by elapsed time saved.** Sample recent runs; split queue/setup, compile, historical fixtures and tests. Prioritize delays on the merge critical path rather than adding up jobs that already run in parallel. For each proposed move, record the old check and event, new event and exact revision, input/change triggers, failure behavior, equivalent evidence, measured saving and rollback. Seek one owner decision on the specific map, not open-ended permission to weaken checks.

## Required content in future Claude ticket plans

State the focused local checks, exact-head required CI/review, foundation verification, and any separately owed phase/release work. Explain which platforms can be affected and why. Label proposed cadence changes **OWNER APPROVAL REQUIRED**, keep current checks in every issued ticket until approved, and report passed/failed/not-run/owed distinctly. Reference this note before drafting; if it is not yet on foundation, it is a planning reference only, not a committed change to acceptance policy.
