# Stage R validation cadence

**Owner-approved 11 December 2026. Effective for new work starting with PC-4.** Full routine three-platform CI is now a **phase-close** check, not a per-ticket check. Leave the already-running PC-3 foundation validation alone. This changes when routine full CI runs, not which tests, review and acceptance gates must pass. No workflow, branch-protection, runner, budget or release-gate changes are needed.

| When | Required evidence |
| --- | --- |
| Each work ticket | Focused compile, format and relevant regression tests; before/after proof for bug fixes; document each disposition, affected platforms and evidence on its commit. Review the ticket diff. Preserve native, visual and hot-path proof when the change requires it. |
| Early risk check | For shared code, Cargo/dependency/feature changes, build tooling, platform-specific code or unclear impact, test the affected platforms with focused coverage before stacking more work on it. If meaningful coverage cannot be obtained or a broader check is necessary, stop at a clean checkpoint and report what is missing. |
| Phase-close candidate | Open one draft PR once the combined phase work is ready; run full macOS Source, Linux and Windows checks and exact-head review on the pinned candidate. A missing, failed or cancelled required result is not a pass. |
| Phase merge and closure | Use the normal approved foundation merge, one at a time. Verify the required checks on the actual integrated merge SHA. Preserve mandatory phase-specific qualification, R-LATEST-V and main-merge approval; never infer these from a green ticket test. |
| Release | Retain packaging, native input, accessibility, visual, performance, latency and energy requirements. METAL-FIX performance remains OWED and the Block fixture and deferred syntax verification remain OUTSTANDING as recorded. |

## How to avoid triggering full CI for each ticket

- Use one unmerged working branch for each phase. Individual timeboxed tickets finish as separate commits with their tests/docs and a clean checkpoint, **not** separate GitHub PRs or foundation merges. Use isolated worktrees/branches for parallel changes and integrate into the phase branch under one coordinator. Do not repeatedly update a phase PR while work is still in progress.
- A normal backup push to the phase working branch is fine if it has no open PR and is outside the full CI push-branch list. Before pushing, verify the active triggers and branch name. Never use skip markers or change required check settings to avoid a run.
- Keep one native Mac slot and the existing NoMac fallback authorization protocol. Recheck affected tests after combining changes. No blind retries. Keep the intended phase target small enough to diagnose regressions; if higher risk warrants an early checkpoint, document the evidence needed and why.
- Make one phase PR with a per-ticket evidence summary; a green tip does not retroactively replace missing ticket-specific proof. Leave PR #35 and older PR reviews/validation records untouched unless separately authorized.

## PATCH-CLOSURE handoff

When the PC-3 foundation check passes, start PC-4 from the verified merge SHA. Continue the frozen remaining-path CSV and cache-hit proof, keeping existing scope and the two-hour clean-stop rule. Any PC-5 or later batch continues the same unpublished-as-a-PR phase branch; record its base and final SHA. Do not open a PC-4-only PR, merge individual batches, or run routine full hosted CI for them. When all PATCH-CLOSURE exit requirements are met, open one phase-close PR and qualify the exact combined candidate, then validate the integrated foundation SHA after approved merge. Carry R-UNIFY and release obligations as explicitly owed, not passed; flag a genuine phase-exit dependency conflict rather than assuming it is waived.
