# PR #40 API mapping

**API-B-1 · 15 December 2026 · analysis only.** PR #40 remains on hold. The [occurrence map](PR40-MAPPING.tsv) covers the saved [foundation receipt](../LEDGER.md#L2454) for STAR row F, API report explanations. No compatibility decision, fix or merge is approved here. Final-head reconciliation under v3 §§5–6 is pending.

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
