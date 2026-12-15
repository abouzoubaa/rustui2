# PR #40 API mapping

**API-B-1 · 15 December 2026 · analysis only.** PR #40 remains on hold. The [occurrence map](PR40-MAPPING.tsv) covers the saved [foundation receipt](../LEDGER.md#L2454) for STAR row F, API report explanations. No compatibility decision, fix or merge is approved here. Final-head reconciliation under v3 §§5–6 is pending. **API-B-2** · [Usage consolidation](#api-b-2-usage-consolidation) · [Compile results](#api-b-2-compile-evidence) · [First errors](#per-usage-receipts) · [Probe sources](#exact-disposable-sources) · [API-B-3 triage and updated totals](#api-b-3-baseline-triage)

## What the rows mean

The comparison uses shipped v0.6.0 as the compatibility baseline. Pristine packages answer separate origin questions. The saved `target/api-consumer-check/api-report.txt` describes `1b1f86d24c9d95100cc6c52a640b6512cfb50798`. Its SHA-256 is `c31ee92a9bae7e3c8bce79eee7b9f6fdb9d876f5785c80a46e9f434976b1e88f`. The analysis starts at `c90f389dd2865f5a21e8313570c8e39016c41231`. See the [pair table](EXPLANATIONS.md#changed-pairs), [Kit review](EXPLANATIONS.md#kit-consumer-review) and [Fast review](EXPLANATIONS.md#fast-consumer-review).

| Committed listing | Changed | Added | Removed | Records | Verified by reconstruction | OPEN |
|---|---:|---:|---:|---:|---:|---:|
| [gpui-base-fast](gpui-base-fast.txt) | 45 | 2920 | 155 | 3120 | 2 | 3118 |
| [gpui-component-fast-rust](gpui-component-fast-rust.txt) | 17 | 999 | 18 | 1034 | 0 | 1034 |
| [gpui-fast-default](gpui-fast-default.txt) | 10 | 1550 | 433 | 1993 | 38 | 1955 |
| [gpui-fast-test-support](gpui-fast-test-support.txt) | 10 | 1564 | 435 | 2009 | 38 | 1971 |
| **Total** | 82 | 7033 | 1041 | 8156 | 78 | 8078 |

The first three TSV columns form the unique key. Lines are one-based. Each changed pair uses the minus line as its key and preserves the plus line and text separately. Addition and removal rows retain every occurrence. Read literally as UTF-8 with tab separators and no quoting. The saved report has 8,254 lines including the 16 headings and 82 second lines of pairs.

- `prior_evidence` gives the relative source link in EXPLANATIONS.md for all 82 pairs and the 742 previously attributed Kit additions/removals. A cause does not decide compatibility.
- `impact_cases` maps each removal and changed pair to one or more uses below. `addition_group` and `group_receiver` index additions. The row outcome is independent of the number of uses.
- `route` follows the earlier exposure review. A Base-only label leaves the RustUI route open. Across Fast configurations 13 additions and two removals are test-support only. The extra copy at 6547 also occurs in default. These are occurrence counts, never unique consumer totals.

### Outcome definitions from the owner’s v3 process

| Outcome | Evidence or next decision |
|---|---|
| VERIFIED NON-BREAKING | Proof required. This pass uses only the reconstructed declaration-presence proof below. |
| COMPATIBLE-SOURCE | The exact usage passes a compile test in ticket 2. |
| BREAKING→owner decision | A demonstrated break awaits owner disposition. |
| BREAKING→fix | A demonstrated break requires a fix. |
| OPEN | Evidence or a decision is still missing. |

Only **VERIFIED NON-BREAKING (reconstructed)** and **OPEN** occur in this pass. All additions stay OPEN.

## Reconstruct the 78 surviving entries

The [snapshot writer](../../../../scripts/public-api-snapshot.sh#L53-L59) sorts declarations and the [delta writer](../../../../scripts/public-api-snapshot.sh#L122-L140) subtracts multisets. For each exact declaration, count the baseline occurrences and subtract **all** matching minus sides and removals in that snapshot. No matching plus side occurs for these entries. The two Base `Itertools` rows each leave 2 − 1 = 1. For 19 Fast `into_any_element` receivers in each of two configurations, each pair of removal rows leaves 3 − 2 = 1. This is 78 records for 40 distinct snapshot/declaration combinations. For example, Fast default report rows 5968 and 5969 both subtract from listing lines 15108–15110. The remaining Anchored declaration appears at reconstructed line 15744.

Each qualifying TSV row names its baseline file by `snapshot` plus `.txt`, every `baseline_lines` and `delta_lines` citation, the arithmetic, the first line in the reconstructed sorted listing including its header, and the identical **full** text in `declaration`. A reconstructed line is a calculated location, not a line printed by the delta report. **This proves source-level presence of an identical public entry only.** It cannot identify the surviving impl, prove its behaviour, or establish that a consumer compiles.

**Final-head rule (v3 §5).** Recheck every flagged record. If the final report changes any cited line, return that row to OPEN. Any nonpositive or unproven remainder stays OPEN. Do not carry these results to another digest automatically.

From the repository root, the following read-only command takes the four committed listings and the saved report. Its output is the first eight TSV columns of the 78 marked rows, in report order without the header. Compare with `awk -F '\t' '$18 == "VERIFIED NON-BREAKING (reconstructed)"' docs/stage-r/latest/public-api/PR40-MAPPING.tsv | cut -f1-8`.

```sh
python3 - <<'PY'
from pathlib import Path
from collections import defaultdict, Counter
from hashlib import sha256
import sys
report = Path('target/api-consumer-check/api-report.txt').read_bytes()
digest = sha256(report).hexdigest()
assert digest == 'c31ee92a9bae7e3c8bce79eee7b9f6fdb9d876f5785c80a46e9f434976b1e88f'
lines = [''] + report.decode().splitlines()
folder = Path('docs/stage-r/latest/public-api')
proof = {}
for i, line in enumerate(lines):
    if not line.startswith('## '):
        continue
    name = line[3:]
    before = defaultdict(list)
    minus = defaultdict(list)
    plus = Counter()
    for j, text in enumerate((folder / (name + '.txt')).read_text().splitlines(), 1):
        if j > 1:
            before[text].append(j)
    for j in range(i + 1, len(lines)):
        text = lines[j]
        if text.startswith('## '):
            break
        if text in ('Changed items', 'Added items', 'Removed items'):
            section = text
        elif section == 'Removed items':
            minus[text].append(j)
        elif section == 'Added items':
            plus[text] += 1
        elif text.startswith('- '):
            minus[text[2:]].append(j)
        else:
            assert text.startswith('+ ')
            plus[text[2:]] += 1
    current = Counter({t: len(ids) for t, ids in before.items()})
    for t, ids in minus.items():
        current[t] -= len(ids)
        assert current[t] >= 0 and not plus[t]
    current.update(plus)
    pos = 2  # listing header occupies line 1
    for t in sorted(current, key=lambda x: x.encode()):
        if current[t] and t in minus:
            b, d = before[t], minus[t]
            calc = f'{len(b)} - {len(d)} = {current[t]}'
            for j in d:
                proof[j] = (digest, name, j, ','.join(map(str, b)), ','.join(map(str, d)), calc, pos, t)
        pos += current[t]
assert len(proof) == 78
for j in sorted(proof):
    print(*proof[j], sep='\t')
PY
```

## Source evidence for ticket 2

Paths below are repository-relative unless a crate or snapshot directory is named. Report citations refer to the saved delta.

### Dates and time

The [RustUI gate listing](rustui-default.txt) retains `Binding<Option<chrono::NaiveDate>>` for `DatePicker`, `DatePickerView::new` and the prelude constructor at 23144, 23171–72 and 27185. Line 38265 re-exports `NaiveDate`. The raw crate exports at 38228–29 and [lib.rs:78–80](../../../../crates/rustui/src/lib.rs#L78-L80) provide a separate route. I found no RustUI date control handing a raw Kit date type to callers through its own public signature.

At `crates/rustui/src/components/input/date_picker.rs:125,251–255,279–301,315–351` the wrapper takes chrono, handles ordinary and out-of-range values separately, and maps single-date changes back to chrono. Its [private date conversions](../../../../crates/rustui/src/components/input/date_boundary.rs#L5-L20) use year, month and day. The forward conversion is fallible. Base `calendar.rs:18–21`, `calendar/civil_day.rs:18–22,63–67,112–121` and Component `time/date_picker.rs:50–57,339–357` preserve wide dates. These helpers do not provide a public general chrono↔jiff conversion for raw callers.

[Component lib.rs:121](../../../../crates/rustui-gpui-component/src/lib.rs#L121) exports all three modules. In the table, K means `rustui::gpui_component`, Base means `crates/rustui-gpui-base/src` and Component means `crates/rustui-gpui-component/src`.

| Raw route | Exposed operations and data | Evidence |
|---|---|---|
| `K::calendar` | `Calendar::first_day_of_week` uses civil Weekday. `CalendarState` selects, activates, gets days, reads today and gets/sets the cursor using civil Date. `CalendarEvent::Selected` carries `Date`, whose Single/Range, From, start/end and predicates touch civil dates. `Matcher` takes them in constructors, callbacks and matching. | Component `time/calendar.rs:11,38,63`. Base `calendar.rs:25–48,60–90,103–136,191–192,288–306,356,380,467–472,538–563`. |
| `K::date_picker` | `DatePicker` uses `DatePickerState`. Its default time, week methods, date and date-time setters/getters, matcher, `DateRangePreset` and `DateRangePresetValue` expose civil Time, Weekday and dates directly or via Kit values. `DatePickerEvent::Change` carries `DateTime` with optional single/range civil date-times. | Component `time/date_picker.rs:42–45,66–106,127–158,167,303–334,380–410,667`. |
| `K::time_field` | `TimeField` exposes the state route. `TimeFieldState::set_time/time`, `TimeFieldEvent::Change` and `TimePrecision::truncate` use civil Time. HourCycle and TimeSegment are re-exported alongside them. | Component `time/time_field.rs:14,43`. Base `time_field.rs:56,100–101,362–367`. |

### Auto traits

The field changes below come from [upstream Kit history](../../upstream/gpui-kit-0.9.1-0.12.0.csv). Source attribution identifies a mechanism. It does not substitute for a matching pristine API listing under identical features.

| Type and report rows | Field and origin | Consumer consequence |
|---|---|---|
| SliderState 3026/3030/3036/3037 → 102/105/109/112 | Base `slider.rs:172` stores `ValueMapping`. Its Custom variant has two `Rc<dyn Fn>` fields at `value_mapping.rs:29–34`. Upstream `c751b7c64`, inventory line 212. | Loses Send, Sync, RefUnwindSafe and UnwindSafe even for a linear mapping. |
| SidebarGroup 4212–15 → 3342–45 | Component `sidebar/group.rs:13–17,36–43` adds an optional `Rc<dyn Fn>` suffix. Upstream `604655e14`, line 90. | Even when `Vec<E>` satisfies each old bound and the suffix is absent, all four are now negative. |
| CandlestickChart 4216–18 → 3412–14 | Component `chart/candlestick_chart.rs:36` stores `Option<(Pixels, OnceCell<ScaleBand<X>>)>`. Upstream `2c8bcbb8f`, line 264. | Interior mutation removes Freeze. Unpin and UnsafeUnpin gain a field bound, not an unconditional loss. The four thread/unwind traits were already negative at `gpui-component-fast-rust.txt:6964,6967,6970,6973`. |
| SyntaxHighlighter 4209 → 3209 | Component `highlighter/highlighter.rs:147–150` stores injection layers and deferred work under mutexes. Upstream `93d953096`, line 237. | Loses Freeze. No loss of Send, Sync, RefUnwindSafe or UnwindSafe appears for the positive baseline entries at `gpui-component-fast-rust.txt:1834,2058,2857,2997`. |

An Rc prevents transferring ownership across threads (Send) and sharing a reference across threads (Sync). The erased callbacks lack a RefUnwindSafe guarantee. Even on one thread, `catch_unwind` needs UnwindSafe for a moved value and RefUnwindSafe for a shared borrow. Freeze describes interior mutation and cannot decide either question by itself.

In `crates/rustui/src/components` the slider uses retained entities (`input/slider.rs:67,385–413` and `input/color_picker.rs:771`). The unwind checks at `input/slider.rs:1133,1150`, `input/color_picker.rs:596` and `advanced/code_editor.rs:915–922` exercise wrapper construction. Highlighter usage at `advanced/code_editor.rs:701,713,738,815` is in tests. No direct SidebarGroup or CandlestickChart dependency or reliance on these lost bounds was found in `crates/rustui/src`. Downstream reliance remains OPEN.

Two other receivers stay UNTHEMED. Base `calendar.rs:250` adds mutable grid storage (RustUI `ee7fe8775`, 3021 → 100). Base `text/text_view.rs:730` uses Rc for accessibility (upstream `012cfa034`, 3027/3031 → 103/106). Component `text/compat.rs:277` has a distinct type of that name.

### WindowTextSystem::layout_line

Old listings `gpui-fast-default.txt:134429` and `gpui-fast-test-support.txt:135604`. Report lines 4239–40 and 6246–47 give the same pair.

```diff
- pub fn gpui::WindowTextSystem::layout_line(&self, &str, gpui::Pixels, &[gpui::TextRun], core::option::Option<gpui::Pixels>) -> alloc::sync::Arc<gpui::LineLayout>
+ pub fn gpui::WindowTextSystem::layout_line<Text>(&self, Text, gpui::Pixels, &[gpui::TextRun], core::option::Option<gpui::Pixels>) -> alloc::sync::Arc<gpui::LineLayout> where Text: core::convert::AsRef<str>, gpui_shared_string::SharedString: core::convert::From<Text>
```

[Fast text_system.rs:867–881](../../../../crates/rustui-gpui-fast/src/text_system.rs#L867-L881) needs both bounds. Fast `gpui.rs:192` re-exports the shared string crate (`Cargo.toml:156–158` in Fast, root `Cargo.lock:2760–61`). `vendor/gpui-pre-shared-string-0.3.15/gpui_shared_string.rs:130–134` implements `From<&str>` without a static lifetime by constructing a SmolStr. A local slice satisfies AsRef and this conversion. No caller allocation or lifetime extension is required by these bounds. A custom deref wrapper and coercion to the old function pointer need separate checks. All T5 uses remain OPEN.

## Impact cases

These are the owner’s nine v3 themes for PR #40. The IDs organize uses and do not settle outcomes. UNTHEMED holds separate cases for anything outside them. One report line can support several cases within a theme. The records column counts distinct keys within each theme.

| ID | Theme | Cases | Records |
|---|---|---:|---:|
| [T1](#t1) | `Fast – Path drawing rewrite: Path<P>→Path and its fields; Path::new/move_to/line_to/curve_to → PathBuilder; PathVertex, PathId, PathVertex_ScaledPixels, push_triangle, scale, clipped_bounds removed; PathBuilder::build/build_path; Window::paint_path; FillOptions/StrokeOptions (lyon → Fast); PathStyle Fill/Stroke.` | 218 | 396 |
| [T2](#t2) | `Fast – Element bound ('static + IntoElement → 'static + Sized) and blanket IntoElement replacing specific impls (incl. Kit receivers that moved to the blanket impl).` | 134 | 505 |
| [T3](#t3) | `Fast – WindowBounds::centered gains Option<DisplayId> first.` | 2 | 2 |
| [T4](#t4) | `Fast – dismiss_system_notification returns Task<()> (App, Platform, VisualTestPlatform).` | 10 | 6 |
| [T5](#t5) | `Fast – WindowTextSystem::layout_line text parameter (&str → Text: AsRef<str>, SharedString: From<Text>).` | 5 | 2 |
| [T6](#t6) | `Fast – Scene/primitive internals: Primitive::Path → PaintedPath, Scene::paths/layers, Scene → LayerContent, Shadow element_* → shape_* and inset u32 → PaddedBool32, MonochromeSprite::pad.` | 22 | 26 |
| [T7](#t7) | `Kit – chrono → jiff in Calendar, Date Picker, Time Field (types, constructors, variants, callbacks).` | 70 | 45 |
| [T8](#t8) | `Kit – lost auto traits: SliderState, SidebarGroup, CandlestickChart, SyntaxHighlighter (Send/Sync/RefUnwindSafe/UnwindSafe/Freeze/Unpin as reported).` | 21 | 12 |
| [T9](#t9) | `Kit – small signature changes: plot Path type (PathCache::get, polygon, sankey_link_path), dialog title/description 'static, Tree::context_menu callback context, InputMode/TextareaMode Extras, CalendarState::right_to_left(&App).` | 14 | 12 |
| [UNTHEMED](#unthemed) | `Other uses outside T1–T9.` | 64 | 117 |
| **Total** |  | 560 | 1123 |

### Reading the examples

- Each fragment illustrates one v0.6.0 operation for ticket 2. Use the TSV key line for a pair and its `new_line` for the second half. Equal declarations in multiple configurations share an example, but keep their separate keys. Where the report erases trait provenance, both candidate calls refer to every indistinguishable copy. No snippet was compiled here.
- G = `rustui::gpui`, K = `rustui::gpui_component`, B = direct `gpui_base`. Where the TSV shows a K alias for a B receiver, exercise the K route too. For unqualified names use the listed declaration’s module, the corresponding public trait imports and standard library types. Use the Fast test-support configuration for VisualTestPlatform. For the `Platform` examples with a type parameter, `P: G::Platform`.
- Supply the receiver and fixture inputs from the old declaration. For paths, `a,b,c` are pixel points and `uv` inputs are f32 points. For dates, `D`, `DT` and `Time` are chrono NaiveDate, NaiveDateTime and NaiveTime. Use `d,e: D`, `a,b: DT`, `weekday: chrono::Weekday`, `cal: CalendarState` and `picker: DatePickerState`. Event examples take owned inputs. `take_day` requires D.
- Generic examples assume the v0.6.0 bounds, including `E: SidebarItem + 'static` and the indicated Vec bound for SidebarGroup. `require_into` and `accepts_into_element` require IntoElement. `require_unpin` requires Unpin. `inspect` takes a shared borrow and returns unit. For type-erasure tests import the old trait. `value` is the named receiver unless the snippet assigns it to a field or projection, in which case use the old field or projected type.
- Metadata entries include negative impls, unstable traits and internals whose public nameability is unproven. Their snippets deliberately name only the old receiver. Treat these as separate investigations, never as proof of the trait. Check the exact old declaration and dependency path before turning conditional blanket impls into tests. A helper call cannot prove a private method. Pointer fragments are compile-only sketches with assumed valid inputs. Do not execute them.

### T1

| Case | Report keys | Use | v0.6.0 fragment |
|---|---|---|---|
| T1-001 | 4241, 6248 | `Name a pixel path` | `let _: G::Path<G::Pixels> = path;` |
| T1-002 | 4241, 6248 | `Name a scaled path` | `let _: G::Path<G::ScaledPixels> = scaled;` |
| T1-003 | 4241, 6248 | `Bind a generic path` | `fn take<P: Clone + Debug + Default + PartialEq>(_: G::Path<P>) {}` |
| T1-004 | 5866, 6045, 7887, 8066 | `Construct a path` | `let p = G::Path::new(a);` |
| T1-005 | 6044, 6045, 8065, 8066 | `Move the cursor` | `let mut p = G::Path::new(a); p.move_to(b);` |
| T1-006 | 6043, 6045, 8064, 8066 | `Draw a segment` | `let mut p = G::Path::new(a); p.line_to(b);` |
| T1-007 | 6042, 6045, 8063, 8066 | `Draw a curve` | `let mut p = G::Path::new(a); p.curve_to(b, c);` |
| T1-008 | 6046, 8067 | `Submit one triangle` | `path.push_triangle((a,b,c), (uv0,uv1,uv2));` |
| T1-009 | 6047, 8068 | `Scale a path` | `let _: G::Path<G::ScaledPixels> = path.scale(factor);` |
| T1-010 | 5942, 6041, 7963, 8062 | `Read clipped bounds` | `let _: G::Bounds<G::Pixels> = path.clipped_bounds();` |
| T1-011 | 4231, 6238 | `Build a typed path` | `let _: G::Path<G::Pixels> = builder.build()?;` |
| T1-012 | 6048, 8069 | `Convert tessellated vertices` | `let p = G::PathBuilder::build_path(buffers);` |
| T1-013 | 4235, 6242 | `Paint the pixel path` | `window.paint_path(path, background);` |
| T1-014 | 5799, 7820 | `Name the vertex type` | `let _: G::PathVertex<G::Pixels> = vertex;` |
| T1-015 | 5799, 6131, 6132, 6133, 7820, 8154, 8155, 8156 | `Construct the vertex` | `G::PathVertex { content_mask, st_position, xy_position }` |
| T1-016 | 5867, 6079, 7888, 8100 | `Scale a vertex` | `let _: G::PathVertex<G::ScaledPixels> = vertex.scale(factor);` |
| T1-017 | 6191, 8214 | `Name the scaled alias` | `let _: G::PathVertex_ScaledPixels = scaled_vertex;` |
| T1-018 | 6140, 8163 | `Construct a numeric ID` | `let id = G::PathId(index);` |
| T1-019 | 6140, 8163 | `Read the numeric ID` | `let _: usize = id.0;` |
| T1-020 | 6140, 8163 | `Destructure the ID` | `let G::PathId(index) = id;` |
| T1-021 | 6230, 8253 | `Use the fill re-export as Lyon` | `let _: lyon_tessellation::FillOptions = G::FillOptions::default();` |
| T1-022 | 6231, 8254 | `Use the stroke re-export as Lyon` | `let _: lyon_tessellation::StrokeOptions = G::StrokeOptions::default();` |
| T1-023 | 6129, 8152 | `Construct a fill style` | `G::PathStyle::Fill(lyon_fill)` |
| T1-024 | 6130, 8153 | `Construct a stroke style` | `G::PathStyle::Stroke(lyon_stroke)` |
| T1-025 | 6129, 8152 | `Match a fill style` | `if let G::PathStyle::Fill(v) = style { let _: lyon_tessellation::FillOptions = v; }` |
| T1-026 | 6130, 8153 | `Match a stroke style` | `if let G::PathStyle::Stroke(v) = style { let _: lyon_tessellation::StrokeOptions = v; }` |
| T1-027 | 6123, 8146 | `Read path.bounds` | `let field = &path.bounds;` |
| T1-028 | 6123, 8146 | `Assign path.bounds` | `path.bounds = value;` |
| T1-029 | 6124, 8147 | `Read path.color` | `let field = &path.color;` |
| T1-030 | 6124, 8147 | `Assign path.color` | `path.color = value;` |
| T1-031 | 6125, 8148 | `Read path.content_mask` | `let field = &path.content_mask;` |
| T1-032 | 6125, 8148 | `Assign path.content_mask` | `path.content_mask = value;` |
| T1-033 | 6126, 8149 | `Read path.id` | `let field = &path.id;` |
| T1-034 | 6126, 8149 | `Assign path.id` | `path.id = value;` |
| T1-035 | 6127, 8150 | `Read path.order` | `let field = &path.order;` |
| T1-036 | 6127, 8150 | `Assign path.order` | `path.order = value;` |
| T1-037 | 6128, 8151 | `Read path.vertices` | `let field = &path.vertices;` |
| T1-038 | 6128, 8151 | `Assign path.vertices` | `path.vertices = value;` |
| T1-039 | 6131, 8154 | `Read vertex.content_mask` | `let field = &vertex.content_mask;` |
| T1-040 | 6131, 8154 | `Assign vertex.content_mask` | `vertex.content_mask = value;` |
| T1-041 | 6132, 8155 | `Read vertex.st_position` | `let field = &vertex.st_position;` |
| T1-042 | 6132, 8155 | `Assign vertex.st_position` | `vertex.st_position = value;` |
| T1-043 | 6133, 8156 | `Read vertex.xy_position` | `let field = &vertex.xy_position;` |
| T1-044 | 6133, 8156 | `Assign vertex.xy_position` | `vertex.xy_position = value;` |
| T1-045 | 5800, 7821 | `G::PathId Clone bound` | `fn check<V: Clone>() {} check::<G::PathId>();` |
| T1-046 | 5801, 7822 | `G::PathId Eq bound` | `fn check<V: Eq>() {} check::<G::PathId>();` |
| T1-047 | 5802, 7823 | `G::PathId PartialEq bound` | `fn check<V: PartialEq>() {} check::<G::PathId>();` |
| T1-048 | 5806, 7827 | `G::PathId Debug bound` | `fn check<V: Debug>() {} check::<G::PathId>();` |
| T1-049 | 5807, 7828 | `G::PathId Hash bound` | `fn check<V: Hash>() {} check::<G::PathId>();` |
| T1-050 | 5808, 7829 | `G::PathId Copy bound` | `fn check<V: Copy>() {} check::<G::PathId>();` |
| T1-051 | 5809, 7830 | `G::PathId Freeze metadata` | `let _: &G::PathId = &value;` |
| T1-052 | 5810, 7831 | `G::PathId Send bound` | `fn check<V: Send>() {} check::<G::PathId>();` |
| T1-053 | 5811, 7832 | `G::PathId StructuralPartialEq metadata` | `let _: &G::PathId = &value;` |
| T1-054 | 5812, 7833 | `G::PathId Sync bound` | `fn check<V: Sync>() {} check::<G::PathId>();` |
| T1-055 | 5813, 7834 | `G::PathId Unpin bound` | `fn check<V: Unpin>() {} check::<G::PathId>();` |
| T1-056 | 5814, 7835 | `G::PathId UnsafeUnpin metadata` | `let _: &G::PathId = &value;` |
| T1-057 | 5815, 7836 | `G::PathId RefUnwindSafe bound` | `fn check<V: RefUnwindSafe>() {} check::<G::PathId>();` |
| T1-058 | 5816, 7837 | `G::PathId UnwindSafe bound` | `fn check<V: UnwindSafe>() {} check::<G::PathId>();` |
| T1-059 | 5877, 7898 | `G::Path<G::Pixels> Clone bound` | `fn check<V: Clone>() {} check::<G::Path<G::Pixels>>();` |
| T1-060 | 5878, 7899 | `G::PathVertex<G::Pixels> Clone bound` | `fn check<V: Clone>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-061 | 5879, 7900 | `G::Path<G::Pixels> Debug bound` | `fn check<V: Debug>() {} check::<G::Path<G::Pixels>>();` |
| T1-062 | 5880, 7901 | `G::PathVertex<G::Pixels> Debug bound` | `fn check<V: Debug>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-063 | 5881, 7902 | `G::Path<G::Pixels> Freeze metadata` | `let _: &G::Path<G::Pixels> = &value;` |
| T1-064 | 5882, 7903 | `G::PathVertex<G::Pixels> Freeze metadata` | `let _: &G::PathVertex<G::Pixels> = &value;` |
| T1-065 | 5883, 7904 | `G::Path<G::Pixels> Send bound` | `fn check<V: Send>() {} check::<G::Path<G::Pixels>>();` |
| T1-066 | 5884, 7905 | `G::PathVertex<G::Pixels> Send bound` | `fn check<V: Send>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-067 | 5885, 7906 | `G::Path<G::Pixels> Sync bound` | `fn check<V: Sync>() {} check::<G::Path<G::Pixels>>();` |
| T1-068 | 5886, 7907 | `G::PathVertex<G::Pixels> Sync bound` | `fn check<V: Sync>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-069 | 5887, 7908 | `G::Path<G::Pixels> Unpin bound` | `fn check<V: Unpin>() {} check::<G::Path<G::Pixels>>();` |
| T1-070 | 5888, 7909 | `G::PathVertex<G::Pixels> Unpin bound` | `fn check<V: Unpin>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-071 | 5889, 7910 | `G::Path<G::Pixels> UnsafeUnpin metadata` | `let _: &G::Path<G::Pixels> = &value;` |
| T1-072 | 5890, 7911 | `G::PathVertex<G::Pixels> UnsafeUnpin metadata` | `let _: &G::PathVertex<G::Pixels> = &value;` |
| T1-073 | 5891, 7912 | `G::Path<G::Pixels> RefUnwindSafe bound` | `fn check<V: RefUnwindSafe>() {} check::<G::Path<G::Pixels>>();` |
| T1-074 | 5892, 7913 | `G::PathVertex<G::Pixels> RefUnwindSafe bound` | `fn check<V: RefUnwindSafe>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-075 | 5893, 7914 | `G::Path<G::Pixels> UnwindSafe bound` | `fn check<V: UnwindSafe>() {} check::<G::Path<G::Pixels>>();` |
| T1-076 | 5894, 7915 | `G::PathVertex<G::Pixels> UnwindSafe bound` | `fn check<V: UnwindSafe>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-077 | 5895, 7916 | `G::PathId equivalent::Equivalent<K> bound` | `fn check<V: equivalent::Equivalent<G::PathId>>() {} check::<G::PathId>();` |
| T1-078 | 5896, 7917 | `G::PathId hashbrown::Equivalent<K> bound` | `fn check<V: hashbrown::Equivalent<G::PathId>>() {} check::<G::PathId>();` |
| T1-079 | 5897, 7918 | `G::Path<G::Pixels> CastableFrom<ST, Initialized, Initialized> metadata` | `let _: &G::Path<G::Pixels> = &value;` |
| T1-080 | 5898, 7919 | `G::PathId CastableFrom<ST, Initialized, Initialized> metadata` | `let _: &G::PathId = &value;` |
| T1-081 | 5899, 7920 | `G::PathVertex<G::Pixels> CastableFrom<ST, Initialized, Initialized> metadata` | `let _: &G::PathVertex<G::Pixels> = &value;` |
| T1-082 | 5900, 7921 | `G::Path<G::Pixels> CastableFrom<ST, Uninit, Uninit> metadata` | `let _: &G::Path<G::Pixels> = &value;` |
| T1-083 | 5901, 7922 | `G::PathId CastableFrom<ST, Uninit, Uninit> metadata` | `let _: &G::PathId = &value;` |
| T1-084 | 5902, 7923 | `G::PathVertex<G::Pixels> CastableFrom<ST, Uninit, Uninit> metadata` | `let _: &G::PathVertex<G::Pixels> = &value;` |
| T1-085 | 5903, 7924 | `G::Path<G::Pixels> Into<U> bound` | `fn check<V: Into<G::Path<G::Pixels>>>() {} check::<G::Path<G::Pixels>>();` |
| T1-086 | 5904, 7925 | `G::PathId Into<U> bound` | `fn check<V: Into<G::PathId>>() {} check::<G::PathId>();` |
| T1-087 | 5905, 7926 | `G::PathVertex<G::Pixels> Into<U> bound` | `fn check<V: Into<G::PathVertex<G::Pixels>>>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-088 | 5906, 7927 | `G::Path<G::Pixels> TryFrom<U> bound` | `fn check<V: TryFrom<G::Path<G::Pixels>>>() {} check::<G::Path<G::Pixels>>();` |
| T1-089 | 5907, 7928 | `G::PathId TryFrom<U> bound` | `fn check<V: TryFrom<G::PathId>>() {} check::<G::PathId>();` |
| T1-090 | 5908, 7929 | `G::PathVertex<G::Pixels> TryFrom<U> bound` | `fn check<V: TryFrom<G::PathVertex<G::Pixels>>>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-091 | 5909, 7930 | `G::Path<G::Pixels> TryInto<U> bound` | `fn check<V: TryInto<G::Path<G::Pixels>>>() {} check::<G::Path<G::Pixels>>();` |
| T1-092 | 5910, 7931 | `G::PathId TryInto<U> bound` | `fn check<V: TryInto<G::PathId>>() {} check::<G::PathId>();` |
| T1-093 | 5911, 7932 | `G::PathVertex<G::Pixels> TryInto<U> bound` | `fn check<V: TryInto<G::PathVertex<G::Pixels>>>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-094 | 5915, 7936 | `G::Path<G::Pixels> alloc::borrow::ToOwned bound` | `fn check<V: alloc::borrow::ToOwned>() {} check::<G::Path<G::Pixels>>();` |
| T1-095 | 5916, 7937 | `G::PathId alloc::borrow::ToOwned bound` | `fn check<V: alloc::borrow::ToOwned>() {} check::<G::PathId>();` |
| T1-096 | 5917, 7938 | `G::PathVertex<G::Pixels> alloc::borrow::ToOwned bound` | `fn check<V: alloc::borrow::ToOwned>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-097 | 5918, 7939 | `G::Path<G::Pixels> Any bound` | `fn check<V: Any>() {} check::<G::Path<G::Pixels>>();` |
| T1-098 | 5919, 7940 | `G::PathId Any bound` | `fn check<V: Any>() {} check::<G::PathId>();` |
| T1-099 | 5920, 7941 | `G::PathVertex<G::Pixels> Any bound` | `fn check<V: Any>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-100 | 5921, 7942 | `G::Path<G::Pixels> Borrow<T> bound` | `fn check<V: Borrow<G::Path<G::Pixels>>>() {} check::<G::Path<G::Pixels>>();` |
| T1-101 | 5922, 7943 | `G::PathId Borrow<T> bound` | `fn check<V: Borrow<G::PathId>>() {} check::<G::PathId>();` |
| T1-102 | 5923, 7944 | `G::PathVertex<G::Pixels> Borrow<T> bound` | `fn check<V: Borrow<G::PathVertex<G::Pixels>>>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-103 | 5924, 7945 | `G::Path<G::Pixels> BorrowMut<T> bound` | `fn check<V: BorrowMut<G::Path<G::Pixels>>>() {} check::<G::Path<G::Pixels>>();` |
| T1-104 | 5925, 7946 | `G::PathId BorrowMut<T> bound` | `fn check<V: BorrowMut<G::PathId>>() {} check::<G::PathId>();` |
| T1-105 | 5926, 7947 | `G::PathVertex<G::Pixels> BorrowMut<T> bound` | `fn check<V: BorrowMut<G::PathVertex<G::Pixels>>>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-106 | 5927, 7948 | `G::Path<G::Pixels> CloneToUninit metadata` | `let _: &G::Path<G::Pixels> = &value;` |
| T1-107 | 5928, 7949 | `G::PathId CloneToUninit metadata` | `let _: &G::PathId = &value;` |
| T1-108 | 5929, 7950 | `G::PathVertex<G::Pixels> CloneToUninit metadata` | `let _: &G::PathVertex<G::Pixels> = &value;` |
| T1-109 | 5930, 7951 | `G::Path<G::Pixels> From<T> bound` | `fn check<V: From<G::Path<G::Pixels>>>() {} check::<G::Path<G::Pixels>>();` |
| T1-110 | 5931, 7952 | `G::PathId From<T> bound` | `fn check<V: From<G::PathId>>() {} check::<G::PathId>();` |
| T1-111 | 5932, 7953 | `G::PathVertex<G::Pixels> From<T> bound` | `fn check<V: From<G::PathVertex<G::Pixels>>>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-112 | 5933, 7954 | `G::Path<G::Pixels> crossbeam_epoch::Pointable bound` | `fn check<V: crossbeam_epoch::Pointable>() {} check::<G::Path<G::Pixels>>();` |
| T1-113 | 5934, 7955 | `G::PathId crossbeam_epoch::Pointable bound` | `fn check<V: crossbeam_epoch::Pointable>() {} check::<G::PathId>();` |
| T1-114 | 5935, 7956 | `G::PathVertex<G::Pixels> crossbeam_epoch::Pointable bound` | `fn check<V: crossbeam_epoch::Pointable>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-115 | 5936, 7957 | `G::Path<G::Pixels> dyn_clone::DynClone bound` | `fn check<V: dyn_clone::DynClone>() {} check::<G::Path<G::Pixels>>();` |
| T1-116 | 5937, 7958 | `G::PathId dyn_clone::DynClone bound` | `fn check<V: dyn_clone::DynClone>() {} check::<G::PathId>();` |
| T1-117 | 5938, 7959 | `G::PathVertex<G::Pixels> dyn_clone::DynClone bound` | `fn check<V: dyn_clone::DynClone>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-118 | 5939, 7960 | `G::Path<G::Pixels> either::IntoEither bound` | `fn check<V: either::IntoEither>() {} check::<G::Path<G::Pixels>>();` |
| T1-119 | 5940, 7961 | `G::PathId either::IntoEither bound` | `fn check<V: either::IntoEither>() {} check::<G::PathId>();` |
| T1-120 | 5941, 7962 | `G::PathVertex<G::Pixels> either::IntoEither bound` | `fn check<V: either::IntoEither>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-121 | 5943, 7964 | `G::Path<G::Pixels> objc2::rc::autorelease::AutoreleaseSafe metadata` | `let _: &G::Path<G::Pixels> = &value;` |
| T1-122 | 5944, 7965 | `G::PathId objc2::rc::autorelease::AutoreleaseSafe metadata` | `let _: &G::PathId = &value;` |
| T1-123 | 5945, 7966 | `G::PathVertex<G::Pixels> objc2::rc::autorelease::AutoreleaseSafe metadata` | `let _: &G::PathVertex<G::Pixels> = &value;` |
| T1-124 | 5946, 7967 | `G::Path<G::Pixels> tracing::Instrument bound` | `fn check<V: tracing::Instrument>() {} check::<G::Path<G::Pixels>>();` |
| T1-125 | 5947, 7968 | `G::PathId tracing::Instrument bound` | `fn check<V: tracing::Instrument>() {} check::<G::PathId>();` |
| T1-126 | 5948, 7969 | `G::PathVertex<G::Pixels> tracing::Instrument bound` | `fn check<V: tracing::Instrument>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-127 | 5949, 7970 | `G::Path<G::Pixels> tracing::instrument::WithSubscriber bound` | `fn check<V: tracing::instrument::WithSubscriber>() {} check::<G::Path<G::Pixels>>();` |
| T1-128 | 5950, 7971 | `G::PathId tracing::instrument::WithSubscriber bound` | `fn check<V: tracing::instrument::WithSubscriber>() {} check::<G::PathId>();` |
| T1-129 | 5951, 7972 | `G::PathVertex<G::Pixels> tracing::instrument::WithSubscriber bound` | `fn check<V: tracing::instrument::WithSubscriber>() {} check::<G::PathVertex<G::Pixels>>();` |
| T1-130 | 5952, 7973 | `G::Path<G::Pixels> yoke::erased::ErasedDestructor metadata` | `let _: &G::Path<G::Pixels> = &value;` |
| T1-131 | 5953, 7974 | `G::PathId yoke::erased::ErasedDestructor metadata` | `let _: &G::PathId = &value;` |
| T1-132 | 5954, 7975 | `G::PathVertex<G::Pixels> yoke::erased::ErasedDestructor metadata` | `let _: &G::PathVertex<G::Pixels> = &value;` |
| T1-133 | 5955, 7976 | `G::Path<G::Pixels> Read<Exclusive, BecauseExclusive> metadata` | `let _: &G::Path<G::Pixels> = &value;` |
| T1-134 | 5956, 7977 | `G::PathId Read<Exclusive, BecauseExclusive> metadata` | `let _: &G::PathId = &value;` |
| T1-135 | 5957, 7978 | `G::PathVertex<G::Pixels> Read<Exclusive, BecauseExclusive> metadata` | `let _: &G::PathVertex<G::Pixels> = &value;` |
| T1-136 | 5958, 7979 | `G::Path<G::Pixels> ppv_lite86::types::VZip<V> metadata` | `let _: &G::Path<G::Pixels> = &value;` |
| T1-137 | 5959, 7980 | `G::PathId ppv_lite86::types::VZip<V> metadata` | `let _: &G::PathId = &value;` |
| T1-138 | 5960, 7981 | `G::PathVertex<G::Pixels> ppv_lite86::types::VZip<V> metadata` | `let _: &G::PathVertex<G::Pixels> = &value;` |
| T1-139 | 5961, 7982 | `G::Path<G::Pixels> ALIGN` | `<G::Path<G::Pixels> as Pointable>::ALIGN` |
| T1-140 | 5962, 7983 | `G::PathId ALIGN` | `<G::PathId as Pointable>::ALIGN` |
| T1-141 | 5963, 7984 | `G::PathVertex<G::Pixels> ALIGN` | `<G::PathVertex<G::Pixels> as Pointable>::ALIGN` |
| T1-142 | 6028, 8049 | `G::Path<G::Pixels> __clone_box via public helper` | `let _: Box<G::Path<G::Pixels>> = dyn_clone::clone_box(&value);` |
| T1-143 | 6029, 8050 | `G::Path<G::Pixels> borrow` | `let _: &G::Path<G::Pixels> = Borrow::borrow(&value);` |
| T1-144 | 6030, 8051 | `G::Path<G::Pixels> borrow_mut` | `let _: &mut G::Path<G::Pixels> = BorrowMut::borrow_mut(&mut value);` |
| T1-145 | 6031, 8052 | `G::Path<G::Pixels> clone` | `let _: G::Path<G::Pixels> = value.clone();` |
| T1-146 | 6032, 8053 | `G::Path<G::Pixels> clone_into` | `value.clone_into(&mut dest);` |
| T1-147 | 6033, 8054 | `G::Path<G::Pixels> fmt` | `format!("{:?}", value)` |
| T1-148 | 6034, 8055 | `G::Path<G::Pixels> from` | `<G::Path<G::Pixels>>::from(value)` |
| T1-149 | 6035, 8056 | `G::Path<G::Pixels> into` | `let _: G::Path<G::Pixels> = value.into();` |
| T1-150 | 6036, 8057 | `G::Path<G::Pixels> to_owned` | `value.to_owned()` |
| T1-151 | 6037, 8058 | `G::Path<G::Pixels> try_from` | `<G::Path<G::Pixels>>::try_from(value)` |
| T1-152 | 6038, 8059 | `G::Path<G::Pixels> try_into` | `let _: Result<G::Path<G::Pixels>,_> = value.try_into();` |
| T1-153 | 6039, 8060 | `G::Path<G::Pixels> type_id` | `Any::type_id(&value)` |
| T1-154 | 6040, 8061 | `G::Path<G::Pixels> vzip` | `let out: V = value.vzip();` |
| T1-155 | 6049, 8070 | `G::PathId __clone_box via public helper` | `let _: Box<G::PathId> = dyn_clone::clone_box(&value);` |
| T1-156 | 6050, 8071 | `G::PathId borrow` | `let _: &G::PathId = Borrow::borrow(&value);` |
| T1-157 | 6051, 8072 | `G::PathId borrow_mut` | `let _: &mut G::PathId = BorrowMut::borrow_mut(&mut value);` |
| T1-158 | 6052, 8073 | `G::PathId clone` | `let _: G::PathId = value.clone();` |
| T1-159 | 6053, 8074 | `G::PathId clone_into` | `value.clone_into(&mut dest);` |
| T1-160 | 6054, 8075 | `G::PathId eq` | `value == other` |
| T1-161 | 6055, 6056, 8076, 8077 | `G::PathId equivalent key lookup` | `equivalent::Equivalent::equivalent(&id, &other_id)` |
| T1-162 | 6055, 6056, 8076, 8077 | `G::PathId hashbrown key lookup` | `hashbrown::Equivalent::equivalent(&id, &other_id)` |
| T1-163 | 6057, 8078 | `G::PathId fmt` | `format!("{:?}", value)` |
| T1-164 | 6058, 8079 | `G::PathId from` | `<G::PathId>::from(value)` |
| T1-165 | 6059, 8080 | `G::PathId hash` | `value.hash(&mut state);` |
| T1-166 | 6060, 8081 | `G::PathId into` | `let _: G::PathId = value.into();` |
| T1-167 | 6061, 8082 | `G::PathId to_owned` | `value.to_owned()` |
| T1-168 | 6062, 8083 | `G::PathId try_from` | `<G::PathId>::try_from(value)` |
| T1-169 | 6063, 8084 | `G::PathId try_into` | `let _: Result<G::PathId,_> = value.try_into();` |
| T1-170 | 6064, 8085 | `G::PathId type_id` | `Any::type_id(&value)` |
| T1-171 | 6065, 8086 | `G::PathId vzip` | `let out: V = value.vzip();` |
| T1-172 | 6066, 8087 | `G::PathVertex<G::Pixels> __clone_box via public helper` | `let _: Box<G::PathVertex<G::Pixels>> = dyn_clone::clone_box(&value);` |
| T1-173 | 6067, 8088 | `G::PathVertex<G::Pixels> borrow` | `let _: &G::PathVertex<G::Pixels> = Borrow::borrow(&value);` |
| T1-174 | 6068, 8089 | `G::PathVertex<G::Pixels> borrow_mut` | `let _: &mut G::PathVertex<G::Pixels> = BorrowMut::borrow_mut(&mut value);` |
| T1-175 | 6069, 8090 | `G::PathVertex<G::Pixels> clone` | `let _: G::PathVertex<G::Pixels> = value.clone();` |
| T1-176 | 6070, 8091 | `G::PathVertex<G::Pixels> clone_into` | `value.clone_into(&mut dest);` |
| T1-177 | 6071, 8092 | `G::PathVertex<G::Pixels> fmt` | `format!("{:?}", value)` |
| T1-178 | 6072, 8093 | `G::PathVertex<G::Pixels> from` | `<G::PathVertex<G::Pixels>>::from(value)` |
| T1-179 | 6073, 8094 | `G::PathVertex<G::Pixels> into` | `let _: G::PathVertex<G::Pixels> = value.into();` |
| T1-180 | 6074, 8095 | `G::PathVertex<G::Pixels> to_owned` | `value.to_owned()` |
| T1-181 | 6075, 8096 | `G::PathVertex<G::Pixels> try_from` | `<G::PathVertex<G::Pixels>>::try_from(value)` |
| T1-182 | 6076, 8097 | `G::PathVertex<G::Pixels> try_into` | `let _: Result<G::PathVertex<G::Pixels>,_> = value.try_into();` |
| T1-183 | 6077, 8098 | `G::PathVertex<G::Pixels> type_id` | `Any::type_id(&value)` |
| T1-184 | 6078, 8099 | `G::PathVertex<G::Pixels> vzip` | `let out: V = value.vzip();` |
| T1-185 | 6179, 8202 | `G::Path<G::Pixels> TryInto<@> projection` | `type Output = <G::Path<G::Pixels> as TryInto<G::Path<G::Pixels>>>::Error;` |
| T1-186 | 6180, 8203 | `G::Path<G::Pixels> TryFrom<@> projection` | `type Output = <G::Path<G::Pixels> as TryFrom<G::Path<G::Pixels>>>::Error;` |
| T1-187 | 6181, 8204 | `G::Path<G::Pixels> Pointable projection` | `type Output = <G::Path<G::Pixels> as Pointable>::Init;` |
| T1-188 | 6182, 8205 | `G::Path<G::Pixels> ToOwned projection` | `type Output = <G::Path<G::Pixels> as ToOwned>::Owned;` |
| T1-189 | 6183, 8206 | `G::PathId TryInto<@> projection` | `type Output = <G::PathId as TryInto<G::PathId>>::Error;` |
| T1-190 | 6184, 8207 | `G::PathId TryFrom<@> projection` | `type Output = <G::PathId as TryFrom<G::PathId>>::Error;` |
| T1-191 | 6185, 8208 | `G::PathId Pointable projection` | `type Output = <G::PathId as Pointable>::Init;` |
| T1-192 | 6186, 8209 | `G::PathId ToOwned projection` | `type Output = <G::PathId as ToOwned>::Owned;` |
| T1-193 | 6187, 8210 | `G::PathVertex<G::Pixels> TryInto<@> projection` | `type Output = <G::PathVertex<G::Pixels> as TryInto<G::PathVertex<G::Pixels>>>::Error;` |
| T1-194 | 6188, 8211 | `G::PathVertex<G::Pixels> TryFrom<@> projection` | `type Output = <G::PathVertex<G::Pixels> as TryFrom<G::PathVertex<G::Pixels>>>::Error;` |
| T1-195 | 6189, 8212 | `G::PathVertex<G::Pixels> Pointable projection` | `type Output = <G::PathVertex<G::Pixels> as Pointable>::Init;` |
| T1-196 | 6190, 8213 | `G::PathVertex<G::Pixels> ToOwned projection` | `type Output = <G::PathVertex<G::Pixels> as ToOwned>::Owned;` |
| T1-197 | 6215, 8238 | `G::Path<G::Pixels> clone_to_uninit` | `unsafe { value.clone_to_uninit(dst) }` |
| T1-198 | 6216, 8239 | `G::Path<G::Pixels> deref` | `unsafe { <G::Path<G::Pixels> as Pointable>::deref(ptr) }` |
| T1-199 | 6217, 8240 | `G::Path<G::Pixels> deref_mut` | `unsafe { <G::Path<G::Pixels> as Pointable>::deref_mut(ptr) }` |
| T1-200 | 6218, 8241 | `G::Path<G::Pixels> drop` | `unsafe { <G::Path<G::Pixels> as Pointable>::drop(ptr) }` |
| T1-201 | 6219, 8242 | `G::Path<G::Pixels> init` | `unsafe { <G::Path<G::Pixels> as Pointable>::init(value) }` |
| T1-202 | 6220, 8243 | `G::PathId clone_to_uninit` | `unsafe { value.clone_to_uninit(dst) }` |
| T1-203 | 6221, 8244 | `G::PathId deref` | `unsafe { <G::PathId as Pointable>::deref(ptr) }` |
| T1-204 | 6222, 8245 | `G::PathId deref_mut` | `unsafe { <G::PathId as Pointable>::deref_mut(ptr) }` |
| T1-205 | 6223, 8246 | `G::PathId drop` | `unsafe { <G::PathId as Pointable>::drop(ptr) }` |
| T1-206 | 6224, 8247 | `G::PathId init` | `unsafe { <G::PathId as Pointable>::init(value) }` |
| T1-207 | 6225, 8248 | `G::PathVertex<G::Pixels> clone_to_uninit` | `unsafe { value.clone_to_uninit(dst) }` |
| T1-208 | 6226, 8249 | `G::PathVertex<G::Pixels> deref` | `unsafe { <G::PathVertex<G::Pixels> as Pointable>::deref(ptr) }` |
| T1-209 | 6227, 8250 | `G::PathVertex<G::Pixels> deref_mut` | `unsafe { <G::PathVertex<G::Pixels> as Pointable>::deref_mut(ptr) }` |
| T1-210 | 6228, 8251 | `G::PathVertex<G::Pixels> drop` | `unsafe { <G::PathVertex<G::Pixels> as Pointable>::drop(ptr) }` |
| T1-211 | 6229, 8252 | `G::PathVertex<G::Pixels> init` | `unsafe { <G::PathVertex<G::Pixels> as Pointable>::init(value) }` |
| T1-212 | 4231, 4235, 6238, 6242 | `Inferred builder result passed directly to painting` | `window.paint_path(builder.build()?, background);` |
| T1-213 | 4235, 6043, 6045, 6242, 8064, 8066 | `Paint a hand-built segment` | `let mut p = G::Path::new(a); p.line_to(b); window.paint_path(p, background);` |
| T1-214 | 6128, 8151 | `Append a vertex` | `path.vertices.push(vertex);` |
| T1-215 | 6129, 6230, 8152, 8253 | `Configure builder fill` | `builder.with_style(G::PathStyle::Fill(G::FillOptions::default()))` |
| T1-216 | 6130, 6231, 8153, 8254 | `Configure builder stroke` | `builder.with_style(G::PathStyle::Stroke(G::StrokeOptions::default()))` |
| T1-217 | 6230, 8253 | `Accept an external fill option` | `let _: G::FillOptions = lyon_fill;` |
| T1-218 | 6231, 8254 | `Accept an external stroke option` | `let _: G::StrokeOptions = lyon_stroke;` |

### T2

| Case | Report keys | Use | v0.6.0 fragment |
|---|---|---|---|
| T2-001 | 4243, 6250 | `Require IntoElement through Element` | `fn take<E: G::Element>(e: E) { accepts_into_element(e); }` |
| T2-002 | 4245, 6252 | `Use the prelude bound` | `fn take<E: G::prelude::Element>(e: E) { accepts_into_element(e); }` |
| T2-003 | 4243, 6250 | `Implement IntoElement on a downstream Element` | `impl G::IntoElement for LocalElement { type Element = Self; fn into_element(self) -> Self { self } }` |
| T2-004 | 4243, 6250 | `Implement a nonidentity conversion` | `impl G::IntoElement for LocalElement { type Element = G::Div; fn into_element(self) -> G::Div { G::div() } }` |
| T2-005 | 4243, 6250 | `Name the inherited associated type` | `fn convert<E: G::Element>(e: E) -> E::Element { e.into_element() }` |
| T2-006 | 5817, 5818, 7838, 7839 | `&'static str IntoElement bound` | `require_into::<&'static str>();` |
| T2-007 | 5964, 5965, 7985, 7986 | `&'static str type erasure` | `let value: &'static str = input; let _: G::AnyElement = value.into_any_element();` |
| T2-008 | 5966, 5967, 7987, 7988 | `&'static str conversion` | `let out: &'static str = G::IntoElement::into_element(value);` |
| T2-009 | 6141, 6142, 8164, 8165 | `&'static str associated type` | `let _: <&'static str as G::IntoElement>::Element = value;` |
| T2-010 | 5819, 5820, 5821, 7840, 7841, 7842 | `G::Anchored IntoElement bound` | `require_into::<G::Anchored>();` |
| T2-011 | 5968, 5969, 7989, 7990 | `G::Anchored type erasure` | `let value: G::Anchored = input; let _: G::AnyElement = value.into_any_element();` |
| T2-012 | 5970, 5971, 5972, 7991, 7992, 7993 | `G::Anchored conversion` | `let out: G::Anchored = G::IntoElement::into_element(value);` |
| T2-013 | 6143, 6144, 6145, 8166, 8167, 8168 | `G::Anchored associated type` | `let _: <G::Anchored as G::IntoElement>::Element = value;` |
| T2-014 | 5868, 5869, 5870, 7889, 7890, 7891 | `G::AnimationElement<E> IntoElement bound` | `require_into::<G::AnimationElement<E>>();` |
| T2-015 | 5973, 5974, 7994, 7995 | `G::AnimationElement<E> type erasure` | `let value: G::AnimationElement<E> = input; let _: G::AnyElement = value.into_any_element();` |
| T2-016 | 5975, 5976, 5977, 7996, 7997, 7998 | `G::AnimationElement<E> conversion` | `let out: G::AnimationElement<E> = G::IntoElement::into_element(value);` |
| T2-017 | 6146, 6147, 6148, 8169, 8170, 8171 | `G::AnimationElement<E> associated type` | `let _: <G::AnimationElement<E> as G::IntoElement>::Element = value;` |
| T2-018 | 5822, 5823, 5824, 7843, 7844, 7845 | `G::AnyElement IntoElement bound` | `require_into::<G::AnyElement>();` |
| T2-019 | 5978, 5979, 7999, 8000 | `G::AnyElement type erasure` | `let value: G::AnyElement = input; let _: G::AnyElement = value.into_any_element();` |
| T2-020 | 5980, 5981, 5982, 8001, 8002, 8003 | `G::AnyElement conversion` | `let out: G::AnyElement = G::IntoElement::into_element(value);` |
| T2-021 | 6149, 6150, 6151, 8172, 8173, 8174 | `G::AnyElement associated type` | `let _: <G::AnyElement as G::IntoElement>::Element = value;` |
| T2-022 | 5912, 5913, 5914, 7933, 7934, 7935 | `G::Canvas<T> IntoElement bound` | `require_into::<G::Canvas<T>>();` |
| T2-023 | 5983, 5984, 8004, 8005 | `G::Canvas<T> type erasure` | `let value: G::Canvas<T> = input; let _: G::AnyElement = value.into_any_element();` |
| T2-024 | 5985, 5986, 5987, 8006, 8007, 8008 | `G::Canvas<T> conversion` | `let out: G::Canvas<T> = G::IntoElement::into_element(value);` |
| T2-025 | 6152, 6153, 6154, 8175, 8176, 8177 | `G::Canvas<T> associated type` | `let _: <G::Canvas<T> as G::IntoElement>::Element = value;` |
| T2-026 | 5825, 5826, 5827, 7846, 7847, 7848 | `G::ContainerQuery IntoElement bound` | `require_into::<G::ContainerQuery>();` |
| T2-027 | 5988, 5989, 8009, 8010 | `G::ContainerQuery type erasure` | `let value: G::ContainerQuery = input; let _: G::AnyElement = value.into_any_element();` |
| T2-028 | 5990, 5991, 5992, 8011, 8012, 8013 | `G::ContainerQuery conversion` | `let out: G::ContainerQuery = G::IntoElement::into_element(value);` |
| T2-029 | 6155, 6156, 6157, 8178, 8179, 8180 | `G::ContainerQuery associated type` | `let _: <G::ContainerQuery as G::IntoElement>::Element = value;` |
| T2-030 | 5828, 5829, 5830, 7849, 7850, 7851 | `G::Deferred IntoElement bound` | `require_into::<G::Deferred>();` |
| T2-031 | 5993, 5994, 8014, 8015 | `G::Deferred type erasure` | `let value: G::Deferred = input; let _: G::AnyElement = value.into_any_element();` |
| T2-032 | 5995, 5996, 5997, 8016, 8017, 8018 | `G::Deferred conversion` | `let out: G::Deferred = G::IntoElement::into_element(value);` |
| T2-033 | 6158, 6159, 6160, 8181, 8182, 8183 | `G::Deferred associated type` | `let _: <G::Deferred as G::IntoElement>::Element = value;` |
| T2-034 | 5831, 5832, 5833, 7852, 7853, 7854 | `G::Div IntoElement bound` | `require_into::<G::Div>();` |
| T2-035 | 5998, 5999, 8019, 8020 | `G::Div type erasure` | `let value: G::Div = input; let _: G::AnyElement = value.into_any_element();` |
| T2-036 | 6000, 6001, 6002, 8021, 8022, 8023 | `G::Div conversion` | `let out: G::Div = G::IntoElement::into_element(value);` |
| T2-037 | 6161, 6162, 6163, 8184, 8185, 8186 | `G::Div associated type` | `let _: <G::Div as G::IntoElement>::Element = value;` |
| T2-038 | 5834, 5835, 5836, 7855, 7856, 7857 | `G::Empty IntoElement bound` | `require_into::<G::Empty>();` |
| T2-039 | 6003, 6004, 8024, 8025 | `G::Empty type erasure` | `let value: G::Empty = input; let _: G::AnyElement = value.into_any_element();` |
| T2-040 | 6005, 6006, 6007, 8026, 8027, 8028 | `G::Empty conversion` | `let out: G::Empty = G::IntoElement::into_element(value);` |
| T2-041 | 6164, 6165, 6166, 8187, 8188, 8189 | `G::Empty associated type` | `let _: <G::Empty as G::IntoElement>::Element = value;` |
| T2-042 | 5837, 5838, 5839, 7858, 7859, 7860 | `G::ImageCacheElement IntoElement bound` | `require_into::<G::ImageCacheElement>();` |
| T2-043 | 6008, 6009, 8029, 8030 | `G::ImageCacheElement type erasure` | `let value: G::ImageCacheElement = input; let _: G::AnyElement = value.into_any_element();` |
| T2-044 | 6010, 6011, 6012, 8031, 8032, 8033 | `G::ImageCacheElement conversion` | `let out: G::ImageCacheElement = G::IntoElement::into_element(value);` |
| T2-045 | 6167, 6168, 6169, 8190, 8191, 8192 | `G::ImageCacheElement associated type` | `let _: <G::ImageCacheElement as G::IntoElement>::Element = value;` |
| T2-046 | 5840, 5841, 5842, 7861, 7862, 7863 | `G::Img IntoElement bound` | `require_into::<G::Img>();` |
| T2-047 | 6013, 6014, 8034, 8035 | `G::Img type erasure` | `let value: G::Img = input; let _: G::AnyElement = value.into_any_element();` |
| T2-048 | 6015, 6016, 6017, 8036, 8037, 8038 | `G::Img conversion` | `let out: G::Img = G::IntoElement::into_element(value);` |
| T2-049 | 6170, 6171, 6172, 8193, 8194, 8195 | `G::Img associated type` | `let _: <G::Img as G::IntoElement>::Element = value;` |
| T2-050 | 5843, 5844, 5845, 7864, 7865, 7866 | `G::InteractiveText IntoElement bound` | `require_into::<G::InteractiveText>();` |
| T2-051 | 6018, 6019, 8039, 8040 | `G::InteractiveText type erasure` | `let value: G::InteractiveText = input; let _: G::AnyElement = value.into_any_element();` |
| T2-052 | 6020, 6021, 6022, 8041, 8042, 8043 | `G::InteractiveText conversion` | `let out: G::InteractiveText = G::IntoElement::into_element(value);` |
| T2-053 | 6173, 6174, 6175, 8196, 8197, 8198 | `G::InteractiveText associated type` | `let _: <G::InteractiveText as G::IntoElement>::Element = value;` |
| T2-054 | 5846, 5847, 5848, 7867, 7868, 7869 | `G::List IntoElement bound` | `require_into::<G::List>();` |
| T2-055 | 6023, 6024, 8044, 8045 | `G::List type erasure` | `let value: G::List = input; let _: G::AnyElement = value.into_any_element();` |
| T2-056 | 6025, 6026, 6027, 8046, 8047, 8048 | `G::List conversion` | `let out: G::List = G::IntoElement::into_element(value);` |
| T2-057 | 6176, 6177, 6178, 8199, 8200, 8201 | `G::List associated type` | `let _: <G::List as G::IntoElement>::Element = value;` |
| T2-058 | 5864, 5865, 7885, 7886 | `G::SharedString IntoElement bound` | `require_into::<G::SharedString>();` |
| T2-059 | 6118, 6119, 8141, 8142 | `G::SharedString type erasure` | `let value: G::SharedString = input; let _: G::AnyElement = value.into_any_element();` |
| T2-060 | 6120, 6121, 8143, 8144 | `G::SharedString conversion` | `let out: G::SharedString = G::IntoElement::into_element(value);` |
| T2-061 | 6213, 6214, 8236, 8237 | `G::SharedString associated type` | `let _: <G::SharedString as G::IntoElement>::Element = value;` |
| T2-062 | 5871, 5872, 5873, 7892, 7893, 7894 | `G::SpringAnimationElement<E> IntoElement bound` | `require_into::<G::SpringAnimationElement<E>>();` |
| T2-063 | 6082, 6083, 8103, 8104 | `G::SpringAnimationElement<E> type erasure` | `let value: G::SpringAnimationElement<E> = input; let _: G::AnyElement = value.into_any_element();` |
| T2-064 | 6084, 6085, 6086, 8105, 8106, 8107 | `G::SpringAnimationElement<E> conversion` | `let out: G::SpringAnimationElement<E> = G::IntoElement::into_element(value);` |
| T2-065 | 6192, 6193, 6194, 8215, 8216, 8217 | `G::SpringAnimationElement<E> associated type` | `let _: <G::SpringAnimationElement<E> as G::IntoElement>::Element = value;` |
| T2-066 | 5874, 5875, 5876, 7895, 7896, 7897 | `G::Stateful<E> IntoElement bound` | `require_into::<G::Stateful<E>>();` |
| T2-067 | 6087, 6088, 8108, 8109 | `G::Stateful<E> type erasure` | `let value: G::Stateful<E> = input; let _: G::AnyElement = value.into_any_element();` |
| T2-068 | 6089, 6090, 6091, 8110, 8111, 8112 | `G::Stateful<E> conversion` | `let out: G::Stateful<E> = G::IntoElement::into_element(value);` |
| T2-069 | 6195, 6196, 6197, 8218, 8219, 8220 | `G::Stateful<E> associated type` | `let _: <G::Stateful<E> as G::IntoElement>::Element = value;` |
| T2-070 | 5849, 5850, 5851, 7870, 7871, 7872 | `G::StyledText IntoElement bound` | `require_into::<G::StyledText>();` |
| T2-071 | 6092, 6093, 8113, 8114 | `G::StyledText type erasure` | `let value: G::StyledText = input; let _: G::AnyElement = value.into_any_element();` |
| T2-072 | 6094, 6095, 6096, 8115, 8116, 8117 | `G::StyledText conversion` | `let out: G::StyledText = G::IntoElement::into_element(value);` |
| T2-073 | 6198, 6199, 6200, 8221, 8222, 8223 | `G::StyledText associated type` | `let _: <G::StyledText as G::IntoElement>::Element = value;` |
| T2-074 | 5852, 5853, 5854, 7873, 7874, 7875 | `G::Surface IntoElement bound` | `require_into::<G::Surface>();` |
| T2-075 | 6097, 6098, 8118, 8119 | `G::Surface type erasure` | `let value: G::Surface = input; let _: G::AnyElement = value.into_any_element();` |
| T2-076 | 6099, 6100, 6101, 8120, 8121, 8122 | `G::Surface conversion` | `let out: G::Surface = G::IntoElement::into_element(value);` |
| T2-077 | 6201, 6202, 6203, 8224, 8225, 8226 | `G::Surface associated type` | `let _: <G::Surface as G::IntoElement>::Element = value;` |
| T2-078 | 5855, 5856, 5857, 7876, 7877, 7878 | `G::Svg IntoElement bound` | `require_into::<G::Svg>();` |
| T2-079 | 6102, 6103, 8123, 8124 | `G::Svg type erasure` | `let value: G::Svg = input; let _: G::AnyElement = value.into_any_element();` |
| T2-080 | 6104, 6105, 6106, 8125, 8126, 8127 | `G::Svg conversion` | `let out: G::Svg = G::IntoElement::into_element(value);` |
| T2-081 | 6204, 6205, 6206, 8227, 8228, 8229 | `G::Svg associated type` | `let _: <G::Svg as G::IntoElement>::Element = value;` |
| T2-082 | 5858, 5859, 5860, 7879, 7880, 7881 | `G::Text IntoElement bound` | `require_into::<G::Text>();` |
| T2-083 | 6107, 6108, 8128, 8129 | `G::Text type erasure` | `let value: G::Text = input; let _: G::AnyElement = value.into_any_element();` |
| T2-084 | 6109, 6110, 6111, 8130, 8131, 8132 | `G::Text conversion` | `let out: G::Text = G::IntoElement::into_element(value);` |
| T2-085 | 6207, 6208, 6209, 8230, 8231, 8232 | `G::Text associated type` | `let _: <G::Text as G::IntoElement>::Element = value;` |
| T2-086 | 5861, 5862, 5863, 7882, 7883, 7884 | `G::UniformList IntoElement bound` | `require_into::<G::UniformList>();` |
| T2-087 | 6112, 6113, 8133, 8134 | `G::UniformList type erasure` | `let value: G::UniformList = input; let _: G::AnyElement = value.into_any_element();` |
| T2-088 | 6114, 6115, 6116, 8135, 8136, 8137 | `G::UniformList conversion` | `let out: G::UniformList = G::IntoElement::into_element(value);` |
| T2-089 | 6210, 6211, 6212, 8233, 8234, 8235 | `G::UniformList associated type` | `let _: <G::UniformList as G::IntoElement>::Element = value;` |
| T2-090 | 3042 | `B::Positioner IntoElement bound` | `require_into::<B::Positioner>();` |
| T2-091 | 37 | `B::Positioner conversion` | `let out: B::Positioner = G::IntoElement::into_element(value);` |
| T2-092 | 73 | `B::Positioner associated type` | `let _: <B::Positioner as G::IntoElement>::Element = value;` |
| T2-093 | 3043 | `B::RoundedFrameCover IntoElement bound` | `require_into::<B::RoundedFrameCover>();` |
| T2-094 | 39 | `B::RoundedFrameCover conversion` | `let out: B::RoundedFrameCover = G::IntoElement::into_element(value);` |
| T2-095 | 75 | `B::RoundedFrameCover associated type` | `let _: <B::RoundedFrameCover as G::IntoElement>::Element = value;` |
| T2-096 | 3044 | `B::ScrollBounce IntoElement bound` | `require_into::<B::ScrollBounce>();` |
| T2-097 | 41 | `B::ScrollBounce conversion` | `let out: B::ScrollBounce = G::IntoElement::into_element(value);` |
| T2-098 | 77 | `B::ScrollBounce associated type` | `let _: <B::ScrollBounce as G::IntoElement>::Element = value;` |
| T2-099 | 3059 | `K::scroll::ScrollableMask<H> IntoElement bound` | `require_into::<K::scroll::ScrollableMask<H>>();` |
| T2-100 | 43 | `K::scroll::ScrollableMask<H> conversion` | `let out: K::scroll::ScrollableMask<H> = G::IntoElement::into_element(value);` |
| T2-101 | 79 | `K::scroll::ScrollableMask<H> associated type` | `let _: <K::scroll::ScrollableMask<H> as G::IntoElement>::Element = value;` |
| T2-102 | 3045 | `K::scroll::Scrollbar IntoElement bound` | `require_into::<K::scroll::Scrollbar>();` |
| T2-103 | 45 | `K::scroll::Scrollbar conversion` | `let out: K::scroll::Scrollbar = G::IntoElement::into_element(value);` |
| T2-104 | 81 | `K::scroll::Scrollbar associated type` | `let _: <K::scroll::Scrollbar as G::IntoElement>::Element = value;` |
| T2-105 | 3046 | `B::SelectableText IntoElement bound` | `require_into::<B::SelectableText>();` |
| T2-106 | 47 | `B::SelectableText conversion` | `let out: B::SelectableText = G::IntoElement::into_element(value);` |
| T2-107 | 83 | `B::SelectableText associated type` | `let _: <B::SelectableText as G::IntoElement>::Element = value;` |
| T2-108 | 3047 | `B::TextSelectionLayer IntoElement bound` | `require_into::<B::TextSelectionLayer>();` |
| T2-109 | 49 | `B::TextSelectionLayer conversion` | `let out: B::TextSelectionLayer = G::IntoElement::into_element(value);` |
| T2-110 | 85 | `B::TextSelectionLayer associated type` | `let _: <B::TextSelectionLayer as G::IntoElement>::Element = value;` |
| T2-111 | 3048 | `K::VirtualList IntoElement bound` | `require_into::<K::VirtualList>();` |
| T2-112 | 57 | `K::VirtualList conversion` | `let out: K::VirtualList = G::IntoElement::into_element(value);` |
| T2-113 | 87 | `K::VirtualList associated type` | `let _: <K::VirtualList as G::IntoElement>::Element = value;` |
| T2-114 | 3049 | `K::plot::PlotAppearScope IntoElement bound` | `require_into::<K::plot::PlotAppearScope>();` |
| T2-115 | 61 | `K::plot::PlotAppearScope conversion` | `let out: K::plot::PlotAppearScope = G::IntoElement::into_element(value);` |
| T2-116 | 89 | `K::plot::PlotAppearScope associated type` | `let _: <K::plot::PlotAppearScope as G::IntoElement>::Element = value;` |
| T2-117 | 3060 | `K::plot::PlotElement<P> IntoElement bound` | `require_into::<K::plot::PlotElement<P>>();` |
| T2-118 | 63 | `K::plot::PlotElement<P> conversion` | `let out: K::plot::PlotElement<P> = G::IntoElement::into_element(value);` |
| T2-119 | 91 | `K::plot::PlotElement<P> associated type` | `let _: <K::plot::PlotElement<P> as G::IntoElement>::Element = value;` |
| T2-120 | 3071 | `K::resizable::ResizeHandle<T,E> IntoElement bound` | `require_into::<K::resizable::ResizeHandle<T,E>>();` |
| T2-121 | 3138 | `K::resizable::ResizeHandle<T,E> conversion` | `let out: K::resizable::ResizeHandle<T,E> = G::IntoElement::into_element(value);` |
| T2-122 | 3155 | `K::resizable::ResizeHandle<T,E> associated type` | `let _: <K::resizable::ResizeHandle<T,E> as G::IntoElement>::Element = value;` |
| T2-123 | 4211 | `K::menu::ContextMenu<E> IntoElement bound` | `require_into::<K::menu::ContextMenu<E>>();` |
| T2-124 | 3196 | `K::menu::ContextMenu<E> conversion` | `let out: K::menu::ContextMenu<E> = G::IntoElement::into_element(value);` |
| T2-125 | 3202 | `K::menu::ContextMenu<E> associated type` | `let _: <K::menu::ContextMenu<E> as G::IntoElement>::Element = value;` |
| T2-126 | 4210 | `K::text::TextView IntoElement bound` | `require_into::<K::text::TextView>();` |
| T2-127 | 3198 | `K::text::TextView conversion` | `let out: K::text::TextView = G::IntoElement::into_element(value);` |
| T2-128 | 3204 | `K::text::TextView associated type` | `let _: <K::text::TextView as G::IntoElement>::Element = value;` |
| T2-129 | 3040, 3041 | `B::MotionReveal IntoElement bound` | `require_into::<B::MotionReveal>();` |
| T2-130 | 3136, 3137 | `B::MotionReveal conversion` | `let out: B::MotionReveal = G::IntoElement::into_element(value);` |
| T2-131 | 3153, 3154 | `B::MotionReveal associated type` | `let _: <B::MotionReveal as G::IntoElement>::Element = value;` |
| T2-132 | 3050, 3051 | `B::text::TextView IntoElement bound` | `require_into::<B::text::TextView>();` |
| T2-133 | 3139, 3140 | `B::text::TextView conversion` | `let out: B::text::TextView = G::IntoElement::into_element(value);` |
| T2-134 | 3160, 3161 | `B::text::TextView associated type` | `let _: <B::text::TextView as G::IntoElement>::Element = value;` |

### T3

| Case | Report keys | Use | v0.6.0 fragment |
|---|---|---|---|
| T3-001 | 4237, 6244 | `Center with the old arity` | `let bounds = G::WindowBounds::centered(size, app);` |
| T3-002 | 4237, 6244 | `Store a two-argument function` | `let _: fn(G::Size<G::Pixels>, &G::App) -> G::WindowBounds = G::WindowBounds::centered;` |

### T4

| Case | Report keys | Use | v0.6.0 fragment |
|---|---|---|---|
| T4-001 | 4227, 6234 | `App statement` | `obj.dismiss_system_notification(id);` |
| T4-002 | 4227, 6234 | `App unit result` | `let (): () = obj.dismiss_system_notification(id);` |
| T4-003 | 4227, 6234 | `App function pointer` | `let _: fn(&G::App, &str) = G::App::dismiss_system_notification;` |
| T4-004 | 4233, 6240 | `Platform statement` | `obj.dismiss_system_notification(id);` |
| T4-005 | 4233, 6240 | `Platform unit result` | `let (): () = obj.dismiss_system_notification(id);` |
| T4-006 | 4233, 6240 | `Platform function pointer` | `let _: fn(&P, &str) = P::dismiss_system_notification;` |
| T4-007 | 8138, 8139 | `VisualTestPlatform statement` | `obj.dismiss_system_notification(id);` |
| T4-008 | 8138, 8139 | `VisualTestPlatform unit result` | `let (): () = obj.dismiss_system_notification(id);` |
| T4-009 | 8138, 8139 | `VisualTestPlatform function pointer` | `let _: fn(&G::VisualTestPlatform, &str) = G::VisualTestPlatform::dismiss_system_notification;` |
| T4-010 | 4233, 6240 | `Platform implementor` | `fn dismiss_system_notification(&self, id: &str) { dismiss(id); }` |

### T5

| Case | Report keys | Use | v0.6.0 fragment |
|---|---|---|---|
| T5-001 | 4239, 6246 | `String literal` | `ts.layout_line("sample", size, runs, width)` |
| T5-002 | 4239, 6246 | `Local slice with a non-static lifetime` | `let s = String::from("sample"); ts.layout_line(s.as_str(), size, runs, width)` |
| T5-003 | 4239, 6246 | `Borrow through deref coercion` | `ts.layout_line(&owned_string, size, runs, width)` |
| T5-004 | 4239, 6246 | `Coerce a custom Deref<Target=str>` | `ts.layout_line(&wrapper, size, runs, width)` |
| T5-005 | 4239, 6246 | `Store the old higher-ranked function` | `let _: fn(&G::WindowTextSystem, &str, G::Pixels, &[G::TextRun], Option<G::Pixels>) -> Arc<G::LineLayout> = G::WindowTextSystem::layout_line;` |

### T6

| Case | Report keys | Use | v0.6.0 fragment |
|---|---|---|---|
| T6-001 | 5803, 5804, 7824, 7825 | `Convert a path with Into` | `let _: G::Primitive = scaled.into();` |
| T6-002 | 6080, 6081, 8101, 8102 | `Convert a path with From` | `let p = G::Primitive::from(scaled);` |
| T6-003 | 6134, 8157 | `Construct a path primitive` | `G::Primitive::Path(scaled)` |
| T6-004 | 6134, 8157 | `Match a path primitive` | `if let G::Primitive::Path(p) = prim { let _: G::Path<G::ScaledPixels> = p; }` |
| T6-005 | 6136, 8159 | `Borrow the scene path list` | `let _: &[G::Path<G::ScaledPixels>] = &scene.paths;` |
| T6-006 | 6136, 8159 | `Append a scaled path` | `scene.paths.push(scaled);` |
| T6-007 | 6135, 8158 | `Access the layers field` | `let layers = &scene.layers;` |
| T6-008 | 6135, 8158 | `Move the layers field` | `scene.layers = other.layers;` |
| T6-009 | 5805, 7826 | `Convert Scene into inferred layer content` | `let content = scene.into(); consume_layer_content(content);` |
| T6-010 | 6117, 8140 | `Use From with an inferred destination` | `consume_layer_content(From::from(scene));` |
| T6-011 | 6122, 8145 | `Read sprite.pad` | `let value: u32 = sprite.pad;` |
| T6-012 | 6122, 8145 | `Write sprite.pad` | `sprite.pad = 0u32;` |
| T6-013 | 6122, 8145 | `Initialize sprite.pad` | `G::MonochromeSprite { pad: value, ..old }` |
| T6-014 | 6137, 8160 | `Read shadow.element_bounds` | `let value = shadow.element_bounds;` |
| T6-015 | 6137, 8160 | `Write shadow.element_bounds` | `shadow.element_bounds = value;` |
| T6-016 | 6137, 8160 | `Initialize shadow.element_bounds` | `G::Shadow { element_bounds: value, ..old }` |
| T6-017 | 6138, 8161 | `Read shadow.element_corner_radii` | `let value = shadow.element_corner_radii;` |
| T6-018 | 6138, 8161 | `Write shadow.element_corner_radii` | `shadow.element_corner_radii = value;` |
| T6-019 | 6138, 8161 | `Initialize shadow.element_corner_radii` | `G::Shadow { element_corner_radii: value, ..old }` |
| T6-020 | 6139, 8162 | `Read shadow.inset` | `let value: u32 = shadow.inset;` |
| T6-021 | 6139, 8162 | `Write shadow.inset` | `shadow.inset = 0u32;` |
| T6-022 | 6139, 8162 | `Initialize shadow.inset` | `G::Shadow { inset: value, ..old }` |

### T7

| Case | Report keys | Use | v0.6.0 fragment |
|---|---|---|---|
| T7-001 | 3 | `Base calendar weekday` | `base_calendar.first_day_of_week(chrono::Weekday::Mon)` |
| T7-002 | 5 | `Activate a day` | `cal.activate_date(d, cx)` |
| T7-003 | 7 | `Read one grid` | `let _: Vec<Vec<D>> = cal.days();` |
| T7-004 | 9 | `Read cursor` | `let _: Option<D> = cal.keyboard_cursor();` |
| T7-005 | 11 | `Read several grids` | `let _: Vec<Vec<Vec<D>>> = cal.month_days();` |
| T7-006 | 15 | `Select a day` | `cal.select_date(d)` |
| T7-007 | 17 | `Set cursor` | `cal.set_keyboard_cursor(Some(d), cx);` |
| T7-008 | 19 | `Read today` | `let _: D = cal.today();` |
| T7-009 | 21 | `Read last date` | `let _: Option<D> = date.end();` |
| T7-010 | 23 | `Test membership` | `date.is_active(&d)` |
| T7-011 | 25 | `Test inclusion` | `date.is_in_range(&d)` |
| T7-012 | 27 | `Read first date` | `let _: Option<D> = date.start();` |
| T7-013 | 29 | `Construct matcher by predicate` | `Matcher::custom(\|v: &D\| *v == D::MIN)` |
| T7-014 | 31 | `Construct interval` | `Matcher::interval(Some(d), Some(e))` |
| T7-015 | 33 | `Evaluate matcher` | `matcher.matched(&d)` |
| T7-016 | 35 | `Construct range` | `Matcher::range(Some(d), Some(e))` |
| T7-017 | 51 | `Assign field time` | `field.set_time(time, window, cx);` |
| T7-018 | 53 | `Read field time` | `let _: Time = field.time();` |
| T7-019 | 55 | `Truncate` | `let _: Time = precision.truncate(time);` |
| T7-020 | 3019, 3104 | `Convert pair explicitly` | `Date::from((d,e))` |
| T7-021 | 3019 | `Convert pair implicitly` | `let _: Date = (d,e).into();` |
| T7-022 | 3020, 3105 | `Convert day explicitly` | `Date::from(d)` |
| T7-023 | 3020 | `Convert day implicitly` | `let _: Date = d.into();` |
| T7-024 | 3058 | `Convert predicate` | `let _: Matcher = (\|_: &D\| true).into();` |
| T7-025 | 3141 | `Construct range` | `Date::Range(Some(d), Some(e))` |
| T7-026 | 3141 | `Match range` | `if let Date::Range(Some(a), _) = date { take_day(a); }` |
| T7-027 | 3142 | `Construct selection` | `Date::Single(Some(d))` |
| T7-028 | 3142 | `Match selection` | `if let Date::Single(Some(a)) = date { take_day(a); }` |
| T7-029 | 3143 | `Box predicate` | `Matcher::Custom(Box::new(\|_: &D\| true))` |
| T7-030 | 3143 | `Call boxed predicate` | `if let Matcher::Custom(f) = matcher { f(&d); }` |
| T7-031 | 3144 | `Emit a time` | `TimeFieldEvent::Change(time)` |
| T7-032 | 3144 | `Handle a time change` | `if let TimeFieldEvent::Change(t) = event { let _: Time = t; }` |
| T7-033 | 3172 | `Component calendar weekday` | `calendar.first_day_of_week(chrono::Weekday::Mon)` |
| T7-034 | 3174 | `Default picker time` | `picker.default_time(time)` |
| T7-035 | 3176 | `Configure first day` | `picker.first_day_of_week(weekday)` |
| T7-036 | 3178 | `Update first day` | `picker.set_week_start(weekday, cx);` |
| T7-037 | 3180 | `Read first day` | `let _: chrono::Weekday = picker.week_start();` |
| T7-038 | 3182 | `Range preset` | `DateRangePreset::range("Days", d, e)` |
| T7-039 | 3184 | `Day preset` | `DateRangePreset::single("Day", d)` |
| T7-040 | 3186 | `Read date-time end` | `let _: Option<DT> = dt.end();` |
| T7-041 | 3188 | `Read date-time start` | `let _: Option<DT> = dt.start();` |
| T7-042 | 4207, 4219 | `Convert date-time pair explicitly` | `DateTime::from((a,b))` |
| T7-043 | 4207 | `Convert date-time pair implicitly` | `let _: DateTime = (a,b).into();` |
| T7-044 | 4208, 4220 | `Convert date-time explicitly` | `DateTime::from(a)` |
| T7-045 | 4208 | `Convert date-time implicitly` | `let _: DateTime = a.into();` |
| T7-046 | 4221 | `Construct range preset value` | `DateRangePresetValue::Range(d,e)` |
| T7-047 | 4221 | `Inspect range preset value` | `if let DateRangePresetValue::Range(d,_) = value { take_day(d); }` |
| T7-048 | 4222 | `Construct day preset value` | `DateRangePresetValue::Single(d)` |
| T7-049 | 4222 | `Inspect day preset value` | `if let DateRangePresetValue::Single(d) = value { take_day(d); }` |
| T7-050 | 4223 | `Construct date-time pair` | `DateTime::Range(Some(a),Some(b))` |
| T7-051 | 4223 | `Match date-time pair` | `if let DateTime::Range(Some(t),_) = dt { let _: DT = t; }` |
| T7-052 | 4224 | `Construct date-time` | `DateTime::Single(Some(a))` |
| T7-053 | 4224 | `Match date-time` | `if let DateTime::Single(Some(t)) = dt { let _: DT = t; }` |
| T7-054 | 27, 3141, 3142 | `Handle selected date` | `if let CalendarEvent::Selected(v) = event { let _: Option<D> = v.start(); }` |
| T7-055 | 3058 | `Calendar predicate builder` | `cal.disabled_matcher(\|_: &D\| false)` |
| T7-056 | 3058 | `Calendar predicate setter` | `cal.set_disabled_matcher(\|_: &D\| false, window, cx);` |
| T7-057 | 3058 | `Picker predicate builder` | `picker.disabled_matcher(\|_: &D\| false)` |
| T7-058 | 3188, 4223, 4224 | `Handle a picker event` | `if let DatePickerEvent::Change(v) = event { let _: Option<DT> = v.start(); }` |
| T7-059 | 3019 | `cal date setter (d,e)` | `cal.set_date((d,e), window, cx);` |
| T7-060 | 3019 | `picker date setter (d,e)` | `picker.set_date((d,e), window, cx);` |
| T7-061 | 3020 | `cal date setter d` | `cal.set_date(d, window, cx);` |
| T7-062 | 3020 | `picker date setter d` | `picker.set_date(d, window, cx);` |
| T7-063 | 4207 | `Date-time setter (a,b)` | `picker.set_date_time((a,b), window, cx);` |
| T7-064 | 4207 | `Date-time preset (a,b)` | `DateRangePreset::date_time("When", (a,b))` |
| T7-065 | 4208 | `Date-time setter a` | `picker.set_date_time(a, window, cx);` |
| T7-066 | 4208 | `Date-time preset a` | `DateRangePreset::date_time("When", a)` |
| T7-067 | 27 | `Read selection from picker state` | `let _: Option<D> = picker.date().start();` |
| T7-068 | 3188 | `Read date-time from picker state` | `let _: Option<DT> = picker.date_time().start();` |
| T7-069 | 27 | `Convert date-time back to a date` | `let _: Option<D> = dt.date().start();` |
| T7-070 | 3188, 4223, 4224 | `Inspect a date-time preset` | `if let DateRangePresetValue::DateTime(t) = value { let _: Option<DT> = t.start(); }` |

### T8

| Case | Report keys | Use | v0.6.0 fragment |
|---|---|---|---|
| T8-001 | 3026 | `K::slider::SliderState Send bound` | `fn check<T: Send>() {} check::<K::slider::SliderState>();` |
| T8-002 | 3026 | `K::slider::SliderState Send use` | `std::thread::scope(\|s\| { s.spawn(move \|\| drop(value)); });` |
| T8-003 | 3030 | `K::slider::SliderState Sync bound` | `fn check<T: Sync>() {} check::<K::slider::SliderState>();` |
| T8-004 | 3030 | `K::slider::SliderState Sync use` | `std::thread::scope(\|s\| { s.spawn(\|\| { inspect(&value); }); });` |
| T8-005 | 3036 | `K::slider::SliderState RefUnwindSafe bound` | `fn check<T: RefUnwindSafe>() {} check::<K::slider::SliderState>();` |
| T8-006 | 3036 | `K::slider::SliderState RefUnwindSafe use` | `std::panic::catch_unwind(\|\| inspect(&value))` |
| T8-007 | 3037 | `K::slider::SliderState UnwindSafe bound` | `fn check<T: UnwindSafe>() {} check::<K::slider::SliderState>();` |
| T8-008 | 3037 | `K::slider::SliderState UnwindSafe use` | `std::panic::catch_unwind(move \|\| drop(value))` |
| T8-009 | 4212 | `K::sidebar::SidebarGroup<E> Send bound` | `fn check<T: Send>() {} check::<K::sidebar::SidebarGroup<E>>();` |
| T8-010 | 4212 | `K::sidebar::SidebarGroup<E> Send use` | `std::thread::scope(\|s\| { s.spawn(move \|\| drop(value)); });` |
| T8-011 | 4213 | `K::sidebar::SidebarGroup<E> Sync bound` | `fn check<T: Sync>() {} check::<K::sidebar::SidebarGroup<E>>();` |
| T8-012 | 4213 | `K::sidebar::SidebarGroup<E> Sync use` | `std::thread::scope(\|s\| { s.spawn(\|\| { inspect(&value); }); });` |
| T8-013 | 4214 | `K::sidebar::SidebarGroup<E> RefUnwindSafe bound` | `fn check<T: RefUnwindSafe>() {} check::<K::sidebar::SidebarGroup<E>>();` |
| T8-014 | 4214 | `K::sidebar::SidebarGroup<E> RefUnwindSafe use` | `std::panic::catch_unwind(\|\| inspect(&value))` |
| T8-015 | 4215 | `K::sidebar::SidebarGroup<E> UnwindSafe bound` | `fn check<T: UnwindSafe>() {} check::<K::sidebar::SidebarGroup<E>>();` |
| T8-016 | 4215 | `K::sidebar::SidebarGroup<E> UnwindSafe use` | `std::panic::catch_unwind(move \|\| drop(value))` |
| T8-017 | 4209 | `Highlighter Freeze metadata` | `fn take(_: K::highlighter::SyntaxHighlighter) {}` |
| T8-018 | 4216 | `Chart conditional Freeze metadata` | `fn take(_: K::chart::CandlestickChart<T,X,Y>) {}` |
| T8-019 | 4217 | `Chart conditional Unpin bound` | `require_unpin::<K::chart::CandlestickChart<T,X,Y>>();` |
| T8-020 | 4217 | `Obtain a mutable pinned chart` | `let _ = std::pin::Pin::new(&mut chart);` |
| T8-021 | 4218 | `Chart conditional UnsafeUnpin metadata` | `fn take(_: K::chart::CandlestickChart<T,X,Y>) {}` |

### T9

| Case | Report keys | Use | v0.6.0 fragment |
|---|---|---|---|
| T9-001 | 13 | `Direction query` | `let rtl = cal.right_to_left();` |
| T9-002 | 59 | `Path cache callback` | `cache.get(key, offset, \|\| -> Option<G::Path<G::Pixels>> { Some(path) })` |
| T9-003 | 59 | `Path cache result` | `let _: Option<G::Path<G::Pixels>> = cache.get(key, offset, make);` |
| T9-004 | 65 | `Polygon result` | `let _: Option<G::Path<G::Pixels>> = K::plot::polygon(points, &bounds);` |
| T9-005 | 67 | `Sankey result` | `let _: Option<G::Path<G::Pixels>> = K::plot::shape::sankey_link_path(&src,&dst,&link,width,offset);` |
| T9-006 | 3190 | `Unconstrained alert description` | `fn describe<E: G::IntoElement>(alert: AlertDialog, label: E) -> AlertDialog { alert.description(label) }` |
| T9-007 | 3192 | `Unconstrained alert title` | `fn title<E: G::IntoElement>(alert: AlertDialog, label: E) -> AlertDialog { alert.title(label) }` |
| T9-008 | 3194 | `Unconstrained dialog title` | `fn title<E: G::IntoElement>(dialog: Dialog, label: E) -> Dialog { dialog.title(label) }` |
| T9-009 | 3200 | `Type the context in a menu callback` | `tree.context_menu(\|_,_,menu,_,_: &mut G::Context<K::tree::TreeState>\| menu)` |
| T9-010 | 3200 | `Use the tree entity from inferred context` | `tree.context_menu(\|_,_,menu,_,cx\| { let _: G::Entity<K::tree::TreeState> = cx.entity(); menu })` |
| T9-011 | 3156, 3157 | `InputMode create extras` | `let _: <K::input::InputMode as K::input::InputModeKind>::Extras = ();` |
| T9-012 | 3156, 3157 | `InputMode require unit` | `fn take(x: <K::input::InputMode as K::input::InputModeKind>::Extras) { let _: () = x; }` |
| T9-013 | 3158, 3159 | `TextareaMode create extras` | `let _: <K::input::TextareaMode as K::input::InputModeKind>::Extras = ();` |
| T9-014 | 3158, 3159 | `TextareaMode require unit` | `fn take(x: <K::input::TextareaMode as K::input::InputModeKind>::Extras) { let _: () = x; }` |

### UNTHEMED

| Case | Report keys | Use | v0.6.0 fragment |
|---|---|---|---|
| UNTHEMED-001 | 3027 | `B::text::TextViewPrepaintState Send bound` | `fn check<T: Send>() {} check::<B::text::TextViewPrepaintState>();` |
| UNTHEMED-002 | 3027 | `B::text::TextViewPrepaintState Send use` | `std::thread::scope(\|s\| { s.spawn(move \|\| drop(value)); });` |
| UNTHEMED-003 | 3031 | `B::text::TextViewPrepaintState Sync bound` | `fn check<T: Sync>() {} check::<B::text::TextViewPrepaintState>();` |
| UNTHEMED-004 | 3031 | `B::text::TextViewPrepaintState Sync use` | `std::thread::scope(\|s\| { s.spawn(\|\| { inspect(&value); }); });` |
| UNTHEMED-005 | 69 | `Name the root Editor` | `let _: B::Editor = editor;` |
| UNTHEMED-006 | 71 | `Name the input Editor` | `let _: B::input::Editor = editor;` |
| UNTHEMED-007 | 3021 | `CalendarState Freeze metadata` | `fn take(_: B::CalendarState) {}` |
| UNTHEMED-008 | 3088 | `RopeLines iteration extension` | `fn take(x: B::input::RopeLines<'_>) { let _ = itertools::Itertools::collect_vec(x); }` |
| UNTHEMED-009 | 3089 | `Matcher iteration extension` | `fn take(x: B::input::SearchMatcher) { let _ = itertools::Itertools::collect_vec(x); }` |
| UNTHEMED-010 | 4229, 6236 | `Default font features` | `let _: G::FontFeatures = G::FontFeatures::default();` |
| UNTHEMED-011 | 3015, 3016 | `B::Editor !RefUnwindSafe metadata` | `let _: &B::Editor = &value;` |
| UNTHEMED-012 | 3017, 3018 | `B::Editor !UnwindSafe metadata` | `let _: &B::Editor = &value;` |
| UNTHEMED-013 | 3022, 3023 | `B::Editor Freeze metadata` | `let _: &B::Editor = &value;` |
| UNTHEMED-014 | 3024, 3025 | `B::Editor Send bound` | `fn check<V: Send>() {} check::<B::Editor>();` |
| UNTHEMED-015 | 3028, 3029 | `B::Editor Sync bound` | `fn check<V: Sync>() {} check::<B::Editor>();` |
| UNTHEMED-016 | 3032, 3033 | `B::Editor Unpin bound` | `fn check<V: Unpin>() {} check::<B::Editor>();` |
| UNTHEMED-017 | 3034, 3035 | `B::Editor UnsafeUnpin metadata` | `let _: &B::Editor = &value;` |
| UNTHEMED-018 | 3038, 3039 | `B::Editor G::IntoElement bound` | `fn check<V: G::IntoElement>() {} check::<B::Editor>();` |
| UNTHEMED-019 | 3052, 3053 | `B::Editor G::RenderOnce bound` | `fn check<V: G::RenderOnce>() {} check::<B::Editor>();` |
| UNTHEMED-020 | 3054, 3055 | `B::Editor G::AnimationExt bound` | `fn check<V: G::AnimationExt>() {} check::<B::Editor>();` |
| UNTHEMED-021 | 3056, 3057 | `B::Editor B::TestTextExt bound` | `fn check<V: B::TestTextExt>() {} check::<B::Editor>();` |
| UNTHEMED-022 | 3061, 3062 | `B::Editor CastableFrom<ST, Initialized, Initialized> metadata` | `let _: &B::Editor = &value;` |
| UNTHEMED-023 | 3063, 3064 | `B::Editor CastableFrom<ST, Uninit, Uninit> metadata` | `let _: &B::Editor = &value;` |
| UNTHEMED-024 | 3065, 3066 | `B::Editor Into<U> bound` | `fn check<V: Into<B::Editor>>() {} check::<B::Editor>();` |
| UNTHEMED-025 | 3067, 3068 | `B::Editor TryFrom<U> bound` | `fn check<V: TryFrom<B::Editor>>() {} check::<B::Editor>();` |
| UNTHEMED-026 | 3069, 3070 | `B::Editor TryInto<U> bound` | `fn check<V: TryInto<B::Editor>>() {} check::<B::Editor>();` |
| UNTHEMED-027 | 3072, 3073 | `B::Editor Any bound` | `fn check<V: Any>() {} check::<B::Editor>();` |
| UNTHEMED-028 | 3074, 3075 | `B::Editor Borrow<T> bound` | `fn check<V: Borrow<B::Editor>>() {} check::<B::Editor>();` |
| UNTHEMED-029 | 3076, 3077 | `B::Editor BorrowMut<T> bound` | `fn check<V: BorrowMut<B::Editor>>() {} check::<B::Editor>();` |
| UNTHEMED-030 | 3078, 3079 | `B::Editor From<T> bound` | `fn check<V: From<B::Editor>>() {} check::<B::Editor>();` |
| UNTHEMED-031 | 3080, 3081 | `B::Editor crossbeam_epoch::Pointable bound` | `fn check<V: crossbeam_epoch::Pointable>() {} check::<B::Editor>();` |
| UNTHEMED-032 | 3082, 3083 | `B::Editor either::IntoEither bound` | `fn check<V: either::IntoEither>() {} check::<B::Editor>();` |
| UNTHEMED-033 | 3084, 3085 | `B::Editor G::prelude::FluentBuilder bound` | `fn check<V: G::prelude::FluentBuilder>() {} check::<B::Editor>();` |
| UNTHEMED-034 | 3086, 3087 | `B::Editor G::View bound` | `fn check<V: G::View>() {} check::<B::Editor>();` |
| UNTHEMED-035 | 3090, 3091 | `B::Editor objc2::rc::autorelease::AutoreleaseSafe metadata` | `let _: &B::Editor = &value;` |
| UNTHEMED-036 | 3092, 3093 | `B::Editor tracing::Instrument bound` | `fn check<V: tracing::Instrument>() {} check::<B::Editor>();` |
| UNTHEMED-037 | 3094, 3095 | `B::Editor tracing::instrument::WithSubscriber bound` | `fn check<V: tracing::instrument::WithSubscriber>() {} check::<B::Editor>();` |
| UNTHEMED-038 | 3096, 3097 | `B::Editor yoke::erased::ErasedDestructor metadata` | `let _: &B::Editor = &value;` |
| UNTHEMED-039 | 3098, 3099 | `B::Editor Read<Exclusive, BecauseExclusive> metadata` | `let _: &B::Editor = &value;` |
| UNTHEMED-040 | 3100, 3101 | `B::Editor ppv_lite86::types::VZip<V> metadata` | `let _: &B::Editor = &value;` |
| UNTHEMED-041 | 3102, 3103 | `B::Editor ALIGN` | `<B::Editor as Pointable>::ALIGN` |
| UNTHEMED-042 | 3106, 3107 | `B::Editor borrow` | `let _: &B::Editor = Borrow::borrow(&value);` |
| UNTHEMED-043 | 3108, 3109 | `B::Editor borrow_mut` | `let _: &mut B::Editor = BorrowMut::borrow_mut(&mut value);` |
| UNTHEMED-044 | 3110, 3111 | `B::Editor entity_id` | `value.entity_id()` |
| UNTHEMED-045 | 3112, 3113 | `B::Editor from` | `<B::Editor>::from(value)` |
| UNTHEMED-046 | 3114, 3115 | `B::Editor into` | `let _: B::Editor = value.into();` |
| UNTHEMED-047 | 3116, 3117 | `B::Editor into_any_element` | `value.into_any_element()` |
| UNTHEMED-048 | 3118, 3119 | `B::Editor into_element` | `value.into_element()` |
| UNTHEMED-049 | 3120, 3121, 3122, 3123 | `B::Editor RenderOnce rendering` | `G::RenderOnce::render(value, window, app)` |
| UNTHEMED-050 | 3120, 3121, 3122, 3123 | `B::Editor View rendering` | `G::View::render(value, window, app)` |
| UNTHEMED-051 | 3124, 3125 | `B::Editor test_alt_text` | `value.test_alt_text("alt")` |
| UNTHEMED-052 | 3126, 3127 | `B::Editor test_text` | `value.test_text("label")` |
| UNTHEMED-053 | 3128, 3129 | `B::Editor try_from` | `<B::Editor>::try_from(value)` |
| UNTHEMED-054 | 3130, 3131 | `B::Editor try_into` | `let _: Result<B::Editor,_> = value.try_into();` |
| UNTHEMED-055 | 3132, 3133 | `B::Editor type_id` | `Any::type_id(&value)` |
| UNTHEMED-056 | 3134, 3135 | `B::Editor vzip` | `let out: V = value.vzip();` |
| UNTHEMED-057 | 3145, 3146 | `B::Editor G::IntoElement projection` | `type Output = <B::Editor as G::IntoElement>::Element;` |
| UNTHEMED-058 | 3147, 3148 | `B::Editor TryInto<@> projection` | `type Output = <B::Editor as TryInto<B::Editor>>::Error;` |
| UNTHEMED-059 | 3149, 3150 | `B::Editor TryFrom<@> projection` | `type Output = <B::Editor as TryFrom<B::Editor>>::Error;` |
| UNTHEMED-060 | 3151, 3152 | `B::Editor Pointable projection` | `type Output = <B::Editor as Pointable>::Init;` |
| UNTHEMED-061 | 3162, 3163 | `B::Editor deref` | `unsafe { <B::Editor as Pointable>::deref(ptr) }` |
| UNTHEMED-062 | 3164, 3165 | `B::Editor deref_mut` | `unsafe { <B::Editor as Pointable>::deref_mut(ptr) }` |
| UNTHEMED-063 | 3166, 3167 | `B::Editor drop` | `unsafe { <B::Editor as Pointable>::drop(ptr) }` |
| UNTHEMED-064 | 3168, 3169 | `B::Editor init` | `unsafe { <B::Editor as Pointable>::init(value) }` |

## Addition groups

All 430 groups are **OPEN** pending ticket 2. Base has 145 groups, Component 207 and Fast 78 across both configurations. Group IDs select exact TSV rows in `addition_group`. The counts below use occurrence multiplicity. Group by reported receiver after the impl’s `for` or the declaring path for members. Kit uses the first capitalized receiver with its module, otherwise the enclosing module or explicit module declaration. External and generic receivers retain their own groups. Fast uses the first root segment, with generic T separate. Default and test support share Fast group IDs. This grouping makes no claim about cause.

| Group | Module or receiver | Base | Component | Fast default | Fast test support |
|---|---|---:|---:|---:|---:|
| A001 | `Anchored` | 0 | 0 | 3 | 3 |
| A002 | `Animation` | 0 | 0 | 2 | 2 |
| A003 | `AnimationElement` | 0 | 0 | 3 | 3 |
| A004 | `AnyElement` | 0 | 0 | 3 | 3 |
| A005 | `App` | 0 | 0 | 5 | 5 |
| A006 | `BackendWrappedRow` | 0 | 0 | 2 | 2 |
| A007 | `Bounds` | 0 | 0 | 1 | 1 |
| A008 | `Canvas` | 0 | 0 | 3 | 3 |
| A009 | `ClusterAffinity` | 0 | 0 | 64 | 64 |
| A010 | `ContainerQuery` | 0 | 0 | 3 | 3 |
| A011 | `CursorStyle` | 0 | 0 | 3 | 3 |
| A012 | `CursorStyleIter` | 0 | 0 | 71 | 72 |
| A013 | `Deferred` | 0 | 0 | 3 | 3 |
| A014 | `Div` | 0 | 0 | 3 | 3 |
| A015 | `Easing` | 0 | 0 | 70 | 70 |
| A016 | `Empty` | 0 | 0 | 3 | 3 |
| A017 | `FillOptions` | 0 | 0 | 61 | 61 |
| A018 | `FocusHandle` | 0 | 0 | 1 | 1 |
| A019 | `GraphicalEnvironment` | 0 | 0 | 1 | 1 |
| A020 | `HeadlessAppContext` | 0 | 0 | 0 | 1 |
| A021 | `ImageCacheElement` | 0 | 0 | 3 | 3 |
| A022 | `Img` | 0 | 0 | 3 | 3 |
| A023 | `InteractiveText` | 0 | 0 | 3 | 3 |
| A024 | `IntoElement (generic T)` | 0 | 0 | 8 | 8 |
| A025 | `LAYER_TILE_TEXTURE_BASE` | 0 | 0 | 1 | 1 |
| A026 | `LayerContent` | 0 | 0 | 63 | 63 |
| A027 | `LayerFrame` | 0 | 0 | 60 | 60 |
| A028 | `LayerKey` | 0 | 0 | 64 | 64 |
| A029 | `LineCap` | 0 | 0 | 1 | 1 |
| A030 | `LineJoin` | 0 | 0 | 1 | 1 |
| A031 | `LineLayout` | 0 | 0 | 3 | 3 |
| A032 | `List` | 0 | 0 | 3 | 3 |
| A033 | `MonochromeSprite` | 0 | 0 | 1 | 1 |
| A034 | `NativeView` | 0 | 0 | 82 | 82 |
| A035 | `NativeViewId` | 0 | 0 | 64 | 66 |
| A036 | `PaddedBool32` | 0 | 0 | 2 | 2 |
| A037 | `PaintNativeView` | 0 | 0 | 60 | 60 |
| A038 | `PaintedPath` | 0 | 0 | 59 | 59 |
| A039 | `Path` | 0 | 0 | 52 | 52 |
| A040 | `PathCurve` | 0 | 0 | 63 | 63 |
| A041 | `PathPaint` | 0 | 0 | 59 | 59 |
| A042 | `PathStyle` | 0 | 0 | 2 | 2 |
| A043 | `PathTile` | 0 | 0 | 66 | 66 |
| A044 | `Platform` | 0 | 0 | 3 | 3 |
| A045 | `PlatformWindow` | 0 | 0 | 7 | 7 |
| A046 | `Primitive` | 0 | 0 | 10 | 10 |
| A047 | `PrimitiveBatch` | 0 | 0 | 1 | 1 |
| A048 | `ScaledPixels` | 0 | 0 | 7 | 7 |
| A049 | `Scene` | 0 | 0 | 3 | 3 |
| A050 | `SceneLayers` | 0 | 0 | 47 | 47 |
| A051 | `Shadow` | 0 | 0 | 3 | 3 |
| A052 | `SpringAnimationElement` | 0 | 0 | 3 | 3 |
| A053 | `SpriteAnimationId` | 0 | 0 | 67 | 67 |
| A054 | `Stateful` | 0 | 0 | 3 | 3 |
| A055 | `StrokeOptions` | 0 | 0 | 64 | 64 |
| A056 | `StyledText` | 0 | 0 | 3 | 3 |
| A057 | `Surface` | 0 | 0 | 3 | 3 |
| A058 | `Svg` | 0 | 0 | 4 | 4 |
| A059 | `SvgRenderer` | 0 | 0 | 1 | 1 |
| A060 | `SvgTextFont` | 0 | 0 | 58 | 58 |
| A061 | `TestAppContext` | 0 | 0 | 0 | 2 |
| A062 | `Text` | 0 | 0 | 3 | 3 |
| A063 | `TileCoord` | 0 | 0 | 74 | 74 |
| A064 | `TimedTransformation` | 0 | 0 | 73 | 73 |
| A065 | `Transformation` | 0 | 0 | 2 | 2 |
| A066 | `UniformList` | 0 | 0 | 3 | 3 |
| A067 | `VisualSide` | 0 | 0 | 64 | 64 |
| A068 | `VisualTestPlatform` | 0 | 0 | 0 | 8 |
| A069 | `Window` | 0 | 0 | 4 | 4 |
| A070 | `WrappedGlyphCluster` | 0 | 0 | 2 | 2 |
| A071 | `WrappedLineLayout` | 0 | 0 | 3 | 3 |
| A072 | `decode_layer_tile` | 0 | 0 | 1 | 1 |
| A073 | `heartbeat` | 0 | 0 | 1 | 1 |
| A074 | `layer_tile_id` | 0 | 0 | 1 | 1 |
| A075 | `layer_tile_texture_id` | 0 | 0 | 1 | 1 |
| A076 | `painted_path_key` | 0 | 0 | 1 | 1 |
| A077 | `quad_depth` | 0 | 0 | 1 | 1 |
| A078 | `quad_depth_scale` | 0 | 0 | 1 | 1 |
| A079 | `()` | 5 | 0 | 0 | 0 |
| A080 | `T` | 17 | 0 | 0 | 0 |
| A081 | `gpui_base` | 2 | 0 | 0 | 0 |
| A082 | `gpui_base::Accordion` | 17 | 0 | 0 | 0 |
| A083 | `gpui_base::AccordionHeader` | 17 | 0 | 0 | 0 |
| A084 | `gpui_base::AccordionItem` | 17 | 0 | 0 | 0 |
| A085 | `gpui_base::AccordionPanel` | 17 | 0 | 0 | 0 |
| A086 | `gpui_base::AccordionTrigger` | 17 | 0 | 0 | 0 |
| A087 | `gpui_base::AlertDialog` | 17 | 0 | 0 | 0 |
| A088 | `gpui_base::AlertDialogAction` | 17 | 0 | 0 | 0 |
| A089 | `gpui_base::AlertDialogBackdrop` | 17 | 0 | 0 | 0 |
| A090 | `gpui_base::AlertDialogCancel` | 17 | 0 | 0 | 0 |
| A091 | `gpui_base::AlertDialogClose` | 17 | 0 | 0 | 0 |
| A092 | `gpui_base::AlertDialogDescription` | 17 | 0 | 0 | 0 |
| A093 | `gpui_base::AlertDialogPopup` | 17 | 0 | 0 | 0 |
| A094 | `gpui_base::AlertDialogTitle` | 17 | 0 | 0 | 0 |
| A095 | `gpui_base::Avatar` | 16 | 0 | 0 | 0 |
| A096 | `gpui_base::AvatarFallback` | 17 | 0 | 0 | 0 |
| A097 | `gpui_base::AvatarImage` | 16 | 0 | 0 | 0 |
| A098 | `gpui_base::Button` | 22 | 0 | 0 | 0 |
| A099 | `gpui_base::Calendar` | 16 | 0 | 0 | 0 |
| A100 | `gpui_base::CalendarItem` | 17 | 0 | 0 | 0 |
| A101 | `gpui_base::CalendarState` | 3 | 0 | 0 | 0 |
| A102 | `gpui_base::Checkbox` | 17 | 0 | 0 | 0 |
| A103 | `gpui_base::CheckboxIndicator` | 17 | 0 | 0 | 0 |
| A104 | `gpui_base::Collapsible` | 17 | 0 | 0 | 0 |
| A105 | `gpui_base::ColorPicker` | 17 | 0 | 0 | 0 |
| A106 | `gpui_base::ColorSwatch` | 17 | 0 | 0 | 0 |
| A107 | `gpui_base::Combobox` | 17 | 0 | 0 | 0 |
| A108 | `gpui_base::Date` | 6 | 0 | 0 | 0 |
| A109 | `gpui_base::DatePicker` | 17 | 0 | 0 | 0 |
| A110 | `gpui_base::Dialog` | 17 | 0 | 0 | 0 |
| A111 | `gpui_base::DialogBackdrop` | 17 | 0 | 0 | 0 |
| A112 | `gpui_base::DialogClose` | 17 | 0 | 0 | 0 |
| A113 | `gpui_base::DialogDescription` | 17 | 0 | 0 | 0 |
| A114 | `gpui_base::DialogPopup` | 17 | 0 | 0 | 0 |
| A115 | `gpui_base::DialogTitle` | 17 | 0 | 0 | 0 |
| A116 | `gpui_base::Editor` | 102 | 0 | 0 | 0 |
| A117 | `gpui_base::ElementExt` | 1 | 0 | 0 | 0 |
| A118 | `gpui_base::GridItem` | 34 | 0 | 0 | 0 |
| A119 | `gpui_base::GridLayout` | 32 | 0 | 0 | 0 |
| A120 | `gpui_base::HoverCard` | 16 | 0 | 0 | 0 |
| A121 | `gpui_base::InputBase` | 34 | 0 | 0 | 0 |
| A122 | `gpui_base::LayoutDirection` | 75 | 0 | 0 | 0 |
| A123 | `gpui_base::Link` | 17 | 0 | 0 | 0 |
| A124 | `gpui_base::LogicalStyledExt` | 16 | 0 | 0 | 0 |
| A125 | `gpui_base::Matcher` | 2 | 0 | 0 | 0 |
| A126 | `gpui_base::MotionReveal` | 6 | 0 | 0 | 0 |
| A127 | `gpui_base::NavPage` | 16 | 0 | 0 | 0 |
| A128 | `gpui_base::NavStack` | 16 | 0 | 0 | 0 |
| A129 | `gpui_base::NumberInput` | 18 | 0 | 0 | 0 |
| A130 | `gpui_base::NumberInputText` | 17 | 0 | 0 | 0 |
| A131 | `gpui_base::OtpInput` | 17 | 0 | 0 | 0 |
| A132 | `gpui_base::Pagination` | 17 | 0 | 0 | 0 |
| A133 | `gpui_base::Popover` | 17 | 0 | 0 | 0 |
| A134 | `gpui_base::Popup` | 17 | 0 | 0 | 0 |
| A135 | `gpui_base::Positioner` | 3 | 0 | 0 | 0 |
| A136 | `gpui_base::Progress` | 17 | 0 | 0 | 0 |
| A137 | `gpui_base::ProgressIndicator` | 17 | 0 | 0 | 0 |
| A138 | `gpui_base::ProgressTrack` | 17 | 0 | 0 | 0 |
| A139 | `gpui_base::Radio` | 17 | 0 | 0 | 0 |
| A140 | `gpui_base::RadioGroup` | 17 | 0 | 0 | 0 |
| A141 | `gpui_base::ReduceMotionPreference` | 68 | 0 | 0 | 0 |
| A142 | `gpui_base::ResizablePanel` | 17 | 0 | 0 | 0 |
| A143 | `gpui_base::ResizableState` | 1 | 0 | 0 | 0 |
| A144 | `gpui_base::ResizeHandle` | 6 | 0 | 0 | 0 |
| A145 | `gpui_base::Root` | 16 | 0 | 0 | 0 |
| A146 | `gpui_base::RootPlugin` | 1 | 0 | 0 | 0 |
| A147 | `gpui_base::RoundedFrameCover` | 1 | 0 | 0 | 0 |
| A148 | `gpui_base::ScrollBounce` | 1 | 0 | 0 | 0 |
| A149 | `gpui_base::ScrollableMask` | 1 | 0 | 0 | 0 |
| A150 | `gpui_base::Scrollbar` | 2 | 0 | 0 | 0 |
| A151 | `gpui_base::ScrollbarPlacement` | 72 | 0 | 0 | 0 |
| A152 | `gpui_base::Select` | 17 | 0 | 0 | 0 |
| A153 | `gpui_base::SelectableText` | 4 | 0 | 0 | 0 |
| A154 | `gpui_base::Sheet` | 16 | 0 | 0 | 0 |
| A155 | `gpui_base::StateStyle` | 16 | 0 | 0 | 0 |
| A156 | `gpui_base::Switch` | 17 | 0 | 0 | 0 |
| A157 | `gpui_base::SwitchThumb` | 17 | 0 | 0 | 0 |
| A158 | `gpui_base::SwitchTrack` | 17 | 0 | 0 | 0 |
| A159 | `gpui_base::Tab` | 18 | 0 | 0 | 0 |
| A160 | `gpui_base::Table` | 17 | 0 | 0 | 0 |
| A161 | `gpui_base::TableBody` | 17 | 0 | 0 | 0 |
| A162 | `gpui_base::TableCaption` | 17 | 0 | 0 | 0 |
| A163 | `gpui_base::TableCell` | 17 | 0 | 0 | 0 |
| A164 | `gpui_base::TableHead` | 17 | 0 | 0 | 0 |
| A165 | `gpui_base::TableHeader` | 17 | 0 | 0 | 0 |
| A166 | `gpui_base::TableRow` | 17 | 0 | 0 | 0 |
| A167 | `gpui_base::Tabs` | 18 | 0 | 0 | 0 |
| A168 | `gpui_base::TextSelectionLayer` | 1 | 0 | 0 | 0 |
| A169 | `gpui_base::TimeField` | 16 | 0 | 0 | 0 |
| A170 | `gpui_base::TimeFieldEvent` | 1 | 0 | 0 | 0 |
| A171 | `gpui_base::TimeFieldSegment` | 17 | 0 | 0 | 0 |
| A172 | `gpui_base::Toast` | 17 | 0 | 0 | 0 |
| A173 | `gpui_base::ToastStack` | 17 | 0 | 0 | 0 |
| A174 | `gpui_base::Toggle` | 17 | 0 | 0 | 0 |
| A175 | `gpui_base::ToggleGroup` | 17 | 0 | 0 | 0 |
| A176 | `gpui_base::Toolbar` | 17 | 0 | 0 | 0 |
| A177 | `gpui_base::ToolbarGroup` | 17 | 0 | 0 | 0 |
| A178 | `gpui_base::Tooltip` | 17 | 0 | 0 | 0 |
| A179 | `gpui_base::TooltipPositioner` | 2 | 0 | 0 | 0 |
| A180 | `gpui_base::TooltipRequest` | 1 | 0 | 0 | 0 |
| A181 | `gpui_base::Tree` | 16 | 0 | 0 | 0 |
| A182 | `gpui_base::TreeState` | 2 | 0 | 0 | 0 |
| A183 | `gpui_base::ValueMapping` | 67 | 0 | 0 | 0 |
| A184 | `gpui_base::VirtualList` | 17 | 0 | 0 | 0 |
| A185 | `gpui_base::dock::CLOSED_BOTTOM_STRIP` | 1 | 0 | 0 | 0 |
| A186 | `gpui_base::dock::DockAreaRenderer` | 1 | 0 | 0 | 0 |
| A187 | `gpui_base::dock::DockPlacement` | 1 | 0 | 0 | 0 |
| A188 | `gpui_base::input::CorrectSpelling` | 73 | 0 | 0 | 0 |
| A189 | `gpui_base::input::DisplayMap` | 2 | 0 | 0 | 0 |
| A190 | `gpui_base::input::EditorExtras` | 10 | 0 | 0 | 0 |
| A191 | `gpui_base::input::EditorScrollbarContext` | 3 | 0 | 0 | 0 |
| A192 | `gpui_base::input::GutterColumn` | 66 | 0 | 0 | 0 |
| A193 | `gpui_base::input::InlineTokenError` | 1 | 0 | 0 | 0 |
| A194 | `gpui_base::input::InputBaseState` | 39 | 0 | 0 | 0 |
| A195 | `gpui_base::input::InputExtras` | 5 | 0 | 0 | 0 |
| A196 | `gpui_base::input::InputHit` | 65 | 0 | 0 | 0 |
| A197 | `gpui_base::input::InputHitArea` | 66 | 0 | 0 | 0 |
| A198 | `gpui_base::input::InputMode` | 2 | 0 | 0 | 0 |
| A199 | `gpui_base::input::InputPresentation` | 1 | 0 | 0 | 0 |
| A200 | `gpui_base::input::LearnSpelling` | 69 | 0 | 0 | 0 |
| A201 | `gpui_base::input::LineDecoration` | 63 | 0 | 0 | 0 |
| A202 | `gpui_base::input::LineDecorationCollection` | 58 | 0 | 0 | 0 |
| A203 | `gpui_base::input::LineDecorationProvider` | 3 | 0 | 0 | 0 |
| A204 | `gpui_base::input::Misspelling` | 64 | 0 | 0 | 0 |
| A205 | `gpui_base::input::ShowHover` | 69 | 0 | 0 | 0 |
| A206 | `gpui_base::input::Spacer` | 64 | 0 | 0 | 0 |
| A207 | `gpui_base::input::SpacerProvider` | 2 | 0 | 0 | 0 |
| A208 | `gpui_base::input::SpellChecker` | 4 | 0 | 0 | 0 |
| A209 | `gpui_base::input::TextareaExtras` | 78 | 0 | 0 | 0 |
| A210 | `gpui_base::input::TextareaMode` | 2 | 0 | 0 | 0 |
| A211 | `gpui_base::plot::Plot` | 1 | 0 | 0 | 0 |
| A212 | `gpui_base::plot::PlotAppearScope` | 1 | 0 | 0 | 0 |
| A213 | `gpui_base::plot::PlotElement` | 3 | 0 | 0 | 0 |
| A214 | `gpui_base::slider::Slider` | 34 | 0 | 0 | 0 |
| A215 | `gpui_base::slider::SliderIndicator` | 34 | 0 | 0 | 0 |
| A216 | `gpui_base::slider::SliderState` | 5 | 0 | 0 | 0 |
| A217 | `gpui_base::slider::SliderThumb` | 34 | 0 | 0 | 0 |
| A218 | `gpui_base::slider::SliderTrack` | 34 | 0 | 0 | 0 |
| A219 | `gpui_base::text::Link` | 67 | 0 | 0 | 0 |
| A220 | `gpui_base::text::MarkdownExtensions` | 2 | 0 | 0 | 0 |
| A221 | `gpui_base::text::TextView` | 46 | 0 | 0 | 0 |
| A222 | `gpui_base::text::TextViewPrepaintState` | 2 | 0 | 0 | 0 |
| A223 | `gpui_base::text::TextViewStyle` | 4 | 0 | 0 | 0 |
| A224 | `&'static str` | 0 | 2 | 0 | 0 |
| A225 | `alloc::string::String` | 0 | 2 | 0 | 0 |
| A226 | `gpui_component::Icon` | 0 | 1 | 0 | 0 |
| A227 | `gpui_component::ThemeColor` | 0 | 1 | 0 | 0 |
| A228 | `gpui_component::ThemeConfigColors` | 0 | 1 | 0 | 0 |
| A229 | `gpui_component::ThemeLoadError` | 0 | 117 | 0 | 0 |
| A230 | `gpui_component::ThemeRegistry` | 0 | 4 | 0 | 0 |
| A231 | `gpui_component::ThemeTokens` | 0 | 1 | 0 | 0 |
| A232 | `gpui_component::TitleBar` | 0 | 1 | 0 | 0 |
| A233 | `gpui_component::accordion::Accordion` | 0 | 1 | 0 | 0 |
| A234 | `gpui_component::accordion::AccordionItem` | 0 | 1 | 0 | 0 |
| A235 | `gpui_component::alert::Alert` | 0 | 1 | 0 | 0 |
| A236 | `gpui_component::attachment::Attachment` | 0 | 1 | 0 | 0 |
| A237 | `gpui_component::attachment::AttachmentActions` | 0 | 1 | 0 | 0 |
| A238 | `gpui_component::attachment::AttachmentContent` | 0 | 1 | 0 | 0 |
| A239 | `gpui_component::attachment::AttachmentDescription` | 0 | 1 | 0 | 0 |
| A240 | `gpui_component::attachment::AttachmentGroup` | 0 | 1 | 0 | 0 |
| A241 | `gpui_component::attachment::AttachmentMedia` | 0 | 1 | 0 | 0 |
| A242 | `gpui_component::attachment::AttachmentTitle` | 0 | 1 | 0 | 0 |
| A243 | `gpui_component::avatar::Avatar` | 0 | 1 | 0 | 0 |
| A244 | `gpui_component::avatar::AvatarGroup` | 0 | 1 | 0 | 0 |
| A245 | `gpui_component::breadcrumb::Breadcrumb` | 0 | 1 | 0 | 0 |
| A246 | `gpui_component::breadcrumb::BreadcrumbItem` | 0 | 1 | 0 | 0 |
| A247 | `gpui_component::bubble::Bubble` | 0 | 1 | 0 | 0 |
| A248 | `gpui_component::bubble::BubbleContent` | 0 | 1 | 0 | 0 |
| A249 | `gpui_component::bubble::BubbleGroup` | 0 | 1 | 0 | 0 |
| A250 | `gpui_component::bubble::BubbleReactions` | 0 | 1 | 0 | 0 |
| A251 | `gpui_component::button::Button` | 0 | 2 | 0 | 0 |
| A252 | `gpui_component::button::ButtonCustomVariant` | 0 | 1 | 0 | 0 |
| A253 | `gpui_component::button::ButtonGroup` | 0 | 1 | 0 | 0 |
| A254 | `gpui_component::button::DropdownButton` | 0 | 1 | 0 | 0 |
| A255 | `gpui_component::button::Toggle` | 0 | 1 | 0 | 0 |
| A256 | `gpui_component::button::ToggleGroup` | 0 | 1 | 0 | 0 |
| A257 | `gpui_component::calendar::Calendar` | 0 | 1 | 0 | 0 |
| A258 | `gpui_component::carousel::Carousel` | 0 | 1 | 0 | 0 |
| A259 | `gpui_component::carousel::CarouselContent` | 0 | 1 | 0 | 0 |
| A260 | `gpui_component::carousel::CarouselItem` | 0 | 1 | 0 | 0 |
| A261 | `gpui_component::carousel::CarouselNext` | 0 | 1 | 0 | 0 |
| A262 | `gpui_component::carousel::CarouselPagination` | 0 | 1 | 0 | 0 |
| A263 | `gpui_component::carousel::CarouselPaginationItem` | 0 | 1 | 0 | 0 |
| A264 | `gpui_component::carousel::CarouselPrevious` | 0 | 1 | 0 | 0 |
| A265 | `gpui_component::chart::AreaChart` | 0 | 2 | 0 | 0 |
| A266 | `gpui_component::chart::BarChart` | 0 | 2 | 0 | 0 |
| A267 | `gpui_component::chart::CandlestickChart` | 0 | 6 | 0 | 0 |
| A268 | `gpui_component::chart::LineChart` | 0 | 2 | 0 | 0 |
| A269 | `gpui_component::chart::PieChart` | 0 | 2 | 0 | 0 |
| A270 | `gpui_component::chart::RadarChart` | 0 | 2 | 0 | 0 |
| A271 | `gpui_component::chart::SankeyChart` | 0 | 2 | 0 | 0 |
| A272 | `gpui_component::checkbox::Checkbox` | 0 | 2 | 0 | 0 |
| A273 | `gpui_component::clipboard::Clipboard` | 0 | 1 | 0 | 0 |
| A274 | `gpui_component::collapsible::Collapsible` | 0 | 1 | 0 | 0 |
| A275 | `gpui_component::color_picker::ColorPicker` | 0 | 1 | 0 | 0 |
| A276 | `gpui_component::color_picker::ColorSelect` | 0 | 1 | 0 | 0 |
| A277 | `gpui_component::combobox::Combobox` | 0 | 2 | 0 | 0 |
| A278 | `gpui_component::command::Command` | 0 | 12 | 0 | 0 |
| A279 | `gpui_component::date_picker::DatePicker` | 0 | 1 | 0 | 0 |
| A280 | `gpui_component::date_picker::DateRangePresetValue` | 0 | 2 | 0 | 0 |
| A281 | `gpui_component::date_picker::DateTime` | 0 | 6 | 0 | 0 |
| A282 | `gpui_component::dialog::AlertDialog` | 0 | 1 | 0 | 0 |
| A283 | `gpui_component::dialog::Dialog` | 0 | 1 | 0 | 0 |
| A284 | `gpui_component::dialog::DialogContent` | 0 | 1 | 0 | 0 |
| A285 | `gpui_component::dialog::DialogDescription` | 0 | 1 | 0 | 0 |
| A286 | `gpui_component::dialog::DialogFooter` | 0 | 1 | 0 | 0 |
| A287 | `gpui_component::dialog::DialogHeader` | 0 | 1 | 0 | 0 |
| A288 | `gpui_component::dialog::DialogTitle` | 0 | 1 | 0 | 0 |
| A289 | `gpui_component::diff::Diff` | 0 | 7 | 0 | 0 |
| A290 | `gpui_component::diff::DiffFile` | 0 | 2 | 0 | 0 |
| A291 | `gpui_component::diff::DiffSpanHighlight` | 0 | 62 | 0 | 0 |
| A292 | `gpui_component::diff::DiffState` | 0 | 3 | 0 | 0 |
| A293 | `gpui_component::diff::DiffTextPosition` | 0 | 67 | 0 | 0 |
| A294 | `gpui_component::dock::CLOSED_BOTTOM_STRIP` | 0 | 1 | 0 | 0 |
| A295 | `gpui_component::dock::DockSkin` | 0 | 5 | 0 | 0 |
| A296 | `gpui_component::empty::Empty` | 0 | 1 | 0 | 0 |
| A297 | `gpui_component::empty::EmptyContent` | 0 | 1 | 0 | 0 |
| A298 | `gpui_component::empty::EmptyDescription` | 0 | 1 | 0 | 0 |
| A299 | `gpui_component::empty::EmptyHeader` | 0 | 1 | 0 | 0 |
| A300 | `gpui_component::empty::EmptyMedia` | 0 | 1 | 0 | 0 |
| A301 | `gpui_component::empty::EmptyTitle` | 0 | 1 | 0 | 0 |
| A302 | `gpui_component::form::Field` | 0 | 1 | 0 | 0 |
| A303 | `gpui_component::form::Form` | 0 | 1 | 0 | 0 |
| A304 | `gpui_component::group_box::GroupBox` | 0 | 1 | 0 | 0 |
| A305 | `gpui_component::highlighter::SyntaxHighlighter` | 0 | 3 | 0 | 0 |
| A306 | `gpui_component::hover_card::HoverCard` | 0 | 1 | 0 | 0 |
| A307 | `gpui_component::input` | 0 | 2 | 0 | 0 |
| A308 | `gpui_component::input::CorrectSpelling` | 0 | 1 | 0 | 0 |
| A309 | `gpui_component::input::GutterColumn` | 0 | 1 | 0 | 0 |
| A310 | `gpui_component::input::GutterStyle` | 0 | 72 | 0 | 0 |
| A311 | `gpui_component::input::Input` | 0 | 2 | 0 | 0 |
| A312 | `gpui_component::input::InputGroup` | 0 | 1 | 0 | 0 |
| A313 | `gpui_component::input::InputGroupAddon` | 0 | 1 | 0 | 0 |
| A314 | `gpui_component::input::InputGroupButton` | 0 | 1 | 0 | 0 |
| A315 | `gpui_component::input::InputGroupText` | 0 | 1 | 0 | 0 |
| A316 | `gpui_component::input::InputHit` | 0 | 1 | 0 | 0 |
| A317 | `gpui_component::input::InputHitArea` | 0 | 1 | 0 | 0 |
| A318 | `gpui_component::input::InputToken` | 0 | 1 | 0 | 0 |
| A319 | `gpui_component::input::LearnSpelling` | 0 | 1 | 0 | 0 |
| A320 | `gpui_component::input::LineDecoration` | 0 | 1 | 0 | 0 |
| A321 | `gpui_component::input::LineDecorationCollection` | 0 | 1 | 0 | 0 |
| A322 | `gpui_component::input::LineDecorationProvider` | 0 | 1 | 0 | 0 |
| A323 | `gpui_component::input::Misspelling` | 0 | 1 | 0 | 0 |
| A324 | `gpui_component::input::NumberInput` | 0 | 2 | 0 | 0 |
| A325 | `gpui_component::input::ReplaceAll` | 0 | 71 | 0 | 0 |
| A326 | `gpui_component::input::ReplaceNext` | 0 | 71 | 0 | 0 |
| A327 | `gpui_component::input::ShowHover` | 0 | 1 | 0 | 0 |
| A328 | `gpui_component::input::Spacer` | 0 | 1 | 0 | 0 |
| A329 | `gpui_component::input::SpacerProvider` | 0 | 1 | 0 | 0 |
| A330 | `gpui_component::input::SpellChecker` | 0 | 1 | 0 | 0 |
| A331 | `gpui_component::input::Textarea` | 0 | 1 | 0 | 0 |
| A332 | `gpui_component::kbd::Kbd` | 0 | 2 | 0 | 0 |
| A333 | `gpui_component::label::Label` | 0 | 2 | 0 | 0 |
| A334 | `gpui_component::link::Link` | 0 | 1 | 0 | 0 |
| A335 | `gpui_component::list::List` | 0 | 1 | 0 | 0 |
| A336 | `gpui_component::list::ListItem` | 0 | 1 | 0 | 0 |
| A337 | `gpui_component::live_region` | 0 | 1 | 0 | 0 |
| A338 | `gpui_component::live_region::LiveRegion` | 0 | 84 | 0 | 0 |
| A339 | `gpui_component::marker::Marker` | 0 | 1 | 0 | 0 |
| A340 | `gpui_component::marker::MarkerContent` | 0 | 1 | 0 | 0 |
| A341 | `gpui_component::marker::MarkerIcon` | 0 | 1 | 0 | 0 |
| A342 | `gpui_component::menu::ContextMenu` | 0 | 2 | 0 | 0 |
| A343 | `gpui_component::menu::PopupMenu` | 0 | 1 | 0 | 0 |
| A344 | `gpui_component::menu::PopupMenuItem` | 0 | 4 | 0 | 0 |
| A345 | `gpui_component::menu::ShowContextMenu` | 0 | 71 | 0 | 0 |
| A346 | `gpui_component::message::Message` | 0 | 1 | 0 | 0 |
| A347 | `gpui_component::message::MessageAvatar` | 0 | 1 | 0 | 0 |
| A348 | `gpui_component::message::MessageContent` | 0 | 1 | 0 | 0 |
| A349 | `gpui_component::message::MessageFooter` | 0 | 1 | 0 | 0 |
| A350 | `gpui_component::message::MessageGroup` | 0 | 1 | 0 | 0 |
| A351 | `gpui_component::message::MessageHeader` | 0 | 1 | 0 | 0 |
| A352 | `gpui_component::message_scroller::MessageScroller` | 0 | 1 | 0 | 0 |
| A353 | `gpui_component::message_scroller::MessageScrollerState` | 0 | 2 | 0 | 0 |
| A354 | `gpui_component::notification::Notification` | 0 | 1 | 0 | 0 |
| A355 | `gpui_component::pagination::Pagination` | 0 | 1 | 0 | 0 |
| A356 | `gpui_component::plot::tooltip::Tooltip` | 0 | 1 | 0 | 0 |
| A357 | `gpui_component::popover::Popover` | 0 | 2 | 0 | 0 |
| A358 | `gpui_component::progress::Progress` | 0 | 1 | 0 | 0 |
| A359 | `gpui_component::progress::ProgressCircle` | 0 | 1 | 0 | 0 |
| A360 | `gpui_component::questionnaire::Questionnaire` | 0 | 1 | 0 | 0 |
| A361 | `gpui_component::questionnaire::QuestionnaireActions` | 0 | 1 | 0 | 0 |
| A362 | `gpui_component::questionnaire::QuestionnaireChoice` | 0 | 1 | 0 | 0 |
| A363 | `gpui_component::questionnaire::QuestionnaireChoiceDescription` | 0 | 1 | 0 | 0 |
| A364 | `gpui_component::questionnaire::QuestionnaireChoices` | 0 | 1 | 0 | 0 |
| A365 | `gpui_component::questionnaire::QuestionnaireDescription` | 0 | 1 | 0 | 0 |
| A366 | `gpui_component::questionnaire::QuestionnaireError` | 0 | 1 | 0 | 0 |
| A367 | `gpui_component::questionnaire::QuestionnaireInput` | 0 | 1 | 0 | 0 |
| A368 | `gpui_component::questionnaire::QuestionnaireItem` | 0 | 1 | 0 | 0 |
| A369 | `gpui_component::questionnaire::QuestionnaireNext` | 0 | 1 | 0 | 0 |
| A370 | `gpui_component::questionnaire::QuestionnairePrevious` | 0 | 1 | 0 | 0 |
| A371 | `gpui_component::questionnaire::QuestionnaireProgress` | 0 | 1 | 0 | 0 |
| A372 | `gpui_component::questionnaire::QuestionnaireSkip` | 0 | 1 | 0 | 0 |
| A373 | `gpui_component::questionnaire::QuestionnaireSubmit` | 0 | 1 | 0 | 0 |
| A374 | `gpui_component::questionnaire::QuestionnaireTitle` | 0 | 1 | 0 | 0 |
| A375 | `gpui_component::radio::Radio` | 0 | 1 | 0 | 0 |
| A376 | `gpui_component::radio::RadioGroup` | 0 | 1 | 0 | 0 |
| A377 | `gpui_component::rating::Rating` | 0 | 1 | 0 | 0 |
| A378 | `gpui_component::scroll::Scrollable` | 0 | 1 | 0 | 0 |
| A379 | `gpui_component::scroll::ScrollbarPlacement` | 0 | 1 | 0 | 0 |
| A380 | `gpui_component::searchable_list::SearchableListItem` | 0 | 1 | 0 | 0 |
| A381 | `gpui_component::searchable_list::SearchableListItemElement` | 0 | 2 | 0 | 0 |
| A382 | `gpui_component::select::Select` | 0 | 2 | 0 | 0 |
| A383 | `gpui_component::select::SelectItem` | 0 | 1 | 0 | 0 |
| A384 | `gpui_component::separator::Separator` | 0 | 1 | 0 | 0 |
| A385 | `gpui_component::setting::SelectIndex` | 0 | 10 | 0 | 0 |
| A386 | `gpui_component::setting::SettingField` | 0 | 1 | 0 | 0 |
| A387 | `gpui_component::setting::SettingGroup` | 0 | 1 | 0 | 0 |
| A388 | `gpui_component::setting::SettingSection` | 0 | 47 | 0 | 0 |
| A389 | `gpui_component::setting::Settings` | 0 | 2 | 0 | 0 |
| A390 | `gpui_component::setting::SettingsState` | 0 | 50 | 0 | 0 |
| A391 | `gpui_component::sheet::Sheet` | 0 | 1 | 0 | 0 |
| A392 | `gpui_component::shimmer::ShimmerText` | 0 | 1 | 0 | 0 |
| A393 | `gpui_component::sidebar::Sidebar` | 0 | 1 | 0 | 0 |
| A394 | `gpui_component::sidebar::SidebarFooter` | 0 | 1 | 0 | 0 |
| A395 | `gpui_component::sidebar::SidebarGroup` | 0 | 5 | 0 | 0 |
| A396 | `gpui_component::sidebar::SidebarHeader` | 0 | 1 | 0 | 0 |
| A397 | `gpui_component::sidebar::SidebarMenu` | 0 | 1 | 0 | 0 |
| A398 | `gpui_component::sidebar::SidebarMenuItem` | 0 | 1 | 0 | 0 |
| A399 | `gpui_component::skeleton::Skeleton` | 0 | 1 | 0 | 0 |
| A400 | `gpui_component::slider::Slider` | 0 | 3 | 0 | 0 |
| A401 | `gpui_component::slider::ValueMapping` | 0 | 1 | 0 | 0 |
| A402 | `gpui_component::speech::SpeechButton` | 0 | 1 | 0 | 0 |
| A403 | `gpui_component::speech::SpeechWaveform` | 0 | 1 | 0 | 0 |
| A404 | `gpui_component::status_bar::StatusBar` | 0 | 1 | 0 | 0 |
| A405 | `gpui_component::stepper::Stepper` | 0 | 1 | 0 | 0 |
| A406 | `gpui_component::stepper::StepperItem` | 0 | 1 | 0 | 0 |
| A407 | `gpui_component::switch::Switch` | 0 | 2 | 0 | 0 |
| A408 | `gpui_component::tab::Tab` | 0 | 2 | 0 | 0 |
| A409 | `gpui_component::tab::TabBar` | 0 | 2 | 0 | 0 |
| A410 | `gpui_component::table::DataTable` | 0 | 1 | 0 | 0 |
| A411 | `gpui_component::table::Table` | 0 | 1 | 0 | 0 |
| A412 | `gpui_component::table::TableBody` | 0 | 1 | 0 | 0 |
| A413 | `gpui_component::table::TableCaption` | 0 | 1 | 0 | 0 |
| A414 | `gpui_component::table::TableCell` | 0 | 1 | 0 | 0 |
| A415 | `gpui_component::table::TableFooter` | 0 | 1 | 0 | 0 |
| A416 | `gpui_component::table::TableHead` | 0 | 1 | 0 | 0 |
| A417 | `gpui_component::table::TableHeader` | 0 | 1 | 0 | 0 |
| A418 | `gpui_component::table::TableRow` | 0 | 3 | 0 | 0 |
| A419 | `gpui_component::tag::Tag` | 0 | 1 | 0 | 0 |
| A420 | `gpui_component::text::TextView` | 0 | 3 | 0 | 0 |
| A421 | `gpui_component::theme::ThemeColor` | 0 | 1 | 0 | 0 |
| A422 | `gpui_component::theme::ThemeConfigColors` | 0 | 1 | 0 | 0 |
| A423 | `gpui_component::theme::ThemeLoadError` | 0 | 3 | 0 | 0 |
| A424 | `gpui_component::theme::ThemeTokens` | 0 | 1 | 0 | 0 |
| A425 | `gpui_component::time_field::TimeField` | 0 | 1 | 0 | 0 |
| A426 | `gpui_component::toolbar::Toolbar` | 0 | 1 | 0 | 0 |
| A427 | `gpui_component::toolbar::ToolbarGroup` | 0 | 1 | 0 | 0 |
| A428 | `gpui_component::tooltip::Tooltip` | 0 | 1 | 0 | 0 |
| A429 | `gpui_component::tree::Tree` | 0 | 1 | 0 | 0 |
| A430 | `gpui_shared_string::SharedString` | 0 | 2 | 0 | 0 |
| **Total** |  | 2920 | 999 | 1550 | 1564 |

## API-B-2 usage consolidation

A usage is a caller operation on a particular receiver with a particular input and result requirement. Combine a reported trait impl, member and associated type when one typed operation exercises them together. For example, the same conversion requires IntoElement and assigns its projected result to the receiver type. Keep type erasure separate. Keep field reads and writes, construction and matching, explicit and inferred conversions, and bare thread or unwind bounds versus capturing a value in a closure separate. Those are different caller expressions with potentially different diagnostics. Never collapse two uses on the same report row.

The original 18 TSV columns and the API-B-1 cases above are the audit trail. The comma-separated usage_ids column corresponds positionally to impact_cases. U1 through U9 follow the theme IDs and U0 denotes UNTHEMED. The suffix is the first contributing case number. All 8,156 report keys remain unique, with 1,303 links before and 1,303 after, including all 106 multi-use rows. Addition groups remain OPEN for separate checks.

| Theme | Original cases | Consolidated uses |
|---|---:|---:|
| T1 | 218 | 177 |
| T2 | 134 | 62 |
| T3 | 2 | 2 |
| T4 | 10 | 10 |
| T5 | 5 | 5 |
| T6 | 22 | 22 |
| T7 | 70 | 70 |
| T8 | 21 | 21 |
| T9 | 14 | 14 |
| UNTHEMED | 64 | 50 |
| Total | 560 | 433 |

### Review of the 64 UNTHEMED cases

Keep these in U0. The original table gives each operation and receiver. The following ranges refer to its case numbers.

- 001–004 require Send or Sync for Base text prepaint data and move or borrow it across a thread boundary. 007 concerns CalendarState interior mutability. These are outside T8’s four named types.
- 005–006 name Base Editor through two paths. 011–064 cover that receiver’s trait bounds, projections, rendering, test text helpers, conversions and pointer operations. Its added generic parameter has a default (crates/rustui-gpui-base/src/input/editor/mod.rs:325). Its ViewElement conversion is distinct from T2’s Element identity conversion. The Component Editor is a separate struct (crates/rustui-gpui-component/src/input/editor.rs:18), so it cannot stand in for Base Editor.
- 008–009 call iterator extensions on RopeLines and SearchMatcher, outside the named themes. 010 calls FontFeatures::default and assigns the concrete result. Neither iteration nor this font return spelling concerns T5’s line-layout argument.

## API-B-2 compile evidence

**Local macOS arm64 source checks only.** Each result belongs to the exact disposable consumer module below, under the harness defaults. It does not decide an API outcome, establish runtime behaviour or exercise a separate test-support build. PR #40 is on hold. All 78 reconstructed declaration-presence proofs still require the v3 §5 recheck. The other 8,078 report outcomes remain OPEN. A passing example cannot clear a whole report line.

| Theme | Usages | PROBE-PASS | PROBE-BREAK | OPEN |
|---|---:|---:|---:|---:|
| [T1](#t1-receipts) | 177 | 3 | 91 | 83 |
| [T2](#t2-receipts) | 62 | 52 | 3 | 7 |
| [T3](#t3-receipts) | 2 | 0 | 2 | 0 |
| [T4](#t4-receipts) | 10 | 2 | 4 | 4 |
| [T5](#t5-receipts) | 5 | 3 | 2 | 0 |
| [T6](#t6-receipts) | 22 | 4 | 18 | 0 |
| [T7](#t7-receipts) | 70 | 0 | 69 | 1 |
| [T8](#t8-receipts) | 21 | 0 | 18 | 3 |
| [T9](#t9-receipts) | 14 | 0 | 14 | 0 |
| [UNTHEMED](#unthemed-receipts) | 50 | 1 | 0 | 49 |
| **Total** | 433 | 65 | 221 | 147 |

### Method and evidence locations

Local evidence directory `/Users/Abium/Developer/rustui2-evidence/API-B-2-efe34d0bc` contains both disposable projects, the original logs and the exact argument lists. The host used the checkout’s native lock and Rust 1.100.1. The candidate is the API-B-1 commit. The local reference `r-base-v0.6.0` peels to the same commit as `v0.6.0`. Each side’s own create-local.py generated its source paths and Cargo configuration. No manifest dependencies or feature flags were added.

| Side | SDK commit | Tracked consumer lock SHA-256 | Preflight build | Pilot check |
|---|---|---|---|---|
| candidate | `efe34d0bcf6d52ac530d41b1ec951501f8ae5425` | `a4f592056a20e6028f07cf1a0121f1f6541440bb6e71c9386ed730fb1ae56293` | exit 0, candidate.build.log:404 | exit 0, candidate.pilot.log:439 |
| baseline | `b9a7a5040188eb7ff44677c3e7476fdb8022e594` | `42d6b928c4d6c2d25fe638b723720ccf3567adc2aa9ededdd72e0db8d5409945` | exit 0, baseline.build.log:2694 | exit 0, baseline.pilot.log:384 |

With C set to the candidate checkout and SDK set to the relevant source tree, use a fresh OUT outside both trees. Run build before adding probes. Add just the two pilot files for the pilot, then the other 432 for the second check. Supply one `--bin name` argument pair per remaining usage in ascending filename order without the extension. The saved `<side>.pilot.cmd and <side>.rest.cmd` files give the expanded commands. The native wrapper and toolchain launcher are from C on both sides. To reproduce the final probes directly, use the final bodies. To reproduce the initial run, substitute the 19 initial bodies before running the second check.

```sh
export GIT_OPTIONAL_LOCKS=0 CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$HOME/.cache/rustui-target"
python3 "$SDK/examples/external-consumer/create-local.py" "$OUT"
cd "$OUT"
native_cargo() {
    python3 "$C/scripts/rustui_native.py" -- "$C/scripts/with-pinned-toolchain" cargo "$@"
}
native_cargo build --locked --offline
# After adding the pilot
native_cargo check --locked --offline --keep-going --message-format=json --bin control --bin u5_002
# After adding all remaining sources
set --
for f in src/bin/u*.rs; do
    [ "$f" = src/bin/u5_002.rs ] && continue
    name=${f##*/}
    set -- "$@" --bin "${name%.rs}"
done
native_cargo check --locked --offline --keep-going --message-format=json -j1 "$@"
```

The control (outside the counts) converts a float to Pixels. It compiled at baseline.pilot.jsonl:836 and candidate.pilot.jsonl:677. Pilot U5_002 compiled at baseline.pilot.jsonl:837 and candidate.pilot.jsonl:678. The old function takes a slice directly. The new bounds accept the borrow from the local String through the non-static conversion documented [above](#windowtextsystemlayout_line).

The exit receipts are in `build.status` and `check.status`. Both remaining batches exited 101 because individual probes failed to compile. Cargo continued across independent binaries. In each JSONL file a matching compiler-artifact proves compilation. On error the cited line is the first compiler-message with error severity for that target. The table quotes the diagnostic message and any primary labels. No success is inferred from silence or from another binary.

PROBE-PASS requires artifacts on both sides. PROBE-BREAK requires a baseline artifact and a first candidate error attributable to the recorded change. OPEN covers a failed baseline or any other unproven comparison. TSV usage_ids and probe_results follow impact_cases in order. The final outcome column of API-B-1 is still column 18. Addition-only rows have no probes.

### One probe refinement

For the following 19 uses, the original argument scaffolding could fail before the operation. The refinement uses an inferred builder output, the scaled alias under review, or an inferred cache closure. These are the same usage IDs. The cited final results for these IDs use baseline.refine.jsonl and candidate.refine.jsonl. The initial citations below refer to baseline.rest.jsonl and candidate.rest.jsonl. Original modules were moved outside src/bin into each project’s initial directory. The final sources are in the same src/bin paths as before. The refinement ran the second check command restricted to the listed IDs. See baseline.refine.cmd and candidate.refine.cmd and check.status (baseline refine exit 0, candidate refine exit 101).

| Usage | Initial baseline | Initial candidate | Initial first error |
|---|---:|---:|---|
| U1_008 | 1004 | 1383 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_009 | 1131 | 1615 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_010 | 1246 | 1833 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_017 | 1445 | 990 | <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_027 | 1354 | 827 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_028 | 1474 | 1049 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_029 | 940 | 1274 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_030 | 1065 | 1499 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_031 | 1188 | 1724 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_032 | 1309 | 750 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_033 | 1428 | 964 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_034 | 889 | 1186 | <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_035 | 1020 | 1409 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_036 | 1144 | 1643 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_037 | 1260 | 1861 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_038 | 1033 | 886 | <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_214 | 1056 | 1144 | <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U9_002 | 891 | 1183 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U9_003 | 1019 | 1406 | <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |

### What the harness could reach

Of the 433 usages, 286 compiled on the baseline. The other 147 stay OPEN regardless of the candidate diagnostic.

- 126 first errors concern an unavailable direct import or crate. The harness declares only rustui. Source probes do not gain direct access to transitive dependencies like gpui_base, Lyon, crossbeam_epoch or itertools. No substitute Component type was used for a Base type.
- 17 first errors are unstable library features on the pinned compiler. These include Freeze, UnsafeUnpin, StructuralPartialEq and CloneToUninit. Compiler metadata and negative impls cannot be credited from a receiver name.
- Three probes name VisualTestPlatform, outside the default harness. The standalone Platform implementor probe U4_010 also lacks other required trait members on the baseline. Its incomplete scaffold proves nothing about a downstream implementation.
- Calendar and picker probes use the public NaiveDate export. For time and date-time, the compiler infers chrono types through and_hms_opt and time. A helper requires identical types for returned values. The weekday argument is inferred from NaiveDate::from_weekday_of_month_opt, and NaiveDate::week consumes the weekday getter. These are type checks only. No calendar value, callback, unsafe fragment or panic path ran.

### How the first errors relate to the report

Paths below are under crates/rustui-gpui-fast/src (Fast), crates/rustui-gpui-base/src (Base) or crates/rustui-gpui-component/src (Component). Each decision concerns the whole expression in the named probe. A missing receiver type can prevent the compiler from checking a later operation independently.

- **T1** Fast path_builder.rs:285,419–440 returns a non-generic Path with private storage. The old typed uses fail on the type argument, missing vertex or ID types, old constructor, methods or fields. In U1_005–007 and U1_213 the constructor already fails. The compiler need not reach the rest of the drawing sequence. U1_009 keeps the original scaled result annotation. Its first error concerns that annotation, so it does not independently prove removal of scale. U1_008 and U1_010 reach the missing methods directly. U1_027–038 and U1_214 reach the missing fields. An inferred build result passed to painting and the Fast fill and stroke defaults compile (U1_212, U1_215–216). Those defaults say nothing about passing Lyon values directly.
- **T2** Fast element.rs:53,146–151 supplies a blanket conversion. U2_001–002 can still use it. Both explicit downstream implementations conflict (E0119). Naming the inherited associated type as in U2_005 fails (E0220). Each successful concrete conversion checks the projected type as well as the call.
- **T3** Fast platform.rs:2942 takes an additional Option<DisplayId> first. Both the two-argument call and its function pointer fail.
- **T4** Fast app.rs:2147 and platform.rs:593 return Task<()>. Statement use compiles under the harness lint settings. Requiring unit directly or through the old function pointer fails. No task was polled.
- **T5** See the [two signatures](#windowtextsystemlayout_line). The literal, non-static slice and borrowed String compile. A deref wrapper lacks the required SharedString conversion. The old higher-ranked pointer fails with “one type is more general than the other”.
- **T6** Fast scene.rs:62,73,982–984,1136–1144 and fast/layers/scene.rs:160 distinguish the paths vector, retained layers access and conversion, and primitive fields. U6_001–006 require the old scaled Path type. Their first error establishes only that typed usage. Both layers operations and both Scene conversions compile. Old shadow field names and sprite padding fail, as does treating inset as u32.
- **T7** The [raw calendar, picker and time routes](#dates-and-time) expose civil types. The errors identify old chrono inputs, outputs, variants, conversions or callback types. The high-level RustUI wrapper is outside these probes.
- **T8** See the [field evidence](#auto-traits). SliderState and SidebarGroup reject thread and unwind uses involving the stored callbacks. U8_019–020 fail without Unpin on X. Neither probe shows an unconditional loss for every chart.
- **T9** Base calendar.rs:283 requires App. Base plot/path_cache.rs:28, plot/mod.rs:258 and plot/shape/sankey.rs:905 use the new Path. Component dialog/alert_dialog.rs:173,185 and dialog/dialog.rs:450 require static arguments. Component tree.rs:69–72 gives the popup menu context. Base input/base/kind.rs:398,416 selects TextareaExtras instead of unit.
- **UNTHEMED** Only U0_010, assigning the font default to its concrete type, compiled on the baseline. The failed baselines leave the other 49 uses open.


### Per-usage receipts

The two numeric citations are line numbers in `baseline.rest.jsonl` and `candidate.rest.jsonl` respectively, except U5_002 (pilot logs) and the 19 rows marked R (refine logs). Read the original fragments above by case ID and the actual compiled modules below by usage ID. Where an old name is absent, the first error can occur in a type annotation before the operation itself. Such a result applies only to that typed usage.

#### T1 receipts

| Usage | Original case IDs | Baseline | Candidate | Probe result | First error or reason |
|---|---|---:|---:|---|---|
| U1_001 | T1-001 | 1459 OK | 1015 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_002 | T1-002 | 924 OK | 1244 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_003 | T1-003 | 1050 OK | 1473 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_004 | T1-004 | 1171 OK | 1702 error | PROBE-BREAK | Candidate <code>E0599 no associated function or constant named `new` found for struct `rustui::gpui::Path` in the current scope — associated function or constant not found in `rustui::gpui::Path`</code> |
| U1_005 | T1-005 | 1293 OK | 727 error | PROBE-BREAK | Candidate <code>E0599 no associated function or constant named `new` found for struct `rustui::gpui::Path` in the current scope — associated function or constant not found in `rustui::gpui::Path`</code> |
| U1_006 | T1-006 | 1412 OK | 938 error | PROBE-BREAK | Candidate <code>E0599 no associated function or constant named `new` found for struct `rustui::gpui::Path` in the current scope — associated function or constant not found in `rustui::gpui::Path`</code> |
| U1_007 | T1-007 | 873 OK | 1161 error | PROBE-BREAK | Candidate <code>E0599 no associated function or constant named `new` found for struct `rustui::gpui::Path` in the current scope — associated function or constant not found in `rustui::gpui::Path`</code> |
| U1_008 | T1-008 | R 848 OK | R 682 error | PROBE-BREAK | Candidate <code>E0599 no method named `push_triangle` found for struct `rustui::gpui::Path` in the current scope — method not found in `rustui::gpui::Path`</code> |
| U1_009 | T1-009 | R 836 OK | R 699 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_010 | T1-010 | R 843 OK | R 717 error | PROBE-BREAK | Candidate <code>E0599 no method named `clipped_bounds` found for struct `rustui::gpui::Path` in the current scope — method not found in `rustui::gpui::Path`</code> |
| U1_011 | T1-011 | 1367 OK | 856 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_012 | T1-012 | 1487 error | 1079 error | OPEN | Baseline <code>E0433 cannot find module or crate `lyon_tessellation` in this scope — use of unresolved module or unlinked crate `lyon_tessellation`</code> |
| U1_013 | T1-013 | 955 OK | 1301 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_014 | T1-014 | 1079 OK | 1526 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_015 | T1-015 | 1202 OK | 1753 error | PROBE-BREAK | Candidate <code>E0422 cannot find struct, variant or union type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_016 | T1-016 | 1325 OK | 777 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_017 | T1-017 | R 850 OK | R 687 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex_ScaledPixels` in crate `G` — not found in `G`</code> |
| U1_018 | T1-018 | 908 OK | 1218 error | PROBE-BREAK | Candidate <code>E0425 cannot find function, tuple struct or tuple variant `PathId` in crate `G` — not found in `G`</code> |
| U1_019 | T1-019 | 1037 OK | 1440 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_020 | T1-020 | 1159 OK | 1673 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_021 | T1-021 | 1274 error | 699 error | OPEN | Baseline <code>E0433 cannot find module or crate `lyon_tessellation` in this scope — use of unresolved module or unlinked crate `lyon_tessellation`</code> |
| U1_022 | T1-022 | 1398 error | 912 error | OPEN | Baseline <code>E0433 cannot find module or crate `lyon_tessellation` in this scope — use of unresolved module or unlinked crate `lyon_tessellation`</code> |
| U1_023 | T1-023 | 854 error | 1129 error | OPEN | Baseline <code>E0433 cannot find module or crate `lyon_tessellation` in this scope — use of unresolved module or unlinked crate `lyon_tessellation`</code> |
| U1_024 | T1-024 | 988 error | 1353 error | OPEN | Baseline <code>E0433 cannot find module or crate `lyon_tessellation` in this scope — use of unresolved module or unlinked crate `lyon_tessellation`</code> |
| U1_025 | T1-025 | 1114 error | 1582 error | OPEN | Baseline <code>E0433 cannot find module or crate `lyon_tessellation` in this scope — use of unresolved module or unlinked crate `lyon_tessellation`</code> |
| U1_026 | T1-026 | 1232 error | 1803 error | OPEN | Baseline <code>E0433 cannot find module or crate `lyon_tessellation` in this scope — use of unresolved module or unlinked crate `lyon_tessellation`</code> |
| U1_027 | T1-027 | R 838 OK | R 705 error | PROBE-BREAK | Candidate <code>E0609 no field `bounds` on type `rustui::gpui::Path` — unknown field</code> |
| U1_028 | T1-028 | R 845 OK | R 722 error | PROBE-BREAK | Candidate <code>E0609 no field `bounds` on type `rustui::gpui::Path` — unknown field</code> |
| U1_029 | T1-029 | R 852 OK | R 692 error | PROBE-BREAK | Candidate <code>E0609 no field `color` on type `rustui::gpui::Path` — unknown field</code> |
| U1_030 | T1-030 | R 840 OK | R 710 error | PROBE-BREAK | Candidate <code>E0609 no field `color` on type `rustui::gpui::Path` — unknown field</code> |
| U1_031 | T1-031 | R 847 OK | R 680 error | PROBE-BREAK | Candidate <code>E0609 no field `content_mask` on type `rustui::gpui::Path` — unknown field</code> |
| U1_032 | T1-032 | R 854 OK | R 696 error | PROBE-BREAK | Candidate <code>E0609 no field `content_mask` on type `rustui::gpui::Path` — unknown field</code> |
| U1_033 | T1-033 | R 842 OK | R 715 error | PROBE-BREAK | Candidate <code>E0609 no field `id` on type `rustui::gpui::Path` — unknown field</code> |
| U1_034 | T1-034 | R 849 OK | R 684 error | PROBE-BREAK | Candidate <code>E0609 no field `id` on type `rustui::gpui::Path` — unknown field</code> |
| U1_035 | T1-035 | R 837 OK | R 703 error | PROBE-BREAK | Candidate <code>E0609 no field `order` on type `rustui::gpui::Path` — unknown field</code> |
| U1_036 | T1-036 | R 844 OK | R 719 error | PROBE-BREAK | Candidate <code>E0609 no field `order` on type `rustui::gpui::Path` — unknown field</code> |
| U1_037 | T1-037 | R 851 OK | R 690 error | PROBE-BREAK | Candidate <code>E0609 no field `vertices` on type `rustui::gpui::Path` — unknown field</code> |
| U1_038 | T1-038 | R 839 OK | R 707 error | PROBE-BREAK | Candidate <code>E0609 no field `vertices` on type `rustui::gpui::Path` — unknown field</code> |
| U1_039 | T1-039 | 1155 OK | 1110 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_040 | T1-040 | 1270 OK | 1328 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_041 | T1-041 | 1394 OK | 1555 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_042 | T1-042 | 850 OK | 1121 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_043 | T1-043 | 984 OK | 1343 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_044 | T1-044 | 1110 OK | 1572 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_045 | T1-045, T1-158 | 1228 OK | 1793 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_046 | T1-046 | 1350 OK | 817 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_047 | T1-047, T1-160 | 1469 OK | 1032 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_048 | T1-048, T1-163 | 932 OK | 1260 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_049 | T1-049, T1-165 | 1058 OK | 1486 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_050 | T1-050 | 1181 OK | 1712 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_051 | T1-051 | 1303 error | 740 error | OPEN | Baseline <code>E0658 use of unstable library feature `freeze`</code> |
| U1_052 | T1-052 | 1424 OK | 953 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_053 | T1-053 | 885 error | 1172 error | OPEN | Baseline <code>E0658 use of unstable library feature `structural_match`</code> |
| U1_054 | T1-054 | 1016 OK | 1398 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_055 | T1-055 | 1141 OK | 1631 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_056 | T1-056 | 1255 error | 1847 error | OPEN | Baseline <code>E0658 use of unstable library feature `unsafe_unpin`</code> |
| U1_057 | T1-057 | 1375 OK | 873 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_058 | T1-058 | 1497 OK | 1099 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_059 | T1-059, T1-145 | 963 OK | 1311 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_060 | T1-060, T1-175 | 1090 OK | 1540 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_061 | T1-061, T1-147 | 1208 OK | 1766 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_062 | T1-062, T1-177 | 1333 OK | 789 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_063 | T1-063 | 1454 error | 1003 error | OPEN | Baseline <code>E0658 use of unstable library feature `freeze`</code> |
| U1_064 | T1-064 | 917 error | 1232 error | OPEN | Baseline <code>E0658 use of unstable library feature `freeze`</code> |
| U1_065 | T1-065 | 1046 OK | 1461 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_066 | T1-066 | 1168 OK | 1693 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_067 | T1-067 | 1287 OK | 714 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_068 | T1-068 | 1408 OK | 926 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_069 | T1-069 | 869 OK | 1149 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_070 | T1-070 | 1000 OK | 1371 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_071 | T1-071 | 1125 error | 1600 error | OPEN | Baseline <code>E0658 use of unstable library feature `unsafe_unpin`</code> |
| U1_072 | T1-072 | 1241 error | 1821 error | OPEN | Baseline <code>E0658 use of unstable library feature `unsafe_unpin`</code> |
| U1_073 | T1-073 | 1363 OK | 847 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_074 | T1-074 | 1483 OK | 1070 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_075 | T1-075 | 951 OK | 1291 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_076 | T1-076 | 1074 OK | 1517 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_077 | T1-077 | 1197 error | 1740 error | OPEN | Baseline <code>E0433 cannot find module or crate `equivalent` in this scope — use of unresolved module or unlinked crate `equivalent`</code> |
| U1_078 | T1-078 | 1320 error | 764 error | OPEN | Baseline <code>E0433 cannot find module or crate `hashbrown` in this scope — use of unresolved module or unlinked crate `hashbrown`</code> |
| U1_079 | T1-079 | 1439 error | 977 error | OPEN | Baseline <code>E0433 cannot find module or crate `zerocopy` in this scope — use of unresolved module or unlinked crate `zerocopy`</code> |
| U1_080 | T1-080 | 1380 error | 1202 error | OPEN | Baseline <code>E0433 cannot find module or crate `zerocopy` in this scope — use of unresolved module or unlinked crate `zerocopy`</code> |
| U1_081 | T1-081 | 837 error | 1425 error | OPEN | Baseline <code>E0433 cannot find module or crate `zerocopy` in this scope — use of unresolved module or unlinked crate `zerocopy`</code> |
| U1_082 | T1-082 | 973 error | 1660 error | OPEN | Baseline <code>E0433 cannot find module or crate `zerocopy` in this scope — use of unresolved module or unlinked crate `zerocopy`</code> |
| U1_083 | T1-083 | 1099 error | 688 error | OPEN | Baseline <code>E0433 cannot find module or crate `zerocopy` in this scope — use of unresolved module or unlinked crate `zerocopy`</code> |
| U1_084 | T1-084 | 1217 error | 1446 error | OPEN | Baseline <code>E0433 cannot find module or crate `zerocopy` in this scope — use of unresolved module or unlinked crate `zerocopy`</code> |
| U1_085 | T1-085, T1-149 | 1341 OK | 1677 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_086 | T1-086, T1-166 | 1461 OK | 702 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_087 | T1-087, T1-179 | 926 OK | 915 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_088 | T1-088, T1-151, T1-186 | 1052 OK | 1132 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_089 | T1-089, T1-168, T1-190 | 1173 OK | 1356 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_090 | T1-090, T1-181, T1-194 | 1295 OK | 1585 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_091 | T1-091, T1-152, T1-185 | 1415 OK | 1806 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_092 | T1-092, T1-169, T1-189 | 876 OK | 832 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_093 | T1-093, T1-182, T1-193 | 1006 OK | 1054 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_094 | T1-094, T1-150, T1-188 | 1133 OK | 1279 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_095 | T1-095, T1-167, T1-192 | 1248 OK | 1504 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_096 | T1-096, T1-180, T1-196 | 1369 OK | 1729 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_097 | T1-097, T1-153 | 1491 OK | 755 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_098 | T1-098, T1-170 | 957 OK | 969 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_099 | T1-099, T1-183 | 1081 OK | 1192 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_100 | T1-100, T1-143 | 1204 OK | 1414 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_101 | T1-101, T1-156 | 1326 OK | 1649 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_102 | T1-102, T1-173 | 1447 OK | 677 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_103 | T1-103, T1-144 | 910 OK | 893 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_104 | T1-104, T1-157 | 1039 OK | 1113 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_105 | T1-105, T1-174 | 1161 OK | 1331 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_106 | T1-106 | 1277 error | 1559 error | OPEN | Baseline <code>E0658 use of unstable library feature `clone_to_uninit`</code> |
| U1_107 | T1-107 | 1401 error | 1782 error | OPEN | Baseline <code>E0658 use of unstable library feature `clone_to_uninit`</code> |
| U1_108 | T1-108 | 857 error | 803 error | OPEN | Baseline <code>E0658 use of unstable library feature `clone_to_uninit`</code> |
| U1_109 | T1-109, T1-148 | 991 OK | 1019 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_110 | T1-110, T1-164 | 1117 OK | 1248 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_111 | T1-111, T1-178 | 1235 OK | 1476 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_112 | T1-112 | 1356 error | 1705 error | OPEN | Baseline <code>E0433 cannot find module or crate `crossbeam_epoch` in this scope — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_113 | T1-113 | 1476 error | 730 error | OPEN | Baseline <code>E0433 cannot find module or crate `crossbeam_epoch` in this scope — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_114 | T1-114 | 942 error | 942 error | OPEN | Baseline <code>E0433 cannot find module or crate `crossbeam_epoch` in this scope — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_115 | T1-115 | 1067 error | 1165 error | OPEN | Baseline <code>E0433 cannot find module or crate `dyn_clone` in this scope — use of unresolved module or unlinked crate `dyn_clone`</code> |
| U1_116 | T1-116 | 1190 error | 1389 error | OPEN | Baseline <code>E0433 cannot find module or crate `dyn_clone` in this scope — use of unresolved module or unlinked crate `dyn_clone`</code> |
| U1_117 | T1-117 | 1311 error | 1622 error | OPEN | Baseline <code>E0433 cannot find module or crate `dyn_clone` in this scope — use of unresolved module or unlinked crate `dyn_clone`</code> |
| U1_118 | T1-118 | 1430 error | 1840 error | OPEN | Baseline <code>E0433 cannot find module or crate `either` in this scope — use of unresolved module or unlinked crate `either`</code> |
| U1_119 | T1-119 | 892 error | 860 error | OPEN | Baseline <code>E0433 cannot find module or crate `either` in this scope — use of unresolved module or unlinked crate `either`</code> |
| U1_120 | T1-120 | 1022 error | 1086 error | OPEN | Baseline <code>E0433 cannot find module or crate `either` in this scope — use of unresolved module or unlinked crate `either`</code> |
| U1_121 | T1-121 | 1148 error | 1304 error | OPEN | Baseline <code>E0433 cannot find module or crate `objc2` in this scope — use of unresolved module or unlinked crate `objc2`</code> |
| U1_122 | T1-122 | 905 error | 1531 error | OPEN | Baseline <code>E0433 cannot find module or crate `objc2` in this scope — use of unresolved module or unlinked crate `objc2`</code> |
| U1_123 | T1-123 | 1034 error | 1757 error | OPEN | Baseline <code>E0433 cannot find module or crate `objc2` in this scope — use of unresolved module or unlinked crate `objc2`</code> |
| U1_124 | T1-124 | 1156 error | 782 error | OPEN | Baseline <code>E0433 cannot find module or crate `tracing` in this scope — use of unresolved module or unlinked crate `tracing`</code> |
| U1_125 | T1-125 | 1271 error | 995 error | OPEN | Baseline <code>E0433 cannot find module or crate `tracing` in this scope — use of unresolved module or unlinked crate `tracing`</code> |
| U1_126 | T1-126 | 1395 error | 906 error | OPEN | Baseline <code>E0433 cannot find module or crate `tracing` in this scope — use of unresolved module or unlinked crate `tracing`</code> |
| U1_127 | T1-127 | 851 error | 1125 error | OPEN | Baseline <code>E0433 cannot find module or crate `tracing` in this scope — use of unresolved module or unlinked crate `tracing`</code> |
| U1_128 | T1-128 | 985 error | 1347 error | OPEN | Baseline <code>E0433 cannot find module or crate `tracing` in this scope — use of unresolved module or unlinked crate `tracing`</code> |
| U1_129 | T1-129 | 1111 error | 1576 error | OPEN | Baseline <code>E0433 cannot find module or crate `tracing` in this scope — use of unresolved module or unlinked crate `tracing`</code> |
| U1_130 | T1-130 | 1229 error | 1799 error | OPEN | Baseline <code>E0433 cannot find module or crate `yoke` in this scope — use of unresolved module or unlinked crate `yoke`</code> |
| U1_131 | T1-131 | 1351 error | 821 error | OPEN | Baseline <code>E0433 cannot find module or crate `yoke` in this scope — use of unresolved module or unlinked crate `yoke`</code> |
| U1_132 | T1-132 | 1470 error | 1038 error | OPEN | Baseline <code>E0433 cannot find module or crate `yoke` in this scope — use of unresolved module or unlinked crate `yoke`</code> |
| U1_133 | T1-133 | 933 error | 1265 error | OPEN | Baseline <code>E0433 cannot find module or crate `zerocopy` in this scope — use of unresolved module or unlinked crate `zerocopy`</code> |
| U1_134 | T1-134 | 1059 error | 1491 error | OPEN | Baseline <code>E0433 cannot find module or crate `zerocopy` in this scope — use of unresolved module or unlinked crate `zerocopy`</code> |
| U1_135 | T1-135 | 1182 error | 1716 error | OPEN | Baseline <code>E0433 cannot find module or crate `zerocopy` in this scope — use of unresolved module or unlinked crate `zerocopy`</code> |
| U1_136 | T1-136 | 1305 error | 746 error | OPEN | Baseline <code>E0433 cannot find module or crate `ppv_lite86` in this scope — use of unresolved module or unlinked crate `ppv_lite86`</code> |
| U1_137 | T1-137 | 1425 error | 957 error | OPEN | Baseline <code>E0433 cannot find module or crate `ppv_lite86` in this scope — use of unresolved module or unlinked crate `ppv_lite86`</code> |
| U1_138 | T1-138 | 887 error | 1178 error | OPEN | Baseline <code>E0433 cannot find module or crate `ppv_lite86` in this scope — use of unresolved module or unlinked crate `ppv_lite86`</code> |
| U1_139 | T1-139 | 1017 error | 1402 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_140 | T1-140 | 1142 error | 1637 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_141 | T1-141 | 1257 error | 1855 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_142 | T1-142 | 1376 error | 879 error | OPEN | Baseline <code>E0433 cannot find module or crate `dyn_clone` in this scope — use of unresolved module or unlinked crate `dyn_clone`</code> |
| U1_146 | T1-146 | 1498 OK | 1105 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U1_154 | T1-154 | 964 error | 1320 error | OPEN | Baseline <code>E0433 cannot find module or crate `ppv_lite86` in this scope — use of unresolved module or unlinked crate `ppv_lite86`</code> |
| U1_155 | T1-155 | 1091 error | 1548 error | OPEN | Baseline <code>E0433 cannot find module or crate `dyn_clone` in this scope — use of unresolved module or unlinked crate `dyn_clone`</code> |
| U1_159 | T1-159 | 1209 OK | 1777 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathId` in crate `G` — not found in `G`</code> |
| U1_161 | T1-161 | 1334 error | 792 error | OPEN | Baseline <code>E0433 cannot find module or crate `equivalent` in this scope — use of unresolved module or unlinked crate `equivalent`</code> |
| U1_162 | T1-162 | 1456 error | 1008 error | OPEN | Baseline <code>E0433 cannot find module or crate `hashbrown` in this scope — use of unresolved module or unlinked crate `hashbrown`</code> |
| U1_171 | T1-171 | 919 error | 1237 error | OPEN | Baseline <code>E0433 cannot find module or crate `ppv_lite86` in this scope — use of unresolved module or unlinked crate `ppv_lite86`</code> |
| U1_172 | T1-172 | 1047 error | 1466 error | OPEN | Baseline <code>E0433 cannot find module or crate `dyn_clone` in this scope — use of unresolved module or unlinked crate `dyn_clone`</code> |
| U1_176 | T1-176 | 1169 OK | 1697 error | PROBE-BREAK | Candidate <code>E0425 cannot find type `PathVertex` in crate `G` — not found in `G`</code> |
| U1_184 | T1-184 | 1288 error | 720 error | OPEN | Baseline <code>E0433 cannot find module or crate `ppv_lite86` in this scope — use of unresolved module or unlinked crate `ppv_lite86`</code> |
| U1_187 | T1-187 | 1409 error | 932 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_191 | T1-191 | 870 error | 1155 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_195 | T1-195 | 1001 error | 1377 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_197 | T1-197 | 1127 error | 1608 error | OPEN | Baseline <code>E0658 use of unstable library feature `clone_to_uninit`</code> |
| U1_198 | T1-198 | 1243 error | 1829 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_199 | T1-199 | 1364 error | 850 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_200 | T1-200 | 1484 error | 1073 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_201 | T1-201 | 952 error | 1294 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_202 | T1-202 | 1075 error | 1520 error | OPEN | Baseline <code>E0658 use of unstable library feature `clone_to_uninit`</code> |
| U1_203 | T1-203 | 1199 error | 1747 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_204 | T1-204 | 1322 error | 771 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_205 | T1-205 | 1266 error | 984 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_206 | T1-206 | 1388 error | 1211 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_207 | T1-207 | 845 error | 1434 error | OPEN | Baseline <code>E0658 use of unstable library feature `clone_to_uninit`</code> |
| U1_208 | T1-208 | 981 error | 1667 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_209 | T1-209 | 1107 error | 1228 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_210 | T1-210 | 1225 error | 1457 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_211 | T1-211 | 1347 error | 1688 error | OPEN | Baseline <code>E0432 unresolved import `crossbeam_epoch` — use of unresolved module or unlinked crate `crossbeam_epoch`</code> |
| U1_212 | T1-212 | 1467 OK | 713 OK | PROBE-PASS | Both compiled |
| U1_213 | T1-213 | 930 OK | 924 error | PROBE-BREAK | Candidate <code>E0599 no associated function or constant named `new` found for struct `rustui::gpui::Path` in the current scope — associated function or constant not found in `rustui::gpui::Path`</code> |
| U1_214 | T1-214 | R 846 OK | R 677 error | PROBE-BREAK | Candidate <code>E0609 no field `vertices` on type `rustui::gpui::Path` — unknown field</code> |
| U1_215 | T1-215 | 1178 OK | 1370 OK | PROBE-PASS | Both compiled |
| U1_216 | T1-216 | 1300 OK | 1599 OK | PROBE-PASS | Both compiled |
| U1_217 | T1-217 | 1420 error | 1819 error | OPEN | Baseline <code>E0433 cannot find module or crate `lyon_tessellation` in this scope — use of unresolved module or unlinked crate `lyon_tessellation`</code> |
| U1_218 | T1-218 | 882 error | 845 error | OPEN | Baseline <code>E0433 cannot find module or crate `lyon_tessellation` in this scope — use of unresolved module or unlinked crate `lyon_tessellation`</code> |

#### T2 receipts

| Usage | Original case IDs | Baseline | Candidate | Probe result | First error or reason |
|---|---|---:|---:|---|---|
| U2_001 | T2-001 | 1014 OK | 1069 OK | PROBE-PASS | Both compiled |
| U2_002 | T2-002 | 1139 OK | 1290 OK | PROBE-PASS | Both compiled |
| U2_003 | T2-003 | 1253 OK | 1515 error | PROBE-BREAK | Candidate <code>E0119 conflicting implementations of trait `IntoElement` for type `LocalElement`</code> |
| U2_004 | T2-004 | 1373 OK | 1738 error | PROBE-BREAK | Candidate <code>E0119 conflicting implementations of trait `IntoElement` for type `LocalElement`</code> |
| U2_005 | T2-005 | 1495 OK | 762 error | PROBE-BREAK | Candidate <code>E0220 associated type `Element` not found for `E`</code> |
| U2_006 | T2-006, T2-008, T2-009 | 961 OK | 976 OK | PROBE-PASS | Both compiled |
| U2_007 | T2-007 | 1088 OK | 1201 OK | PROBE-PASS | Both compiled |
| U2_010 | T2-010, T2-012, T2-013 | 1205 OK | 1424 OK | PROBE-PASS | Both compiled |
| U2_011 | T2-011 | 1330 OK | 1659 OK | PROBE-PASS | Both compiled |
| U2_014 | T2-014, T2-016, T2-017 | 1451 OK | 687 OK | PROBE-PASS | Both compiled |
| U2_015 | T2-015 | 914 OK | 903 OK | PROBE-PASS | Both compiled |
| U2_018 | T2-018, T2-020, T2-021 | 1043 OK | 1118 OK | PROBE-PASS | Both compiled |
| U2_019 | T2-019 | 1165 OK | 1340 OK | PROBE-PASS | Both compiled |
| U2_022 | T2-022, T2-024, T2-025 | 1284 OK | 1569 OK | PROBE-PASS | Both compiled |
| U2_023 | T2-023 | 1405 OK | 1790 OK | PROBE-PASS | Both compiled |
| U2_026 | T2-026, T2-028, T2-029 | 865 OK | 814 OK | PROBE-PASS | Both compiled |
| U2_027 | T2-027 | 998 OK | 1031 OK | PROBE-PASS | Both compiled |
| U2_030 | T2-030, T2-032, T2-033 | 1123 OK | 1259 OK | PROBE-PASS | Both compiled |
| U2_031 | T2-031 | 1239 OK | 1485 OK | PROBE-PASS | Both compiled |
| U2_034 | T2-034, T2-036, T2-037 | 1361 OK | 1711 OK | PROBE-PASS | Both compiled |
| U2_035 | T2-035 | 1481 OK | 739 OK | PROBE-PASS | Both compiled |
| U2_038 | T2-038, T2-040, T2-041 | 949 OK | 952 OK | PROBE-PASS | Both compiled |
| U2_039 | T2-039 | 1072 OK | 1171 OK | PROBE-PASS | Both compiled |
| U2_042 | T2-042, T2-044, T2-045 | 1195 OK | 1397 OK | PROBE-PASS | Both compiled |
| U2_043 | T2-043 | 1316 OK | 1630 OK | PROBE-PASS | Both compiled |
| U2_046 | T2-046, T2-048, T2-049 | 1435 OK | 1846 OK | PROBE-PASS | Both compiled |
| U2_047 | T2-047 | 901 OK | 872 OK | PROBE-PASS | Both compiled |
| U2_050 | T2-050, T2-052, T2-053 | 1032 OK | 1098 OK | PROBE-PASS | Both compiled |
| U2_051 | T2-051 | 1446 OK | 1310 OK | PROBE-PASS | Both compiled |
| U2_054 | T2-054, T2-056, T2-057 | 909 OK | 1539 OK | PROBE-PASS | Both compiled |
| U2_055 | T2-055 | 1038 OK | 1765 OK | PROBE-PASS | Both compiled |
| U2_058 | T2-058, T2-060, T2-061 | 1160 OK | 788 OK | PROBE-PASS | Both compiled |
| U2_059 | T2-059 | 1276 OK | 701 OK | PROBE-PASS | Both compiled |
| U2_062 | T2-062, T2-064, T2-065 | 1400 OK | 914 OK | PROBE-PASS | Both compiled |
| U2_063 | T2-063 | 856 OK | 1131 OK | PROBE-PASS | Both compiled |
| U2_066 | T2-066, T2-068, T2-069 | 990 OK | 1355 OK | PROBE-PASS | Both compiled |
| U2_067 | T2-067 | 1116 OK | 1584 OK | PROBE-PASS | Both compiled |
| U2_070 | T2-070, T2-072, T2-073 | 1234 OK | 1805 OK | PROBE-PASS | Both compiled |
| U2_071 | T2-071 | 1355 OK | 831 OK | PROBE-PASS | Both compiled |
| U2_074 | T2-074, T2-076, T2-077 | 1475 OK | 1053 OK | PROBE-PASS | Both compiled |
| U2_075 | T2-075 | 941 OK | 1278 OK | PROBE-PASS | Both compiled |
| U2_078 | T2-078, T2-080, T2-081 | 1066 OK | 1503 OK | PROBE-PASS | Both compiled |
| U2_079 | T2-079 | 1189 OK | 1728 OK | PROBE-PASS | Both compiled |
| U2_082 | T2-082, T2-084, T2-085 | 1310 OK | 754 OK | PROBE-PASS | Both compiled |
| U2_083 | T2-083 | 1429 OK | 968 OK | PROBE-PASS | Both compiled |
| U2_086 | T2-086, T2-088, T2-089 | 890 OK | 1191 OK | PROBE-PASS | Both compiled |
| U2_087 | T2-087 | 1021 OK | 1413 OK | PROBE-PASS | Both compiled |
| U2_090 | T2-090, T2-091, T2-092 | 1145 error | 1647 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U2_093 | T2-093, T2-094, T2-095 | 1261 error | 1865 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U2_096 | T2-096, T2-097, T2-098 | 1378 error | 891 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U2_099 | T2-099, T2-100, T2-101 | 836 OK | 1112 OK | PROBE-PASS | Both compiled |
| U2_102 | T2-102, T2-103, T2-104 | 972 OK | 1330 OK | PROBE-PASS | Both compiled |
| U2_105 | T2-105, T2-106, T2-107 | 1097 error | 1557 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U2_108 | T2-108, T2-109, T2-110 | 1215 error | 1780 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U2_111 | T2-111, T2-112, T2-113 | 1340 OK | 802 OK | PROBE-PASS | Both compiled |
| U2_114 | T2-114, T2-115, T2-116 | 1460 OK | 1018 OK | PROBE-PASS | Both compiled |
| U2_117 | T2-117, T2-118, T2-119 | 925 OK | 1247 OK | PROBE-PASS | Both compiled |
| U2_120 | T2-120, T2-121, T2-122 | 1051 OK | 1475 OK | PROBE-PASS | Both compiled |
| U2_123 | T2-123, T2-124, T2-125 | 1172 OK | 1704 OK | PROBE-PASS | Both compiled |
| U2_126 | T2-126, T2-127, T2-128 | 1294 OK | 729 OK | PROBE-PASS | Both compiled |
| U2_129 | T2-129, T2-130, T2-131 | 1413 error | 940 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U2_132 | T2-132, T2-133, T2-134 | 874 error | 1163 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |

#### T3 receipts

| Usage | Original case IDs | Baseline | Candidate | Probe result | First error or reason |
|---|---|---:|---:|---|---|
| U3_001 | T3-001 | 1005 OK | 1387 error | PROBE-BREAK | Candidate <code>E0061 this function takes 3 arguments but 2 arguments were supplied</code> |
| U3_002 | T3-002 | 1132 OK | 1620 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — incorrect number of function parameters — expected fn pointer `for&lt;'a&gt; fn(rustui::gpui::Size&lt;rustui::gpui::Pixels&gt;, &amp;'a App) -&gt; WindowBounds`<br>      found fn item `for&lt;'a&gt; fn(Option&lt;DisplayId&gt;, rustui::gpui::Size&lt;rustui::gpui::Pixels&gt;, &amp;'a App) -&gt; WindowBounds {WindowBounds::centered}` — expected due to this</code> |

#### T4 receipts

| Usage | Original case IDs | Baseline | Candidate | Probe result | First error or reason |
|---|---|---:|---:|---|---|
| U4_001 | T4-001 | 1247 OK | 1839 OK | PROBE-PASS | Both compiled |
| U4_002 | T4-002 | 1368 OK | 858 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `()`, found `Task&lt;()&gt;` — expected due to this</code> |
| U4_003 | T4-003 | 1490 OK | 1084 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected fn pointer, found fn item — expected fn pointer `for&lt;'a, 'b&gt; fn(&amp;'a App, &amp;'b _) -&gt; ()`<br>      found fn item `for&lt;'a, 'b&gt; fn(&amp;'a App, &amp;'b _) -&gt; Task&lt;()&gt; {App::dismiss_system_notification}` — expected due to this</code> |
| U4_004 | T4-004 | 956 OK | 1303 OK | PROBE-PASS | Both compiled |
| U4_005 | T4-005 | 1080 OK | 1529 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `()`, found `Task&lt;()&gt;` — expected due to this</code> |
| U4_006 | T4-006 | 1203 OK | 1755 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected fn pointer, found fn item — expected fn pointer `for&lt;'a, 'b&gt; fn(&amp;'a _, &amp;'b _) -&gt; ()`<br>      found fn item `for&lt;'a, 'b&gt; fn(&amp;'a _, &amp;'b _) -&gt; Task&lt;()&gt; {&lt;P as Platform&gt;::dismiss_system_notification}` — expected due to this</code> |
| U4_007 | T4-007 | 1153 error | 780 error | OPEN | Baseline <code>E0425 cannot find type `VisualTestPlatform` in crate `G` — not found in `G`</code> |
| U4_008 | T4-008 | 1268 error | 993 error | OPEN | Baseline <code>E0425 cannot find type `VisualTestPlatform` in crate `G` — not found in `G`</code> |
| U4_009 | T4-009 | 1390 error | 1220 error | OPEN | Baseline <code>E0433 cannot find `VisualTestPlatform` in `G` — could not find `VisualTestPlatform` in `G`</code> |
| U4_010 | T4-010 | 848 error | 1442 error | OPEN | Baseline <code>E0046 not all trait items implemented, missing: `platform_info`, `background_executor`, `foreground_executor`, `text_system`, `run`, `quit`, `restart`, `activate`, `hide`, `hide_other_apps`, `unhide_other_apps`, `displays`, `primary_display`, `on_displays_changed`, `active_window`, `open_window`, `window_appearance`, `open_url`, `on_open_urls`, `register_url_scheme`, `prompt_for_paths`, `prompt_for_new_path`, `can_select_mixed_files_and_dirs`, `reveal_path`, `open_with_system`, `on_quit`, `on_reopen`, `on_system_sleep`, `on_system_wake`, `set_menus`, `set_dock_menu`, `on_app_menu_action`, `on_will_open_app_menu`, `on_validate_app_menu_command`, `thermal_state`, `on_thermal_state_change`, `prevent_idle_sleep`, `app_path`, `path_for_auxiliary_executable`, `set_cursor_style`, `hide_cursor_until_mouse_moves`, `is_cursor_visible`, `should_auto_hide_scrollbars`, `read_from_clipboard`, `write_to_clipboard`, `read_from_find_pasteboard`, `write_to_find_pasteboard`, `write_credentials`, `read_credentials`, `delete_credentials`, `keyboard_layout`, `keyboard_mapper`, `on_keyboard_layout_change` — missing `platform_info`, `background_executor`, `foreground_executor`, `text_system`, `run`, `quit`, `restart`, `activate`, `hide`, `hide_other_apps`, `unhide_other_apps`, `displays`, `primary_display`, `on_displays_changed`, `active_window`, `open_window`, `window_appearance`, `open_url`, `on_open_urls`, `register_url_scheme`, `prompt_for_paths`, `prompt_for_new_path`, `can_select_mixed_files_and_dirs`, `reveal_path`, `open_with_system`, `on_quit`, `on_reopen`, `on_system_sleep`, `on_system_wake`, `set_menus`, `set_dock_menu`, `on_app_menu_action`, `on_will_open_app_menu`, `on_validate_app_menu_command`, `thermal_state`, `on_thermal_state_change`, `prevent_idle_sleep`, `app_path`, `path_for_auxiliary_executable`, `set_cursor_style`, `hide_cursor_until_mouse_moves`, `is_cursor_visible`, `should_auto_hide_scrollbars`, `read_from_clipboard`, `write_to_clipboard`, `read_from_find_pasteboard`, `write_to_find_pasteboard`, `write_credentials`, `read_credentials`, `delete_credentials`, `keyboard_layout`, `keyboard_mapper`, `on_keyboard_layout_change` in implementation</code> |

#### T5 receipts

| Usage | Original case IDs | Baseline | Candidate | Probe result | First error or reason |
|---|---|---:|---:|---|---|
| U5_001 | T5-001 | 983 OK | 1007 OK | PROBE-PASS | Both compiled |
| U5_002 | T5-002 | 837 OK | 678 OK | PROBE-PASS | Both compiled |
| U5_003 | T5-003 | 1109 OK | 1236 OK | PROBE-PASS | Both compiled |
| U5_004 | T5-004 | 1227 OK | 1463 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `SharedString: From&lt;&amp;Wrapper&gt;` is not satisfied — the trait `From&lt;&amp;Wrapper&gt;` is not implemented for `SharedString`</code> |
| U5_005 | T5-005 | 1349 OK | 1695 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — one type is more general than the other — expected fn pointer `for&lt;'a, 'b, 'c&gt; fn(&amp;'a WindowTextSystem, &amp;'b str, Pixels, &amp;'c _, Option&lt;_&gt;) -&gt; Arc&lt;_&gt;`<br>      found fn item `for&lt;'a, 'b&gt; fn(&amp;'a WindowTextSystem, _, Pixels, &amp;'b _, Option&lt;_&gt;) -&gt; Arc&lt;_&gt; {WindowTextSystem::layout_line::&lt;_&gt;}` — expected due to this</code> |

#### T6 receipts

| Usage | Original case IDs | Baseline | Candidate | Probe result | First error or reason |
|---|---|---:|---:|---|---|
| U6_001 | T6-001 | 1468 OK | 716 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U6_002 | T6-002 | 931 OK | 928 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U6_003 | T6-003 | 1057 OK | 1151 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U6_004 | T6-004 | 1180 OK | 1373 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U6_005 | T6-005 | 1302 OK | 1604 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U6_006 | T6-006 | 1423 OK | 1825 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U6_007 | T6-007 | 884 OK | 849 OK | PROBE-PASS | Both compiled |
| U6_008 | T6-008 | 1015 OK | 1072 OK | PROBE-PASS | Both compiled |
| U6_009 | T6-009 | 1140 OK | 1293 OK | PROBE-PASS | Both compiled |
| U6_010 | T6-010 | 1254 OK | 1519 OK | PROBE-PASS | Both compiled |
| U6_011 | T6-011 | 1374 OK | 1745 error | PROBE-BREAK | Candidate <code>E0609 no field `pad` on type `rustui::gpui::MonochromeSprite` — unknown field</code> |
| U6_012 | T6-012 | 1496 OK | 769 error | PROBE-BREAK | Candidate <code>E0609 no field `pad` on type `rustui::gpui::MonochromeSprite` — unknown field</code> |
| U6_013 | T6-013 | 962 OK | 982 error | PROBE-BREAK | Candidate <code>E0560 struct `rustui::gpui::MonochromeSprite` has no field named `pad` — `rustui::gpui::MonochromeSprite` does not have this field</code> |
| U6_014 | T6-014 | 1089 OK | 1209 error | PROBE-BREAK | Candidate <code>E0609 no field `element_bounds` on type `rustui::gpui::Shadow` — unknown field</code> |
| U6_015 | T6-015 | 1207 OK | 1432 error | PROBE-BREAK | Candidate <code>E0609 no field `element_bounds` on type `rustui::gpui::Shadow` — unknown field</code> |
| U6_016 | T6-016 | 1332 OK | 1665 error | PROBE-BREAK | Candidate <code>E0560 struct `rustui::gpui::Shadow` has no field named `element_bounds` — `rustui::gpui::Shadow` does not have this field</code> |
| U6_017 | T6-017 | 1453 OK | 695 error | PROBE-BREAK | Candidate <code>E0609 no field `element_corner_radii` on type `rustui::gpui::Shadow` — unknown field</code> |
| U6_018 | T6-018 | 916 OK | 904 error | PROBE-BREAK | Candidate <code>E0609 no field `element_corner_radii` on type `rustui::gpui::Shadow` — unknown field</code> |
| U6_019 | T6-019 | 1045 OK | 1123 error | PROBE-BREAK | Candidate <code>E0560 struct `rustui::gpui::Shadow` has no field named `element_corner_radii` — unknown field</code> |
| U6_020 | T6-020 | 1167 OK | 1345 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `u32`, found `PaddedBool32` — expected due to this</code> |
| U6_021 | T6-021 | 1286 OK | 1574 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `PaddedBool32`, found `u32` — expected due to the type of this binding</code> |
| U6_022 | T6-022 | 1407 OK | 1797 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `PaddedBool32`, found `u32`</code> |

#### T7 receipts

| Usage | Original case IDs | Baseline | Candidate | Probe result | First error or reason |
|---|---|---:|---:|---|---|
| U7_001 | T7-001 | 867 error | 819 error | OPEN | Baseline <code>E0433 cannot find module or crate `gpui_base` in this scope — use of unresolved module or unlinked crate `gpui_base`</code> |
| U7_002 | T7-002 | 999 OK | 1036 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Date`, found `NaiveDate`</code> |
| U7_003 | T7-003 | 1124 OK | 1263 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Vec&lt;Vec&lt;NaiveDate&gt;&gt;`, found `Vec&lt;Vec&lt;Date&gt;&gt;` — expected due to this</code> |
| U7_004 | T7-004 | 1240 OK | 1489 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Option&lt;NaiveDate&gt;`, found `Option&lt;Date&gt;` — expected due to this</code> |
| U7_005 | T7-005 | 1362 OK | 1714 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Vec&lt;Vec&lt;Vec&lt;NaiveDate&gt;&gt;&gt;`, found `Vec&lt;Vec&lt;Vec&lt;Date&gt;&gt;&gt;` — expected due to this</code> |
| U7_006 | T7-006 | 1482 OK | 744 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Date`, found `NaiveDate`</code> |
| U7_007 | T7-007 | 950 OK | 955 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Date`, found `NaiveDate`</code> |
| U7_008 | T7-008 | 1073 OK | 1176 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `NaiveDate`, found `Date` — expected due to this</code> |
| U7_009 | T7-009 | 1196 OK | 1400 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Option&lt;NaiveDate&gt;`, found `Option&lt;Date&gt;` — expected due to this</code> |
| U7_010 | T7-010 | 1317 OK | 1633 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `&amp;Date`, found `&amp;NaiveDate`</code> |
| U7_011 | T7-011 | 1436 OK | 1851 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `&amp;Date`, found `&amp;NaiveDate`</code> |
| U7_012 | T7-012 | 902 OK | 875 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Option&lt;NaiveDate&gt;`, found `Option&lt;Date&gt;` — expected due to this</code> |
| U7_013 | T7-013 | 1327 OK | 1101 error | PROBE-BREAK | Candidate <code>E0631 type mismatch in closure arguments — expected due to this — expected closure signature `for&lt;'a&gt; fn(&amp;'a jiff::civil::date::Date) -&gt; _`<br>   found closure signature `fn(&amp;NaiveDate) -&gt; _`</code> |
| U7_014 | T7-014 | 1448 OK | 1315 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Date`, found `NaiveDate`</code> |
| U7_015 | T7-015 | 911 OK | 1544 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `&amp;Date`, found `&amp;NaiveDate`</code> |
| U7_016 | T7-016 | 1040 OK | 1769 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Date`, found `NaiveDate`</code> |
| U7_017 | T7-017 | 1162 OK | 1336 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Time`, found `NaiveTime`</code> |
| U7_018 | T7-018 | 1279 OK | 1563 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `NaiveTime`, found `Time` — expected all arguments to be this `chrono::naive::time::NaiveTime` type because they need to match the type of this parameter</code> |
| U7_019 | T7-019 | 1403 OK | 1786 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Time`, found `NaiveTime`</code> |
| U7_020 | T7-020 | 859 OK | 807 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `rustui::gpui_component::calendar::Date: From&lt;(NaiveDate, NaiveDate)&gt;` is not satisfied — the trait `From&lt;(NaiveDate, NaiveDate)&gt;` is not implemented for `rustui::gpui_component::calendar::Date`</code> |
| U7_021 | T7-021 | 992 OK | 1024 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `rustui::gpui_component::calendar::Date: From&lt;(NaiveDate, NaiveDate)&gt;` is not satisfied — the trait `From&lt;(NaiveDate, NaiveDate)&gt;` is not implemented for `rustui::gpui_component::calendar::Date`</code> |
| U7_022 | T7-022 | 1118 OK | 1253 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `rustui::gpui_component::calendar::Date: From&lt;NaiveDate&gt;` is not satisfied — the trait `From&lt;NaiveDate&gt;` is not implemented for `rustui::gpui_component::calendar::Date`</code> |
| U7_023 | T7-023 | 1236 OK | 1481 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `rustui::gpui_component::calendar::Date: From&lt;NaiveDate&gt;` is not satisfied — the trait `From&lt;NaiveDate&gt;` is not implemented for `rustui::gpui_component::calendar::Date`</code> |
| U7_024 | T7-024 | 1358 OK | 1709 error | PROBE-BREAK | Candidate <code>E0631 type mismatch in closure arguments — expected due to this — expected closure signature `for&lt;'a&gt; fn(&amp;'a jiff::civil::date::Date) -&gt; _`<br>   found closure signature `fn(&amp;NaiveDate) -&gt; _`</code> |
| U7_025 | T7-025 | 1478 OK | 734 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Date`, found `NaiveDate`</code> |
| U7_026 | T7-026 | 944 OK | 950 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `NaiveDate`, found `Date`</code> |
| U7_027 | T7-027 | 1069 OK | 1167 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Date`, found `NaiveDate`</code> |
| U7_028 | T7-028 | 1192 OK | 1393 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `NaiveDate`, found `Date`</code> |
| U7_029 | T7-029 | 1313 OK | 1626 error | PROBE-BREAK | Candidate <code>E0631 type mismatch in closure arguments — expected due to this — expected closure signature `for&lt;'a&gt; fn(&amp;'a jiff::civil::date::Date) -&gt; _`<br>   found closure signature `fn(&amp;NaiveDate) -&gt; _`</code> |
| U7_030 | T7-030 | 1432 OK | 1842 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `&amp;Date`, found `&amp;NaiveDate`</code> |
| U7_031 | T7-031 | 894 OK | 864 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Time`, found `NaiveTime`</code> |
| U7_032 | T7-032 | 1025 OK | 1090 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `NaiveTime`, found `Time` — expected all arguments to be this `chrono::naive::time::NaiveTime` type because they need to match the type of this parameter</code> |
| U7_033 | T7-033 | 1150 OK | 1306 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `jiff::civil::weekday::Weekday`, found `chrono::weekday::Weekday`</code> |
| U7_034 | T7-034 | 1263 OK | 1535 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Time`, found `NaiveTime`</code> |
| U7_035 | T7-035 | 1385 OK | 1761 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `jiff::civil::weekday::Weekday`, found `chrono::weekday::Weekday`</code> |
| U7_036 | T7-036 | 842 OK | 784 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `jiff::civil::weekday::Weekday`, found `chrono::weekday::Weekday`</code> |
| U7_037 | T7-037 | 978 OK | 1001 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `chrono::weekday::Weekday`, found `jiff::civil::weekday::Weekday`</code> |
| U7_038 | T7-038 | 1104 OK | 1224 error | PROBE-BREAK | Candidate <code>E0308 arguments to this function are incorrect — expected `Date`, found `NaiveDate`</code> |
| U7_039 | T7-039 | 1222 OK | 1453 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Date`, found `NaiveDate`</code> |
| U7_040 | T7-040 | 1342 OK | 1682 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Option&lt;NaiveDateTime&gt;`, found `Option&lt;DateTime&gt;` — expected all arguments to be this `Option&lt;NaiveDateTime&gt;` type because they need to match the type of this parameter</code> |
| U7_041 | T7-041 | 1462 OK | 707 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Option&lt;NaiveDateTime&gt;`, found `Option&lt;DateTime&gt;` — expected all arguments to be this `Option&lt;NaiveDateTime&gt;` type because they need to match the type of this parameter</code> |
| U7_042 | T7-042 | 927 OK | 920 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `DateTime: From&lt;(NaiveDateTime, NaiveDateTime)&gt;` is not satisfied — unsatisfied trait bound</code> |
| U7_043 | T7-043 | 1053 OK | 1140 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `DateTime: From&lt;(NaiveDateTime, NaiveDateTime)&gt;` is not satisfied — unsatisfied trait bound</code> |
| U7_044 | T7-044 | 1179 OK | 1364 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `rustui::gpui_component::date_picker::DateTime: From&lt;chrono::naive::datetime::NaiveDateTime&gt;` is not satisfied — the trait `From&lt;chrono::naive::datetime::NaiveDateTime&gt;` is not implemented for `rustui::gpui_component::date_picker::DateTime`</code> |
| U7_045 | T7-045 | 1301 OK | 1593 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `rustui::gpui_component::date_picker::DateTime: From&lt;chrono::naive::datetime::NaiveDateTime&gt;` is not satisfied — the trait `From&lt;chrono::naive::datetime::NaiveDateTime&gt;` is not implemented for `rustui::gpui_component::date_picker::DateTime`</code> |
| U7_046 | T7-046 | 1422 OK | 1813 error | PROBE-BREAK | Candidate <code>E0308 arguments to this enum variant are incorrect — expected `Date`, found `NaiveDate`</code> |
| U7_047 | T7-047 | 877 OK | 839 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `NaiveDate`, found `Date`</code> |
| U7_048 | T7-048 | 1007 OK | 1061 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Date`, found `NaiveDate`</code> |
| U7_049 | T7-049 | 1134 OK | 1284 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `NaiveDate`, found `Date`</code> |
| U7_050 | T7-050 | 1249 OK | 1509 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `DateTime`, found `NaiveDateTime`</code> |
| U7_051 | T7-051 | 1370 OK | 1734 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `NaiveDateTime`, found `DateTime` — expected all arguments to be this `chrono::naive::datetime::NaiveDateTime` type because they need to match the type of this parameter</code> |
| U7_052 | T7-052 | 1492 OK | 758 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `DateTime`, found `NaiveDateTime`</code> |
| U7_053 | T7-053 | 958 OK | 972 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `NaiveDateTime`, found `DateTime` — expected all arguments to be this `chrono::naive::datetime::NaiveDateTime` type because they need to match the type of this parameter</code> |
| U7_054 | T7-054 | 1083 OK | 1195 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Option&lt;NaiveDate&gt;`, found `Option&lt;Date&gt;` — expected due to this</code> |
| U7_055 | T7-055 | 1499 OK | 1419 error | PROBE-BREAK | Candidate <code>E0631 type mismatch in closure arguments — expected due to this — expected closure signature `for&lt;'a&gt; fn(&amp;'a jiff::civil::date::Date) -&gt; _`<br>   found closure signature `fn(&amp;NaiveDate) -&gt; _`</code> |
| U7_056 | T7-056 | 968 OK | 1654 error | PROBE-BREAK | Candidate <code>E0631 type mismatch in closure arguments — expected due to this — expected closure signature `for&lt;'a&gt; fn(&amp;'a jiff::civil::date::Date) -&gt; _`<br>   found closure signature `fn(&amp;NaiveDate) -&gt; _`</code> |
| U7_057 | T7-057 | 1093 OK | 682 error | PROBE-BREAK | Candidate <code>E0631 type mismatch in closure arguments — expected due to this — expected closure signature `for&lt;'a&gt; fn(&amp;'a jiff::civil::date::Date) -&gt; _`<br>   found closure signature `fn(&amp;NaiveDate) -&gt; _`</code> |
| U7_058 | T7-058 | 1214 OK | 898 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Option&lt;NaiveDateTime&gt;`, found `Option&lt;DateTime&gt;` — expected all arguments to be this `Option&lt;NaiveDateTime&gt;` type because they need to match the type of this parameter</code> |
| U7_059 | T7-059 | 1336 OK | 800 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `rustui::gpui_component::calendar::Date: From&lt;(NaiveDate, NaiveDate)&gt;` is not satisfied — the trait `From&lt;(NaiveDate, NaiveDate)&gt;` is not implemented for `rustui::gpui_component::calendar::Date`</code> |
| U7_060 | T7-060 | 1458 OK | 1013 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `rustui::gpui_component::calendar::Date: From&lt;(NaiveDate, NaiveDate)&gt;` is not satisfied — the trait `From&lt;(NaiveDate, NaiveDate)&gt;` is not implemented for `rustui::gpui_component::calendar::Date`</code> |
| U7_061 | T7-061 | 923 OK | 1242 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `rustui::gpui_component::calendar::Date: From&lt;NaiveDate&gt;` is not satisfied — the trait `From&lt;NaiveDate&gt;` is not implemented for `rustui::gpui_component::calendar::Date`</code> |
| U7_062 | T7-062 | 1049 OK | 1471 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `rustui::gpui_component::calendar::Date: From&lt;NaiveDate&gt;` is not satisfied — the trait `From&lt;NaiveDate&gt;` is not implemented for `rustui::gpui_component::calendar::Date`</code> |
| U7_063 | T7-063 | 1170 OK | 1700 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `DateTime: From&lt;(NaiveDateTime, NaiveDateTime)&gt;` is not satisfied — unsatisfied trait bound</code> |
| U7_064 | T7-064 | 1292 OK | 725 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `DateTime: From&lt;(NaiveDateTime, NaiveDateTime)&gt;` is not satisfied — unsatisfied trait bound</code> |
| U7_065 | T7-065 | 1411 OK | 936 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `rustui::gpui_component::date_picker::DateTime: From&lt;chrono::naive::datetime::NaiveDateTime&gt;` is not satisfied — the trait `From&lt;chrono::naive::datetime::NaiveDateTime&gt;` is not implemented for `rustui::gpui_component::date_picker::DateTime`</code> |
| U7_066 | T7-066 | 872 OK | 1159 error | PROBE-BREAK | Candidate <code>E0277 the trait bound `rustui::gpui_component::date_picker::DateTime: From&lt;chrono::naive::datetime::NaiveDateTime&gt;` is not satisfied — the trait `From&lt;chrono::naive::datetime::NaiveDateTime&gt;` is not implemented for `rustui::gpui_component::date_picker::DateTime`</code> |
| U7_067 | T7-067 | 1003 OK | 1381 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Option&lt;NaiveDate&gt;`, found `Option&lt;Date&gt;` — expected due to this</code> |
| U7_068 | T7-068 | 1130 OK | 1613 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Option&lt;NaiveDateTime&gt;`, found `Option&lt;DateTime&gt;` — expected all arguments to be this `Option&lt;NaiveDateTime&gt;` type because they need to match the type of this parameter</code> |
| U7_069 | T7-069 | 1245 OK | 1837 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Option&lt;NaiveDate&gt;`, found `Option&lt;Date&gt;` — expected due to this</code> |
| U7_070 | T7-070 | 1366 OK | 854 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Option&lt;NaiveDateTime&gt;`, found `Option&lt;DateTime&gt;` — expected all arguments to be this `Option&lt;NaiveDateTime&gt;` type because they need to match the type of this parameter</code> |

#### T8 receipts

| Usage | Original case IDs | Baseline | Candidate | Probe result | First error or reason |
|---|---|---:|---:|---|---|
| U8_001 | T8-001 | 1486 OK | 1077 error | PROBE-BREAK | Candidate <code>E0277 `Rc&lt;(dyn Fn(f32) -&gt; f32 + 'static)&gt;` cannot be sent between threads safely</code> |
| U8_002 | T8-002 | 954 OK | 1299 error | PROBE-BREAK | Candidate <code>E0277 `Rc&lt;(dyn Fn(f32) -&gt; f32 + 'static)&gt;` cannot be sent between threads safely</code> |
| U8_003 | T8-003 | 1078 OK | 1524 error | PROBE-BREAK | Candidate <code>E0277 `Rc&lt;(dyn Fn(f32) -&gt; f32 + 'static)&gt;` cannot be shared between threads safely</code> |
| U8_004 | T8-004 | 1201 OK | 1751 error | PROBE-BREAK | Candidate <code>E0277 `Rc&lt;(dyn Fn(f32) -&gt; f32 + 'static)&gt;` cannot be shared between threads safely</code> |
| U8_005 | T8-005 | 1324 OK | 775 error | PROBE-BREAK | Candidate <code>E0277 the type `(dyn Fn(f32) -&gt; f32 + 'static)` may contain interior mutability and a reference may not be safely transferable across a catch_unwind boundary</code> |
| U8_006 | T8-006 | 1444 OK | 988 error | PROBE-BREAK | Candidate <code>E0277 the type `(dyn Fn(f32) -&gt; f32 + 'static)` may contain interior mutability and a reference may not be safely transferable across a catch_unwind boundary</code> |
| U8_007 | T8-007 | 907 OK | 1216 error | PROBE-BREAK | Candidate <code>E0277 the type `(dyn Fn(f32) -&gt; f32 + 'static)` may contain interior mutability and a reference may not be safely transferable across a catch_unwind boundary</code> |
| U8_008 | T8-008 | 1036 OK | 1438 error | PROBE-BREAK | Candidate <code>E0277 the type `(dyn Fn(f32) -&gt; f32 + 'static)` may contain interior mutability and a reference may not be safely transferable across a catch_unwind boundary</code> |
| U8_009 | T8-009 | 1158 OK | 1671 error | PROBE-BREAK | Candidate <code>E0277 `Rc&lt;dyn Fn(&amp;mut Window, &amp;mut App) -&gt; AnyElement&gt;` cannot be sent between threads safely</code> |
| U8_010 | T8-010 | 1273 OK | 697 error | PROBE-BREAK | Candidate <code>E0277 `Rc&lt;dyn Fn(&amp;mut Window, &amp;mut App) -&gt; AnyElement&gt;` cannot be sent between threads safely</code> |
| U8_011 | T8-011 | 1397 OK | 910 error | PROBE-BREAK | Candidate <code>E0277 `Rc&lt;dyn Fn(&amp;mut Window, &amp;mut App) -&gt; AnyElement&gt;` cannot be shared between threads safely</code> |
| U8_012 | T8-012 | 853 OK | 1127 error | PROBE-BREAK | Candidate <code>E0277 `Rc&lt;dyn Fn(&amp;mut Window, &amp;mut App) -&gt; AnyElement&gt;` cannot be shared between threads safely</code> |
| U8_013 | T8-013 | 987 OK | 1351 error | PROBE-BREAK | Candidate <code>E0277 the type `dyn Fn(&amp;mut Window, &amp;mut App) -&gt; AnyElement` may contain interior mutability and a reference may not be safely transferable across a catch_unwind boundary</code> |
| U8_014 | T8-014 | 1113 OK | 1580 error | PROBE-BREAK | Candidate <code>E0277 the type `dyn Fn(&amp;mut Window, &amp;mut App) -&gt; AnyElement` may contain interior mutability and a reference may not be safely transferable across a catch_unwind boundary</code> |
| U8_015 | T8-015 | 1231 OK | 1801 error | PROBE-BREAK | Candidate <code>E0277 the type `dyn Fn(&amp;mut Window, &amp;mut App) -&gt; AnyElement` may contain interior mutability and a reference may not be safely transferable across a catch_unwind boundary</code> |
| U8_016 | T8-016 | 1353 OK | 825 error | PROBE-BREAK | Candidate <code>E0277 the type `dyn Fn(&amp;mut Window, &amp;mut App) -&gt; AnyElement` may contain interior mutability and a reference may not be safely transferable across a catch_unwind boundary</code> |
| U8_017 | T8-017 | 1472 error | 1042 error | OPEN | Baseline <code>E0658 use of unstable library feature `freeze`</code> |
| U8_018 | T8-018 | 938 error | 1270 error | OPEN | Baseline <code>E0658 use of unstable library feature `freeze`</code> |
| U8_019 | T8-019 | 1064 OK | 1497 error | PROBE-BREAK | Candidate <code>E0277 `X` cannot be unpinned — within `CandlestickChart&lt;(), X, f32&gt;`, the trait `Unpin` is not implemented for `X`</code> |
| U8_020 | T8-020 | 1187 OK | 1722 error | PROBE-BREAK | Candidate <code>E0277 `X` cannot be unpinned — within `CandlestickChart&lt;(), X, f32&gt;`, the trait `Unpin` is not implemented for `X`</code> |
| U8_021 | T8-021 | 1307 error | 748 error | OPEN | Baseline <code>E0658 use of unstable library feature `unsafe_unpin`</code> |

#### T9 receipts

| Usage | Original case IDs | Baseline | Candidate | Probe result | First error or reason |
|---|---|---:|---:|---|---|
| U9_001 | T9-001 | 1427 OK | 962 error | PROBE-BREAK | Candidate <code>E0061 this method takes 1 argument but 0 arguments were supplied</code> |
| U9_002 | T9-002 | R 853 OK | R 694 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U9_003 | T9-003 | R 841 OK | R 713 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U9_004 | T9-004 | 1147 OK | 1641 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U9_005 | T9-005 | 1259 OK | 1859 error | PROBE-BREAK | Candidate <code>E0107 struct takes 0 generic arguments but 1 generic argument was supplied — expected 0 generic arguments</code> |
| U9_006 | T9-006 | 1206 OK | 884 error | PROBE-BREAK | Candidate <code>E0310 the parameter type `E` may not live long enough — the parameter type `E` must be valid for the static lifetime... / ...so that the type `E` will meet its required lifetime bounds</code> |
| U9_007 | T9-007 | 1331 OK | 1108 error | PROBE-BREAK | Candidate <code>E0310 the parameter type `E` may not live long enough — the parameter type `E` must be valid for the static lifetime... / ...so that the type `E` will meet its required lifetime bounds</code> |
| U9_008 | T9-008 | 1452 OK | 1326 error | PROBE-BREAK | Candidate <code>E0310 the parameter type `E` may not live long enough — the parameter type `E` must be valid for the static lifetime... / ...so that the type `E` will meet its required lifetime bounds</code> |
| U9_009 | T9-009 | 915 OK | 1553 error | PROBE-BREAK | Candidate <code>E0631 type mismatch in closure arguments — expected due to this — expected closure signature `for&lt;'a, 'b, 'c, 'd&gt; fn(_, &amp;'a TreeEntry, PopupMenu, &amp;'b mut Window, &amp;'c mut Context&lt;'d, PopupMenu&gt;) -&gt; _`<br>   found closure signature `fn(_, &amp;TreeEntry, PopupMenu, &amp;mut Window, &amp;mut Context&lt;'_, TreeState&gt;) -&gt; _`</code> |
| U9_010 | T9-010 | 1044 OK | 1119 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `Entity&lt;TreeState&gt;`, found `Entity&lt;PopupMenu&gt;` — expected due to this</code> |
| U9_011 | T9-011 | 1166 OK | 1341 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `TextareaExtras`, found `()` — expected due to this</code> |
| U9_012 | T9-012 | 1285 OK | 1570 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `()`, found `TextareaExtras` — expected due to this</code> |
| U9_013 | T9-013 | 1406 OK | 1791 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `TextareaExtras`, found `()` — expected due to this</code> |
| U9_014 | T9-014 | 866 OK | 815 error | PROBE-BREAK | Candidate <code>E0308 mismatched types — expected `()`, found `TextareaExtras` — expected due to this</code> |

#### UNTHEMED receipts

| Usage | Original case IDs | Baseline | Candidate | Probe result | First error or reason |
|---|---|---:|---:|---|---|
| U0_001 | UNTHEMED-001 | 1318 error | 1635 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_002 | UNTHEMED-002 | 1437 error | 1853 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_003 | UNTHEMED-003 | 903 error | 877 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_004 | UNTHEMED-004 | 1328 error | 1103 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_005 | UNTHEMED-005 | 1449 error | 1318 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_006 | UNTHEMED-006 | 912 error | 1546 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_007 | UNTHEMED-007 | 1041 error | 1772 error | OPEN | Baseline <code>E0658 use of unstable library feature `freeze`</code> |
| U0_008 | UNTHEMED-008 | 1163 error | 1338 error | OPEN | Baseline <code>E0433 cannot find module or crate `itertools` in this scope — use of unresolved module or unlinked crate `itertools`</code> |
| U0_009 | UNTHEMED-009 | 1280 error | 1565 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_010 | UNTHEMED-010 | 1404 OK | 1789 OK | PROBE-PASS | Both compiled |
| U0_011 | UNTHEMED-011 | 860 error | 809 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_012 | UNTHEMED-012 | 993 error | 1026 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_013 | UNTHEMED-013 | 1119 error | 1255 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_014 | UNTHEMED-014 | 1237 error | 1483 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_015 | UNTHEMED-015 | 1359 error | 1707 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_016 | UNTHEMED-016 | 1479 error | 737 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_017 | UNTHEMED-017 | 945 error | 946 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_018 | UNTHEMED-018, UNTHEMED-048, UNTHEMED-057 | 1070 error | 1169 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_019 | UNTHEMED-019, UNTHEMED-049 | 1193 error | 1395 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_020 | UNTHEMED-020 | 1314 error | 1628 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_021 | UNTHEMED-021, UNTHEMED-051 | 1433 error | 1844 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_022 | UNTHEMED-022 | 895 error | 866 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_023 | UNTHEMED-023 | 1026 error | 1092 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_024 | UNTHEMED-024, UNTHEMED-046 | 1151 error | 1308 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_025 | UNTHEMED-025, UNTHEMED-053, UNTHEMED-059 | 1264 error | 1537 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_026 | UNTHEMED-026, UNTHEMED-054, UNTHEMED-058 | 1386 error | 1763 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_027 | UNTHEMED-027, UNTHEMED-055 | 843 error | 786 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_028 | UNTHEMED-028, UNTHEMED-042 | 979 error | 999 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_029 | UNTHEMED-029, UNTHEMED-043 | 1105 error | 1226 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_030 | UNTHEMED-030, UNTHEMED-045 | 1223 error | 1455 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_031 | UNTHEMED-031 | 1343 error | 1684 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_032 | UNTHEMED-032 | 1463 error | 709 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_033 | UNTHEMED-033 | 928 error | 922 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_034 | UNTHEMED-034, UNTHEMED-050 | 1054 error | 1142 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_035 | UNTHEMED-035 | 1174 error | 1366 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_036 | UNTHEMED-036 | 1296 error | 1595 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_037 | UNTHEMED-037 | 1416 error | 1815 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_038 | UNTHEMED-038 | 878 error | 841 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_039 | UNTHEMED-039 | 1008 error | 1063 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_040 | UNTHEMED-040 | 1135 error | 1286 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_041 | UNTHEMED-041 | 1250 error | 1512 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_044 | UNTHEMED-044 | 1371 error | 1736 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_047 | UNTHEMED-047 | 1493 error | 760 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_052 | UNTHEMED-052 | 959 error | 974 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_056 | UNTHEMED-056 | 1084 error | 1197 error | OPEN | Baseline <code>E0433 cannot find module or crate `ppv_lite86` in this scope — use of unresolved module or unlinked crate `ppv_lite86`</code> |
| U0_060 | UNTHEMED-060 | 1500 error | 1421 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_061 | UNTHEMED-061 | 969 error | 1656 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_062 | UNTHEMED-062 | 1094 error | 684 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_063 | UNTHEMED-063 | 1210 error | 900 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |
| U0_064 | UNTHEMED-064 | 1337 error | 797 error | OPEN | Baseline <code>E0432 unresolved import `gpui_base`</code> |

### Exact disposable sources

Each file in `src/bin/` consists of the following common prefix, ending in one LF, followed immediately by the body identified below, also ending in LF. Lowercase the usage ID for the file stem. The separator lines starting with `// file:` label bodies and are excluded. The baseline and candidate files match byte for byte. Unused helpers are type-checked only. The empty main and module wrapper keep probes independent.

```rust
#![allow(dead_code,unused)]
use rustui::{gpui as G, gpui_component as K};
fn main() {}
```

<details><summary>T1 sources and pilot control</summary>

```rust
// file: control.rs
mod probe {
use super::*;
fn check() -> G::Pixels { G::px(1.0) }
}
// file: u1_001.rs
mod probe {
use super::*;
fn check(path:G::Path<G::Pixels>) { let _: G::Path<G::Pixels> = path; }
}
// file: u1_002.rs
mod probe {
use super::*;
fn check(scaled:G::Path<G::ScaledPixels>) { let _: G::Path<G::ScaledPixels> = scaled; }
}
// file: u1_003.rs
mod probe {
use super::*;
use std::fmt::Debug; fn take<P: Clone + Debug + Default + PartialEq>(_: G::Path<P>) {}
}
// file: u1_004.rs
mod probe {
use super::*;
fn check(a:G::Point<G::Pixels>) { let p = G::Path::new(a); }
}
// file: u1_005.rs
mod probe {
use super::*;
fn check(a:G::Point<G::Pixels>,b:G::Point<G::Pixels>,c:G::Point<G::Pixels>) { let mut p = G::Path::new(a); p.move_to(b); }
}
// file: u1_006.rs
mod probe {
use super::*;
fn check(a:G::Point<G::Pixels>,b:G::Point<G::Pixels>,c:G::Point<G::Pixels>) { let mut p = G::Path::new(a); p.line_to(b); }
}
// file: u1_007.rs
mod probe {
use super::*;
fn check(a:G::Point<G::Pixels>,b:G::Point<G::Pixels>,c:G::Point<G::Pixels>) { let mut p = G::Path::new(a); p.curve_to(b, c); }
}
// file: u1_008.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder,a:G::Point<G::Pixels>,b:G::Point<G::Pixels>,c:G::Point<G::Pixels>,uv0:G::Point<f32>,uv1:G::Point<f32>,uv2:G::Point<f32>) { let mut path = builder.build().unwrap(); path.push_triangle((a,b,c), (uv0,uv1,uv2)); }
}
// file: u1_009.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder,factor:f32) { let mut path = builder.build().unwrap(); let _: G::Path<G::ScaledPixels> = path.scale(factor); }
}
// file: u1_010.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let _: G::Bounds<G::Pixels> = path.clipped_bounds(); }
}
// file: u1_011.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder) { let _: G::Path<G::Pixels> = builder.build().unwrap(); }
}
// file: u1_012.rs
mod probe {
use super::*;
fn check(buffers:lyon_tessellation::geometry_builder::VertexBuffers<lyon_path::math::Point,u16>) { let p = G::PathBuilder::build_path(buffers); }
}
// file: u1_013.rs
mod probe {
use super::*;
fn check(window:&mut G::Window,background:G::Background,path:G::Path<G::Pixels>) { window.paint_path(path, background); }
}
// file: u1_014.rs
mod probe {
use super::*;
fn check(vertex:G::PathVertex<G::Pixels>) { let _: G::PathVertex<G::Pixels> = vertex; }
}
// file: u1_015.rs
mod probe {
use super::*;
fn check(content_mask:G::ContentMask<G::Pixels>,st_position:G::Point<f32>,xy_position:G::Point<G::Pixels>) { G::PathVertex { content_mask, st_position, xy_position }; }
}
// file: u1_016.rs
mod probe {
use super::*;
fn check(vertex:G::PathVertex<G::Pixels>,factor:f32) { let _: G::PathVertex<G::ScaledPixels> = vertex.scale(factor); }
}
// file: u1_017.rs
mod probe {
use super::*;
fn check(scaled_vertex:G::PathVertex_ScaledPixels) { let _: G::PathVertex_ScaledPixels = scaled_vertex; }
}
// file: u1_018.rs
mod probe {
use super::*;
fn check(index:usize) { let id = G::PathId(index); }
}
// file: u1_019.rs
mod probe {
use super::*;
fn check(id:G::PathId) { let _: usize = id.0; }
}
// file: u1_020.rs
mod probe {
use super::*;
fn check(id:G::PathId) { let G::PathId(index) = id; }
}
// file: u1_021.rs
mod probe {
use super::*;
fn check() { let _: lyon_tessellation::FillOptions = G::FillOptions::default(); }
}
// file: u1_022.rs
mod probe {
use super::*;
fn check() { let _: lyon_tessellation::StrokeOptions = G::StrokeOptions::default(); }
}
// file: u1_023.rs
mod probe {
use super::*;
fn check(lyon_fill:lyon_tessellation::FillOptions) { G::PathStyle::Fill(lyon_fill); }
}
// file: u1_024.rs
mod probe {
use super::*;
fn check(lyon_stroke:lyon_tessellation::StrokeOptions) { G::PathStyle::Stroke(lyon_stroke); }
}
// file: u1_025.rs
mod probe {
use super::*;
fn check(style:G::PathStyle) { if let G::PathStyle::Fill(v) = style { let _: lyon_tessellation::FillOptions = v; }; }
}
// file: u1_026.rs
mod probe {
use super::*;
fn check(style:G::PathStyle) { if let G::PathStyle::Stroke(v) = style { let _: lyon_tessellation::StrokeOptions = v; }; }
}
// file: u1_027.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let field = &path.bounds; }
}
// file: u1_028.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.bounds = other.build().unwrap().bounds; }
}
// file: u1_029.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let field = &path.color; }
}
// file: u1_030.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.color = other.build().unwrap().color; }
}
// file: u1_031.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let field = &path.content_mask; }
}
// file: u1_032.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.content_mask = other.build().unwrap().content_mask; }
}
// file: u1_033.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let field = &path.id; }
}
// file: u1_034.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.id = other.build().unwrap().id; }
}
// file: u1_035.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let field = &path.order; }
}
// file: u1_036.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.order = other.build().unwrap().order; }
}
// file: u1_037.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder) { let mut path = builder.build().unwrap(); let field = &path.vertices; }
}
// file: u1_038.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.vertices = other.build().unwrap().vertices; }
}
// file: u1_039.rs
mod probe {
use super::*;
fn check(mut vertex:G::PathVertex<G::Pixels>) { let field = &vertex.content_mask; }
}
// file: u1_040.rs
mod probe {
use super::*;
fn check(mut vertex:G::PathVertex<G::Pixels>,value:G::ContentMask<G::Pixels>) { vertex.content_mask = value; }
}
// file: u1_041.rs
mod probe {
use super::*;
fn check(mut vertex:G::PathVertex<G::Pixels>) { let field = &vertex.st_position; }
}
// file: u1_042.rs
mod probe {
use super::*;
fn check(mut vertex:G::PathVertex<G::Pixels>,value:G::Point<f32>) { vertex.st_position = value; }
}
// file: u1_043.rs
mod probe {
use super::*;
fn check(mut vertex:G::PathVertex<G::Pixels>) { let field = &vertex.xy_position; }
}
// file: u1_044.rs
mod probe {
use super::*;
fn check(mut vertex:G::PathVertex<G::Pixels>,value:G::Point<G::Pixels>) { vertex.xy_position = value; }
}
// file: u1_045.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathId) { fn check<V: Clone>() {} check::<G::PathId>(); let _: G::PathId = value.clone(); }
}
// file: u1_046.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Eq>() {} check::<G::PathId>(); ; }
}
// file: u1_047.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathId,other:G::PathId) { fn check<V: PartialEq>() {} check::<G::PathId>(); let _ = value == other; }
}
// file: u1_048.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathId) { fn check<V: Debug>() {} check::<G::PathId>(); format!("{:?}", value); }
}
// file: u1_049.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathId) { fn check<V: Hash>() {} check::<G::PathId>(); value.hash(&mut std::collections::hash_map::DefaultHasher::new()); }
}
// file: u1_050.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Copy>() {} check::<G::PathId>(); ; }
}
// file: u1_051.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: core::marker::Freeze>() {} need::<G::PathId>(); }
}
// file: u1_052.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Send>() {} check::<G::PathId>(); ; }
}
// file: u1_053.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: core::marker::StructuralPartialEq>() {} need::<G::PathId>(); }
}
// file: u1_054.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Sync>() {} check::<G::PathId>(); ; }
}
// file: u1_055.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Unpin>() {} check::<G::PathId>(); ; }
}
// file: u1_056.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: core::marker::UnsafeUnpin>() {} need::<G::PathId>(); }
}
// file: u1_057.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: RefUnwindSafe>() {} check::<G::PathId>(); ; }
}
// file: u1_058.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: UnwindSafe>() {} check::<G::PathId>(); ; }
}
// file: u1_059.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::Path<G::Pixels>) { fn check<V: Clone>() {} check::<G::Path<G::Pixels>>(); let _: G::Path<G::Pixels> = value.clone(); }
}
// file: u1_060.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathVertex<G::Pixels>) { fn check<V: Clone>() {} check::<G::PathVertex<G::Pixels>>(); let _: G::PathVertex<G::Pixels> = value.clone(); }
}
// file: u1_061.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::Path<G::Pixels>) { fn check<V: Debug>() {} check::<G::Path<G::Pixels>>(); format!("{:?}", value); }
}
// file: u1_062.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathVertex<G::Pixels>) { fn check<V: Debug>() {} check::<G::PathVertex<G::Pixels>>(); format!("{:?}", value); }
}
// file: u1_063.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: core::marker::Freeze>() {} need::<G::Path<G::Pixels>>(); }
}
// file: u1_064.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: core::marker::Freeze>() {} need::<G::PathVertex<G::Pixels>>(); }
}
// file: u1_065.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Send>() {} check::<G::Path<G::Pixels>>(); ; }
}
// file: u1_066.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Send>() {} check::<G::PathVertex<G::Pixels>>(); ; }
}
// file: u1_067.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Sync>() {} check::<G::Path<G::Pixels>>(); ; }
}
// file: u1_068.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Sync>() {} check::<G::PathVertex<G::Pixels>>(); ; }
}
// file: u1_069.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Unpin>() {} check::<G::Path<G::Pixels>>(); ; }
}
// file: u1_070.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Unpin>() {} check::<G::PathVertex<G::Pixels>>(); ; }
}
// file: u1_071.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: core::marker::UnsafeUnpin>() {} need::<G::Path<G::Pixels>>(); }
}
// file: u1_072.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: core::marker::UnsafeUnpin>() {} need::<G::PathVertex<G::Pixels>>(); }
}
// file: u1_073.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: RefUnwindSafe>() {} check::<G::Path<G::Pixels>>(); ; }
}
// file: u1_074.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: RefUnwindSafe>() {} check::<G::PathVertex<G::Pixels>>(); ; }
}
// file: u1_075.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: UnwindSafe>() {} check::<G::Path<G::Pixels>>(); ; }
}
// file: u1_076.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: UnwindSafe>() {} check::<G::PathVertex<G::Pixels>>(); ; }
}
// file: u1_077.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: equivalent::Equivalent<G::PathId>>() {} check::<G::PathId>(); ; }
}
// file: u1_078.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: hashbrown::Equivalent<G::PathId>>() {} check::<G::PathId>(); ; }
}
// file: u1_079.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: zerocopy::pointer::invariant::CastableFrom<G::Path<G::Pixels>, Initialized, Initialized>>() {} need::<G::Path<G::Pixels>>(); }
}
// file: u1_080.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: zerocopy::pointer::invariant::CastableFrom<G::PathId, Initialized, Initialized>>() {} need::<G::PathId>(); }
}
// file: u1_081.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: zerocopy::pointer::invariant::CastableFrom<G::PathVertex<G::Pixels>, Initialized, Initialized>>() {} need::<G::PathVertex<G::Pixels>>(); }
}
// file: u1_082.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: zerocopy::pointer::invariant::CastableFrom<G::Path<G::Pixels>, Uninit, Uninit>>() {} need::<G::Path<G::Pixels>>(); }
}
// file: u1_083.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: zerocopy::pointer::invariant::CastableFrom<G::PathId, Uninit, Uninit>>() {} need::<G::PathId>(); }
}
// file: u1_084.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: zerocopy::pointer::invariant::CastableFrom<G::PathVertex<G::Pixels>, Uninit, Uninit>>() {} need::<G::PathVertex<G::Pixels>>(); }
}
// file: u1_085.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::Path<G::Pixels>) { fn check<V: Into<G::Path<G::Pixels>>>() {} check::<G::Path<G::Pixels>>(); let _: G::Path<G::Pixels> = value.into(); }
}
// file: u1_086.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathId) { fn check<V: Into<G::PathId>>() {} check::<G::PathId>(); let _: G::PathId = value.into(); }
}
// file: u1_087.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathVertex<G::Pixels>) { fn check<V: Into<G::PathVertex<G::Pixels>>>() {} check::<G::PathVertex<G::Pixels>>(); let _: G::PathVertex<G::Pixels> = value.into(); }
}
// file: u1_088.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::Path<G::Pixels>) { fn check<V: TryFrom<G::Path<G::Pixels>>>() {} check::<G::Path<G::Pixels>>(); let _: Result<G::Path<G::Pixels>,<G::Path<G::Pixels> as TryFrom<G::Path<G::Pixels>>>::Error> = <G::Path<G::Pixels>>::try_from(value); }
}
// file: u1_089.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathId) { fn check<V: TryFrom<G::PathId>>() {} check::<G::PathId>(); let _: Result<G::PathId,<G::PathId as TryFrom<G::PathId>>::Error> = <G::PathId>::try_from(value); }
}
// file: u1_090.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathVertex<G::Pixels>) { fn check<V: TryFrom<G::PathVertex<G::Pixels>>>() {} check::<G::PathVertex<G::Pixels>>(); let _: Result<G::PathVertex<G::Pixels>,<G::PathVertex<G::Pixels> as TryFrom<G::PathVertex<G::Pixels>>>::Error> = <G::PathVertex<G::Pixels>>::try_from(value); }
}
// file: u1_091.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::Path<G::Pixels>) { fn check<V: TryInto<G::Path<G::Pixels>>>() {} check::<G::Path<G::Pixels>>(); let _: Result<G::Path<G::Pixels>,<G::Path<G::Pixels> as TryInto<G::Path<G::Pixels>>>::Error> = value.try_into(); }
}
// file: u1_092.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathId) { fn check<V: TryInto<G::PathId>>() {} check::<G::PathId>(); let _: Result<G::PathId,<G::PathId as TryInto<G::PathId>>::Error> = value.try_into(); }
}
// file: u1_093.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathVertex<G::Pixels>) { fn check<V: TryInto<G::PathVertex<G::Pixels>>>() {} check::<G::PathVertex<G::Pixels>>(); let _: Result<G::PathVertex<G::Pixels>,<G::PathVertex<G::Pixels> as TryInto<G::PathVertex<G::Pixels>>>::Error> = value.try_into(); }
}
// file: u1_094.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::Path<G::Pixels>) { fn check<V: ToOwned>() {} check::<G::Path<G::Pixels>>(); let owned: <G::Path<G::Pixels> as ToOwned>::Owned = value.to_owned(); let _: G::Path<G::Pixels> = owned; }
}
// file: u1_095.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathId) { fn check<V: ToOwned>() {} check::<G::PathId>(); let owned: <G::PathId as ToOwned>::Owned = value.to_owned(); let _: G::PathId = owned; }
}
// file: u1_096.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathVertex<G::Pixels>) { fn check<V: ToOwned>() {} check::<G::PathVertex<G::Pixels>>(); let owned: <G::PathVertex<G::Pixels> as ToOwned>::Owned = value.to_owned(); let _: G::PathVertex<G::Pixels> = owned; }
}
// file: u1_097.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::Path<G::Pixels>) { fn check<V: Any>() {} check::<G::Path<G::Pixels>>(); Any::type_id(&value); }
}
// file: u1_098.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathId) { fn check<V: Any>() {} check::<G::PathId>(); Any::type_id(&value); }
}
// file: u1_099.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathVertex<G::Pixels>) { fn check<V: Any>() {} check::<G::PathVertex<G::Pixels>>(); Any::type_id(&value); }
}
// file: u1_100.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::Path<G::Pixels>) { fn check<V: Borrow<G::Path<G::Pixels>>>() {} check::<G::Path<G::Pixels>>(); let _: &G::Path<G::Pixels> = Borrow::borrow(&value); }
}
// file: u1_101.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathId) { fn check<V: Borrow<G::PathId>>() {} check::<G::PathId>(); let _: &G::PathId = Borrow::borrow(&value); }
}
// file: u1_102.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathVertex<G::Pixels>) { fn check<V: Borrow<G::PathVertex<G::Pixels>>>() {} check::<G::PathVertex<G::Pixels>>(); let _: &G::PathVertex<G::Pixels> = Borrow::borrow(&value); }
}
// file: u1_103.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::Path<G::Pixels>) { fn check<V: BorrowMut<G::Path<G::Pixels>>>() {} check::<G::Path<G::Pixels>>(); let _: &mut G::Path<G::Pixels> = BorrowMut::borrow_mut(&mut value); }
}
// file: u1_104.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathId) { fn check<V: BorrowMut<G::PathId>>() {} check::<G::PathId>(); let _: &mut G::PathId = BorrowMut::borrow_mut(&mut value); }
}
// file: u1_105.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathVertex<G::Pixels>) { fn check<V: BorrowMut<G::PathVertex<G::Pixels>>>() {} check::<G::PathVertex<G::Pixels>>(); let _: &mut G::PathVertex<G::Pixels> = BorrowMut::borrow_mut(&mut value); }
}
// file: u1_106.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: core::clone::CloneToUninit>() {} need::<G::Path<G::Pixels>>(); }
}
// file: u1_107.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: core::clone::CloneToUninit>() {} need::<G::PathId>(); }
}
// file: u1_108.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: core::clone::CloneToUninit>() {} need::<G::PathVertex<G::Pixels>>(); }
}
// file: u1_109.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::Path<G::Pixels>) { fn check<V: From<G::Path<G::Pixels>>>() {} check::<G::Path<G::Pixels>>(); <G::Path<G::Pixels>>::from(value); }
}
// file: u1_110.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathId) { fn check<V: From<G::PathId>>() {} check::<G::PathId>(); <G::PathId>::from(value); }
}
// file: u1_111.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:G::PathVertex<G::Pixels>) { fn check<V: From<G::PathVertex<G::Pixels>>>() {} check::<G::PathVertex<G::Pixels>>(); <G::PathVertex<G::Pixels>>::from(value); }
}
// file: u1_112.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: crossbeam_epoch::Pointable>() {} check::<G::Path<G::Pixels>>(); ; }
}
// file: u1_113.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: crossbeam_epoch::Pointable>() {} check::<G::PathId>(); ; }
}
// file: u1_114.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: crossbeam_epoch::Pointable>() {} check::<G::PathVertex<G::Pixels>>(); ; }
}
// file: u1_115.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: dyn_clone::DynClone>() {} check::<G::Path<G::Pixels>>(); ; }
}
// file: u1_116.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: dyn_clone::DynClone>() {} check::<G::PathId>(); ; }
}
// file: u1_117.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: dyn_clone::DynClone>() {} check::<G::PathVertex<G::Pixels>>(); ; }
}
// file: u1_118.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: either::IntoEither>() {} check::<G::Path<G::Pixels>>(); ; }
}
// file: u1_119.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: either::IntoEither>() {} check::<G::PathId>(); ; }
}
// file: u1_120.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: either::IntoEither>() {} check::<G::PathVertex<G::Pixels>>(); ; }
}
// file: u1_121.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: objc2::rc::autorelease::AutoreleaseSafe>() {} need::<G::Path<G::Pixels>>(); }
}
// file: u1_122.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: objc2::rc::autorelease::AutoreleaseSafe>() {} need::<G::PathId>(); }
}
// file: u1_123.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: objc2::rc::autorelease::AutoreleaseSafe>() {} need::<G::PathVertex<G::Pixels>>(); }
}
// file: u1_124.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: tracing::Instrument>() {} check::<G::Path<G::Pixels>>(); ; }
}
// file: u1_125.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: tracing::Instrument>() {} check::<G::PathId>(); ; }
}
// file: u1_126.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: tracing::Instrument>() {} check::<G::PathVertex<G::Pixels>>(); ; }
}
// file: u1_127.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: tracing::instrument::WithSubscriber>() {} check::<G::Path<G::Pixels>>(); ; }
}
// file: u1_128.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: tracing::instrument::WithSubscriber>() {} check::<G::PathId>(); ; }
}
// file: u1_129.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: tracing::instrument::WithSubscriber>() {} check::<G::PathVertex<G::Pixels>>(); ; }
}
// file: u1_130.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: yoke::erased::ErasedDestructor>() {} need::<G::Path<G::Pixels>>(); }
}
// file: u1_131.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: yoke::erased::ErasedDestructor>() {} need::<G::PathId>(); }
}
// file: u1_132.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: yoke::erased::ErasedDestructor>() {} need::<G::PathVertex<G::Pixels>>(); }
}
// file: u1_133.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: zerocopy::pointer::invariant::Read<Exclusive, BecauseExclusive>>() {} need::<G::Path<G::Pixels>>(); }
}
// file: u1_134.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: zerocopy::pointer::invariant::Read<Exclusive, BecauseExclusive>>() {} need::<G::PathId>(); }
}
// file: u1_135.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: zerocopy::pointer::invariant::Read<Exclusive, BecauseExclusive>>() {} need::<G::PathVertex<G::Pixels>>(); }
}
// file: u1_136.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: ppv_lite86::types::VZip<G::Path<G::Pixels>>>() {} need::<G::Path<G::Pixels>>(); }
}
// file: u1_137.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: ppv_lite86::types::VZip<G::PathId>>() {} need::<G::PathId>(); }
}
// file: u1_138.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: ppv_lite86::types::VZip<G::PathVertex<G::Pixels>>>() {} need::<G::PathVertex<G::Pixels>>(); }
}
// file: u1_139.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check() { <G::Path<G::Pixels> as Pointable>::ALIGN; }
}
// file: u1_140.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check() { <G::PathId as Pointable>::ALIGN; }
}
// file: u1_141.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check() { <G::PathVertex<G::Pixels> as Pointable>::ALIGN; }
}
// file: u1_142.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check(value:G::Path<G::Pixels>) { let _: Box<G::Path<G::Pixels>> = dyn_clone::clone_box(&value); }
}
// file: u1_146.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check(value:G::Path<G::Pixels>,mut dest:G::Path<G::Pixels>) { value.clone_into(&mut dest); }
}
// file: u1_154.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use ppv_lite86::types::VZip; type V = G::Path<G::Pixels>; fn check(value:G::Path<G::Pixels>) { let out: V = value.vzip(); }
}
// file: u1_155.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check(value:G::PathId) { let _: Box<G::PathId> = dyn_clone::clone_box(&value); }
}
// file: u1_159.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check(value:G::PathId,mut dest:G::PathId) { value.clone_into(&mut dest); }
}
// file: u1_161.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check(id:G::PathId,other_id:G::PathId) { equivalent::Equivalent::equivalent(&id, &other_id); }
}
// file: u1_162.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check(id:G::PathId,other_id:G::PathId) { hashbrown::Equivalent::equivalent(&id, &other_id); }
}
// file: u1_171.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use ppv_lite86::types::VZip; type V = G::PathId; fn check(value:G::PathId) { let out: V = value.vzip(); }
}
// file: u1_172.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check(value:G::PathVertex<G::Pixels>) { let _: Box<G::PathVertex<G::Pixels>> = dyn_clone::clone_box(&value); }
}
// file: u1_176.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check(value:G::PathVertex<G::Pixels>,mut dest:G::PathVertex<G::Pixels>) { value.clone_into(&mut dest); }
}
// file: u1_184.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use ppv_lite86::types::VZip; type V = G::PathVertex<G::Pixels>; fn check(value:G::PathVertex<G::Pixels>) { let out: V = value.vzip(); }
}
// file: u1_187.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check() { type Output = <G::Path<G::Pixels> as Pointable>::Init; }
}
// file: u1_191.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check() { type Output = <G::PathId as Pointable>::Init; }
}
// file: u1_195.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check() { type Output = <G::PathVertex<G::Pixels> as Pointable>::Init; }
}
// file: u1_197.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use core::clone::CloneToUninit; fn check(value:G::Path<G::Pixels>,dst:*mut u8) { unsafe { value.clone_to_uninit(dst) }; }
}
// file: u1_198.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(ptr:usize) { unsafe { <G::Path<G::Pixels> as Pointable>::deref(ptr) }; }
}
// file: u1_199.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(ptr:usize) { unsafe { <G::Path<G::Pixels> as Pointable>::deref_mut(ptr) }; }
}
// file: u1_200.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(ptr:usize) { unsafe { <G::Path<G::Pixels> as Pointable>::drop(ptr) }; }
}
// file: u1_201.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(value:G::Path<G::Pixels>) { unsafe { <G::Path<G::Pixels> as Pointable>::init(value) }; }
}
// file: u1_202.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use core::clone::CloneToUninit; fn check(value:G::PathId,dst:*mut u8) { unsafe { value.clone_to_uninit(dst) }; }
}
// file: u1_203.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(ptr:usize) { unsafe { <G::PathId as Pointable>::deref(ptr) }; }
}
// file: u1_204.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(ptr:usize) { unsafe { <G::PathId as Pointable>::deref_mut(ptr) }; }
}
// file: u1_205.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(ptr:usize) { unsafe { <G::PathId as Pointable>::drop(ptr) }; }
}
// file: u1_206.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(value:G::PathId) { unsafe { <G::PathId as Pointable>::init(value) }; }
}
// file: u1_207.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use core::clone::CloneToUninit; fn check(value:G::PathVertex<G::Pixels>,dst:*mut u8) { unsafe { value.clone_to_uninit(dst) }; }
}
// file: u1_208.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(ptr:usize) { unsafe { <G::PathVertex<G::Pixels> as Pointable>::deref(ptr) }; }
}
// file: u1_209.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(ptr:usize) { unsafe { <G::PathVertex<G::Pixels> as Pointable>::deref_mut(ptr) }; }
}
// file: u1_210.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(ptr:usize) { unsafe { <G::PathVertex<G::Pixels> as Pointable>::drop(ptr) }; }
}
// file: u1_211.rs
mod probe {
use super::*;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(value:G::PathVertex<G::Pixels>) { unsafe { <G::PathVertex<G::Pixels> as Pointable>::init(value) }; }
}
// file: u1_212.rs
mod probe {
use super::*;
fn check(window:&mut G::Window,background:G::Background,builder:G::PathBuilder) { window.paint_path(builder.build().unwrap(), background); }
}
// file: u1_213.rs
mod probe {
use super::*;
fn check(window:&mut G::Window,background:G::Background,a:G::Point<G::Pixels>,b:G::Point<G::Pixels>,c:G::Point<G::Pixels>) { let mut p = G::Path::new(a); p.line_to(b); window.paint_path(p, background); }
}
// file: u1_214.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder,other:G::PathBuilder) { let mut path = builder.build().unwrap(); path.vertices.push(other.build().unwrap().vertices.pop().unwrap()); }
}
// file: u1_215.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder) { builder.with_style(G::PathStyle::Fill(G::FillOptions::default())); }
}
// file: u1_216.rs
mod probe {
use super::*;
fn check(builder:G::PathBuilder) { builder.with_style(G::PathStyle::Stroke(G::StrokeOptions::default())); }
}
// file: u1_217.rs
mod probe {
use super::*;
fn check(lyon_fill:lyon_tessellation::FillOptions) { let _: G::FillOptions = lyon_fill; }
}
// file: u1_218.rs
mod probe {
use super::*;
fn check(lyon_stroke:lyon_tessellation::StrokeOptions) { let _: G::StrokeOptions = lyon_stroke; }
}
```

</details>

<details><summary>T2 sources</summary>

```rust
// file: u2_001.rs
mod probe {
use super::*;
use G::IntoElement; fn accepts_into_element<T:G::IntoElement>(_:T) {} fn take<E: G::Element>(e: E) { accepts_into_element(e); }
}
// file: u2_002.rs
mod probe {
use super::*;
use G::IntoElement; fn accepts_into_element<T:G::IntoElement>(_:T) {} fn take<E: G::prelude::Element>(e: E) { accepts_into_element(e); }
}
// file: u2_003.rs
mod probe {
use super::*;
struct LocalElement;
impl G::Element for LocalElement {
 type RequestLayoutState = (); type PrepaintState = ();
 fn id(&self)->Option<G::ElementId>{None}
 fn source_location(&self)->Option<&'static std::panic::Location<'static>>{None}
 fn request_layout(&mut self,_:Option<&G::GlobalElementId>,_:Option<&G::InspectorElementId>,_:&mut G::Window,_:&mut G::App)->(G::LayoutId,()){unimplemented!()}
 fn prepaint(&mut self,_:Option<&G::GlobalElementId>,_:Option<&G::InspectorElementId>,_:G::Bounds<G::Pixels>,_:&mut (),_:&mut G::Window,_:&mut G::App){}
 fn paint(&mut self,_:Option<&G::GlobalElementId>,_:Option<&G::InspectorElementId>,_:G::Bounds<G::Pixels>,_:&mut (),_:&mut (),_:&mut G::Window,_:&mut G::App){}
}
impl G::IntoElement for LocalElement { type Element = Self; fn into_element(self) -> Self { self } }
}
// file: u2_004.rs
mod probe {
use super::*;
struct LocalElement;
impl G::Element for LocalElement {
 type RequestLayoutState = (); type PrepaintState = ();
 fn id(&self)->Option<G::ElementId>{None}
 fn source_location(&self)->Option<&'static std::panic::Location<'static>>{None}
 fn request_layout(&mut self,_:Option<&G::GlobalElementId>,_:Option<&G::InspectorElementId>,_:&mut G::Window,_:&mut G::App)->(G::LayoutId,()){unimplemented!()}
 fn prepaint(&mut self,_:Option<&G::GlobalElementId>,_:Option<&G::InspectorElementId>,_:G::Bounds<G::Pixels>,_:&mut (),_:&mut G::Window,_:&mut G::App){}
 fn paint(&mut self,_:Option<&G::GlobalElementId>,_:Option<&G::InspectorElementId>,_:G::Bounds<G::Pixels>,_:&mut (),_:&mut (),_:&mut G::Window,_:&mut G::App){}
}
impl G::IntoElement for LocalElement { type Element = G::Div; fn into_element(self) -> G::Div { G::div() } }
}
// file: u2_005.rs
mod probe {
use super::*;
use G::IntoElement; fn accepts_into_element<T:G::IntoElement>(_:T) {} fn convert<E: G::Element>(e: E) -> E::Element { e.into_element() }
}
// file: u2_006.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:&'static str) { let out: <&'static str as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: &'static str = out; }
}
// file: u2_007.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:&'static str) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_010.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Anchored) { let out: <G::Anchored as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::Anchored = out; }
}
// file: u2_011.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Anchored) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_014.rs
mod probe {
use super::*;
use G::IntoElement; fn check<E:G::IntoElement+'static>(value:G::AnimationElement<E>) { let out: <G::AnimationElement<E> as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::AnimationElement<E> = out; }
}
// file: u2_015.rs
mod probe {
use super::*;
use G::IntoElement; fn check<E:G::IntoElement+'static>(value:G::AnimationElement<E>) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_018.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::AnyElement) { let out: <G::AnyElement as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::AnyElement = out; }
}
// file: u2_019.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::AnyElement) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_022.rs
mod probe {
use super::*;
use G::IntoElement; fn check<T:'static>(value:G::Canvas<T>) { let out: <G::Canvas<T> as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::Canvas<T> = out; }
}
// file: u2_023.rs
mod probe {
use super::*;
use G::IntoElement; fn check<T:'static>(value:G::Canvas<T>) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_026.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::ContainerQuery) { let out: <G::ContainerQuery as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::ContainerQuery = out; }
}
// file: u2_027.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::ContainerQuery) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_030.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Deferred) { let out: <G::Deferred as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::Deferred = out; }
}
// file: u2_031.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Deferred) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_034.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Div) { let out: <G::Div as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::Div = out; }
}
// file: u2_035.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Div) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_038.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Empty) { let out: <G::Empty as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::Empty = out; }
}
// file: u2_039.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Empty) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_042.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::ImageCacheElement) { let out: <G::ImageCacheElement as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::ImageCacheElement = out; }
}
// file: u2_043.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::ImageCacheElement) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_046.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Img) { let out: <G::Img as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::Img = out; }
}
// file: u2_047.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Img) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_050.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::InteractiveText) { let out: <G::InteractiveText as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::InteractiveText = out; }
}
// file: u2_051.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::InteractiveText) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_054.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::List) { let out: <G::List as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::List = out; }
}
// file: u2_055.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::List) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_058.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::SharedString) { let out: <G::SharedString as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::SharedString = out; }
}
// file: u2_059.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::SharedString) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_062.rs
mod probe {
use super::*;
use G::IntoElement; fn check<E:G::IntoElement+'static>(value:G::SpringAnimationElement<E>) { let out: <G::SpringAnimationElement<E> as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::SpringAnimationElement<E> = out; }
}
// file: u2_063.rs
mod probe {
use super::*;
use G::IntoElement; fn check<E:G::IntoElement+'static>(value:G::SpringAnimationElement<E>) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_066.rs
mod probe {
use super::*;
use G::IntoElement; fn check<E:G::Element>(value:G::Stateful<E>) { let out: <G::Stateful<E> as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::Stateful<E> = out; }
}
// file: u2_067.rs
mod probe {
use super::*;
use G::IntoElement; fn check<E:G::Element>(value:G::Stateful<E>) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_070.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::StyledText) { let out: <G::StyledText as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::StyledText = out; }
}
// file: u2_071.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::StyledText) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_074.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Surface) { let out: <G::Surface as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::Surface = out; }
}
// file: u2_075.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Surface) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_078.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Svg) { let out: <G::Svg as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::Svg = out; }
}
// file: u2_079.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Svg) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_082.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Text) { let out: <G::Text as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::Text = out; }
}
// file: u2_083.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::Text) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_086.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::UniformList) { let out: <G::UniformList as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: G::UniformList = out; }
}
// file: u2_087.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:G::UniformList) { let _: G::AnyElement = value.into_any_element(); }
}
// file: u2_090.rs
mod probe {
use super::*; use gpui_base as B;
use G::IntoElement; fn check(value:B::Positioner) { let out: <B::Positioner as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: B::Positioner = out; }
}
// file: u2_093.rs
mod probe {
use super::*; use gpui_base as B;
use G::IntoElement; fn check(value:B::RoundedFrameCover) { let out: <B::RoundedFrameCover as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: B::RoundedFrameCover = out; }
}
// file: u2_096.rs
mod probe {
use super::*; use gpui_base as B;
use G::IntoElement; fn check(value:B::ScrollBounce) { let out: <B::ScrollBounce as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: B::ScrollBounce = out; }
}
// file: u2_099.rs
mod probe {
use super::*;
use G::IntoElement; fn check<H:K::scroll::ScrollbarHandle+Clone>(value:K::scroll::ScrollableMask<H>) { let out: <K::scroll::ScrollableMask<H> as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: K::scroll::ScrollableMask<H> = out; }
}
// file: u2_102.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:K::scroll::Scrollbar) { let out: <K::scroll::Scrollbar as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: K::scroll::Scrollbar = out; }
}
// file: u2_105.rs
mod probe {
use super::*; use gpui_base as B;
use G::IntoElement; fn check(value:B::SelectableText) { let out: <B::SelectableText as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: B::SelectableText = out; }
}
// file: u2_108.rs
mod probe {
use super::*; use gpui_base as B;
use G::IntoElement; fn check(value:B::TextSelectionLayer) { let out: <B::TextSelectionLayer as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: B::TextSelectionLayer = out; }
}
// file: u2_111.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:K::VirtualList) { let out: <K::VirtualList as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: K::VirtualList = out; }
}
// file: u2_114.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:K::plot::PlotAppearScope) { let out: <K::plot::PlotAppearScope as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: K::plot::PlotAppearScope = out; }
}
// file: u2_117.rs
mod probe {
use super::*;
use G::IntoElement; fn check<P:K::plot::Plot+'static>(value:K::plot::PlotElement<P>) { let out: <K::plot::PlotElement<P> as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: K::plot::PlotElement<P> = out; }
}
// file: u2_120.rs
mod probe {
use super::*;
use G::IntoElement; fn check<T:'static,E:G::Render+'static>(value:K::resizable::ResizeHandle<T,E>) { let out: <K::resizable::ResizeHandle<T,E> as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: K::resizable::ResizeHandle<T,E> = out; }
}
// file: u2_123.rs
mod probe {
use super::*;
use G::IntoElement; fn check<E:G::ParentElement+G::Styled+G::IntoElement+'static>(value:K::menu::ContextMenu<E>) { let out: <K::menu::ContextMenu<E> as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: K::menu::ContextMenu<E> = out; }
}
// file: u2_126.rs
mod probe {
use super::*;
use G::IntoElement; fn check(value:K::text::TextView) { let out: <K::text::TextView as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: K::text::TextView = out; }
}
// file: u2_129.rs
mod probe {
use super::*; use gpui_base as B;
use G::IntoElement; fn check(value:B::MotionReveal) { let out: <B::MotionReveal as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: B::MotionReveal = out; }
}
// file: u2_132.rs
mod probe {
use super::*; use gpui_base as B;
use G::IntoElement; fn check(value:B::text::TextView) { let out: <B::text::TextView as G::IntoElement>::Element = G::IntoElement::into_element(value); let _: B::text::TextView = out; }
}
```

</details>

<details><summary>T3 sources</summary>

```rust
// file: u3_001.rs
mod probe {
use super::*;
fn check(size:G::Size<G::Pixels>,app:&G::App) { let bounds = G::WindowBounds::centered(size, app); }
}
// file: u3_002.rs
mod probe {
use super::*;
fn check() { let _: fn(G::Size<G::Pixels>, &G::App) -> G::WindowBounds = G::WindowBounds::centered; }
}
```

</details>

<details><summary>T4 sources</summary>

```rust
// file: u4_001.rs
mod probe {
use super::*;
use G::Platform; fn check(obj:&G::App,id:&str) { obj.dismiss_system_notification(id); }
}
// file: u4_002.rs
mod probe {
use super::*;
use G::Platform; fn check(obj:&G::App,id:&str) { let (): () = obj.dismiss_system_notification(id); }
}
// file: u4_003.rs
mod probe {
use super::*;
use G::Platform; fn check() { let _: fn(&G::App, &str) = G::App::dismiss_system_notification; }
}
// file: u4_004.rs
mod probe {
use super::*;
use G::Platform; fn check<P:G::Platform>(obj:&P,id:&str) { obj.dismiss_system_notification(id); }
}
// file: u4_005.rs
mod probe {
use super::*;
use G::Platform; fn check<P:G::Platform>(obj:&P,id:&str) { let (): () = obj.dismiss_system_notification(id); }
}
// file: u4_006.rs
mod probe {
use super::*;
use G::Platform; fn check<P:G::Platform>() { let _: fn(&P, &str) = P::dismiss_system_notification; }
}
// file: u4_007.rs
mod probe {
use super::*;
use G::Platform; fn check(obj:&G::VisualTestPlatform,id:&str) { obj.dismiss_system_notification(id); }
}
// file: u4_008.rs
mod probe {
use super::*;
use G::Platform; fn check(obj:&G::VisualTestPlatform,id:&str) { let (): () = obj.dismiss_system_notification(id); }
}
// file: u4_009.rs
mod probe {
use super::*;
use G::Platform; fn check() { let _: fn(&G::VisualTestPlatform, &str) = G::VisualTestPlatform::dismiss_system_notification; }
}
// file: u4_010.rs
mod probe {
use super::*;
struct Provider; fn dismiss(_: &str) {} impl G::Platform for Provider { fn dismiss_system_notification(&self, id: &str) { dismiss(id); } }
}
```

</details>

<details><summary>T5 sources</summary>

```rust
// file: u5_001.rs
mod probe {
use super::*;
fn check(ts: &G::WindowTextSystem, size: G::Pixels, runs: &[G::TextRun], width: Option<G::Pixels>) { ts.layout_line("sample", size, runs, width); }
}
// file: u5_002.rs
mod probe {
use super::*;
fn check(ts: &G::WindowTextSystem, size: G::Pixels, runs: &[G::TextRun], width: Option<G::Pixels>) { let s = String::from("sample"); ts.layout_line(s.as_str(), size, runs, width); }
}
// file: u5_003.rs
mod probe {
use super::*;
fn check(ts: &G::WindowTextSystem, size: G::Pixels, runs: &[G::TextRun], width: Option<G::Pixels>,owned_string:String) { ts.layout_line(&owned_string, size, runs, width); }
}
// file: u5_004.rs
mod probe {
use super::*;
struct Wrapper(String); impl std::ops::Deref for Wrapper { type Target=str; fn deref(&self)->&str { &self.0 } } fn check(ts: &G::WindowTextSystem, size: G::Pixels, runs: &[G::TextRun], width: Option<G::Pixels>,wrapper:Wrapper) { ts.layout_line(&wrapper, size, runs, width); }
}
// file: u5_005.rs
mod probe {
use super::*;
use std::sync::Arc; fn check() { let _: fn(&G::WindowTextSystem, &str, G::Pixels, &[G::TextRun], Option<G::Pixels>) -> Arc<G::LineLayout> = G::WindowTextSystem::layout_line; }
}
```

</details>

<details><summary>T6 sources</summary>

```rust
// file: u6_001.rs
mod probe {
use super::*;
fn check(scaled:G::Path<G::ScaledPixels>) { let _: G::Primitive = scaled.into(); }
}
// file: u6_002.rs
mod probe {
use super::*;
fn check(scaled:G::Path<G::ScaledPixels>) { let p = G::Primitive::from(scaled); }
}
// file: u6_003.rs
mod probe {
use super::*;
fn check(scaled:G::Path<G::ScaledPixels>) { G::Primitive::Path(scaled); }
}
// file: u6_004.rs
mod probe {
use super::*;
fn check(prim:G::Primitive) { if let G::Primitive::Path(p) = prim { let _: G::Path<G::ScaledPixels> = p; }; }
}
// file: u6_005.rs
mod probe {
use super::*;
fn check(scene:G::Scene) { let _: &[G::Path<G::ScaledPixels>] = &scene.paths; }
}
// file: u6_006.rs
mod probe {
use super::*;
fn check(mut scene:G::Scene,scaled:G::Path<G::ScaledPixels>) { scene.paths.push(scaled); }
}
// file: u6_007.rs
mod probe {
use super::*;
fn check(scene:G::Scene) { let layers = &scene.layers; }
}
// file: u6_008.rs
mod probe {
use super::*;
fn check(mut scene:G::Scene,other:G::Scene) { scene.layers = other.layers; }
}
// file: u6_009.rs
mod probe {
use super::*;
fn consume_layer_content(_:G::LayerContent) {} fn check(scene:G::Scene) { let content = scene.into(); consume_layer_content(content); }
}
// file: u6_010.rs
mod probe {
use super::*;
fn consume_layer_content(_:G::LayerContent) {} fn check(scene:G::Scene) { consume_layer_content(From::from(scene)); }
}
// file: u6_011.rs
mod probe {
use super::*;
fn check(mut sprite:G::MonochromeSprite) { let value: u32 = sprite.pad; }
}
// file: u6_012.rs
mod probe {
use super::*;
fn check(mut sprite:G::MonochromeSprite) { sprite.pad = 0u32; }
}
// file: u6_013.rs
mod probe {
use super::*;
fn check(old:G::MonochromeSprite,value:u32) { G::MonochromeSprite { pad: value, ..old }; }
}
// file: u6_014.rs
mod probe {
use super::*;
fn check(mut shadow:G::Shadow) { let value = shadow.element_bounds; }
}
// file: u6_015.rs
mod probe {
use super::*;
fn check(mut shadow:G::Shadow,value:G::Bounds<G::ScaledPixels>) { shadow.element_bounds = value; }
}
// file: u6_016.rs
mod probe {
use super::*;
fn check(old:G::Shadow,value:G::Bounds<G::ScaledPixels>) { G::Shadow { element_bounds: value, ..old }; }
}
// file: u6_017.rs
mod probe {
use super::*;
fn check(mut shadow:G::Shadow) { let value = shadow.element_corner_radii; }
}
// file: u6_018.rs
mod probe {
use super::*;
fn check(mut shadow:G::Shadow,value:G::Corners<G::ScaledPixels>) { shadow.element_corner_radii = value; }
}
// file: u6_019.rs
mod probe {
use super::*;
fn check(old:G::Shadow,value:G::Corners<G::ScaledPixels>) { G::Shadow { element_corner_radii: value, ..old }; }
}
// file: u6_020.rs
mod probe {
use super::*;
fn check(mut shadow:G::Shadow) { let value: u32 = shadow.inset; }
}
// file: u6_021.rs
mod probe {
use super::*;
fn check(mut shadow:G::Shadow) { shadow.inset = 0u32; }
}
// file: u6_022.rs
mod probe {
use super::*;
fn check(old:G::Shadow,value:u32) { G::Shadow { inset: value, ..old }; }
}
```

</details>

<details><summary>T7 sources</summary>

```rust
// file: u7_001.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn weekday_of<T>(_:fn(i32,u32,T,u8)->Option<D>)->T {unimplemented!()} fn check(base_calendar:gpui_base::Calendar) { let weekday = weekday_of(D::from_weekday_of_month_opt); base_calendar.first_day_of_week(weekday); }
}
// file: u7_002.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut cal:CalendarState,cx:&mut G::Context<CalendarState>) { let (d,e)=(D::MIN,D::MAX); cal.activate_date(d, cx); }
}
// file: u7_003.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut cal:CalendarState) { let _: Vec<Vec<D>> = cal.days(); }
}
// file: u7_004.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut cal:CalendarState) { let _: Option<D> = cal.keyboard_cursor(); }
}
// file: u7_005.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut cal:CalendarState) { let _: Vec<Vec<Vec<D>>> = cal.month_days(); }
}
// file: u7_006.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut cal:CalendarState) { let (d,e)=(D::MIN,D::MAX); cal.select_date(d); }
}
// file: u7_007.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut cal:CalendarState,cx:&mut G::Context<CalendarState>) { let (d,e)=(D::MIN,D::MAX); cal.set_keyboard_cursor(Some(d), cx); }
}
// file: u7_008.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut cal:CalendarState) { let _: D = cal.today(); }
}
// file: u7_009.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(date:Date) { let _: Option<D> = date.end(); }
}
// file: u7_010.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(date:Date) { let (d,e)=(D::MIN,D::MAX); date.is_active(&d); }
}
// file: u7_011.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(date:Date) { let (d,e)=(D::MIN,D::MAX); date.is_in_range(&d); }
}
// file: u7_012.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(date:Date) { let _: Option<D> = date.start(); }
}
// file: u7_013.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { Matcher::custom(|v: &D| *v == D::MIN); }
}
// file: u7_014.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); Matcher::interval(Some(d), Some(e)); }
}
// file: u7_015.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(matcher:Matcher) { let (d,e)=(D::MIN,D::MAX); matcher.matched(&d); }
}
// file: u7_016.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); Matcher::range(Some(d), Some(e)); }
}
// file: u7_017.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut field:TimeFieldState,window:&mut G::Window,cx:&mut G::Context<TimeFieldState>) { let (d,e)=(D::MIN,D::MAX); let time=d.and_hms_opt(1,2,3).unwrap().time(); field.set_time(time, window, cx); }
}
// file: u7_018.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn same<T>(_:T,_:T) {} fn check(mut field:TimeFieldState) { let (d,e)=(D::MIN,D::MAX); let time=d.and_hms_opt(1,2,3).unwrap().time(); same(time, field.time()); }
}
// file: u7_019.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn same<T>(_:T,_:T) {} fn check(precision:TimePrecision) { let (d,e)=(D::MIN,D::MAX); let time=d.and_hms_opt(1,2,3).unwrap().time(); same(time, precision.truncate(time)); }
}
// file: u7_020.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); Date::from((d,e)); }
}
// file: u7_021.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); let _: Date = (d,e).into(); }
}
// file: u7_022.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); Date::from(d); }
}
// file: u7_023.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); let _: Date = d.into(); }
}
// file: u7_024.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let _: Matcher = (|_: &D| true).into(); }
}
// file: u7_025.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); Date::Range(Some(d), Some(e)); }
}
// file: u7_026.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn take_day(_:D) {} fn check(date:Date) { if let Date::Range(Some(a), _) = date { take_day(a); }; }
}
// file: u7_027.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); Date::Single(Some(d)); }
}
// file: u7_028.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn take_day(_:D) {} fn check(date:Date) { if let Date::Single(Some(a)) = date { take_day(a); }; }
}
// file: u7_029.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { Matcher::Custom(Box::new(|_: &D| true)); }
}
// file: u7_030.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(matcher:Matcher) { let (d,e)=(D::MIN,D::MAX); if let Matcher::Custom(f) = matcher { f(&d); }; }
}
// file: u7_031.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); let time=d.and_hms_opt(1,2,3).unwrap().time(); TimeFieldEvent::Change(time); }
}
// file: u7_032.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn same<T>(_:T,_:T) {} fn check(event:TimeFieldEvent) { let (d,e)=(D::MIN,D::MAX); let time=d.and_hms_opt(1,2,3).unwrap().time(); if let TimeFieldEvent::Change(t) = event { same(time, t); }; }
}
// file: u7_033.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn weekday_of<T>(_:fn(i32,u32,T,u8)->Option<D>)->T {unimplemented!()} fn check(calendar:Calendar) { let weekday = weekday_of(D::from_weekday_of_month_opt); calendar.first_day_of_week(weekday); }
}
// file: u7_034.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut picker:DatePickerState) { let (d,e)=(D::MIN,D::MAX); let time=d.and_hms_opt(1,2,3).unwrap().time(); picker.default_time(time); }
}
// file: u7_035.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn weekday_of<T>(_:fn(i32,u32,T,u8)->Option<D>)->T {unimplemented!()} fn check(mut picker:DatePickerState) { let weekday = weekday_of(D::from_weekday_of_month_opt); picker.first_day_of_week(weekday); }
}
// file: u7_036.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn weekday_of<T>(_:fn(i32,u32,T,u8)->Option<D>)->T {unimplemented!()} fn check(mut picker:DatePickerState,cx:&mut G::Context<DatePickerState>) { let weekday = weekday_of(D::from_weekday_of_month_opt); picker.set_week_start(weekday, cx); }
}
// file: u7_037.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut picker:DatePickerState) { D::MIN.week(picker.week_start()); }
}
// file: u7_038.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); DateRangePreset::range("Days", d, e); }
}
// file: u7_039.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); DateRangePreset::single("Day", d); }
}
// file: u7_040.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn same<T>(_:T,_:T) {} fn check(dt:DateTime) { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); same(Some(a), dt.end()); }
}
// file: u7_041.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn same<T>(_:T,_:T) {} fn check(dt:DateTime) { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); same(Some(a), dt.start()); }
}
// file: u7_042.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); DateTime::from((a,b)); }
}
// file: u7_043.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn same<T>(_:T,_:T) {} fn check() { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); let _: DateTime = (a,b).into(); }
}
// file: u7_044.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); DateTime::from(a); }
}
// file: u7_045.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn same<T>(_:T,_:T) {} fn check() { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); let _: DateTime = a.into(); }
}
// file: u7_046.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); DateRangePresetValue::Range(d,e); }
}
// file: u7_047.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn take_day(_:D) {} fn check(value:DateRangePresetValue) { if let DateRangePresetValue::Range(d,_) = value { take_day(d); }; }
}
// file: u7_048.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); DateRangePresetValue::Single(d); }
}
// file: u7_049.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn take_day(_:D) {} fn check(value:DateRangePresetValue) { if let DateRangePresetValue::Single(d) = value { take_day(d); }; }
}
// file: u7_050.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); DateTime::Range(Some(a),Some(b)); }
}
// file: u7_051.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn same<T>(_:T,_:T) {} fn check(dt:DateTime) { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); if let DateTime::Range(Some(t),_) = dt { same(a, t); }; }
}
// file: u7_052.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); DateTime::Single(Some(a)); }
}
// file: u7_053.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn same<T>(_:T,_:T) {} fn check(dt:DateTime) { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); if let DateTime::Single(Some(t)) = dt { same(a, t); }; }
}
// file: u7_054.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(event:CalendarEvent) { if let CalendarEvent::Selected(v) = event { let _: Option<D> = v.start(); }; }
}
// file: u7_055.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut cal:CalendarState) { cal.disabled_matcher(|_: &D| false); }
}
// file: u7_056.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut cal:CalendarState,window:&mut G::Window,cx:&mut G::Context<CalendarState>) { cal.set_disabled_matcher(|_: &D| false, window, cx); }
}
// file: u7_057.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut picker:DatePickerState) { picker.disabled_matcher(|_: &D| false); }
}
// file: u7_058.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn same<T>(_:T,_:T) {} fn check(event:DatePickerEvent) { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); if let DatePickerEvent::Change(v) = event { same(Some(a), v.start()); }; }
}
// file: u7_059.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut cal:CalendarState,window:&mut G::Window,cx:&mut G::Context<CalendarState>) { let (d,e)=(D::MIN,D::MAX); cal.set_date((d,e), window, cx); }
}
// file: u7_060.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut picker:DatePickerState,window:&mut G::Window,cx:&mut G::Context<DatePickerState>) { let (d,e)=(D::MIN,D::MAX); picker.set_date((d,e), window, cx); }
}
// file: u7_061.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut cal:CalendarState,window:&mut G::Window,cx:&mut G::Context<CalendarState>) { let (d,e)=(D::MIN,D::MAX); cal.set_date(d, window, cx); }
}
// file: u7_062.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut picker:DatePickerState,window:&mut G::Window,cx:&mut G::Context<DatePickerState>) { let (d,e)=(D::MIN,D::MAX); picker.set_date(d, window, cx); }
}
// file: u7_063.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut picker:DatePickerState,window:&mut G::Window,cx:&mut G::Context<DatePickerState>) { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); picker.set_date_time((a,b), window, cx); }
}
// file: u7_064.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); DateRangePreset::date_time("When", (a,b)); }
}
// file: u7_065.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut picker:DatePickerState,window:&mut G::Window,cx:&mut G::Context<DatePickerState>) { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); picker.set_date_time(a, window, cx); }
}
// file: u7_066.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check() { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); DateRangePreset::date_time("When", a); }
}
// file: u7_067.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(mut picker:DatePickerState) { let _: Option<D> = picker.date().start(); }
}
// file: u7_068.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn same<T>(_:T,_:T) {} fn check(mut picker:DatePickerState) { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); same(Some(a), picker.date_time().start()); }
}
// file: u7_069.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn check(dt:DateTime) { let _: Option<D> = dt.date().start(); }
}
// file: u7_070.rs
mod probe {
use super::*;
use rustui::prelude::NaiveDate as D;
use K::{calendar::{Calendar, CalendarState, Date, Matcher, CalendarEvent},date_picker::{DatePickerState, DatePickerEvent, DateRangePreset, DateRangePresetValue, DateTime},time_field::{TimeFieldState, TimePrecision, TimeFieldEvent}};
fn same<T>(_:T,_:T) {} fn check(value:DateRangePresetValue) { let (d,e)=(D::MIN,D::MAX); let (a,b)=(d.and_hms_opt(1,2,3).unwrap(),e.and_hms_opt(1,2,3).unwrap()); if let DateRangePresetValue::DateTime(t) = value { same(Some(a), t.start()); }; }
}
```

</details>

<details><summary>T8 sources</summary>

```rust
// file: u8_001.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check() { fn check<T: Send>() {} check::<K::slider::SliderState>(); }
}
// file: u8_002.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check(value:K::slider::SliderState) { std::thread::scope(|s| { s.spawn(move || drop(value)); }); }
}
// file: u8_003.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check() { fn check<T: Sync>() {} check::<K::slider::SliderState>(); }
}
// file: u8_004.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check(value:K::slider::SliderState) { std::thread::scope(|s| { s.spawn(|| { inspect(&value); }); }); }
}
// file: u8_005.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check() { fn check<T: RefUnwindSafe>() {} check::<K::slider::SliderState>(); }
}
// file: u8_006.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check(value:K::slider::SliderState) { std::panic::catch_unwind(|| inspect(&value)); }
}
// file: u8_007.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check() { fn check<T: UnwindSafe>() {} check::<K::slider::SliderState>(); }
}
// file: u8_008.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check(value:K::slider::SliderState) { std::panic::catch_unwind(move || drop(value)); }
}
// file: u8_009.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check<E:K::sidebar::SidebarItem+'static+Send>() { fn check<T: Send>() {} check::<K::sidebar::SidebarGroup<E>>(); }
}
// file: u8_010.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check<E:K::sidebar::SidebarItem+'static+Send>(value:K::sidebar::SidebarGroup<E>) { std::thread::scope(|s| { s.spawn(move || drop(value)); }); }
}
// file: u8_011.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check<E:K::sidebar::SidebarItem+'static+Sync>() { fn check<T: Sync>() {} check::<K::sidebar::SidebarGroup<E>>(); }
}
// file: u8_012.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check<E:K::sidebar::SidebarItem+'static+Sync>(value:K::sidebar::SidebarGroup<E>) { std::thread::scope(|s| { s.spawn(|| { inspect(&value); }); }); }
}
// file: u8_013.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check<E:K::sidebar::SidebarItem+'static+RefUnwindSafe>() { fn check<T: RefUnwindSafe>() {} check::<K::sidebar::SidebarGroup<E>>(); }
}
// file: u8_014.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check<E:K::sidebar::SidebarItem+'static+RefUnwindSafe>(value:K::sidebar::SidebarGroup<E>) { std::panic::catch_unwind(|| inspect(&value)); }
}
// file: u8_015.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check<E:K::sidebar::SidebarItem+'static+UnwindSafe>() { fn check<T: UnwindSafe>() {} check::<K::sidebar::SidebarGroup<E>>(); }
}
// file: u8_016.rs
mod probe {
use super::*;
use std::panic::{UnwindSafe,RefUnwindSafe}; fn inspect<T>(_:&T) {} fn check<E:K::sidebar::SidebarItem+'static+UnwindSafe>(value:K::sidebar::SidebarGroup<E>) { std::panic::catch_unwind(move || drop(value)); }
}
// file: u8_017.rs
mod probe {
use super::*;
fn check() { fn need<T:core::marker::Freeze>() {} need::<K::highlighter::SyntaxHighlighter>(); }
}
// file: u8_018.rs
mod probe {
use super::*;
fn check() { fn need<T:core::marker::Freeze>() {} need::<K::chart::CandlestickChart<(),G::SharedString,f32>>(); }
}
// file: u8_019.rs
mod probe {
use super::*;
fn require_unpin<T:Unpin>() {} fn check<X:Eq+std::hash::Hash+Into<G::SharedString>+'static>() { require_unpin::<K::chart::CandlestickChart<(),X,f32>>(); }
}
// file: u8_020.rs
mod probe {
use super::*;
fn require_unpin<T:Unpin>() {} fn check<X:Eq+std::hash::Hash+Into<G::SharedString>+'static>(mut chart:K::chart::CandlestickChart<(),X,f32>) { let _ = std::pin::Pin::new(&mut chart); }
}
// file: u8_021.rs
mod probe {
use super::*;
fn check() { fn need<T:core::marker::UnsafeUnpin>() {} need::<K::chart::CandlestickChart<(),G::SharedString,f32>>(); }
}
```

</details>

<details><summary>T9 sources</summary>

```rust
// file: u9_001.rs
mod probe {
use super::*;
fn check(cal:&K::calendar::CalendarState) { let rtl = cal.right_to_left(); }
}
// file: u9_002.rs
mod probe {
use super::*;
fn check(cache:&mut K::plot::PathCache,key:u64,offset:G::Point<G::Pixels>,builder:G::PathBuilder) { let mut path = builder.build().unwrap(); cache.get(key, offset, || -> Option<G::Path<G::Pixels>> { Some(path) }); }
}
// file: u9_003.rs
mod probe {
use super::*;
fn check(cache:&mut K::plot::PathCache,key:u64,offset:G::Point<G::Pixels>,builder:G::PathBuilder) { let _: Option<G::Path<G::Pixels>> = cache.get(key, offset, || builder.build().ok()); }
}
// file: u9_004.rs
mod probe {
use super::*;
fn check(points:&[G::Point<f32>],bounds:G::Bounds<G::Pixels>) { let _: Option<G::Path<G::Pixels>> = K::plot::polygon(points, &bounds); }
}
// file: u9_005.rs
mod probe {
use super::*;
use K::plot::shape::*; fn check(src:SankeyNodeLayout,dst:SankeyNodeLayout,link:SankeyLinkLayout,width:f32,offset:G::Point<G::Pixels>) { let _: Option<G::Path<G::Pixels>> = K::plot::shape::sankey_link_path(&src,&dst,&link,width,offset); }
}
// file: u9_006.rs
mod probe {
use super::*;
use K::dialog::{AlertDialog,Dialog}; fn describe<E: G::IntoElement>(alert: AlertDialog, label: E) -> AlertDialog { alert.description(label) }
}
// file: u9_007.rs
mod probe {
use super::*;
use K::dialog::{AlertDialog,Dialog}; fn title<E: G::IntoElement>(alert: AlertDialog, label: E) -> AlertDialog { alert.title(label) }
}
// file: u9_008.rs
mod probe {
use super::*;
use K::dialog::{AlertDialog,Dialog}; fn title<E: G::IntoElement>(dialog: Dialog, label: E) -> Dialog { dialog.title(label) }
}
// file: u9_009.rs
mod probe {
use super::*;
fn check(tree:K::tree::Tree) { tree.context_menu(|_,_,menu,_,_: &mut G::Context<K::tree::TreeState>| menu); }
}
// file: u9_010.rs
mod probe {
use super::*;
fn check(tree:K::tree::Tree) { tree.context_menu(|_,_,menu,_,cx| { let _: G::Entity<K::tree::TreeState> = cx.entity(); menu }); }
}
// file: u9_011.rs
mod probe {
use super::*;
fn check() { let _: <K::input::InputMode as K::input::InputModeKind>::Extras = (); }
}
// file: u9_012.rs
mod probe {
use super::*;
fn take(x: <K::input::InputMode as K::input::InputModeKind>::Extras) { let _: () = x; }
}
// file: u9_013.rs
mod probe {
use super::*;
fn check() { let _: <K::input::TextareaMode as K::input::InputModeKind>::Extras = (); }
}
// file: u9_014.rs
mod probe {
use super::*;
fn take(x: <K::input::TextareaMode as K::input::InputModeKind>::Extras) { let _: () = x; }
}
```

</details>

<details><summary>UNTHEMED sources</summary>

```rust
// file: u0_001.rs
mod probe {
use super::*; use gpui_base as B;
fn inspect<T>(_:&T) {} fn check() { fn check<T: Send>() {} check::<B::text::TextViewPrepaintState>(); }
}
// file: u0_002.rs
mod probe {
use super::*; use gpui_base as B;
fn inspect<T>(_:&T) {} fn check(value:B::text::TextViewPrepaintState) { std::thread::scope(|s| { s.spawn(move || drop(value)); }); }
}
// file: u0_003.rs
mod probe {
use super::*; use gpui_base as B;
fn inspect<T>(_:&T) {} fn check() { fn check<T: Sync>() {} check::<B::text::TextViewPrepaintState>(); }
}
// file: u0_004.rs
mod probe {
use super::*; use gpui_base as B;
fn inspect<T>(_:&T) {} fn check(value:B::text::TextViewPrepaintState) { std::thread::scope(|s| { s.spawn(|| { inspect(&value); }); }); }
}
// file: u0_005.rs
mod probe {
use super::*; use gpui_base as B;
fn check(editor:B::Editor) { let _: B::Editor = editor; }
}
// file: u0_006.rs
mod probe {
use super::*; use gpui_base as B;
fn check(editor:B::input::Editor) { let _: B::input::Editor = editor; }
}
// file: u0_007.rs
mod probe {
use super::*;
fn check() { fn need<T:core::marker::Freeze>() {} need::<K::calendar::CalendarState>(); }
}
// file: u0_008.rs
mod probe {
use super::*;
fn take(x: K::input::RopeLines<'_>) { let _ = itertools::Itertools::collect_vec(x); }
}
// file: u0_009.rs
mod probe {
use super::*; use gpui_base as B;
fn take(x: B::input::SearchMatcher) { let _ = itertools::Itertools::collect_vec(x); }
}
// file: u0_010.rs
mod probe {
use super::*;
fn check() { let _: G::FontFeatures = G::FontFeatures::default(); }
}
// file: u0_011.rs
mod probe {
use super::*; use gpui_base as B;
fn require<T: !RefUnwindSafe>() {} fn check() { require::<B::Editor>(); }
}
// file: u0_012.rs
mod probe {
use super::*; use gpui_base as B;
fn require<T: !UnwindSafe>() {} fn check() { require::<B::Editor>(); }
}
// file: u0_013.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: core::marker::Freeze>() {} need::<B::Editor>(); }
}
// file: u0_014.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Send>() {} check::<B::Editor>(); ; }
}
// file: u0_015.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Sync>() {} check::<B::Editor>(); ; }
}
// file: u0_016.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: Unpin>() {} check::<B::Editor>(); ; }
}
// file: u0_017.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: core::marker::UnsafeUnpin>() {} need::<B::Editor>(); }
}
// file: u0_018.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:B::Editor) { fn check<V: G::IntoElement>() {} check::<B::Editor>(); let _: <B::Editor as G::IntoElement>::Element = value.into_element(); }
}
// file: u0_019.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:B::Editor,window:&mut G::Window,app:&mut G::App) { fn check<V: G::RenderOnce>() {} check::<B::Editor>(); G::RenderOnce::render(value, window, app); }
}
// file: u0_020.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: G::AnimationExt>() {} check::<B::Editor>(); ; }
}
// file: u0_021.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:B::Editor) { fn check<V: B::TestTextExt>() {} check::<B::Editor>(); value.test_alt_text("alt"); }
}
// file: u0_022.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: zerocopy::pointer::invariant::CastableFrom<B::Editor, Initialized, Initialized>>() {} need::<B::Editor>(); }
}
// file: u0_023.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: zerocopy::pointer::invariant::CastableFrom<B::Editor, Uninit, Uninit>>() {} need::<B::Editor>(); }
}
// file: u0_024.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:B::Editor) { fn check<V: Into<B::Editor>>() {} check::<B::Editor>(); let _: B::Editor = value.into(); }
}
// file: u0_025.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:B::Editor) { fn check<V: TryFrom<B::Editor>>() {} check::<B::Editor>(); let _: Result<B::Editor,<B::Editor as TryFrom<B::Editor>>::Error> = <B::Editor>::try_from(value); }
}
// file: u0_026.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:B::Editor) { fn check<V: TryInto<B::Editor>>() {} check::<B::Editor>(); let _: Result<B::Editor,<B::Editor as TryInto<B::Editor>>::Error> = value.try_into(); }
}
// file: u0_027.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:B::Editor) { fn check<V: Any>() {} check::<B::Editor>(); Any::type_id(&value); }
}
// file: u0_028.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:B::Editor) { fn check<V: Borrow<B::Editor>>() {} check::<B::Editor>(); let _: &B::Editor = Borrow::borrow(&value); }
}
// file: u0_029.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:B::Editor) { fn check<V: BorrowMut<B::Editor>>() {} check::<B::Editor>(); let _: &mut B::Editor = BorrowMut::borrow_mut(&mut value); }
}
// file: u0_030.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:B::Editor) { fn check<V: From<B::Editor>>() {} check::<B::Editor>(); <B::Editor>::from(value); }
}
// file: u0_031.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: crossbeam_epoch::Pointable>() {} check::<B::Editor>(); ; }
}
// file: u0_032.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: either::IntoEither>() {} check::<B::Editor>(); ; }
}
// file: u0_033.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: G::prelude::FluentBuilder>() {} check::<B::Editor>(); ; }
}
// file: u0_034.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check(mut value:B::Editor,window:&mut G::Window,app:&mut G::App) { fn check<V: G::View>() {} check::<B::Editor>(); G::View::render(value, window, app); }
}
// file: u0_035.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: objc2::rc::autorelease::AutoreleaseSafe>() {} need::<B::Editor>(); }
}
// file: u0_036.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: tracing::Instrument>() {} check::<B::Editor>(); ; }
}
// file: u0_037.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::IntoElement; fn check() { fn check<V: tracing::instrument::WithSubscriber>() {} check::<B::Editor>(); ; }
}
// file: u0_038.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: yoke::erased::ErasedDestructor>() {} need::<B::Editor>(); }
}
// file: u0_039.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: zerocopy::pointer::invariant::Read<Exclusive, BecauseExclusive>>() {} need::<B::Editor>(); }
}
// file: u0_040.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; fn check() { fn need<T: ppv_lite86::types::VZip<B::Editor>>() {} need::<B::Editor>(); }
}
// file: u0_041.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check() { <B::Editor as Pointable>::ALIGN; }
}
// file: u0_044.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::{IntoElement,View}; fn check(value:B::Editor) { value.entity_id(); }
}
// file: u0_047.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use G::{IntoElement,View}; fn check(value:B::Editor) { value.into_any_element(); }
}
// file: u0_052.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use B::TestTextExt; fn check(value:B::Editor) { value.test_text("label"); }
}
// file: u0_056.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use ppv_lite86::types::VZip; type V = B::Editor; fn check(value:B::Editor) { let out: V = value.vzip(); }
}
// file: u0_060.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check() { type Output = <B::Editor as Pointable>::Init; }
}
// file: u0_061.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(ptr:usize) { unsafe { <B::Editor as Pointable>::deref(ptr) }; }
}
// file: u0_062.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(ptr:usize) { unsafe { <B::Editor as Pointable>::deref_mut(ptr) }; }
}
// file: u0_063.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(ptr:usize) { unsafe { <B::Editor as Pointable>::drop(ptr) }; }
}
// file: u0_064.rs
mod probe {
use super::*; use gpui_base as B;
use std::{any::Any,borrow::{Borrow,BorrowMut},fmt::Debug,hash::Hash,panic::{RefUnwindSafe,UnwindSafe}}; use crossbeam_epoch::Pointable; fn check(value:B::Editor) { unsafe { <B::Editor as Pointable>::init(value) }; }
}
```

</details>

<details><summary>Initial bodies for the 19 refined probes only</summary>

```rust
// initial: u1_008.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>,a:G::Point<G::Pixels>,b:G::Point<G::Pixels>,c:G::Point<G::Pixels>,uv0:G::Point<f32>,uv1:G::Point<f32>,uv2:G::Point<f32>) { path.push_triangle((a,b,c), (uv0,uv1,uv2)); }
}
// initial: u1_009.rs
mod probe {
use super::*;
fn check(path:G::Path<G::Pixels>,factor:f32) { let _: G::Path<G::ScaledPixels> = path.scale(factor); }
}
// initial: u1_010.rs
mod probe {
use super::*;
fn check(path:G::Path<G::Pixels>) { let _: G::Bounds<G::Pixels> = path.clipped_bounds(); }
}
// initial: u1_017.rs
mod probe {
use super::*;
fn check(scaled_vertex:G::PathVertex<G::ScaledPixels>) { let _: G::PathVertex_ScaledPixels = scaled_vertex; }
}
// initial: u1_027.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>) { let field = &path.bounds; }
}
// initial: u1_028.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>,value:G::Bounds<G::Pixels>) { path.bounds = value; }
}
// initial: u1_029.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>) { let field = &path.color; }
}
// initial: u1_030.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>,value:G::Background) { path.color = value; }
}
// initial: u1_031.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>) { let field = &path.content_mask; }
}
// initial: u1_032.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>,value:G::ContentMask<G::Pixels>) { path.content_mask = value; }
}
// initial: u1_033.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>) { let field = &path.id; }
}
// initial: u1_034.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>,value:G::PathId) { path.id = value; }
}
// initial: u1_035.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>) { let field = &path.order; }
}
// initial: u1_036.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>,value:G::DrawOrder) { path.order = value; }
}
// initial: u1_037.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>) { let field = &path.vertices; }
}
// initial: u1_038.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>,value:Vec<G::PathVertex<G::Pixels>>) { path.vertices = value; }
}
// initial: u1_214.rs
mod probe {
use super::*;
fn check(mut path:G::Path<G::Pixels>,vertex:G::PathVertex<G::Pixels>) { path.vertices.push(vertex); }
}
// initial: u9_002.rs
mod probe {
use super::*;
fn check(cache:&mut K::plot::PathCache,key:u64,offset:G::Point<G::Pixels>,path:G::Path<G::Pixels>) { cache.get(key, offset, || -> Option<G::Path<G::Pixels>> { Some(path) }); }
}
// initial: u9_003.rs
mod probe {
use super::*;
fn check(cache:&mut K::plot::PathCache,key:u64,offset:G::Point<G::Pixels>,make:impl FnOnce()->Option<G::Path<G::Pixels>>) { let _: Option<G::Path<G::Pixels>> = cache.get(key, offset, make); }
}
```

</details>

## API-B-3 baseline triage

**PR #40 only · 15 December 2026 · macOS arm64.** [Triage register](#first-errors-by-usage) · [Evidence](#triage-rules-and-evidence) · [One repair](#repair-u1_012). PR #40 stays on hold. These local source probes cover only the expressions shown. No API outcome, fix or merge is approved.

All 8,156 report keys, 1,303 usage links and 106 multi-usage rows remain. The 147 usages appear in 330 links on 308 report rows. The original 20 TSV columns preserve API-B-2. The four appended columns b3_triage, b3_reason, b3_evidence and b3_result follow usage_ids positionally, including multi-usage rows. A dash marks a slot outside the 147 or a row without a usage. Follow the evidence anchor to the diagnostic and the named reason to its source check. The earlier 78 reconstructed proofs and 8,078 OPEN outcomes are unchanged.

### Counts by usage

The first five numeric columns partition the original 147. The last three cover all 433 after the repair. FAIL includes the 221 earlier PROBE-BREAK usage results under this ticket’s PROBE-FAIL wording. The prior probes were not rerun.

| Theme | Dependency | Unstable | Test-support | Snippet error | Not public | PROBE-PASS | PROBE-FAIL | OPEN |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| T1 | 69 | 13 | 0 | 1 | 0 | 3 | 92 | 82 |
| T2 | 7 | 0 | 0 | 0 | 0 | 52 | 3 | 7 |
| T3 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 |
| T4 | 1 | 0 | 3 | 0 | 0 | 2 | 4 | 4 |
| T5 | 0 | 0 | 0 | 0 | 0 | 3 | 2 | 0 |
| T6 | 0 | 0 | 0 | 0 | 0 | 4 | 18 | 0 |
| T7 | 1 | 0 | 0 | 0 | 0 | 0 | 69 | 1 |
| T8 | 0 | 3 | 0 | 0 | 0 | 0 | 18 | 3 |
| T9 | 0 | 0 | 0 | 0 | 0 | 0 | 14 | 0 |
| UNTHEMED | 48 | 1 | 0 | 0 | 0 | 1 | 0 | 49 |
| Total | 126 | 17 | 3 | 1 | 0 | 65 | 222 | 146 |

The initial 126 unavailable imports include U1_012, whose explicit annotation was unnecessary. The incomplete Platform implementation (U4_010) needs a dependency to supply required signatures. These two classifications offset one another in the dependency total. No result here clears any other usage of the same declaration.

### Triage rules and evidence

The [API-B-2 logs](#method-and-evidence-locations) supply the first v0.6.0 error for each usage. The register quotes the compiler’s message field, with the diagnostic code and one-based line in `baseline.rest.jsonl`. The [original modules](#exact-disposable-sources) remain intact. The register names the first blocker only. A later diagnostic cannot establish a public route past an earlier one.

For this comparison, a usage is public if the shipped API exposes it. Being listed in a dependency snapshot does not by itself give the external consumer an import. The shipped harness declares only rustui (v0.6.0 `examples/external-consumer/Cargo.toml:20–21`). RustUI depends on Base, Component and Fast (`crates/rustui/Cargo.toml:18–21`), and exposes Fast and Component through [rustui-default.txt:38228–38229](rustui-default.txt#L38228-L38229). A package in Cargo.lock is insufficient to put its crate name in scope.

**BLOCKER-DEPENDENCY.** The counts below are usages. Source paths in this section refer to shipped commit `b9a7a5040188eb7ff44677c3e7476fdb8022e594`. Fast, Base and Component denote `crates/rustui-gpui-{fast,base,component}/src` respectively. Vendor paths start under `vendor/`.

| Name | Count | Why the original expression stays OPEN |
|---|---:|---|
| gpui_base | 54 | The harness cannot import the Base crate directly. See the receiver checks below. |
| crossbeam_epoch | 21 | Pointable, its associated items and pointer operations need the trait. See crossbeam-epoch-0.9.21/src/lib.rs:174–175 and src/atomic.rs:150. |
| zerocopy | 9 | CastableFrom and Read require the invariant traits and markers. See zerocopy-0.8.63/src/lib.rs:356–358 and src/pointer/invariant.rs:140,178,223,252,273,281. |
| lyon_tessellation | 8 | U1_021–026 and U1_217–218 require independent Lyon option values or explicit Lyon type identity. Fast path_builder.rs:12–22 and [the old variants](gpui-fast-default.txt#L138691-L138692) show the old payloads. Spelling both sides through Fast would allow the underlying type to change. U1_215–216 already cover Fast defaults. |
| ppv_lite86 | 7 | The types module is private but VZip is re-exported at the crate root. Its MultiLane condition still matters. See ppv-lite86-0.2.21/src/lib.rs:9–10 and src/types.rs:217–228. |
| dyn_clone | 6 | DynClone and clone_box are in dyn-clone-1.0.20/src/lib.rs:127,142. Replacing them with Clone would probe a different operation. |
| tracing | 6 | Instrument and WithSubscriber are in tracing-0.1.44/src/instrument.rs:20,136. See src/lib.rs:956,982. |
| either | 3 | IntoEither is exported at either-1.19.0/src/lib.rs:211. |
| objc2 | 3 | The autorelease module is private but rc re-exports AutoreleaseSafe. See objc2-0.5.3/src/rc/mod.rs:52,61–63 and objc2-0.6.5/src/rc/mod.rs:53,62–64. |
| yoke | 3 | ErasedDestructor is in yoke-0.8.4/src/erased.rs:21, under the public module at src/lib.rs:50. |
| equivalent | 2 | The explicit Equivalent path needs equivalent-1.0.3/src/lib.rs:78. |
| hashbrown | 2 | The other Equivalent path needs hashbrown. See hashbrown-0.15.5/src/lib.rs:138–153, hashbrown-0.16.1/src/lib.rs:140–155 and hashbrown-0.17.1/src/lib.rs:123–138. |
| itertools | 1 | U0_008 can name the [re-exported RopeLines](gpui-component-fast-rust.txt#L30003) but needs Itertools for collect_vec. See [Base’s iterator entries](gpui-base-fast.txt#L16420-L16423). U0_009 fails first on gpui_base. |
| futures_channel | 1 | U4_010 fails first on incomplete implementation (E0046). The missing methods require a receiver type. See the implementor check below. |

**Base receivers.** The following checks distinguish receiver identity from a similar name.

- U2_090, 093, 096, 105, 108 and 129 name Positioner, RoundedFrameCover, ScrollBounce, SelectableText, TextSelectionLayer and MotionReveal. See gpui-base-fast.txt:36270,36289–36290,36300,36334,36253. Component lib.rs:102–107 re-exports animation and selected Base items. MotionReveal comes from Base motion.rs:25. No matching public route through the harness was established.
- U2_132 and U0_001–004 need Base TextView and its prepaint state (gpui-base-fast.txt:36607,36611). Component text/mod.rs:7–16 exports its own types from text/compat.rs:40–42,273–277. The two [FrontmatterPlugin setup signatures](gpui-component-fast-rust.txt#L23895-L23896) come from different traits. The Component trait at text/compat.rs:449–460 takes its own wrapper. The Base trait at text/text_view.rs:222–230 requires a separate import.
- U0_005–006 and the Editor cases from U0_011 onward use Base Editor (gpui-base-fast.txt:36226,36463). Component input/mod.rs:49–53 exports its own struct from input/editor.rs:18. U0_056 first fails on ppv_lite86. U0_009 names the Base SearchMatcher (gpui-base-fast.txt:36517). Base lib.rs:152 and observe.rs:50–63 expose TestTextExt independently of the observation feature, so a method name beginning with test does not establish a test-support blocker.
- U7_001 needs [Base Calendar](gpui-base-fast.txt#L21797). Component time/calendar.rs:10–11,36–44 imports it privately and defines a separate Calendar. Shared state does not make the two types interchangeable.

**Platform implementor.** U4_010’s [dismiss method](gpui-fast-default.txt#L78988) is public. E0046 lists 53 other required members, including [both prompts](gpui-fast-default.txt#L79025-L79026). Fast platform.rs:54,451–459 privately imports the channel module and requires its concrete receivers. Fast gpui.rs:120 re-exports Result. I found no matching receiver export through the harness. This dependency classification follows from the missing signatures, not an unresolved-import message. A caller-side function pointer or a different trait would lose the downstream implementation requirement. This remains OPEN.

**BLOCKER-UNSTABLE.** The first error is E0658 in all 17 cases. Six require freeze, six clone_to_uninit, four unsafe_unpin and one structural_match. The shipped entries are visible in gpui-fast-default.txt:2116,2683,3634,5396–5397,5408–5409,9832–9833,9835, gpui-component-fast-rust.txt:1591,6976,6982 and gpui-base-fast.txt:2433. The stable harness cannot name the corresponding feature-gated traits or method. No feature was enabled.

**BLOCKER-TEST-SUPPORT.** U4_007–009 depend on VisualTestPlatform. Fast platform.rs:20–21,184–185 gates it on macOS and either internal tests or test-support. See [the support snapshot](gpui-fast-test-support.txt#L134858-L134859) and its [type entry](gpui-fast-test-support.txt#L140717). The consumer uses the default dependency with neither forwarding feature in RustUI Cargo.toml:10–12.

**NOT-PUBLIC-IN-V060.** Zero established. An unavailable import, private implementation module with a public re-export, conditional blanket impl or compiler feature restriction does not prove that the underlying usage was absent. The blocked rows remain OPEN.

### Repair U1_012

**SNIPPET-ERROR.** Report lines 6048 and 8069 refer to one usage, T1-012. Shipped [Fast default:78761](gpui-fast-default.txt#L78761) and [Fast test-support:79365](gpui-fast-test-support.txt#L79365) give the identical argument `VertexBuffers<lyon_path::math::Point, u16>`. The [Fast re-export](rustui-default.txt#L38228) makes the associated function reachable. In v0.6.0 Fast path_builder.rs:313–317, build_path takes that concrete buffer and handles an empty input. Lyon derives Default for the buffer (vendor/lyon_tessellation-1.0.22/src/geometry_builder.rs:260–265). Its Point is Point2D<f32> (vendor/lyon_path-1.0.19/src/lib.rs:100 and vendor/euclid-0.22.14/src/point.rs:143–146).

The old helper named a transitive crate in its parameter. Letting the same function infer its argument from Default removes that import. The consumer still calls build_path with the same concrete type. This checks the call only. It does not check an explicit external Lyon import, tessellation or rendering. Both disposable projects used the following complete src/bin/u1_012.rs.

```rust
#![allow(dead_code,unused)]
use rustui::{gpui as G, gpui_component as K};
fn main() {}
mod probe {
    use super::*;
    fn check() {
        let buffers = Default::default();
        let p = G::PathBuilder::build_path(buffers);
    }
}
```

Local evidence directory `/Users/Abium/Developer/rustui2-evidence/API-B-3-c25bfe869` contains triage.tsv, the two projects, run.sh, check.status, the JSONL diagnostics and stderr logs. Each project was created with its own examples/external-consumer/create-local.py and tracked Cargo.lock. The harness manifests matched API-B-2. Each check ran once from the corresponding disposable directory with C set to the candidate checkout.

```sh
export GIT_OPTIONAL_LOCKS=0 CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$HOME/.cache/rustui-target"
python3 "$C/scripts/rustui_native.py" -- "$C/scripts/with-pinned-toolchain" cargo check --locked --offline --keep-going --message-format=json -j1 --bin u1_012
```

| Side | SDK commit | Exit | Receipt | Artifact or first error |
| --- | --- | ---: | --- | --- |
| baseline | `b9a7a5040188eb7ff44677c3e7476fdb8022e594` | 0 | baseline.jsonl:836 | compiler-artifact for u1_012 |
| candidate | `c25bfe869069c0eeffa15dcc78c091d7df18b6e2` | 101 | candidate.jsonl:677 | <code>E0599 no associated function or constant named &#96;build_path&#96; found for struct &#96;PathBuilder&#96; in the current scope</code> |

**PROBE-FAIL for U1_012.** The baseline produced an artifact. The candidate’s first error at `src/bin/u1_012.rs:8:33` names the missing function itself, matching the removal at report lines 6048 and 8069. Candidate Fast path_builder.rs:285 exposes a different method, `build(self)`. No substitute or second attempt was used. This is a single default-feature usage probe, with no separate test-support run.

### First errors by usage

The line column refers to API-B-2 baseline.rest.jsonl. Each quoted message is the first v0.6.0 error for that binary. The result column includes only API-B-3. The named blockers stay OPEN. See the [original usage links](#per-usage-receipts) for the case IDs and [TSV](PR40-MAPPING.tsv) for the report lines.

#### T1 baseline triage

| Usage | Line | First v0.6.0 error | Class | Reason | Result |
| --- | ---: | --- | --- | --- | --- |
| <a id="b3-u1-012"></a>U1_012 | 1487 | <code>E0433 cannot find module or crate &#96;lyon_tessellation&#96; in this scope</code> | SNIPPET-ERROR | `build_path` | PROBE-FAIL |
| <a id="b3-u1-021"></a>U1_021 | 1274 | <code>E0433 cannot find module or crate &#96;lyon_tessellation&#96; in this scope</code> | BLOCKER-DEPENDENCY | `lyon_tessellation` | OPEN |
| <a id="b3-u1-022"></a>U1_022 | 1398 | <code>E0433 cannot find module or crate &#96;lyon_tessellation&#96; in this scope</code> | BLOCKER-DEPENDENCY | `lyon_tessellation` | OPEN |
| <a id="b3-u1-023"></a>U1_023 | 854 | <code>E0433 cannot find module or crate &#96;lyon_tessellation&#96; in this scope</code> | BLOCKER-DEPENDENCY | `lyon_tessellation` | OPEN |
| <a id="b3-u1-024"></a>U1_024 | 988 | <code>E0433 cannot find module or crate &#96;lyon_tessellation&#96; in this scope</code> | BLOCKER-DEPENDENCY | `lyon_tessellation` | OPEN |
| <a id="b3-u1-025"></a>U1_025 | 1114 | <code>E0433 cannot find module or crate &#96;lyon_tessellation&#96; in this scope</code> | BLOCKER-DEPENDENCY | `lyon_tessellation` | OPEN |
| <a id="b3-u1-026"></a>U1_026 | 1232 | <code>E0433 cannot find module or crate &#96;lyon_tessellation&#96; in this scope</code> | BLOCKER-DEPENDENCY | `lyon_tessellation` | OPEN |
| <a id="b3-u1-051"></a>U1_051 | 1303 | <code>E0658 use of unstable library feature &#96;freeze&#96;</code> | BLOCKER-UNSTABLE | `freeze` | OPEN |
| <a id="b3-u1-053"></a>U1_053 | 885 | <code>E0658 use of unstable library feature &#96;structural_match&#96;</code> | BLOCKER-UNSTABLE | `structural_match` | OPEN |
| <a id="b3-u1-056"></a>U1_056 | 1255 | <code>E0658 use of unstable library feature &#96;unsafe_unpin&#96;</code> | BLOCKER-UNSTABLE | `unsafe_unpin` | OPEN |
| <a id="b3-u1-063"></a>U1_063 | 1454 | <code>E0658 use of unstable library feature &#96;freeze&#96;</code> | BLOCKER-UNSTABLE | `freeze` | OPEN |
| <a id="b3-u1-064"></a>U1_064 | 917 | <code>E0658 use of unstable library feature &#96;freeze&#96;</code> | BLOCKER-UNSTABLE | `freeze` | OPEN |
| <a id="b3-u1-071"></a>U1_071 | 1125 | <code>E0658 use of unstable library feature &#96;unsafe_unpin&#96;</code> | BLOCKER-UNSTABLE | `unsafe_unpin` | OPEN |
| <a id="b3-u1-072"></a>U1_072 | 1241 | <code>E0658 use of unstable library feature &#96;unsafe_unpin&#96;</code> | BLOCKER-UNSTABLE | `unsafe_unpin` | OPEN |
| <a id="b3-u1-077"></a>U1_077 | 1197 | <code>E0433 cannot find module or crate &#96;equivalent&#96; in this scope</code> | BLOCKER-DEPENDENCY | `equivalent` | OPEN |
| <a id="b3-u1-078"></a>U1_078 | 1320 | <code>E0433 cannot find module or crate &#96;hashbrown&#96; in this scope</code> | BLOCKER-DEPENDENCY | `hashbrown` | OPEN |
| <a id="b3-u1-079"></a>U1_079 | 1439 | <code>E0433 cannot find module or crate &#96;zerocopy&#96; in this scope</code> | BLOCKER-DEPENDENCY | `zerocopy` | OPEN |
| <a id="b3-u1-080"></a>U1_080 | 1380 | <code>E0433 cannot find module or crate &#96;zerocopy&#96; in this scope</code> | BLOCKER-DEPENDENCY | `zerocopy` | OPEN |
| <a id="b3-u1-081"></a>U1_081 | 837 | <code>E0433 cannot find module or crate &#96;zerocopy&#96; in this scope</code> | BLOCKER-DEPENDENCY | `zerocopy` | OPEN |
| <a id="b3-u1-082"></a>U1_082 | 973 | <code>E0433 cannot find module or crate &#96;zerocopy&#96; in this scope</code> | BLOCKER-DEPENDENCY | `zerocopy` | OPEN |
| <a id="b3-u1-083"></a>U1_083 | 1099 | <code>E0433 cannot find module or crate &#96;zerocopy&#96; in this scope</code> | BLOCKER-DEPENDENCY | `zerocopy` | OPEN |
| <a id="b3-u1-084"></a>U1_084 | 1217 | <code>E0433 cannot find module or crate &#96;zerocopy&#96; in this scope</code> | BLOCKER-DEPENDENCY | `zerocopy` | OPEN |
| <a id="b3-u1-106"></a>U1_106 | 1277 | <code>E0658 use of unstable library feature &#96;clone_to_uninit&#96;</code> | BLOCKER-UNSTABLE | `clone_to_uninit` | OPEN |
| <a id="b3-u1-107"></a>U1_107 | 1401 | <code>E0658 use of unstable library feature &#96;clone_to_uninit&#96;</code> | BLOCKER-UNSTABLE | `clone_to_uninit` | OPEN |
| <a id="b3-u1-108"></a>U1_108 | 857 | <code>E0658 use of unstable library feature &#96;clone_to_uninit&#96;</code> | BLOCKER-UNSTABLE | `clone_to_uninit` | OPEN |
| <a id="b3-u1-112"></a>U1_112 | 1356 | <code>E0433 cannot find module or crate &#96;crossbeam_epoch&#96; in this scope</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-113"></a>U1_113 | 1476 | <code>E0433 cannot find module or crate &#96;crossbeam_epoch&#96; in this scope</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-114"></a>U1_114 | 942 | <code>E0433 cannot find module or crate &#96;crossbeam_epoch&#96; in this scope</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-115"></a>U1_115 | 1067 | <code>E0433 cannot find module or crate &#96;dyn_clone&#96; in this scope</code> | BLOCKER-DEPENDENCY | `dyn_clone` | OPEN |
| <a id="b3-u1-116"></a>U1_116 | 1190 | <code>E0433 cannot find module or crate &#96;dyn_clone&#96; in this scope</code> | BLOCKER-DEPENDENCY | `dyn_clone` | OPEN |
| <a id="b3-u1-117"></a>U1_117 | 1311 | <code>E0433 cannot find module or crate &#96;dyn_clone&#96; in this scope</code> | BLOCKER-DEPENDENCY | `dyn_clone` | OPEN |
| <a id="b3-u1-118"></a>U1_118 | 1430 | <code>E0433 cannot find module or crate &#96;either&#96; in this scope</code> | BLOCKER-DEPENDENCY | `either` | OPEN |
| <a id="b3-u1-119"></a>U1_119 | 892 | <code>E0433 cannot find module or crate &#96;either&#96; in this scope</code> | BLOCKER-DEPENDENCY | `either` | OPEN |
| <a id="b3-u1-120"></a>U1_120 | 1022 | <code>E0433 cannot find module or crate &#96;either&#96; in this scope</code> | BLOCKER-DEPENDENCY | `either` | OPEN |
| <a id="b3-u1-121"></a>U1_121 | 1148 | <code>E0433 cannot find module or crate &#96;objc2&#96; in this scope</code> | BLOCKER-DEPENDENCY | `objc2` | OPEN |
| <a id="b3-u1-122"></a>U1_122 | 905 | <code>E0433 cannot find module or crate &#96;objc2&#96; in this scope</code> | BLOCKER-DEPENDENCY | `objc2` | OPEN |
| <a id="b3-u1-123"></a>U1_123 | 1034 | <code>E0433 cannot find module or crate &#96;objc2&#96; in this scope</code> | BLOCKER-DEPENDENCY | `objc2` | OPEN |
| <a id="b3-u1-124"></a>U1_124 | 1156 | <code>E0433 cannot find module or crate &#96;tracing&#96; in this scope</code> | BLOCKER-DEPENDENCY | `tracing` | OPEN |
| <a id="b3-u1-125"></a>U1_125 | 1271 | <code>E0433 cannot find module or crate &#96;tracing&#96; in this scope</code> | BLOCKER-DEPENDENCY | `tracing` | OPEN |
| <a id="b3-u1-126"></a>U1_126 | 1395 | <code>E0433 cannot find module or crate &#96;tracing&#96; in this scope</code> | BLOCKER-DEPENDENCY | `tracing` | OPEN |
| <a id="b3-u1-127"></a>U1_127 | 851 | <code>E0433 cannot find module or crate &#96;tracing&#96; in this scope</code> | BLOCKER-DEPENDENCY | `tracing` | OPEN |
| <a id="b3-u1-128"></a>U1_128 | 985 | <code>E0433 cannot find module or crate &#96;tracing&#96; in this scope</code> | BLOCKER-DEPENDENCY | `tracing` | OPEN |
| <a id="b3-u1-129"></a>U1_129 | 1111 | <code>E0433 cannot find module or crate &#96;tracing&#96; in this scope</code> | BLOCKER-DEPENDENCY | `tracing` | OPEN |
| <a id="b3-u1-130"></a>U1_130 | 1229 | <code>E0433 cannot find module or crate &#96;yoke&#96; in this scope</code> | BLOCKER-DEPENDENCY | `yoke` | OPEN |
| <a id="b3-u1-131"></a>U1_131 | 1351 | <code>E0433 cannot find module or crate &#96;yoke&#96; in this scope</code> | BLOCKER-DEPENDENCY | `yoke` | OPEN |
| <a id="b3-u1-132"></a>U1_132 | 1470 | <code>E0433 cannot find module or crate &#96;yoke&#96; in this scope</code> | BLOCKER-DEPENDENCY | `yoke` | OPEN |
| <a id="b3-u1-133"></a>U1_133 | 933 | <code>E0433 cannot find module or crate &#96;zerocopy&#96; in this scope</code> | BLOCKER-DEPENDENCY | `zerocopy` | OPEN |
| <a id="b3-u1-134"></a>U1_134 | 1059 | <code>E0433 cannot find module or crate &#96;zerocopy&#96; in this scope</code> | BLOCKER-DEPENDENCY | `zerocopy` | OPEN |
| <a id="b3-u1-135"></a>U1_135 | 1182 | <code>E0433 cannot find module or crate &#96;zerocopy&#96; in this scope</code> | BLOCKER-DEPENDENCY | `zerocopy` | OPEN |
| <a id="b3-u1-136"></a>U1_136 | 1305 | <code>E0433 cannot find module or crate &#96;ppv_lite86&#96; in this scope</code> | BLOCKER-DEPENDENCY | `ppv_lite86` | OPEN |
| <a id="b3-u1-137"></a>U1_137 | 1425 | <code>E0433 cannot find module or crate &#96;ppv_lite86&#96; in this scope</code> | BLOCKER-DEPENDENCY | `ppv_lite86` | OPEN |
| <a id="b3-u1-138"></a>U1_138 | 887 | <code>E0433 cannot find module or crate &#96;ppv_lite86&#96; in this scope</code> | BLOCKER-DEPENDENCY | `ppv_lite86` | OPEN |
| <a id="b3-u1-139"></a>U1_139 | 1017 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-140"></a>U1_140 | 1142 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-141"></a>U1_141 | 1257 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-142"></a>U1_142 | 1376 | <code>E0433 cannot find module or crate &#96;dyn_clone&#96; in this scope</code> | BLOCKER-DEPENDENCY | `dyn_clone` | OPEN |
| <a id="b3-u1-154"></a>U1_154 | 964 | <code>E0433 cannot find module or crate &#96;ppv_lite86&#96; in this scope</code> | BLOCKER-DEPENDENCY | `ppv_lite86` | OPEN |
| <a id="b3-u1-155"></a>U1_155 | 1091 | <code>E0433 cannot find module or crate &#96;dyn_clone&#96; in this scope</code> | BLOCKER-DEPENDENCY | `dyn_clone` | OPEN |
| <a id="b3-u1-161"></a>U1_161 | 1334 | <code>E0433 cannot find module or crate &#96;equivalent&#96; in this scope</code> | BLOCKER-DEPENDENCY | `equivalent` | OPEN |
| <a id="b3-u1-162"></a>U1_162 | 1456 | <code>E0433 cannot find module or crate &#96;hashbrown&#96; in this scope</code> | BLOCKER-DEPENDENCY | `hashbrown` | OPEN |
| <a id="b3-u1-171"></a>U1_171 | 919 | <code>E0433 cannot find module or crate &#96;ppv_lite86&#96; in this scope</code> | BLOCKER-DEPENDENCY | `ppv_lite86` | OPEN |
| <a id="b3-u1-172"></a>U1_172 | 1047 | <code>E0433 cannot find module or crate &#96;dyn_clone&#96; in this scope</code> | BLOCKER-DEPENDENCY | `dyn_clone` | OPEN |
| <a id="b3-u1-184"></a>U1_184 | 1288 | <code>E0433 cannot find module or crate &#96;ppv_lite86&#96; in this scope</code> | BLOCKER-DEPENDENCY | `ppv_lite86` | OPEN |
| <a id="b3-u1-187"></a>U1_187 | 1409 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-191"></a>U1_191 | 870 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-195"></a>U1_195 | 1001 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-197"></a>U1_197 | 1127 | <code>E0658 use of unstable library feature &#96;clone_to_uninit&#96;</code> | BLOCKER-UNSTABLE | `clone_to_uninit` | OPEN |
| <a id="b3-u1-198"></a>U1_198 | 1243 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-199"></a>U1_199 | 1364 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-200"></a>U1_200 | 1484 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-201"></a>U1_201 | 952 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-202"></a>U1_202 | 1075 | <code>E0658 use of unstable library feature &#96;clone_to_uninit&#96;</code> | BLOCKER-UNSTABLE | `clone_to_uninit` | OPEN |
| <a id="b3-u1-203"></a>U1_203 | 1199 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-204"></a>U1_204 | 1322 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-205"></a>U1_205 | 1266 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-206"></a>U1_206 | 1388 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-207"></a>U1_207 | 845 | <code>E0658 use of unstable library feature &#96;clone_to_uninit&#96;</code> | BLOCKER-UNSTABLE | `clone_to_uninit` | OPEN |
| <a id="b3-u1-208"></a>U1_208 | 981 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-209"></a>U1_209 | 1107 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-210"></a>U1_210 | 1225 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-211"></a>U1_211 | 1347 | <code>E0432 unresolved import &#96;crossbeam_epoch&#96;</code> | BLOCKER-DEPENDENCY | `crossbeam_epoch` | OPEN |
| <a id="b3-u1-217"></a>U1_217 | 1420 | <code>E0433 cannot find module or crate &#96;lyon_tessellation&#96; in this scope</code> | BLOCKER-DEPENDENCY | `lyon_tessellation` | OPEN |
| <a id="b3-u1-218"></a>U1_218 | 882 | <code>E0433 cannot find module or crate &#96;lyon_tessellation&#96; in this scope</code> | BLOCKER-DEPENDENCY | `lyon_tessellation` | OPEN |

#### T2 baseline triage

| Usage | Line | First v0.6.0 error | Class | Reason | Result |
| --- | ---: | --- | --- | --- | --- |
| <a id="b3-u2-090"></a>U2_090 | 1145 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u2-093"></a>U2_093 | 1261 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u2-096"></a>U2_096 | 1378 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u2-105"></a>U2_105 | 1097 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u2-108"></a>U2_108 | 1215 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u2-129"></a>U2_129 | 1413 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u2-132"></a>U2_132 | 874 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |

#### T4 baseline triage

| Usage | Line | First v0.6.0 error | Class | Reason | Result |
| --- | ---: | --- | --- | --- | --- |
| <a id="b3-u4-007"></a>U4_007 | 1153 | <code>E0425 cannot find type &#96;VisualTestPlatform&#96; in crate &#96;G&#96;</code> | BLOCKER-TEST-SUPPORT | `VisualTestPlatform` | OPEN |
| <a id="b3-u4-008"></a>U4_008 | 1268 | <code>E0425 cannot find type &#96;VisualTestPlatform&#96; in crate &#96;G&#96;</code> | BLOCKER-TEST-SUPPORT | `VisualTestPlatform` | OPEN |
| <a id="b3-u4-009"></a>U4_009 | 1390 | <code>E0433 cannot find &#96;VisualTestPlatform&#96; in &#96;G&#96;</code> | BLOCKER-TEST-SUPPORT | `VisualTestPlatform` | OPEN |
| <a id="b3-u4-010"></a>U4_010 | 848 | <code>E0046 not all trait items implemented, missing: &#96;platform_info&#96;, &#96;background_executor&#96;, &#96;foreground_executor&#96;, &#96;text_system&#96;, &#96;run&#96;, &#96;quit&#96;, &#96;restart&#96;, &#96;activate&#96;, &#96;hide&#96;, &#96;hide_other_apps&#96;, &#96;unhide_other_apps&#96;, &#96;displays&#96;, &#96;primary_display&#96;, &#96;on_displays_changed&#96;, &#96;active_window&#96;, &#96;open_window&#96;, &#96;window_appearance&#96;, &#96;open_url&#96;, &#96;on_open_urls&#96;, &#96;register_url_scheme&#96;, &#96;prompt_for_paths&#96;, &#96;prompt_for_new_path&#96;, &#96;can_select_mixed_files_and_dirs&#96;, &#96;reveal_path&#96;, &#96;open_with_system&#96;, &#96;on_quit&#96;, &#96;on_reopen&#96;, &#96;on_system_sleep&#96;, &#96;on_system_wake&#96;, &#96;set_menus&#96;, &#96;set_dock_menu&#96;, &#96;on_app_menu_action&#96;, &#96;on_will_open_app_menu&#96;, &#96;on_validate_app_menu_command&#96;, &#96;thermal_state&#96;, &#96;on_thermal_state_change&#96;, &#96;prevent_idle_sleep&#96;, &#96;app_path&#96;, &#96;path_for_auxiliary_executable&#96;, &#96;set_cursor_style&#96;, &#96;hide_cursor_until_mouse_moves&#96;, &#96;is_cursor_visible&#96;, &#96;should_auto_hide_scrollbars&#96;, &#96;read_from_clipboard&#96;, &#96;write_to_clipboard&#96;, &#96;read_from_find_pasteboard&#96;, &#96;write_to_find_pasteboard&#96;, &#96;write_credentials&#96;, &#96;read_credentials&#96;, &#96;delete_credentials&#96;, &#96;keyboard_layout&#96;, &#96;keyboard_mapper&#96;, &#96;on_keyboard_layout_change&#96;</code> | BLOCKER-DEPENDENCY | `futures_channel` | OPEN |

#### T7 baseline triage

| Usage | Line | First v0.6.0 error | Class | Reason | Result |
| --- | ---: | --- | --- | --- | --- |
| <a id="b3-u7-001"></a>U7_001 | 867 | <code>E0433 cannot find module or crate &#96;gpui_base&#96; in this scope</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |

#### T8 baseline triage

| Usage | Line | First v0.6.0 error | Class | Reason | Result |
| --- | ---: | --- | --- | --- | --- |
| <a id="b3-u8-017"></a>U8_017 | 1472 | <code>E0658 use of unstable library feature &#96;freeze&#96;</code> | BLOCKER-UNSTABLE | `freeze` | OPEN |
| <a id="b3-u8-018"></a>U8_018 | 938 | <code>E0658 use of unstable library feature &#96;freeze&#96;</code> | BLOCKER-UNSTABLE | `freeze` | OPEN |
| <a id="b3-u8-021"></a>U8_021 | 1307 | <code>E0658 use of unstable library feature &#96;unsafe_unpin&#96;</code> | BLOCKER-UNSTABLE | `unsafe_unpin` | OPEN |

#### UNTHEMED baseline triage

| Usage | Line | First v0.6.0 error | Class | Reason | Result |
| --- | ---: | --- | --- | --- | --- |
| <a id="b3-u0-001"></a>U0_001 | 1318 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-002"></a>U0_002 | 1437 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-003"></a>U0_003 | 903 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-004"></a>U0_004 | 1328 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-005"></a>U0_005 | 1449 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-006"></a>U0_006 | 912 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-007"></a>U0_007 | 1041 | <code>E0658 use of unstable library feature &#96;freeze&#96;</code> | BLOCKER-UNSTABLE | `freeze` | OPEN |
| <a id="b3-u0-008"></a>U0_008 | 1163 | <code>E0433 cannot find module or crate &#96;itertools&#96; in this scope</code> | BLOCKER-DEPENDENCY | `itertools` | OPEN |
| <a id="b3-u0-009"></a>U0_009 | 1280 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-011"></a>U0_011 | 860 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-012"></a>U0_012 | 993 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-013"></a>U0_013 | 1119 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-014"></a>U0_014 | 1237 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-015"></a>U0_015 | 1359 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-016"></a>U0_016 | 1479 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-017"></a>U0_017 | 945 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-018"></a>U0_018 | 1070 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-019"></a>U0_019 | 1193 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-020"></a>U0_020 | 1314 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-021"></a>U0_021 | 1433 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-022"></a>U0_022 | 895 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-023"></a>U0_023 | 1026 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-024"></a>U0_024 | 1151 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-025"></a>U0_025 | 1264 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-026"></a>U0_026 | 1386 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-027"></a>U0_027 | 843 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-028"></a>U0_028 | 979 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-029"></a>U0_029 | 1105 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-030"></a>U0_030 | 1223 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-031"></a>U0_031 | 1343 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-032"></a>U0_032 | 1463 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-033"></a>U0_033 | 928 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-034"></a>U0_034 | 1054 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-035"></a>U0_035 | 1174 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-036"></a>U0_036 | 1296 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-037"></a>U0_037 | 1416 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-038"></a>U0_038 | 878 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-039"></a>U0_039 | 1008 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-040"></a>U0_040 | 1135 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-041"></a>U0_041 | 1250 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-044"></a>U0_044 | 1371 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-047"></a>U0_047 | 1493 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-052"></a>U0_052 | 959 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-056"></a>U0_056 | 1084 | <code>E0433 cannot find module or crate &#96;ppv_lite86&#96; in this scope</code> | BLOCKER-DEPENDENCY | `ppv_lite86` | OPEN |
| <a id="b3-u0-060"></a>U0_060 | 1500 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-061"></a>U0_061 | 969 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-062"></a>U0_062 | 1094 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-063"></a>U0_063 | 1210 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
| <a id="b3-u0-064"></a>U0_064 | 1337 | <code>E0432 unresolved import &#96;gpui_base&#96;</code> | BLOCKER-DEPENDENCY | `gpui_base` | OPEN |
