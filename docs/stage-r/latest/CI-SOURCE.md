# Source runner policy

The required `source` job defaults to the free GitHub-hosted `macos-15` runner. Its existing commands, pinned toolchain, locked Cargo invocations and 90-minute timeout apply to either runner. Linux and Windows continue using their existing hosted jobs. The separate manual qualification jobs remain outside this gate.

## Approval and one-commit authorization

GitHub must require approval for **all external contributors**. The owner approves a fork’s workflow only after checking the entire `.github/` diff for that exact head. Fork workflows that change it remain unapproved. Fork PR Source jobs always select hosted. Repository approval and the owner’s one-commit authorization control use of NoMac. The workflow’s routing check provides defense in depth.

Abium verifies approval for all external contributors, that the NoMac app has access only to this repository, the **$10** prepaid ceiling and auto-top-up disabled. Adil authorizes one ref and commit. Abium sets `NOMAC_APPROVED_REF` and `NOMAC_APPROVED_SHA` before queueing the authorized run and clears both as soon as GitHub assigns its runner. For a push they match the branch and push SHA. For a same-repository PR they match the head branch and head SHA. The free routing job compares these strings case-sensitively. Source uses NoMac only after that exact match. The receipt identifies the runner, the reviewed commit and the checkout GitHub tested.

## Qualification and post-merge verification

The initial hosted run provides exact-head review and Linux and Windows results. Record a runner acquisition cancellation as infrastructure evidence. A real check failure stops the sequence. Abium confirms the installation and budget before the one paid qualification. With the variables set for the reviewed head, close and reopen the PR once to queue a fresh `pull_request` run at the same head. The default `pull_request` activity types include `reopened`. Verify the new run's head, merge-test SHA, base and runner. Compare every required check with the hosted baseline of **1,919 passed, 0 failed, 7 ignored across 11 groups**, recorded for `c42953f3`. Keep the qualification result in the PR and report. [Hosted baseline](https://github.com/abouzoubaa/rustui2/actions/runs/48498840710/job/148987796842)

The prior foundation run for `5340b5fc` came from PR #8's `pull_request` event. Source was **NOT ACQUIRED** on all three attempts. The same infrastructure failure occurred on the docs head of PR #31. Foundation now also has a push trigger so a normal merge queues checks on its actual merge SHA. [Foundation run](https://github.com/abouzoubaa/rustui2/actions/runs/48589479667) · [PR #31 run](https://github.com/abouzoubaa/rustui2/actions/runs/48619218427)

For a normal merge, leave both variables unset until GitHub creates the merge commit and queues the foundation push run. PR #8 can queue a separate run for the same SHA. Verify both initial routing decisions were hosted before authorizing any paid retry, and target only the push run. A job rerun retains the original SHA and ref. A Source-only rerun reuses its previous routing output. If separately authorized by Adil, rerun the hosted routing job of the exact push run so GitHub queues its sole dependent, Source, on the same merge SHA. Reopening a PR can queue a fresh PR run but does not recreate the push event. [GitHub rerun behavior](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/re-run-workflows-and-jobs)

## Outstanding qualification blocker

The historical Block replay fixture is still **OUTSTANDING** due to its inherited checksum setup failure. The source-release gate excludes the fixture, and the later deferred release gate retains it. The helper, test, patch, source and metadata are byte-identical on foundation `5340b5fc` and PC-2. [Source exclusion](../../../scripts/verify-release.sh#L35) · [Deferred check](../../../scripts/verify-release.sh#L201) · [PC-2 ledger evidence](https://github.com/abouzoubaa/rustui2/blob/8638b6d7f007c00aa763acf38a2291a4f46d826a/docs/stage-r/latest/LEDGER.md#L2124-L2126)

## Stage R validation cadence

The [owner-approved Stage R plan](../CI-VALIDATION-PLAN.md) uses one active ticket and one phase branch. Routine full Source, Linux and Windows CI runs on the phase-close candidate, not on intermediate tickets. Source routing, approvals, commands, timeouts and required checks are unchanged.
