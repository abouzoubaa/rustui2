# Source runner policy

The required `source` job defaults to the free GitHub-hosted `macos-15` runner. Its existing commands, pinned toolchain, locked Cargo invocations and 90-minute timeout apply to either runner. Linux and Windows continue using their existing hosted jobs. The separate manual qualification jobs remain outside this gate.

## Standing NoMac fallback

**Owner decision, 14 December 2026.** Adil gives Codex standing approval to operate the fallback below for `abouzoubaa/rustui2`. Each paid retry still needs its own exact ref and SHA in the router variables. Codex can operate those controls after verifying eligibility and credit, without asking Adil to repeat the approval.

**Adoption status.** Recorded locally at `54906435`; the procedure is not on foundation. Adoption is pending the PR. Authenticated NoMac dashboard read access for credit checks still needs confirmation.

### Eligibility and budget

- Start the required Source job on hosted `macos-15`. Use the fallback only when GitHub confirms **NOT ACQUIRED** due to runner allocation before any job steps ran. Verify the hosted label, absence of a runner assignment and steps, and the GitHub cancellation or allocation reason. A cancellation with no steps is insufficient by itself. If the cause is manual cancellation, supersession, a failed test, or unclear, stop.
- Use this policy only for a trusted same-repository PR targeting `r-latest-foundation` or an authoritative `push` to `r-latest-foundation`. Exclude forks, `main`, other repositories, optional jobs and duplicate runs. For a PR, verify the live PR head ref and SHA, base and expected merge-test SHA. For a push, verify the event, ref and SHA against the live remote foundation tip. Recheck the pins immediately before arming and again before dispatch.
- Check the exact SHA's run and attempt history, including alternate events, and any operator receipt. Allow at most one paid retry for the qualifying run and SHA. Count a submitted retry against that limit even if runner assignment fails. An uncertain earlier submission or an unverified SHA history means stop.
- Verify in NoMac's billing and installation controls that the app is scoped to this repository, the **$10 prepaid ceiling** applies, auto-top-up is off, and the available balance covers the permitted run. Spend from existing prepaid credit only. Stop if billing, access, sufficient credit, or the expected runner cannot be verified. GitHub job status and repository admin access do not establish NoMac credit or billing settings.
- GitHub must require approval for **all external contributors**. The owner approves a fork workflow only after checking the entire `.github/` diff for that exact head. Fork workflows with changes there remain unapproved. Fork Source stays hosted.

### Arm, dispatch and clear

1. Operate serially. Establish that no other operator is arming NoMac and that both repository variables are absent. Stop if either `NOMAC_APPROVED_REF` or `NOMAC_APPROVED_SHA` is already present, including a partially set pair. Also stop if another queued event or already-requested rerun could consume the pair during this authorization. Keep an assignment deadline and monitor the job while the variables are armed.
2. For a qualifying **PR**, set `NOMAC_APPROVED_REF` to the exact PR head branch and `NOMAC_APPROVED_SHA` to the exact head SHA. Verify both values. Close and reopen that same PR once to create the one paid `pull_request` run. Verify the reopened PR, new run, head, base and merge-test SHA.
3. For a qualifying **foundation push**, wait until any concurrent PR #8 run for that SHA has finished its initial hosted routing and cannot consume this authorization. Keep PR #8's run untouched. Set both variables for `r-latest-foundation` and the exact merge SHA, verify the pair, and rerun only the original push run's `source-routing` job and its Source dependent once. A Source-only rerun reuses the original routing output. A PR reopen does not recreate a push. [GitHub rerun behavior](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/re-run-workflows-and-jobs)
4. As soon as GitHub assigns the NoMac runner to the expected Source job, clear both variables. Also clear the variables set by this operation on timeout, failure, dispatch uncertainty or abandonment. Clean up a partial write if setup fails and verify that both variables are absent. If another operator has changed a value, stop and report it without deleting their authorization. If cleanup cannot be verified, report it immediately and stop further fallback work.
5. Record the hosted allocation failure, the qualified ref/SHA, event, run IDs and attempt, runner assignment, checkout SHA and required results, observed cost and cleanup confirmation. Report missing, skipped, cancelled or failed checks as such. Keep the existing exact-head review, Linux and Windows checks, pass criteria and post-merge verification.

The [router](../../../.github/workflows/ci.yml#L26-L60) defaults to hosted and checks the authorized ref and SHA case-sensitively. It also checks the repository identity for PRs. The operator verifies the eligible branch and PR base, allocation cause, retry count, budget, duplicate runs and cleanup. This procedure needs no workflow changes when the operator already has repository variable and retry permissions and authenticated read access to the NoMac installation and billing status. If only Abium can see billing, confirm one-time read access to the existing dashboard for the operator before dispatching a future paid retry. New credentials, settings or automation require a separate proposal and approval.

### Qualification and history

CI-R2 qualification compared the required checks with the hosted baseline of **1,919 passed, 0 failed, 7 ignored across 11 groups** at `c42953f3`. [Hosted baseline](https://github.com/abouzoubaa/rustui2/actions/runs/48498840710/job/148987796842)

The prior foundation run for `5340b5fc` came from PR #8's `pull_request` event. Source was **NOT ACQUIRED** on all three attempts. The same infrastructure failure occurred on the docs head of PR #31. The foundation push trigger queues checks on the actual merge SHA. [Foundation run](https://github.com/abouzoubaa/rustui2/actions/runs/48589479667) · [PR #31 run](https://github.com/abouzoubaa/rustui2/actions/runs/48619218427)

## Outstanding qualification blocker

The historical Block replay fixture is still **OUTSTANDING** due to its inherited checksum setup failure. The source-release gate excludes the fixture, and the later deferred release gate retains it. The helper, test, patch, source and metadata are byte-identical on foundation `5340b5fc` and PC-2. [Source exclusion](../../../scripts/verify-release.sh#L35) · [Deferred check](../../../scripts/verify-release.sh#L201) · [PC-2 ledger evidence](https://github.com/abouzoubaa/rustui2/blob/8638b6d7f007c00aa763acf38a2291a4f46d826a/docs/stage-r/latest/LEDGER.md#L2124-L2126)

## Stage R validation cadence

The [owner-approved Stage R plan](../CI-VALIDATION-PLAN.md) uses one active ticket and one phase branch. The local cadence candidate is pending a separately approved rollout. Routine full Source, Linux and Windows CI runs on an explicitly labelled same-repository phase-close candidate and on its integrated foundation SHA, not on intermediate tickets. An unlabelled Stage R PR has no full CI receipt. The standing fallback above applies when required Source CI is due. Source commands, timeouts and required checks are unchanged.

For a phase-close PR, the [read-only verifier](../CI-VALIDATION-PLAN.md#read-only-phase-close-receipt) prints the run, attempt, checkout SHA and runner for each required job, plus the separate owner-review result. Its output is the receipt at the stated UTC evaluation time. GitHub's checks box and skipped jobs on the rolling PR into main do not supply receipt evidence. An unlabelled PR cannot receive a new passing receipt. Historical receipts remain dated to their evaluations. Cancellation on label removal is **UNVERIFIED live**.

Immediately before an approved merge, run `--pre-merge` with the pinned head and base, then merge with `--match-head-commit` under the existing requirements. Run `--post-merge` to verify only the merge parents. Foundation push CI remains a separate check. Main’s merge requirements stay in force. Labelling a PR does not authorize a paid run. NoMac still requires its own authorization. The cost of the last NoMac run remains unverified.

For run association, verify the workflow path, PR event, head SHA and head branch. A non-empty GitHub PR list must name the requested PR and its live head (**LISTED**). When the list is empty, require the successful Source and Linux checkout steps to each name only that PR's merge ref, all three checkout SHAs to agree and the tested commit's parents to match the head and base (**CHECKOUT-PROOF**). This fallback preserves historical association evidence for a closed PR while the verdict stays FAIL.
