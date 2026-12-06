# R-TOOLS-6 native CI equivalence

**Keep the historical job in place.** Fast's shipped plain line fails the historical mixed-direction caret and pointer contract. The owned-library build can preserve the product lock entries while adding test instrumentation, but the instrumentation changes host feature resolution. Both conditions must be resolved before a split can establish parity.

The live base is `0a9171afce6d7c688524424077628d20e563a219`. The tagged selectors and fixtures come from `v0.6.0` at `b9a7a5040188eb7ff44677c3e7476fdb8022e594`. Both use rustc 1.100.1 (`20ddd0171`) and Cargo 1.100.1 (`3acc79c0c`). The complete case mapping and the historical invocation flags are in the [R-TOOLS-5 crosswalk](R-TOOLS-5-CI-COVERAGE.md).

## Case results

| Scope | Outcome |
| --- | --- |
| Tagged compiled cases | 3 core and 34 cumulative-family executions cover 34 distinct cases. The same grid fixture runs under two labels and the core and family share two cases. The tagged mixed-direction ID also passed individually. |
| 34 live counterparts | 28 match on the shipped graph, including all ten macOS popup cases. Two private Kit popup assertions pass on the instrumented graph. Three pass their migrated contracts. The plain mixed-direction case fails. |
| Private owned-library execution | 2/2 Fast, 5/5 Kit and 10/10 Fast macOS passed. The Kit count includes three supplementary syntax/diff cases outside the historical denominator. The independent graph check exited 1. |
| Python controls | All six G5 cases and all 39 fixture controls passed on both checkouts. |
| Existing native gates | `scripts/check.sh` passed 1,918 libtests plus nine work-budget scenes and nine expected rejections, 1,936 total with seven ignored libtests. Release source passed, including 823 Python tests. The public API gate passed and its companion report matched the R-TOOLS-5 report byte for byte. |

The draft receipt and host handoff identify the exact head. Raw Cargo selections, feature trees, test logs and exit codes are under `target/r-tools-6/`.

## Plain mixed-direction text

The historical `text_system::line_layout::tests::bidi_single_line_pointer_hits_follow_visual_clusters` exercises three two-byte RTL clusters at x = 0, 10 and 20 followed by one LTR byte at x = 30. The new integration target supplies the same visual offsets and logical byte starts through Fast's `ShapedRun` and calls the three plain `LineLayout` methods. It evaluates every assertion before reporting the difference. [Executable regression](../../../crates/rustui/tests/gpui_plain_bidi.rs)

| Probe | v0.6.0 expectation | Shipped Fast |
| --- | --- | --- |
| Closest byte at x = 1, 9, 11, 19, 21, 29, 31, 39 | 6, 4, 4, 2, 2, 0, 6, 7 | 4, 2, 2, 0, 0, 6, 7, 7 |
| Caret x at bytes 0, 2, 4 | 30, 20, 10 | 0, 0, 0 |
| Direct byte at x = 25 | 0 | 0 |

A second, independent test shaped `AאבגZ` with the shipped Apple text system. CoreText produced the visual byte order `[0, 5, 3, 1, 7]`. The caret for byte 3 landed at 12.84502 px where the shaped right edge was 32.130203 px. At a point inside the same glyph, the closest hit returned byte 1 and the direct hit returned byte 3. The test derives its expected coordinate from the shaped run.

Fast's reversed-edge path requires the visual byte sequence to end at zero and descend monotonically. The trailing LTR glyph in this fixture ends that sequence at byte 6. The fallback chooses the first glyph whose byte index is at least the caret index, yielding x = 0 for all three carets. Keep the red test executable and the tagged, wrapped-row and pure RTL controls in place. A product ticket must address the plain-line behavior. [Fast line geometry](../../../crates/rustui-gpui-fast/src/text_system/line_layout.rs)

## Migrated assertions

| Tagged case | Current case | Expected results |
| --- | --- | --- |
| `time::calendar::tests::calendar_month_names_include_french_and_arabic_translations` | `calendar_date_picker::calendar_catalog_has_french_and_arabic_months_and_weekdays` | The tagged month-label helper returns `janvier` and `يناير` after switching locale. The live Kit catalog returns the same January labels and checks all 12 months and seven weekdays in each locale. |
| `calendar_multi_month_count_stays_within_date_limits` | `calendar_date_picker::calendar_multi_month_count_stays_within_date_limits` | At the maximum date, requesting two months shows one. An oversized offset from the minimum stops at December of the maximum year. The tag uses chrono bounds and live Kit uses jiff civil bounds. The public chrono boundary has separate keyboard tests for one day inward at each extreme. |
| `slider_set_value_uses_zero_origin_steps_and_preserves_range_start` | `slider_accessibility::slider_set_value_uses_minimum_origin_steps_and_preserves_range_start` | SetValue(8.8), range −10…10 and step 6 retain the start −10 on both sides. The tagged end is 6. The minimum-relative end is 8 under L-0046. |

## Owned test inputs and resolution

Run the fixture from the repository root with a new evidence directory. It uses the native lock and compiler wrapper. Supply Kit's published, checksum-verified `indoc-2.0.7.crate` and fetch the pinned Fast and Kit Git objects before an offline run. The five Kit input files come from `7fa360ad951364126c9d76b4842e2765b054c19f`. The existing Fast preparation function supplies the upstream EXIF image, fonts, `util_macros` and `perf` sources from tree `f9cedb93af1cd0369f59d1c8fce8cdb0027e55a7`. [Owned test command and case IDs](../../../scripts/test_ci_owned_equivalence.py)

```sh
python3 scripts/rustui_native.py -- python3 scripts/test_ci_owned_equivalence.py \
  target/r-tools-6/repetition /absolute/path/to/indoc-2.0.7.crate
```

Keep the owned packages outside workspace membership. Promoting Kit brings inactive grammars into resolution. Cargo rejects testing an excluded package with dev-dependency declarations. In the disposable copy, RustUI's selected test configuration supplies Kit's duplicate Fast dev edge and the inspector receives its original indoc macro. The fixture also restores Fast's authentic perf attribute implementation. The product manifests and package sources retain their shipped contents.

All 854 shipped lock entries retain their sources, versions, checksums and original dependency edges. There are two additional edges from the owned packages to their compile-time helpers and three additional package identities. The fixture checks these changes before compiling. Product and fixture both lock `cc 1.8.0` and `windows-capture 1.5.0`. Only cc is in the native selection. The unpruned native tree adds a host instance of `gpui-pre-collections 0.3.15` through `util_macros → perf`. Cargo unifies features in this host graph. After hiding the two helper edges from the display and normalizing the checkout path, the remaining native trees still differ.

| Shared host dependency | Shipped feature variant | Instrumented feature variant |
| --- | --- | --- |
| `indexmap 2.14.2` | `default,std` | `default,serde,std` |
| `log 0.4.34` | empty | `alloc,serde,serde_core,std` |

The command checks the projected tree verbatim and rejects this difference after running the exact test IDs. Its output includes `feature-difference.json` and `shipped-edges.diff`. The product workspace also ran all ten macOS popup cases directly without the helper edges. The two private Kit menu cases remain open for exact shipped-graph qualification.

## Dependency ownership follow-up

The RustUI Darwin normal/build/dev selection reaches `cosmic-text 0.19.0` at `vendor/cosmic-text-0.19.0` through its dev dependency and the Cargo path override. Checking active vendor files against their catalogs identified one changed source, `src/shape.rs`. Its actual SHA-256 is `6d183b0243467f7033d32ae61d7bba44c34da9fa4b3cecf514962e5207dc681b`, the approved postimage. The registry archive is `be17b688510d934ce13f48a2beba700e11583e281e0fda99c22bb256a14eda73`. The native tree contains `block2 0.6.2`. The separate `block 0.1.6` entry belongs to the wider lock. [Approved cosmic-text manifest](../../../patches/approved/cosmic-text-initial-bidi-span-v1.json)

Proposed ticket **R-OWN-COSMIC-TEXT** would import the verified 0.19.0 source at `crates/rustui-cosmic-text` under its original Cargo package name, retain the approved bidi postimage, point the RustUI dev dependency and applicable Cargo overrides to it, and update the native identity verifier and notices to the new path. Verify the Darwin graph, the native bidi controls, external consumer provenance and historical replay. Keep the historical patch inventory intact.

## Proposed CI change for owner review

1. Retain the current required source job, triggers, cache boundaries and provenance checks. Keep the exact tagged core and cumulative family flags, all six G5 selectors and the 39 historical fixture controls.
2. A future live gate must run the plain mixed-direction target, check both migration contracts, and execute the named private cases with a nonzero exact-ID check. Qualify the complete native build graph. Isolating the test-only procedural macro build is a candidate for a separate trial.
3. Once both blockers close, trial the historical steps 13–26 in a separate hosted macOS job on the same PR head. Give it an independent tag/LFS checkout and cache. Compare case IDs, raw outcomes, checksums and elapsed critical path while the current job still owns every check. Require both jobs before transferring responsibility. Workflow and protection changes require owner approval.
4. Preserve all 14 P3b ceilings, live presented text-plus-caret latency, and GPU/energy parity. These remain independently mandatory. The owner deferred Blaze standalone/hybrid, Cranelift and Headstart. Ultrafast was unavailable for the proposed comparison.

The potential reduction on the product source job is **628–702 seconds** before replacement work. The historical blocks occupied 628 of 2,441 seconds on PR #19 and 702 of 2,174 seconds on PR #18. Verified savings from a CI split are **zero**. Only a same-head trial can establish net critical-path savings and billed runner time. [PR #19 source job](https://github.com/abouzoubaa/rustui2/actions/runs/47587225186/job/145884980905) · [PR #18 source job](https://github.com/abouzoubaa/rustui2/actions/runs/47583987302/job/145874649011)
