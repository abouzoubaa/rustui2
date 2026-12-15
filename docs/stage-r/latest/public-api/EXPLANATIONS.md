# R-LATEST-V API report explanations

Part 1 inventories the saved macOS arm64 report from foundation `1b1f86d24c9d95100cc6c52a640b6512cfb50798` (`target/api-consumer-check/api-report.txt`). Its SHA-256 is `c31ee92a9bae7e3c8bce79eee7b9f6fdb9d876f5785c80a46e9f434976b1e88f`. The [API receipt](../LEDGER.md#r-latest-v-api-and-consumer-receipt) and [plan criterion](../../IMPLEMENTATION-PLAN.md#L126) describe the run and its acceptance requirement. This inventory uses the saved report without running the API tool.

## Changed pairs

Each row preserves the report’s old and new declarations and gives their original line numbers. A pair is **EXPLAINED** when the cited change accounts for the signature delta. The mark records source attribution and leaves API acceptance to review. The [Fast](../../upstream/gpui-fast-0.1.14-0.1.20.csv) and [Kit](../../upstream/gpui-kit-0.9.1-0.12.0.csv) R-PRE-1 inventories identify the upstream commits cited below. Local changes cite the applicable ledger item and implementation commit.

| Snapshot | Changed pairs | Explained | Unexplained | Additions indexed | Removals indexed | Report item lines (changed / added / removed) |
|---|---:|---:|---:|---:|---:|---|
| `gpui-base-fast` | 45 | 45 | 0 | 2,920 | 155 | 3–92 / 94–3013 / 3015–3169 |
| `gpui-component-fast-rust` | 17 | 17 | 0 | 999 | 18 | 3172–3205 / 3207–4205 / 4207–4224 |
| `gpui-fast-default` | 10 | 10 | 0 | 1,550 | 433 | 4227–4246 / 4248–5797 / 5799–6231 |
| `gpui-fast-test-support` | 10 | 10 | 0 | 1,564 | 435 | 6234–6253 / 6255–7818 / 7820–8254 |
| **Total** | **82** | **82** | **0** | **7,033** | **1,041** | |

| Snapshot | Report lines | Old item | New item | Cause | Status |
|---|---:|---|---|---|---|
| `gpui-base-fast` | 3–4 | `pub fn gpui_base::Calendar::first_day_of_week(self, chrono::weekday::Weekday) -> Self` | `pub fn gpui_base::Calendar::first_day_of_week(self, jiff::civil::weekday::Weekday) -> Self` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 5–6 | `pub fn gpui_base::CalendarState::activate_date(&mut self, chrono::naive::date::NaiveDate, &mut gpui::app::context::Context<'_, Self>) -> bool` | `pub fn gpui_base::CalendarState::activate_date(&mut self, jiff::civil::date::Date, &mut gpui::app::context::Context<'_, Self>) -> bool` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 7–8 | `pub fn gpui_base::CalendarState::days(&self) -> alloc::vec::Vec<alloc::vec::Vec<chrono::naive::date::NaiveDate>>` | `pub fn gpui_base::CalendarState::days(&self) -> alloc::vec::Vec<alloc::vec::Vec<jiff::civil::date::Date>>` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 9–10 | `pub fn gpui_base::CalendarState::keyboard_cursor(&self) -> core::option::Option<chrono::naive::date::NaiveDate>` | `pub fn gpui_base::CalendarState::keyboard_cursor(&self) -> core::option::Option<jiff::civil::date::Date>` | [Calendar keyboard cursor](#calendar-keyboard-cursor) | EXPLAINED |
| `gpui-base-fast` | 11–12 | `pub fn gpui_base::CalendarState::month_days(&self) -> alloc::vec::Vec<alloc::vec::Vec<alloc::vec::Vec<chrono::naive::date::NaiveDate>>>` | `pub fn gpui_base::CalendarState::month_days(&self) -> alloc::vec::Vec<alloc::vec::Vec<alloc::vec::Vec<jiff::civil::date::Date>>>` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 13–14 | `pub fn gpui_base::CalendarState::right_to_left(&self) -> bool` | `pub fn gpui_base::CalendarState::right_to_left(&self, &gpui::app::App) -> bool` | [Calendar scoped direction](#calendar-scoped-direction) | EXPLAINED |
| `gpui-base-fast` | 15–16 | `pub fn gpui_base::CalendarState::select_date(&mut self, chrono::naive::date::NaiveDate) -> bool` | `pub fn gpui_base::CalendarState::select_date(&mut self, jiff::civil::date::Date) -> bool` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 17–18 | `pub fn gpui_base::CalendarState::set_keyboard_cursor(&mut self, core::option::Option<chrono::naive::date::NaiveDate>, &mut gpui::app::context::Context<'_, Self>)` | `pub fn gpui_base::CalendarState::set_keyboard_cursor(&mut self, core::option::Option<jiff::civil::date::Date>, &mut gpui::app::context::Context<'_, Self>)` | [Calendar keyboard cursor](#calendar-keyboard-cursor) | EXPLAINED |
| `gpui-base-fast` | 19–20 | `pub fn gpui_base::CalendarState::today(&self) -> chrono::naive::date::NaiveDate` | `pub fn gpui_base::CalendarState::today(&self) -> jiff::civil::date::Date` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 21–22 | `pub fn gpui_base::Date::end(&self) -> core::option::Option<chrono::naive::date::NaiveDate>` | `pub fn gpui_base::Date::end(&self) -> core::option::Option<jiff::civil::date::Date>` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 23–24 | `pub fn gpui_base::Date::is_active(&self, &chrono::naive::date::NaiveDate) -> bool` | `pub fn gpui_base::Date::is_active(&self, &jiff::civil::date::Date) -> bool` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 25–26 | `pub fn gpui_base::Date::is_in_range(&self, &chrono::naive::date::NaiveDate) -> bool` | `pub fn gpui_base::Date::is_in_range(&self, &jiff::civil::date::Date) -> bool` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 27–28 | `pub fn gpui_base::Date::start(&self) -> core::option::Option<chrono::naive::date::NaiveDate>` | `pub fn gpui_base::Date::start(&self) -> core::option::Option<jiff::civil::date::Date>` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 29–30 | `pub fn gpui_base::Matcher::custom<F: core::ops::function::Fn(&chrono::naive::date::NaiveDate) -> bool + core::marker::Send + core::marker::Sync + 'static>(F) -> Self` | `pub fn gpui_base::Matcher::custom<F: core::ops::function::Fn(&jiff::civil::date::Date) -> bool + core::marker::Send + core::marker::Sync + 'static>(F) -> Self` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 31–32 | `pub fn gpui_base::Matcher::interval(core::option::Option<chrono::naive::date::NaiveDate>, core::option::Option<chrono::naive::date::NaiveDate>) -> Self` | `pub fn gpui_base::Matcher::interval(core::option::Option<jiff::civil::date::Date>, core::option::Option<jiff::civil::date::Date>) -> Self` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 33–34 | `pub fn gpui_base::Matcher::matched(&self, &chrono::naive::date::NaiveDate) -> bool` | `pub fn gpui_base::Matcher::matched(&self, &jiff::civil::date::Date) -> bool` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 35–36 | `pub fn gpui_base::Matcher::range(core::option::Option<chrono::naive::date::NaiveDate>, core::option::Option<chrono::naive::date::NaiveDate>) -> Self` | `pub fn gpui_base::Matcher::range(core::option::Option<jiff::civil::date::Date>, core::option::Option<jiff::civil::date::Date>) -> Self` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 37–38 | `pub fn gpui_base::Positioner::into_element(self) -> Self::Element` | `pub fn gpui_base::Positioner::into_element(self) -> <T as gpui::element::IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 39–40 | `pub fn gpui_base::RoundedFrameCover::into_element(self) -> Self::Element` | `pub fn gpui_base::RoundedFrameCover::into_element(self) -> <T as gpui::element::IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 41–42 | `pub fn gpui_base::ScrollBounce::into_element(self) -> Self` | `pub fn gpui_base::ScrollBounce::into_element(self) -> <T as gpui::element::IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 43–44 | `pub fn gpui_base::ScrollableMask<H>::into_element(self) -> Self::Element` | `pub fn gpui_base::ScrollableMask<H>::into_element(self) -> <T as gpui::element::IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 45–46 | `pub fn gpui_base::Scrollbar::into_element(self) -> Self::Element` | `pub fn gpui_base::Scrollbar::into_element(self) -> <T as gpui::element::IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 47–48 | `pub fn gpui_base::SelectableText::into_element(self) -> Self::Element` | `pub fn gpui_base::SelectableText::into_element(self) -> <T as gpui::element::IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 49–50 | `pub fn gpui_base::TextSelectionLayer::into_element(self) -> Self::Element` | `pub fn gpui_base::TextSelectionLayer::into_element(self) -> <T as gpui::element::IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 51–52 | `pub fn gpui_base::TimeFieldState::set_time(&mut self, chrono::naive::time::NaiveTime, &mut gpui::window::Window, &mut gpui::app::context::Context<'_, Self>)` | `pub fn gpui_base::TimeFieldState::set_time(&mut self, jiff::civil::time::Time, &mut gpui::window::Window, &mut gpui::app::context::Context<'_, Self>)` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 53–54 | `pub fn gpui_base::TimeFieldState::time(&self) -> chrono::naive::time::NaiveTime` | `pub fn gpui_base::TimeFieldState::time(&self) -> jiff::civil::time::Time` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 55–56 | `pub fn gpui_base::TimePrecision::truncate(self, chrono::naive::time::NaiveTime) -> chrono::naive::time::NaiveTime` | `pub fn gpui_base::TimePrecision::truncate(self, jiff::civil::time::Time) -> jiff::civil::time::Time` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-base-fast` | 57–58 | `pub fn gpui_base::VirtualList::into_element(self) -> Self::Element` | `pub fn gpui_base::VirtualList::into_element(self) -> <T as gpui::element::IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 59–60 | `pub fn gpui_base::plot::PathCache::get(&mut self, u64, gpui::geometry::Point<gpui::geometry::Pixels>, impl core::ops::function::FnOnce() -> core::option::Option<gpui::scene::Path<gpui::geometry::Pixels>>) -> core::option::Option<gpui::scene::Path<gpui::geometry::Pixels>>` | `pub fn gpui_base::plot::PathCache::get(&mut self, u64, gpui::geometry::Point<gpui::geometry::Pixels>, impl core::ops::function::FnOnce() -> core::option::Option<gpui::path_builder::Path>) -> core::option::Option<gpui::path_builder::Path>` | [Kit plot path type](#kit-plot-path-type) | EXPLAINED |
| `gpui-base-fast` | 61–62 | `pub fn gpui_base::plot::PlotAppearScope::into_element(self) -> Self::Element` | `pub fn gpui_base::plot::PlotAppearScope::into_element(self) -> <T as gpui::element::IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 63–64 | `pub fn gpui_base::plot::PlotElement<P>::into_element(self) -> Self::Element` | `pub fn gpui_base::plot::PlotElement<P>::into_element(self) -> <T as gpui::element::IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 65–66 | `pub fn gpui_base::plot::polygon<T>(&[gpui::geometry::Point<T>], &gpui::geometry::Bounds<gpui::geometry::Pixels>) -> core::option::Option<gpui::scene::Path<gpui::geometry::Pixels>> where T: core::default::Default + core::clone::Clone + core::marker::Copy + core::fmt::Debug + core::convert::Into<f32> + core::cmp::PartialEq` | `pub fn gpui_base::plot::polygon<T>(&[gpui::geometry::Point<T>], &gpui::geometry::Bounds<gpui::geometry::Pixels>) -> core::option::Option<gpui::path_builder::Path> where T: core::default::Default + core::clone::Clone + core::marker::Copy + core::fmt::Debug + core::convert::Into<f32> + core::cmp::PartialEq` | [Kit plot path type](#kit-plot-path-type) | EXPLAINED |
| `gpui-base-fast` | 67–68 | `pub fn gpui_base::plot::shape::sankey_link_path(&gpui_base::plot::shape::SankeyNodeLayout, &gpui_base::plot::shape::SankeyNodeLayout, &gpui_base::plot::shape::SankeyLinkLayout, f32, gpui::geometry::Point<gpui::geometry::Pixels>) -> core::option::Option<gpui::scene::Path<gpui::geometry::Pixels>>` | `pub fn gpui_base::plot::shape::sankey_link_path(&gpui_base::plot::shape::SankeyNodeLayout, &gpui_base::plot::shape::SankeyNodeLayout, &gpui_base::plot::shape::SankeyLinkLayout, f32, gpui::geometry::Point<gpui::geometry::Pixels>) -> core::option::Option<gpui::path_builder::Path>` | [Kit plot path type](#kit-plot-path-type) | EXPLAINED |
| `gpui-base-fast` | 69–70 | `pub struct gpui_base::Editor` | `pub struct gpui_base::Editor<R>` | [Editor gutter renderer](#editor-gutter-renderer) | EXPLAINED |
| `gpui-base-fast` | 71–72 | `pub struct gpui_base::input::Editor` | `pub struct gpui_base::input::Editor<R>` | [Editor gutter renderer](#editor-gutter-renderer) | EXPLAINED |
| `gpui-base-fast` | 73–74 | `pub type gpui_base::Positioner::Element = gpui_base::Positioner` | `pub type gpui_base::Positioner::Element = T` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 75–76 | `pub type gpui_base::RoundedFrameCover::Element = gpui_base::RoundedFrameCover` | `pub type gpui_base::RoundedFrameCover::Element = T` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 77–78 | `pub type gpui_base::ScrollBounce::Element = gpui_base::ScrollBounce` | `pub type gpui_base::ScrollBounce::Element = T` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 79–80 | `pub type gpui_base::ScrollableMask<H>::Element = gpui_base::ScrollableMask<H>` | `pub type gpui_base::ScrollableMask<H>::Element = T` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 81–82 | `pub type gpui_base::Scrollbar::Element = gpui_base::Scrollbar` | `pub type gpui_base::Scrollbar::Element = T` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 83–84 | `pub type gpui_base::SelectableText::Element = gpui_base::SelectableText` | `pub type gpui_base::SelectableText::Element = T` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 85–86 | `pub type gpui_base::TextSelectionLayer::Element = gpui_base::TextSelectionLayer` | `pub type gpui_base::TextSelectionLayer::Element = T` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 87–88 | `pub type gpui_base::VirtualList::Element = gpui_base::VirtualList` | `pub type gpui_base::VirtualList::Element = T` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 89–90 | `pub type gpui_base::plot::PlotAppearScope::Element = gpui_base::plot::PlotAppearScope` | `pub type gpui_base::plot::PlotAppearScope::Element = T` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-base-fast` | 91–92 | `pub type gpui_base::plot::PlotElement<P>::Element = gpui_base::plot::PlotElement<P>` | `pub type gpui_base::plot::PlotElement<P>::Element = T` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-component-fast-rust` | 3172–3173 | `pub fn gpui_component::calendar::Calendar::first_day_of_week(self, chrono::weekday::Weekday) -> Self` | `pub fn gpui_component::calendar::Calendar::first_day_of_week(self, jiff::civil::weekday::Weekday) -> Self` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-component-fast-rust` | 3174–3175 | `pub fn gpui_component::date_picker::DatePickerState::default_time(self, chrono::naive::time::NaiveTime) -> Self` | `pub fn gpui_component::date_picker::DatePickerState::default_time(self, jiff::civil::time::Time) -> Self` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-component-fast-rust` | 3176–3177 | `pub fn gpui_component::date_picker::DatePickerState::first_day_of_week(self, chrono::weekday::Weekday) -> Self` | `pub fn gpui_component::date_picker::DatePickerState::first_day_of_week(self, jiff::civil::weekday::Weekday) -> Self` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-component-fast-rust` | 3178–3179 | `pub fn gpui_component::date_picker::DatePickerState::set_week_start(&mut self, chrono::weekday::Weekday, &mut gpui::app::context::Context<'_, Self>)` | `pub fn gpui_component::date_picker::DatePickerState::set_week_start(&mut self, jiff::civil::weekday::Weekday, &mut gpui::app::context::Context<'_, Self>)` | [Date Picker week start](#date-picker-week-start) | EXPLAINED |
| `gpui-component-fast-rust` | 3180–3181 | `pub fn gpui_component::date_picker::DatePickerState::week_start(&self) -> chrono::weekday::Weekday` | `pub fn gpui_component::date_picker::DatePickerState::week_start(&self) -> jiff::civil::weekday::Weekday` | [Date Picker week start](#date-picker-week-start) | EXPLAINED |
| `gpui-component-fast-rust` | 3182–3183 | `pub fn gpui_component::date_picker::DateRangePreset::range(impl core::convert::Into<gpui_shared_string::SharedString>, chrono::naive::date::NaiveDate, chrono::naive::date::NaiveDate) -> Self` | `pub fn gpui_component::date_picker::DateRangePreset::range(impl core::convert::Into<gpui_shared_string::SharedString>, jiff::civil::date::Date, jiff::civil::date::Date) -> Self` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-component-fast-rust` | 3184–3185 | `pub fn gpui_component::date_picker::DateRangePreset::single(impl core::convert::Into<gpui_shared_string::SharedString>, chrono::naive::date::NaiveDate) -> Self` | `pub fn gpui_component::date_picker::DateRangePreset::single(impl core::convert::Into<gpui_shared_string::SharedString>, jiff::civil::date::Date) -> Self` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-component-fast-rust` | 3186–3187 | `pub fn gpui_component::date_picker::DateTime::end(&self) -> core::option::Option<chrono::naive::datetime::NaiveDateTime>` | `pub fn gpui_component::date_picker::DateTime::end(&self) -> core::option::Option<jiff::civil::datetime::DateTime>` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-component-fast-rust` | 3188–3189 | `pub fn gpui_component::date_picker::DateTime::start(&self) -> core::option::Option<chrono::naive::datetime::NaiveDateTime>` | `pub fn gpui_component::date_picker::DateTime::start(&self) -> core::option::Option<jiff::civil::datetime::DateTime>` | [Civil date and time types](#civil-date-and-time-types) | EXPLAINED |
| `gpui-component-fast-rust` | 3190–3191 | `pub fn gpui_component::dialog::AlertDialog::description(self, impl gpui::element::IntoElement) -> Self` | `pub fn gpui_component::dialog::AlertDialog::description(self, impl gpui::element::IntoElement + 'static) -> Self` | [Dialog labels](#dialog-labels) | EXPLAINED |
| `gpui-component-fast-rust` | 3192–3193 | `pub fn gpui_component::dialog::AlertDialog::title(self, impl gpui::element::IntoElement) -> Self` | `pub fn gpui_component::dialog::AlertDialog::title(self, impl gpui::element::IntoElement + 'static) -> Self` | [Dialog labels](#dialog-labels) | EXPLAINED |
| `gpui-component-fast-rust` | 3194–3195 | `pub fn gpui_component::dialog::Dialog::title(self, impl gpui::element::IntoElement) -> Self` | `pub fn gpui_component::dialog::Dialog::title(self, impl gpui::element::IntoElement + 'static) -> Self` | [Dialog labels](#dialog-labels) | EXPLAINED |
| `gpui-component-fast-rust` | 3196–3197 | `pub fn gpui_component::menu::ContextMenu<E>::into_element(self) -> Self::Element` | `pub fn gpui_component::menu::ContextMenu<E>::into_element(self) -> <T as gpui::element::IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-component-fast-rust` | 3198–3199 | `pub fn gpui_component::text::TextView::into_element(self) -> Self::Element` | `pub fn gpui_component::text::TextView::into_element(self) -> <T as gpui::element::IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-component-fast-rust` | 3200–3201 | `pub fn gpui_component::tree::Tree::context_menu<F>(self, F) -> Self where F: core::ops::function::Fn(usize, &gpui_base::tree::TreeEntry, gpui_component::menu::PopupMenu, &mut gpui::window::Window, &mut gpui::app::context::Context<'_, gpui_base::tree::TreeState>) -> gpui_component::menu::PopupMenu + 'static` | `pub fn gpui_component::tree::Tree::context_menu<F>(self, F) -> Self where F: core::ops::function::Fn(usize, &gpui_base::tree::TreeEntry, gpui_component::menu::PopupMenu, &mut gpui::window::Window, &mut gpui::app::context::Context<'_, gpui_component::menu::PopupMenu>) -> gpui_component::menu::PopupMenu + 'static` | [Tree submenu context](#tree-submenu-context) | EXPLAINED |
| `gpui-component-fast-rust` | 3202–3203 | `pub type gpui_component::menu::ContextMenu<E>::Element = gpui_component::menu::ContextMenu<E>` | `pub type gpui_component::menu::ContextMenu<E>::Element = T` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-component-fast-rust` | 3204–3205 | `pub type gpui_component::text::TextView::Element = gpui_component::text::TextView` | `pub type gpui_component::text::TextView::Element = T` | [Blanket IntoElement](#blanket-intoelement) | EXPLAINED |
| `gpui-fast-default` | 4227–4228 | `pub fn gpui::App::dismiss_system_notification(&self, &str)` | `pub fn gpui::App::dismiss_system_notification(&self, &str) -> scheduler::executor::Task<()>` | [Notification task](#notification-task) | EXPLAINED |
| `gpui-fast-default` | 4229–4230 | `pub fn gpui::FontFeatures::default() -> gpui::FontFeatures` | `pub fn gpui::FontFeatures::default() -> Self` | [Shared font default](#shared-font-default) | EXPLAINED |
| `gpui-fast-default` | 4231–4232 | `pub fn gpui::PathBuilder::build(self) -> core::result::Result<gpui::Path<gpui::Pixels>, anyhow::Error>` | `pub fn gpui::PathBuilder::build(self) -> core::result::Result<gpui::Path, anyhow::Error>` | [Fast path rendering](#fast-path-rendering) | EXPLAINED |
| `gpui-fast-default` | 4233–4234 | `pub fn gpui::Platform::dismiss_system_notification(&self, &str)` | `pub fn gpui::Platform::dismiss_system_notification(&self, &str) -> scheduler::executor::Task<()>` | [Notification task](#notification-task) | EXPLAINED |
| `gpui-fast-default` | 4235–4236 | `pub fn gpui::Window::paint_path(&mut self, gpui::Path<gpui::Pixels>, impl core::convert::Into<gpui::Background>)` | `pub fn gpui::Window::paint_path(&mut self, gpui::Path, impl core::convert::Into<gpui::Background>)` | [Fast path rendering](#fast-path-rendering) | EXPLAINED |
| `gpui-fast-default` | 4237–4238 | `pub fn gpui::WindowBounds::centered(gpui::Size<gpui::Pixels>, &gpui::App) -> Self` | `pub fn gpui::WindowBounds::centered(core::option::Option<gpui::DisplayId>, gpui::Size<gpui::Pixels>, &gpui::App) -> Self` | [Window display choice](#window-display-choice) | EXPLAINED |
| `gpui-fast-default` | 4239–4240 | `pub fn gpui::WindowTextSystem::layout_line(&self, &str, gpui::Pixels, &[gpui::TextRun], core::option::Option<gpui::Pixels>) -> alloc::sync::Arc<gpui::LineLayout>` | `pub fn gpui::WindowTextSystem::layout_line<Text>(&self, Text, gpui::Pixels, &[gpui::TextRun], core::option::Option<gpui::Pixels>) -> alloc::sync::Arc<gpui::LineLayout> where Text: core::convert::AsRef<str>, gpui_shared_string::SharedString: core::convert::From<Text>` | [Owned shaped text](#owned-shaped-text) | EXPLAINED |
| `gpui-fast-default` | 4241–4242 | `pub struct gpui::Path<P: core::clone::Clone + core::fmt::Debug + core::default::Default + core::cmp::PartialEq>` | `pub struct gpui::Path` | [Fast path rendering](#fast-path-rendering) | EXPLAINED |
| `gpui-fast-default` | 4243–4244 | `pub trait gpui::Element: 'static + gpui::IntoElement` | `pub trait gpui::Element: 'static + core::marker::Sized` | [Fast Element bounds](#fast-element-bounds) | EXPLAINED |
| `gpui-fast-default` | 4245–4246 | `pub trait gpui::prelude::Element: 'static + gpui::IntoElement` | `pub trait gpui::prelude::Element: 'static + core::marker::Sized` | [Fast Element bounds](#fast-element-bounds) | EXPLAINED |
| `gpui-fast-test-support` | 6234–6235 | `pub fn gpui::App::dismiss_system_notification(&self, &str)` | `pub fn gpui::App::dismiss_system_notification(&self, &str) -> scheduler::executor::Task<()>` | [Notification task](#notification-task) | EXPLAINED |
| `gpui-fast-test-support` | 6236–6237 | `pub fn gpui::FontFeatures::default() -> gpui::FontFeatures` | `pub fn gpui::FontFeatures::default() -> Self` | [Shared font default](#shared-font-default) | EXPLAINED |
| `gpui-fast-test-support` | 6238–6239 | `pub fn gpui::PathBuilder::build(self) -> core::result::Result<gpui::Path<gpui::Pixels>, anyhow::Error>` | `pub fn gpui::PathBuilder::build(self) -> core::result::Result<gpui::Path, anyhow::Error>` | [Fast path rendering](#fast-path-rendering) | EXPLAINED |
| `gpui-fast-test-support` | 6240–6241 | `pub fn gpui::Platform::dismiss_system_notification(&self, &str)` | `pub fn gpui::Platform::dismiss_system_notification(&self, &str) -> scheduler::executor::Task<()>` | [Notification task](#notification-task) | EXPLAINED |
| `gpui-fast-test-support` | 6242–6243 | `pub fn gpui::Window::paint_path(&mut self, gpui::Path<gpui::Pixels>, impl core::convert::Into<gpui::Background>)` | `pub fn gpui::Window::paint_path(&mut self, gpui::Path, impl core::convert::Into<gpui::Background>)` | [Fast path rendering](#fast-path-rendering) | EXPLAINED |
| `gpui-fast-test-support` | 6244–6245 | `pub fn gpui::WindowBounds::centered(gpui::Size<gpui::Pixels>, &gpui::App) -> Self` | `pub fn gpui::WindowBounds::centered(core::option::Option<gpui::DisplayId>, gpui::Size<gpui::Pixels>, &gpui::App) -> Self` | [Window display choice](#window-display-choice) | EXPLAINED |
| `gpui-fast-test-support` | 6246–6247 | `pub fn gpui::WindowTextSystem::layout_line(&self, &str, gpui::Pixels, &[gpui::TextRun], core::option::Option<gpui::Pixels>) -> alloc::sync::Arc<gpui::LineLayout>` | `pub fn gpui::WindowTextSystem::layout_line<Text>(&self, Text, gpui::Pixels, &[gpui::TextRun], core::option::Option<gpui::Pixels>) -> alloc::sync::Arc<gpui::LineLayout> where Text: core::convert::AsRef<str>, gpui_shared_string::SharedString: core::convert::From<Text>` | [Owned shaped text](#owned-shaped-text) | EXPLAINED |
| `gpui-fast-test-support` | 6248–6249 | `pub struct gpui::Path<P: core::clone::Clone + core::fmt::Debug + core::default::Default + core::cmp::PartialEq>` | `pub struct gpui::Path` | [Fast path rendering](#fast-path-rendering) | EXPLAINED |
| `gpui-fast-test-support` | 6250–6251 | `pub trait gpui::Element: 'static + gpui::IntoElement` | `pub trait gpui::Element: 'static + core::marker::Sized` | [Fast Element bounds](#fast-element-bounds) | EXPLAINED |
| `gpui-fast-test-support` | 6252–6253 | `pub trait gpui::prelude::Element: 'static + gpui::IntoElement` | `pub trait gpui::prelude::Element: 'static + core::marker::Sized` | [Fast Element bounds](#fast-element-bounds) | EXPLAINED |

### Cause evidence

#### Civil date and time types

24 changed pairs. [69dab1ac](https://github.com/longbridge/gpui-kit/commit/69dab1accf3570bf3c0974bc32241bb031cc0b1b) switches Kit Calendar, TimeField and Date Picker from chrono to jiff. The public RustUI chrono boundary is recorded under [L-0191](../LEDGER.md#L1041).

#### Calendar keyboard cursor

2 changed pairs. [L-0049](../LEDGER.md#L714) ([4af18ba2](https://github.com/abouzoubaa/rustui2/commit/4af18ba234809ec9945e614e7bc1fc4e30f55995)) restores the cursor accessors using jiff civil dates.

#### Calendar scoped direction

1 changed pairs. [L-0051](../LEDGER.md#L698) ([a2aef4f5](https://github.com/abouzoubaa/rustui2/commit/a2aef4f54a55dbcdc887fc305daffe3658e3b8bc)) adds the app context so the per-calendar override can fall back to Kit’s global direction.

#### Date Picker week start

2 changed pairs. [L-0191](../LEDGER.md#L1047) ([e121ee7e](https://github.com/abouzoubaa/rustui2/commit/e121ee7ec8c00170bddac5dc97c3f072e02bf27f)) restores the week-start accessors at the Kit boundary, where Weekday is jiff after [69dab1ac](https://github.com/longbridge/gpui-kit/commit/69dab1accf3570bf3c0974bc32241bb031cc0b1b).

#### Blanket IntoElement

24 changed pairs. [fdf122a0](https://github.com/longbridge/gpui-fast/commit/fdf122a09b652ccc8f194683e0d41618b2cf2719) provides Fast’s blanket implementation. Kit’s [e97fe438](https://github.com/longbridge/gpui-kit/commit/e97fe438129c5e4ccab504f2e6fafd9a4e396bba) compatibility diff removes the concrete implementations. The snapshot now shows the blanket receiver and associated type.

#### Fast Element bounds

4 changed pairs. [fdf122a0](https://github.com/longbridge/gpui-fast/commit/fdf122a09b652ccc8f194683e0d41618b2cf2719) replaces the IntoElement supertrait with Sized. The prelude exports the same trait.

#### Kit plot path type

3 changed pairs. [44e6b098](https://github.com/longbridge/gpui-fast/commit/44e6b098cb9c48059d216fbbb44fe6428f63d927) replaces the generic scene path with the path-builder Path. Kit’s [e97fe438](https://github.com/longbridge/gpui-kit/commit/e97fe438129c5e4ccab504f2e6fafd9a4e396bba) adapts the three plot signatures to it.

#### Editor gutter renderer

2 changed pairs. [d758da0f](https://github.com/longbridge/gpui-kit/commit/d758da0fc195fe9d70e372a9fb44052de3329dcb) gives Editor a renderer type parameter to customize gutter line numbers. The crate root re-exports the input module’s Editor.

#### Dialog labels

3 changed pairs. [b7b66f5a](https://github.com/longbridge/gpui-kit/commit/b7b66f5a1613b4d237f4909228d30a1d28bd8759) adds the static bound to the title and description builders when dialogs take accessible names from their content.

#### Tree submenu context

1 changed pairs. [fd099511](https://github.com/longbridge/gpui-kit/commit/fd099511d72e60d7f5a46e965a170e30f16ae4df) changes the callback context from TreeState to PopupMenu so tree-row menus can contain submenus.

#### Notification task

4 changed pairs. [11a43de4](https://github.com/longbridge/gpui-fast/commit/11a43de4910422071d5a5a9d856be4ff50bff24f) returns Task<()> from the app and platform dismissal methods so notification service calls can leave the UI thread.

#### Shared font default

2 changed pairs. [b797b6d0](https://github.com/longbridge/gpui-fast/commit/b797b6d0a6a6c4dcf2600e5fdc4c5361dcf4a523) replaces derived Default for FontFeatures with a handwritten implementation sharing the empty feature list. The reported return spelling is Self.

#### Fast path rendering

6 changed pairs. [44e6b098](https://github.com/longbridge/gpui-fast/commit/44e6b098cb9c48059d216fbbb44fe6428f63d927) replaces generic Path<Pixels> with the new non-generic Path across Path, PathBuilder::build and Window::paint_path.

#### Window display choice

2 changed pairs. [0dab0c3c](https://github.com/longbridge/gpui-fast/commit/0dab0c3c383aa2aed634f4ed9d9cfdaf1d20482a) adds an optional display ID to WindowBounds::centered.

#### Owned shaped text

2 changed pairs. [19e236a7](https://github.com/longbridge/gpui-fast/commit/19e236a72373c17ab227cab6bef7b556dd25ffc3) adds the generic Text and SharedString conversion bounds to let layout_line reuse owned text.

## Additions and removals index

Items are counted as they appear in the report, including repeated lines and entries shared by both Fast configurations. The module bucket is the longest public module prefix of the displayed declaration or re-export path, or the receiver path for an impl. Public modules come from the committed snapshot and the report’s added module declarations. Root buckets include items exported directly at the crate root. Separate buckets record external receivers and receivers without a public module path. This index makes no source attribution for additions or removals.

| Snapshot | Public module path or receiver bucket | Added | Removed |
|---|---|---:|---:|
| `gpui-base-fast` | `gpui_base` | 1,819 | 135 |
| `gpui-base-fast` | `gpui_base::dock` | 3 | 0 |
| `gpui-base-fast` | `gpui_base::input` | 809 | 6 |
| `gpui-base-fast` | `gpui_base::plot` | 5 | 2 |
| `gpui-base-fast` | `gpui_base::slider` | 141 | 4 |
| `gpui-base-fast` | `gpui_base::text` | 121 | 8 |
| `gpui-base-fast` | receiver outside snapshot crate | 17 | 0 |
| `gpui-base-fast` | receiver without a public module path | 5 | 0 |
| `gpui-component-fast-rust` | `gpui_component` | 126 | 0 |
| `gpui-component-fast-rust` | `gpui_component::accordion` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::alert` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::attachment` | 7 | 0 |
| `gpui-component-fast-rust` | `gpui_component::avatar` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::breadcrumb` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::bubble` | 4 | 0 |
| `gpui-component-fast-rust` | `gpui_component::button` | 7 | 0 |
| `gpui-component-fast-rust` | `gpui_component::calendar` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::carousel` | 7 | 0 |
| `gpui-component-fast-rust` | `gpui_component::chart` | 18 | 3 |
| `gpui-component-fast-rust` | `gpui_component::checkbox` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::clipboard` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::collapsible` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::color_picker` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::combobox` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::command` | 12 | 0 |
| `gpui-component-fast-rust` | `gpui_component::date_picker` | 9 | 8 |
| `gpui-component-fast-rust` | `gpui_component::dialog` | 7 | 0 |
| `gpui-component-fast-rust` | `gpui_component::diff` | 141 | 0 |
| `gpui-component-fast-rust` | `gpui_component::dock` | 6 | 0 |
| `gpui-component-fast-rust` | `gpui_component::empty` | 6 | 0 |
| `gpui-component-fast-rust` | `gpui_component::form` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::group_box` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::highlighter` | 3 | 1 |
| `gpui-component-fast-rust` | `gpui_component::hover_card` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::input` | 239 | 0 |
| `gpui-component-fast-rust` | `gpui_component::kbd` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::label` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::link` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::list` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::live_region` | 85 | 0 |
| `gpui-component-fast-rust` | `gpui_component::marker` | 3 | 0 |
| `gpui-component-fast-rust` | `gpui_component::menu` | 78 | 1 |
| `gpui-component-fast-rust` | `gpui_component::message` | 6 | 0 |
| `gpui-component-fast-rust` | `gpui_component::message_scroller` | 3 | 0 |
| `gpui-component-fast-rust` | `gpui_component::notification` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::pagination` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::plot::tooltip` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::popover` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::progress` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::questionnaire` | 15 | 0 |
| `gpui-component-fast-rust` | `gpui_component::radio` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::rating` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::scroll` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::searchable_list` | 3 | 0 |
| `gpui-component-fast-rust` | `gpui_component::select` | 3 | 0 |
| `gpui-component-fast-rust` | `gpui_component::separator` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::setting` | 111 | 0 |
| `gpui-component-fast-rust` | `gpui_component::sheet` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::shimmer` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::sidebar` | 10 | 4 |
| `gpui-component-fast-rust` | `gpui_component::skeleton` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::slider` | 4 | 0 |
| `gpui-component-fast-rust` | `gpui_component::speech` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::status_bar` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::stepper` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::switch` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::tab` | 4 | 0 |
| `gpui-component-fast-rust` | `gpui_component::table` | 11 | 0 |
| `gpui-component-fast-rust` | `gpui_component::tag` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::text` | 3 | 1 |
| `gpui-component-fast-rust` | `gpui_component::theme` | 6 | 0 |
| `gpui-component-fast-rust` | `gpui_component::time_field` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::toolbar` | 2 | 0 |
| `gpui-component-fast-rust` | `gpui_component::tooltip` | 1 | 0 |
| `gpui-component-fast-rust` | `gpui_component::tree` | 1 | 0 |
| `gpui-component-fast-rust` | receiver outside snapshot crate | 4 | 0 |
| `gpui-component-fast-rust` | receiver without a public module path | 2 | 0 |
| `gpui-fast-default` | `gpui` | 1,542 | 416 |
| `gpui-fast-default` | receiver outside snapshot crate | 8 | 11 |
| `gpui-fast-default` | receiver without a public module path | 0 | 6 |
| `gpui-fast-test-support` | `gpui` | 1,556 | 418 |
| `gpui-fast-test-support` | receiver outside snapshot crate | 8 | 11 |
| `gpui-fast-test-support` | receiver without a public module path | 0 | 6 |

### Candidate groups for part 2

Trace each item to the relevant commit hunk or ledger evidence. Split module counts across causes where needed and mark any item without proof UNEXPLAINED. These candidates do not assign an explanation to an addition or removal.

- **Base and Component input and editor.** Compare the gutter renderer and the editor declarations that derive from it with [d758da0f](https://github.com/longbridge/gpui-kit/commit/d758da0fc195fe9d70e372a9fb44052de3329dcb). Check the input composition API separately against [dc3e0060](https://github.com/longbridge/gpui-kit/commit/dc3e006055a478c2cf2b9eb7ab8958d332915051).
- **Base calendar, slider and public re-exports.** Start with the civil-date migration [69dab1ac](https://github.com/longbridge/gpui-kit/commit/69dab1accf3570bf3c0974bc32241bb031cc0b1b), value mapping [c751b7c6](https://github.com/longbridge/gpui-kit/commit/c751b7c649a88fe3779ab46013959d26a4ed0e73) and month-grid storage [L-0034/L-0049](../LEDGER.md#L1403). Trace root re-exports and impls to their declarations.
- **Component live region and settings.** Check the LiveRegion introduction [d05399b1](https://github.com/longbridge/gpui-kit/commit/d05399b1242ab7de4c96841a4be2542c8dd56b65) and the settings section and state changes [72f28383](https://github.com/longbridge/gpui-kit/commit/72f28383c7b96090de4a2b0de72f92fccd8b4cba) and [5a781a5c](https://github.com/longbridge/gpui-kit/commit/5a781a5ceb16d39b72693aced0c25f724209d39c).
- **Component diff, text and menus.** Compare diff span highlights [fa6c72d3](https://github.com/longbridge/gpui-kit/commit/fa6c72d3384b707792ac1daa37a509845c87214c), source line access [6e88eb6b](https://github.com/longbridge/gpui-kit/commit/6e88eb6b05ca84dc8838c7f1db7d7ab7453944a8), TextView accessibility [012cfa03](https://github.com/longbridge/gpui-kit/commit/012cfa034885a4eee2820d3517487fd2f420504f) and tree-menu changes [fd099511](https://github.com/longbridge/gpui-kit/commit/fd099511d72e60d7f5a46e965a170e30f16ae4df) and [eaf5ee6c](https://github.com/longbridge/gpui-kit/commit/eaf5ee6c9549549f44c54b22ab5cbf1b0d22ad9a).
- **Fast rendering and composition.** Separate path primitives [44e6b098](https://github.com/longbridge/gpui-fast/commit/44e6b098cb9c48059d216fbbb44fe6428f63d927), primitive batching [b1a581a9](https://github.com/longbridge/gpui-fast/commit/b1a581a93d89dcfb75a3ef47eba4c40e9548702b) and native views [aa7d72ad](https://github.com/longbridge/gpui-fast/commit/aa7d72ad535968e2206882352d5ed1ebe32daa8a). Check root exports and derived impls against each owner type.
- **Fast blanket impl and configuration differences.** Trace blanket impl changes to [fdf122a0](https://github.com/longbridge/gpui-fast/commit/fdf122a09b652ccc8f194683e0d41618b2cf2719) and [e97fe438](https://github.com/longbridge/gpui-kit/commit/e97fe438129c5e4ccab504f2e6fafd9a4e396bba). Compare the two Fast configurations line by line before investigating test-support-specific rows, starting with [7459aa07](https://github.com/longbridge/gpui-fast/commit/7459aa07293564b441e08f2740a93e8fac04e3b7).
