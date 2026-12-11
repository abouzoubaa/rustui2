# R-FIX-1e mixed-direction consumer audit

PR #23 remains open. The incoming revision is `fe62c22ba12d4223b81200ccabe178043000f80a`. The owner authorized wrapped-row and cluster-offset consumers. The frozen pixel reference and release requirements remain mandatory.

## Extraction and row placement

The two incoming regression tests selected the public extraction method. The Cosmic fixture returned `"AאבגZ AאבגZ\n"` for two rows and a terminal hard break. The descending visual fixture generated wrap glyph bytes `[24,18,12,6,0]` and panicked slicing `24..18`. The candidate uses backend row byte ranges. For legacy visual wraps it visits UTF-8 source order with each cluster’s painted row. Native reordered paragraphs without a backend wrap now choose breaks in logical cluster order and shape each row with the intersecting font runs. The row carries the original paragraph byte offsets. Ordinary line and wrapped-layout cache keys stay in service.

## Preedit decision

The fixture types `"🙂 ffi 158\tאבג office 712 "` 28 times, then a hard newline. It marks either `سلام` or `にほん` on the next line. The fixed-clock Metal captures used Hoefler Text, a 6.5-point tab interval, a 1200 by 800 point viewport, scale 2 and the same test theme. The source rows differ between revisions because the measured tab widths affect wrapping. The JSON strings preserve literal tabs as escapes and include every trailing space. The CSV lists each native glyph, its UTF-8 cluster range and its origin before and after tab expansion. The next painted x is an observation of adjacency, including overlaps in the old output. [Exact source and tab offsets](rows.json) · [Cluster geometry](row-geometry.csv)

| Revision | Row 3 bytes | Row 4 bytes | Row 3 tab byte offsets | Row 4 tab byte offsets |
|---|---:|---:|---|---|
| v0.6.0 and foundation | 239 | 124 | 3, 34, 65, 96, 127, 158, 189, 220 | 12, 43, 74, 105 |
| Incoming and candidate | 248 | 115 | 3, 34, 65, 96, 127, 158, 189, 220 | 3, 34, 65, 96 |

CoreText shaped each “office” into four glyphs for `o`, `ffi`, `c` and `e`. Incoming row 3 placed byte 197 (`o`) at 104.47665 pt and byte 198 (`ffi`) at 111.44465 pt before expansion. The zero-advance tab shared the origin of `o`. Merging clusters in byte order broke the tie at that x and visited the advancing letter first. The tab moved the ligature to 117.468 pt and left the letter behind. Incoming row 4 had the same defect at bytes 73–74. The native regression failed on that gap.

The candidate visits the zero-advance cluster first at a shared origin. Row 3 now places those glyphs at 110.500 and 117.468 pt. Row 4 places them at 71.500 and 78.468 pt. All 28 occurrences retain all four native glyph offsets within 0.001 pt. Each of the 28 candidate tabs ends at the next configured stop. Both historical references kept “office” together but missed eight tab stops on row 3. The incoming revision split five words on row 3 and one on row 4. These comparisons use the native origins and tab interval as the geometry oracle.

| RGBA pixel differences | Arabic whole surface | Japanese whole surface | Row 3 each | Row 4 each |
|---|---:|---:|---:|---:|
| Tag ↔ foundation | 107,620 | 108,090 | 28,330 | 15,316 |
| Tag ↔ candidate | 110,488 | 110,958 | 31,732 | 14,782 |
| Foundation ↔ candidate | 38,632 | 38,632 | 30,885 | 7,747 |

The three strips in each image are unscaled 2400-pixel-wide crops at y = 154 through 239. Counts compare decoded RGBA pixels, without labels. On the tag, the Arabic preedit caret assertion failed with both x positions at 80.004 pt. The reference image was captured immediately before that assertion. The Japanese tag fixture passed. The raw output preserves both results. [Arabic triptych](arabic-preedit.png) · [Japanese triptych](japanese-preedit.png) · [All pairwise counts](pixels.csv)

## Consumer inventory

The inventory covers the workspace, owned Fast adapters, Kit Base and Component. Embedded reference copies and test-only readers do not run in the application.

| Reader | Status and basis |
|---|---|
| Fast `elements/text.rs` text extraction | Fixed in the candidate. Independent controls exercise a trailing hard newline and actual descending visual boundaries across six rows. Plain `text()` joins the original hard lines. |
| Fast `text_system/line_layout.rs` wrapping, hit and caret; `text_system/line.rs` glyphs and decorations | Native row ranges partition logical source. Glyphs, hits and both caret affinities consume the rebased row geometry. Native partition and hit tests cover Hebrew and mixed text. Row paint uses paragraph-relative indices for decorations. |
| Fast `fast/interactive_text.rs`, `elements/text.rs` hover/click, retained `fast/text.rs` measurement and alignment | Backend hitboxes read positioned clusters. Row height includes all backend rows. The existing click/hover and intrinsic-measure tests exercise those paths. Legacy visual hitboxes still use physical glyph positions. |
| Fast `text_system.rs` clamp and `fast/truncation.rs` measured fit | Changed to count actual rows and use the last row’s physical width. Dedicated clamp/truncation consumer regression pending. |
| Kit `text/inline.rs`, `inline/selection_paint.rs` and `text_selection.rs` selection, range highlights and projected copy | Changed row extents, whole-row selection widths, range boxes and selection midpoint lookup to use positioned backend geometry. Unit-level verification of all consumers pending. |
| Kit `text/editor_host.rs` whole-leaf caret and wrap affinity | Changed to use native row starts and shaped caret affinity. A dedicated later-row editor-host regression is pending. |
| Kit Component `shimmer.rs` highlight overlay | Changed to paint each positioned backend row using that row’s glyphs and baseline. A dedicated overlay regression is pending. |
| Kit editor `display_map/text_wrapper.rs`, `inline_line.rs`, `base/tab_stops.rs`, `prepaint_reuse.rs` | Editor rows contain logical text slices and shaped fragments. Tab measurement and painting consume the same positioned clusters. The native “office” regression covers the shared-origin defect. A separate fixture with a tab immediately adjacent in source to a ligature remains pending. |
| Kit editor `base/element.rs` range decoration and selection paths | Open audit item. The path builder uses two logical caret x values for a range. A range can occupy disjoint visual spans on a mixed row. This needs a direct regression and a verified disposition. |
| Clipboard and accessibility | Editor clipboard text uses the rope’s logical selection. Multiline AccessKit text runs use graphemes and logical hard lines, without per-character positions. Single-line AX geometry calls `state.range_to_bounds`; range endpoints spanning direction changes need a direct regression. |
| IME `base/state.rs` and point queries | Composition uses UTF-16 ranges over the rope. Point queries route through the wrapped input row. Nonempty IME rectangles still derive from two endpoints and force a minimum width when their x coordinates reverse. Additional range-geometry coverage remains open. |
| Fast fragment splitting, line wrapper and shaper adapters | Cursor/split code uses native clusters for reordered layouts. Ordinary wrapping and the inline-flow test oracle use legacy boundaries for their ordered fixtures. CoreText, DirectWrite and Cosmic produce paragraph byte offsets. No change to cosmic-text source. |

## Handoff

Implementation stopped after two unsuccessful attempts to execute the excluded Kit library suites via a staged workspace. The first fixture gave `indoc` different paths in its normal and development dependency declarations. After those paths agreed, the targeted lock update succeeded, then Cargo rejected `gpui-base` as an excluded package with development dependencies. No Kit unit test ran in those two attempts. The normal workspace and staged Fast suites are distinct checks. PR #23’s receipt records their results and any remaining exact-head findings.

The owner decides the two preedit surfaces. The full release, editor timing, GPU/energy, presentation, dependency ownership and Stage R migration gates remain open as recorded in the ledger.
