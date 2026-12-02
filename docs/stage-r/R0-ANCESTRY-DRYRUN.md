# R0 shared-ancestor dry run

**PASS: two consecutive experimental merges, verified ancestry and source preservation.** Scratch branch `dryrun/r0-ancestry` is evidence only and is never merged into main. This is not a compiled/runtime upgrade acceptance: main source and dependency pins are unchanged.

Main `eaf4bd71ba24b337e19fb33cb025c28b936cdbee`; selected package `gpui-fast-macos`, path P = `crates/rustui-gpui-fast-macos`. It has proven FA-2 copy provenance and nine RustUI-modified/owned-only Rust files, so no fallback crate was needed. Cargo compiles its committed source directly (`build=false`); step 12a patch-replay materialization does not apply.

## Commands run

All recovery checkout/worktree operations used explicit absolute paths or `git -C`. The commands below show the final successful sequence, with the first attempt/recovery recorded separately.

```sh
git -C /Users/Abium/Developer/rustui2 worktree add -b dryrun/r0-ancestry /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree main
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree merge -s ours --allow-unrelated-histories -m 'ancestry: gpui-fast-macos 0.1.14' ba877161ac09d9d7dfe43a4027b0e0d4de102fd7
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree diff HEAD~1 HEAD --stat
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree merge --no-ff -X subtree=crates/rustui-gpui-fast-macos 03c411e6aafcb31453d834f99f84d8fbe2e0d125
# resolve and explicitly stage the three conflicted files; commit as a merge
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree merge-base HEAD cff8c8d314698b091d1cdd3b978918ca8224ab9d
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree merge --no-ff -X subtree=crates/rustui-gpui-fast-macos cff8c8d314698b091d1cdd3b978918ca8224ab9d
# resolve five conflicts and adapt the added lifecycle match; stage explicit paths
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree diff --cached --check
# Rust 1.100.1 rustfmt --emit stdout parsed resolved Rust files without changing them
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree commit -m 'dryrun: merge gpui-fast-macos 0.1.19 preserving RustUI changes'
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree diff main HEAD --stat -- . ':!crates/rustui-gpui-fast-macos'
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree merge-base --is-ancestor ba877161ac09d9d7dfe43a4027b0e0d4de102fd7 HEAD
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree merge-base --is-ancestor 03c411e6aafcb31453d834f99f84d8fbe2e0d125 HEAD
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree merge-base --is-ancestor cff8c8d314698b091d1cdd3b978918ca8224ab9d HEAD
git -C /Users/Abium/Developer/rustui2 push origin refs/heads/dryrun/r0-ancestry:refs/heads/dryrun/r0-ancestry
```

| Object | SHA |
| --- | --- |
| Vendor 0.1.14 | ba877161ac09d9d7dfe43a4027b0e0d4de102fd7 |
| Vendor 0.1.16 | 03c411e6aafcb31453d834f99f84d8fbe2e0d125 |
| Vendor 0.1.19 | cff8c8d314698b091d1cdd3b978918ca8224ab9d |
| Ancestry-only merge | 39c56e3d9f4be317fe29a56967c21ac2917bbaed |
| Merge 1 | 356a72336edd5c060f7db47f5ae983c66b51193f |
| Merge 2 / pushed scratch head | c6d63ad948b27f9b8fd42e159e6f1dd439ed961a |


## U / R / C and clean updates

| Merge | U | R | C | Clean upstream updates/additions (U minus C) | Deleted upstream | Renamed upstream |
| --- | --- | --- | --- | --- | --- | --- |
| 0.1.14 → 0.1.16 | 13 | 11 | 3 | 10 | 0 | 0 |
| 0.1.16 → 0.1.19 | 13 | 11 | 5 | 8 | 0 | 0 |

R includes Cargo path wiring and the vendor checksum metadata, alongside the nine Rust files. The clean-update column includes non-conflicting additions/updates, not only files requiring a three-way content merge. The first merge’s content auto-merges were display_link.rs, composition.rs and platform.rs; the second’s was platform.rs.

rename handling not exercised: 0 renames upstream

| Set | Package-relative files |
| --- | --- |
| U1 | `M	Cargo.lock`<br>`M	Cargo.toml`<br>`M	Cargo.toml.orig`<br>`M	README.md`<br>`M	src/display_link.rs`<br>`M	src/fast/composition.rs`<br>`A	src/fast/composition_capture.rs`<br>`A	src/fast/menu.rs`<br>`A	src/fast/menu_tests.rs`<br>`M	src/fast/mod.rs`<br>`M	src/pasteboard.rs`<br>`M	src/platform.rs`<br>`M	src/window.rs` |
| U2 | `M	Cargo.lock`<br>`M	Cargo.toml`<br>`M	Cargo.toml.orig`<br>`M	README.md`<br>`M	src/display_link.rs`<br>`M	src/fast/composition.rs`<br>`A	src/fast/display_link_lifecycle.rs`<br>`M	src/fast/mod.rs`<br>`M	src/gpui_macos.rs`<br>`M	src/platform.rs`<br>`M	src/system_notifications.rs`<br>`M	src/window.rs`<br>`A	src/window/native_views.rs` |
| R | `.cargo-checksum.json`<br>`Cargo.toml`<br>`src/display_link.rs`<br>`src/fast/composition.rs`<br>`src/fast/display_sync.rs`<br>`src/fast/frame_pacing.rs`<br>`src/fast/immediate_present.rs`<br>`src/fast/mod.rs`<br>`src/fast/present_order.rs`<br>`src/platform.rs`<br>`src/window.rs` |
| C1 | `Cargo.toml`<br>`src/fast/mod.rs`<br>`src/window.rs` |
| C2 | `Cargo.toml`<br>`src/display_link.rs`<br>`src/fast/composition.rs`<br>`src/fast/mod.rs`<br>`src/window.rs` |
| Merge-1 clean updates/additions | `Cargo.lock`<br>`Cargo.toml.orig`<br>`README.md`<br>`src/display_link.rs`<br>`src/fast/composition.rs`<br>`src/fast/composition_capture.rs`<br>`src/fast/menu.rs`<br>`src/fast/menu_tests.rs`<br>`src/pasteboard.rs`<br>`src/platform.rs` |
| Merge-2 clean updates/additions | `Cargo.lock`<br>`Cargo.toml.orig`<br>`README.md`<br>`src/fast/display_link_lifecycle.rs`<br>`src/gpui_macos.rs`<br>`src/platform.rs`<br>`src/system_notifications.rs`<br>`src/window/native_views.rs` |


## Every conflict resolution

| Merge | File | Resolution |
| --- | --- | --- |
| 1 | crates/rustui-gpui-fast-macos/Cargo.toml | Retain both RustUI-owned dependency paths and adopt upstream ^0.1.16 versions. |
| 1 | crates/rustui-gpui-fast-macos/src/fast/mod.rs | Keep all RustUI display-sync/frame-pacing/presentation modules and add upstream menu module. |
| 1 | crates/rustui-gpui-fast-macos/src/window.rs | Keep RustUI experimental fullscreen/display-sync state, adopt upstream visibility/titlebar recovery, and combine the duplicate fullscreen-entry-failure callbacks into one containing both changes. |
| 2 | crates/rustui-gpui-fast-macos/Cargo.toml | Retain RustUI-owned paths and adopt upstream ^0.1.19 constraints. |
| 2 | crates/rustui-gpui-fast-macos/src/display_link.rs | Keep RustUI configure_fast and add upstream set_paused. |
| 2 | crates/rustui-gpui-fast-macos/src/fast/mod.rs | Retain RustUI modules and add upstream display_link_lifecycle. |
| 2 | crates/rustui-gpui-fast-macos/src/fast/composition.rs | Keep drawable-waker and experimental display-sync hooks alongside upstream native-view/transaction logic; retain existing View/Legacy scheduling while upstream switching applies to Metal/DisplayLink. |
| 2 | crates/rustui-gpui-fast-macos/src/window.rs | Keep RustUI frame-source variants, immediate presentation, popups and display sync; add upstream native-view state/layout and visibility; extend new diagnostics to the retained variants. |
| 2 | crates/rustui-gpui-fast-macos/src/fast/display_link_lifecycle.rs | Adapt upstream-added visibility handling to preserve start/stop behavior for retained RustUI View/Legacy variants. |


The added display_link_lifecycle.rs adaptation was not a Git conflict; it makes the upstream visibility match cover RustUI’s retained View/Legacy variants. The combined window callback retains both RustUI’s display-sync reset and upstream’s titlebar/traffic-light recovery.

## RustUI changes preserved after merge 2

Each of the nine files listed in step 7c was diffed against the upstream 0.1.19 package and inspected against main. Every main-added nonblank line remains; all four RustUI-only files remain byte-identical to main. The five shared files retain RustUI’s hooks while adding upstream changes. Full raw diffs remain local, rather than being committed as logs.

| Rust file | Main-added lines retained | Preservation evidence |
| --- | --- | --- |
| src/display_link.rs | 5 / 5 | Diff inspected: RustUI additions retained alongside upstream edits |
| src/fast/composition.rs | 46 / 46 | Diff inspected: RustUI additions retained alongside upstream edits |
| src/fast/mod.rs | 7 / 7 | Diff inspected: RustUI additions retained alongside upstream edits |
| src/platform.rs | 21 / 21 | Diff inspected: RustUI additions retained alongside upstream edits |
| src/window.rs | 822 / 822 | Diff inspected: RustUI additions retained alongside upstream edits |
| src/fast/display_sync.rs | 24 / 24 | Byte-identical to main |
| src/fast/frame_pacing.rs | 254 / 254 | Byte-identical to main |
| src/fast/immediate_present.rs | 78 / 78 | Byte-identical to main |
| src/fast/present_order.rs | 18 / 18 | Byte-identical to main |


## Criteria

| Criterion | Result |
| --- | --- |
| Ancestry-only merge changes no files | PASS: empty diff against first parent |
| Two real merge commits | PASS: merge 1 parents are ancestry / vendor 0.1.16; merge 2 parents are merge 1 / vendor 0.1.19 |
| C1 subset U1 intersection R | PASS |
| C2 subset U2 intersection (R union merge-1 resolution files) | PASS |
| Merge-2 base exactly vendor 0.1.16 | PASS: 03c411e6aafcb31453d834f99f84d8fbe2e0d125 |
| Upstream deletions applied under P | PASS with 0 deletions in both ranges; deletion handling was not exercised |
| Renames | 0 in both ranges; rename handling not exercised |
| Files outside P byte-identical to main | PASS: exact git diff main HEAD --stat -- . :!P is empty |
| Vendor 0.1.14 ancestor of scratch head | PASS: exit 0 |
| Vendor 0.1.16 ancestor of scratch head | PASS: exit 0 |
| Vendor 0.1.19 ancestor of scratch head | PASS: exit 0 |
| RustUI changes in all nine files preserved | PASS by per-file diffs and addition checks; four owned-only files byte-identical |
| Resolved merge parser / diff checks | PASS: Rust parser exit 0; resolved git diff --check and staged check exit 0 |
| Overall requested structural dry run | PASS |


No package compilation, GUI acceptance or performance approval is claimed for this isolated one-crate experiment. The actual pinned workspace separately passed the required source and workspace checks.

## Control without shared ancestry

A fresh local branch was created from main in the clean scratch worktree. Merge 1 ran without the ours/ancestry merge:

```sh
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree switch -c dryrun/r0-ancestry-control main
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree merge --no-ff --allow-unrelated-histories -X subtree=crates/rustui-gpui-fast-macos 03c411e6aafcb31453d834f99f84d8fbe2e0d125
# record conflicts and all 13 changed/index paths
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree merge --abort
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree switch dryrun/r0-ancestry
git -C /Users/Abium/Developer/rustui2/.git/r-pre-2-evidence/dryrun-worktree branch -D dryrun/r0-ancestry-control
```

Control: **10 add/add conflicts, 13 changed files and 13 index paths**, versus 3 content conflicts and 13 changed files with ancestry. The control branch was deleted locally and was never pushed.

| Control conflicts |
| --- |
| crates/rustui-gpui-fast-macos/Cargo.lock |
| crates/rustui-gpui-fast-macos/Cargo.toml |
| crates/rustui-gpui-fast-macos/Cargo.toml.orig |
| crates/rustui-gpui-fast-macos/README.md |
| crates/rustui-gpui-fast-macos/src/display_link.rs |
| crates/rustui-gpui-fast-macos/src/fast/composition.rs |
| crates/rustui-gpui-fast-macos/src/fast/mod.rs |
| crates/rustui-gpui-fast-macos/src/pasteboard.rs |
| crates/rustui-gpui-fast-macos/src/platform.rs |
| crates/rustui-gpui-fast-macos/src/window.rs |


## Merge policy

`gh api repos/abouzoubaa/rustui2 --jq '{allow_merge_commit,allow_squash_merge,allow_rebase_merge}'` confirmed `true, false, false`, after the owner-authorized settings update.

R0 and every upstream-integration PR are merged with a real merge commit, never squash or rebase. After each merge, verify `git merge-base --is-ancestor <upstream vendor-crates commit> origin/main` returns 0 for every package merged.

Scratch branches are never merged into main. Vendor branches are never merged directly through standalone PRs; their commits may be incorporated only through approved R0 and upstream integration tickets, preserving verified ancestry.

## Recommended R0 layout — owner decision pending

| Option | Implication |
| --- | --- |
| Stable per-package subtrees, for example crates/upstream/<published-package> | Uniform stable P for each package-root archive chain; no version in the path; requires an explicit approved Cargo path-wiring/layout migration in R0. |
| Keep current crates/rustui-gpui-* and vendor paths | The dry run proves shared ancestry also works at an existing owned path. Existing wiring moves less, but versioned vendor directories need a stable future path policy. |


**Recommendation:** use stable per-package source subtrees for R0, preserving package contents and current RustUI deltas, with the owner choosing the actual root before implementation. The experiment shows that a rename is not technically required for ancestry; the uniform layout recommendation is for subsequent maintainability. This ticket implements no layout change. The recommendation does not block this documentation PR; R0 cannot start until the owner chooses.

## Execution error and owner-authorized recovery

The initial resolution helper used evidence paths relative to the scratch checkout, where `.git` is a file. It raised NotADirectoryError and applied no merge-2 resolutions. A following diff check saw the still-unresolved intermediate merge and returned 2. Work was preserved as WIP, the unresolved diff and diagnostics were saved, and merge 2 was aborted.

The owner explicitly authorized recovery (received 2 Dec 2026, 23:15:37 UTC): treat this as an execution error, use absolute paths or explicit git -C, retry once, then run all checks on the resolved result. The retry reproduced the expected five conflicts, resolved them, created a real merge commit, and passed every structural/preservation check above. Original evidence was retained without overwriting it. The standing instructions now distinguish one recoverable execution error from a substantive validation failure or repeated execution failure.

The earlier owner decision dated 2 Dec 2026, 22:23 authorized continuation past the previous step-0 stop. No substantive gate has been waived.
