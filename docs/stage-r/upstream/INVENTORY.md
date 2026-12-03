# R-PRE-1 upstream diff inventory

Overlap superseded by R-PRE-2 overlap-v2 files (name-based matching missed renamed packages).

**R-PRE-2 WIP:** overlap-v2 is blocked by the nested `gpui-base-examples` mapping defect described in CRATE-MAP.md; its supersession is not accepted until that failure is corrected and revalidated.

This is a commit inventory and pristine source mirror verification, with no porting decisions or specifications. RustUI patch/manifest baseline: `d20e706fe3f43a1658c792be09c48ba4e2fe3b28`; `patches/approved` tree: `7abf9c74bc3e1c73def16a9810f751cd1b81596a`.

## Method and CSV schema

The ranges exclude their base and include their top. Membership and order come from `git log --no-merges --reverse -M --name-status <base>^{commit}..<top>^{commit}`. A title containing “Merge pull request” is still included if Git reports only one parent. Release means the first containing tag **by ancestry in the specified version sequence**, not author date or position in this log. Fast uses v0.1.15 through v0.1.20; Kit uses v0.10.0 through v0.12.0. Each base tag is preserved in its mirror but excluded from its CSV.

Every row contains the full commit SHA, original title, the associated PR number explicitly identified by a trailing `(#number)` or a `Merge pull request #number` title, changed file paths, numeric text lines added/deleted, crates, platform labels, primary category, optional secondary labels, a classification reason, normalized paths, patch overlap and a direct upstream commit link. List cells are JSON arrays; an empty array means no identified values. `overlap_patches` is the literal `none` when empty. Renames/copies display `old → new` and both paths participate in normalization, file unions and overlap. `git show --numstat -z -M` supplies line counts; binary changes would be listed separately in `binary_files` and excluded from numeric text-line sums. There are no binary changes or detected renames in either actual range.

Classification uses the title and changed implementation, with the commit body as supporting context where needed. A corrective change is **bug fix**; reducing runtime work or storage is **performance**; a new capability or public control is **feature**; structural/API migration without a new capability is **refactor**. **Other** covers docs, CI, dependency, release or test-only changes. An executable example fix is classified by its behavior; changes to examples embedded only in Markdown are documentation. Release/dependency titles containing functional API migrations are classified by those actual source changes. Secondary labels record distinct substantial work, not the mere presence of a regression test. `unclear` requires an explicit reason instead of an inferred intent. Categories describe the diff in these repositories, which may contain only part of an upstream Zed change.

Platform labels are **path signals**, not a portability/support claim or a reading of titles: `gpui_macos`, `gpui_apple`, a `macos` directory/file or `.metal` means `macos`; `gpui_windows`, `windows`, `winrt` or `.hlsl` means `windows`; `gpui_linux`, `linux`, `wayland` or `x11` means `linux`; `gpui_web`, `story-web`, `website`, `www`, `wasm` or `shaders_webgl.wgsl` means `web`. Everything else is shared/unscoped `all`, including generic wgpu, manifests and scripts. Both rename sides contribute, and a mixed commit can contain `all` plus named signals. Apple shared backend paths get the available `macos` signal; dedicated iOS paths have no requested label and fall back to unscoped `all`. Counts therefore do not infer a target merely from a Windows/Linux/iOS title. “Multi-platform” below expands `all` to all four requested platforms before counting; the narrower count of two or more explicit named signals is also shown.

## Pristine mirrors

Only `refs/heads/vendor/gpui-fast` and `refs/heads/vendor/gpui-kit` were pushed to `abouzoubaa/rustui2`. Upstream tags stay in local `refs/upstream-fast-tags/*` and `refs/upstream-kit-tags/*`; none were pushed. Both branches are independent orphan chains: seven and four commits respectively, one per listed version in ascending order. Each was created with `git commit-tree <tag>^{tree}`, with only its prior vendor commit as parent after the root. The exact two-line message records the library/version and full upstream commit/tree IDs. Trees, messages, parents and chain lengths were verified before pushing. Licenses and all other tree entries are unchanged. These mirror branches are immutable after this ticket.

| branch | version | upstream commit SHA | upstream tree SHA | vendor commit SHA | vendor tree SHA | match |
| --- | --- | --- | --- | --- | --- | --- |
| vendor/gpui-fast | v0.1.14 | a427a7d9a6072473ad092b1673cd5235f99284cc | 65013c93d404904acde53a1ca3d7f7a6a2030cc9 | 72c971d15674e2f05ccd64cff8a57c8db589e4ce | 65013c93d404904acde53a1ca3d7f7a6a2030cc9 | yes |
| vendor/gpui-fast | v0.1.15 | e1ed545b0ad01053b89ac600b09fb4136c42101b | 6a484f2594279f72877a21bc81fb6259913e3e08 | 3fd307b4cc4b246c9c8f05e672c68d92535f5cb0 | 6a484f2594279f72877a21bc81fb6259913e3e08 | yes |
| vendor/gpui-fast | v0.1.16 | 454c29e8f0e36a7794140d32a544d6d37a0693c1 | f988d65f1838fa4d286432cd8f2438f3cb7bf235 | 00b2d83189cee3efe27c4c8ee72b02d3ca56ed93 | f988d65f1838fa4d286432cd8f2438f3cb7bf235 | yes |
| vendor/gpui-fast | v0.1.17 | bf313b428e28f0bfd14aaa7bbd25c4372f4052de | a8a961840193dc8396af7a0a0c1675e674b8af71 | d7b8853285287f45be0d263064be67033a6a62d9 | a8a961840193dc8396af7a0a0c1675e674b8af71 | yes |
| vendor/gpui-fast | v0.1.18 | f6ce228fd3dbc03d3f521f448704d32f3956260a | 4c4ac20e2aa7f806a4a4e3010799671bfb45a4e5 | 078dcc98ef47042c1edb6983488166900f98814f | 4c4ac20e2aa7f806a4a4e3010799671bfb45a4e5 | yes |
| vendor/gpui-fast | v0.1.19 | fd15f82cd04839f1fd5e00111dd0cd9c9fe6468a | 313502a442cbb3f7d3dbf505af8ba44aec19b443 | 67738c5a1084c3c95e9324c83dbd6787038182a3 | 313502a442cbb3f7d3dbf505af8ba44aec19b443 | yes |
| vendor/gpui-fast | v0.1.20 | 9eae2548d314a508cc3c7c03edfe90d47c73ec12 | f9cedb93af1cd0369f59d1c8fce8cdb0027e55a7 | 431221c22512fd71dbfc8eabb46836229b4948a2 | f9cedb93af1cd0369f59d1c8fce8cdb0027e55a7 | yes |
| vendor/gpui-kit | v0.9.1 | 39ab849a93b5f15507b969164d49891db8d5b470 | 6f4a54f82cf5647719e0860d877f1230c2d98b0d | 29b12222c7525f7847135db135ee0a2b1713a1ed | 6f4a54f82cf5647719e0860d877f1230c2d98b0d | yes |
| vendor/gpui-kit | v0.10.0 | f697c3133d55c64fa8a5b67926147fb3dadd276d | aa74e43e151d20baaa6f95944d5d477b88b8c603 | 79dc54d2fd08655da0c34d3531b48dc5f93c1c8b | aa74e43e151d20baaa6f95944d5d477b88b8c603 | yes |
| vendor/gpui-kit | v0.11.0 | e97fe438129c5e4ccab504f2e6fafd9a4e396bba | 7a6fbe9bbfa3060677a7c5411c4f748c2ecc64da | 4c28c421983c6411805a7a47ad83c0b557f5f31c | 7a6fbe9bbfa3060677a7c5411c4f748c2ecc64da | yes |
| vendor/gpui-kit | v0.12.0 | 7fa360ad951364126c9d76b4842e2765b054c19f | 0c325512e3c20b29812dca94440be5ec22558410 | 7a3c4e263daab7f132e21227e3aa8319011fa261 | 0c325512e3c20b29812dca94440be5ec22558410 | yes |

## Commit counts and primary categories

| library | git non-merge count | CSV rows | bug fix | performance | feature | refactor | other | unclear |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| fast | 146 | 146 | 63 | 41 | 18 | 11 | 13 | 0 |
| kit | 265 | 265 | 113 | 16 | 94 | 7 | 35 | 0 |

## Per-release totals

Files are distinct repository paths in the release bucket (both rename sides); file changes count path entries summed over commits. Lines are gross per-commit changes, not the net endpoint diff.

| library | release | commits | bug fix | performance | feature | refactor | other | unclear | distinct files | file changes | lines + | lines - |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| fast | v0.1.15 | 8 | 4 | 2 | 1 | 0 | 1 | 0 | 33 | 36 | 3210 | 138 |
| fast | v0.1.16 | 35 | 18 | 7 | 7 | 3 | 0 | 0 | 77 | 106 | 3261 | 1808 |
| fast | v0.1.17 | 2 | 1 | 1 | 0 | 0 | 0 | 0 | 6 | 6 | 255 | 27 |
| fast | v0.1.18 | 55 | 22 | 18 | 8 | 4 | 3 | 0 | 151 | 270 | 18635 | 4203 |
| fast | v0.1.19 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 2 | 5 | 2 |
| fast | v0.1.20 | 45 | 18 | 13 | 2 | 4 | 8 | 0 | 88 | 126 | 7064 | 1379 |
| fast | TOTAL | 146 | 63 | 41 | 18 | 11 | 13 | 0 | 229 | 546 | 32430 | 7557 |
| kit | v0.10.0 | 93 | 47 | 2 | 33 | 3 | 8 | 0 | 364 | 523 | 11144 | 1580 |
| kit | v0.11.0 | 67 | 29 | 6 | 18 | 3 | 11 | 0 | 242 | 359 | 13220 | 3248 |
| kit | v0.12.0 | 105 | 37 | 8 | 43 | 1 | 16 | 0 | 278 | 476 | 20372 | 2839 |
| kit | TOTAL | 265 | 113 | 16 | 94 | 7 | 35 | 0 | 575 | 1358 | 44736 | 7667 |

## Secondary labels and platform counts

| library | bug fix | performance | feature | refactor | other | unclear | multi-platform (all expanded) | 2+ explicit named signals |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| fast | 5 | 5 | 3 | 10 | 1 | 0 | 120 | 14 |
| kit | 8 | 2 | 5 | 5 | 4 | 0 | 252 | 3 |

| library | release | bug fix | performance | feature | refactor | other | unclear | multi-platform (all expanded) | 2+ explicit named signals |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| fast | v0.1.15 | 0 | 1 | 0 | 1 | 0 | 0 | 5 | 0 |
| fast | v0.1.16 | 3 | 0 | 2 | 4 | 0 | 0 | 25 | 1 |
| fast | v0.1.17 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 |
| fast | v0.1.18 | 1 | 3 | 0 | 1 | 0 | 0 | 48 | 12 |
| fast | v0.1.19 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 |
| fast | v0.1.20 | 1 | 1 | 1 | 4 | 1 | 0 | 39 | 1 |
| kit | v0.10.0 | 3 | 1 | 2 | 1 | 2 | 0 | 90 | 0 |
| kit | v0.11.0 | 2 | 0 | 1 | 0 | 1 | 0 | 63 | 0 |
| kit | v0.12.0 | 3 | 1 | 2 | 4 | 1 | 0 | 99 | 3 |

## Top 10 commits overall by lines changed

| library | release | commit | title | lines + | lines - | total |
| --- | --- | --- | --- | --- | --- | --- |
| fast | v0.1.18 | [44e6b098cb9c48059d216fbbb44fe6428f63d927](https://github.com/longbridge/gpui-fast/commit/44e6b098cb9c48059d216fbbb44fe6428f63d927) | gpui: Improve path rendering (#66809) | 2449 | 2041 | 4490 |
| fast | v0.1.18 | [aa7d72ad535968e2206882352d5ed1ebe32daa8a](https://github.com/longbridge/gpui-fast/commit/aa7d72ad535968e2206882352d5ed1ebe32daa8a) | gpui: Composite native views into the scene on macOS (#67311) | 3648 | 47 | 3695 |
| kit | v0.11.0 | [514f243d29b51ec79560e2bb308dea1ece986eea](https://github.com/longbridge/gpui-kit/commit/514f243d29b51ec79560e2bb308dea1ece986eea) | editor: Speed up soft wrap for large and non-ASCII documents (#3974) | 2541 | 197 | 2738 |
| fast | v0.1.20 | [8ce7bf185af01ae1719a8ff9df50a0538a14f4c6](https://github.com/longbridge/gpui-fast/commit/8ce7bf185af01ae1719a8ff9df50a0538a14f4c6) | gpui: Keep measured layouts while their inputs are unchanged (#67223) | 2254 | 249 | 2503 |
| fast | v0.1.18 | [3268abe5a98619a9bd2c6ce823d195cf4a43bf51](https://github.com/longbridge/gpui-fast/commit/3268abe5a98619a9bd2c6ce823d195cf4a43bf51) | windows: partial redraw on software adapters (scrolled frames made from the last one) (#150) | 2137 | 6 | 2143 |
| kit | v0.10.0 | [6808964c3a5e0ef970e47b696e8a800575cb21a7](https://github.com/longbridge/gpui-kit/commit/6808964c3a5e0ef970e47b696e8a800575cb21a7) | base: Add global right-to-left layout direction (#3886) | 1763 | 354 | 2117 |
| kit | v0.11.0 | [d758da0fc195fe9d70e372a9fb44052de3329dcb](https://github.com/longbridge/gpui-kit/commit/d758da0fc195fe9d70e372a9fb44052de3329dcb) | editor: Add GutterStyle for line-number gap, color and font (#3737) | 1449 | 106 | 1555 |
| kit | v0.12.0 | [832cfdc0baef92855191dfdbbbcacd75f59d3df0](https://github.com/longbridge/gpui-kit/commit/832cfdc0baef92855191dfdbbbcacd75f59d3df0) | editor: Add spacer rows to the display map (#4118) | 1396 | 136 | 1532 |
| kit | v0.12.0 | [73e6431081a1ff8b810013b63d39a6d9d76259e6](https://github.com/longbridge/gpui-kit/commit/73e6431081a1ff8b810013b63d39a6d9d76259e6) | editor: Let the gutter sit on the right of the text (#4099) | 1396 | 133 | 1529 |
| fast | v0.1.18 | [b533574510496ab3619204b57f8b8e0487238d9b](https://github.com/longbridge/gpui-fast/commit/b533574510496ab3619204b57f8b8e0487238d9b) | fast: support CPU dynamic texture uploads on wgpu (#164) | 1410 | 14 | 1424 |

## Top 10 fast commits by lines changed

| release | commit | title | lines + | lines - | total |
| --- | --- | --- | --- | --- | --- |
| v0.1.18 | [44e6b098cb9c48059d216fbbb44fe6428f63d927](https://github.com/longbridge/gpui-fast/commit/44e6b098cb9c48059d216fbbb44fe6428f63d927) | gpui: Improve path rendering (#66809) | 2449 | 2041 | 4490 |
| v0.1.18 | [aa7d72ad535968e2206882352d5ed1ebe32daa8a](https://github.com/longbridge/gpui-fast/commit/aa7d72ad535968e2206882352d5ed1ebe32daa8a) | gpui: Composite native views into the scene on macOS (#67311) | 3648 | 47 | 3695 |
| v0.1.20 | [8ce7bf185af01ae1719a8ff9df50a0538a14f4c6](https://github.com/longbridge/gpui-fast/commit/8ce7bf185af01ae1719a8ff9df50a0538a14f4c6) | gpui: Keep measured layouts while their inputs are unchanged (#67223) | 2254 | 249 | 2503 |
| v0.1.18 | [3268abe5a98619a9bd2c6ce823d195cf4a43bf51](https://github.com/longbridge/gpui-fast/commit/3268abe5a98619a9bd2c6ce823d195cf4a43bf51) | windows: partial redraw on software adapters (scrolled frames made from the last one) (#150) | 2137 | 6 | 2143 |
| v0.1.18 | [b533574510496ab3619204b57f8b8e0487238d9b](https://github.com/longbridge/gpui-fast/commit/b533574510496ab3619204b57f8b8e0487238d9b) | fast: support CPU dynamic texture uploads on wgpu (#164) | 1410 | 14 | 1424 |
| v0.1.18 | [fd6e47571d7aec2ba2362e6825f5f2ffd1bae878](https://github.com/longbridge/gpui-fast/commit/fd6e47571d7aec2ba2362e6825f5f2ffd1bae878) | windows: skip primitives that later opaque rectangles and images hide (overdraw culling) (#149) | 1264 | 6 | 1270 |
| v0.1.16 | [f016d387c27a021f826f179113ba27aab7b15fc3](https://github.com/longbridge/gpui-fast/commit/f016d387c27a021f826f179113ba27aab7b15fc3) | gpui_windows: Composite COLR layers on the CPU (#66588) | 300 | 843 | 1143 |
| v0.1.15 | [820088284e140b1083c9688d998b9593fa542785](https://github.com/longbridge/gpui-fast/commit/820088284e140b1083c9688d998b9593fa542785) | fast: measure a measure_all list over later frames after a width change (#129) | 1096 | 8 | 1104 |
| v0.1.18 | [78862dade508654dd85ec8048d0b52b0a965b8f6](https://github.com/longbridge/gpui-fast/commit/78862dade508654dd85ec8048d0b52b0a965b8f6) | gpui: Reduce redundant work in pixel shaders (#66807) | 467 | 556 | 1023 |
| v0.1.18 | [b0cc2e5fd205480d2df422543dd77a87fc0fc497](https://github.com/longbridge/gpui-fast/commit/b0cc2e5fd205480d2df422543dd77a87fc0fc497) | gpui: Reduce overdraw using the depth buffer (#66811) | 899 | 123 | 1022 |

## Top 10 kit commits by lines changed

| release | commit | title | lines + | lines - | total |
| --- | --- | --- | --- | --- | --- |
| v0.11.0 | [514f243d29b51ec79560e2bb308dea1ece986eea](https://github.com/longbridge/gpui-kit/commit/514f243d29b51ec79560e2bb308dea1ece986eea) | editor: Speed up soft wrap for large and non-ASCII documents (#3974) | 2541 | 197 | 2738 |
| v0.10.0 | [6808964c3a5e0ef970e47b696e8a800575cb21a7](https://github.com/longbridge/gpui-kit/commit/6808964c3a5e0ef970e47b696e8a800575cb21a7) | base: Add global right-to-left layout direction (#3886) | 1763 | 354 | 2117 |
| v0.11.0 | [d758da0fc195fe9d70e372a9fb44052de3329dcb](https://github.com/longbridge/gpui-kit/commit/d758da0fc195fe9d70e372a9fb44052de3329dcb) | editor: Add GutterStyle for line-number gap, color and font (#3737) | 1449 | 106 | 1555 |
| v0.12.0 | [832cfdc0baef92855191dfdbbbcacd75f59d3df0](https://github.com/longbridge/gpui-kit/commit/832cfdc0baef92855191dfdbbbcacd75f59d3df0) | editor: Add spacer rows to the display map (#4118) | 1396 | 136 | 1532 |
| v0.12.0 | [73e6431081a1ff8b810013b63d39a6d9d76259e6](https://github.com/longbridge/gpui-kit/commit/73e6431081a1ff8b810013b63d39a6d9d76259e6) | editor: Let the gutter sit on the right of the text (#4099) | 1396 | 133 | 1529 |
| v0.11.0 | [f1d90722e95ffd0bbf504f77166083b4e0af8fd4](https://github.com/longbridge/gpui-kit/commit/f1d90722e95ffd0bbf504f77166083b4e0af8fd4) | input: Offer a List under the field, like <input list> (#3785) | 1286 | 6 | 1292 |
| v0.11.0 | [e97fe438129c5e4ccab504f2e6fafd9a4e396bba](https://github.com/longbridge/gpui-kit/commit/e97fe438129c5e4ccab504f2e6fafd9a4e396bba) | chore: Bump v0.11.0 (#4092) | 346 | 851 | 1197 |
| v0.11.0 | [cce326189c8ba34820ee3b6664c258166b3f4ca9](https://github.com/longbridge/gpui-kit/commit/cce326189c8ba34820ee3b6664c258166b3f4ca9) | text: Wrap each line of an inline flow without rescanning the rest of its paragraph (#4058) | 737 | 197 | 934 |
| v0.12.0 | [146eaf025d8bb4f0f20119b4d64c4917940bd9ad](https://github.com/longbridge/gpui-kit/commit/146eaf025d8bb4f0f20119b4d64c4917940bd9ad) | editor: Add row backgrounds with line decorations (#4091) | 909 | 15 | 924 |
| v0.11.0 | [69dab1accf3570bf3c0974bc32241bb031cc0b1b](https://github.com/longbridge/gpui-kit/commit/69dab1accf3570bf3c0974bc32241bb031cc0b1b) | calendar: Replace chrono with jiff (#4015) | 365 | 550 | 915 |

## Path normalization and patch overlap

For an upstream file, walk its directory and each ancestor to the nearest `Cargo.toml` with a literal `[package].name`; a workspace-only manifest is skipped. Emit `<package-name>/<path-relative-to-that-manifest-directory>`. Use the commit tree for new/modified paths, its parent for deleted/old rename paths, and both trees for renames. Files outside a package are retained in `files_touched` and `unmapped_upstream_paths`; they cannot contribute crate-path overlap. This includes root workspace metadata, scripts and website guides. No files or commits are omitted because of this.

For every `.patch` under `patches/approved/` at the RustUI baseline, read the actual `diff --git`, `---` and `+++` path headers (not hunk contents), decode quoted Git paths, remove one leading `a/` or `b/`, and ignore `/dev/null` solely as the absent-side sentinel. Find the deepest `vendor/<crate-folder>` or `crates/<crate-folder>` segment with a package manifest at its **full original repository prefix**. Read that folder's `Cargo.toml` on main, strip everything up to and including the crate folder, and emit `<[package].name>/<remaining-path>`. Thus archive prefixes are retained for manifest lookup and removed from the normalized key along with the crate folder.

The approved retirement patch records eight **100% identical Cargo.toml renames** from missing active folders into `archive/pre-fast/`. For an old header whose manifest no longer exists on main, use only its explicitly paired, unchanged manifest rename in that same patch, and read the destination manifest on main. Native Git also confirms that all eight current archived manifest blobs equal their originals immediately before rename commit `9ab2e5b85504f07bc52528a699d67b31247b3245` (`git diff-tree -r --name-status -M` reports R100; `git rev-parse <rename>^:<old-manifest> <baseline>:<archived-manifest>` returns identical blob IDs). This resolves the old side using recorded file identity; it does not infer a crate name from the folder spelling. An absent manifest without such evidence would be listed as unmapped. A patch/raw-header-path pair is counted once even if repeated by several headers; old and new paths are both retained. `archive-unused-mirrors-v1.patch` is included because the ticket requests every approved patch, even though its content is archival rather than a behavioral patch.

Compare normalized paths by exact equality, taking both sides of every upstream rename. Each overlapping patch is listed once per commit, however many paths match. No package-name aliases, underscore/hyphen rewrites or family-prefix rewrites are applied. In particular Fast's source packages (`gpui`, `gpui_apple`, etc.) differ from published vendor names (`gpui-fast`, `gpui-fast-apple`, etc.), and some owned archived packages differ again. The resulting **zero Fast overlaps means no literal manifest-name/path matches**, not that there are no related RustUI patches or semantic conflicts. Alias/family mapping and porting decisions are outside this ticket.

| library | commits overlapping any patch | commit/patch pairs | distinct overlapping patches |
| --- | --- | --- | --- |
| fast | 0 | 0 | 0 |
| kit | 125 | 1302 | 113 |

Overlap total: **125 commits**; approved patch files examined: **187**.

| top patch files by overlapping commits | overlapping commits |
| --- | --- |
| patches/approved/v060-kit/release-kit-workspace-format.patch | 65 |
| patches/approved/v060-kit/gpui-kit-first-frame-editor-reuse-v1-kit09.patch | 53 |
| patches/approved/v060-kit/release-kit-observer-separation.patch | 53 |
| patches/approved/v060-kit/gpui-kit-prepaint-visible-reuse-v1-fast.patch | 48 |
| patches/approved/fast/gpui-base-input-validation-description-v1-kit09.patch | 47 |
| patches/approved/kit09/gpui-base-input-validation-description-v1-kit09.patch | 47 |
| patches/approved/v060-kit/gpui-fast-prebuild-visible-colours-v1-fast.patch | 47 |
| patches/approved/v060-kit/gpui-kit-async-colours-v1-kit09.patch | 47 |
| patches/approved/v060-kit/gpui-fast-g-r2e-scoped-editor-damage-v1-fast.patch | 46 |
| patches/approved/v060-kit/gpui-fast-native-owner-proof-v1-fast.patch | 46 |

## Unmapped patch paths

Mapped patch/raw-header-path pairs: **1900**; unmapped pairs: **0**. Absent-side `/dev/null` sentinels occur in 33 patch files and are not file paths.

| patch file | raw path | reason |
| --- | --- | --- |
| none | none | All actual patch paths resolved using a current or explicitly renamed unchanged package manifest. |

## Self-check

All 187 approved patches also passed native `git apply --numstat -z` parsing. All 411 rows passed independent title, file-list and line-count checks using `git show` and `git diff-tree`; 1,121 ancestor checks confirmed the release buckets. Each CSV SHA sequence was checked against the native non-merge range sequence, and row count against `git rev-list --no-merges --count <base>^{commit}..<top>^{commit}`. The totals above are Fast **146 git / 146 CSV**, Kit **265 git / 265 CSV**. Every release assignment passed an ancestor check against its containing tag and failed against every earlier candidate tag. Normalized rename handling includes both sides; Git detected **0 renames** in these ranges. All eleven vendor trees match their peeled upstream tag trees. Classification labels and overlap sets are checked for uniqueness and valid values. No RustUI dependency, source or workflow is changed by this inventory.
