# Source runner fallback

The required `source` job uses the existing Source checks and pass criteria. Linux and Windows remain hosted. The separate manual qualification jobs retain their existing status and do not count toward Source.

## Runner access and fork approval

GitHub must require approval for **all external contributors**. Owner rule: before approving a fork workflow at its exact head, inspect the full diff and approve only when it changes no path under `.github/`. Check again when the fork head changes. A fork that modifies workflow files remains unapproved, with Source pending.

The Source workflow routes fork PRs to `macos-15`, including when `SOURCE_RUNNER` is set. That expression is defense in depth. The repository approval setting and the owner’s approval rule control whether external workflows can execute. A label alone grants no trust.

Abium verifies the GitHub API reports `approval_policy: all_external_contributors` and a registered online runner with `self-hosted`, `macOS`, `ARM64` and `rustui2-source` labels before Adil enables the fallback. The runner uses the non-admin `rustui2-ci` account with its own workspace and no access to the owner’s home, keychain or credentials.

## Shared lock and job isolation

The host administrator provisions `/Users/Shared/rustui2/` as a root-owned directory that the two accounts can traverse and that they cannot modify. With native work idle, create `/Users/Shared/rustui2/native.lock` as a hard link to the owner’s existing `~/.cache/rustui-target/.rustui-tools-native.lock` inode. Preserve the owner’s write access for the parallel validation wrapper and give the runner read access. Verify the paths report identical device and inode numbers. Preserve the legacy pathname so existing checkouts continue to lock the same inode.

The self-hosted job checks the dedicated account and acquires the shared lock before cleaning or checking out the workspace. A missing or invalid shared lock fails setup. A busy lock waits at most ten minutes, then fails with a lock-timeout diagnostic. The job holds the lock until cleanup. Nested Source checks can use its existing locked descriptor. Build artifacts, home, toolchain, caches and temporary files use a private directory under runner temp. The self-hosted job skips the hosted artifact cache and cleans its workspace and private paths at the end.

## Run protocol

1. Run Source once on hosted `macos-15` for the reviewed revision. An unset `SOURCE_RUNNER` selects hosted.
2. If GitHub reports **NOT ACQUIRED**, Adil can set `SOURCE_RUNNER=rustui2-source` and run Source once for the same trusted revision after the access, lock and qualification checks hold. Restore the hosted default when the attempt finishes.
3. Any real Source failure stops the sequence. Fork PRs always use hosted Source. The other required job results remain independent.

The Source job summary records runner identity and labels, macOS version and architecture, the pinned toolchain, checkout and PR-head SHAs, and observed `scripts/check.sh` pass, fail and ignored counts. Qualification compares the same Source check suite on the CI-R1 PR head with **1,919 passed, 0 failed, 7 ignored, 11 groups**. Adil enables the candidate runner only for the qualification after Abium verifies the prerequisites. The self-hosted runner becomes eligible for fallback when qualification matches and hosted Linux and Windows are green. [Hosted baseline on c42953f3](https://github.com/abouzoubaa/rustui2/actions/runs/48498840710/job/148987796842)
