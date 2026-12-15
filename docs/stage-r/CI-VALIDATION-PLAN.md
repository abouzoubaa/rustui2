# Stage R validation cadence

**Owner-approved 11 December 2026. Effective for new work starting with PC-4.** Full routine three-platform CI is now a **phase-close** check, not a per-ticket check. Leave the already-running PC-3 foundation validation alone. This changes when routine full CI runs, not which tests, review and acceptance gates must pass. **CI trigger enforcement (15 December):** the full PR jobs now require an explicit phase-close opt-in for the Stage R PRs described below. Branch protection, runners, budget and release gates are unchanged.

| When | Required evidence |
| --- | --- |
| Each work ticket | Focused compile, format and relevant regression tests; before/after proof for bug fixes; document each disposition, affected platforms and evidence on its commit. Review the ticket diff. Preserve native, visual and hot-path proof when the change requires it. |
| Early risk check | For shared code, Cargo/dependency/feature changes, build tooling, platform-specific code or unclear impact, test the affected platforms with focused coverage before stacking more work on it. If meaningful coverage cannot be obtained or a broader check is necessary, stop at a clean checkpoint and report what is missing. |
| Phase-close candidate | Open one PR once the combined phase work is ready. A maintainer adds the `stage-r-phase-close` label to trigger full macOS Source, Linux and Windows checks on the pinned candidate. Run the exact-head review separately. A missing, failed or cancelled required result is not a pass. |
| Phase merge and closure | Use the normal approved foundation merge, one at a time. Verify the required checks on the actual integrated merge SHA. Preserve mandatory phase-specific qualification, R-LATEST-V and main-merge approval; never infer these from a green ticket test. |
| Release | Retain packaging, native input, accessibility, visual, performance, latency and energy requirements. METAL-FIX performance remains OWED and the Block fixture and deferred syntax verification remain OUTSTANDING as recorded. |

## How to avoid triggering full CI for each ticket

- **Work serially:** reuse Adil’s existing native RustUI2 Codex thread, with one active ticket and one working branch for the phase. Do not create parallel ticket lanes, assign parallel implementation, create per-ticket branches/PRs, or ask Adil to reconcile multiple workers. A ticket ends with a separate commit, its tests/docs, and a clean checkpoint before the next ticket starts. Open the phase PR only when the combined candidate is ready.
- A normal backup push to the phase working branch is fine if it has no open PR and is outside the full CI push-branch list. Before pushing, verify the active triggers and branch name. Never use skip markers or change required check settings to avoid a run.
- Keep one native Mac slot and follow the [standing NoMac fallback procedure](latest/CI-SOURCE.md#standing-nomac-fallback) when an eligible Source job cannot acquire a hosted runner. Recheck affected tests after combining changes. No blind retries. Keep the intended phase target small enough to diagnose regressions; if higher risk warrants an early checkpoint, document the evidence needed and why.
- Make one phase PR with a per-ticket evidence summary; a green tip does not retroactively replace missing ticket-specific proof. Leave PR #35 and older PR reviews/validation records untouched unless separately authorized.

## Stage R GitHub trigger

- Applies to PRs targeting `r-latest-foundation` and the same-repository `r-latest-foundation` → `main` PR. Work remains on one phase branch; intermediate tickets do not open or merge PRs. If an intermediate PR is opened anyway, leave it unlabelled: only the lightweight eligibility job runs, and skipped jobs are **NOT RUN**, never merge evidence. The rolling PR into main stays unlabelled until its own integration gate is due.
- The maintainer creates the repository label `stage-r-phase-close` if absent and adds it only to the same-repository phase-close PR after confirming the candidate SHA. The label is not merge approval or paid-run approval. Removing it cancels active validation without launching another full run. Any new SHA on a still-labelled candidate invalidates the earlier receipt and triggers new full checks; remove the label before resuming intermediate work.
- The foundation push retains exact-merge validation. A push to foundation remains a phase integration, not a ticket checkpoint. No direct intermediate pushes or merges to foundation; a skipped green status is not an exception. Other PRs, push branches and manual qualification triggers are unchanged. No changes to NoMac eligibility or the test commands.

## PATCH-CLOSURE handoff

When the PC-3 foundation check passes, start PC-4 from the verified merge SHA. Continue the frozen remaining-path CSV and cache-hit proof, keeping existing scope and the two-hour clean-stop rule. Any PC-5 or later batch continues the same phase branch, without opening a PR; record its base and final SHA. Do not open a PC-4-only PR, merge individual batches, or run routine full hosted CI for them. When all PATCH-CLOSURE exit requirements are met, open one phase-close PR and qualify the exact combined candidate, then validate the integrated foundation SHA after approved merge. Carry R-UNIFY and release obligations as explicitly owed, not passed; flag a genuine phase-exit dependency conflict rather than assuming it is waived.
