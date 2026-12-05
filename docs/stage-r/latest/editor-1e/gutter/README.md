# Native gutter digit and pair probes

On macOS, run `python3 docs/stage-r/latest/editor-1e/gutter/verify-gutter.py` from the ticket checkout. The first guard runs in RustUI's native rendering parity suite. For each input, the guard compares the direct native probe with generic CoreText, including every glyph ID, UTF-8 index, position, color-glyph flag, resolved font, ascent, descent and width. For cached labels it independently reconstructs the predecessor’s f32 advances from native glyph and pair measurements. The cases cover two sizes, monospaced and proportional digits, italic styling and a symbol font that requires digit fallback. The second guard makes 30 native calls for five digit or pair strings, two sizes (13, 16 and 13 pt in sequence) and two distinct faces. It counts evaluations of the input face's immutable italic property.

The script stages the excluded Apple crate as a temporary workspace member for its private unit test. It restores the upstream test assets from the verified GPUI Fast 0.1.20 vendor commit, checks the relative Linux fixture against its vendored checksum and uses the checkout's lockfile offline. The scratch manifest omits the unused benchmark-only feature. It enables the Core Video feature required by unrelated existing native unit tests in the same test binary.

## Scope of the comparison

`NumberShaping::put_together` passes the two glyphs it already holds into `kerning`. Each cold pair still requires its own CoreText line. Native one- and two-digit probes reuse the input face's italic property in the existing face-metrics table. Each configured face has an append-only font ID, including the separately allocated synthetic-italic variant. Font-size-dependent geometry, full-line native validation and resolution of actual output fallback faces continue through the original paths.

The diagnostic brackets the call to `shape_line_number` during the foreground dispatch-to-first-paint window. It records disjoint thread CPU timers, Rust allocator calls and bytes, native copy counts, and each digit and pair table hit and miss. The cold-label CSVs identify the real labels and the native lookup work for each measured edit. Raw edit totals include every rendered gutter label. All arms use the same probes, the two named Lab benchmark cases and the preparation count of 12. The summaries use the median of the 11 repetitions after the first prepared edit. Qualified whole-edit comparisons use separate uninstrumented release binaries.


## Measured first-paint gutter cost

The source-only commit is `d857ac633393c88b45bfdf3ff10bb6f16e6f9492`; the gutter change is `69adc672b37c6dc92c085c86ee72dffe90e52a8a`. Each edit prepared 74 labels over two prepaints. The measured labels needed a native line for each cold pair on both revisions. The edit fixtures had already populated the initial full-line validation samples. The periodic validation remains in the shipping path.

| Edit | Gutter CPU µs, before → after | Digit table hits | Cold pairs | Italic property reads | Native glyphs copied |
| --- | ---: | ---: | ---: | ---: | ---: |
| Middle Enter | 142.21 → 134.46 | 18 → 12 | 3 → 3 | 3 → 0 | 6 → 6 |
| Block close | 132.42 → 122.96 | 12 → 8 | 2 → 2 | 2 → 0 | 4 → 4 |
| String close | 132.71 → 127.75 | 12 → 8 | 2 → 2 | 2 → 0 | 4 → 4 |

The private native unit guard counted 30 input-style property reads on the predecessor and 2 on the candidate, one per face. The original and optimized gutter paths both accumulate f32 pair advances. A direct full-line CoreText oracle exposed an existing rounding difference on the predecessor: Hoefler Text, 13 pt, `5005`, width 26.182001 vs 26.182 px. The shipping test uses exact equality for both the native probe and the original pair assembly. It also requires an actual fallback glyph from the symbol-font fixture.

[Before samples](before-totals.csv) · [After samples](after-totals.csv) · [Before cold labels](before-cold.csv) · [After cold labels](after-cold.csv) · [Before counters and binary hash](before-summary.json) · [After counters and binary hash](after-summary.json)

To reproduce the gutter traces, run the shared source observer with `--gutter after` for the predecessor and `--gutter gutter` for the candidate. Give each arm a new output directory. The two trace files contain the individual native label scopes and allocation counters.

```sh
python3 docs/stage-r/latest/editor-1e/source/diagnostic/reproduce.py --gutter after /tmp/rustui-gutter-before
python3 docs/stage-r/latest/editor-1e/source/diagnostic/reproduce.py --gutter gutter /tmp/rustui-gutter-after
```

On the same host, all 56 full layout records matched the original implementation byte for byte, including Hoefler Text at 13 pt and all fallback cases. Both revisions passed the native oracle independently. [Per-case layout fingerprints](native-layouts.json)
