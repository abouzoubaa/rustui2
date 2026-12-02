# R0 ancestry dry run — WIP, NOT DONE

Stopped on the owner’s “any failed check” condition. This is scratch evidence only and is never merged into main. A helper used `.git/r-pre-2-evidence/` relative to the scratch checkout (where `.git` is a file), raised `NotADirectoryError`, and applied no merge-2 resolutions. A subsequent `git diff --check` returned 2 with leftover conflict markers in five files. This was an execution mistake during the dry run, not a failed main CI run. The unresolved diff and diagnostics were preserved locally under the main checkout’s `.git/r-pre-2-evidence/`; raw logs are not committed. Merge 2 was aborted to leave the published scratch branch clean at the completed first merge.

Main: `eaf4bd71ba24b337e19fb33cb025c28b936cdbee`. Package `gpui-fast-macos`, current path P = `crates/rustui-gpui-fast-macos`. Its compiled source is committed directly; step 12a materialization is not needed (`build=false`). Copy origin: FA-2 `844a0ea392371bd20e3df5f8f941882f48148eaa`; all nine differing/owned-only Rust files have approved patch attribution in CRATE-MAP.md.

## Commands and commits

```sh
git worktree add -b dryrun/r0-ancestry .git/r-pre-2-evidence/dryrun-worktree main
git merge -s ours --allow-unrelated-histories -m 'ancestry: gpui-fast-macos 0.1.14' ba877161ac09d9d7dfe43a4027b0e0d4de102fd7
git diff HEAD~1 HEAD --stat
git merge --no-ff -X subtree=crates/rustui-gpui-fast-macos 03c411e6aafcb31453d834f99f84d8fbe2e0d125
# resolve Cargo.toml, src/fast/mod.rs and src/window.rs; stage explicit paths
git commit -m 'dryrun: merge gpui-fast-macos 0.1.16 preserving RustUI changes'
git merge-base HEAD cff8c8d314698b091d1cdd3b978918ca8224ab9d
git merge --no-ff -X subtree=crates/rustui-gpui-fast-macos cff8c8d314698b091d1cdd3b978918ca8224ab9d
# resolution helper used wrong working directory; no resolutions applied
git diff --check  # exit 2: unresolved conflict markers; STOP
git merge --abort
git push origin refs/heads/dryrun/r0-ancestry:refs/heads/dryrun/r0-ancestry
```

| Commit | SHA |
| --- | --- |
| Crates.io 0.1.14 | ba877161ac09d9d7dfe43a4027b0e0d4de102fd7 |
| Crates.io 0.1.16 | 03c411e6aafcb31453d834f99f84d8fbe2e0d125 |
| Crates.io 0.1.19 | cff8c8d314698b091d1cdd3b978918ca8224ab9d |
| Ancestry-only merge | 39c56e3d9f4be317fe29a56967c21ac2917bbaed |
| Merge 1 / published scratch head | 356a72336edd5c060f7db47f5ae983c66b51193f |
| Merge 2 | NOT COMMITTED |


## U / R / C and automatic merges

| Merge | U | R | C | U minus C | Deleted upstream | Renamed upstream |
| --- | --- | --- | --- | --- | --- | --- |
| 0.1.14 → 0.1.16 | 13 | 11 | 3 | 10 | 0 | 0 |
| 0.1.16 → 0.1.19 (attempt, aborted) | 13 | 11 | 5 | 8 | 0 | 0 |

R includes the package-relative vendor checksum metadata file and Cargo wiring, as well as nine Rust files. U minus C includes clean automatic updates and additions; it is not a claim that all those files needed a three-sided content merge.

rename handling not exercised: 0 renames upstream

| Set | Files |
| --- | --- |
| U1 | `M	Cargo.lock`<br>`M	Cargo.toml`<br>`M	Cargo.toml.orig`<br>`M	README.md`<br>`M	src/display_link.rs`<br>`M	src/fast/composition.rs`<br>`A	src/fast/composition_capture.rs`<br>`A	src/fast/menu.rs`<br>`A	src/fast/menu_tests.rs`<br>`M	src/fast/mod.rs`<br>`M	src/pasteboard.rs`<br>`M	src/platform.rs`<br>`M	src/window.rs` |
| U2 | `M	Cargo.lock`<br>`M	Cargo.toml`<br>`M	Cargo.toml.orig`<br>`M	README.md`<br>`M	src/display_link.rs`<br>`M	src/fast/composition.rs`<br>`A	src/fast/display_link_lifecycle.rs`<br>`M	src/fast/mod.rs`<br>`M	src/gpui_macos.rs`<br>`M	src/platform.rs`<br>`M	src/system_notifications.rs`<br>`M	src/window.rs`<br>`A	src/window/native_views.rs` |
| R | `.cargo-checksum.json`<br>`Cargo.toml`<br>`src/display_link.rs`<br>`src/fast/composition.rs`<br>`src/fast/display_sync.rs`<br>`src/fast/frame_pacing.rs`<br>`src/fast/immediate_present.rs`<br>`src/fast/mod.rs`<br>`src/fast/present_order.rs`<br>`src/platform.rs`<br>`src/window.rs` |
| C1 | `Cargo.toml`<br>`src/fast/mod.rs`<br>`src/window.rs` |
| C2 | `Cargo.toml`<br>`src/display_link.rs`<br>`src/fast/composition.rs`<br>`src/fast/mod.rs`<br>`src/window.rs` |
| Clean upstream updates/additions, merge 1 | `Cargo.lock`<br>`Cargo.toml.orig`<br>`README.md`<br>`src/display_link.rs`<br>`src/fast/composition.rs`<br>`src/fast/composition_capture.rs`<br>`src/fast/menu.rs`<br>`src/fast/menu_tests.rs`<br>`src/pasteboard.rs`<br>`src/platform.rs` |
| Clean upstream updates/additions, attempted merge 2 | `Cargo.lock`<br>`Cargo.toml.orig`<br>`README.md`<br>`src/fast/display_link_lifecycle.rs`<br>`src/gpui_macos.rs`<br>`src/platform.rs`<br>`src/system_notifications.rs`<br>`src/window/native_views.rs` |


## Merge-1 conflict resolutions

| File | Resolution |
| --- | --- |
| crates/rustui-gpui-fast-macos/Cargo.toml | Retain both RustUI-owned dependency paths and adopt upstream ^0.1.16 versions. |
| crates/rustui-gpui-fast-macos/src/fast/mod.rs | Keep all RustUI display-sync/frame-pacing/presentation modules and add upstream menu module. |
| crates/rustui-gpui-fast-macos/src/window.rs | Keep RustUI experimental fullscreen/display-sync state, adopt upstream visibility/titlebar recovery, and combine the duplicate fullscreen-entry-failure callbacks into one containing both changes. |


Merge-2 conflicts remain unresolved: Cargo.toml, src/display_link.rs, src/fast/composition.rs, src/fast/mod.rs, src/window.rs. The paused attempt exposed interactions between RustUI’s frame-source variants and upstream’s native-view/lifecycle work; no preservation or build claim is made for a second merge.

## Criteria

| Criterion | Observed result |
| --- | --- |
| Ancestry commit changes no files | PASS: git diff HEAD~1 HEAD --stat empty |
| Merge 1 is a real two-parent merge | PASS: recorded merge commit; verify parents in Git |
| C1 subset U1 intersection R | True |
| Merge-2 base equals 0.1.16 | PASS: 03c411e6aafcb31453d834f99f84d8fbe2e0d125 |
| C2 subset U2 intersection (R or merge-1 resolutions) | True |
| Upstream deletions applied | 0 deletions in either range; no deletion case exercised |
| All files outside P identical to main | PASS at published merge-1 head: exact git diff main HEAD --stat -- . :!P empty |
| 0.1.14 ancestor of published scratch head | exit 0 |
| 0.1.16 ancestor of published scratch head | exit 0 |
| 0.1.19 ancestor of published scratch head | exit 1; second merge NOT DONE |
| Every RustUI change preserved after merge 2 | NOT VERIFIED: no second merge commit |
| Control without ancestry | NOT RUN; no control branch created |
| Overall two-merge dry run | NOT DONE |


## Merge settings and required integration rule

`allow_merge_commit=true`, `allow_squash_merge=false`, `allow_rebase_merge=false`, changed and confirmed through the owner-authorized repository API call.

R0 and every upstream-integration PR are merged with a real merge commit, never squash or rebase. After each merge, verify `git merge-base --is-ancestor <upstream vendor-crates commit> origin/main` returns 0 for every package merged.

Scratch branches are never merged into main. Vendor branches are never merged directly through standalone PRs; their commits may be incorporated only through approved R0 and upstream integration tickets, preserving verified ancestry.

## Layout recommendation

NOT DONE: the stop occurred before the comparative recommendation was completed. The owner chooses the R0 layout before R0 starts; this ticket does not make that architecture decision.

## Stop and resumption

The owner’s decision dated 2 Dec 2026, 22:23 authorized resuming R-PRE-2 after the earlier step-0 stop. No one has authorized continuing past this new failed-check stop. Resumption requires owner authorization; the failed check is not waived.
