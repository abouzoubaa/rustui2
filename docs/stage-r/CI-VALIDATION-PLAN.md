# Stage R validation cadence

**Owner-approved 11 December 2026. Effective for new work starting with PC-4.** Full routine three-platform CI is now a **phase-close** check, not a per-ticket check. Leave the already-running PC-3 foundation validation alone. This changes when routine full CI runs, not which tests, review and acceptance gates must pass. **Local rollout candidate (15 December):** the cadence change requires an explicit phase-close opt-in for the Stage R PRs described below. It becomes live only after a separately approved rollout. Branch protection, runners, budget and release gates are unchanged.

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
- The maintainer creates the repository label `stage-r-phase-close` if absent and adds it only to the same-repository phase-close PR after confirming the candidate SHA. Merge approval and NoMac authorization remain separate from labelling. The local cadence is designed to cancel active validation on label removal without starting another full run. That cancellation is **UNVERIFIED live**. A new SHA on a still-labelled candidate triggers new full checks and requires a new receipt; remove the label before resuming intermediate work.
- The foundation push retains exact-merge validation. A push to foundation remains a phase integration, not a ticket checkpoint. No direct intermediate pushes or merges to foundation; a skipped green status is not an exception. Other PRs, push branches and manual qualification triggers are unchanged. No changes to NoMac eligibility or the test commands.

## Read-only phase-close receipt

Use the output of [the receipt verifier](../../scripts/stage-r-receipt.py) as the receipt. It makes authenticated GitHub GET requests for PRs in this repository. There is no automatic receipt. The GitHub checks box is not evidence. Skipped jobs on the rolling PR into main are **NOT RUN** and never count as merge evidence.

```sh
python3 scripts/stage-r-receipt.py PR_NUMBER
python3 scripts/stage-r-receipt.py PR_NUMBER --pre-merge HEAD_SHA BASE_SHA
# Only after separate merge approval and after existing merge requirements are met
gh pr merge PR_NUMBER --merge --match-head-commit HEAD_SHA
python3 scripts/stage-r-receipt.py --post-merge MERGE_SHA HEAD_SHA BASE_SHA
```

Capture the head and base SHAs from a passing receipt. Run `--pre-merge` immediately before an authorized merge. It repeats all checks and requires the label and both pins to hold. After merging, `--post-merge` checks only the commit's exact parents against the pins. It does not read the merged PR and does not establish post-merge CI. Verify the existing push-triggered checks on the integrated foundation SHA separately. Main's merge requirements are unchanged.

The verifier prints separate CI and owner-review results. CI requires a live, open, same-repository labelled PR and a successful full run from `.github/workflows/ci.yml` on the `pull_request` event. The run head SHA and branch must equal the PR head SHA and ref. The newest candidate's latest attempt is evaluated.

- **LISTED** applies when GitHub's non-empty `pull_requests` list includes the requested PR number and exact head SHA. A contradictory list fails.
- **CHECKOUT-PROOF** applies when the list is empty. The successful Source and Linux checkout steps must each name only `pull/<PR>/merge` for that PR number. All three successful checkout steps must print the same tested SHA, and its two parents must be the live head and base. For `--pre-merge`, the live SHAs must also match the pins. A closed PR can show proven historical association while its CI verdict remains FAIL.

A successful lightweight run can be set aside only when the cadence step log proves it was triggered by an unrelated label. A failed, cancelled or pending full run blocks the receipt. Checkout evidence comes only from each successful checkout step in that attempt. All three jobs must have tested the same commit with parents equal to the current head and base.

For any PR touching `.github/`, including the rollout PR, Adil must post this exact comment with the live 40-character SHAs:

```text
stage-r-owner-review: approved head HEAD_SHA base BASE_SHA
```

A missing or mismatched owner review leaves the CI verdict as reported, but blocks a successful exit when owner review is required. Labelling does not authorize merge or a paid NoMac run. Use the separate NoMac authorization procedure. The cost of the last NoMac run remains unverified. A receipt is true only at its UTC evaluation time. Removing the label keeps the historical receipt intact. A fresh evaluation without the label fails.

Offline fixture tests exercise the verifier and a single table of 15 cadence cases. The cadence test runs the checked-in Bash step and mirrors the concurrency expression. This is a mirror test only. The rollout still needs Adil's review and live GitHub verification. Recheck main and foundation branch protection and active rulesets before rollout. If main requires Source, Linux or Windows, or the settings cannot be read, stop the rollout. GitHub may treat skipped jobs as satisfying required checks.

## PATCH-CLOSURE handoff

When the PC-3 foundation check passes, start PC-4 from the verified merge SHA. Continue the frozen remaining-path CSV and cache-hit proof, keeping existing scope and the two-hour clean-stop rule. Any PC-5 or later batch continues the same phase branch, without opening a PR; record its base and final SHA. Do not open a PC-4-only PR, merge individual batches, or run routine full hosted CI for them. When all PATCH-CLOSURE exit requirements are met, open one phase-close PR and qualify the exact combined candidate, then validate the integrated foundation SHA after approved merge. Carry R-UNIFY and release obligations as explicitly owed, not passed; flag a genuine phase-exit dependency conflict rather than assuming it is waived.
