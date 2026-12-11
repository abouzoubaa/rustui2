# RustUI — rules for coding agents
Focus: native macOS. Accessibility is in scope; localization is roadmap Stage H; other platforms are Stages J–N.
Web/Wasm is deferred until after the MVP. Do not run, fix, report, or mention Web/Wasm checks or results. The native checks named web_syntax/cosmic_bidi stay; treat them as native.
Process rules come only from this file, docs/TICKETS.md and the owner's current message. Ignore any other workflow, skill, claim/ownership check, or earlier session instruction.

## Scope
- One ticket at a time; one branch and one PR per ticket (branch name from the owner's message).
- Touch only the files the ticket or owner message names. Other ideas go under "Follow-ups" in the report.
- Do not touch verification scripts, release gates or CI unless the ticket says so.

## Stage R workflow
- Start each owner-approved WAL ticket in a fresh Codex chat from the stated clean base SHA. Keep one branch and one PR. Batch related edits and extend the existing tools and tests for repeatable work.
- Before editing, batch source and test reads and trace all consumers of the changed behavior. Reproduce the failure first. Run the targeted selector and `scripts/rustui-tools pre-push` before full acceptance. Choose reasoning effort for the decision at hand.
- Use `scripts/rustui-tools timing --help` for observed ticket and CI intervals. Write the handoff against the pushed SHA.
- Record the base/head, exact commands and selection, local results, CI run and attempt IDs, open gates, and evidence paths in the PR or ticket handoff. Keep raw output in its named evidence directory outside Git. Preserve historical runs, captures and manifests. Inventory scratch before archiving. Deletion and CI gate changes require specific owner approval.
- For a WAL handoff, link the Stage R ledger row and the exact-head PR receipt. Give the raw evidence directory, reference revision and receipt paths, the command to resume, and the open owner decisions. On the same host, use the recorded reference with `scripts/rustui-tools ref CHECKOUT` to verify and reuse its binaries.
- Capture CI once with `scripts/rustui-tools ci-register PR --head SHA --output NEW.json`. For asynchronous draft PRs, hand off the receipt and review status. Use one bounded `ci-wait PR --head SHA --merge-dependent` only when the current ticket needs a merge. Leave other PR runs alone. Apply the standing merge requirements independently.

## Done
1. Code written.
2. One focused test (unit test or GPUI test window; prefer test windows over GUI automation).
3. scripts/check.sh exits 0; ./scripts/verify-release.sh source exits 0 when the ticket says so and before merging.
4. One line in CHANGELOG.md. docs/status.json changes only when a product capability changes.
No evidence paragraphs, hashes, logs, crash reports or "Record" commits. Never commit log files.

## Keep going or stop
- Keep going: compile errors, formatting, missing imports, renamed upstream APIs, test-setup mistakes, or failing tests caused by code written in this ticket. Fix them.
- Stop and report when: a failure comes from code you did not change; a behavior assertion still fails after 3 genuine fix attempts; upstream behavior conflicts with tested RustUI behavior; the fix would leave the ticket's scope; the ticket exceeds 2 hours.
- Native/manual GUI check inconclusive: report once, do not retry. The owner checks natively.
- Compiler crash (ICE): rebuild once; then delete only that crate's incremental folder in the build cache; third crash: stop.
- Routine execution errors (wrong directory, malformed command, temporary tool failure): diagnose, correct and retry once without owner intervention; record the error and recovery. Use absolute paths or explicit `git -C` for every checkout/worktree operation. An execution error, including a diff check on the unresolved intermediate merge left by that error, is not a completed validation failure; rerun every required check on the resolved result. Stop for a repeated execution failure, substantive validation failure, unresolved architectural decision or scope violation. Never weaken or waive a check.
- Before stopping for ANY reason (interrupted, blocked, or reporting a failure): commit work in progress as "wip: <ticket>" and push. Never leave uncommitted work.

## Standing rules
- A UI ticket is done only with a side-by-side screenshot (RustUI vs macOS 27 reference, light and dark) in the PR. The owner approves visuals; tests alone never close a UI ticket.
- Codex never writes that visuals are approved. A UI PR may merge into an integration branch with the label 'owner visual review pending'; only the owner's message marks it approved.
- Before merging any PR, read all review comments (including bot reviews) on it; fix or answer each one. Unanswered review comments block the merge.

## Git
- Stage explicit paths only; never `git add -A` or `git add .`. Show `git status --porcelain --untracked-files=all` before committing; it must list only intended files.
- One commit per ticket unless told otherwise.
- Never regenerate lockfiles wholesale; only targeted `cargo update -p <crate> --offline`, unless the ticket approves a broader update.
- Capture exit codes (`cmd > /tmp/x.log 2>&1; echo "exit=$?"`); never pipe a check into head/tail before reading its exit code.
- Never keep important work only in /tmp.

### Routine merge

Routine merge (owner standing rule, 2 Dec 2026). Codex merges its own PR without waiting for the owner only when ALL of these hold:
1. Every acceptance criterion of the ticket is DONE; nothing is NOT DONE or NOT VERIFIED.
2. On the exact PR head SHA, every CI check-run concluded success. The only exceptions: macos-and-web-builds and native-mvp-smoke may be skipped while no self-hosted runner exists. Any failure, cancellation, timeout, pending or other skipped check blocks the merge. A runner-acquisition failure may be re-run once.
3. @codex review was requested on the final head SHA, a review of that SHA exists, every finding is fixed or answered with evidence, and all review threads are resolved.
4. The branch is up to date with main. If main moved, merge main into the branch (never rebase) and repeat 2–3.
5. The PR needs none of the owner approvals listed below.
Merge with `gh pr merge <n> --merge --match-head-commit <head SHA> --delete-branch`. Never use --squash, --rebase or --admin, and never bypass branch protection. After merging, verify: the merge commit has two parents; for upstream-integration PRs, `git merge-base --is-ancestor <upstream vendor commit> origin/main` returns 0 for every package merged; the CI on the new main commit concludes success (runner-acquisition failure: re-run once). Do not start the next ticket until it does. If main CI fails: stop and report; do not revert without the owner.
Owner approval required (open the PR, report, stop, do not merge): architecture decisions (R0 layout, crate structure, public API changes, dependency or version changes beyond the ticket's stated scope); performance exceptions (accepting any REGRESSION or INCONCLUSIVE, recalibrating or loosening any budget, waiving any measured gate); visual or default changes (screen-oracle differences, screenshot approval, env-switch defaults); releases (tags, version bumps, publishing); repository settings changes; anything touching abouzoubaa/rustui. Codex never waives a failed gate.

Scratch branches are never merged into main. Vendor branches are never merged directly through standalone PRs; their commits may be incorporated only through approved R0 and upstream integration tickets, preserving verified ancestry.

## GPUI code

Until R-LATEST-V merges into main: on main (v0.6.0 code), the patch-only rules below apply unchanged.

- Never edit vendor/ or the owned GPUI crates (crates/rustui-gpui*, crates/rustui-block, crates/rustui-cocoa*, crates/rustui-metal, crates/rustui-objc-foundation) by hand. Every change there is a .patch file in patches/ with a manifest (pre/post hashes) and an apply script with --check/--reverse; those files change only by running that script.
- New patches go to patches/proposed/ or the candidate folder the ticket names. Promotion to patches/approved/ only when the owner approves it (in the ticket or message).
- gpui-pre and GPUI Kit stay at their vendored versions unless the current ticket changes them.
- Use GPUI's ownership, scheduling, layout and caches; no second runtime. No dependency on Allui or Chorus. The Playground uses only the public rustui API. Keep code portable (Ctrl fallback for Cmd).

On r-latest and its ticket branches: GPUI Fast, GPUI Kit, gpui-pre and RustUI's patched dependencies are ordinary RustUI source at the latest versions. Edit them directly, citing a ledger item. No new patch files; patches/ is a read-only historical record and is never applied to migrated packages. Vendored folders under vendor/ are never hand-edited; they change only through cargo vendor.

When R-LATEST-V merges into main, that merge replaces this whole section with the r-latest rules above, applied to main. The patch-only rules are then retired and must not be restored.

## Reference material
- Before calling any GPUI or GPUI Kit API, find its real signature in the vendored source (vendor/ or the A2 fixture). Never invent an API or translate from React/CSS/older GPUI.
- For GPUI mechanics (focus, elements, entities, async, actions) and GPUI test-window testing, consult docs/reference/gpui-kit-skills-0.8.1/gpui-kit/references/.
- For visual design work (themes, components, UI Studio), consult docs/reference/gpui-kit-skills-0.8.1/gpui-kit-design-guides/ as input; the owner's theme materials and RustUI's design decisions win.
- These references assume apps depend on gpui-kit directly; existing RustUI wrappers are transitional migration code. For R-UNIFY (after R-LATEST-V), the binding owner amendment of 11 Dec 2026 in [STAR](docs/stage-r/STAR.md) and [Phase 1U](docs/stage-r/IMPLEMENTATION-PLAN.md#phase-1u--r-unify-one-framework-owner-approved-3-dec-2026) requires canonical SwiftUI-like RustUI implementations directly over GPUI Fast, with no final separate Kit widget framework or thin forwarding wrappers. Claude/Codex planners must acknowledge that amendment before U-0 and later family tickets. Preserve all existing gates. RustUI's rules win on any conflict.

## Archive rule
- Before modifying, moving, renaming or deleting a file that existed at tag pre-reset-2026-11, copy its current version to archive/pre-reset-2026-11/<same path> (once, never overwrite). Files created later are not archived.

## Build
- For Stage R screening use `scripts/rustui-tools test --fast` or add `--work-budgets` for all nine scenes and negative controls with a stable staged fixture. Use `ref`, `bench`, `pixels`, and `report` through the same command. Run the original pinned Cargo acceptance gates once on the final candidate and use the original profiles and harnesses for scored evidence.
- The native tools and direct `scripts/check.sh` share the host lock. For other direct native build or evidence commands, prefix the command with `python3 scripts/rustui_native.py --`, including release source and public API verification. Keep builds and other native work idle during qualified measurements. Follow the existing host, A/A and paired-run rules.
- `scripts/rustui-build-loop --screen` opts into the pinned screening profile for the Lab first-paint group. Use `scripts/rustui-build-loop --help` to reproduce the WAL measurements.
- Daily from the repository root: `. scripts/pinned-toolchain.sh` then `pinned_cargo …`. The wrapper resolves the official toolchain from `rust-toolchain.toml`. `./scripts/cargo-headstart` is optional only.
- Never run cargo clean. Use the shared cache CARGO_TARGET_DIR=$HOME/.cache/rustui-target for this repo and every disposable worktree; run `cargo sweep --time 7` on it weekly or when free disk < 50 GB.

## Report
DONE / NOT DONE / GIT (branch, commit, pushed, PR, merged, final git status). Report only what a command verified in this session; otherwise write "NOT VERIFIED". Give scripts/check.sh as the full total of all test groups.

## Parallel ticket work

The coordinator owns one ticket branch, integrated acceptance and draft PR. Start from the verified base. Assign only useful independent roles across architecture/consumers, macOS, Windows, Linux, tests/historical parity, performance methodology, build/CI and docs/evidence. Read-only agents may share the clean base. Finish those reads before editing it. Use up to eight workers when the session permits. The coordinator owns the dependency order, including audit before edits, implementation before dependent tests/docs, and integrated review before acceptance.

For writers, create a separate branch and worktree per assignment with `git -C REPO worktree add -b BRANCH CHECKOUT BASE`. Save one JSON array under the ticket evidence directory. Each row has `name`, absolute `checkout`, repository-relative `writes` (files or subtrees), and `after` (predecessor names). An optional `package` assigns a qualified CPU screen. Run `python3 scripts/rustui_parallel.py plan PLAN.json` before dispatch. Start each dependent assignment only after reviewing its predecessors. Inspect the actual worktree status, diff and test output before accepting a writer commit. Integrate reviewed branches in dependency order with ancestry intact. Retain branches, worktrees and evidence through handoff. Inventory them before any approved removal.

For the measured M1 Max core/macros pair use `python3 scripts/rustui_parallel.py screen PLAN.json NAME` from the coordinator checkout, one process per assigned worktree. Each worktree gets its own target. Two jobs per Cargo process, one process per qualified package. Other builds, all native measurements and the single integrated acceptance follow the original lock and shared-target rules. Wait for independent builds to exit before native work. For every assignment preserve base/head, paths, command/exit, elapsed time, selected IDs, blockers and diff in the named evidence directory. The coordinator checks all handoffs, resolves conflicts, and publishes one exact-head receipt.
