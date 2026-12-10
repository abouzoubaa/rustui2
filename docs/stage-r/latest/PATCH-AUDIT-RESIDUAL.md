# PATCH-AUDIT residual

PATCH-AUDIT-D5 remains **FAIL** on foundation `974951e85c17d2e282b3067ede3a10eb3be70f40`. Adil approved carrying the frozen residual into PATCH-CLOSURE. The approval preserves the audit result and every accepted gate. All 61 outstanding patch paths remain open for retention and integration unless verified already present or superseded. Specific owner approval is required for retirement.

| Residual | Frozen D5 result |
| --- | ---: |
| Unfinished files | 54,849, including 54,817 pending and 32 partial |
| Files with adjudicated candidates within that queue | 876 |
| Manifest, build and CI input queue within that residual | 1,290 |
| Prior rows pending in the provisional reconciliation | 201 |
| Ambiguous prior rows in the provisional reconciliation | 35 |
| Independently verified operations with unresolved full runtime targets | 5 |

The 1,290 input count covers 1,112 Cargo manifests, 176 build-script files, and the root Cargo configuration and CI workflow. The D5 provisional inventory has 1,575 operations. There is no final caller inventory. The local frozen evidence is in `target/patch-audit/974951e8/check-d-r5/`. All 102 entries in `manifest.sha256` verified. The manifest SHA-256 is `ee41269bcba38597ed7d9f5b3007a8a0f9927a6c6483f3a28f09afcaf0809e97`. The 61-path backlog is `patch-closure-backlog.csv` in that evidence directory.

## Foundation build and release reachability

PATCH-CLOSURE-1 used the pinned Cargo toolchain with `cargo metadata --locked --offline` and native platform filters for the workspace and standalone consumer, including the diagnostics and Linux X11 feature selections used by native checks. The review traced the [active CI workflow](../../../.github/workflows/ci.yml) and the [release entry point](../../../scripts/verify-release.sh). It read the selected files in full, parsed Cargo input TOML, and inspected command and write anchors. This is a bounded build and release review.

The reachable set contains 894 foundation files. It includes 728 manifests, 93 Cargo custom-build targets, 23 directly included build helpers, 46 CI and release workflow/script inputs, and four lock, configuration and toolchain inputs. The local receipt is `target/patch-closure-1/reachable-set.csv`, SHA-256 `caa9b4d882b8096aaf8ea3d6f7977867325d4fc5f0d29fae55a7a0b4b54587c6`. The cited exclusion receipt is `target/patch-closure-1/reach-reviewed/out-of-build-residual.csv`. Its 384 manifests and 84 build files remain within the D5 residual.

## Replay controls

Fast patch application and owned-source refresh require an explicit `--root` for writes. The Kit replay CLI requires `--fixture-root` for apply or reverse. These paths validate a temporary fixture and refuse checkout and aliased targets. The release-archive helper requires an explicit empty or absent fixture destination. It extracts in a private sibling and publishes the staged tree only after Git succeeds. Its recorded patch overlap is 60 explicit release pathspecs and 25 conditional directory members. The historical check on the pinned release checkout retains its existing invocation and purpose.

The bounded review also recorded two conditional source-write risks for separate disposition. The [native bundle replacement](../../../apps/rustui-playground/package-app.sh#L184) can move an environment-selected directory and [remove its backup](../../../apps/rustui-playground/package-app.sh#L92). The [Linux XCB generator](../../../vendor/xcb-1.7.1/build/main.rs#L67) can export generated Rust to the directory selected by `RXCB_EXPORT`. The native release archive helper [uses read-only check mode](../../../scripts/verify-release.sh#L29). Its [manual apply or reverse path](../../../scripts/archive_unused_gpui_sources.py#L56) remains separately recorded. The [Windows CI materializer](../../../scripts/materialize_windows_ci_checkout.py#L31) initializes the fresh exact-revision checkout.
