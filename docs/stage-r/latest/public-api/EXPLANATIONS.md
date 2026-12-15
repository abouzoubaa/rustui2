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

## Part 2 — Kit

This account covers the added and removed lines in the two Kit snapshots from the same saved report. The [R-PRE-1 inventory](../../upstream/INVENTORY.md#pristine-mirrors) pins Kit 0.9.1 and 0.12.0. The committed [Base](gpui-base-fast.txt) and [Component](gpui-component-fast-rust.txt) snapshot baselines supply the v0.6.0 occurrence counts, including RustUI’s historical patches. The saved report supplies the observed deltas at `1b1f86d2`. The upstream comparison and the cited RustUI changes establish causes only where the corresponding source hunk or generated implementation can be identified.

An item means one occurrence on one numbered report line. For the rules below, Base additions are lines 94–3013 and removals are 3015–3169. Component additions are 3207–4205 and removals are 4207–4224. Apply each Python regular expression with `re.search` to the full report line, within the named snapshot and side. The Editor spelling rule uses an ordered multiset join instead. The report-line column provides a second way to extract each exact group from the saved file with `sed -n`. Duplicate declarations retain their separate line numbers. Each occurrence is assigned once. The changed pairs and Fast additions and removals stay outside this account.

| Snapshot | Explained added | Explained removed | UNEXPLAINED added | UNEXPLAINED removed | Total added / removed | For review added / removed |
|---|---:|---:|---:|---:|---:|---:|
| `gpui-base-fast` | 400 | 111 | 2,520 | 44 | 2,920 / 155 | 1,142 / 26 |
| `gpui-component-fast-rust` | 221 | 10 | 778 | 8 | 999 / 18 | 999 / 18 |
| **Kit total** | **621** | **121** | **3,298** | **52** | **3,919 / 173** | **2,141 / 44** |

### Kit upstream origin check

**15 Dec 2026 · incomplete.** The [latest-first upgrade](../../IMPLEMENTATION-PLAN.md#L13) identifies the releases to compare. It does not establish the origin of a particular API item. The [consumer review](#kit-consumer-review) uses shipped v0.6.0 for compatibility. This check uses the two [pristine Kit trees](../../upstream/INVENTORY.md#L30-L33) for attribution only.

| Pristine release | Base | Component | Evidence |
|---|---|---|---|
| 0.9.1 · `39ab849a` | 41,859 lines | 30,029 lines | Both listing commands exited 0. Cargo doc fingerprints `eab618c7823520de` and `f00eb48439f62568` showed the [snapshot features](CONFIGURATIONS.md#L12-L13). |
| 0.12.0 · `7fa360ad` | No listing | No listing | Cargo doc exited 101 before rustdoc. [gpui-shell](https://github.com/longbridge/gpui-kit/blob/7fa360ad951364126c9d76b4842e2765b054c19f/crates/shell/Cargo.toml#L73) requests `wry ^0.57.3`. The [workspace lock](https://github.com/longbridge/gpui-kit/blob/7fa360ad951364126c9d76b4842e2765b054c19f/Cargo.lock#L12857-L12858) pins 0.57.3. The offline index offered only 0.24.8 (`0.12.0-doc.log` lines 4–7). |

Local evidence lives outside the repository in `~/rustui2-tools/api-kit-2b-8g14uMds/`. Each release directory is a Git archive of its tag with its own unchanged lock. Under the native lock and a network-denying sandbox, use the isolated `~/rustui2-tools/cargo-public-api-0.52.0/bin` first on PATH and a separate empty target directory for each tag. The first 0.9.1 rustdoc invocation rejected `-Z` (`0.9.1-doc.log` lines 392–403). Explicit nightly compiler paths fixed tool selection (`0.9.1-pinned-doc.log`). The listing tool warned about falling back to nightly for gathering. Its `--rustdoc-json` mode reads the already generated pinned JSON directly (cargo-public-api 0.52.0, `src/main.rs` lines 363–365 and `src/api_source.rs` lines 100–103).

```sh
export PATH="$HOME/rustui2-tools/cargo-public-api-0.52.0/bin:$PATH"
export LC_ALL=C CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0
export CARGO_TARGET_DIR="$PWD/../target-${PWD##*/}"
export CARGO_BUILD_BUILD_DIR="$HOME/.cache/rustui-target/public-api-build"
export RUSTC="$(rustup which --toolchain nightly-2026-09-01 rustc)"
export RUSTDOC="$(rustup which --toolchain nightly-2026-09-01 rustdoc)"
export RUSTDOCFLAGS='-Z unstable-options --output-format json'
unset CARGO_ENCODED_RUSTDOCFLAGS RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
rustup run nightly-2026-09-01 cargo doc -Z build-dir --locked --offline --lib --no-deps \
  --target aarch64-apple-darwin -p gpui-base -p gpui-component --no-default-features \
  --features gpui-base/gpui-fast,gpui-component/gpui-fast,gpui-component/tree-sitter,gpui-component/tree-sitter-rust
```

After successful generation, run `rustup run nightly-2026-09-01 cargo public-api --color never --rustdoc-json "$CARGO_TARGET_DIR/aarch64-apple-darwin/doc/$lib.json" | sort` for `gpui_base` and `gpui_component`. The two local outputs are `0.9.1-gpui_base.txt` and `0.9.1-gpui_component.txt`.

**Zero new matches credited.** Without both releases there is no comparable item delta. File identity alone cannot establish a declaration, a re-export route or the source of a generated impl. Base retains 511 explained and 2,564 UNEXPLAINED occurrences. Component retains 231 explained and 786 UNEXPLAINED. The lists below still account for all 4,092 occurrences exactly once, including 3,350 UNEXPLAINED.

### Evidence-backed groups

| Group | Snapshot | Membership rule | Evidence | Added | Removed | Report lines |
|---|---|---|---|---:|---:|---|
| Chrono-to-jiff constructors, conversions and variants | Base | Added and removed. `^(?=.*(?:chrono::naive::\|jiff::civil::))(?:impl.* for gpui_base::(?:Date\|Matcher)(?: \|$)\|pub fn gpui_base::(?:Date\|Matcher)::from\(\|pub gpui_base::(?:Date\|Matcher)::(?:Single\|Range)\()` | [69dab1ac](https://github.com/longbridge/gpui-kit/commit/69dab1accf3570bf3c0974bc32241bb031cc0b1b) (v0.11.0) changes Calendar and Date Picker enum payloads, explicit From implementations and their methods. | 7 | 7 | 150, 153, 322, 1276–1277, 2800–2801, 3019–3020, 3058, 3104–3105, 3141–3142 |
| Chrono-to-jiff constructors, conversions and variants | Component | Added and removed. `^(?=.*(?:chrono::naive::\|jiff::civil::))(?:impl.* for gpui_component::date_picker::(?:DateTime\|DateRangePresetValue)(?: \|$)\|pub fn gpui_component::date_picker::(?:DateTime\|DateRangePresetValue)::from\(\|pub gpui_component::date_picker::(?:DateTime\|DateRangePresetValue)::(?:Single\|Range)\()` | [69dab1ac](https://github.com/longbridge/gpui-kit/commit/69dab1accf3570bf3c0974bc32241bb031cc0b1b) (v0.11.0) changes Calendar and Date Picker enum payloads, explicit From implementations and their methods. | 8 | 8 | 3238–3239, 3810–3811, 4062–4065, 4207–4208, 4219–4224 |
| Calendar month-grid storage | Base | Added and removed. `^impl !?core::marker::Freeze for gpui_base::CalendarState$` | [L-0034/L-0049](../calendar-perf/MEASUREMENTS.md#L170) identifies the two-slot RefCell and the exact positive-to-negative Freeze delta. | 1 | 1 | 100, 3021 |
| Explicit IntoElement to the Fast blanket implementation | Base | Added and removed. `^(?:impl.* gpui::element::IntoElement for gpui_base::(?:MotionReveal\|ResizeHandle<T, E>\|text::TextView)(?: where T: gpui::element::Element)?$\|pub fn gpui_base::(?:MotionReveal\|ResizeHandle<T, E>\|text::TextView)::into_element\(\|pub type gpui_base::(?:MotionReveal\|ResizeHandle<T, E>\|text::TextView)::Element = )` | [e97fe438](https://github.com/longbridge/gpui-kit/commit/e97fe438129c5e4ccab504f2e6fafd9a4e396bba) (v0.11.0) deletes the concrete Kit impls for these receivers. [fdf122a0](https://github.com/longbridge/gpui-fast/commit/fdf122a09b652ccc8f194683e0d41618b2cf2719) (v0.1.16) provides the Fast blanket impl and its associated type. | 15 | 15 | 612–613, 615, 625–626, 1580–1581, 1826, 2770–2771, 2858–2859, 2864, 2925–2926, 3040–3041, 3050–3051, 3071, 3136–3140, 3153–3155, 3160–3161 |
| Explicit IntoElement to the Fast blanket implementation | Component | Added and removed. `^(?:impl.* gpui::element::IntoElement for gpui_component::(?:text::TextView\|menu::ContextMenu<E>)(?: where T: gpui::element::Element)?$\|pub fn gpui_component::(?:text::TextView\|menu::ContextMenu<E>)::into_element\(\|pub type gpui_component::(?:text::TextView\|menu::ContextMenu<E>)::Element = )` | [e97fe438](https://github.com/longbridge/gpui-kit/commit/e97fe438129c5e4ccab504f2e6fafd9a4e396bba) (v0.11.0) deletes the concrete Kit impls for these receivers. [fdf122a0](https://github.com/longbridge/gpui-fast/commit/fdf122a09b652ccc8f194683e0d41618b2cf2719) (v0.1.16) provides the Fast blanket impl and its associated type. | 2 | 2 | 3506–3507, 4210–4211 |
| Editor receiver type spelling | Base | Added and removed. Pair an addition with a removal by rewriting only gpui_base::Editor<R> or gpui_base::input::Editor<R> to the corresponding non-generic path in the addition. Require a non-identifier boundary after the type. Match the resulting full line byte-for-byte and consume one removal per addition in report order. | [d758da0f](https://github.com/longbridge/gpui-kit/commit/d758da0fc195fe9d70e372a9fb44052de3329dcb) (v0.11.0) changes Editor to Editor<R>. The paired traits and methods have identical recorded text after substituting the owner type. This rule covers the signature spelling of existing impls only. | 84 | 84 | 317–320, 368–369, 386–387, 404–405, 422–423, 440–441, 474–475, 492–493, 510–511, 543–544, 561–562, 594–595, 627–628, 720–721, 739–740, 757–758, 775–776, 793–794, 811–812, 829–830, 1390–1415, 2846–2853, 2927–2934, 3054–3057, 3061–3070, 3072–3085, 3090–3103, 3106–3115, 3118–3121, 3124–3135, 3145–3152, 3162–3169 |
| Global layout direction | Base | Added. `(?:^pub (?:struct\|enum\|trait) gpui_base::LayoutDirection(?:$\|[:< ])\|^pub (?:struct\|enum\|trait) gpui_base::LogicalStyledExt(?:$\|[:< ])\|^pub fn gpui_base::LayoutDirection::(?:global\|set_global\|from_locale\|system\|is_rtl)[(<]\|^pub fn gpui_base::LogicalStyledExt::(?:border_e\|border_s\|flex_row_dir\|inset_e\|inset_s\|justify_flex_end\|justify_flex_start\|me\|ms\|pe\|ps\|rounded_e\|rounded_s\|text_end\|text_start)[(<]\|^pub fn gpui_base::dock::DockPlacement::(?:physical)[(<]\|^pub gpui_base::LayoutDirection::(?:Ltr\|Rtl)$)` | [6808964c](https://github.com/longbridge/gpui-kit/commit/6808964c3a5e0ef970e47b696e8a800575cb21a7) (v0.10.0) adds the enum, logical style trait and DockPlacement mapping. | 25 | 0 | 848, 1537–1538, 1541–1543, 1565–1579, 2302, 2802–2803, 2842 |
| Nonlinear slider mapping | Base | Added. `(?:^pub (?:struct\|enum\|trait) gpui_base::ValueMapping(?:$\|[:< ])\|^pub fn gpui_base::ValueMapping::(?:custom\|is_linear\|is_logarithmic)[(<]\|^pub fn gpui_base::slider::SliderState::(?:mapping)[(<]\|^impl core::convert::From<gpui_base::slider::SliderScale> for gpui_base::ValueMapping$\|^pub fn gpui_base::ValueMapping::from\(gpui_base::slider::SliderScale\) -> Self$)` | [c751b7c6](https://github.com/longbridge/gpui-kit/commit/c751b7c649a88fe3779ab46013959d26a4ed0e73) (v0.12.0) introduces ValueMapping, the explicit From<SliderScale> conversion and the state builder. | 9 | 0 | 151–152, 851, 2273, 2276–2277, 2279–2280, 2670 |
| Nonlinear slider mapping | Component | Added. `^pub use gpui_component::slider::ValueMapping$` | [c751b7c6](https://github.com/longbridge/gpui-kit/commit/c751b7c649a88fe3779ab46013959d26a4ed0e73) (v0.12.0) adds the Component re-export of the Base declaration. | 1 | 0 | 4205 |
| Spacer rows | Base | Added. `(?:^pub (?:struct\|enum\|trait) gpui_base::input::Spacer(?:$\|[:< ])\|^pub (?:struct\|enum\|trait) gpui_base::input::SpacerProvider(?:$\|[:< ])\|^pub fn gpui_base::input::Spacer::(?:below\|above\|line\|rows\|is_above\|background\|with_background)[(<]\|^pub fn gpui_base::input::DisplayMap::(?:is_spacer_row)[(<]\|^pub fn gpui_base::input::InputBaseState<gpui_base::input::EditorMode>::(?:set_spacer_provider\|refresh_spacers)[(<])` | [832cfdc0](https://github.com/longbridge/gpui-kit/commit/832cfdc0baef92855191dfdbbbcacd75f59d3df0) (v0.12.0) adds the spacer and provider types, builders and display-map handling. | 12 | 0 | 2328, 2385, 2388, 2536–2538, 2547–2549, 2555, 2840, 2844 |
| Spacer rows | Component | Added. `(?:^pub use gpui_component::input::Spacer$\|^pub use gpui_component::input::SpacerProvider$)` | [832cfdc0](https://github.com/longbridge/gpui-kit/commit/832cfdc0baef92855191dfdbbbcacd75f59d3df0) (v0.12.0) defines and publicly re-exports the Base spacer types. | 2 | 0 | 4201–4202 |
| Gutter icons | Base | Added. `^pub fn gpui_base::input::LineDecoration::(?:gutter_icon\|with_gutter_icon)[(<]` | [1c7e9717](https://github.com/longbridge/gpui-kit/commit/1c7e9717c4a6db6b9c264ae5e121b11883e6938c) (v0.12.0) adds the icon getter and builder to the existing LineDecoration. | 2 | 0 | 2465, 2475 |
| Gutter style | Component | Added. `(?:^pub (?:struct\|enum\|trait) gpui_component::input::GutterStyle(?:$\|[:< ])\|^pub fn gpui_component::input::GutterStyle::(?:with_gap\|with_line_number_color\|with_active_line_number_color\|with_line_number_font_family\|with_line_number_font_size\|gap\|line_number_color\|active_line_number_color\|line_number_font_family\|line_number_font_size)[(<]\|^impl core::(?:clone::Clone\|fmt::Debug\|default::Default\|cmp::PartialEq\|marker::StructuralPartialEq) for gpui_component::input::GutterStyle$\|^pub fn gpui_component::input::GutterStyle::(?:clone\|fmt\|default\|eq)[(<])` | [d758da0f](https://github.com/longbridge/gpui-kit/commit/d758da0fc195fe9d70e372a9fb44052de3329dcb) (v0.11.0) defines GutterStyle and explicitly derives Clone, Debug, Default and PartialEq. StructuralPartialEq follows the PartialEq derive. | 20 | 0 | 3224, 3233, 3240, 3247, 3275, 3869, 3872, 3874–3876, 3878, 3880–3882, 3888–3892, 4076 |
| Editor hover action | Base | Added. `(?:^pub (?:struct\|enum\|trait) gpui_base::input::ShowHover(?:$\|[:< ])\|^pub fn gpui_base::input::InputBaseState<gpui_base::input::EditorMode>::(?:show_hover)[(<])` | [26f92389](https://github.com/longbridge/gpui-kit/commit/26f923893d6297ce09b53d8b6f1eff8b1ed42920) (v0.12.0) declares ShowHover in the Base action macro and adds the editor method. | 2 | 0 | 2389, 2839 |
| Editor hover action | Component | Added. `^pub use gpui_component::input::ShowHover$` | [26f92389](https://github.com/longbridge/gpui-kit/commit/26f923893d6297ce09b53d8b6f1eff8b1ed42920) (v0.12.0) re-exports the exact Base action from Component input. | 1 | 0 | 4200 |
| Link replacement | Base | Added. `(?:^pub (?:struct\|enum\|trait) gpui_base::text::Link(?:$\|[:< ])\|^pub fn gpui_base::text::Link::(?:new\|url\|title)[(<]\|^pub fn gpui_base::text::TextView::(?:link)[(<])` | [ab7bd640](https://github.com/longbridge/gpui-kit/commit/ab7bd640021e062094cb4fd1e15fc6b465ec6a47) (v0.10.0) adds the Base Link type and TextView link transformation. | 5 | 0 | 2746–2747, 2752, 2776–2777 |
| Link replacement | Component | Added. `^pub fn gpui_component::text::TextView::(?:link)[(<]` | [ab7bd640](https://github.com/longbridge/gpui-kit/commit/ab7bd640021e062094cb4fd1e15fc6b465ec6a47) (v0.10.0) adds the Component forwarding method. | 1 | 0 | 4054 |
| Live region | Component | Added. `(?:^pub mod gpui_component::live_region$\|^pub (?:struct\|enum\|trait) gpui_component::live_region::LiveRegion(?:$\|[:< ])\|^pub fn gpui_component::live_region::LiveRegion::(?:new\|assertive\|id\|source_location\|request_layout\|prepaint\|paint\|style)[(<]\|^impl gpui::(?:element::Element\|styled::Styled) for gpui_component::live_region::LiveRegion$\|^pub type gpui_component::live_region::LiveRegion::(?:RequestLayoutState\|PrepaintState) = )` | [d05399b1](https://github.com/longbridge/gpui-kit/commit/d05399b1242ab7de4c96841a4be2542c8dd56b65) (v0.12.0) adds the public module, type, builders and explicit Element and Styled implementations. | 14 | 0 | 3331–3332, 3948, 3954, 3967–3968, 3970–3971, 3974–3975, 4073, 4079, 4123–4124 |
| Settings sections | Component | Added. `(?:^pub (?:struct\|enum\|trait) gpui_component::setting::SettingSection(?:$\|[:< ])\|^pub fn gpui_component::setting::SettingSection::(?:new\|page\|pages)[(<]\|^pub fn gpui_component::setting::Settings::(?:section)[(<])` | [72f28383](https://github.com/longbridge/gpui-kit/commit/72f28383c7b96090de4a2b0de72f92fccd8b4cba) (v0.12.0) adds the type and section builder. | 5 | 0 | 4023–4025, 4030, 4081 |
| Public settings state | Component | Added. `(?:^pub (?:struct\|enum\|trait) gpui_component::setting::SettingsState(?:$\|[:< ])\|^pub fn gpui_component::setting::SettingsState::(?:new\|selected_index\|set_selected_index\|set_query)[(<]\|^pub fn gpui_component::setting::Settings::(?:state)[(<])` | [5a781a5c](https://github.com/longbridge/gpui-kit/commit/5a781a5ceb16d39b72693aced0c25f724209d39c) (v0.12.0) exposes SettingsState and adds selection, query and state APIs. | 6 | 0 | 4031, 4037–4040, 4082 |
| Diff span highlights | Component | Added. `(?:^pub (?:struct\|enum\|trait) gpui_component::diff::DiffSpanHighlight(?:$\|[:< ])\|^pub fn gpui_component::diff::DiffSpanHighlight::(?:new\|with_background\|with_foreground\|position\|span\|background\|foreground)[(<]\|^pub fn gpui_component::diff::Diff::(?:span_highlights)[(<])` | [fa6c72d3](https://github.com/longbridge/gpui-kit/commit/fa6c72d3384b707792ac1daa37a509845c87214c) (v0.11.0) adds the span-highlight type and builders. | 9 | 0 | 3814, 3821, 3826, 3829–3831, 3837–3838, 4074 |
| Diff pointer positions | Component | Added. `(?:^pub (?:struct\|enum\|trait) gpui_component::diff::DiffTextPosition(?:$\|[:< ])\|^pub fn gpui_component::diff::DiffTextPosition::(?:position\|offset\|text)[(<]\|^pub fn gpui_component::diff::DiffSpanHighlight::(?:with_underline)[(<])` | [a9d53719](https://github.com/longbridge/gpui-kit/commit/a9d53719f109a8c6b89cfc9733e90e127fe3be52) (v0.11.0) adds the pointer-position type and underline builder. | 5 | 0 | 3839, 3854–3856, 4075 |
| Diff source lines | Component | Added. `^pub fn gpui_component::diff::DiffFile::(?:source_lines)[(<]` | [6e88eb6b](https://github.com/longbridge/gpui-kit/commit/6e88eb6b05ca84dc8838c7f1db7d7ab7453944a8) (v0.12.0) adds the source-lines accessor. | 1 | 0 | 3819 |
| Search Replace actions | Component | Added. `(?:^pub (?:struct\|enum\|trait) gpui_component::input::ReplaceAll(?:$\|[:< ])\|^pub (?:struct\|enum\|trait) gpui_component::input::ReplaceNext(?:$\|[:< ]))` | [2fa019b5](https://github.com/longbridge/gpui-kit/commit/2fa019b5d42f7a554fccc729ea642478e5b93889) (v0.12.0) declares the actions in the search macro and exports them through input. | 2 | 0 | 4077–4078 |
| Keyboard context menu | Component | Added. `^pub (?:struct\|enum\|trait) gpui_component::menu::ShowContextMenu(?:$\|[:< ])` | [3578f240](https://github.com/longbridge/gpui-kit/commit/3578f24057be3b0e6b6018c4dbbd649e94d4cfe8) (v0.12.0) defines the action and exposes it through the menu module. | 1 | 0 | 4080 |
| Search match rendering | Component | Added. `^pub fn (?:&'static str\|alloc::string::String\|gpui_shared_string::SharedString)::render_highlighted\(` | [e06090d1](https://github.com/longbridge/gpui-kit/commit/e06090d15d1f185a9a9f07b5edfee502c8f24a4b) (v0.10.0) adds the default method on SearchableListItem. Each listed string type already implements that trait. | 6 | 0 | 3745–3748, 4055–4056 |
| SidebarGroup<E> suffix | Component | Added. `^pub fn gpui_component::sidebar::SidebarGroup<E>::(?:suffix)[(<]` | [604655e1](https://github.com/longbridge/gpui-kit/commit/604655e142a56968191b725ed40562c733be4aa1) (v0.10.0) adds the public suffix builder to this receiver. | 1 | 0 | 4045 |
| TabBar context_menu | Component | Added. `^pub fn gpui_component::tab::TabBar::(?:context_menu)[(<]` | [96a5a942](https://github.com/longbridge/gpui-kit/commit/96a5a9420e7765e43565352ea999bc359f64de34) (v0.12.0) adds the public context_menu builder to this receiver. | 1 | 0 | 4050 |
| DataTable<D> scrollbar_mode | Component | Added. `^pub fn gpui_component::table::DataTable<D>::(?:scrollbar_mode)[(<]` | [fa683227](https://github.com/longbridge/gpui-kit/commit/fa68322721579a04b3d7c96fe1c67958e19b157f) (v0.10.0) adds the public scrollbar_mode builder to this receiver. | 1 | 0 | 4051 |
| TableRow hover | Component | Added. `^pub fn gpui_component::table::TableRow::(?:hover)[(<]` | [7f0a3505](https://github.com/longbridge/gpui-kit/commit/7f0a3505592cd1f500b129ebb9b6cbae174cc355) (v0.10.0) adds the public hover builder to this receiver. | 1 | 0 | 4052 |
| TableRow id | Component | Added. `^pub fn gpui_component::table::TableRow::(?:id)[(<]` | [cbe84bc0](https://github.com/longbridge/gpui-kit/commit/cbe84bc0727813255dfc993b6f0bde95275b1b05) (v0.10.0) adds the public id builder to this receiver. | 1 | 0 | 4053 |
| Editor hit testing | Base | Added. `(?:^(?:#\[non_exhaustive\] )?pub (?:(?:struct\|enum) )?gpui_base::input::(?:InputHit\|InputHitArea)(?:$\|::)\|^pub fn gpui_base::input::InputBaseState<M>::(?:hit_test)[(<])` | [e8992dca](https://github.com/longbridge/gpui-kit/commit/e8992dca8ff74be459a8dc00fba65176781fdd13) (v0.12.0) declares the hit types, fields and cases and exposes hit_test. | 10 | 0 | 95–98, 2367, 2824–2828 |
| Editor hit testing | Component | Added. `(?:^pub use gpui_component::input::InputHit$\|^pub use gpui_component::input::InputHitArea$)` | [e8992dca](https://github.com/longbridge/gpui-kit/commit/e8992dca8ff74be459a8dc00fba65176781fdd13) (v0.12.0) introduces the public declarations and their Component re-exports. | 2 | 0 | 4193–4194 |
| Public gutter column order | Base | Added. `^pub (?:enum gpui_base::input::GutterColumn$\|gpui_base::input::GutterColumn::(?:LineNumbers\|FoldIcons)$)` | [7f82f479](https://github.com/longbridge/gpui-kit/commit/7f82f479e43d1a886bccf63bf4eaa8cdeb815ab2) (v0.12.0) makes the earlier internal GutterColumn enum public. | 2 | 0 | 2820, 2822 |
| Public gutter column order | Component | Added. `^pub use gpui_component::input::GutterColumn$` | [7f82f479](https://github.com/longbridge/gpui-kit/commit/7f82f479e43d1a886bccf63bf4eaa8cdeb815ab2) (v0.12.0) makes the Base declaration public and exports it through Component input. | 1 | 0 | 4192 |
| Editor row decorations | Base | Added. `(?:^pub (?:struct\|enum\|trait) gpui_base::input::LineDecoration(?:$\|[:< ])\|^pub (?:struct\|enum\|trait) gpui_base::input::LineDecorationCollection(?:$\|[:< ])\|^pub (?:struct\|enum\|trait) gpui_base::input::LineDecorationProvider(?:$\|[:< ])\|^pub fn gpui_base::input::LineDecoration::(?:new\|row\|background\|with_background)[(<]\|^pub fn gpui_base::input::LineDecorationCollection::(?:set_provider\|clear\|dispose\|has_provider)[(<]\|^pub fn gpui_base::input::InputBaseState<gpui_base::input::EditorMode>::(?:create_line_decorations_collection)[(<])` | [146eaf02](https://github.com/longbridge/gpui-kit/commit/146eaf025d8bb4f0f20119b4d64c4917940bd9ad) (v0.12.0) declares these types and explicit methods for provider-owned row decorations. | 12 | 0 | 2381, 2457, 2467–2468, 2474, 2479, 2482, 2485, 2487, 2836–2837, 2843 |
| Editor row decorations | Component | Added. `(?:^pub use gpui_component::input::LineDecoration$\|^pub use gpui_component::input::LineDecorationCollection$\|^pub use gpui_component::input::LineDecorationProvider$)` | [146eaf02](https://github.com/longbridge/gpui-kit/commit/146eaf025d8bb4f0f20119b4d64c4917940bd9ad) (v0.12.0) introduces the Base declarations and exposes them through Component. | 3 | 0 | 4196–4198 |
| Spelling APIs | Base | Added. `(?:^pub (?:struct\|enum\|trait) gpui_base::input::CorrectSpelling(?:$\|[:< ])\|^pub (?:struct\|enum\|trait) gpui_base::input::LearnSpelling(?:$\|[:< ])\|^pub (?:struct\|enum\|trait) gpui_base::input::Misspelling(?:$\|[:< ])\|^pub (?:struct\|enum\|trait) gpui_base::input::SpellChecker(?:$\|[:< ])\|^pub fn gpui_base::input::InputBaseState<M>::(?:spell_checker\|set_spell_checker\|context_menu_misspelling)[(<]\|^pub fn gpui_base::input::SpellChecker::(?:misspelled_words)[(<])` | [ba23f13e](https://github.com/longbridge/gpui-kit/commit/ba23f13ed2978cb8489668f62556eabe89878632) (v0.12.0) adds the spelling declarations and explicit methods. | 8 | 0 | 2362, 2378–2379, 2559, 2834–2835, 2838, 2845 |
| Spelling APIs | Component | Added. `(?:^pub use gpui_component::input::CorrectSpelling$\|^pub use gpui_component::input::LearnSpelling$\|^pub use gpui_component::input::Misspelling$\|^pub use gpui_component::input::SpellChecker$)` | [ba23f13e](https://github.com/longbridge/gpui-kit/commit/ba23f13ed2978cb8489668f62556eabe89878632) (v0.12.0) adds the re-exports of the Base declarations. | 4 | 0 | 4191, 4195, 4199, 4203 |
| Scrollbar placement | Base | Added. `(?:^pub (?:struct\|enum\|trait) gpui_base::ScrollbarPlacement(?:$\|[:< ])\|^pub fn gpui_base::ScrollbarPlacement::(?:is_left\|is_top)[(<]\|^pub fn gpui_base::input::InputBaseState<M>::(?:scrollbar_placement\|set_scrollbar_placement)[(<])` | [d7c4cdbb](https://github.com/longbridge/gpui-kit/commit/d7c4cdbbcda18157cfe3095a6931f9f525a5198d) (v0.11.0) introduces the placement enum and explicit scrollbar-side methods. | 5 | 0 | 850, 1856–1857, 2372, 2377 |
| Scrollbar placement | Component | Added. `^pub use gpui_component::scroll::ScrollbarPlacement$` | [d7c4cdbb](https://github.com/longbridge/gpui-kit/commit/d7c4cdbbcda18157cfe3095a6931f9f525a5198d) (v0.11.0) defines the Base type and re-exports it through Component scroll. | 1 | 0 | 4204 |
| Reduced motion preference | Base | Added. `(?:^pub (?:struct\|enum\|trait) gpui_base::ReduceMotionPreference(?:$\|[:< ])\|^pub fn gpui_base::set_reduce_motion_preference\()` | [e07f5bf3](https://github.com/longbridge/gpui-kit/commit/e07f5bf3d36ffd1f0625d981beb59f6fb06b39ec) (v0.10.0) defines the preference and its setter. | 2 | 0 | 849, 2605 |
| Input mode decoration storage | Base | Added and removed. `^pub type gpui_base::input::(?:InputMode\|TextareaMode)::Extras = (?:\(\)\|gpui_base::input::TextareaExtras)$` | [553b6a22](https://github.com/longbridge/gpui-kit/commit/553b6a22099db37adac7d7f37583975d40407c20) (v0.10.0) changes the explicit TextareaMode extras type. [8ae1ae16](https://github.com/longbridge/gpui-kit/commit/8ae1ae16e263d82a1a14fa6f621dac543aa77d79) (v0.12.0) makes the same change for InputMode. | 4 | 4 | 2890–2891, 2919–2920, 3156–3159 |
| Closed dock skin | Component | Added. `(?:^pub use gpui_component::dock::CLOSED_BOTTOM_STRIP$\|^pub fn gpui_component::dock::DockSkin::(?:closed_dock_extent\|is_collapsed_tab_bar_visible\|set_collapsed_tab_bar_visible)[(<])` | [d1781b02](https://github.com/longbridge/gpui-kit/commit/d1781b02932b74eca2c66c0368eb1b3487484bc2) (v0.10.0) exposes the existing Base bottom-strip constant through Component and defines the skin methods. | 4 | 0 | 3862–3863, 3865, 4190 |
| Standard-library blanket impls on newly public types | Base | Added. `(?:^impl<T> core::(?:any::Any\|borrow::Borrow(?:Mut)?<T>\|convert::From<T>) for (?:gpui_base::LayoutDirection\|gpui_base::ValueMapping\|gpui_base::input::Spacer\|gpui_base::input::ShowHover\|gpui_base::text::Link\|gpui_base::input::GutterColumn\|gpui_base::input::InputHit\|gpui_base::input::InputHitArea\|gpui_base::input::LineDecoration\|gpui_base::input::LineDecorationCollection\|gpui_base::input::CorrectSpelling\|gpui_base::input::LearnSpelling\|gpui_base::input::Misspelling\|gpui_base::ScrollbarPlacement\|gpui_base::ReduceMotionPreference)(?: where \|$)\|^impl<T, U> core::convert::(?:Into\|TryFrom\|TryInto)<U> for (?:gpui_base::LayoutDirection\|gpui_base::ValueMapping\|gpui_base::input::Spacer\|gpui_base::input::ShowHover\|gpui_base::text::Link\|gpui_base::input::GutterColumn\|gpui_base::input::InputHit\|gpui_base::input::InputHitArea\|gpui_base::input::LineDecoration\|gpui_base::input::LineDecorationCollection\|gpui_base::input::CorrectSpelling\|gpui_base::input::LearnSpelling\|gpui_base::input::Misspelling\|gpui_base::ScrollbarPlacement\|gpui_base::ReduceMotionPreference) where \|^pub fn (?:gpui_base::LayoutDirection\|gpui_base::ValueMapping\|gpui_base::input::Spacer\|gpui_base::input::ShowHover\|gpui_base::text::Link\|gpui_base::input::GutterColumn\|gpui_base::input::InputHit\|gpui_base::input::InputHitArea\|gpui_base::input::LineDecoration\|gpui_base::input::LineDecorationCollection\|gpui_base::input::CorrectSpelling\|gpui_base::input::LearnSpelling\|gpui_base::input::Misspelling\|gpui_base::ScrollbarPlacement\|gpui_base::ReduceMotionPreference)::(?:borrow\(&self\) -> &T\|borrow_mut\(&mut self\) -> &mut T\|from\(T\) -> T\|into\(self\) -> U\|try_from\(U\) -> core::result::Result<T, <U as core::convert::TryFrom<T>>::Error>\|try_into\(self\) -> core::result::Result<U, <U as core::convert::TryFrom<T>>::Error>\|type_id\(&self\) -> core::any::TypeId)$)` | Each receiver is introduced or made public by its linked Kit hunk: [6808964c](https://github.com/longbridge/gpui-kit/commit/6808964c3a5e0ef970e47b696e8a800575cb21a7) (v0.10.0), [c751b7c6](https://github.com/longbridge/gpui-kit/commit/c751b7c649a88fe3779ab46013959d26a4ed0e73) (v0.12.0), [832cfdc0](https://github.com/longbridge/gpui-kit/commit/832cfdc0baef92855191dfdbbbcacd75f59d3df0) (v0.12.0), [26f92389](https://github.com/longbridge/gpui-kit/commit/26f923893d6297ce09b53d8b6f1eff8b1ed42920) (v0.12.0), [ab7bd640](https://github.com/longbridge/gpui-kit/commit/ab7bd640021e062094cb4fd1e15fc6b465ec6a47) (v0.10.0), [7f82f479](https://github.com/longbridge/gpui-kit/commit/7f82f479e43d1a886bccf63bf4eaa8cdeb815ab2) (v0.12.0), [e8992dca](https://github.com/longbridge/gpui-kit/commit/e8992dca8ff74be459a8dc00fba65176781fdd13) (v0.12.0), [146eaf02](https://github.com/longbridge/gpui-kit/commit/146eaf025d8bb4f0f20119b4d64c4917940bd9ad) (v0.12.0), [ba23f13e](https://github.com/longbridge/gpui-kit/commit/ba23f13ed2978cb8489668f62556eabe89878632) (v0.12.0), [d7c4cdbb](https://github.com/longbridge/gpui-kit/commit/d7c4cdbbcda18157cfe3095a6931f9f525a5198d) (v0.11.0), [e07f5bf3](https://github.com/longbridge/gpui-kit/commit/e07f5bf3d36ffd1f0625d981beb59f6fb06b39ec) (v0.10.0). The emitted impl heads identify [Any](https://doc.rust-lang.org/1.100.1/core/any/trait.Any.html), [Borrow](https://doc.rust-lang.org/1.100.1/core/borrow/trait.Borrow.html), [BorrowMut](https://doc.rust-lang.org/1.100.1/core/borrow/trait.BorrowMut.html), and the [core conversion blankets](https://doc.rust-lang.org/1.100.1/src/core/convert/mod.rs.html). The rule selects their exact method signatures and excludes other derives and auto traits. | 195 | 0 | 406–419, 421, 424–437, 439, 442–455, 457, 476–489, 491, 494–507, 509, 512–525, 527, 545–558, 560, 1527–1528, 1536, 1540, 1546–1547, 1792–1793, 1801–1802, 1805–1806, 1845–1846, 1854–1855, 1860–1861, 2269–2270, 2275, 2278, 2283–2284, 2305–2306, 2318–2319, 2325–2326, 2344–2345, 2352–2353, 2356–2357, 2400–2401, 2408–2409, 2412–2413, 2416–2417, 2424–2425, 2428–2429, 2434–2435, 2446–2447, 2453–2454, 2458–2459, 2464, 2466, 2471–2472, 2477–2478, 2484, 2486, 2490–2491, 2496–2497, 2504–2505, 2508–2509, 2513–2514, 2525–2526, 2532–2533, 2539–2540, 2545–2546, 2552–2553, 2736–2737, 2744–2745, 2750–2751 |
| Standard-library blanket impls on newly public types | Component | Added. `(?:^impl<T> core::(?:any::Any\|borrow::Borrow(?:Mut)?<T>\|convert::From<T>) for (?:gpui_component::live_region::LiveRegion\|gpui_component::input::GutterStyle\|gpui_component::setting::SettingSection\|gpui_component::setting::SettingsState\|gpui_component::diff::DiffSpanHighlight\|gpui_component::diff::DiffTextPosition\|gpui_component::input::ReplaceAll\|gpui_component::input::ReplaceNext\|gpui_component::menu::ShowContextMenu)(?: where \|$)\|^impl<T, U> core::convert::(?:Into\|TryFrom\|TryInto)<U> for (?:gpui_component::live_region::LiveRegion\|gpui_component::input::GutterStyle\|gpui_component::setting::SettingSection\|gpui_component::setting::SettingsState\|gpui_component::diff::DiffSpanHighlight\|gpui_component::diff::DiffTextPosition\|gpui_component::input::ReplaceAll\|gpui_component::input::ReplaceNext\|gpui_component::menu::ShowContextMenu) where \|^pub fn (?:gpui_component::live_region::LiveRegion\|gpui_component::input::GutterStyle\|gpui_component::setting::SettingSection\|gpui_component::setting::SettingsState\|gpui_component::diff::DiffSpanHighlight\|gpui_component::diff::DiffTextPosition\|gpui_component::input::ReplaceAll\|gpui_component::input::ReplaceNext\|gpui_component::menu::ShowContextMenu)::(?:borrow\(&self\) -> &T\|borrow_mut\(&mut self\) -> &mut T\|from\(T\) -> T\|into\(self\) -> U\|try_from\(U\) -> core::result::Result<T, <U as core::convert::TryFrom<T>>::Error>\|try_into\(self\) -> core::result::Result<U, <U as core::convert::TryFrom<T>>::Error>\|type_id\(&self\) -> core::any::TypeId)$)` | Each receiver is introduced or made public by its linked Kit hunk: [d05399b1](https://github.com/longbridge/gpui-kit/commit/d05399b1242ab7de4c96841a4be2542c8dd56b65) (v0.12.0), [d758da0f](https://github.com/longbridge/gpui-kit/commit/d758da0fc195fe9d70e372a9fb44052de3329dcb) (v0.11.0), [72f28383](https://github.com/longbridge/gpui-kit/commit/72f28383c7b96090de4a2b0de72f92fccd8b4cba) (v0.12.0), [5a781a5c](https://github.com/longbridge/gpui-kit/commit/5a781a5ceb16d39b72693aced0c25f724209d39c) (v0.12.0), [fa6c72d3](https://github.com/longbridge/gpui-kit/commit/fa6c72d3384b707792ac1daa37a509845c87214c) (v0.11.0), [a9d53719](https://github.com/longbridge/gpui-kit/commit/a9d53719f109a8c6b89cfc9733e90e127fe3be52) (v0.11.0), [2fa019b5](https://github.com/longbridge/gpui-kit/commit/2fa019b5d42f7a554fccc729ea642478e5b93889) (v0.12.0), [3578f240](https://github.com/longbridge/gpui-kit/commit/3578f24057be3b0e6b6018c4dbbd649e94d4cfe8) (v0.12.0). The emitted impl heads identify [Any](https://doc.rust-lang.org/1.100.1/core/any/trait.Any.html), [Borrow](https://doc.rust-lang.org/1.100.1/core/borrow/trait.Borrow.html), [BorrowMut](https://doc.rust-lang.org/1.100.1/core/borrow/trait.BorrowMut.html), and the [core conversion blankets](https://doc.rust-lang.org/1.100.1/src/core/convert/mod.rs.html). The rule selects their exact method signatures and excludes other derives and auto traits. | 117 | 0 | 3381–3389, 3392–3400, 3403–3411, 3425–3433, 3436–3444, 3447–3455, 3466–3474, 3822–3823, 3827–3828, 3834–3835, 3844–3845, 3852–3853, 3859–3860, 3870–3871, 3877, 3879, 3885–3886, 3897–3898, 3909–3910, 3916–3917, 3921–3922, 3933–3934, 3940–3941, 3949–3950, 3953, 3962, 3978–3979, 3987–3988, 3999–4000, 4006–4007, 4019–4022, 4027–4028, 4032–4033, 4035–4036, 4042–4043 |

### UNEXPLAINED items

These records remain UNEXPLAINED. The list gives the exact report line number and item text, with duplicate records preserved. It includes derived and auto-trait entries with unverified provenance, re-exports whose origin is unverified, and declarations for which a source change has not been pinned. A receiver’s presence in a source diff does not by itself explain its other generated entries.

<details><summary>Base additions (2,520)</summary>

````text
94 #[non_exhaustive] pub enum gpui_base::input::GutterColumn
99 #[non_exhaustive] pub struct gpui_base::text::Link
101 impl !core::marker::Send for gpui_base::ValueMapping
102 impl !core::marker::Send for gpui_base::slider::SliderState
103 impl !core::marker::Send for gpui_base::text::TextViewPrepaintState
104 impl !core::marker::Sync for gpui_base::ValueMapping
105 impl !core::marker::Sync for gpui_base::slider::SliderState
106 impl !core::marker::Sync for gpui_base::text::TextViewPrepaintState
107 impl !core::panic::unwind_safe::RefUnwindSafe for gpui_base::ValueMapping
108 impl !core::panic::unwind_safe::RefUnwindSafe for gpui_base::input::LineDecorationCollection
109 impl !core::panic::unwind_safe::RefUnwindSafe for gpui_base::slider::SliderState
110 impl !core::panic::unwind_safe::UnwindSafe for gpui_base::ValueMapping
111 impl !core::panic::unwind_safe::UnwindSafe for gpui_base::input::LineDecorationCollection
112 impl !core::panic::unwind_safe::UnwindSafe for gpui_base::slider::SliderState
113 impl core::clone::Clone for gpui_base::LayoutDirection
114 impl core::clone::Clone for gpui_base::ReduceMotionPreference
115 impl core::clone::Clone for gpui_base::ScrollbarPlacement
116 impl core::clone::Clone for gpui_base::ValueMapping
117 impl core::clone::Clone for gpui_base::input::CorrectSpelling
118 impl core::clone::Clone for gpui_base::input::GutterColumn
119 impl core::clone::Clone for gpui_base::input::InputHit
120 impl core::clone::Clone for gpui_base::input::InputHitArea
121 impl core::clone::Clone for gpui_base::input::LearnSpelling
122 impl core::clone::Clone for gpui_base::input::LineDecoration
123 impl core::clone::Clone for gpui_base::input::LineDecorationCollection
124 impl core::clone::Clone for gpui_base::input::Misspelling
125 impl core::clone::Clone for gpui_base::input::ShowHover
126 impl core::clone::Clone for gpui_base::input::Spacer
127 impl core::clone::Clone for gpui_base::text::Link
128 impl core::cmp::Eq for gpui_base::LayoutDirection
129 impl core::cmp::Eq for gpui_base::ReduceMotionPreference
130 impl core::cmp::Eq for gpui_base::ScrollbarPlacement
131 impl core::cmp::Eq for gpui_base::input::CorrectSpelling
132 impl core::cmp::Eq for gpui_base::input::GutterColumn
133 impl core::cmp::Eq for gpui_base::input::InputHit
134 impl core::cmp::Eq for gpui_base::input::InputHitArea
135 impl core::cmp::Eq for gpui_base::input::Misspelling
136 impl core::cmp::Eq for gpui_base::text::Link
137 impl core::cmp::PartialEq for gpui_base::LayoutDirection
138 impl core::cmp::PartialEq for gpui_base::ReduceMotionPreference
139 impl core::cmp::PartialEq for gpui_base::ScrollbarPlacement
140 impl core::cmp::PartialEq for gpui_base::input::CorrectSpelling
141 impl core::cmp::PartialEq for gpui_base::input::GutterColumn
142 impl core::cmp::PartialEq for gpui_base::input::InputHit
143 impl core::cmp::PartialEq for gpui_base::input::InputHitArea
144 impl core::cmp::PartialEq for gpui_base::input::LearnSpelling
145 impl core::cmp::PartialEq for gpui_base::input::LineDecoration
146 impl core::cmp::PartialEq for gpui_base::input::Misspelling
147 impl core::cmp::PartialEq for gpui_base::input::ShowHover
148 impl core::cmp::PartialEq for gpui_base::input::Spacer
149 impl core::cmp::PartialEq for gpui_base::text::Link
154 impl core::default::Default for gpui_base::LayoutDirection
155 impl core::default::Default for gpui_base::ReduceMotionPreference
156 impl core::default::Default for gpui_base::ScrollbarPlacement
157 impl core::default::Default for gpui_base::ValueMapping
158 impl core::default::Default for gpui_base::input::LearnSpelling
159 impl core::default::Default for gpui_base::input::ShowHover
160 impl core::default::Default for gpui_base::input::TextareaExtras
161 impl core::fmt::Debug for gpui_base::LayoutDirection
162 impl core::fmt::Debug for gpui_base::ReduceMotionPreference
163 impl core::fmt::Debug for gpui_base::ScrollbarPlacement
164 impl core::fmt::Debug for gpui_base::input::GutterColumn
165 impl core::fmt::Debug for gpui_base::input::InputHit
166 impl core::fmt::Debug for gpui_base::input::InputHitArea
167 impl core::fmt::Debug for gpui_base::input::LearnSpelling
168 impl core::fmt::Debug for gpui_base::input::LineDecoration
169 impl core::fmt::Debug for gpui_base::input::LineDecorationCollection
170 impl core::fmt::Debug for gpui_base::input::Misspelling
171 impl core::fmt::Debug for gpui_base::input::ShowHover
172 impl core::fmt::Debug for gpui_base::input::Spacer
173 impl core::fmt::Debug for gpui_base::text::Link
174 impl core::hash::Hash for gpui_base::LayoutDirection
175 impl core::marker::Copy for gpui_base::LayoutDirection
176 impl core::marker::Copy for gpui_base::ReduceMotionPreference
177 impl core::marker::Copy for gpui_base::ScrollbarPlacement
178 impl core::marker::Copy for gpui_base::input::GutterColumn
179 impl core::marker::Copy for gpui_base::input::InputHit
180 impl core::marker::Copy for gpui_base::input::InputHitArea
181 impl core::marker::Freeze for gpui_base::LayoutDirection
182 impl core::marker::Freeze for gpui_base::ReduceMotionPreference
183 impl core::marker::Freeze for gpui_base::ScrollbarPlacement
184 impl core::marker::Freeze for gpui_base::ValueMapping
185 impl core::marker::Freeze for gpui_base::input::CorrectSpelling
186 impl core::marker::Freeze for gpui_base::input::GutterColumn
187 impl core::marker::Freeze for gpui_base::input::InputHit
188 impl core::marker::Freeze for gpui_base::input::InputHitArea
189 impl core::marker::Freeze for gpui_base::input::LearnSpelling
190 impl core::marker::Freeze for gpui_base::input::LineDecoration
191 impl core::marker::Freeze for gpui_base::input::LineDecorationCollection
192 impl core::marker::Freeze for gpui_base::input::Misspelling
193 impl core::marker::Freeze for gpui_base::input::ShowHover
194 impl core::marker::Freeze for gpui_base::input::Spacer
195 impl core::marker::Freeze for gpui_base::input::TextareaExtras
196 impl core::marker::Freeze for gpui_base::text::Link
197 impl core::marker::Send for gpui_base::LayoutDirection
198 impl core::marker::Send for gpui_base::ReduceMotionPreference
199 impl core::marker::Send for gpui_base::ScrollbarPlacement
200 impl core::marker::Send for gpui_base::input::CorrectSpelling
201 impl core::marker::Send for gpui_base::input::GutterColumn
202 impl core::marker::Send for gpui_base::input::InputHit
203 impl core::marker::Send for gpui_base::input::InputHitArea
204 impl core::marker::Send for gpui_base::input::LearnSpelling
205 impl core::marker::Send for gpui_base::input::LineDecoration
206 impl core::marker::Send for gpui_base::input::LineDecorationCollection
207 impl core::marker::Send for gpui_base::input::Misspelling
208 impl core::marker::Send for gpui_base::input::ShowHover
209 impl core::marker::Send for gpui_base::input::Spacer
210 impl core::marker::Send for gpui_base::input::TextareaExtras
211 impl core::marker::Send for gpui_base::text::Link
212 impl core::marker::StructuralPartialEq for gpui_base::LayoutDirection
213 impl core::marker::StructuralPartialEq for gpui_base::ReduceMotionPreference
214 impl core::marker::StructuralPartialEq for gpui_base::ScrollbarPlacement
215 impl core::marker::StructuralPartialEq for gpui_base::input::CorrectSpelling
216 impl core::marker::StructuralPartialEq for gpui_base::input::GutterColumn
217 impl core::marker::StructuralPartialEq for gpui_base::input::InputHit
218 impl core::marker::StructuralPartialEq for gpui_base::input::InputHitArea
219 impl core::marker::StructuralPartialEq for gpui_base::input::LearnSpelling
220 impl core::marker::StructuralPartialEq for gpui_base::input::LineDecoration
221 impl core::marker::StructuralPartialEq for gpui_base::input::Misspelling
222 impl core::marker::StructuralPartialEq for gpui_base::input::ShowHover
223 impl core::marker::StructuralPartialEq for gpui_base::input::Spacer
224 impl core::marker::StructuralPartialEq for gpui_base::text::Link
225 impl core::marker::Sync for gpui_base::LayoutDirection
226 impl core::marker::Sync for gpui_base::ReduceMotionPreference
227 impl core::marker::Sync for gpui_base::ScrollbarPlacement
228 impl core::marker::Sync for gpui_base::input::CorrectSpelling
229 impl core::marker::Sync for gpui_base::input::GutterColumn
230 impl core::marker::Sync for gpui_base::input::InputHit
231 impl core::marker::Sync for gpui_base::input::InputHitArea
232 impl core::marker::Sync for gpui_base::input::LearnSpelling
233 impl core::marker::Sync for gpui_base::input::LineDecoration
234 impl core::marker::Sync for gpui_base::input::LineDecorationCollection
235 impl core::marker::Sync for gpui_base::input::Misspelling
236 impl core::marker::Sync for gpui_base::input::ShowHover
237 impl core::marker::Sync for gpui_base::input::Spacer
238 impl core::marker::Sync for gpui_base::input::TextareaExtras
239 impl core::marker::Sync for gpui_base::text::Link
240 impl core::marker::Unpin for gpui_base::LayoutDirection
241 impl core::marker::Unpin for gpui_base::ReduceMotionPreference
242 impl core::marker::Unpin for gpui_base::ScrollbarPlacement
243 impl core::marker::Unpin for gpui_base::ValueMapping
244 impl core::marker::Unpin for gpui_base::input::CorrectSpelling
245 impl core::marker::Unpin for gpui_base::input::GutterColumn
246 impl core::marker::Unpin for gpui_base::input::InputHit
247 impl core::marker::Unpin for gpui_base::input::InputHitArea
248 impl core::marker::Unpin for gpui_base::input::LearnSpelling
249 impl core::marker::Unpin for gpui_base::input::LineDecoration
250 impl core::marker::Unpin for gpui_base::input::LineDecorationCollection
251 impl core::marker::Unpin for gpui_base::input::Misspelling
252 impl core::marker::Unpin for gpui_base::input::ShowHover
253 impl core::marker::Unpin for gpui_base::input::Spacer
254 impl core::marker::Unpin for gpui_base::input::TextareaExtras
255 impl core::marker::Unpin for gpui_base::text::Link
256 impl core::marker::UnsafeUnpin for gpui_base::LayoutDirection
257 impl core::marker::UnsafeUnpin for gpui_base::ReduceMotionPreference
258 impl core::marker::UnsafeUnpin for gpui_base::ScrollbarPlacement
259 impl core::marker::UnsafeUnpin for gpui_base::ValueMapping
260 impl core::marker::UnsafeUnpin for gpui_base::input::CorrectSpelling
261 impl core::marker::UnsafeUnpin for gpui_base::input::GutterColumn
262 impl core::marker::UnsafeUnpin for gpui_base::input::InputHit
263 impl core::marker::UnsafeUnpin for gpui_base::input::InputHitArea
264 impl core::marker::UnsafeUnpin for gpui_base::input::LearnSpelling
265 impl core::marker::UnsafeUnpin for gpui_base::input::LineDecoration
266 impl core::marker::UnsafeUnpin for gpui_base::input::LineDecorationCollection
267 impl core::marker::UnsafeUnpin for gpui_base::input::Misspelling
268 impl core::marker::UnsafeUnpin for gpui_base::input::ShowHover
269 impl core::marker::UnsafeUnpin for gpui_base::input::Spacer
270 impl core::marker::UnsafeUnpin for gpui_base::input::TextareaExtras
271 impl core::marker::UnsafeUnpin for gpui_base::text::Link
272 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::LayoutDirection
273 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::ReduceMotionPreference
274 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::ScrollbarPlacement
275 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::input::CorrectSpelling
276 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::input::GutterColumn
277 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::input::InputHit
278 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::input::InputHitArea
279 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::input::LearnSpelling
280 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::input::LineDecoration
281 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::input::Misspelling
282 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::input::ShowHover
283 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::input::Spacer
284 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::input::TextareaExtras
285 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::text::Link
286 impl core::panic::unwind_safe::UnwindSafe for gpui_base::LayoutDirection
287 impl core::panic::unwind_safe::UnwindSafe for gpui_base::ReduceMotionPreference
288 impl core::panic::unwind_safe::UnwindSafe for gpui_base::ScrollbarPlacement
289 impl core::panic::unwind_safe::UnwindSafe for gpui_base::input::CorrectSpelling
290 impl core::panic::unwind_safe::UnwindSafe for gpui_base::input::GutterColumn
291 impl core::panic::unwind_safe::UnwindSafe for gpui_base::input::InputHit
292 impl core::panic::unwind_safe::UnwindSafe for gpui_base::input::InputHitArea
293 impl core::panic::unwind_safe::UnwindSafe for gpui_base::input::LearnSpelling
294 impl core::panic::unwind_safe::UnwindSafe for gpui_base::input::LineDecoration
295 impl core::panic::unwind_safe::UnwindSafe for gpui_base::input::Misspelling
296 impl core::panic::unwind_safe::UnwindSafe for gpui_base::input::ShowHover
297 impl core::panic::unwind_safe::UnwindSafe for gpui_base::input::Spacer
298 impl core::panic::unwind_safe::UnwindSafe for gpui_base::input::TextareaExtras
299 impl core::panic::unwind_safe::UnwindSafe for gpui_base::text::Link
300 impl gpui::action::Action for gpui_base::input::CorrectSpelling
301 impl gpui::action::Action for gpui_base::input::LearnSpelling
302 impl gpui::action::Action for gpui_base::input::ShowHover
303 impl gpui::window::Focusable for gpui_base::TreeState
304 impl gpui_base::CalendarState
305 impl gpui_base::LayoutDirection
306 impl gpui_base::ScrollbarPlacement
307 impl gpui_base::ValueMapping
308 impl gpui_base::input::InputBaseState<gpui_base::input::EditorMode>
309 impl gpui_base::input::InputBaseState<gpui_base::input::EditorMode>
310 impl gpui_base::input::InputExtras for gpui_base::input::TextareaExtras
311 impl gpui_base::input::InputExtras for gpui_base::input::TextareaExtras
312 impl gpui_base::input::LineDecoration
313 impl gpui_base::input::LineDecorationCollection
314 impl gpui_base::input::Spacer
315 impl gpui_base::text::Link
316 impl<'de> serde_core::de::Deserialize<'de> for gpui_base::input::CorrectSpelling
321 impl<E> gpui_base::a11y_disabled::A11yDisabledExt for gpui_base::ResizeHandle<T, E> where E: gpui::element::Element + gpui::elements::div::InteractiveElement
323 impl<M: gpui_base::input::InputModeKind<Extras = gpui_base::input::TextareaExtras>> gpui_base::input::InputBaseState<M>
324 impl<M: gpui_base::input::InputModeKind> gpui_base::input::InputBaseState<M>
325 impl<Q, K> equivalent::Equivalent<K> for gpui_base::LayoutDirection where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
326 impl<Q, K> equivalent::Equivalent<K> for gpui_base::ReduceMotionPreference where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
327 impl<Q, K> equivalent::Equivalent<K> for gpui_base::ScrollbarPlacement where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
328 impl<Q, K> equivalent::Equivalent<K> for gpui_base::input::CorrectSpelling where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
329 impl<Q, K> equivalent::Equivalent<K> for gpui_base::input::GutterColumn where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
330 impl<Q, K> equivalent::Equivalent<K> for gpui_base::input::InputHit where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
331 impl<Q, K> equivalent::Equivalent<K> for gpui_base::input::InputHitArea where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
332 impl<Q, K> equivalent::Equivalent<K> for gpui_base::input::Misspelling where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
333 impl<Q, K> equivalent::Equivalent<K> for gpui_base::text::Link where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
334 impl<Q, K> hashbrown::Equivalent<K> for gpui_base::LayoutDirection where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
335 impl<Q, K> hashbrown::Equivalent<K> for gpui_base::ReduceMotionPreference where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
336 impl<Q, K> hashbrown::Equivalent<K> for gpui_base::ScrollbarPlacement where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
337 impl<Q, K> hashbrown::Equivalent<K> for gpui_base::input::CorrectSpelling where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
338 impl<Q, K> hashbrown::Equivalent<K> for gpui_base::input::GutterColumn where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
339 impl<Q, K> hashbrown::Equivalent<K> for gpui_base::input::InputHit where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
340 impl<Q, K> hashbrown::Equivalent<K> for gpui_base::input::InputHitArea where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
341 impl<Q, K> hashbrown::Equivalent<K> for gpui_base::input::Misspelling where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
342 impl<Q, K> hashbrown::Equivalent<K> for gpui_base::text::Link where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
343 impl<R, P> lebe::io::ReadPrimitive<R> for gpui_base::LayoutDirection where R: alloc::io::read::Read + lebe::io::ReadEndian<P>, P: core::default::Default
344 impl<R, P> lebe::io::ReadPrimitive<R> for gpui_base::ReduceMotionPreference where R: alloc::io::read::Read + lebe::io::ReadEndian<P>, P: core::default::Default
345 impl<R, P> lebe::io::ReadPrimitive<R> for gpui_base::ScrollbarPlacement where R: alloc::io::read::Read + lebe::io::ReadEndian<P>, P: core::default::Default
346 impl<R, P> lebe::io::ReadPrimitive<R> for gpui_base::ValueMapping where R: alloc::io::read::Read + lebe::io::ReadEndian<P>, P: core::default::Default
347 impl<R, P> lebe::io::ReadPrimitive<R> for gpui_base::input::LearnSpelling where R: alloc::io::read::Read + lebe::io::ReadEndian<P>, P: core::default::Default
348 impl<R, P> lebe::io::ReadPrimitive<R> for gpui_base::input::ShowHover where R: alloc::io::read::Read + lebe::io::ReadEndian<P>, P: core::default::Default
349 impl<R, P> lebe::io::ReadPrimitive<R> for gpui_base::input::TextareaExtras where R: alloc::io::read::Read + lebe::io::ReadEndian<P>, P: core::default::Default
350 impl<R: EditorLineNumberRenderer> gpui::element::IntoElement for gpui_base::Editor<R>
351 impl<R: EditorLineNumberRenderer> gpui::element::IntoElement for gpui_base::Editor<R>
352 impl<R: EditorLineNumberRenderer> gpui::view::View for gpui_base::Editor<R>
353 impl<R: EditorLineNumberRenderer> gpui::view::View for gpui_base::Editor<R>
354 impl<R> !core::panic::unwind_safe::RefUnwindSafe for gpui_base::Editor<R>
355 impl<R> !core::panic::unwind_safe::RefUnwindSafe for gpui_base::Editor<R>
356 impl<R> !core::panic::unwind_safe::UnwindSafe for gpui_base::Editor<R>
357 impl<R> !core::panic::unwind_safe::UnwindSafe for gpui_base::Editor<R>
358 impl<R> core::marker::Freeze for gpui_base::Editor<R> where R: core::marker::Freeze
359 impl<R> core::marker::Freeze for gpui_base::Editor<R> where R: core::marker::Freeze
360 impl<R> core::marker::Send for gpui_base::Editor<R> where R: core::marker::Send
361 impl<R> core::marker::Send for gpui_base::Editor<R> where R: core::marker::Send
362 impl<R> core::marker::Sync for gpui_base::Editor<R> where R: core::marker::Sync
363 impl<R> core::marker::Sync for gpui_base::Editor<R> where R: core::marker::Sync
364 impl<R> core::marker::Unpin for gpui_base::Editor<R> where R: core::marker::Unpin
365 impl<R> core::marker::Unpin for gpui_base::Editor<R> where R: core::marker::Unpin
366 impl<R> core::marker::UnsafeUnpin for gpui_base::Editor<R> where R: core::marker::UnsafeUnpin
367 impl<R> core::marker::UnsafeUnpin for gpui_base::Editor<R> where R: core::marker::UnsafeUnpin
370 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::LayoutDirection where ST: ?core::marker::Sized, DT: ?core::marker::Sized
371 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::ReduceMotionPreference where ST: ?core::marker::Sized, DT: ?core::marker::Sized
372 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::ScrollbarPlacement where ST: ?core::marker::Sized, DT: ?core::marker::Sized
373 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::ValueMapping where ST: ?core::marker::Sized, DT: ?core::marker::Sized
374 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::input::CorrectSpelling where ST: ?core::marker::Sized, DT: ?core::marker::Sized
375 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::input::GutterColumn where ST: ?core::marker::Sized, DT: ?core::marker::Sized
376 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::input::InputHit where ST: ?core::marker::Sized, DT: ?core::marker::Sized
377 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::input::InputHitArea where ST: ?core::marker::Sized, DT: ?core::marker::Sized
378 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::input::LearnSpelling where ST: ?core::marker::Sized, DT: ?core::marker::Sized
379 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::input::LineDecoration where ST: ?core::marker::Sized, DT: ?core::marker::Sized
380 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::input::LineDecorationCollection where ST: ?core::marker::Sized, DT: ?core::marker::Sized
381 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::input::Misspelling where ST: ?core::marker::Sized, DT: ?core::marker::Sized
382 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::input::ShowHover where ST: ?core::marker::Sized, DT: ?core::marker::Sized
383 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::input::Spacer where ST: ?core::marker::Sized, DT: ?core::marker::Sized
384 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::input::TextareaExtras where ST: ?core::marker::Sized, DT: ?core::marker::Sized
385 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_base::text::Link where ST: ?core::marker::Sized, DT: ?core::marker::Sized
388 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::LayoutDirection where ST: ?core::marker::Sized, DT: ?core::marker::Sized
389 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::ReduceMotionPreference where ST: ?core::marker::Sized, DT: ?core::marker::Sized
390 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::ScrollbarPlacement where ST: ?core::marker::Sized, DT: ?core::marker::Sized
391 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::ValueMapping where ST: ?core::marker::Sized, DT: ?core::marker::Sized
392 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::input::CorrectSpelling where ST: ?core::marker::Sized, DT: ?core::marker::Sized
393 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::input::GutterColumn where ST: ?core::marker::Sized, DT: ?core::marker::Sized
394 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::input::InputHit where ST: ?core::marker::Sized, DT: ?core::marker::Sized
395 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::input::InputHitArea where ST: ?core::marker::Sized, DT: ?core::marker::Sized
396 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::input::LearnSpelling where ST: ?core::marker::Sized, DT: ?core::marker::Sized
397 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::input::LineDecoration where ST: ?core::marker::Sized, DT: ?core::marker::Sized
398 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::input::LineDecorationCollection where ST: ?core::marker::Sized, DT: ?core::marker::Sized
399 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::input::Misspelling where ST: ?core::marker::Sized, DT: ?core::marker::Sized
400 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::input::ShowHover where ST: ?core::marker::Sized, DT: ?core::marker::Sized
401 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::input::Spacer where ST: ?core::marker::Sized, DT: ?core::marker::Sized
402 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::input::TextareaExtras where ST: ?core::marker::Sized, DT: ?core::marker::Sized
403 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_base::text::Link where ST: ?core::marker::Sized, DT: ?core::marker::Sized
420 impl<T, U> core::convert::Into<U> for gpui_base::input::TextareaExtras where U: core::convert::From<T>
438 impl<T, U> core::convert::TryFrom<U> for gpui_base::input::TextareaExtras where U: core::convert::Into<T>
456 impl<T, U> core::convert::TryInto<U> for gpui_base::input::TextareaExtras where U: core::convert::TryFrom<T>
458 impl<T: gpui::styled::Styled> gpui_base::LogicalStyledExt for T
459 impl<T> alloc::borrow::ToOwned for gpui_base::LayoutDirection where T: core::clone::Clone
460 impl<T> alloc::borrow::ToOwned for gpui_base::ReduceMotionPreference where T: core::clone::Clone
461 impl<T> alloc::borrow::ToOwned for gpui_base::ScrollbarPlacement where T: core::clone::Clone
462 impl<T> alloc::borrow::ToOwned for gpui_base::ValueMapping where T: core::clone::Clone
463 impl<T> alloc::borrow::ToOwned for gpui_base::input::CorrectSpelling where T: core::clone::Clone
464 impl<T> alloc::borrow::ToOwned for gpui_base::input::GutterColumn where T: core::clone::Clone
465 impl<T> alloc::borrow::ToOwned for gpui_base::input::InputHit where T: core::clone::Clone
466 impl<T> alloc::borrow::ToOwned for gpui_base::input::InputHitArea where T: core::clone::Clone
467 impl<T> alloc::borrow::ToOwned for gpui_base::input::LearnSpelling where T: core::clone::Clone
468 impl<T> alloc::borrow::ToOwned for gpui_base::input::LineDecoration where T: core::clone::Clone
469 impl<T> alloc::borrow::ToOwned for gpui_base::input::LineDecorationCollection where T: core::clone::Clone
470 impl<T> alloc::borrow::ToOwned for gpui_base::input::Misspelling where T: core::clone::Clone
471 impl<T> alloc::borrow::ToOwned for gpui_base::input::ShowHover where T: core::clone::Clone
472 impl<T> alloc::borrow::ToOwned for gpui_base::input::Spacer where T: core::clone::Clone
473 impl<T> alloc::borrow::ToOwned for gpui_base::text::Link where T: core::clone::Clone
490 impl<T> core::any::Any for gpui_base::input::TextareaExtras where T: 'static + ?core::marker::Sized
508 impl<T> core::borrow::Borrow<T> for gpui_base::input::TextareaExtras where T: ?core::marker::Sized
526 impl<T> core::borrow::BorrowMut<T> for gpui_base::input::TextareaExtras where T: ?core::marker::Sized
528 impl<T> core::clone::CloneToUninit for gpui_base::LayoutDirection where T: core::clone::Clone
529 impl<T> core::clone::CloneToUninit for gpui_base::ReduceMotionPreference where T: core::clone::Clone
530 impl<T> core::clone::CloneToUninit for gpui_base::ScrollbarPlacement where T: core::clone::Clone
531 impl<T> core::clone::CloneToUninit for gpui_base::ValueMapping where T: core::clone::Clone
532 impl<T> core::clone::CloneToUninit for gpui_base::input::CorrectSpelling where T: core::clone::Clone
533 impl<T> core::clone::CloneToUninit for gpui_base::input::GutterColumn where T: core::clone::Clone
534 impl<T> core::clone::CloneToUninit for gpui_base::input::InputHit where T: core::clone::Clone
535 impl<T> core::clone::CloneToUninit for gpui_base::input::InputHitArea where T: core::clone::Clone
536 impl<T> core::clone::CloneToUninit for gpui_base::input::LearnSpelling where T: core::clone::Clone
537 impl<T> core::clone::CloneToUninit for gpui_base::input::LineDecoration where T: core::clone::Clone
538 impl<T> core::clone::CloneToUninit for gpui_base::input::LineDecorationCollection where T: core::clone::Clone
539 impl<T> core::clone::CloneToUninit for gpui_base::input::Misspelling where T: core::clone::Clone
540 impl<T> core::clone::CloneToUninit for gpui_base::input::ShowHover where T: core::clone::Clone
541 impl<T> core::clone::CloneToUninit for gpui_base::input::Spacer where T: core::clone::Clone
542 impl<T> core::clone::CloneToUninit for gpui_base::text::Link where T: core::clone::Clone
559 impl<T> core::convert::From<T> for gpui_base::input::TextareaExtras
563 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::LayoutDirection
564 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::ReduceMotionPreference
565 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::ScrollbarPlacement
566 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::ValueMapping
567 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::input::CorrectSpelling
568 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::input::GutterColumn
569 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::input::InputHit
570 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::input::InputHitArea
571 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::input::LearnSpelling
572 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::input::LineDecoration
573 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::input::LineDecorationCollection
574 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::input::Misspelling
575 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::input::ShowHover
576 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::input::Spacer
577 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::input::TextareaExtras
578 impl<T> crossbeam_epoch::atomic::Pointable for gpui_base::text::Link
579 impl<T> dyn_clone::DynClone for gpui_base::LayoutDirection where T: core::clone::Clone
580 impl<T> dyn_clone::DynClone for gpui_base::ReduceMotionPreference where T: core::clone::Clone
581 impl<T> dyn_clone::DynClone for gpui_base::ScrollbarPlacement where T: core::clone::Clone
582 impl<T> dyn_clone::DynClone for gpui_base::ValueMapping where T: core::clone::Clone
583 impl<T> dyn_clone::DynClone for gpui_base::input::CorrectSpelling where T: core::clone::Clone
584 impl<T> dyn_clone::DynClone for gpui_base::input::GutterColumn where T: core::clone::Clone
585 impl<T> dyn_clone::DynClone for gpui_base::input::InputHit where T: core::clone::Clone
586 impl<T> dyn_clone::DynClone for gpui_base::input::InputHitArea where T: core::clone::Clone
587 impl<T> dyn_clone::DynClone for gpui_base::input::LearnSpelling where T: core::clone::Clone
588 impl<T> dyn_clone::DynClone for gpui_base::input::LineDecoration where T: core::clone::Clone
589 impl<T> dyn_clone::DynClone for gpui_base::input::LineDecorationCollection where T: core::clone::Clone
590 impl<T> dyn_clone::DynClone for gpui_base::input::Misspelling where T: core::clone::Clone
591 impl<T> dyn_clone::DynClone for gpui_base::input::ShowHover where T: core::clone::Clone
592 impl<T> dyn_clone::DynClone for gpui_base::input::Spacer where T: core::clone::Clone
593 impl<T> dyn_clone::DynClone for gpui_base::text::Link where T: core::clone::Clone
596 impl<T> either::into_either::IntoEither for gpui_base::LayoutDirection
597 impl<T> either::into_either::IntoEither for gpui_base::ReduceMotionPreference
598 impl<T> either::into_either::IntoEither for gpui_base::ScrollbarPlacement
599 impl<T> either::into_either::IntoEither for gpui_base::ValueMapping
600 impl<T> either::into_either::IntoEither for gpui_base::input::CorrectSpelling
601 impl<T> either::into_either::IntoEither for gpui_base::input::GutterColumn
602 impl<T> either::into_either::IntoEither for gpui_base::input::InputHit
603 impl<T> either::into_either::IntoEither for gpui_base::input::InputHitArea
604 impl<T> either::into_either::IntoEither for gpui_base::input::LearnSpelling
605 impl<T> either::into_either::IntoEither for gpui_base::input::LineDecoration
606 impl<T> either::into_either::IntoEither for gpui_base::input::LineDecorationCollection
607 impl<T> either::into_either::IntoEither for gpui_base::input::Misspelling
608 impl<T> either::into_either::IntoEither for gpui_base::input::ShowHover
609 impl<T> either::into_either::IntoEither for gpui_base::input::Spacer
610 impl<T> either::into_either::IntoEither for gpui_base::input::TextareaExtras
611 impl<T> either::into_either::IntoEither for gpui_base::text::Link
614 impl<T> gpui::element::IntoElement for gpui_base::Positioner where T: gpui::element::Element
616 impl<T> gpui::element::IntoElement for gpui_base::RoundedFrameCover where T: gpui::element::Element
617 impl<T> gpui::element::IntoElement for gpui_base::ScrollBounce where T: gpui::element::Element
618 impl<T> gpui::element::IntoElement for gpui_base::ScrollableMask<H> where T: gpui::element::Element
619 impl<T> gpui::element::IntoElement for gpui_base::Scrollbar where T: gpui::element::Element
620 impl<T> gpui::element::IntoElement for gpui_base::SelectableText where T: gpui::element::Element
621 impl<T> gpui::element::IntoElement for gpui_base::TextSelectionLayer where T: gpui::element::Element
622 impl<T> gpui::element::IntoElement for gpui_base::VirtualList where T: gpui::element::Element
623 impl<T> gpui::element::IntoElement for gpui_base::plot::PlotAppearScope where T: gpui::element::Element
624 impl<T> gpui::element::IntoElement for gpui_base::plot::PlotElement<P> where T: gpui::element::Element
629 impl<T> gpui_base::LogicalStyledExt for gpui_base::Accordion where T: gpui::styled::Styled
630 impl<T> gpui_base::LogicalStyledExt for gpui_base::AccordionHeader where T: gpui::styled::Styled
631 impl<T> gpui_base::LogicalStyledExt for gpui_base::AccordionItem where T: gpui::styled::Styled
632 impl<T> gpui_base::LogicalStyledExt for gpui_base::AccordionPanel where T: gpui::styled::Styled
633 impl<T> gpui_base::LogicalStyledExt for gpui_base::AccordionTrigger where T: gpui::styled::Styled
634 impl<T> gpui_base::LogicalStyledExt for gpui_base::AlertDialog where T: gpui::styled::Styled
635 impl<T> gpui_base::LogicalStyledExt for gpui_base::AlertDialogAction where T: gpui::styled::Styled
636 impl<T> gpui_base::LogicalStyledExt for gpui_base::AlertDialogBackdrop where T: gpui::styled::Styled
637 impl<T> gpui_base::LogicalStyledExt for gpui_base::AlertDialogCancel where T: gpui::styled::Styled
638 impl<T> gpui_base::LogicalStyledExt for gpui_base::AlertDialogClose where T: gpui::styled::Styled
639 impl<T> gpui_base::LogicalStyledExt for gpui_base::AlertDialogDescription where T: gpui::styled::Styled
640 impl<T> gpui_base::LogicalStyledExt for gpui_base::AlertDialogPopup where T: gpui::styled::Styled
641 impl<T> gpui_base::LogicalStyledExt for gpui_base::AlertDialogTitle where T: gpui::styled::Styled
642 impl<T> gpui_base::LogicalStyledExt for gpui_base::Avatar where T: gpui::styled::Styled
643 impl<T> gpui_base::LogicalStyledExt for gpui_base::AvatarFallback where T: gpui::styled::Styled
644 impl<T> gpui_base::LogicalStyledExt for gpui_base::AvatarImage where T: gpui::styled::Styled
645 impl<T> gpui_base::LogicalStyledExt for gpui_base::Button where T: gpui::styled::Styled
646 impl<T> gpui_base::LogicalStyledExt for gpui_base::Calendar where T: gpui::styled::Styled
647 impl<T> gpui_base::LogicalStyledExt for gpui_base::CalendarItem where T: gpui::styled::Styled
648 impl<T> gpui_base::LogicalStyledExt for gpui_base::Checkbox where T: gpui::styled::Styled
649 impl<T> gpui_base::LogicalStyledExt for gpui_base::CheckboxIndicator where T: gpui::styled::Styled
650 impl<T> gpui_base::LogicalStyledExt for gpui_base::Collapsible where T: gpui::styled::Styled
651 impl<T> gpui_base::LogicalStyledExt for gpui_base::ColorPicker where T: gpui::styled::Styled
652 impl<T> gpui_base::LogicalStyledExt for gpui_base::ColorSwatch where T: gpui::styled::Styled
653 impl<T> gpui_base::LogicalStyledExt for gpui_base::Combobox where T: gpui::styled::Styled
654 impl<T> gpui_base::LogicalStyledExt for gpui_base::DatePicker where T: gpui::styled::Styled
655 impl<T> gpui_base::LogicalStyledExt for gpui_base::Dialog where T: gpui::styled::Styled
656 impl<T> gpui_base::LogicalStyledExt for gpui_base::DialogBackdrop where T: gpui::styled::Styled
657 impl<T> gpui_base::LogicalStyledExt for gpui_base::DialogClose where T: gpui::styled::Styled
658 impl<T> gpui_base::LogicalStyledExt for gpui_base::DialogDescription where T: gpui::styled::Styled
659 impl<T> gpui_base::LogicalStyledExt for gpui_base::DialogPopup where T: gpui::styled::Styled
660 impl<T> gpui_base::LogicalStyledExt for gpui_base::DialogTitle where T: gpui::styled::Styled
661 impl<T> gpui_base::LogicalStyledExt for gpui_base::GridItem where T: gpui::styled::Styled
662 impl<T> gpui_base::LogicalStyledExt for gpui_base::GridItem where T: gpui::styled::Styled
663 impl<T> gpui_base::LogicalStyledExt for gpui_base::GridLayout where T: gpui::styled::Styled
664 impl<T> gpui_base::LogicalStyledExt for gpui_base::GridLayout where T: gpui::styled::Styled
665 impl<T> gpui_base::LogicalStyledExt for gpui_base::HoverCard where T: gpui::styled::Styled
666 impl<T> gpui_base::LogicalStyledExt for gpui_base::InputBase where T: gpui::styled::Styled
667 impl<T> gpui_base::LogicalStyledExt for gpui_base::InputBase where T: gpui::styled::Styled
668 impl<T> gpui_base::LogicalStyledExt for gpui_base::Link where T: gpui::styled::Styled
669 impl<T> gpui_base::LogicalStyledExt for gpui_base::NavPage where T: gpui::styled::Styled
670 impl<T> gpui_base::LogicalStyledExt for gpui_base::NavStack where T: gpui::styled::Styled
671 impl<T> gpui_base::LogicalStyledExt for gpui_base::NumberInput where T: gpui::styled::Styled
672 impl<T> gpui_base::LogicalStyledExt for gpui_base::NumberInputText where T: gpui::styled::Styled
673 impl<T> gpui_base::LogicalStyledExt for gpui_base::OtpInput where T: gpui::styled::Styled
674 impl<T> gpui_base::LogicalStyledExt for gpui_base::Pagination where T: gpui::styled::Styled
675 impl<T> gpui_base::LogicalStyledExt for gpui_base::Popover where T: gpui::styled::Styled
676 impl<T> gpui_base::LogicalStyledExt for gpui_base::Popup where T: gpui::styled::Styled
677 impl<T> gpui_base::LogicalStyledExt for gpui_base::Progress where T: gpui::styled::Styled
678 impl<T> gpui_base::LogicalStyledExt for gpui_base::ProgressIndicator where T: gpui::styled::Styled
679 impl<T> gpui_base::LogicalStyledExt for gpui_base::ProgressTrack where T: gpui::styled::Styled
680 impl<T> gpui_base::LogicalStyledExt for gpui_base::Radio where T: gpui::styled::Styled
681 impl<T> gpui_base::LogicalStyledExt for gpui_base::RadioGroup where T: gpui::styled::Styled
682 impl<T> gpui_base::LogicalStyledExt for gpui_base::ResizablePanel where T: gpui::styled::Styled
683 impl<T> gpui_base::LogicalStyledExt for gpui_base::Root where T: gpui::styled::Styled
684 impl<T> gpui_base::LogicalStyledExt for gpui_base::Select where T: gpui::styled::Styled
685 impl<T> gpui_base::LogicalStyledExt for gpui_base::Sheet where T: gpui::styled::Styled
686 impl<T> gpui_base::LogicalStyledExt for gpui_base::StateStyle where T: gpui::styled::Styled
687 impl<T> gpui_base::LogicalStyledExt for gpui_base::Switch where T: gpui::styled::Styled
688 impl<T> gpui_base::LogicalStyledExt for gpui_base::SwitchThumb where T: gpui::styled::Styled
689 impl<T> gpui_base::LogicalStyledExt for gpui_base::SwitchTrack where T: gpui::styled::Styled
690 impl<T> gpui_base::LogicalStyledExt for gpui_base::Tab where T: gpui::styled::Styled
691 impl<T> gpui_base::LogicalStyledExt for gpui_base::Table where T: gpui::styled::Styled
692 impl<T> gpui_base::LogicalStyledExt for gpui_base::TableBody where T: gpui::styled::Styled
693 impl<T> gpui_base::LogicalStyledExt for gpui_base::TableCaption where T: gpui::styled::Styled
694 impl<T> gpui_base::LogicalStyledExt for gpui_base::TableCell where T: gpui::styled::Styled
695 impl<T> gpui_base::LogicalStyledExt for gpui_base::TableHead where T: gpui::styled::Styled
696 impl<T> gpui_base::LogicalStyledExt for gpui_base::TableHeader where T: gpui::styled::Styled
697 impl<T> gpui_base::LogicalStyledExt for gpui_base::TableRow where T: gpui::styled::Styled
698 impl<T> gpui_base::LogicalStyledExt for gpui_base::Tabs where T: gpui::styled::Styled
699 impl<T> gpui_base::LogicalStyledExt for gpui_base::TimeField where T: gpui::styled::Styled
700 impl<T> gpui_base::LogicalStyledExt for gpui_base::TimeFieldSegment where T: gpui::styled::Styled
701 impl<T> gpui_base::LogicalStyledExt for gpui_base::Toast where T: gpui::styled::Styled
702 impl<T> gpui_base::LogicalStyledExt for gpui_base::ToastStack where T: gpui::styled::Styled
703 impl<T> gpui_base::LogicalStyledExt for gpui_base::Toggle where T: gpui::styled::Styled
704 impl<T> gpui_base::LogicalStyledExt for gpui_base::ToggleGroup where T: gpui::styled::Styled
705 impl<T> gpui_base::LogicalStyledExt for gpui_base::Toolbar where T: gpui::styled::Styled
706 impl<T> gpui_base::LogicalStyledExt for gpui_base::ToolbarGroup where T: gpui::styled::Styled
707 impl<T> gpui_base::LogicalStyledExt for gpui_base::Tooltip where T: gpui::styled::Styled
708 impl<T> gpui_base::LogicalStyledExt for gpui_base::Tree where T: gpui::styled::Styled
709 impl<T> gpui_base::LogicalStyledExt for gpui_base::VirtualList where T: gpui::styled::Styled
710 impl<T> gpui_base::LogicalStyledExt for gpui_base::slider::Slider where T: gpui::styled::Styled
711 impl<T> gpui_base::LogicalStyledExt for gpui_base::slider::Slider where T: gpui::styled::Styled
712 impl<T> gpui_base::LogicalStyledExt for gpui_base::slider::SliderIndicator where T: gpui::styled::Styled
713 impl<T> gpui_base::LogicalStyledExt for gpui_base::slider::SliderIndicator where T: gpui::styled::Styled
714 impl<T> gpui_base::LogicalStyledExt for gpui_base::slider::SliderThumb where T: gpui::styled::Styled
715 impl<T> gpui_base::LogicalStyledExt for gpui_base::slider::SliderThumb where T: gpui::styled::Styled
716 impl<T> gpui_base::LogicalStyledExt for gpui_base::slider::SliderTrack where T: gpui::styled::Styled
717 impl<T> gpui_base::LogicalStyledExt for gpui_base::slider::SliderTrack where T: gpui::styled::Styled
718 impl<T> gpui_base::LogicalStyledExt for gpui_base::text::TextView where T: gpui::styled::Styled
719 impl<T> gpui_base::LogicalStyledExt for gpui_base::text::TextView where T: gpui::styled::Styled
722 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::LayoutDirection where T: ?core::marker::Sized
723 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::ReduceMotionPreference where T: ?core::marker::Sized
724 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::ScrollbarPlacement where T: ?core::marker::Sized
725 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::ValueMapping where T: ?core::marker::Sized
726 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::input::CorrectSpelling where T: ?core::marker::Sized
727 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::input::GutterColumn where T: ?core::marker::Sized
728 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::input::InputHit where T: ?core::marker::Sized
729 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::input::InputHitArea where T: ?core::marker::Sized
730 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::input::LearnSpelling where T: ?core::marker::Sized
731 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::input::LineDecoration where T: ?core::marker::Sized
732 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::input::LineDecorationCollection where T: ?core::marker::Sized
733 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::input::Misspelling where T: ?core::marker::Sized
734 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::input::ShowHover where T: ?core::marker::Sized
735 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::input::Spacer where T: ?core::marker::Sized
736 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::input::TextareaExtras where T: ?core::marker::Sized
737 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_base::text::Link where T: ?core::marker::Sized
738 impl<T> serde_core::de::DeserializeOwned for gpui_base::input::CorrectSpelling where T: for<'de> serde_core::de::Deserialize<'de>
741 impl<T> tracing::instrument::Instrument for gpui_base::LayoutDirection
742 impl<T> tracing::instrument::Instrument for gpui_base::ReduceMotionPreference
743 impl<T> tracing::instrument::Instrument for gpui_base::ScrollbarPlacement
744 impl<T> tracing::instrument::Instrument for gpui_base::ValueMapping
745 impl<T> tracing::instrument::Instrument for gpui_base::input::CorrectSpelling
746 impl<T> tracing::instrument::Instrument for gpui_base::input::GutterColumn
747 impl<T> tracing::instrument::Instrument for gpui_base::input::InputHit
748 impl<T> tracing::instrument::Instrument for gpui_base::input::InputHitArea
749 impl<T> tracing::instrument::Instrument for gpui_base::input::LearnSpelling
750 impl<T> tracing::instrument::Instrument for gpui_base::input::LineDecoration
751 impl<T> tracing::instrument::Instrument for gpui_base::input::LineDecorationCollection
752 impl<T> tracing::instrument::Instrument for gpui_base::input::Misspelling
753 impl<T> tracing::instrument::Instrument for gpui_base::input::ShowHover
754 impl<T> tracing::instrument::Instrument for gpui_base::input::Spacer
755 impl<T> tracing::instrument::Instrument for gpui_base::input::TextareaExtras
756 impl<T> tracing::instrument::Instrument for gpui_base::text::Link
759 impl<T> tracing::instrument::WithSubscriber for gpui_base::LayoutDirection
760 impl<T> tracing::instrument::WithSubscriber for gpui_base::ReduceMotionPreference
761 impl<T> tracing::instrument::WithSubscriber for gpui_base::ScrollbarPlacement
762 impl<T> tracing::instrument::WithSubscriber for gpui_base::ValueMapping
763 impl<T> tracing::instrument::WithSubscriber for gpui_base::input::CorrectSpelling
764 impl<T> tracing::instrument::WithSubscriber for gpui_base::input::GutterColumn
765 impl<T> tracing::instrument::WithSubscriber for gpui_base::input::InputHit
766 impl<T> tracing::instrument::WithSubscriber for gpui_base::input::InputHitArea
767 impl<T> tracing::instrument::WithSubscriber for gpui_base::input::LearnSpelling
768 impl<T> tracing::instrument::WithSubscriber for gpui_base::input::LineDecoration
769 impl<T> tracing::instrument::WithSubscriber for gpui_base::input::LineDecorationCollection
770 impl<T> tracing::instrument::WithSubscriber for gpui_base::input::Misspelling
771 impl<T> tracing::instrument::WithSubscriber for gpui_base::input::ShowHover
772 impl<T> tracing::instrument::WithSubscriber for gpui_base::input::Spacer
773 impl<T> tracing::instrument::WithSubscriber for gpui_base::input::TextareaExtras
774 impl<T> tracing::instrument::WithSubscriber for gpui_base::text::Link
777 impl<T> yoke::erased::ErasedDestructor for gpui_base::LayoutDirection where T: 'static
778 impl<T> yoke::erased::ErasedDestructor for gpui_base::ReduceMotionPreference where T: 'static
779 impl<T> yoke::erased::ErasedDestructor for gpui_base::ScrollbarPlacement where T: 'static
780 impl<T> yoke::erased::ErasedDestructor for gpui_base::ValueMapping where T: 'static
781 impl<T> yoke::erased::ErasedDestructor for gpui_base::input::CorrectSpelling where T: 'static
782 impl<T> yoke::erased::ErasedDestructor for gpui_base::input::GutterColumn where T: 'static
783 impl<T> yoke::erased::ErasedDestructor for gpui_base::input::InputHit where T: 'static
784 impl<T> yoke::erased::ErasedDestructor for gpui_base::input::InputHitArea where T: 'static
785 impl<T> yoke::erased::ErasedDestructor for gpui_base::input::LearnSpelling where T: 'static
786 impl<T> yoke::erased::ErasedDestructor for gpui_base::input::LineDecoration where T: 'static
787 impl<T> yoke::erased::ErasedDestructor for gpui_base::input::LineDecorationCollection where T: 'static
788 impl<T> yoke::erased::ErasedDestructor for gpui_base::input::Misspelling where T: 'static
789 impl<T> yoke::erased::ErasedDestructor for gpui_base::input::ShowHover where T: 'static
790 impl<T> yoke::erased::ErasedDestructor for gpui_base::input::Spacer where T: 'static
791 impl<T> yoke::erased::ErasedDestructor for gpui_base::input::TextareaExtras where T: 'static
792 impl<T> yoke::erased::ErasedDestructor for gpui_base::text::Link where T: 'static
795 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::LayoutDirection where T: ?core::marker::Sized
796 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::ReduceMotionPreference where T: ?core::marker::Sized
797 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::ScrollbarPlacement where T: ?core::marker::Sized
798 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::ValueMapping where T: ?core::marker::Sized
799 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::input::CorrectSpelling where T: ?core::marker::Sized
800 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::input::GutterColumn where T: ?core::marker::Sized
801 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::input::InputHit where T: ?core::marker::Sized
802 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::input::InputHitArea where T: ?core::marker::Sized
803 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::input::LearnSpelling where T: ?core::marker::Sized
804 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::input::LineDecoration where T: ?core::marker::Sized
805 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::input::LineDecorationCollection where T: ?core::marker::Sized
806 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::input::Misspelling where T: ?core::marker::Sized
807 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::input::ShowHover where T: ?core::marker::Sized
808 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::input::Spacer where T: ?core::marker::Sized
809 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::input::TextareaExtras where T: ?core::marker::Sized
810 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_base::text::Link where T: ?core::marker::Sized
813 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::LayoutDirection where V: ppv_lite86::types::MultiLane<T>
814 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::ReduceMotionPreference where V: ppv_lite86::types::MultiLane<T>
815 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::ScrollbarPlacement where V: ppv_lite86::types::MultiLane<T>
816 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::ValueMapping where V: ppv_lite86::types::MultiLane<T>
817 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::input::CorrectSpelling where V: ppv_lite86::types::MultiLane<T>
818 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::input::GutterColumn where V: ppv_lite86::types::MultiLane<T>
819 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::input::InputHit where V: ppv_lite86::types::MultiLane<T>
820 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::input::InputHitArea where V: ppv_lite86::types::MultiLane<T>
821 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::input::LearnSpelling where V: ppv_lite86::types::MultiLane<T>
822 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::input::LineDecoration where V: ppv_lite86::types::MultiLane<T>
823 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::input::LineDecorationCollection where V: ppv_lite86::types::MultiLane<T>
824 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::input::Misspelling where V: ppv_lite86::types::MultiLane<T>
825 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::input::ShowHover where V: ppv_lite86::types::MultiLane<T>
826 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::input::Spacer where V: ppv_lite86::types::MultiLane<T>
827 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::input::TextareaExtras where V: ppv_lite86::types::MultiLane<T>
828 impl<V, T> ppv_lite86::types::VZip<V> for gpui_base::text::Link where V: ppv_lite86::types::MultiLane<T>
831 pub const gpui_base::LayoutDirection::ALIGN: usize
832 pub const gpui_base::ReduceMotionPreference::ALIGN: usize
833 pub const gpui_base::ScrollbarPlacement::ALIGN: usize
834 pub const gpui_base::ValueMapping::ALIGN: usize
835 pub const gpui_base::dock::CLOSED_BOTTOM_STRIP: gpui::geometry::Pixels
836 pub const gpui_base::input::CorrectSpelling::ALIGN: usize
837 pub const gpui_base::input::GutterColumn::ALIGN: usize
838 pub const gpui_base::input::InputHit::ALIGN: usize
839 pub const gpui_base::input::InputHitArea::ALIGN: usize
840 pub const gpui_base::input::LearnSpelling::ALIGN: usize
841 pub const gpui_base::input::LineDecoration::ALIGN: usize
842 pub const gpui_base::input::LineDecorationCollection::ALIGN: usize
843 pub const gpui_base::input::Misspelling::ALIGN: usize
844 pub const gpui_base::input::ShowHover::ALIGN: usize
845 pub const gpui_base::input::Spacer::ALIGN: usize
846 pub const gpui_base::input::TextareaExtras::ALIGN: usize
847 pub const gpui_base::text::Link::ALIGN: usize
852 pub fn ()::decorations_revision(&self) -> u64
853 pub fn ()::has_gutter_icons(&self) -> bool
854 pub fn ()::has_line_decorations(&self) -> bool
855 pub fn ()::line_decorations(&self, core::ops::range::Range<usize>, &gpui::app::App) -> alloc::vec::Vec<gpui_base::input::LineDecoration>
856 pub fn ()::spacer_provider(&self) -> core::option::Option<alloc::rc::Rc<dyn gpui_base::input::SpacerProvider>>
857 pub fn T::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
858 pub fn T::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
859 pub fn T::flex_row_dir(self, &gpui::app::App) -> Self
860 pub fn T::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
861 pub fn T::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
862 pub fn T::justify_flex_end(self) -> Self
863 pub fn T::justify_flex_start(self) -> Self
864 pub fn T::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
865 pub fn T::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
866 pub fn T::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
867 pub fn T::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
868 pub fn T::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
869 pub fn T::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
870 pub fn T::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
871 pub fn T::text_end(self, &gpui::app::App) -> Self
872 pub fn T::text_start(self, &gpui::app::App) -> Self
873 pub fn gpui_base::Accordion::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
874 pub fn gpui_base::Accordion::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
875 pub fn gpui_base::Accordion::flex_row_dir(self, &gpui::app::App) -> Self
876 pub fn gpui_base::Accordion::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
877 pub fn gpui_base::Accordion::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
878 pub fn gpui_base::Accordion::justify_flex_end(self) -> Self
879 pub fn gpui_base::Accordion::justify_flex_start(self) -> Self
880 pub fn gpui_base::Accordion::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
881 pub fn gpui_base::Accordion::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
882 pub fn gpui_base::Accordion::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
883 pub fn gpui_base::Accordion::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
884 pub fn gpui_base::Accordion::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
885 pub fn gpui_base::Accordion::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
886 pub fn gpui_base::Accordion::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
887 pub fn gpui_base::Accordion::text_end(self, &gpui::app::App) -> Self
888 pub fn gpui_base::Accordion::text_start(self, &gpui::app::App) -> Self
889 pub fn gpui_base::AccordionHeader::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
890 pub fn gpui_base::AccordionHeader::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
891 pub fn gpui_base::AccordionHeader::flex_row_dir(self, &gpui::app::App) -> Self
892 pub fn gpui_base::AccordionHeader::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
893 pub fn gpui_base::AccordionHeader::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
894 pub fn gpui_base::AccordionHeader::justify_flex_end(self) -> Self
895 pub fn gpui_base::AccordionHeader::justify_flex_start(self) -> Self
896 pub fn gpui_base::AccordionHeader::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
897 pub fn gpui_base::AccordionHeader::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
898 pub fn gpui_base::AccordionHeader::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
899 pub fn gpui_base::AccordionHeader::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
900 pub fn gpui_base::AccordionHeader::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
901 pub fn gpui_base::AccordionHeader::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
902 pub fn gpui_base::AccordionHeader::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
903 pub fn gpui_base::AccordionHeader::text_end(self, &gpui::app::App) -> Self
904 pub fn gpui_base::AccordionHeader::text_start(self, &gpui::app::App) -> Self
905 pub fn gpui_base::AccordionItem::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
906 pub fn gpui_base::AccordionItem::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
907 pub fn gpui_base::AccordionItem::flex_row_dir(self, &gpui::app::App) -> Self
908 pub fn gpui_base::AccordionItem::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
909 pub fn gpui_base::AccordionItem::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
910 pub fn gpui_base::AccordionItem::justify_flex_end(self) -> Self
911 pub fn gpui_base::AccordionItem::justify_flex_start(self) -> Self
912 pub fn gpui_base::AccordionItem::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
913 pub fn gpui_base::AccordionItem::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
914 pub fn gpui_base::AccordionItem::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
915 pub fn gpui_base::AccordionItem::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
916 pub fn gpui_base::AccordionItem::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
917 pub fn gpui_base::AccordionItem::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
918 pub fn gpui_base::AccordionItem::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
919 pub fn gpui_base::AccordionItem::text_end(self, &gpui::app::App) -> Self
920 pub fn gpui_base::AccordionItem::text_start(self, &gpui::app::App) -> Self
921 pub fn gpui_base::AccordionPanel::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
922 pub fn gpui_base::AccordionPanel::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
923 pub fn gpui_base::AccordionPanel::flex_row_dir(self, &gpui::app::App) -> Self
924 pub fn gpui_base::AccordionPanel::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
925 pub fn gpui_base::AccordionPanel::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
926 pub fn gpui_base::AccordionPanel::justify_flex_end(self) -> Self
927 pub fn gpui_base::AccordionPanel::justify_flex_start(self) -> Self
928 pub fn gpui_base::AccordionPanel::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
929 pub fn gpui_base::AccordionPanel::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
930 pub fn gpui_base::AccordionPanel::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
931 pub fn gpui_base::AccordionPanel::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
932 pub fn gpui_base::AccordionPanel::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
933 pub fn gpui_base::AccordionPanel::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
934 pub fn gpui_base::AccordionPanel::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
935 pub fn gpui_base::AccordionPanel::text_end(self, &gpui::app::App) -> Self
936 pub fn gpui_base::AccordionPanel::text_start(self, &gpui::app::App) -> Self
937 pub fn gpui_base::AccordionTrigger::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
938 pub fn gpui_base::AccordionTrigger::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
939 pub fn gpui_base::AccordionTrigger::flex_row_dir(self, &gpui::app::App) -> Self
940 pub fn gpui_base::AccordionTrigger::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
941 pub fn gpui_base::AccordionTrigger::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
942 pub fn gpui_base::AccordionTrigger::justify_flex_end(self) -> Self
943 pub fn gpui_base::AccordionTrigger::justify_flex_start(self) -> Self
944 pub fn gpui_base::AccordionTrigger::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
945 pub fn gpui_base::AccordionTrigger::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
946 pub fn gpui_base::AccordionTrigger::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
947 pub fn gpui_base::AccordionTrigger::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
948 pub fn gpui_base::AccordionTrigger::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
949 pub fn gpui_base::AccordionTrigger::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
950 pub fn gpui_base::AccordionTrigger::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
951 pub fn gpui_base::AccordionTrigger::text_end(self, &gpui::app::App) -> Self
952 pub fn gpui_base::AccordionTrigger::text_start(self, &gpui::app::App) -> Self
953 pub fn gpui_base::AlertDialog::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
954 pub fn gpui_base::AlertDialog::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
955 pub fn gpui_base::AlertDialog::flex_row_dir(self, &gpui::app::App) -> Self
956 pub fn gpui_base::AlertDialog::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
957 pub fn gpui_base::AlertDialog::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
958 pub fn gpui_base::AlertDialog::justify_flex_end(self) -> Self
959 pub fn gpui_base::AlertDialog::justify_flex_start(self) -> Self
960 pub fn gpui_base::AlertDialog::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
961 pub fn gpui_base::AlertDialog::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
962 pub fn gpui_base::AlertDialog::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
963 pub fn gpui_base::AlertDialog::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
964 pub fn gpui_base::AlertDialog::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
965 pub fn gpui_base::AlertDialog::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
966 pub fn gpui_base::AlertDialog::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
967 pub fn gpui_base::AlertDialog::text_end(self, &gpui::app::App) -> Self
968 pub fn gpui_base::AlertDialog::text_start(self, &gpui::app::App) -> Self
969 pub fn gpui_base::AlertDialogAction::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
970 pub fn gpui_base::AlertDialogAction::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
971 pub fn gpui_base::AlertDialogAction::flex_row_dir(self, &gpui::app::App) -> Self
972 pub fn gpui_base::AlertDialogAction::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
973 pub fn gpui_base::AlertDialogAction::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
974 pub fn gpui_base::AlertDialogAction::justify_flex_end(self) -> Self
975 pub fn gpui_base::AlertDialogAction::justify_flex_start(self) -> Self
976 pub fn gpui_base::AlertDialogAction::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
977 pub fn gpui_base::AlertDialogAction::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
978 pub fn gpui_base::AlertDialogAction::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
979 pub fn gpui_base::AlertDialogAction::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
980 pub fn gpui_base::AlertDialogAction::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
981 pub fn gpui_base::AlertDialogAction::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
982 pub fn gpui_base::AlertDialogAction::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
983 pub fn gpui_base::AlertDialogAction::text_end(self, &gpui::app::App) -> Self
984 pub fn gpui_base::AlertDialogAction::text_start(self, &gpui::app::App) -> Self
985 pub fn gpui_base::AlertDialogBackdrop::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
986 pub fn gpui_base::AlertDialogBackdrop::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
987 pub fn gpui_base::AlertDialogBackdrop::flex_row_dir(self, &gpui::app::App) -> Self
988 pub fn gpui_base::AlertDialogBackdrop::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
989 pub fn gpui_base::AlertDialogBackdrop::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
990 pub fn gpui_base::AlertDialogBackdrop::justify_flex_end(self) -> Self
991 pub fn gpui_base::AlertDialogBackdrop::justify_flex_start(self) -> Self
992 pub fn gpui_base::AlertDialogBackdrop::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
993 pub fn gpui_base::AlertDialogBackdrop::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
994 pub fn gpui_base::AlertDialogBackdrop::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
995 pub fn gpui_base::AlertDialogBackdrop::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
996 pub fn gpui_base::AlertDialogBackdrop::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
997 pub fn gpui_base::AlertDialogBackdrop::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
998 pub fn gpui_base::AlertDialogBackdrop::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
999 pub fn gpui_base::AlertDialogBackdrop::text_end(self, &gpui::app::App) -> Self
1000 pub fn gpui_base::AlertDialogBackdrop::text_start(self, &gpui::app::App) -> Self
1001 pub fn gpui_base::AlertDialogCancel::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1002 pub fn gpui_base::AlertDialogCancel::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1003 pub fn gpui_base::AlertDialogCancel::flex_row_dir(self, &gpui::app::App) -> Self
1004 pub fn gpui_base::AlertDialogCancel::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1005 pub fn gpui_base::AlertDialogCancel::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1006 pub fn gpui_base::AlertDialogCancel::justify_flex_end(self) -> Self
1007 pub fn gpui_base::AlertDialogCancel::justify_flex_start(self) -> Self
1008 pub fn gpui_base::AlertDialogCancel::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1009 pub fn gpui_base::AlertDialogCancel::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1010 pub fn gpui_base::AlertDialogCancel::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1011 pub fn gpui_base::AlertDialogCancel::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1012 pub fn gpui_base::AlertDialogCancel::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1013 pub fn gpui_base::AlertDialogCancel::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1014 pub fn gpui_base::AlertDialogCancel::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1015 pub fn gpui_base::AlertDialogCancel::text_end(self, &gpui::app::App) -> Self
1016 pub fn gpui_base::AlertDialogCancel::text_start(self, &gpui::app::App) -> Self
1017 pub fn gpui_base::AlertDialogClose::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1018 pub fn gpui_base::AlertDialogClose::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1019 pub fn gpui_base::AlertDialogClose::flex_row_dir(self, &gpui::app::App) -> Self
1020 pub fn gpui_base::AlertDialogClose::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1021 pub fn gpui_base::AlertDialogClose::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1022 pub fn gpui_base::AlertDialogClose::justify_flex_end(self) -> Self
1023 pub fn gpui_base::AlertDialogClose::justify_flex_start(self) -> Self
1024 pub fn gpui_base::AlertDialogClose::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1025 pub fn gpui_base::AlertDialogClose::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1026 pub fn gpui_base::AlertDialogClose::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1027 pub fn gpui_base::AlertDialogClose::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1028 pub fn gpui_base::AlertDialogClose::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1029 pub fn gpui_base::AlertDialogClose::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1030 pub fn gpui_base::AlertDialogClose::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1031 pub fn gpui_base::AlertDialogClose::text_end(self, &gpui::app::App) -> Self
1032 pub fn gpui_base::AlertDialogClose::text_start(self, &gpui::app::App) -> Self
1033 pub fn gpui_base::AlertDialogDescription::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1034 pub fn gpui_base::AlertDialogDescription::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1035 pub fn gpui_base::AlertDialogDescription::flex_row_dir(self, &gpui::app::App) -> Self
1036 pub fn gpui_base::AlertDialogDescription::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1037 pub fn gpui_base::AlertDialogDescription::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1038 pub fn gpui_base::AlertDialogDescription::justify_flex_end(self) -> Self
1039 pub fn gpui_base::AlertDialogDescription::justify_flex_start(self) -> Self
1040 pub fn gpui_base::AlertDialogDescription::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1041 pub fn gpui_base::AlertDialogDescription::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1042 pub fn gpui_base::AlertDialogDescription::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1043 pub fn gpui_base::AlertDialogDescription::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1044 pub fn gpui_base::AlertDialogDescription::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1045 pub fn gpui_base::AlertDialogDescription::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1046 pub fn gpui_base::AlertDialogDescription::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1047 pub fn gpui_base::AlertDialogDescription::text_end(self, &gpui::app::App) -> Self
1048 pub fn gpui_base::AlertDialogDescription::text_start(self, &gpui::app::App) -> Self
1049 pub fn gpui_base::AlertDialogPopup::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1050 pub fn gpui_base::AlertDialogPopup::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1051 pub fn gpui_base::AlertDialogPopup::flex_row_dir(self, &gpui::app::App) -> Self
1052 pub fn gpui_base::AlertDialogPopup::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1053 pub fn gpui_base::AlertDialogPopup::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1054 pub fn gpui_base::AlertDialogPopup::justify_flex_end(self) -> Self
1055 pub fn gpui_base::AlertDialogPopup::justify_flex_start(self) -> Self
1056 pub fn gpui_base::AlertDialogPopup::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1057 pub fn gpui_base::AlertDialogPopup::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1058 pub fn gpui_base::AlertDialogPopup::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1059 pub fn gpui_base::AlertDialogPopup::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1060 pub fn gpui_base::AlertDialogPopup::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1061 pub fn gpui_base::AlertDialogPopup::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1062 pub fn gpui_base::AlertDialogPopup::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1063 pub fn gpui_base::AlertDialogPopup::text_end(self, &gpui::app::App) -> Self
1064 pub fn gpui_base::AlertDialogPopup::text_start(self, &gpui::app::App) -> Self
1065 pub fn gpui_base::AlertDialogTitle::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1066 pub fn gpui_base::AlertDialogTitle::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1067 pub fn gpui_base::AlertDialogTitle::flex_row_dir(self, &gpui::app::App) -> Self
1068 pub fn gpui_base::AlertDialogTitle::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1069 pub fn gpui_base::AlertDialogTitle::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1070 pub fn gpui_base::AlertDialogTitle::justify_flex_end(self) -> Self
1071 pub fn gpui_base::AlertDialogTitle::justify_flex_start(self) -> Self
1072 pub fn gpui_base::AlertDialogTitle::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1073 pub fn gpui_base::AlertDialogTitle::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1074 pub fn gpui_base::AlertDialogTitle::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1075 pub fn gpui_base::AlertDialogTitle::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1076 pub fn gpui_base::AlertDialogTitle::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1077 pub fn gpui_base::AlertDialogTitle::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1078 pub fn gpui_base::AlertDialogTitle::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1079 pub fn gpui_base::AlertDialogTitle::text_end(self, &gpui::app::App) -> Self
1080 pub fn gpui_base::AlertDialogTitle::text_start(self, &gpui::app::App) -> Self
1081 pub fn gpui_base::Avatar::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1082 pub fn gpui_base::Avatar::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1083 pub fn gpui_base::Avatar::flex_row_dir(self, &gpui::app::App) -> Self
1084 pub fn gpui_base::Avatar::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1085 pub fn gpui_base::Avatar::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1086 pub fn gpui_base::Avatar::justify_flex_end(self) -> Self
1087 pub fn gpui_base::Avatar::justify_flex_start(self) -> Self
1088 pub fn gpui_base::Avatar::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1089 pub fn gpui_base::Avatar::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1090 pub fn gpui_base::Avatar::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1091 pub fn gpui_base::Avatar::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1092 pub fn gpui_base::Avatar::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1093 pub fn gpui_base::Avatar::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1094 pub fn gpui_base::Avatar::text_end(self, &gpui::app::App) -> Self
1095 pub fn gpui_base::Avatar::text_start(self, &gpui::app::App) -> Self
1096 pub fn gpui_base::AvatarFallback::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1097 pub fn gpui_base::AvatarFallback::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1098 pub fn gpui_base::AvatarFallback::flex_row_dir(self, &gpui::app::App) -> Self
1099 pub fn gpui_base::AvatarFallback::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1100 pub fn gpui_base::AvatarFallback::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1101 pub fn gpui_base::AvatarFallback::justify_flex_end(self) -> Self
1102 pub fn gpui_base::AvatarFallback::justify_flex_start(self) -> Self
1103 pub fn gpui_base::AvatarFallback::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1104 pub fn gpui_base::AvatarFallback::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1105 pub fn gpui_base::AvatarFallback::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1106 pub fn gpui_base::AvatarFallback::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1107 pub fn gpui_base::AvatarFallback::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1108 pub fn gpui_base::AvatarFallback::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1109 pub fn gpui_base::AvatarFallback::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1110 pub fn gpui_base::AvatarFallback::text_end(self, &gpui::app::App) -> Self
1111 pub fn gpui_base::AvatarFallback::text_start(self, &gpui::app::App) -> Self
1112 pub fn gpui_base::AvatarImage::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1113 pub fn gpui_base::AvatarImage::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1114 pub fn gpui_base::AvatarImage::flex_row_dir(self, &gpui::app::App) -> Self
1115 pub fn gpui_base::AvatarImage::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1116 pub fn gpui_base::AvatarImage::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1117 pub fn gpui_base::AvatarImage::justify_flex_end(self) -> Self
1118 pub fn gpui_base::AvatarImage::justify_flex_start(self) -> Self
1119 pub fn gpui_base::AvatarImage::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1120 pub fn gpui_base::AvatarImage::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1121 pub fn gpui_base::AvatarImage::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1122 pub fn gpui_base::AvatarImage::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1123 pub fn gpui_base::AvatarImage::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1124 pub fn gpui_base::AvatarImage::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1125 pub fn gpui_base::AvatarImage::text_end(self, &gpui::app::App) -> Self
1126 pub fn gpui_base::AvatarImage::text_start(self, &gpui::app::App) -> Self
1127 pub fn gpui_base::Button::active(self, impl core::ops::function::FnOnce(gpui::style::StyleRefinement) -> gpui::style::StyleRefinement) -> Self
1128 pub fn gpui_base::Button::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1129 pub fn gpui_base::Button::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1130 pub fn gpui_base::Button::flex_row_dir(self, &gpui::app::App) -> Self
1131 pub fn gpui_base::Button::group_active(self, impl core::convert::Into<gpui_shared_string::SharedString>, impl core::ops::function::FnOnce(gpui::style::StyleRefinement) -> gpui::style::StyleRefinement) -> Self
1132 pub fn gpui_base::Button::group_hover(self, impl core::convert::Into<gpui_shared_string::SharedString>, impl core::ops::function::FnOnce(gpui::style::StyleRefinement) -> gpui::style::StyleRefinement) -> Self
1133 pub fn gpui_base::Button::hover(self, impl core::ops::function::FnOnce(gpui::style::StyleRefinement) -> gpui::style::StyleRefinement) -> Self
1134 pub fn gpui_base::Button::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1135 pub fn gpui_base::Button::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1136 pub fn gpui_base::Button::is_disabled(&self) -> bool
1137 pub fn gpui_base::Button::justify_flex_end(self) -> Self
1138 pub fn gpui_base::Button::justify_flex_start(self) -> Self
1139 pub fn gpui_base::Button::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1140 pub fn gpui_base::Button::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1141 pub fn gpui_base::Button::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1142 pub fn gpui_base::Button::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1143 pub fn gpui_base::Button::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1144 pub fn gpui_base::Button::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1145 pub fn gpui_base::Button::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1146 pub fn gpui_base::Button::text_end(self, &gpui::app::App) -> Self
1147 pub fn gpui_base::Button::text_start(self, &gpui::app::App) -> Self
1148 pub fn gpui_base::Calendar::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1149 pub fn gpui_base::Calendar::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1150 pub fn gpui_base::Calendar::flex_row_dir(self, &gpui::app::App) -> Self
1151 pub fn gpui_base::Calendar::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1152 pub fn gpui_base::Calendar::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1153 pub fn gpui_base::Calendar::justify_flex_end(self) -> Self
1154 pub fn gpui_base::Calendar::justify_flex_start(self) -> Self
1155 pub fn gpui_base::Calendar::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1156 pub fn gpui_base::Calendar::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1157 pub fn gpui_base::Calendar::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1158 pub fn gpui_base::Calendar::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1159 pub fn gpui_base::Calendar::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1160 pub fn gpui_base::Calendar::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1161 pub fn gpui_base::Calendar::text_end(self, &gpui::app::App) -> Self
1162 pub fn gpui_base::Calendar::text_start(self, &gpui::app::App) -> Self
1163 pub fn gpui_base::CalendarItem::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1164 pub fn gpui_base::CalendarItem::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1165 pub fn gpui_base::CalendarItem::flex_row_dir(self, &gpui::app::App) -> Self
1166 pub fn gpui_base::CalendarItem::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1167 pub fn gpui_base::CalendarItem::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1168 pub fn gpui_base::CalendarItem::justify_flex_end(self) -> Self
1169 pub fn gpui_base::CalendarItem::justify_flex_start(self) -> Self
1170 pub fn gpui_base::CalendarItem::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1171 pub fn gpui_base::CalendarItem::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1172 pub fn gpui_base::CalendarItem::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1173 pub fn gpui_base::CalendarItem::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1174 pub fn gpui_base::CalendarItem::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1175 pub fn gpui_base::CalendarItem::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1176 pub fn gpui_base::CalendarItem::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1177 pub fn gpui_base::CalendarItem::text_end(self, &gpui::app::App) -> Self
1178 pub fn gpui_base::CalendarItem::text_start(self, &gpui::app::App) -> Self
1179 pub fn gpui_base::CalendarState::handle_key(&mut self, &str, bool, jiff::civil::weekday::Weekday, &mut gpui::app::context::Context<'_, Self>) -> bool
1180 pub fn gpui_base::Checkbox::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1181 pub fn gpui_base::Checkbox::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1182 pub fn gpui_base::Checkbox::flex_row_dir(self, &gpui::app::App) -> Self
1183 pub fn gpui_base::Checkbox::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1184 pub fn gpui_base::Checkbox::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1185 pub fn gpui_base::Checkbox::justify_flex_end(self) -> Self
1186 pub fn gpui_base::Checkbox::justify_flex_start(self) -> Self
1187 pub fn gpui_base::Checkbox::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1188 pub fn gpui_base::Checkbox::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1189 pub fn gpui_base::Checkbox::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1190 pub fn gpui_base::Checkbox::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1191 pub fn gpui_base::Checkbox::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1192 pub fn gpui_base::Checkbox::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1193 pub fn gpui_base::Checkbox::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1194 pub fn gpui_base::Checkbox::text_end(self, &gpui::app::App) -> Self
1195 pub fn gpui_base::Checkbox::text_start(self, &gpui::app::App) -> Self
1196 pub fn gpui_base::CheckboxIndicator::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1197 pub fn gpui_base::CheckboxIndicator::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1198 pub fn gpui_base::CheckboxIndicator::flex_row_dir(self, &gpui::app::App) -> Self
1199 pub fn gpui_base::CheckboxIndicator::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1200 pub fn gpui_base::CheckboxIndicator::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1201 pub fn gpui_base::CheckboxIndicator::justify_flex_end(self) -> Self
1202 pub fn gpui_base::CheckboxIndicator::justify_flex_start(self) -> Self
1203 pub fn gpui_base::CheckboxIndicator::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1204 pub fn gpui_base::CheckboxIndicator::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1205 pub fn gpui_base::CheckboxIndicator::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1206 pub fn gpui_base::CheckboxIndicator::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1207 pub fn gpui_base::CheckboxIndicator::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1208 pub fn gpui_base::CheckboxIndicator::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1209 pub fn gpui_base::CheckboxIndicator::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1210 pub fn gpui_base::CheckboxIndicator::text_end(self, &gpui::app::App) -> Self
1211 pub fn gpui_base::CheckboxIndicator::text_start(self, &gpui::app::App) -> Self
1212 pub fn gpui_base::Collapsible::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1213 pub fn gpui_base::Collapsible::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1214 pub fn gpui_base::Collapsible::flex_row_dir(self, &gpui::app::App) -> Self
1215 pub fn gpui_base::Collapsible::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1216 pub fn gpui_base::Collapsible::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1217 pub fn gpui_base::Collapsible::justify_flex_end(self) -> Self
1218 pub fn gpui_base::Collapsible::justify_flex_start(self) -> Self
1219 pub fn gpui_base::Collapsible::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1220 pub fn gpui_base::Collapsible::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1221 pub fn gpui_base::Collapsible::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1222 pub fn gpui_base::Collapsible::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1223 pub fn gpui_base::Collapsible::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1224 pub fn gpui_base::Collapsible::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1225 pub fn gpui_base::Collapsible::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1226 pub fn gpui_base::Collapsible::text_end(self, &gpui::app::App) -> Self
1227 pub fn gpui_base::Collapsible::text_start(self, &gpui::app::App) -> Self
1228 pub fn gpui_base::ColorPicker::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1229 pub fn gpui_base::ColorPicker::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1230 pub fn gpui_base::ColorPicker::flex_row_dir(self, &gpui::app::App) -> Self
1231 pub fn gpui_base::ColorPicker::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1232 pub fn gpui_base::ColorPicker::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1233 pub fn gpui_base::ColorPicker::justify_flex_end(self) -> Self
1234 pub fn gpui_base::ColorPicker::justify_flex_start(self) -> Self
1235 pub fn gpui_base::ColorPicker::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1236 pub fn gpui_base::ColorPicker::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1237 pub fn gpui_base::ColorPicker::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1238 pub fn gpui_base::ColorPicker::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1239 pub fn gpui_base::ColorPicker::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1240 pub fn gpui_base::ColorPicker::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1241 pub fn gpui_base::ColorPicker::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1242 pub fn gpui_base::ColorPicker::text_end(self, &gpui::app::App) -> Self
1243 pub fn gpui_base::ColorPicker::text_start(self, &gpui::app::App) -> Self
1244 pub fn gpui_base::ColorSwatch::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1245 pub fn gpui_base::ColorSwatch::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1246 pub fn gpui_base::ColorSwatch::flex_row_dir(self, &gpui::app::App) -> Self
1247 pub fn gpui_base::ColorSwatch::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1248 pub fn gpui_base::ColorSwatch::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1249 pub fn gpui_base::ColorSwatch::justify_flex_end(self) -> Self
1250 pub fn gpui_base::ColorSwatch::justify_flex_start(self) -> Self
1251 pub fn gpui_base::ColorSwatch::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1252 pub fn gpui_base::ColorSwatch::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1253 pub fn gpui_base::ColorSwatch::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1254 pub fn gpui_base::ColorSwatch::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1255 pub fn gpui_base::ColorSwatch::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1256 pub fn gpui_base::ColorSwatch::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1257 pub fn gpui_base::ColorSwatch::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1258 pub fn gpui_base::ColorSwatch::text_end(self, &gpui::app::App) -> Self
1259 pub fn gpui_base::ColorSwatch::text_start(self, &gpui::app::App) -> Self
1260 pub fn gpui_base::Combobox::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1261 pub fn gpui_base::Combobox::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1262 pub fn gpui_base::Combobox::flex_row_dir(self, &gpui::app::App) -> Self
1263 pub fn gpui_base::Combobox::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1264 pub fn gpui_base::Combobox::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1265 pub fn gpui_base::Combobox::justify_flex_end(self) -> Self
1266 pub fn gpui_base::Combobox::justify_flex_start(self) -> Self
1267 pub fn gpui_base::Combobox::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1268 pub fn gpui_base::Combobox::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1269 pub fn gpui_base::Combobox::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1270 pub fn gpui_base::Combobox::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1271 pub fn gpui_base::Combobox::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1272 pub fn gpui_base::Combobox::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1273 pub fn gpui_base::Combobox::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1274 pub fn gpui_base::Combobox::text_end(self, &gpui::app::App) -> Self
1275 pub fn gpui_base::Combobox::text_start(self, &gpui::app::App) -> Self
1278 pub fn gpui_base::DatePicker::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1279 pub fn gpui_base::DatePicker::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1280 pub fn gpui_base::DatePicker::flex_row_dir(self, &gpui::app::App) -> Self
1281 pub fn gpui_base::DatePicker::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1282 pub fn gpui_base::DatePicker::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1283 pub fn gpui_base::DatePicker::justify_flex_end(self) -> Self
1284 pub fn gpui_base::DatePicker::justify_flex_start(self) -> Self
1285 pub fn gpui_base::DatePicker::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1286 pub fn gpui_base::DatePicker::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1287 pub fn gpui_base::DatePicker::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1288 pub fn gpui_base::DatePicker::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1289 pub fn gpui_base::DatePicker::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1290 pub fn gpui_base::DatePicker::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1291 pub fn gpui_base::DatePicker::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1292 pub fn gpui_base::DatePicker::text_end(self, &gpui::app::App) -> Self
1293 pub fn gpui_base::DatePicker::text_start(self, &gpui::app::App) -> Self
1294 pub fn gpui_base::Dialog::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1295 pub fn gpui_base::Dialog::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1296 pub fn gpui_base::Dialog::flex_row_dir(self, &gpui::app::App) -> Self
1297 pub fn gpui_base::Dialog::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1298 pub fn gpui_base::Dialog::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1299 pub fn gpui_base::Dialog::justify_flex_end(self) -> Self
1300 pub fn gpui_base::Dialog::justify_flex_start(self) -> Self
1301 pub fn gpui_base::Dialog::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1302 pub fn gpui_base::Dialog::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1303 pub fn gpui_base::Dialog::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1304 pub fn gpui_base::Dialog::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1305 pub fn gpui_base::Dialog::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1306 pub fn gpui_base::Dialog::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1307 pub fn gpui_base::Dialog::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1308 pub fn gpui_base::Dialog::text_end(self, &gpui::app::App) -> Self
1309 pub fn gpui_base::Dialog::text_start(self, &gpui::app::App) -> Self
1310 pub fn gpui_base::DialogBackdrop::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1311 pub fn gpui_base::DialogBackdrop::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1312 pub fn gpui_base::DialogBackdrop::flex_row_dir(self, &gpui::app::App) -> Self
1313 pub fn gpui_base::DialogBackdrop::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1314 pub fn gpui_base::DialogBackdrop::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1315 pub fn gpui_base::DialogBackdrop::justify_flex_end(self) -> Self
1316 pub fn gpui_base::DialogBackdrop::justify_flex_start(self) -> Self
1317 pub fn gpui_base::DialogBackdrop::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1318 pub fn gpui_base::DialogBackdrop::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1319 pub fn gpui_base::DialogBackdrop::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1320 pub fn gpui_base::DialogBackdrop::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1321 pub fn gpui_base::DialogBackdrop::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1322 pub fn gpui_base::DialogBackdrop::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1323 pub fn gpui_base::DialogBackdrop::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1324 pub fn gpui_base::DialogBackdrop::text_end(self, &gpui::app::App) -> Self
1325 pub fn gpui_base::DialogBackdrop::text_start(self, &gpui::app::App) -> Self
1326 pub fn gpui_base::DialogClose::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1327 pub fn gpui_base::DialogClose::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1328 pub fn gpui_base::DialogClose::flex_row_dir(self, &gpui::app::App) -> Self
1329 pub fn gpui_base::DialogClose::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1330 pub fn gpui_base::DialogClose::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1331 pub fn gpui_base::DialogClose::justify_flex_end(self) -> Self
1332 pub fn gpui_base::DialogClose::justify_flex_start(self) -> Self
1333 pub fn gpui_base::DialogClose::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1334 pub fn gpui_base::DialogClose::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1335 pub fn gpui_base::DialogClose::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1336 pub fn gpui_base::DialogClose::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1337 pub fn gpui_base::DialogClose::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1338 pub fn gpui_base::DialogClose::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1339 pub fn gpui_base::DialogClose::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1340 pub fn gpui_base::DialogClose::text_end(self, &gpui::app::App) -> Self
1341 pub fn gpui_base::DialogClose::text_start(self, &gpui::app::App) -> Self
1342 pub fn gpui_base::DialogDescription::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1343 pub fn gpui_base::DialogDescription::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1344 pub fn gpui_base::DialogDescription::flex_row_dir(self, &gpui::app::App) -> Self
1345 pub fn gpui_base::DialogDescription::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1346 pub fn gpui_base::DialogDescription::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1347 pub fn gpui_base::DialogDescription::justify_flex_end(self) -> Self
1348 pub fn gpui_base::DialogDescription::justify_flex_start(self) -> Self
1349 pub fn gpui_base::DialogDescription::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1350 pub fn gpui_base::DialogDescription::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1351 pub fn gpui_base::DialogDescription::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1352 pub fn gpui_base::DialogDescription::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1353 pub fn gpui_base::DialogDescription::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1354 pub fn gpui_base::DialogDescription::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1355 pub fn gpui_base::DialogDescription::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1356 pub fn gpui_base::DialogDescription::text_end(self, &gpui::app::App) -> Self
1357 pub fn gpui_base::DialogDescription::text_start(self, &gpui::app::App) -> Self
1358 pub fn gpui_base::DialogPopup::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1359 pub fn gpui_base::DialogPopup::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1360 pub fn gpui_base::DialogPopup::flex_row_dir(self, &gpui::app::App) -> Self
1361 pub fn gpui_base::DialogPopup::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1362 pub fn gpui_base::DialogPopup::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1363 pub fn gpui_base::DialogPopup::justify_flex_end(self) -> Self
1364 pub fn gpui_base::DialogPopup::justify_flex_start(self) -> Self
1365 pub fn gpui_base::DialogPopup::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1366 pub fn gpui_base::DialogPopup::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1367 pub fn gpui_base::DialogPopup::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1368 pub fn gpui_base::DialogPopup::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1369 pub fn gpui_base::DialogPopup::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1370 pub fn gpui_base::DialogPopup::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1371 pub fn gpui_base::DialogPopup::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1372 pub fn gpui_base::DialogPopup::text_end(self, &gpui::app::App) -> Self
1373 pub fn gpui_base::DialogPopup::text_start(self, &gpui::app::App) -> Self
1374 pub fn gpui_base::DialogTitle::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1375 pub fn gpui_base::DialogTitle::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1376 pub fn gpui_base::DialogTitle::flex_row_dir(self, &gpui::app::App) -> Self
1377 pub fn gpui_base::DialogTitle::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1378 pub fn gpui_base::DialogTitle::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1379 pub fn gpui_base::DialogTitle::justify_flex_end(self) -> Self
1380 pub fn gpui_base::DialogTitle::justify_flex_start(self) -> Self
1381 pub fn gpui_base::DialogTitle::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1382 pub fn gpui_base::DialogTitle::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1383 pub fn gpui_base::DialogTitle::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1384 pub fn gpui_base::DialogTitle::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1385 pub fn gpui_base::DialogTitle::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1386 pub fn gpui_base::DialogTitle::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1387 pub fn gpui_base::DialogTitle::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1388 pub fn gpui_base::DialogTitle::text_end(self, &gpui::app::App) -> Self
1389 pub fn gpui_base::DialogTitle::text_start(self, &gpui::app::App) -> Self
1416 pub fn gpui_base::ElementExt::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1417 pub fn gpui_base::GridItem::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1418 pub fn gpui_base::GridItem::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1419 pub fn gpui_base::GridItem::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1420 pub fn gpui_base::GridItem::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1421 pub fn gpui_base::GridItem::flex_row_dir(self, &gpui::app::App) -> Self
1422 pub fn gpui_base::GridItem::flex_row_dir(self, &gpui::app::App) -> Self
1423 pub fn gpui_base::GridItem::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1424 pub fn gpui_base::GridItem::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1425 pub fn gpui_base::GridItem::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1426 pub fn gpui_base::GridItem::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1427 pub fn gpui_base::GridItem::justify_flex_end(self) -> Self
1428 pub fn gpui_base::GridItem::justify_flex_end(self) -> Self
1429 pub fn gpui_base::GridItem::justify_flex_start(self) -> Self
1430 pub fn gpui_base::GridItem::justify_flex_start(self) -> Self
1431 pub fn gpui_base::GridItem::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1432 pub fn gpui_base::GridItem::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1433 pub fn gpui_base::GridItem::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1434 pub fn gpui_base::GridItem::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1435 pub fn gpui_base::GridItem::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1436 pub fn gpui_base::GridItem::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1437 pub fn gpui_base::GridItem::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1438 pub fn gpui_base::GridItem::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1439 pub fn gpui_base::GridItem::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1440 pub fn gpui_base::GridItem::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1441 pub fn gpui_base::GridItem::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1442 pub fn gpui_base::GridItem::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1443 pub fn gpui_base::GridItem::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1444 pub fn gpui_base::GridItem::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1445 pub fn gpui_base::GridItem::text_end(self, &gpui::app::App) -> Self
1446 pub fn gpui_base::GridItem::text_end(self, &gpui::app::App) -> Self
1447 pub fn gpui_base::GridItem::text_start(self, &gpui::app::App) -> Self
1448 pub fn gpui_base::GridItem::text_start(self, &gpui::app::App) -> Self
1449 pub fn gpui_base::GridLayout::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1450 pub fn gpui_base::GridLayout::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1451 pub fn gpui_base::GridLayout::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1452 pub fn gpui_base::GridLayout::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1453 pub fn gpui_base::GridLayout::flex_row_dir(self, &gpui::app::App) -> Self
1454 pub fn gpui_base::GridLayout::flex_row_dir(self, &gpui::app::App) -> Self
1455 pub fn gpui_base::GridLayout::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1456 pub fn gpui_base::GridLayout::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1457 pub fn gpui_base::GridLayout::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1458 pub fn gpui_base::GridLayout::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1459 pub fn gpui_base::GridLayout::justify_flex_end(self) -> Self
1460 pub fn gpui_base::GridLayout::justify_flex_end(self) -> Self
1461 pub fn gpui_base::GridLayout::justify_flex_start(self) -> Self
1462 pub fn gpui_base::GridLayout::justify_flex_start(self) -> Self
1463 pub fn gpui_base::GridLayout::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1464 pub fn gpui_base::GridLayout::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1465 pub fn gpui_base::GridLayout::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1466 pub fn gpui_base::GridLayout::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1467 pub fn gpui_base::GridLayout::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1468 pub fn gpui_base::GridLayout::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1469 pub fn gpui_base::GridLayout::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1470 pub fn gpui_base::GridLayout::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1471 pub fn gpui_base::GridLayout::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1472 pub fn gpui_base::GridLayout::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1473 pub fn gpui_base::GridLayout::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1474 pub fn gpui_base::GridLayout::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1475 pub fn gpui_base::GridLayout::text_end(self, &gpui::app::App) -> Self
1476 pub fn gpui_base::GridLayout::text_end(self, &gpui::app::App) -> Self
1477 pub fn gpui_base::GridLayout::text_start(self, &gpui::app::App) -> Self
1478 pub fn gpui_base::GridLayout::text_start(self, &gpui::app::App) -> Self
1479 pub fn gpui_base::HoverCard::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1480 pub fn gpui_base::HoverCard::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1481 pub fn gpui_base::HoverCard::flex_row_dir(self, &gpui::app::App) -> Self
1482 pub fn gpui_base::HoverCard::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1483 pub fn gpui_base::HoverCard::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1484 pub fn gpui_base::HoverCard::justify_flex_end(self) -> Self
1485 pub fn gpui_base::HoverCard::justify_flex_start(self) -> Self
1486 pub fn gpui_base::HoverCard::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1487 pub fn gpui_base::HoverCard::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1488 pub fn gpui_base::HoverCard::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1489 pub fn gpui_base::HoverCard::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1490 pub fn gpui_base::HoverCard::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1491 pub fn gpui_base::HoverCard::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1492 pub fn gpui_base::HoverCard::text_end(self, &gpui::app::App) -> Self
1493 pub fn gpui_base::HoverCard::text_start(self, &gpui::app::App) -> Self
1494 pub fn gpui_base::InputBase::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1495 pub fn gpui_base::InputBase::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1496 pub fn gpui_base::InputBase::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1497 pub fn gpui_base::InputBase::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1498 pub fn gpui_base::InputBase::flex_row_dir(self, &gpui::app::App) -> Self
1499 pub fn gpui_base::InputBase::flex_row_dir(self, &gpui::app::App) -> Self
1500 pub fn gpui_base::InputBase::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1501 pub fn gpui_base::InputBase::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1502 pub fn gpui_base::InputBase::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1503 pub fn gpui_base::InputBase::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1504 pub fn gpui_base::InputBase::justify_flex_end(self) -> Self
1505 pub fn gpui_base::InputBase::justify_flex_end(self) -> Self
1506 pub fn gpui_base::InputBase::justify_flex_start(self) -> Self
1507 pub fn gpui_base::InputBase::justify_flex_start(self) -> Self
1508 pub fn gpui_base::InputBase::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1509 pub fn gpui_base::InputBase::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1510 pub fn gpui_base::InputBase::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1511 pub fn gpui_base::InputBase::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1512 pub fn gpui_base::InputBase::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1513 pub fn gpui_base::InputBase::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1514 pub fn gpui_base::InputBase::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1515 pub fn gpui_base::InputBase::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1516 pub fn gpui_base::InputBase::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1517 pub fn gpui_base::InputBase::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1518 pub fn gpui_base::InputBase::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1519 pub fn gpui_base::InputBase::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1520 pub fn gpui_base::InputBase::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1521 pub fn gpui_base::InputBase::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1522 pub fn gpui_base::InputBase::text_end(self, &gpui::app::App) -> Self
1523 pub fn gpui_base::InputBase::text_end(self, &gpui::app::App) -> Self
1524 pub fn gpui_base::InputBase::text_start(self, &gpui::app::App) -> Self
1525 pub fn gpui_base::InputBase::text_start(self, &gpui::app::App) -> Self
1526 pub fn gpui_base::LayoutDirection::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
1529 pub fn gpui_base::LayoutDirection::clone(&self) -> gpui_base::LayoutDirection
1530 pub fn gpui_base::LayoutDirection::clone_into(&self, &mut T)
1531 pub fn gpui_base::LayoutDirection::default() -> gpui_base::LayoutDirection
1532 pub fn gpui_base::LayoutDirection::eq(&self, &gpui_base::LayoutDirection) -> bool
1533 pub fn gpui_base::LayoutDirection::equivalent(&self, &K) -> bool
1534 pub fn gpui_base::LayoutDirection::equivalent(&self, &K) -> bool
1535 pub fn gpui_base::LayoutDirection::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
1539 pub fn gpui_base::LayoutDirection::hash<__H: core::hash::Hasher>(&self, &mut __H)
1544 pub fn gpui_base::LayoutDirection::to_owned(&self) -> T
1545 pub fn gpui_base::LayoutDirection::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
1548 pub fn gpui_base::LayoutDirection::vzip(self) -> V
1549 pub fn gpui_base::Link::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1550 pub fn gpui_base::Link::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1551 pub fn gpui_base::Link::flex_row_dir(self, &gpui::app::App) -> Self
1552 pub fn gpui_base::Link::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1553 pub fn gpui_base::Link::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1554 pub fn gpui_base::Link::justify_flex_end(self) -> Self
1555 pub fn gpui_base::Link::justify_flex_start(self) -> Self
1556 pub fn gpui_base::Link::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1557 pub fn gpui_base::Link::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1558 pub fn gpui_base::Link::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1559 pub fn gpui_base::Link::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1560 pub fn gpui_base::Link::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1561 pub fn gpui_base::Link::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1562 pub fn gpui_base::Link::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1563 pub fn gpui_base::Link::text_end(self, &gpui::app::App) -> Self
1564 pub fn gpui_base::Link::text_start(self, &gpui::app::App) -> Self
1582 pub fn gpui_base::NavPage::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1583 pub fn gpui_base::NavPage::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1584 pub fn gpui_base::NavPage::flex_row_dir(self, &gpui::app::App) -> Self
1585 pub fn gpui_base::NavPage::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1586 pub fn gpui_base::NavPage::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1587 pub fn gpui_base::NavPage::justify_flex_end(self) -> Self
1588 pub fn gpui_base::NavPage::justify_flex_start(self) -> Self
1589 pub fn gpui_base::NavPage::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1590 pub fn gpui_base::NavPage::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1591 pub fn gpui_base::NavPage::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1592 pub fn gpui_base::NavPage::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1593 pub fn gpui_base::NavPage::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1594 pub fn gpui_base::NavPage::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1595 pub fn gpui_base::NavPage::text_end(self, &gpui::app::App) -> Self
1596 pub fn gpui_base::NavPage::text_start(self, &gpui::app::App) -> Self
1597 pub fn gpui_base::NavStack::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1598 pub fn gpui_base::NavStack::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1599 pub fn gpui_base::NavStack::flex_row_dir(self, &gpui::app::App) -> Self
1600 pub fn gpui_base::NavStack::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1601 pub fn gpui_base::NavStack::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1602 pub fn gpui_base::NavStack::justify_flex_end(self) -> Self
1603 pub fn gpui_base::NavStack::justify_flex_start(self) -> Self
1604 pub fn gpui_base::NavStack::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1605 pub fn gpui_base::NavStack::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1606 pub fn gpui_base::NavStack::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1607 pub fn gpui_base::NavStack::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1608 pub fn gpui_base::NavStack::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1609 pub fn gpui_base::NavStack::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1610 pub fn gpui_base::NavStack::text_end(self, &gpui::app::App) -> Self
1611 pub fn gpui_base::NavStack::text_start(self, &gpui::app::App) -> Self
1612 pub fn gpui_base::NumberInput::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1613 pub fn gpui_base::NumberInput::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1614 pub fn gpui_base::NumberInput::flex_row_dir(self, &gpui::app::App) -> Self
1615 pub fn gpui_base::NumberInput::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1616 pub fn gpui_base::NumberInput::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1617 pub fn gpui_base::NumberInput::justify_flex_end(self) -> Self
1618 pub fn gpui_base::NumberInput::justify_flex_start(self) -> Self
1619 pub fn gpui_base::NumberInput::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1620 pub fn gpui_base::NumberInput::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1621 pub fn gpui_base::NumberInput::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1622 pub fn gpui_base::NumberInput::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1623 pub fn gpui_base::NumberInput::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1624 pub fn gpui_base::NumberInput::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1625 pub fn gpui_base::NumberInput::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1626 pub fn gpui_base::NumberInput::stepper(self, bool) -> Self
1627 pub fn gpui_base::NumberInput::text_end(self, &gpui::app::App) -> Self
1628 pub fn gpui_base::NumberInput::text_start(self, &gpui::app::App) -> Self
1629 pub fn gpui_base::NumberInputText::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1630 pub fn gpui_base::NumberInputText::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1631 pub fn gpui_base::NumberInputText::flex_row_dir(self, &gpui::app::App) -> Self
1632 pub fn gpui_base::NumberInputText::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1633 pub fn gpui_base::NumberInputText::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1634 pub fn gpui_base::NumberInputText::justify_flex_end(self) -> Self
1635 pub fn gpui_base::NumberInputText::justify_flex_start(self) -> Self
1636 pub fn gpui_base::NumberInputText::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1637 pub fn gpui_base::NumberInputText::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1638 pub fn gpui_base::NumberInputText::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1639 pub fn gpui_base::NumberInputText::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1640 pub fn gpui_base::NumberInputText::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1641 pub fn gpui_base::NumberInputText::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1642 pub fn gpui_base::NumberInputText::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1643 pub fn gpui_base::NumberInputText::text_end(self, &gpui::app::App) -> Self
1644 pub fn gpui_base::NumberInputText::text_start(self, &gpui::app::App) -> Self
1645 pub fn gpui_base::OtpInput::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1646 pub fn gpui_base::OtpInput::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1647 pub fn gpui_base::OtpInput::flex_row_dir(self, &gpui::app::App) -> Self
1648 pub fn gpui_base::OtpInput::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1649 pub fn gpui_base::OtpInput::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1650 pub fn gpui_base::OtpInput::justify_flex_end(self) -> Self
1651 pub fn gpui_base::OtpInput::justify_flex_start(self) -> Self
1652 pub fn gpui_base::OtpInput::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1653 pub fn gpui_base::OtpInput::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1654 pub fn gpui_base::OtpInput::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1655 pub fn gpui_base::OtpInput::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1656 pub fn gpui_base::OtpInput::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1657 pub fn gpui_base::OtpInput::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1658 pub fn gpui_base::OtpInput::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1659 pub fn gpui_base::OtpInput::text_end(self, &gpui::app::App) -> Self
1660 pub fn gpui_base::OtpInput::text_start(self, &gpui::app::App) -> Self
1661 pub fn gpui_base::Pagination::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1662 pub fn gpui_base::Pagination::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1663 pub fn gpui_base::Pagination::flex_row_dir(self, &gpui::app::App) -> Self
1664 pub fn gpui_base::Pagination::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1665 pub fn gpui_base::Pagination::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1666 pub fn gpui_base::Pagination::justify_flex_end(self) -> Self
1667 pub fn gpui_base::Pagination::justify_flex_start(self) -> Self
1668 pub fn gpui_base::Pagination::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1669 pub fn gpui_base::Pagination::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1670 pub fn gpui_base::Pagination::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1671 pub fn gpui_base::Pagination::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1672 pub fn gpui_base::Pagination::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1673 pub fn gpui_base::Pagination::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1674 pub fn gpui_base::Pagination::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1675 pub fn gpui_base::Pagination::text_end(self, &gpui::app::App) -> Self
1676 pub fn gpui_base::Pagination::text_start(self, &gpui::app::App) -> Self
1677 pub fn gpui_base::Popover::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1678 pub fn gpui_base::Popover::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1679 pub fn gpui_base::Popover::boundary(self, gpui::geometry::Bounds<gpui::geometry::Pixels>) -> Self
1680 pub fn gpui_base::Popover::flex_row_dir(self, &gpui::app::App) -> Self
1681 pub fn gpui_base::Popover::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1682 pub fn gpui_base::Popover::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1683 pub fn gpui_base::Popover::justify_flex_end(self) -> Self
1684 pub fn gpui_base::Popover::justify_flex_start(self) -> Self
1685 pub fn gpui_base::Popover::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1686 pub fn gpui_base::Popover::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1687 pub fn gpui_base::Popover::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1688 pub fn gpui_base::Popover::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1689 pub fn gpui_base::Popover::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1690 pub fn gpui_base::Popover::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1691 pub fn gpui_base::Popover::text_end(self, &gpui::app::App) -> Self
1692 pub fn gpui_base::Popover::text_start(self, &gpui::app::App) -> Self
1693 pub fn gpui_base::Popup::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1694 pub fn gpui_base::Popup::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1695 pub fn gpui_base::Popup::boundary(self, gpui::geometry::Bounds<gpui::geometry::Pixels>) -> Self
1696 pub fn gpui_base::Popup::flex_row_dir(self, &gpui::app::App) -> Self
1697 pub fn gpui_base::Popup::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1698 pub fn gpui_base::Popup::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1699 pub fn gpui_base::Popup::justify_flex_end(self) -> Self
1700 pub fn gpui_base::Popup::justify_flex_start(self) -> Self
1701 pub fn gpui_base::Popup::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1702 pub fn gpui_base::Popup::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1703 pub fn gpui_base::Popup::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1704 pub fn gpui_base::Popup::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1705 pub fn gpui_base::Popup::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1706 pub fn gpui_base::Popup::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1707 pub fn gpui_base::Popup::text_end(self, &gpui::app::App) -> Self
1708 pub fn gpui_base::Popup::text_start(self, &gpui::app::App) -> Self
1709 pub fn gpui_base::Positioner::boundary(self, gpui::geometry::Bounds<gpui::geometry::Pixels>) -> Self
1710 pub fn gpui_base::Positioner::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1711 pub fn gpui_base::Progress::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1712 pub fn gpui_base::Progress::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1713 pub fn gpui_base::Progress::flex_row_dir(self, &gpui::app::App) -> Self
1714 pub fn gpui_base::Progress::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1715 pub fn gpui_base::Progress::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1716 pub fn gpui_base::Progress::justify_flex_end(self) -> Self
1717 pub fn gpui_base::Progress::justify_flex_start(self) -> Self
1718 pub fn gpui_base::Progress::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1719 pub fn gpui_base::Progress::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1720 pub fn gpui_base::Progress::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1721 pub fn gpui_base::Progress::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1722 pub fn gpui_base::Progress::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1723 pub fn gpui_base::Progress::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1724 pub fn gpui_base::Progress::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1725 pub fn gpui_base::Progress::text_end(self, &gpui::app::App) -> Self
1726 pub fn gpui_base::Progress::text_start(self, &gpui::app::App) -> Self
1727 pub fn gpui_base::ProgressIndicator::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1728 pub fn gpui_base::ProgressIndicator::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1729 pub fn gpui_base::ProgressIndicator::flex_row_dir(self, &gpui::app::App) -> Self
1730 pub fn gpui_base::ProgressIndicator::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1731 pub fn gpui_base::ProgressIndicator::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1732 pub fn gpui_base::ProgressIndicator::justify_flex_end(self) -> Self
1733 pub fn gpui_base::ProgressIndicator::justify_flex_start(self) -> Self
1734 pub fn gpui_base::ProgressIndicator::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1735 pub fn gpui_base::ProgressIndicator::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1736 pub fn gpui_base::ProgressIndicator::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1737 pub fn gpui_base::ProgressIndicator::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1738 pub fn gpui_base::ProgressIndicator::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1739 pub fn gpui_base::ProgressIndicator::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1740 pub fn gpui_base::ProgressIndicator::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1741 pub fn gpui_base::ProgressIndicator::text_end(self, &gpui::app::App) -> Self
1742 pub fn gpui_base::ProgressIndicator::text_start(self, &gpui::app::App) -> Self
1743 pub fn gpui_base::ProgressTrack::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1744 pub fn gpui_base::ProgressTrack::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1745 pub fn gpui_base::ProgressTrack::flex_row_dir(self, &gpui::app::App) -> Self
1746 pub fn gpui_base::ProgressTrack::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1747 pub fn gpui_base::ProgressTrack::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1748 pub fn gpui_base::ProgressTrack::justify_flex_end(self) -> Self
1749 pub fn gpui_base::ProgressTrack::justify_flex_start(self) -> Self
1750 pub fn gpui_base::ProgressTrack::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1751 pub fn gpui_base::ProgressTrack::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1752 pub fn gpui_base::ProgressTrack::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1753 pub fn gpui_base::ProgressTrack::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1754 pub fn gpui_base::ProgressTrack::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1755 pub fn gpui_base::ProgressTrack::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1756 pub fn gpui_base::ProgressTrack::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1757 pub fn gpui_base::ProgressTrack::text_end(self, &gpui::app::App) -> Self
1758 pub fn gpui_base::ProgressTrack::text_start(self, &gpui::app::App) -> Self
1759 pub fn gpui_base::Radio::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1760 pub fn gpui_base::Radio::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1761 pub fn gpui_base::Radio::flex_row_dir(self, &gpui::app::App) -> Self
1762 pub fn gpui_base::Radio::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1763 pub fn gpui_base::Radio::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1764 pub fn gpui_base::Radio::justify_flex_end(self) -> Self
1765 pub fn gpui_base::Radio::justify_flex_start(self) -> Self
1766 pub fn gpui_base::Radio::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1767 pub fn gpui_base::Radio::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1768 pub fn gpui_base::Radio::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1769 pub fn gpui_base::Radio::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1770 pub fn gpui_base::Radio::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1771 pub fn gpui_base::Radio::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1772 pub fn gpui_base::Radio::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1773 pub fn gpui_base::Radio::text_end(self, &gpui::app::App) -> Self
1774 pub fn gpui_base::Radio::text_start(self, &gpui::app::App) -> Self
1775 pub fn gpui_base::RadioGroup::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1776 pub fn gpui_base::RadioGroup::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1777 pub fn gpui_base::RadioGroup::flex_row_dir(self, &gpui::app::App) -> Self
1778 pub fn gpui_base::RadioGroup::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1779 pub fn gpui_base::RadioGroup::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1780 pub fn gpui_base::RadioGroup::justify_flex_end(self) -> Self
1781 pub fn gpui_base::RadioGroup::justify_flex_start(self) -> Self
1782 pub fn gpui_base::RadioGroup::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1783 pub fn gpui_base::RadioGroup::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1784 pub fn gpui_base::RadioGroup::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1785 pub fn gpui_base::RadioGroup::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1786 pub fn gpui_base::RadioGroup::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1787 pub fn gpui_base::RadioGroup::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1788 pub fn gpui_base::RadioGroup::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1789 pub fn gpui_base::RadioGroup::text_end(self, &gpui::app::App) -> Self
1790 pub fn gpui_base::RadioGroup::text_start(self, &gpui::app::App) -> Self
1791 pub fn gpui_base::ReduceMotionPreference::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
1794 pub fn gpui_base::ReduceMotionPreference::clone(&self) -> gpui_base::ReduceMotionPreference
1795 pub fn gpui_base::ReduceMotionPreference::clone_into(&self, &mut T)
1796 pub fn gpui_base::ReduceMotionPreference::default() -> gpui_base::ReduceMotionPreference
1797 pub fn gpui_base::ReduceMotionPreference::eq(&self, &gpui_base::ReduceMotionPreference) -> bool
1798 pub fn gpui_base::ReduceMotionPreference::equivalent(&self, &K) -> bool
1799 pub fn gpui_base::ReduceMotionPreference::equivalent(&self, &K) -> bool
1800 pub fn gpui_base::ReduceMotionPreference::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
1803 pub fn gpui_base::ReduceMotionPreference::to_owned(&self) -> T
1804 pub fn gpui_base::ReduceMotionPreference::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
1807 pub fn gpui_base::ReduceMotionPreference::vzip(self) -> V
1808 pub fn gpui_base::ResizablePanel::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1809 pub fn gpui_base::ResizablePanel::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1810 pub fn gpui_base::ResizablePanel::flex_row_dir(self, &gpui::app::App) -> Self
1811 pub fn gpui_base::ResizablePanel::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1812 pub fn gpui_base::ResizablePanel::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1813 pub fn gpui_base::ResizablePanel::justify_flex_end(self) -> Self
1814 pub fn gpui_base::ResizablePanel::justify_flex_start(self) -> Self
1815 pub fn gpui_base::ResizablePanel::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1816 pub fn gpui_base::ResizablePanel::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1817 pub fn gpui_base::ResizablePanel::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1818 pub fn gpui_base::ResizablePanel::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1819 pub fn gpui_base::ResizablePanel::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1820 pub fn gpui_base::ResizablePanel::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1821 pub fn gpui_base::ResizablePanel::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1822 pub fn gpui_base::ResizablePanel::text_end(self, &gpui::app::App) -> Self
1823 pub fn gpui_base::ResizablePanel::text_start(self, &gpui::app::App) -> Self
1824 pub fn gpui_base::ResizableState::is_resizing(&self) -> bool
1825 pub fn gpui_base::ResizeHandle<T, E>::a11y_disabled(self, bool) -> <E as gpui_base::a11y_disabled::A11yDisabledExt>::Output
1827 pub fn gpui_base::Root::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1828 pub fn gpui_base::Root::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1829 pub fn gpui_base::Root::flex_row_dir(self, &gpui::app::App) -> Self
1830 pub fn gpui_base::Root::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1831 pub fn gpui_base::Root::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1832 pub fn gpui_base::Root::justify_flex_end(self) -> Self
1833 pub fn gpui_base::Root::justify_flex_start(self) -> Self
1834 pub fn gpui_base::Root::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1835 pub fn gpui_base::Root::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1836 pub fn gpui_base::Root::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1837 pub fn gpui_base::Root::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1838 pub fn gpui_base::Root::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1839 pub fn gpui_base::Root::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1840 pub fn gpui_base::Root::text_end(self, &gpui::app::App) -> Self
1841 pub fn gpui_base::Root::text_start(self, &gpui::app::App) -> Self
1842 pub fn gpui_base::RootPlugin::has_open_layers(&self, &gpui::app::App) -> bool
1843 pub fn gpui_base::Scrollbar::placement(self, gpui_base::ScrollbarPlacement) -> Self
1844 pub fn gpui_base::ScrollbarPlacement::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
1847 pub fn gpui_base::ScrollbarPlacement::clone(&self) -> gpui_base::ScrollbarPlacement
1848 pub fn gpui_base::ScrollbarPlacement::clone_into(&self, &mut T)
1849 pub fn gpui_base::ScrollbarPlacement::default() -> gpui_base::ScrollbarPlacement
1850 pub fn gpui_base::ScrollbarPlacement::eq(&self, &gpui_base::ScrollbarPlacement) -> bool
1851 pub fn gpui_base::ScrollbarPlacement::equivalent(&self, &K) -> bool
1852 pub fn gpui_base::ScrollbarPlacement::equivalent(&self, &K) -> bool
1853 pub fn gpui_base::ScrollbarPlacement::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
1858 pub fn gpui_base::ScrollbarPlacement::to_owned(&self) -> T
1859 pub fn gpui_base::ScrollbarPlacement::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
1862 pub fn gpui_base::ScrollbarPlacement::vzip(self) -> V
1863 pub fn gpui_base::Select::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1864 pub fn gpui_base::Select::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1865 pub fn gpui_base::Select::flex_row_dir(self, &gpui::app::App) -> Self
1866 pub fn gpui_base::Select::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1867 pub fn gpui_base::Select::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1868 pub fn gpui_base::Select::justify_flex_end(self) -> Self
1869 pub fn gpui_base::Select::justify_flex_start(self) -> Self
1870 pub fn gpui_base::Select::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1871 pub fn gpui_base::Select::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1872 pub fn gpui_base::Select::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1873 pub fn gpui_base::Select::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1874 pub fn gpui_base::Select::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1875 pub fn gpui_base::Select::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1876 pub fn gpui_base::Select::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1877 pub fn gpui_base::Select::text_end(self, &gpui::app::App) -> Self
1878 pub fn gpui_base::Select::text_start(self, &gpui::app::App) -> Self
1879 pub fn gpui_base::SelectableText::highlights(self, impl core::iter::traits::collect::IntoIterator<Item = (core::ops::range::Range<usize>, gpui::style::HighlightStyle)>) -> Self
1880 pub fn gpui_base::SelectableText::on_reveal(self, impl core::ops::function::Fn(gpui::geometry::Bounds<gpui::geometry::Pixels>, &mut gpui::window::Window, &mut gpui::app::App) + 'static) -> Self
1881 pub fn gpui_base::SelectableText::reveal_range(self, core::ops::range::Range<usize>) -> Self
1882 pub fn gpui_base::Sheet::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1883 pub fn gpui_base::Sheet::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1884 pub fn gpui_base::Sheet::flex_row_dir(self, &gpui::app::App) -> Self
1885 pub fn gpui_base::Sheet::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1886 pub fn gpui_base::Sheet::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1887 pub fn gpui_base::Sheet::justify_flex_end(self) -> Self
1888 pub fn gpui_base::Sheet::justify_flex_start(self) -> Self
1889 pub fn gpui_base::Sheet::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1890 pub fn gpui_base::Sheet::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1891 pub fn gpui_base::Sheet::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1892 pub fn gpui_base::Sheet::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1893 pub fn gpui_base::Sheet::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1894 pub fn gpui_base::Sheet::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1895 pub fn gpui_base::Sheet::text_end(self, &gpui::app::App) -> Self
1896 pub fn gpui_base::Sheet::text_start(self, &gpui::app::App) -> Self
1897 pub fn gpui_base::StateStyle::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1898 pub fn gpui_base::StateStyle::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1899 pub fn gpui_base::StateStyle::flex_row_dir(self, &gpui::app::App) -> Self
1900 pub fn gpui_base::StateStyle::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1901 pub fn gpui_base::StateStyle::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1902 pub fn gpui_base::StateStyle::justify_flex_end(self) -> Self
1903 pub fn gpui_base::StateStyle::justify_flex_start(self) -> Self
1904 pub fn gpui_base::StateStyle::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1905 pub fn gpui_base::StateStyle::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1906 pub fn gpui_base::StateStyle::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1907 pub fn gpui_base::StateStyle::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1908 pub fn gpui_base::StateStyle::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1909 pub fn gpui_base::StateStyle::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1910 pub fn gpui_base::StateStyle::text_end(self, &gpui::app::App) -> Self
1911 pub fn gpui_base::StateStyle::text_start(self, &gpui::app::App) -> Self
1912 pub fn gpui_base::Switch::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1913 pub fn gpui_base::Switch::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1914 pub fn gpui_base::Switch::flex_row_dir(self, &gpui::app::App) -> Self
1915 pub fn gpui_base::Switch::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1916 pub fn gpui_base::Switch::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1917 pub fn gpui_base::Switch::justify_flex_end(self) -> Self
1918 pub fn gpui_base::Switch::justify_flex_start(self) -> Self
1919 pub fn gpui_base::Switch::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1920 pub fn gpui_base::Switch::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1921 pub fn gpui_base::Switch::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1922 pub fn gpui_base::Switch::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1923 pub fn gpui_base::Switch::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1924 pub fn gpui_base::Switch::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1925 pub fn gpui_base::Switch::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1926 pub fn gpui_base::Switch::text_end(self, &gpui::app::App) -> Self
1927 pub fn gpui_base::Switch::text_start(self, &gpui::app::App) -> Self
1928 pub fn gpui_base::SwitchThumb::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1929 pub fn gpui_base::SwitchThumb::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1930 pub fn gpui_base::SwitchThumb::flex_row_dir(self, &gpui::app::App) -> Self
1931 pub fn gpui_base::SwitchThumb::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1932 pub fn gpui_base::SwitchThumb::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1933 pub fn gpui_base::SwitchThumb::justify_flex_end(self) -> Self
1934 pub fn gpui_base::SwitchThumb::justify_flex_start(self) -> Self
1935 pub fn gpui_base::SwitchThumb::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1936 pub fn gpui_base::SwitchThumb::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1937 pub fn gpui_base::SwitchThumb::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1938 pub fn gpui_base::SwitchThumb::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1939 pub fn gpui_base::SwitchThumb::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1940 pub fn gpui_base::SwitchThumb::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1941 pub fn gpui_base::SwitchThumb::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1942 pub fn gpui_base::SwitchThumb::text_end(self, &gpui::app::App) -> Self
1943 pub fn gpui_base::SwitchThumb::text_start(self, &gpui::app::App) -> Self
1944 pub fn gpui_base::SwitchTrack::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1945 pub fn gpui_base::SwitchTrack::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1946 pub fn gpui_base::SwitchTrack::flex_row_dir(self, &gpui::app::App) -> Self
1947 pub fn gpui_base::SwitchTrack::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1948 pub fn gpui_base::SwitchTrack::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1949 pub fn gpui_base::SwitchTrack::justify_flex_end(self) -> Self
1950 pub fn gpui_base::SwitchTrack::justify_flex_start(self) -> Self
1951 pub fn gpui_base::SwitchTrack::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1952 pub fn gpui_base::SwitchTrack::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1953 pub fn gpui_base::SwitchTrack::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1954 pub fn gpui_base::SwitchTrack::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1955 pub fn gpui_base::SwitchTrack::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1956 pub fn gpui_base::SwitchTrack::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1957 pub fn gpui_base::SwitchTrack::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1958 pub fn gpui_base::SwitchTrack::text_end(self, &gpui::app::App) -> Self
1959 pub fn gpui_base::SwitchTrack::text_start(self, &gpui::app::App) -> Self
1960 pub fn gpui_base::Tab::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1961 pub fn gpui_base::Tab::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1962 pub fn gpui_base::Tab::flex_row_dir(self, &gpui::app::App) -> Self
1963 pub fn gpui_base::Tab::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1964 pub fn gpui_base::Tab::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1965 pub fn gpui_base::Tab::justify_flex_end(self) -> Self
1966 pub fn gpui_base::Tab::justify_flex_start(self) -> Self
1967 pub fn gpui_base::Tab::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1968 pub fn gpui_base::Tab::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1969 pub fn gpui_base::Tab::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1970 pub fn gpui_base::Tab::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1971 pub fn gpui_base::Tab::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1972 pub fn gpui_base::Tab::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1973 pub fn gpui_base::Tab::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1974 pub fn gpui_base::Tab::text_end(self, &gpui::app::App) -> Self
1975 pub fn gpui_base::Tab::text_start(self, &gpui::app::App) -> Self
1976 pub fn gpui_base::Tab::track_focus(self, &gpui::window::FocusHandle) -> Self
1977 pub fn gpui_base::Table::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1978 pub fn gpui_base::Table::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1979 pub fn gpui_base::Table::flex_row_dir(self, &gpui::app::App) -> Self
1980 pub fn gpui_base::Table::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1981 pub fn gpui_base::Table::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1982 pub fn gpui_base::Table::justify_flex_end(self) -> Self
1983 pub fn gpui_base::Table::justify_flex_start(self) -> Self
1984 pub fn gpui_base::Table::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
1985 pub fn gpui_base::Table::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1986 pub fn gpui_base::Table::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1987 pub fn gpui_base::Table::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1988 pub fn gpui_base::Table::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
1989 pub fn gpui_base::Table::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1990 pub fn gpui_base::Table::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
1991 pub fn gpui_base::Table::text_end(self, &gpui::app::App) -> Self
1992 pub fn gpui_base::Table::text_start(self, &gpui::app::App) -> Self
1993 pub fn gpui_base::TableBody::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1994 pub fn gpui_base::TableBody::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
1995 pub fn gpui_base::TableBody::flex_row_dir(self, &gpui::app::App) -> Self
1996 pub fn gpui_base::TableBody::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1997 pub fn gpui_base::TableBody::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
1998 pub fn gpui_base::TableBody::justify_flex_end(self) -> Self
1999 pub fn gpui_base::TableBody::justify_flex_start(self) -> Self
2000 pub fn gpui_base::TableBody::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2001 pub fn gpui_base::TableBody::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2002 pub fn gpui_base::TableBody::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2003 pub fn gpui_base::TableBody::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2004 pub fn gpui_base::TableBody::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2005 pub fn gpui_base::TableBody::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2006 pub fn gpui_base::TableBody::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2007 pub fn gpui_base::TableBody::text_end(self, &gpui::app::App) -> Self
2008 pub fn gpui_base::TableBody::text_start(self, &gpui::app::App) -> Self
2009 pub fn gpui_base::TableCaption::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2010 pub fn gpui_base::TableCaption::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2011 pub fn gpui_base::TableCaption::flex_row_dir(self, &gpui::app::App) -> Self
2012 pub fn gpui_base::TableCaption::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2013 pub fn gpui_base::TableCaption::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2014 pub fn gpui_base::TableCaption::justify_flex_end(self) -> Self
2015 pub fn gpui_base::TableCaption::justify_flex_start(self) -> Self
2016 pub fn gpui_base::TableCaption::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2017 pub fn gpui_base::TableCaption::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2018 pub fn gpui_base::TableCaption::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2019 pub fn gpui_base::TableCaption::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2020 pub fn gpui_base::TableCaption::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2021 pub fn gpui_base::TableCaption::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2022 pub fn gpui_base::TableCaption::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2023 pub fn gpui_base::TableCaption::text_end(self, &gpui::app::App) -> Self
2024 pub fn gpui_base::TableCaption::text_start(self, &gpui::app::App) -> Self
2025 pub fn gpui_base::TableCell::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2026 pub fn gpui_base::TableCell::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2027 pub fn gpui_base::TableCell::flex_row_dir(self, &gpui::app::App) -> Self
2028 pub fn gpui_base::TableCell::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2029 pub fn gpui_base::TableCell::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2030 pub fn gpui_base::TableCell::justify_flex_end(self) -> Self
2031 pub fn gpui_base::TableCell::justify_flex_start(self) -> Self
2032 pub fn gpui_base::TableCell::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2033 pub fn gpui_base::TableCell::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2034 pub fn gpui_base::TableCell::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2035 pub fn gpui_base::TableCell::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2036 pub fn gpui_base::TableCell::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2037 pub fn gpui_base::TableCell::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2038 pub fn gpui_base::TableCell::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2039 pub fn gpui_base::TableCell::text_end(self, &gpui::app::App) -> Self
2040 pub fn gpui_base::TableCell::text_start(self, &gpui::app::App) -> Self
2041 pub fn gpui_base::TableHead::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2042 pub fn gpui_base::TableHead::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2043 pub fn gpui_base::TableHead::flex_row_dir(self, &gpui::app::App) -> Self
2044 pub fn gpui_base::TableHead::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2045 pub fn gpui_base::TableHead::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2046 pub fn gpui_base::TableHead::justify_flex_end(self) -> Self
2047 pub fn gpui_base::TableHead::justify_flex_start(self) -> Self
2048 pub fn gpui_base::TableHead::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2049 pub fn gpui_base::TableHead::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2050 pub fn gpui_base::TableHead::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2051 pub fn gpui_base::TableHead::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2052 pub fn gpui_base::TableHead::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2053 pub fn gpui_base::TableHead::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2054 pub fn gpui_base::TableHead::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2055 pub fn gpui_base::TableHead::text_end(self, &gpui::app::App) -> Self
2056 pub fn gpui_base::TableHead::text_start(self, &gpui::app::App) -> Self
2057 pub fn gpui_base::TableHeader::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2058 pub fn gpui_base::TableHeader::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2059 pub fn gpui_base::TableHeader::flex_row_dir(self, &gpui::app::App) -> Self
2060 pub fn gpui_base::TableHeader::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2061 pub fn gpui_base::TableHeader::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2062 pub fn gpui_base::TableHeader::justify_flex_end(self) -> Self
2063 pub fn gpui_base::TableHeader::justify_flex_start(self) -> Self
2064 pub fn gpui_base::TableHeader::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2065 pub fn gpui_base::TableHeader::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2066 pub fn gpui_base::TableHeader::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2067 pub fn gpui_base::TableHeader::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2068 pub fn gpui_base::TableHeader::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2069 pub fn gpui_base::TableHeader::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2070 pub fn gpui_base::TableHeader::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2071 pub fn gpui_base::TableHeader::text_end(self, &gpui::app::App) -> Self
2072 pub fn gpui_base::TableHeader::text_start(self, &gpui::app::App) -> Self
2073 pub fn gpui_base::TableRow::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2074 pub fn gpui_base::TableRow::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2075 pub fn gpui_base::TableRow::flex_row_dir(self, &gpui::app::App) -> Self
2076 pub fn gpui_base::TableRow::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2077 pub fn gpui_base::TableRow::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2078 pub fn gpui_base::TableRow::justify_flex_end(self) -> Self
2079 pub fn gpui_base::TableRow::justify_flex_start(self) -> Self
2080 pub fn gpui_base::TableRow::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2081 pub fn gpui_base::TableRow::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2082 pub fn gpui_base::TableRow::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2083 pub fn gpui_base::TableRow::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2084 pub fn gpui_base::TableRow::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2085 pub fn gpui_base::TableRow::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2086 pub fn gpui_base::TableRow::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2087 pub fn gpui_base::TableRow::text_end(self, &gpui::app::App) -> Self
2088 pub fn gpui_base::TableRow::text_start(self, &gpui::app::App) -> Self
2089 pub fn gpui_base::Tabs::axis(self, gpui::geometry::Axis) -> Self
2090 pub fn gpui_base::Tabs::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2091 pub fn gpui_base::Tabs::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2092 pub fn gpui_base::Tabs::flex_row_dir(self, &gpui::app::App) -> Self
2093 pub fn gpui_base::Tabs::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2094 pub fn gpui_base::Tabs::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2095 pub fn gpui_base::Tabs::justify_flex_end(self) -> Self
2096 pub fn gpui_base::Tabs::justify_flex_start(self) -> Self
2097 pub fn gpui_base::Tabs::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2098 pub fn gpui_base::Tabs::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2099 pub fn gpui_base::Tabs::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2100 pub fn gpui_base::Tabs::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2101 pub fn gpui_base::Tabs::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2102 pub fn gpui_base::Tabs::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2103 pub fn gpui_base::Tabs::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2104 pub fn gpui_base::Tabs::text_end(self, &gpui::app::App) -> Self
2105 pub fn gpui_base::Tabs::text_start(self, &gpui::app::App) -> Self
2106 pub fn gpui_base::TimeField::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2107 pub fn gpui_base::TimeField::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2108 pub fn gpui_base::TimeField::flex_row_dir(self, &gpui::app::App) -> Self
2109 pub fn gpui_base::TimeField::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2110 pub fn gpui_base::TimeField::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2111 pub fn gpui_base::TimeField::justify_flex_end(self) -> Self
2112 pub fn gpui_base::TimeField::justify_flex_start(self) -> Self
2113 pub fn gpui_base::TimeField::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2114 pub fn gpui_base::TimeField::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2115 pub fn gpui_base::TimeField::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2116 pub fn gpui_base::TimeField::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2117 pub fn gpui_base::TimeField::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2118 pub fn gpui_base::TimeField::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2119 pub fn gpui_base::TimeField::text_end(self, &gpui::app::App) -> Self
2120 pub fn gpui_base::TimeField::text_start(self, &gpui::app::App) -> Self
2121 pub fn gpui_base::TimeFieldSegment::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2122 pub fn gpui_base::TimeFieldSegment::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2123 pub fn gpui_base::TimeFieldSegment::flex_row_dir(self, &gpui::app::App) -> Self
2124 pub fn gpui_base::TimeFieldSegment::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2125 pub fn gpui_base::TimeFieldSegment::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2126 pub fn gpui_base::TimeFieldSegment::justify_flex_end(self) -> Self
2127 pub fn gpui_base::TimeFieldSegment::justify_flex_start(self) -> Self
2128 pub fn gpui_base::TimeFieldSegment::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2129 pub fn gpui_base::TimeFieldSegment::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2130 pub fn gpui_base::TimeFieldSegment::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2131 pub fn gpui_base::TimeFieldSegment::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2132 pub fn gpui_base::TimeFieldSegment::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2133 pub fn gpui_base::TimeFieldSegment::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2134 pub fn gpui_base::TimeFieldSegment::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2135 pub fn gpui_base::TimeFieldSegment::text_end(self, &gpui::app::App) -> Self
2136 pub fn gpui_base::TimeFieldSegment::text_start(self, &gpui::app::App) -> Self
2137 pub fn gpui_base::Toast::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2138 pub fn gpui_base::Toast::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2139 pub fn gpui_base::Toast::flex_row_dir(self, &gpui::app::App) -> Self
2140 pub fn gpui_base::Toast::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2141 pub fn gpui_base::Toast::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2142 pub fn gpui_base::Toast::justify_flex_end(self) -> Self
2143 pub fn gpui_base::Toast::justify_flex_start(self) -> Self
2144 pub fn gpui_base::Toast::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2145 pub fn gpui_base::Toast::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2146 pub fn gpui_base::Toast::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2147 pub fn gpui_base::Toast::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2148 pub fn gpui_base::Toast::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2149 pub fn gpui_base::Toast::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2150 pub fn gpui_base::Toast::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2151 pub fn gpui_base::Toast::text_end(self, &gpui::app::App) -> Self
2152 pub fn gpui_base::Toast::text_start(self, &gpui::app::App) -> Self
2153 pub fn gpui_base::ToastStack::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2154 pub fn gpui_base::ToastStack::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2155 pub fn gpui_base::ToastStack::flex_row_dir(self, &gpui::app::App) -> Self
2156 pub fn gpui_base::ToastStack::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2157 pub fn gpui_base::ToastStack::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2158 pub fn gpui_base::ToastStack::justify_flex_end(self) -> Self
2159 pub fn gpui_base::ToastStack::justify_flex_start(self) -> Self
2160 pub fn gpui_base::ToastStack::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2161 pub fn gpui_base::ToastStack::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2162 pub fn gpui_base::ToastStack::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2163 pub fn gpui_base::ToastStack::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2164 pub fn gpui_base::ToastStack::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2165 pub fn gpui_base::ToastStack::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2166 pub fn gpui_base::ToastStack::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2167 pub fn gpui_base::ToastStack::text_end(self, &gpui::app::App) -> Self
2168 pub fn gpui_base::ToastStack::text_start(self, &gpui::app::App) -> Self
2169 pub fn gpui_base::Toggle::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2170 pub fn gpui_base::Toggle::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2171 pub fn gpui_base::Toggle::flex_row_dir(self, &gpui::app::App) -> Self
2172 pub fn gpui_base::Toggle::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2173 pub fn gpui_base::Toggle::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2174 pub fn gpui_base::Toggle::justify_flex_end(self) -> Self
2175 pub fn gpui_base::Toggle::justify_flex_start(self) -> Self
2176 pub fn gpui_base::Toggle::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2177 pub fn gpui_base::Toggle::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2178 pub fn gpui_base::Toggle::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2179 pub fn gpui_base::Toggle::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2180 pub fn gpui_base::Toggle::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2181 pub fn gpui_base::Toggle::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2182 pub fn gpui_base::Toggle::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2183 pub fn gpui_base::Toggle::text_end(self, &gpui::app::App) -> Self
2184 pub fn gpui_base::Toggle::text_start(self, &gpui::app::App) -> Self
2185 pub fn gpui_base::ToggleGroup::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2186 pub fn gpui_base::ToggleGroup::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2187 pub fn gpui_base::ToggleGroup::flex_row_dir(self, &gpui::app::App) -> Self
2188 pub fn gpui_base::ToggleGroup::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2189 pub fn gpui_base::ToggleGroup::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2190 pub fn gpui_base::ToggleGroup::justify_flex_end(self) -> Self
2191 pub fn gpui_base::ToggleGroup::justify_flex_start(self) -> Self
2192 pub fn gpui_base::ToggleGroup::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2193 pub fn gpui_base::ToggleGroup::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2194 pub fn gpui_base::ToggleGroup::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2195 pub fn gpui_base::ToggleGroup::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2196 pub fn gpui_base::ToggleGroup::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2197 pub fn gpui_base::ToggleGroup::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2198 pub fn gpui_base::ToggleGroup::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2199 pub fn gpui_base::ToggleGroup::text_end(self, &gpui::app::App) -> Self
2200 pub fn gpui_base::ToggleGroup::text_start(self, &gpui::app::App) -> Self
2201 pub fn gpui_base::Toolbar::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2202 pub fn gpui_base::Toolbar::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2203 pub fn gpui_base::Toolbar::flex_row_dir(self, &gpui::app::App) -> Self
2204 pub fn gpui_base::Toolbar::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2205 pub fn gpui_base::Toolbar::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2206 pub fn gpui_base::Toolbar::justify_flex_end(self) -> Self
2207 pub fn gpui_base::Toolbar::justify_flex_start(self) -> Self
2208 pub fn gpui_base::Toolbar::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2209 pub fn gpui_base::Toolbar::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2210 pub fn gpui_base::Toolbar::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2211 pub fn gpui_base::Toolbar::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2212 pub fn gpui_base::Toolbar::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2213 pub fn gpui_base::Toolbar::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2214 pub fn gpui_base::Toolbar::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2215 pub fn gpui_base::Toolbar::text_end(self, &gpui::app::App) -> Self
2216 pub fn gpui_base::Toolbar::text_start(self, &gpui::app::App) -> Self
2217 pub fn gpui_base::ToolbarGroup::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2218 pub fn gpui_base::ToolbarGroup::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2219 pub fn gpui_base::ToolbarGroup::flex_row_dir(self, &gpui::app::App) -> Self
2220 pub fn gpui_base::ToolbarGroup::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2221 pub fn gpui_base::ToolbarGroup::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2222 pub fn gpui_base::ToolbarGroup::justify_flex_end(self) -> Self
2223 pub fn gpui_base::ToolbarGroup::justify_flex_start(self) -> Self
2224 pub fn gpui_base::ToolbarGroup::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2225 pub fn gpui_base::ToolbarGroup::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2226 pub fn gpui_base::ToolbarGroup::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2227 pub fn gpui_base::ToolbarGroup::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2228 pub fn gpui_base::ToolbarGroup::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2229 pub fn gpui_base::ToolbarGroup::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2230 pub fn gpui_base::ToolbarGroup::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2231 pub fn gpui_base::ToolbarGroup::text_end(self, &gpui::app::App) -> Self
2232 pub fn gpui_base::ToolbarGroup::text_start(self, &gpui::app::App) -> Self
2233 pub fn gpui_base::Tooltip::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2234 pub fn gpui_base::Tooltip::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2235 pub fn gpui_base::Tooltip::flex_row_dir(self, &gpui::app::App) -> Self
2236 pub fn gpui_base::Tooltip::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2237 pub fn gpui_base::Tooltip::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2238 pub fn gpui_base::Tooltip::justify_flex_end(self) -> Self
2239 pub fn gpui_base::Tooltip::justify_flex_start(self) -> Self
2240 pub fn gpui_base::Tooltip::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2241 pub fn gpui_base::Tooltip::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2242 pub fn gpui_base::Tooltip::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2243 pub fn gpui_base::Tooltip::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2244 pub fn gpui_base::Tooltip::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2245 pub fn gpui_base::Tooltip::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2246 pub fn gpui_base::Tooltip::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2247 pub fn gpui_base::Tooltip::text_end(self, &gpui::app::App) -> Self
2248 pub fn gpui_base::Tooltip::text_start(self, &gpui::app::App) -> Self
2249 pub fn gpui_base::TooltipPositioner::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2250 pub fn gpui_base::TooltipPositioner::offset(self, gpui::geometry::Pixels) -> Self
2251 pub fn gpui_base::TooltipRequest::with_offset(self, gpui::geometry::Pixels) -> Self
2252 pub fn gpui_base::Tree::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2253 pub fn gpui_base::Tree::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2254 pub fn gpui_base::Tree::flex_row_dir(self, &gpui::app::App) -> Self
2255 pub fn gpui_base::Tree::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2256 pub fn gpui_base::Tree::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2257 pub fn gpui_base::Tree::justify_flex_end(self) -> Self
2258 pub fn gpui_base::Tree::justify_flex_start(self) -> Self
2259 pub fn gpui_base::Tree::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2260 pub fn gpui_base::Tree::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2261 pub fn gpui_base::Tree::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2262 pub fn gpui_base::Tree::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2263 pub fn gpui_base::Tree::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2264 pub fn gpui_base::Tree::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2265 pub fn gpui_base::Tree::text_end(self, &gpui::app::App) -> Self
2266 pub fn gpui_base::Tree::text_start(self, &gpui::app::App) -> Self
2267 pub fn gpui_base::TreeState::focus_handle(&self, &gpui::app::App) -> gpui::window::FocusHandle
2268 pub fn gpui_base::ValueMapping::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
2271 pub fn gpui_base::ValueMapping::clone(&self) -> gpui_base::ValueMapping
2272 pub fn gpui_base::ValueMapping::clone_into(&self, &mut T)
2274 pub fn gpui_base::ValueMapping::default() -> gpui_base::ValueMapping
2281 pub fn gpui_base::ValueMapping::to_owned(&self) -> T
2282 pub fn gpui_base::ValueMapping::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
2285 pub fn gpui_base::ValueMapping::vzip(self) -> V
2286 pub fn gpui_base::VirtualList::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2287 pub fn gpui_base::VirtualList::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2288 pub fn gpui_base::VirtualList::flex_row_dir(self, &gpui::app::App) -> Self
2289 pub fn gpui_base::VirtualList::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2290 pub fn gpui_base::VirtualList::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2291 pub fn gpui_base::VirtualList::justify_flex_end(self) -> Self
2292 pub fn gpui_base::VirtualList::justify_flex_start(self) -> Self
2293 pub fn gpui_base::VirtualList::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2294 pub fn gpui_base::VirtualList::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2295 pub fn gpui_base::VirtualList::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2296 pub fn gpui_base::VirtualList::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2297 pub fn gpui_base::VirtualList::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2298 pub fn gpui_base::VirtualList::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2299 pub fn gpui_base::VirtualList::text_end(self, &gpui::app::App) -> Self
2300 pub fn gpui_base::VirtualList::text_start(self, &gpui::app::App) -> Self
2301 pub fn gpui_base::dock::DockAreaRenderer::closed_dock_extent(&self, gpui_base::dock::DockPlacement) -> gpui::geometry::Pixels
2303 pub fn gpui_base::input::CorrectSpelling::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
2304 pub fn gpui_base::input::CorrectSpelling::action_json_schema(&mut schemars::generate::SchemaGenerator) -> core::option::Option<schemars::schema::Schema>
2307 pub fn gpui_base::input::CorrectSpelling::boxed_clone(&self) -> alloc::boxed::Box<dyn gpui::action::Action>
2308 pub fn gpui_base::input::CorrectSpelling::build(serde_json::value::Value) -> anyhow::Result<alloc::boxed::Box<dyn gpui::action::Action>>
2309 pub fn gpui_base::input::CorrectSpelling::clone(&self) -> gpui_base::input::CorrectSpelling
2310 pub fn gpui_base::input::CorrectSpelling::clone_into(&self, &mut T)
2311 pub fn gpui_base::input::CorrectSpelling::deprecated_aliases() -> &'static [&'static str]
2312 pub fn gpui_base::input::CorrectSpelling::deprecation_message() -> core::option::Option<&'static str>
2313 pub fn gpui_base::input::CorrectSpelling::deserialize<__D>(__D) -> core::result::Result<Self, <__D as serde_core::de::Deserializer>::Error> where __D: serde_core::de::Deserializer<'de>
2314 pub fn gpui_base::input::CorrectSpelling::documentation() -> core::option::Option<&'static str>
2315 pub fn gpui_base::input::CorrectSpelling::eq(&self, &gpui_base::input::CorrectSpelling) -> bool
2316 pub fn gpui_base::input::CorrectSpelling::equivalent(&self, &K) -> bool
2317 pub fn gpui_base::input::CorrectSpelling::equivalent(&self, &K) -> bool
2320 pub fn gpui_base::input::CorrectSpelling::name(&self) -> &'static str
2321 pub fn gpui_base::input::CorrectSpelling::name_for_type() -> &'static str where Self: core::marker::Sized
2322 pub fn gpui_base::input::CorrectSpelling::partial_eq(&self, &dyn gpui::action::Action) -> bool
2323 pub fn gpui_base::input::CorrectSpelling::to_owned(&self) -> T
2324 pub fn gpui_base::input::CorrectSpelling::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
2327 pub fn gpui_base::input::CorrectSpelling::vzip(self) -> V
2329 pub fn gpui_base::input::DisplayMap::version(&self) -> usize
2330 pub fn gpui_base::input::EditorExtras::decorations_revision(&self) -> u64
2331 pub fn gpui_base::input::EditorExtras::decorations_revision(&self) -> u64
2332 pub fn gpui_base::input::EditorExtras::has_gutter_icons(&self) -> bool
2333 pub fn gpui_base::input::EditorExtras::has_gutter_icons(&self) -> bool
2334 pub fn gpui_base::input::EditorExtras::has_line_decorations(&self) -> bool
2335 pub fn gpui_base::input::EditorExtras::has_line_decorations(&self) -> bool
2336 pub fn gpui_base::input::EditorExtras::line_decorations(&self, core::ops::range::Range<usize>, &gpui::app::App) -> alloc::vec::Vec<gpui_base::input::LineDecoration>
2337 pub fn gpui_base::input::EditorExtras::line_decorations(&self, core::ops::range::Range<usize>, &gpui::app::App) -> alloc::vec::Vec<gpui_base::input::LineDecoration>
2338 pub fn gpui_base::input::EditorExtras::spacer_provider(&self) -> core::option::Option<alloc::rc::Rc<dyn gpui_base::input::SpacerProvider>>
2339 pub fn gpui_base::input::EditorExtras::spacer_provider(&self) -> core::option::Option<alloc::rc::Rc<dyn gpui_base::input::SpacerProvider>>
2340 pub fn gpui_base::input::EditorScrollbarContext::content_height_f64(&self) -> f64
2341 pub fn gpui_base::input::EditorScrollbarContext::placement(&self) -> gpui_base::ScrollbarPlacement
2342 pub fn gpui_base::input::EditorScrollbarContext::scroll_y_f64(&self) -> f64
2343 pub fn gpui_base::input::GutterColumn::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
2346 pub fn gpui_base::input::GutterColumn::clone(&self) -> gpui_base::input::GutterColumn
2347 pub fn gpui_base::input::GutterColumn::clone_into(&self, &mut T)
2348 pub fn gpui_base::input::GutterColumn::eq(&self, &gpui_base::input::GutterColumn) -> bool
2349 pub fn gpui_base::input::GutterColumn::equivalent(&self, &K) -> bool
2350 pub fn gpui_base::input::GutterColumn::equivalent(&self, &K) -> bool
2351 pub fn gpui_base::input::GutterColumn::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
2354 pub fn gpui_base::input::GutterColumn::to_owned(&self) -> T
2355 pub fn gpui_base::input::GutterColumn::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
2358 pub fn gpui_base::input::GutterColumn::vzip(self) -> V
2359 pub fn gpui_base::input::InputBaseState<M>::accepts_text_input(&self, &mut gpui::window::Window, &mut gpui::app::context::Context<'_, Self>) -> bool
2360 pub fn gpui_base::input::InputBaseState<M>::content_height_f64(&self) -> f64
2361 pub fn gpui_base::input::InputBaseState<M>::context_menu_hit(&self) -> core::option::Option<gpui_base::input::InputHit>
2363 pub fn gpui_base::input::InputBaseState<M>::context_menu_offset(&self) -> core::option::Option<usize>
2364 pub fn gpui_base::input::InputBaseState<M>::decorations(&self) -> &[gpui_base::input::TextDecoration]
2365 pub fn gpui_base::input::InputBaseState<M>::gutter_order(self, impl core::iter::traits::collect::IntoIterator<Item = gpui_base::input::GutterColumn>) -> Self
2366 pub fn gpui_base::input::InputBaseState<M>::gutter_side(self, gpui_base::Side) -> Self
2368 pub fn gpui_base::input::InputBaseState<M>::is_composing(&self) -> bool
2369 pub fn gpui_base::input::InputBaseState<M>::row_bounds(&self, usize) -> core::option::Option<gpui::geometry::Bounds<gpui::geometry::Pixels>>
2370 pub fn gpui_base::input::InputBaseState<M>::scroll_by_y_f64(&mut self, f64, &mut gpui::app::context::Context<'_, Self>)
2371 pub fn gpui_base::input::InputBaseState<M>::scroll_y_f64(&self) -> f64
2373 pub fn gpui_base::input::InputBaseState<M>::set_decorations(&mut self, alloc::vec::Vec<gpui_base::input::TextDecoration>, &mut gpui::app::context::Context<'_, Self>)
2374 pub fn gpui_base::input::InputBaseState<M>::set_gutter_order(&mut self, impl core::iter::traits::collect::IntoIterator<Item = gpui_base::input::GutterColumn>, &mut gpui::app::context::Context<'_, Self>)
2375 pub fn gpui_base::input::InputBaseState<M>::set_gutter_side(&mut self, gpui_base::Side, &mut gpui::app::context::Context<'_, Self>)
2376 pub fn gpui_base::input::InputBaseState<M>::set_scroll_y_f64(&mut self, f64, &mut gpui::app::context::Context<'_, Self>)
2380 pub fn gpui_base::input::InputBaseState<M>::text_length_utf16(&mut self, &mut gpui::window::Window, &mut gpui::app::context::Context<'_, Self>) -> core::option::Option<usize>
2382 pub fn gpui_base::input::InputBaseState<gpui_base::input::EditorMode>::fold_all(&mut self, &mut gpui::app::context::Context<'_, Self>)
2383 pub fn gpui_base::input::InputBaseState<gpui_base::input::EditorMode>::fold_at_level(&mut self, usize, &mut gpui::app::context::Context<'_, Self>)
2384 pub fn gpui_base::input::InputBaseState<gpui_base::input::EditorMode>::fold_candidates(&self) -> &[gpui_base::input::FoldRange]
2386 pub fn gpui_base::input::InputBaseState<gpui_base::input::EditorMode>::set_active_line_only_when_focused(&mut self, bool, &mut gpui::window::Window, &mut gpui::app::context::Context<'_, Self>)
2387 pub fn gpui_base::input::InputBaseState<gpui_base::input::EditorMode>::set_folded(&mut self, usize, bool, &mut gpui::app::context::Context<'_, Self>) -> bool
2390 pub fn gpui_base::input::InputBaseState<gpui_base::input::EditorMode>::text_origin_offset(&self) -> core::option::Option<gpui::geometry::Pixels>
2391 pub fn gpui_base::input::InputBaseState<gpui_base::input::EditorMode>::unfold_all(&mut self, &mut gpui::app::context::Context<'_, Self>)
2392 pub fn gpui_base::input::InputBaseState<gpui_base::input::InputMode>::set_tokens(&mut self, gpui_base::input::InputContent, &mut gpui::app::context::Context<'_, Self>) -> core::result::Result<(), gpui_base::input::InlineTokenError>
2393 pub fn gpui_base::input::InputBaseState<gpui_base::input::TextareaMode>::set_tokens(&mut self, gpui_base::input::InputContent, &mut gpui::app::context::Context<'_, Self>) -> core::result::Result<(), gpui_base::input::InlineTokenError>
2394 pub fn gpui_base::input::InputExtras::decorations_revision(&self) -> u64
2395 pub fn gpui_base::input::InputExtras::has_gutter_icons(&self) -> bool
2396 pub fn gpui_base::input::InputExtras::has_line_decorations(&self) -> bool
2397 pub fn gpui_base::input::InputExtras::line_decorations(&self, core::ops::range::Range<usize>, &gpui::app::App) -> alloc::vec::Vec<gpui_base::input::LineDecoration>
2398 pub fn gpui_base::input::InputExtras::spacer_provider(&self) -> core::option::Option<alloc::rc::Rc<dyn gpui_base::input::SpacerProvider>>
2399 pub fn gpui_base::input::InputHit::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
2402 pub fn gpui_base::input::InputHit::clone(&self) -> gpui_base::input::InputHit
2403 pub fn gpui_base::input::InputHit::clone_into(&self, &mut T)
2404 pub fn gpui_base::input::InputHit::eq(&self, &gpui_base::input::InputHit) -> bool
2405 pub fn gpui_base::input::InputHit::equivalent(&self, &K) -> bool
2406 pub fn gpui_base::input::InputHit::equivalent(&self, &K) -> bool
2407 pub fn gpui_base::input::InputHit::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
2410 pub fn gpui_base::input::InputHit::to_owned(&self) -> T
2411 pub fn gpui_base::input::InputHit::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
2414 pub fn gpui_base::input::InputHit::vzip(self) -> V
2415 pub fn gpui_base::input::InputHitArea::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
2418 pub fn gpui_base::input::InputHitArea::clone(&self) -> gpui_base::input::InputHitArea
2419 pub fn gpui_base::input::InputHitArea::clone_into(&self, &mut T)
2420 pub fn gpui_base::input::InputHitArea::eq(&self, &gpui_base::input::InputHitArea) -> bool
2421 pub fn gpui_base::input::InputHitArea::equivalent(&self, &K) -> bool
2422 pub fn gpui_base::input::InputHitArea::equivalent(&self, &K) -> bool
2423 pub fn gpui_base::input::InputHitArea::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
2426 pub fn gpui_base::input::InputHitArea::to_owned(&self) -> T
2427 pub fn gpui_base::input::InputHitArea::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
2430 pub fn gpui_base::input::InputHitArea::vzip(self) -> V
2431 pub fn gpui_base::input::InputPresentation::gutter_side(&self) -> gpui_base::Side
2432 pub fn gpui_base::input::LearnSpelling::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
2433 pub fn gpui_base::input::LearnSpelling::action_json_schema(&mut schemars::generate::SchemaGenerator) -> core::option::Option<schemars::schema::Schema>
2436 pub fn gpui_base::input::LearnSpelling::boxed_clone(&self) -> alloc::boxed::Box<dyn gpui::action::Action>
2437 pub fn gpui_base::input::LearnSpelling::build(serde_json::value::Value) -> anyhow::Result<alloc::boxed::Box<dyn gpui::action::Action>>
2438 pub fn gpui_base::input::LearnSpelling::clone(&self) -> gpui_base::input::LearnSpelling
2439 pub fn gpui_base::input::LearnSpelling::clone_into(&self, &mut T)
2440 pub fn gpui_base::input::LearnSpelling::default() -> gpui_base::input::LearnSpelling
2441 pub fn gpui_base::input::LearnSpelling::deprecated_aliases() -> &'static [&'static str]
2442 pub fn gpui_base::input::LearnSpelling::deprecation_message() -> core::option::Option<&'static str>
2443 pub fn gpui_base::input::LearnSpelling::documentation() -> core::option::Option<&'static str>
2444 pub fn gpui_base::input::LearnSpelling::eq(&self, &gpui_base::input::LearnSpelling) -> bool
2445 pub fn gpui_base::input::LearnSpelling::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
2448 pub fn gpui_base::input::LearnSpelling::name(&self) -> &'static str
2449 pub fn gpui_base::input::LearnSpelling::name_for_type() -> &'static str where Self: core::marker::Sized
2450 pub fn gpui_base::input::LearnSpelling::partial_eq(&self, &dyn gpui::action::Action) -> bool
2451 pub fn gpui_base::input::LearnSpelling::to_owned(&self) -> T
2452 pub fn gpui_base::input::LearnSpelling::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
2455 pub fn gpui_base::input::LearnSpelling::vzip(self) -> V
2456 pub fn gpui_base::input::LineDecoration::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
2460 pub fn gpui_base::input::LineDecoration::clone(&self) -> gpui_base::input::LineDecoration
2461 pub fn gpui_base::input::LineDecoration::clone_into(&self, &mut T)
2462 pub fn gpui_base::input::LineDecoration::eq(&self, &gpui_base::input::LineDecoration) -> bool
2463 pub fn gpui_base::input::LineDecoration::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
2469 pub fn gpui_base::input::LineDecoration::to_owned(&self) -> T
2470 pub fn gpui_base::input::LineDecoration::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
2473 pub fn gpui_base::input::LineDecoration::vzip(self) -> V
2476 pub fn gpui_base::input::LineDecorationCollection::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
2480 pub fn gpui_base::input::LineDecorationCollection::clone(&self) -> gpui_base::input::LineDecorationCollection
2481 pub fn gpui_base::input::LineDecorationCollection::clone_into(&self, &mut T)
2483 pub fn gpui_base::input::LineDecorationCollection::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
2488 pub fn gpui_base::input::LineDecorationCollection::to_owned(&self) -> T
2489 pub fn gpui_base::input::LineDecorationCollection::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
2492 pub fn gpui_base::input::LineDecorationCollection::vzip(self) -> V
2493 pub fn gpui_base::input::LineDecorationProvider::has_gutter_icons(&self) -> bool
2494 pub fn gpui_base::input::LineDecorationProvider::line_decorations(&self, core::ops::range::Range<usize>, &gpui::app::App) -> alloc::vec::Vec<gpui_base::input::LineDecoration>
2495 pub fn gpui_base::input::Misspelling::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
2498 pub fn gpui_base::input::Misspelling::clone(&self) -> gpui_base::input::Misspelling
2499 pub fn gpui_base::input::Misspelling::clone_into(&self, &mut T)
2500 pub fn gpui_base::input::Misspelling::eq(&self, &gpui_base::input::Misspelling) -> bool
2501 pub fn gpui_base::input::Misspelling::equivalent(&self, &K) -> bool
2502 pub fn gpui_base::input::Misspelling::equivalent(&self, &K) -> bool
2503 pub fn gpui_base::input::Misspelling::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
2506 pub fn gpui_base::input::Misspelling::to_owned(&self) -> T
2507 pub fn gpui_base::input::Misspelling::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
2510 pub fn gpui_base::input::Misspelling::vzip(self) -> V
2511 pub fn gpui_base::input::ShowHover::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
2512 pub fn gpui_base::input::ShowHover::action_json_schema(&mut schemars::generate::SchemaGenerator) -> core::option::Option<schemars::schema::Schema>
2515 pub fn gpui_base::input::ShowHover::boxed_clone(&self) -> alloc::boxed::Box<dyn gpui::action::Action>
2516 pub fn gpui_base::input::ShowHover::build(serde_json::value::Value) -> anyhow::Result<alloc::boxed::Box<dyn gpui::action::Action>>
2517 pub fn gpui_base::input::ShowHover::clone(&self) -> gpui_base::input::ShowHover
2518 pub fn gpui_base::input::ShowHover::clone_into(&self, &mut T)
2519 pub fn gpui_base::input::ShowHover::default() -> gpui_base::input::ShowHover
2520 pub fn gpui_base::input::ShowHover::deprecated_aliases() -> &'static [&'static str]
2521 pub fn gpui_base::input::ShowHover::deprecation_message() -> core::option::Option<&'static str>
2522 pub fn gpui_base::input::ShowHover::documentation() -> core::option::Option<&'static str>
2523 pub fn gpui_base::input::ShowHover::eq(&self, &gpui_base::input::ShowHover) -> bool
2524 pub fn gpui_base::input::ShowHover::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
2527 pub fn gpui_base::input::ShowHover::name(&self) -> &'static str
2528 pub fn gpui_base::input::ShowHover::name_for_type() -> &'static str where Self: core::marker::Sized
2529 pub fn gpui_base::input::ShowHover::partial_eq(&self, &dyn gpui::action::Action) -> bool
2530 pub fn gpui_base::input::ShowHover::to_owned(&self) -> T
2531 pub fn gpui_base::input::ShowHover::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
2534 pub fn gpui_base::input::ShowHover::vzip(self) -> V
2535 pub fn gpui_base::input::Spacer::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
2541 pub fn gpui_base::input::Spacer::clone(&self) -> gpui_base::input::Spacer
2542 pub fn gpui_base::input::Spacer::clone_into(&self, &mut T)
2543 pub fn gpui_base::input::Spacer::eq(&self, &gpui_base::input::Spacer) -> bool
2544 pub fn gpui_base::input::Spacer::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
2550 pub fn gpui_base::input::Spacer::to_owned(&self) -> T
2551 pub fn gpui_base::input::Spacer::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
2554 pub fn gpui_base::input::Spacer::vzip(self) -> V
2556 pub fn gpui_base::input::SpacerProvider::spacers(&self, core::ops::range::Range<usize>, &gpui::app::App) -> alloc::vec::Vec<gpui_base::input::Spacer>
2557 pub fn gpui_base::input::SpellChecker::guesses(&self, &str, &gpui::app::App) -> alloc::vec::Vec<gpui_shared_string::SharedString>
2558 pub fn gpui_base::input::SpellChecker::learn(&self, &str, &mut gpui::app::App)
2560 pub fn gpui_base::input::TextareaExtras::borrow(&self) -> &T
2561 pub fn gpui_base::input::TextareaExtras::borrow_mut(&mut self) -> &mut T
2562 pub fn gpui_base::input::TextareaExtras::context_menu_capabilities(&self) -> (bool, bool)
2563 pub fn gpui_base::input::TextareaExtras::context_menu_capabilities(&self) -> (bool, bool)
2564 pub fn gpui_base::input::TextareaExtras::decoration_layers(&self) -> alloc::vec::Vec<&[gpui_base::input::TextDecoration]>
2565 pub fn gpui_base::input::TextareaExtras::decoration_layers(&self) -> alloc::vec::Vec<&[gpui_base::input::TextDecoration]>
2566 pub fn gpui_base::input::TextareaExtras::decorations_revision(&self) -> u64
2567 pub fn gpui_base::input::TextareaExtras::decorations_revision(&self) -> u64
2568 pub fn gpui_base::input::TextareaExtras::default() -> gpui_base::input::TextareaExtras
2569 pub fn gpui_base::input::TextareaExtras::document_color_swatches(&self, &ropey::rope::Rope, &core::ops::range::Range<usize>) -> alloc::vec::Vec<(core::ops::range::Range<usize>, gpui::color::Hsla)>
2570 pub fn gpui_base::input::TextareaExtras::document_color_swatches(&self, &ropey::rope::Rope, &core::ops::range::Range<usize>) -> alloc::vec::Vec<(core::ops::range::Range<usize>, gpui::color::Hsla)>
2571 pub fn gpui_base::input::TextareaExtras::from(T) -> T
2572 pub fn gpui_base::input::TextareaExtras::gutter_decorations(&self, core::ops::range::Range<usize>) -> alloc::vec::Vec<&gpui_base::input::GutterDecoration>
2573 pub fn gpui_base::input::TextareaExtras::gutter_decorations(&self, core::ops::range::Range<usize>) -> alloc::vec::Vec<&gpui_base::input::GutterDecoration>
2574 pub fn gpui_base::input::TextareaExtras::gutter_decorations_width(&self) -> core::option::Option<gpui::geometry::Pixels>
2575 pub fn gpui_base::input::TextareaExtras::gutter_decorations_width(&self) -> core::option::Option<gpui::geometry::Pixels>
2576 pub fn gpui_base::input::TextareaExtras::has_gutter_icons(&self) -> bool
2577 pub fn gpui_base::input::TextareaExtras::has_gutter_icons(&self) -> bool
2578 pub fn gpui_base::input::TextareaExtras::has_line_decorations(&self) -> bool
2579 pub fn gpui_base::input::TextareaExtras::has_line_decorations(&self) -> bool
2580 pub fn gpui_base::input::TextareaExtras::hover_symbol_range(&self) -> core::option::Option<core::ops::range::Range<usize>>
2581 pub fn gpui_base::input::TextareaExtras::hover_symbol_range(&self) -> core::option::Option<core::ops::range::Range<usize>>
2582 pub fn gpui_base::input::TextareaExtras::inline_completion_item(&self) -> core::option::Option<&lsp_types::inline_completion::InlineCompletionItem>
2583 pub fn gpui_base::input::TextareaExtras::inline_completion_item(&self) -> core::option::Option<&lsp_types::inline_completion::InlineCompletionItem>
2584 pub fn gpui_base::input::TextareaExtras::into(self) -> U
2585 pub fn gpui_base::input::TextareaExtras::line_decorations(&self, core::ops::range::Range<usize>, &gpui::app::App) -> alloc::vec::Vec<gpui_base::input::LineDecoration>
2586 pub fn gpui_base::input::TextareaExtras::line_decorations(&self, core::ops::range::Range<usize>, &gpui::app::App) -> alloc::vec::Vec<gpui_base::input::LineDecoration>
2587 pub fn gpui_base::input::TextareaExtras::overview_ruler_decorations(&self) -> alloc::vec::Vec<&gpui_base::input::OverviewRulerDecoration>
2588 pub fn gpui_base::input::TextareaExtras::overview_ruler_decorations(&self) -> alloc::vec::Vec<&gpui_base::input::OverviewRulerDecoration>
2589 pub fn gpui_base::input::TextareaExtras::overview_ruler_revision(&self) -> u64
2590 pub fn gpui_base::input::TextareaExtras::overview_ruler_revision(&self) -> u64
2591 pub fn gpui_base::input::TextareaExtras::range_decorations(&self, &[core::ops::range::Range<usize>]) -> alloc::vec::Vec<&gpui_base::input::RangeDecoration>
2592 pub fn gpui_base::input::TextareaExtras::range_decorations(&self, &[core::ops::range::Range<usize>]) -> alloc::vec::Vec<&gpui_base::input::RangeDecoration>
2593 pub fn gpui_base::input::TextareaExtras::semantic_token_styles(&self, &ropey::rope::Rope, &core::ops::range::Range<usize>, &dyn gpui_base::input::HighlightStyleResolver) -> alloc::vec::Vec<(core::ops::range::Range<usize>, gpui::style::HighlightStyle)>
2594 pub fn gpui_base::input::TextareaExtras::semantic_token_styles(&self, &ropey::rope::Rope, &core::ops::range::Range<usize>, &dyn gpui_base::input::HighlightStyleResolver) -> alloc::vec::Vec<(core::ops::range::Range<usize>, gpui::style::HighlightStyle)>
2595 pub fn gpui_base::input::TextareaExtras::spacer_provider(&self) -> core::option::Option<alloc::rc::Rc<dyn gpui_base::input::SpacerProvider>>
2596 pub fn gpui_base::input::TextareaExtras::spacer_provider(&self) -> core::option::Option<alloc::rc::Rc<dyn gpui_base::input::SpacerProvider>>
2597 pub fn gpui_base::input::TextareaExtras::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
2598 pub fn gpui_base::input::TextareaExtras::try_into(self) -> core::result::Result<U, <U as core::convert::TryFrom<T>>::Error>
2599 pub fn gpui_base::input::TextareaExtras::type_id(&self) -> core::any::TypeId
2600 pub fn gpui_base::input::TextareaExtras::vzip(self) -> V
2601 pub fn gpui_base::logical_anchor(gpui::geometry::Anchor, gpui_base::LayoutDirection) -> gpui::geometry::Anchor
2602 pub fn gpui_base::plot::Plot::accessibility_label(&self) -> core::option::Option<gpui_shared_string::SharedString>
2603 pub fn gpui_base::plot::PlotElement<P>::a11y_role(&self) -> core::option::Option<accesskit::Role>
2604 pub fn gpui_base::plot::PlotElement<P>::write_a11y_info(&self, &mut accesskit::Node)
2606 pub fn gpui_base::slider::Slider::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2607 pub fn gpui_base::slider::Slider::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2608 pub fn gpui_base::slider::Slider::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2609 pub fn gpui_base::slider::Slider::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2610 pub fn gpui_base::slider::Slider::flex_row_dir(self, &gpui::app::App) -> Self
2611 pub fn gpui_base::slider::Slider::flex_row_dir(self, &gpui::app::App) -> Self
2612 pub fn gpui_base::slider::Slider::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2613 pub fn gpui_base::slider::Slider::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2614 pub fn gpui_base::slider::Slider::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2615 pub fn gpui_base::slider::Slider::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2616 pub fn gpui_base::slider::Slider::justify_flex_end(self) -> Self
2617 pub fn gpui_base::slider::Slider::justify_flex_end(self) -> Self
2618 pub fn gpui_base::slider::Slider::justify_flex_start(self) -> Self
2619 pub fn gpui_base::slider::Slider::justify_flex_start(self) -> Self
2620 pub fn gpui_base::slider::Slider::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2621 pub fn gpui_base::slider::Slider::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2622 pub fn gpui_base::slider::Slider::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2623 pub fn gpui_base::slider::Slider::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2624 pub fn gpui_base::slider::Slider::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2625 pub fn gpui_base::slider::Slider::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2626 pub fn gpui_base::slider::Slider::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2627 pub fn gpui_base::slider::Slider::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2628 pub fn gpui_base::slider::Slider::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2629 pub fn gpui_base::slider::Slider::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2630 pub fn gpui_base::slider::Slider::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2631 pub fn gpui_base::slider::Slider::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2632 pub fn gpui_base::slider::Slider::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2633 pub fn gpui_base::slider::Slider::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2634 pub fn gpui_base::slider::Slider::text_end(self, &gpui::app::App) -> Self
2635 pub fn gpui_base::slider::Slider::text_end(self, &gpui::app::App) -> Self
2636 pub fn gpui_base::slider::Slider::text_start(self, &gpui::app::App) -> Self
2637 pub fn gpui_base::slider::Slider::text_start(self, &gpui::app::App) -> Self
2638 pub fn gpui_base::slider::SliderIndicator::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2639 pub fn gpui_base::slider::SliderIndicator::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2640 pub fn gpui_base::slider::SliderIndicator::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2641 pub fn gpui_base::slider::SliderIndicator::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2642 pub fn gpui_base::slider::SliderIndicator::flex_row_dir(self, &gpui::app::App) -> Self
2643 pub fn gpui_base::slider::SliderIndicator::flex_row_dir(self, &gpui::app::App) -> Self
2644 pub fn gpui_base::slider::SliderIndicator::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2645 pub fn gpui_base::slider::SliderIndicator::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2646 pub fn gpui_base::slider::SliderIndicator::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2647 pub fn gpui_base::slider::SliderIndicator::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2648 pub fn gpui_base::slider::SliderIndicator::justify_flex_end(self) -> Self
2649 pub fn gpui_base::slider::SliderIndicator::justify_flex_end(self) -> Self
2650 pub fn gpui_base::slider::SliderIndicator::justify_flex_start(self) -> Self
2651 pub fn gpui_base::slider::SliderIndicator::justify_flex_start(self) -> Self
2652 pub fn gpui_base::slider::SliderIndicator::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2653 pub fn gpui_base::slider::SliderIndicator::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2654 pub fn gpui_base::slider::SliderIndicator::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2655 pub fn gpui_base::slider::SliderIndicator::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2656 pub fn gpui_base::slider::SliderIndicator::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2657 pub fn gpui_base::slider::SliderIndicator::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2658 pub fn gpui_base::slider::SliderIndicator::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2659 pub fn gpui_base::slider::SliderIndicator::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2660 pub fn gpui_base::slider::SliderIndicator::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2661 pub fn gpui_base::slider::SliderIndicator::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2662 pub fn gpui_base::slider::SliderIndicator::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2663 pub fn gpui_base::slider::SliderIndicator::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2664 pub fn gpui_base::slider::SliderIndicator::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2665 pub fn gpui_base::slider::SliderIndicator::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2666 pub fn gpui_base::slider::SliderIndicator::text_end(self, &gpui::app::App) -> Self
2667 pub fn gpui_base::slider::SliderIndicator::text_end(self, &gpui::app::App) -> Self
2668 pub fn gpui_base::slider::SliderIndicator::text_start(self, &gpui::app::App) -> Self
2669 pub fn gpui_base::slider::SliderIndicator::text_start(self, &gpui::app::App) -> Self
2671 pub fn gpui_base::slider::SliderThumb::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2672 pub fn gpui_base::slider::SliderThumb::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2673 pub fn gpui_base::slider::SliderThumb::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2674 pub fn gpui_base::slider::SliderThumb::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2675 pub fn gpui_base::slider::SliderThumb::flex_row_dir(self, &gpui::app::App) -> Self
2676 pub fn gpui_base::slider::SliderThumb::flex_row_dir(self, &gpui::app::App) -> Self
2677 pub fn gpui_base::slider::SliderThumb::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2678 pub fn gpui_base::slider::SliderThumb::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2679 pub fn gpui_base::slider::SliderThumb::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2680 pub fn gpui_base::slider::SliderThumb::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2681 pub fn gpui_base::slider::SliderThumb::justify_flex_end(self) -> Self
2682 pub fn gpui_base::slider::SliderThumb::justify_flex_end(self) -> Self
2683 pub fn gpui_base::slider::SliderThumb::justify_flex_start(self) -> Self
2684 pub fn gpui_base::slider::SliderThumb::justify_flex_start(self) -> Self
2685 pub fn gpui_base::slider::SliderThumb::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2686 pub fn gpui_base::slider::SliderThumb::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2687 pub fn gpui_base::slider::SliderThumb::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2688 pub fn gpui_base::slider::SliderThumb::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2689 pub fn gpui_base::slider::SliderThumb::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2690 pub fn gpui_base::slider::SliderThumb::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2691 pub fn gpui_base::slider::SliderThumb::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2692 pub fn gpui_base::slider::SliderThumb::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2693 pub fn gpui_base::slider::SliderThumb::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2694 pub fn gpui_base::slider::SliderThumb::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2695 pub fn gpui_base::slider::SliderThumb::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2696 pub fn gpui_base::slider::SliderThumb::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2697 pub fn gpui_base::slider::SliderThumb::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2698 pub fn gpui_base::slider::SliderThumb::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2699 pub fn gpui_base::slider::SliderThumb::text_end(self, &gpui::app::App) -> Self
2700 pub fn gpui_base::slider::SliderThumb::text_end(self, &gpui::app::App) -> Self
2701 pub fn gpui_base::slider::SliderThumb::text_start(self, &gpui::app::App) -> Self
2702 pub fn gpui_base::slider::SliderThumb::text_start(self, &gpui::app::App) -> Self
2703 pub fn gpui_base::slider::SliderTrack::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2704 pub fn gpui_base::slider::SliderTrack::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2705 pub fn gpui_base::slider::SliderTrack::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2706 pub fn gpui_base::slider::SliderTrack::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2707 pub fn gpui_base::slider::SliderTrack::flex_row_dir(self, &gpui::app::App) -> Self
2708 pub fn gpui_base::slider::SliderTrack::flex_row_dir(self, &gpui::app::App) -> Self
2709 pub fn gpui_base::slider::SliderTrack::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2710 pub fn gpui_base::slider::SliderTrack::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2711 pub fn gpui_base::slider::SliderTrack::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2712 pub fn gpui_base::slider::SliderTrack::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2713 pub fn gpui_base::slider::SliderTrack::justify_flex_end(self) -> Self
2714 pub fn gpui_base::slider::SliderTrack::justify_flex_end(self) -> Self
2715 pub fn gpui_base::slider::SliderTrack::justify_flex_start(self) -> Self
2716 pub fn gpui_base::slider::SliderTrack::justify_flex_start(self) -> Self
2717 pub fn gpui_base::slider::SliderTrack::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2718 pub fn gpui_base::slider::SliderTrack::keep_text_selection(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
2719 pub fn gpui_base::slider::SliderTrack::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2720 pub fn gpui_base::slider::SliderTrack::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2721 pub fn gpui_base::slider::SliderTrack::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2722 pub fn gpui_base::slider::SliderTrack::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2723 pub fn gpui_base::slider::SliderTrack::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2724 pub fn gpui_base::slider::SliderTrack::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2725 pub fn gpui_base::slider::SliderTrack::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2726 pub fn gpui_base::slider::SliderTrack::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2727 pub fn gpui_base::slider::SliderTrack::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2728 pub fn gpui_base::slider::SliderTrack::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2729 pub fn gpui_base::slider::SliderTrack::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2730 pub fn gpui_base::slider::SliderTrack::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2731 pub fn gpui_base::slider::SliderTrack::text_end(self, &gpui::app::App) -> Self
2732 pub fn gpui_base::slider::SliderTrack::text_end(self, &gpui::app::App) -> Self
2733 pub fn gpui_base::slider::SliderTrack::text_start(self, &gpui::app::App) -> Self
2734 pub fn gpui_base::slider::SliderTrack::text_start(self, &gpui::app::App) -> Self
2735 pub fn gpui_base::text::Link::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
2738 pub fn gpui_base::text::Link::clone(&self) -> gpui_base::text::Link
2739 pub fn gpui_base::text::Link::clone_into(&self, &mut T)
2740 pub fn gpui_base::text::Link::eq(&self, &gpui_base::text::Link) -> bool
2741 pub fn gpui_base::text::Link::equivalent(&self, &K) -> bool
2742 pub fn gpui_base::text::Link::equivalent(&self, &K) -> bool
2743 pub fn gpui_base::text::Link::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
2748 pub fn gpui_base::text::Link::to_owned(&self) -> T
2749 pub fn gpui_base::text::Link::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
2753 pub fn gpui_base::text::Link::vzip(self) -> V
2754 pub fn gpui_base::text::MarkdownExtensions::raw_html(self, bool) -> Self
2755 pub fn gpui_base::text::MarkdownExtensions::raw_html(self, bool) -> Self
2756 pub fn gpui_base::text::TextView::a11y_role(&self) -> core::option::Option<accesskit::Role>
2757 pub fn gpui_base::text::TextView::a11y_role(&self) -> core::option::Option<accesskit::Role>
2758 pub fn gpui_base::text::TextView::a11y_synthetic_children(&mut self, &mut Self::PrepaintState, &mut gpui::window::a11y::A11ySubtreeBuilder<'_>)
2759 pub fn gpui_base::text::TextView::a11y_synthetic_children(&mut self, &mut Self::PrepaintState, &mut gpui::window::a11y::A11ySubtreeBuilder<'_>)
2760 pub fn gpui_base::text::TextView::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2761 pub fn gpui_base::text::TextView::border_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2762 pub fn gpui_base::text::TextView::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2763 pub fn gpui_base::text::TextView::border_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength>, &gpui::app::App) -> Self
2764 pub fn gpui_base::text::TextView::flex_row_dir(self, &gpui::app::App) -> Self
2765 pub fn gpui_base::text::TextView::flex_row_dir(self, &gpui::app::App) -> Self
2766 pub fn gpui_base::text::TextView::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2767 pub fn gpui_base::text::TextView::inset_e(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2768 pub fn gpui_base::text::TextView::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2769 pub fn gpui_base::text::TextView::inset_s(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2772 pub fn gpui_base::text::TextView::justify_flex_end(self) -> Self
2773 pub fn gpui_base::text::TextView::justify_flex_end(self) -> Self
2774 pub fn gpui_base::text::TextView::justify_flex_start(self) -> Self
2775 pub fn gpui_base::text::TextView::justify_flex_start(self) -> Self
2778 pub fn gpui_base::text::TextView::markdown_raw_html(self, bool) -> Self
2779 pub fn gpui_base::text::TextView::markdown_raw_html(self, bool) -> Self
2780 pub fn gpui_base::text::TextView::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2781 pub fn gpui_base::text::TextView::me(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2782 pub fn gpui_base::text::TextView::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2783 pub fn gpui_base::text::TextView::ms(self, impl core::convert::Into<gpui::geometry::Length> + core::clone::Clone, &gpui::app::App) -> Self
2784 pub fn gpui_base::text::TextView::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2785 pub fn gpui_base::text::TextView::pe(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2786 pub fn gpui_base::text::TextView::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2787 pub fn gpui_base::text::TextView::ps(self, impl core::convert::Into<gpui::geometry::DefiniteLength> + core::clone::Clone, &gpui::app::App) -> Self
2788 pub fn gpui_base::text::TextView::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2789 pub fn gpui_base::text::TextView::rounded_e(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2790 pub fn gpui_base::text::TextView::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2791 pub fn gpui_base::text::TextView::rounded_s(self, impl core::convert::Into<gpui::geometry::AbsoluteLength> + core::clone::Clone, &gpui::app::App) -> Self
2792 pub fn gpui_base::text::TextView::text_end(self, &gpui::app::App) -> Self
2793 pub fn gpui_base::text::TextView::text_end(self, &gpui::app::App) -> Self
2794 pub fn gpui_base::text::TextView::text_start(self, &gpui::app::App) -> Self
2795 pub fn gpui_base::text::TextView::text_start(self, &gpui::app::App) -> Self
2796 pub fn gpui_base::text::TextViewStyle::link_hover(&self) -> gpui::color::Hsla
2797 pub fn gpui_base::text::TextViewStyle::link_hover(&self) -> gpui::color::Hsla
2798 pub fn gpui_base::text::TextViewStyle::with_link_hover(self, gpui::color::Hsla) -> Self
2799 pub fn gpui_base::text::TextViewStyle::with_link_hover(self, gpui::color::Hsla) -> Self
2804 pub gpui_base::Matcher::Custom(alloc::boxed::Box<(dyn core::ops::function::Fn(&jiff::civil::date::Date) -> bool + core::marker::Send + core::marker::Sync)>)
2805 pub gpui_base::ReduceMotionPreference::Allow
2806 pub gpui_base::ReduceMotionPreference::Reduce
2807 pub gpui_base::ReduceMotionPreference::System
2808 pub gpui_base::ScrollbarPlacement::BottomLeft
2809 pub gpui_base::ScrollbarPlacement::BottomRight
2810 pub gpui_base::ScrollbarPlacement::TopLeft
2811 pub gpui_base::ScrollbarPlacement::TopRight
2812 pub gpui_base::TimeFieldEvent::Change(jiff::civil::time::Time)
2813 pub gpui_base::ValueMapping::Custom
2814 pub gpui_base::ValueMapping::Custom::from_normalized: alloc::rc::Rc<dyn core::ops::function::Fn(f32) -> f32>
2815 pub gpui_base::ValueMapping::Custom::to_normalized: alloc::rc::Rc<dyn core::ops::function::Fn(f32) -> f32>
2816 pub gpui_base::ValueMapping::Linear
2817 pub gpui_base::ValueMapping::Logarithmic
2818 pub gpui_base::input::CorrectSpelling::replacement: gpui_shared_string::SharedString
2819 pub gpui_base::input::GutterColumn::Decorations
2821 pub gpui_base::input::GutterColumn::Icons
2823 pub gpui_base::input::InlineTokenError::SplitsSelection
2829 pub gpui_base::input::Misspelling::guesses: alloc::vec::Vec<gpui_shared_string::SharedString>
2830 pub gpui_base::input::Misspelling::range: core::ops::range::Range<usize>
2831 pub gpui_base::input::Misspelling::word: gpui_shared_string::SharedString
2832 pub gpui_base::text::Link::title: core::option::Option<gpui_shared_string::SharedString>
2833 pub gpui_base::text::Link::url: gpui_shared_string::SharedString
2841 pub struct gpui_base::input::TextareaExtras
2854 pub type gpui_base::LayoutDirection::Error = <U as core::convert::TryFrom<T>>::Error
2855 pub type gpui_base::LayoutDirection::Error = never
2856 pub type gpui_base::LayoutDirection::Init = T
2857 pub type gpui_base::LayoutDirection::Owned = T
2860 pub type gpui_base::ReduceMotionPreference::Error = <U as core::convert::TryFrom<T>>::Error
2861 pub type gpui_base::ReduceMotionPreference::Error = never
2862 pub type gpui_base::ReduceMotionPreference::Init = T
2863 pub type gpui_base::ReduceMotionPreference::Owned = T
2865 pub type gpui_base::ResizeHandle<T, E>::Output = gpui_base::a11y_disabled::A11yDisabled<E>
2866 pub type gpui_base::ScrollbarPlacement::Error = <U as core::convert::TryFrom<T>>::Error
2867 pub type gpui_base::ScrollbarPlacement::Error = never
2868 pub type gpui_base::ScrollbarPlacement::Init = T
2869 pub type gpui_base::ScrollbarPlacement::Owned = T
2870 pub type gpui_base::ValueMapping::Error = <U as core::convert::TryFrom<T>>::Error
2871 pub type gpui_base::ValueMapping::Error = never
2872 pub type gpui_base::ValueMapping::Init = T
2873 pub type gpui_base::ValueMapping::Owned = T
2874 pub type gpui_base::input::CorrectSpelling::Error = <U as core::convert::TryFrom<T>>::Error
2875 pub type gpui_base::input::CorrectSpelling::Error = never
2876 pub type gpui_base::input::CorrectSpelling::Init = T
2877 pub type gpui_base::input::CorrectSpelling::Owned = T
2878 pub type gpui_base::input::GutterColumn::Error = <U as core::convert::TryFrom<T>>::Error
2879 pub type gpui_base::input::GutterColumn::Error = never
2880 pub type gpui_base::input::GutterColumn::Init = T
2881 pub type gpui_base::input::GutterColumn::Owned = T
2882 pub type gpui_base::input::InputHit::Error = <U as core::convert::TryFrom<T>>::Error
2883 pub type gpui_base::input::InputHit::Error = never
2884 pub type gpui_base::input::InputHit::Init = T
2885 pub type gpui_base::input::InputHit::Owned = T
2886 pub type gpui_base::input::InputHitArea::Error = <U as core::convert::TryFrom<T>>::Error
2887 pub type gpui_base::input::InputHitArea::Error = never
2888 pub type gpui_base::input::InputHitArea::Init = T
2889 pub type gpui_base::input::InputHitArea::Owned = T
2892 pub type gpui_base::input::LearnSpelling::Error = <U as core::convert::TryFrom<T>>::Error
2893 pub type gpui_base::input::LearnSpelling::Error = never
2894 pub type gpui_base::input::LearnSpelling::Init = T
2895 pub type gpui_base::input::LearnSpelling::Owned = T
2896 pub type gpui_base::input::LineDecoration::Error = <U as core::convert::TryFrom<T>>::Error
2897 pub type gpui_base::input::LineDecoration::Error = never
2898 pub type gpui_base::input::LineDecoration::Init = T
2899 pub type gpui_base::input::LineDecoration::Owned = T
2900 pub type gpui_base::input::LineDecorationCollection::Error = <U as core::convert::TryFrom<T>>::Error
2901 pub type gpui_base::input::LineDecorationCollection::Error = never
2902 pub type gpui_base::input::LineDecorationCollection::Init = T
2903 pub type gpui_base::input::LineDecorationCollection::Owned = T
2904 pub type gpui_base::input::Misspelling::Error = <U as core::convert::TryFrom<T>>::Error
2905 pub type gpui_base::input::Misspelling::Error = never
2906 pub type gpui_base::input::Misspelling::Init = T
2907 pub type gpui_base::input::Misspelling::Owned = T
2908 pub type gpui_base::input::ShowHover::Error = <U as core::convert::TryFrom<T>>::Error
2909 pub type gpui_base::input::ShowHover::Error = never
2910 pub type gpui_base::input::ShowHover::Init = T
2911 pub type gpui_base::input::ShowHover::Owned = T
2912 pub type gpui_base::input::Spacer::Error = <U as core::convert::TryFrom<T>>::Error
2913 pub type gpui_base::input::Spacer::Error = never
2914 pub type gpui_base::input::Spacer::Init = T
2915 pub type gpui_base::input::Spacer::Owned = T
2916 pub type gpui_base::input::TextareaExtras::Error = <U as core::convert::TryFrom<T>>::Error
2917 pub type gpui_base::input::TextareaExtras::Error = never
2918 pub type gpui_base::input::TextareaExtras::Init = T
2921 pub type gpui_base::text::Link::Error = <U as core::convert::TryFrom<T>>::Error
2922 pub type gpui_base::text::Link::Error = never
2923 pub type gpui_base::text::Link::Init = T
2924 pub type gpui_base::text::Link::Owned = T
2935 pub unsafe fn gpui_base::LayoutDirection::clone_to_uninit(&self, *mut u8)
2936 pub unsafe fn gpui_base::LayoutDirection::deref<'a>(usize) -> &'a T
2937 pub unsafe fn gpui_base::LayoutDirection::deref_mut<'a>(usize) -> &'a mut T
2938 pub unsafe fn gpui_base::LayoutDirection::drop(usize)
2939 pub unsafe fn gpui_base::LayoutDirection::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
2940 pub unsafe fn gpui_base::ReduceMotionPreference::clone_to_uninit(&self, *mut u8)
2941 pub unsafe fn gpui_base::ReduceMotionPreference::deref<'a>(usize) -> &'a T
2942 pub unsafe fn gpui_base::ReduceMotionPreference::deref_mut<'a>(usize) -> &'a mut T
2943 pub unsafe fn gpui_base::ReduceMotionPreference::drop(usize)
2944 pub unsafe fn gpui_base::ReduceMotionPreference::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
2945 pub unsafe fn gpui_base::ScrollbarPlacement::clone_to_uninit(&self, *mut u8)
2946 pub unsafe fn gpui_base::ScrollbarPlacement::deref<'a>(usize) -> &'a T
2947 pub unsafe fn gpui_base::ScrollbarPlacement::deref_mut<'a>(usize) -> &'a mut T
2948 pub unsafe fn gpui_base::ScrollbarPlacement::drop(usize)
2949 pub unsafe fn gpui_base::ScrollbarPlacement::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
2950 pub unsafe fn gpui_base::ValueMapping::clone_to_uninit(&self, *mut u8)
2951 pub unsafe fn gpui_base::ValueMapping::deref<'a>(usize) -> &'a T
2952 pub unsafe fn gpui_base::ValueMapping::deref_mut<'a>(usize) -> &'a mut T
2953 pub unsafe fn gpui_base::ValueMapping::drop(usize)
2954 pub unsafe fn gpui_base::ValueMapping::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
2955 pub unsafe fn gpui_base::input::CorrectSpelling::clone_to_uninit(&self, *mut u8)
2956 pub unsafe fn gpui_base::input::CorrectSpelling::deref<'a>(usize) -> &'a T
2957 pub unsafe fn gpui_base::input::CorrectSpelling::deref_mut<'a>(usize) -> &'a mut T
2958 pub unsafe fn gpui_base::input::CorrectSpelling::drop(usize)
2959 pub unsafe fn gpui_base::input::CorrectSpelling::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
2960 pub unsafe fn gpui_base::input::GutterColumn::clone_to_uninit(&self, *mut u8)
2961 pub unsafe fn gpui_base::input::GutterColumn::deref<'a>(usize) -> &'a T
2962 pub unsafe fn gpui_base::input::GutterColumn::deref_mut<'a>(usize) -> &'a mut T
2963 pub unsafe fn gpui_base::input::GutterColumn::drop(usize)
2964 pub unsafe fn gpui_base::input::GutterColumn::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
2965 pub unsafe fn gpui_base::input::InputHit::clone_to_uninit(&self, *mut u8)
2966 pub unsafe fn gpui_base::input::InputHit::deref<'a>(usize) -> &'a T
2967 pub unsafe fn gpui_base::input::InputHit::deref_mut<'a>(usize) -> &'a mut T
2968 pub unsafe fn gpui_base::input::InputHit::drop(usize)
2969 pub unsafe fn gpui_base::input::InputHit::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
2970 pub unsafe fn gpui_base::input::InputHitArea::clone_to_uninit(&self, *mut u8)
2971 pub unsafe fn gpui_base::input::InputHitArea::deref<'a>(usize) -> &'a T
2972 pub unsafe fn gpui_base::input::InputHitArea::deref_mut<'a>(usize) -> &'a mut T
2973 pub unsafe fn gpui_base::input::InputHitArea::drop(usize)
2974 pub unsafe fn gpui_base::input::InputHitArea::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
2975 pub unsafe fn gpui_base::input::LearnSpelling::clone_to_uninit(&self, *mut u8)
2976 pub unsafe fn gpui_base::input::LearnSpelling::deref<'a>(usize) -> &'a T
2977 pub unsafe fn gpui_base::input::LearnSpelling::deref_mut<'a>(usize) -> &'a mut T
2978 pub unsafe fn gpui_base::input::LearnSpelling::drop(usize)
2979 pub unsafe fn gpui_base::input::LearnSpelling::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
2980 pub unsafe fn gpui_base::input::LineDecoration::clone_to_uninit(&self, *mut u8)
2981 pub unsafe fn gpui_base::input::LineDecoration::deref<'a>(usize) -> &'a T
2982 pub unsafe fn gpui_base::input::LineDecoration::deref_mut<'a>(usize) -> &'a mut T
2983 pub unsafe fn gpui_base::input::LineDecoration::drop(usize)
2984 pub unsafe fn gpui_base::input::LineDecoration::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
2985 pub unsafe fn gpui_base::input::LineDecorationCollection::clone_to_uninit(&self, *mut u8)
2986 pub unsafe fn gpui_base::input::LineDecorationCollection::deref<'a>(usize) -> &'a T
2987 pub unsafe fn gpui_base::input::LineDecorationCollection::deref_mut<'a>(usize) -> &'a mut T
2988 pub unsafe fn gpui_base::input::LineDecorationCollection::drop(usize)
2989 pub unsafe fn gpui_base::input::LineDecorationCollection::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
2990 pub unsafe fn gpui_base::input::Misspelling::clone_to_uninit(&self, *mut u8)
2991 pub unsafe fn gpui_base::input::Misspelling::deref<'a>(usize) -> &'a T
2992 pub unsafe fn gpui_base::input::Misspelling::deref_mut<'a>(usize) -> &'a mut T
2993 pub unsafe fn gpui_base::input::Misspelling::drop(usize)
2994 pub unsafe fn gpui_base::input::Misspelling::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
2995 pub unsafe fn gpui_base::input::ShowHover::clone_to_uninit(&self, *mut u8)
2996 pub unsafe fn gpui_base::input::ShowHover::deref<'a>(usize) -> &'a T
2997 pub unsafe fn gpui_base::input::ShowHover::deref_mut<'a>(usize) -> &'a mut T
2998 pub unsafe fn gpui_base::input::ShowHover::drop(usize)
2999 pub unsafe fn gpui_base::input::ShowHover::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
3000 pub unsafe fn gpui_base::input::Spacer::clone_to_uninit(&self, *mut u8)
3001 pub unsafe fn gpui_base::input::Spacer::deref<'a>(usize) -> &'a T
3002 pub unsafe fn gpui_base::input::Spacer::deref_mut<'a>(usize) -> &'a mut T
3003 pub unsafe fn gpui_base::input::Spacer::drop(usize)
3004 pub unsafe fn gpui_base::input::Spacer::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
3005 pub unsafe fn gpui_base::input::TextareaExtras::deref<'a>(usize) -> &'a T
3006 pub unsafe fn gpui_base::input::TextareaExtras::deref_mut<'a>(usize) -> &'a mut T
3007 pub unsafe fn gpui_base::input::TextareaExtras::drop(usize)
3008 pub unsafe fn gpui_base::input::TextareaExtras::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
3009 pub unsafe fn gpui_base::text::Link::clone_to_uninit(&self, *mut u8)
3010 pub unsafe fn gpui_base::text::Link::deref<'a>(usize) -> &'a T
3011 pub unsafe fn gpui_base::text::Link::deref_mut<'a>(usize) -> &'a mut T
3012 pub unsafe fn gpui_base::text::Link::drop(usize)
3013 pub unsafe fn gpui_base::text::Link::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
````

</details>

<details><summary>Base removals (44)</summary>

````text
3015 impl !core::panic::unwind_safe::RefUnwindSafe for gpui_base::Editor
3016 impl !core::panic::unwind_safe::RefUnwindSafe for gpui_base::Editor
3017 impl !core::panic::unwind_safe::UnwindSafe for gpui_base::Editor
3018 impl !core::panic::unwind_safe::UnwindSafe for gpui_base::Editor
3022 impl core::marker::Freeze for gpui_base::Editor
3023 impl core::marker::Freeze for gpui_base::Editor
3024 impl core::marker::Send for gpui_base::Editor
3025 impl core::marker::Send for gpui_base::Editor
3026 impl core::marker::Send for gpui_base::slider::SliderState
3027 impl core::marker::Send for gpui_base::text::TextViewPrepaintState
3028 impl core::marker::Sync for gpui_base::Editor
3029 impl core::marker::Sync for gpui_base::Editor
3030 impl core::marker::Sync for gpui_base::slider::SliderState
3031 impl core::marker::Sync for gpui_base::text::TextViewPrepaintState
3032 impl core::marker::Unpin for gpui_base::Editor
3033 impl core::marker::Unpin for gpui_base::Editor
3034 impl core::marker::UnsafeUnpin for gpui_base::Editor
3035 impl core::marker::UnsafeUnpin for gpui_base::Editor
3036 impl core::panic::unwind_safe::RefUnwindSafe for gpui_base::slider::SliderState
3037 impl core::panic::unwind_safe::UnwindSafe for gpui_base::slider::SliderState
3038 impl gpui::element::IntoElement for gpui_base::Editor
3039 impl gpui::element::IntoElement for gpui_base::Editor
3042 impl gpui::element::IntoElement for gpui_base::Positioner
3043 impl gpui::element::IntoElement for gpui_base::RoundedFrameCover
3044 impl gpui::element::IntoElement for gpui_base::ScrollBounce
3045 impl gpui::element::IntoElement for gpui_base::Scrollbar
3046 impl gpui::element::IntoElement for gpui_base::SelectableText
3047 impl gpui::element::IntoElement for gpui_base::TextSelectionLayer
3048 impl gpui::element::IntoElement for gpui_base::VirtualList
3049 impl gpui::element::IntoElement for gpui_base::plot::PlotAppearScope
3052 impl gpui::element::RenderOnce for gpui_base::Editor
3053 impl gpui::element::RenderOnce for gpui_base::Editor
3059 impl<H: gpui_base::ScrollbarHandle + core::clone::Clone> gpui::element::IntoElement for gpui_base::ScrollableMask<H>
3060 impl<P: gpui_base::plot::Plot + 'static> gpui::element::IntoElement for gpui_base::plot::PlotElement<P>
3086 impl<T> gpui::view::View for gpui_base::Editor where T: gpui::element::RenderOnce
3087 impl<T> gpui::view::View for gpui_base::Editor where T: gpui::element::RenderOnce
3088 impl<T> itertools::Itertools for gpui_base::input::RopeLines<'a> where T: core::iter::traits::iterator::Iterator + ?core::marker::Sized
3089 impl<T> itertools::Itertools for gpui_base::input::SearchMatcher where T: core::iter::traits::iterator::Iterator + ?core::marker::Sized
3116 pub fn gpui_base::Editor::into_any_element(self) -> gpui::element::AnyElement
3117 pub fn gpui_base::Editor::into_any_element(self) -> gpui::element::AnyElement
3122 pub fn gpui_base::Editor::render(self, &mut gpui::window::Window, &mut gpui::app::App) -> impl gpui::element::IntoElement
3123 pub fn gpui_base::Editor::render(self, &mut gpui::window::Window, &mut gpui::app::App) -> impl gpui::element::IntoElement
3143 pub gpui_base::Matcher::Custom(alloc::boxed::Box<(dyn core::ops::function::Fn(&chrono::naive::date::NaiveDate) -> bool + core::marker::Send + core::marker::Sync)>)
3144 pub gpui_base::TimeFieldEvent::Change(chrono::naive::time::NaiveTime)
````

</details>

<details><summary>Component additions (778)</summary>

````text
3207 #[non_exhaustive] pub struct gpui_component::ThemeLoadError
3208 #[non_exhaustive] pub struct gpui_component::theme::ThemeLoadError
3209 impl !core::marker::Freeze for gpui_component::highlighter::SyntaxHighlighter
3210 impl !core::marker::Send for gpui_component::live_region::LiveRegion
3211 impl !core::marker::Send for gpui_component::setting::SettingSection
3212 impl !core::marker::Sync for gpui_component::live_region::LiveRegion
3213 impl !core::marker::Sync for gpui_component::setting::SettingSection
3214 impl !core::panic::unwind_safe::RefUnwindSafe for gpui_component::live_region::LiveRegion
3215 impl !core::panic::unwind_safe::RefUnwindSafe for gpui_component::setting::SettingSection
3216 impl !core::panic::unwind_safe::RefUnwindSafe for gpui_component::setting::SettingsState
3217 impl !core::panic::unwind_safe::UnwindSafe for gpui_component::live_region::LiveRegion
3218 impl !core::panic::unwind_safe::UnwindSafe for gpui_component::setting::SettingSection
3219 impl !core::panic::unwind_safe::UnwindSafe for gpui_component::setting::SettingsState
3220 impl core::clone::Clone for gpui_component::ThemeLoadError
3221 impl core::clone::Clone for gpui_component::ThemeLoadError
3222 impl core::clone::Clone for gpui_component::diff::DiffSpanHighlight
3223 impl core::clone::Clone for gpui_component::diff::DiffTextPosition
3225 impl core::clone::Clone for gpui_component::input::ReplaceAll
3226 impl core::clone::Clone for gpui_component::input::ReplaceNext
3227 impl core::clone::Clone for gpui_component::menu::ShowContextMenu
3228 impl core::cmp::Eq for gpui_component::diff::DiffTextPosition
3229 impl core::cmp::Eq for gpui_component::setting::SelectIndex
3230 impl core::cmp::PartialEq for gpui_component::ThemeLoadError
3231 impl core::cmp::PartialEq for gpui_component::ThemeLoadError
3232 impl core::cmp::PartialEq for gpui_component::diff::DiffTextPosition
3234 impl core::cmp::PartialEq for gpui_component::input::ReplaceAll
3235 impl core::cmp::PartialEq for gpui_component::input::ReplaceNext
3236 impl core::cmp::PartialEq for gpui_component::menu::ShowContextMenu
3237 impl core::cmp::PartialEq for gpui_component::setting::SelectIndex
3241 impl core::default::Default for gpui_component::input::ReplaceAll
3242 impl core::default::Default for gpui_component::input::ReplaceNext
3243 impl core::default::Default for gpui_component::menu::ShowContextMenu
3244 impl core::fmt::Debug for gpui_component::ThemeLoadError
3245 impl core::fmt::Debug for gpui_component::ThemeLoadError
3246 impl core::fmt::Debug for gpui_component::diff::DiffTextPosition
3248 impl core::fmt::Debug for gpui_component::input::ReplaceAll
3249 impl core::fmt::Debug for gpui_component::input::ReplaceNext
3250 impl core::fmt::Debug for gpui_component::menu::ShowContextMenu
3251 impl core::fmt::Debug for gpui_component::setting::SelectIndex
3252 impl core::marker::Freeze for gpui_component::ThemeLoadError
3253 impl core::marker::Freeze for gpui_component::ThemeLoadError
3254 impl core::marker::Freeze for gpui_component::diff::DiffSpanHighlight
3255 impl core::marker::Freeze for gpui_component::diff::DiffTextPosition
3256 impl core::marker::Freeze for gpui_component::input::GutterStyle
3257 impl core::marker::Freeze for gpui_component::input::ReplaceAll
3258 impl core::marker::Freeze for gpui_component::input::ReplaceNext
3259 impl core::marker::Freeze for gpui_component::live_region::LiveRegion
3260 impl core::marker::Freeze for gpui_component::menu::ShowContextMenu
3261 impl core::marker::Freeze for gpui_component::setting::SettingSection
3262 impl core::marker::Freeze for gpui_component::setting::SettingsState
3263 impl core::marker::Send for gpui_component::ThemeLoadError
3264 impl core::marker::Send for gpui_component::ThemeLoadError
3265 impl core::marker::Send for gpui_component::diff::DiffSpanHighlight
3266 impl core::marker::Send for gpui_component::diff::DiffTextPosition
3267 impl core::marker::Send for gpui_component::input::GutterStyle
3268 impl core::marker::Send for gpui_component::input::ReplaceAll
3269 impl core::marker::Send for gpui_component::input::ReplaceNext
3270 impl core::marker::Send for gpui_component::menu::ShowContextMenu
3271 impl core::marker::Send for gpui_component::setting::SettingsState
3272 impl core::marker::StructuralPartialEq for gpui_component::ThemeLoadError
3273 impl core::marker::StructuralPartialEq for gpui_component::ThemeLoadError
3274 impl core::marker::StructuralPartialEq for gpui_component::diff::DiffTextPosition
3276 impl core::marker::StructuralPartialEq for gpui_component::input::ReplaceAll
3277 impl core::marker::StructuralPartialEq for gpui_component::input::ReplaceNext
3278 impl core::marker::StructuralPartialEq for gpui_component::menu::ShowContextMenu
3279 impl core::marker::StructuralPartialEq for gpui_component::setting::SelectIndex
3280 impl core::marker::Sync for gpui_component::ThemeLoadError
3281 impl core::marker::Sync for gpui_component::ThemeLoadError
3282 impl core::marker::Sync for gpui_component::diff::DiffSpanHighlight
3283 impl core::marker::Sync for gpui_component::diff::DiffTextPosition
3284 impl core::marker::Sync for gpui_component::input::GutterStyle
3285 impl core::marker::Sync for gpui_component::input::ReplaceAll
3286 impl core::marker::Sync for gpui_component::input::ReplaceNext
3287 impl core::marker::Sync for gpui_component::menu::ShowContextMenu
3288 impl core::marker::Sync for gpui_component::setting::SettingsState
3289 impl core::marker::Unpin for gpui_component::ThemeLoadError
3290 impl core::marker::Unpin for gpui_component::ThemeLoadError
3291 impl core::marker::Unpin for gpui_component::diff::DiffSpanHighlight
3292 impl core::marker::Unpin for gpui_component::diff::DiffTextPosition
3293 impl core::marker::Unpin for gpui_component::input::GutterStyle
3294 impl core::marker::Unpin for gpui_component::input::ReplaceAll
3295 impl core::marker::Unpin for gpui_component::input::ReplaceNext
3296 impl core::marker::Unpin for gpui_component::live_region::LiveRegion
3297 impl core::marker::Unpin for gpui_component::menu::ShowContextMenu
3298 impl core::marker::Unpin for gpui_component::setting::SettingSection
3299 impl core::marker::Unpin for gpui_component::setting::SettingsState
3300 impl core::marker::UnsafeUnpin for gpui_component::ThemeLoadError
3301 impl core::marker::UnsafeUnpin for gpui_component::ThemeLoadError
3302 impl core::marker::UnsafeUnpin for gpui_component::diff::DiffSpanHighlight
3303 impl core::marker::UnsafeUnpin for gpui_component::diff::DiffTextPosition
3304 impl core::marker::UnsafeUnpin for gpui_component::input::GutterStyle
3305 impl core::marker::UnsafeUnpin for gpui_component::input::ReplaceAll
3306 impl core::marker::UnsafeUnpin for gpui_component::input::ReplaceNext
3307 impl core::marker::UnsafeUnpin for gpui_component::live_region::LiveRegion
3308 impl core::marker::UnsafeUnpin for gpui_component::menu::ShowContextMenu
3309 impl core::marker::UnsafeUnpin for gpui_component::setting::SettingSection
3310 impl core::marker::UnsafeUnpin for gpui_component::setting::SettingsState
3311 impl core::ops::drop::Drop for gpui_component::highlighter::SyntaxHighlighter
3312 impl core::panic::unwind_safe::RefUnwindSafe for gpui_component::ThemeLoadError
3313 impl core::panic::unwind_safe::RefUnwindSafe for gpui_component::ThemeLoadError
3314 impl core::panic::unwind_safe::RefUnwindSafe for gpui_component::diff::DiffSpanHighlight
3315 impl core::panic::unwind_safe::RefUnwindSafe for gpui_component::diff::DiffTextPosition
3316 impl core::panic::unwind_safe::RefUnwindSafe for gpui_component::input::GutterStyle
3317 impl core::panic::unwind_safe::RefUnwindSafe for gpui_component::input::ReplaceAll
3318 impl core::panic::unwind_safe::RefUnwindSafe for gpui_component::input::ReplaceNext
3319 impl core::panic::unwind_safe::RefUnwindSafe for gpui_component::menu::ShowContextMenu
3320 impl core::panic::unwind_safe::UnwindSafe for gpui_component::ThemeLoadError
3321 impl core::panic::unwind_safe::UnwindSafe for gpui_component::ThemeLoadError
3322 impl core::panic::unwind_safe::UnwindSafe for gpui_component::diff::DiffSpanHighlight
3323 impl core::panic::unwind_safe::UnwindSafe for gpui_component::diff::DiffTextPosition
3324 impl core::panic::unwind_safe::UnwindSafe for gpui_component::input::GutterStyle
3325 impl core::panic::unwind_safe::UnwindSafe for gpui_component::input::ReplaceAll
3326 impl core::panic::unwind_safe::UnwindSafe for gpui_component::input::ReplaceNext
3327 impl core::panic::unwind_safe::UnwindSafe for gpui_component::menu::ShowContextMenu
3328 impl gpui::action::Action for gpui_component::input::ReplaceAll
3329 impl gpui::action::Action for gpui_component::input::ReplaceNext
3330 impl gpui::action::Action for gpui_component::menu::ShowContextMenu
3333 impl gpui::window::Focusable for gpui_component::setting::SettingsState
3334 impl gpui_component::Sizable for gpui_component::command::Command
3335 impl gpui_component::Sizable for gpui_component::command::Command
3336 impl gpui_component::diff::DiffSpanHighlight
3337 impl gpui_component::diff::DiffTextPosition
3338 impl gpui_component::input::GutterStyle
3339 impl gpui_component::live_region::LiveRegion
3340 impl gpui_component::setting::SettingSection
3341 impl gpui_component::setting::SettingsState
3342 impl<E> !core::marker::Send for gpui_component::sidebar::SidebarGroup<E>
3343 impl<E> !core::marker::Sync for gpui_component::sidebar::SidebarGroup<E>
3344 impl<E> !core::panic::unwind_safe::RefUnwindSafe for gpui_component::sidebar::SidebarGroup<E>
3345 impl<E> !core::panic::unwind_safe::UnwindSafe for gpui_component::sidebar::SidebarGroup<E>
3346 impl<E> gpui::elements::animation::AnimationExt for gpui_component::live_region::LiveRegion where E: gpui::element::IntoElement + 'static
3347 impl<E> gpui_base::observe::TestTextExt for gpui_component::live_region::LiveRegion where E: gpui::element::IntoElement
3348 impl<E> gpui_base::styled::StyledExt for gpui_component::live_region::LiveRegion where E: gpui::styled::Styled
3349 impl<Q, K> equivalent::Equivalent<K> for gpui_component::diff::DiffTextPosition where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
3350 impl<Q, K> equivalent::Equivalent<K> for gpui_component::setting::SelectIndex where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
3351 impl<Q, K> hashbrown::Equivalent<K> for gpui_component::diff::DiffTextPosition where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
3352 impl<Q, K> hashbrown::Equivalent<K> for gpui_component::setting::SelectIndex where Q: core::cmp::Eq + ?core::marker::Sized, K: core::borrow::Borrow<Q> + ?core::marker::Sized
3353 impl<R, P> lebe::io::ReadPrimitive<R> for gpui_component::input::GutterStyle where R: alloc::io::read::Read + lebe::io::ReadEndian<P>, P: core::default::Default
3354 impl<R, P> lebe::io::ReadPrimitive<R> for gpui_component::input::ReplaceAll where R: alloc::io::read::Read + lebe::io::ReadEndian<P>, P: core::default::Default
3355 impl<R, P> lebe::io::ReadPrimitive<R> for gpui_component::input::ReplaceNext where R: alloc::io::read::Read + lebe::io::ReadEndian<P>, P: core::default::Default
3356 impl<R, P> lebe::io::ReadPrimitive<R> for gpui_component::menu::ShowContextMenu where R: alloc::io::read::Read + lebe::io::ReadEndian<P>, P: core::default::Default
3357 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_component::ThemeLoadError where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3358 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_component::ThemeLoadError where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3359 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_component::diff::DiffSpanHighlight where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3360 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_component::diff::DiffTextPosition where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3361 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_component::input::GutterStyle where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3362 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_component::input::ReplaceAll where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3363 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_component::input::ReplaceNext where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3364 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_component::live_region::LiveRegion where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3365 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_component::menu::ShowContextMenu where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3366 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_component::setting::SettingSection where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3367 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Initialized, zerocopy::pointer::invariant::Initialized> for gpui_component::setting::SettingsState where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3368 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_component::ThemeLoadError where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3369 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_component::ThemeLoadError where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3370 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_component::diff::DiffSpanHighlight where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3371 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_component::diff::DiffTextPosition where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3372 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_component::input::GutterStyle where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3373 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_component::input::ReplaceAll where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3374 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_component::input::ReplaceNext where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3375 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_component::live_region::LiveRegion where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3376 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_component::menu::ShowContextMenu where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3377 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_component::setting::SettingSection where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3378 impl<ST, DT> zerocopy::pointer::invariant::CastableFrom<ST, zerocopy::pointer::invariant::Uninit, zerocopy::pointer::invariant::Uninit> for gpui_component::setting::SettingsState where ST: ?core::marker::Sized, DT: ?core::marker::Sized
3379 impl<T, U> core::convert::Into<U> for gpui_component::ThemeLoadError where U: core::convert::From<T>
3380 impl<T, U> core::convert::Into<U> for gpui_component::ThemeLoadError where U: core::convert::From<T>
3390 impl<T, U> core::convert::TryFrom<U> for gpui_component::ThemeLoadError where U: core::convert::Into<T>
3391 impl<T, U> core::convert::TryFrom<U> for gpui_component::ThemeLoadError where U: core::convert::Into<T>
3401 impl<T, U> core::convert::TryInto<U> for gpui_component::ThemeLoadError where U: core::convert::TryFrom<T>
3402 impl<T, U> core::convert::TryInto<U> for gpui_component::ThemeLoadError where U: core::convert::TryFrom<T>
3412 impl<T, X, Y> !core::marker::Freeze for gpui_component::chart::CandlestickChart<T, X, Y>
3413 impl<T, X, Y> core::marker::Unpin for gpui_component::chart::CandlestickChart<T, X, Y> where alloc::vec::Vec<T>: core::marker::Unpin, core::option::Option<alloc::rc::Rc<dyn core::ops::function::Fn(&T) -> X>>: core::marker::Unpin, core::option::Option<(gpui::geometry::Pixels, core::cell::once::OnceCell<gpui_base::plot::scale::band::ScaleBand<X>>)>: core::marker::Unpin, core::option::Option<alloc::rc::Rc<dyn core::ops::function::Fn(&T) -> Y>>: core::marker::Unpin + core::marker::Unpin + core::marker::Unpin + core::marker::Unpin, TooltipContent<T>: core::marker::Unpin
3414 impl<T, X, Y> core::marker::UnsafeUnpin for gpui_component::chart::CandlestickChart<T, X, Y> where alloc::vec::Vec<T>: core::marker::UnsafeUnpin, core::option::Option<alloc::rc::Rc<dyn core::ops::function::Fn(&T) -> X>>: core::marker::UnsafeUnpin, core::option::Option<(gpui::geometry::Pixels, core::cell::once::OnceCell<gpui_base::plot::scale::band::ScaleBand<X>>)>: core::marker::UnsafeUnpin, core::option::Option<alloc::rc::Rc<dyn core::ops::function::Fn(&T) -> Y>>: core::marker::UnsafeUnpin + core::marker::UnsafeUnpin + core::marker::UnsafeUnpin + core::marker::UnsafeUnpin, TooltipContent<T>: core::marker::UnsafeUnpin
3415 impl<T> alloc::borrow::ToOwned for gpui_component::ThemeLoadError where T: core::clone::Clone
3416 impl<T> alloc::borrow::ToOwned for gpui_component::ThemeLoadError where T: core::clone::Clone
3417 impl<T> alloc::borrow::ToOwned for gpui_component::diff::DiffSpanHighlight where T: core::clone::Clone
3418 impl<T> alloc::borrow::ToOwned for gpui_component::diff::DiffTextPosition where T: core::clone::Clone
3419 impl<T> alloc::borrow::ToOwned for gpui_component::input::GutterStyle where T: core::clone::Clone
3420 impl<T> alloc::borrow::ToOwned for gpui_component::input::ReplaceAll where T: core::clone::Clone
3421 impl<T> alloc::borrow::ToOwned for gpui_component::input::ReplaceNext where T: core::clone::Clone
3422 impl<T> alloc::borrow::ToOwned for gpui_component::menu::ShowContextMenu where T: core::clone::Clone
3423 impl<T> core::any::Any for gpui_component::ThemeLoadError where T: 'static + ?core::marker::Sized
3424 impl<T> core::any::Any for gpui_component::ThemeLoadError where T: 'static + ?core::marker::Sized
3434 impl<T> core::borrow::Borrow<T> for gpui_component::ThemeLoadError where T: ?core::marker::Sized
3435 impl<T> core::borrow::Borrow<T> for gpui_component::ThemeLoadError where T: ?core::marker::Sized
3445 impl<T> core::borrow::BorrowMut<T> for gpui_component::ThemeLoadError where T: ?core::marker::Sized
3446 impl<T> core::borrow::BorrowMut<T> for gpui_component::ThemeLoadError where T: ?core::marker::Sized
3456 impl<T> core::clone::CloneToUninit for gpui_component::ThemeLoadError where T: core::clone::Clone
3457 impl<T> core::clone::CloneToUninit for gpui_component::ThemeLoadError where T: core::clone::Clone
3458 impl<T> core::clone::CloneToUninit for gpui_component::diff::DiffSpanHighlight where T: core::clone::Clone
3459 impl<T> core::clone::CloneToUninit for gpui_component::diff::DiffTextPosition where T: core::clone::Clone
3460 impl<T> core::clone::CloneToUninit for gpui_component::input::GutterStyle where T: core::clone::Clone
3461 impl<T> core::clone::CloneToUninit for gpui_component::input::ReplaceAll where T: core::clone::Clone
3462 impl<T> core::clone::CloneToUninit for gpui_component::input::ReplaceNext where T: core::clone::Clone
3463 impl<T> core::clone::CloneToUninit for gpui_component::menu::ShowContextMenu where T: core::clone::Clone
3464 impl<T> core::convert::From<T> for gpui_component::ThemeLoadError
3465 impl<T> core::convert::From<T> for gpui_component::ThemeLoadError
3475 impl<T> crossbeam_epoch::atomic::Pointable for gpui_component::ThemeLoadError
3476 impl<T> crossbeam_epoch::atomic::Pointable for gpui_component::ThemeLoadError
3477 impl<T> crossbeam_epoch::atomic::Pointable for gpui_component::diff::DiffSpanHighlight
3478 impl<T> crossbeam_epoch::atomic::Pointable for gpui_component::diff::DiffTextPosition
3479 impl<T> crossbeam_epoch::atomic::Pointable for gpui_component::input::GutterStyle
3480 impl<T> crossbeam_epoch::atomic::Pointable for gpui_component::input::ReplaceAll
3481 impl<T> crossbeam_epoch::atomic::Pointable for gpui_component::input::ReplaceNext
3482 impl<T> crossbeam_epoch::atomic::Pointable for gpui_component::live_region::LiveRegion
3483 impl<T> crossbeam_epoch::atomic::Pointable for gpui_component::menu::ShowContextMenu
3484 impl<T> crossbeam_epoch::atomic::Pointable for gpui_component::setting::SettingSection
3485 impl<T> crossbeam_epoch::atomic::Pointable for gpui_component::setting::SettingsState
3486 impl<T> dyn_clone::DynClone for gpui_component::ThemeLoadError where T: core::clone::Clone
3487 impl<T> dyn_clone::DynClone for gpui_component::ThemeLoadError where T: core::clone::Clone
3488 impl<T> dyn_clone::DynClone for gpui_component::diff::DiffSpanHighlight where T: core::clone::Clone
3489 impl<T> dyn_clone::DynClone for gpui_component::diff::DiffTextPosition where T: core::clone::Clone
3490 impl<T> dyn_clone::DynClone for gpui_component::input::GutterStyle where T: core::clone::Clone
3491 impl<T> dyn_clone::DynClone for gpui_component::input::ReplaceAll where T: core::clone::Clone
3492 impl<T> dyn_clone::DynClone for gpui_component::input::ReplaceNext where T: core::clone::Clone
3493 impl<T> dyn_clone::DynClone for gpui_component::menu::ShowContextMenu where T: core::clone::Clone
3494 impl<T> either::into_either::IntoEither for gpui_component::ThemeLoadError
3495 impl<T> either::into_either::IntoEither for gpui_component::ThemeLoadError
3496 impl<T> either::into_either::IntoEither for gpui_component::diff::DiffSpanHighlight
3497 impl<T> either::into_either::IntoEither for gpui_component::diff::DiffTextPosition
3498 impl<T> either::into_either::IntoEither for gpui_component::input::GutterStyle
3499 impl<T> either::into_either::IntoEither for gpui_component::input::ReplaceAll
3500 impl<T> either::into_either::IntoEither for gpui_component::input::ReplaceNext
3501 impl<T> either::into_either::IntoEither for gpui_component::live_region::LiveRegion
3502 impl<T> either::into_either::IntoEither for gpui_component::menu::ShowContextMenu
3503 impl<T> either::into_either::IntoEither for gpui_component::setting::SettingSection
3504 impl<T> either::into_either::IntoEither for gpui_component::setting::SettingsState
3505 impl<T> gpui::element::IntoElement for gpui_component::live_region::LiveRegion where T: gpui::element::Element
3508 impl<T> gpui::util::FluentBuilder for gpui_component::live_region::LiveRegion where T: gpui::element::IntoElement
3509 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::Icon where T: gpui::styled::Styled
3510 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::TitleBar where T: gpui::styled::Styled
3511 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::accordion::Accordion where T: gpui::styled::Styled
3512 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::accordion::AccordionItem where T: gpui::styled::Styled
3513 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::alert::Alert where T: gpui::styled::Styled
3514 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::attachment::Attachment where T: gpui::styled::Styled
3515 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::attachment::AttachmentActions where T: gpui::styled::Styled
3516 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::attachment::AttachmentContent where T: gpui::styled::Styled
3517 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::attachment::AttachmentDescription where T: gpui::styled::Styled
3518 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::attachment::AttachmentGroup where T: gpui::styled::Styled
3519 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::attachment::AttachmentMedia where T: gpui::styled::Styled
3520 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::attachment::AttachmentTitle where T: gpui::styled::Styled
3521 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::avatar::Avatar where T: gpui::styled::Styled
3522 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::avatar::AvatarGroup where T: gpui::styled::Styled
3523 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::breadcrumb::Breadcrumb where T: gpui::styled::Styled
3524 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::breadcrumb::BreadcrumbItem where T: gpui::styled::Styled
3525 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::bubble::Bubble where T: gpui::styled::Styled
3526 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::bubble::BubbleContent where T: gpui::styled::Styled
3527 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::bubble::BubbleGroup where T: gpui::styled::Styled
3528 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::bubble::BubbleReactions where T: gpui::styled::Styled
3529 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::button::Button where T: gpui::styled::Styled
3530 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::button::ButtonGroup where T: gpui::styled::Styled
3531 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::button::DropdownButton where T: gpui::styled::Styled
3532 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::button::Toggle where T: gpui::styled::Styled
3533 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::button::ToggleGroup where T: gpui::styled::Styled
3534 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::calendar::Calendar where T: gpui::styled::Styled
3535 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::carousel::Carousel where T: gpui::styled::Styled
3536 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::carousel::CarouselContent where T: gpui::styled::Styled
3537 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::carousel::CarouselItem where T: gpui::styled::Styled
3538 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::carousel::CarouselNext where T: gpui::styled::Styled
3539 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::carousel::CarouselPagination where T: gpui::styled::Styled
3540 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::carousel::CarouselPaginationItem where T: gpui::styled::Styled
3541 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::carousel::CarouselPrevious where T: gpui::styled::Styled
3542 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::checkbox::Checkbox where T: gpui::styled::Styled
3543 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::collapsible::Collapsible where T: gpui::styled::Styled
3544 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::color_picker::ColorPicker where T: gpui::styled::Styled
3545 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::color_picker::ColorSelect where T: gpui::styled::Styled
3546 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::combobox::Combobox<D> where T: gpui::styled::Styled
3547 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::command::Command where T: gpui::styled::Styled
3548 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::date_picker::DatePicker where T: gpui::styled::Styled
3549 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::dialog::AlertDialog where T: gpui::styled::Styled
3550 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::dialog::Dialog where T: gpui::styled::Styled
3551 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::dialog::DialogContent where T: gpui::styled::Styled
3552 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::dialog::DialogDescription where T: gpui::styled::Styled
3553 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::dialog::DialogFooter where T: gpui::styled::Styled
3554 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::dialog::DialogHeader where T: gpui::styled::Styled
3555 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::dialog::DialogTitle where T: gpui::styled::Styled
3556 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::diff::Diff where T: gpui::styled::Styled
3557 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::empty::Empty where T: gpui::styled::Styled
3558 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::empty::EmptyContent where T: gpui::styled::Styled
3559 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::empty::EmptyDescription where T: gpui::styled::Styled
3560 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::empty::EmptyHeader where T: gpui::styled::Styled
3561 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::empty::EmptyMedia where T: gpui::styled::Styled
3562 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::empty::EmptyTitle where T: gpui::styled::Styled
3563 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::form::Field where T: gpui::styled::Styled
3564 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::form::Form where T: gpui::styled::Styled
3565 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::group_box::GroupBox where T: gpui::styled::Styled
3566 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::hover_card::HoverCard where T: gpui::styled::Styled
3567 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::input::Input where T: gpui::styled::Styled
3568 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::input::InputGroup where T: gpui::styled::Styled
3569 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::input::InputGroupAddon where T: gpui::styled::Styled
3570 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::input::InputGroupButton where T: gpui::styled::Styled
3571 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::input::InputGroupText where T: gpui::styled::Styled
3572 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::input::InputToken where T: gpui::styled::Styled
3573 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::input::NumberInput where T: gpui::styled::Styled
3574 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::input::Textarea where T: gpui::styled::Styled
3575 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::kbd::Kbd where T: gpui::styled::Styled
3576 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::label::Label where T: gpui::styled::Styled
3577 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::link::Link where T: gpui::styled::Styled
3578 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::list::List<D> where T: gpui::styled::Styled
3579 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::list::ListItem where T: gpui::styled::Styled
3580 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::live_region::LiveRegion where T: gpui::styled::Styled
3581 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::marker::Marker where T: gpui::styled::Styled
3582 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::marker::MarkerContent where T: gpui::styled::Styled
3583 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::marker::MarkerIcon where T: gpui::styled::Styled
3584 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::menu::ContextMenu<E> where T: gpui::styled::Styled
3585 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::message::Message where T: gpui::styled::Styled
3586 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::message::MessageAvatar where T: gpui::styled::Styled
3587 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::message::MessageContent where T: gpui::styled::Styled
3588 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::message::MessageFooter where T: gpui::styled::Styled
3589 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::message::MessageGroup where T: gpui::styled::Styled
3590 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::message::MessageHeader where T: gpui::styled::Styled
3591 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::message_scroller::MessageScroller where T: gpui::styled::Styled
3592 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::notification::Notification where T: gpui::styled::Styled
3593 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::pagination::Pagination where T: gpui::styled::Styled
3594 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::plot::tooltip::Tooltip where T: gpui::styled::Styled
3595 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::popover::Popover where T: gpui::styled::Styled
3596 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::progress::Progress where T: gpui::styled::Styled
3597 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::progress::ProgressCircle where T: gpui::styled::Styled
3598 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::Questionnaire where T: gpui::styled::Styled
3599 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnaireActions where T: gpui::styled::Styled
3600 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnaireChoice where T: gpui::styled::Styled
3601 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnaireChoiceDescription where T: gpui::styled::Styled
3602 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnaireChoices where T: gpui::styled::Styled
3603 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnaireDescription where T: gpui::styled::Styled
3604 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnaireError where T: gpui::styled::Styled
3605 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnaireInput where T: gpui::styled::Styled
3606 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnaireItem where T: gpui::styled::Styled
3607 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnaireNext where T: gpui::styled::Styled
3608 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnairePrevious where T: gpui::styled::Styled
3609 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnaireProgress where T: gpui::styled::Styled
3610 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnaireSkip where T: gpui::styled::Styled
3611 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnaireSubmit where T: gpui::styled::Styled
3612 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::questionnaire::QuestionnaireTitle where T: gpui::styled::Styled
3613 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::radio::Radio where T: gpui::styled::Styled
3614 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::radio::RadioGroup where T: gpui::styled::Styled
3615 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::rating::Rating where T: gpui::styled::Styled
3616 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::scroll::Scrollable<E> where T: gpui::styled::Styled
3617 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::searchable_list::SearchableListItemElement where T: gpui::styled::Styled
3618 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::searchable_list::SearchableListItemElement where T: gpui::styled::Styled
3619 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::select::Select<D> where T: gpui::styled::Styled
3620 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::separator::Separator where T: gpui::styled::Styled
3621 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::setting::SettingField<T> where T: gpui::styled::Styled
3622 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::setting::SettingGroup where T: gpui::styled::Styled
3623 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::sheet::Sheet where T: gpui::styled::Styled
3624 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::shimmer::ShimmerText where T: gpui::styled::Styled
3625 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::sidebar::Sidebar<E> where T: gpui::styled::Styled
3626 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::sidebar::SidebarFooter where T: gpui::styled::Styled
3627 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::sidebar::SidebarHeader where T: gpui::styled::Styled
3628 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::sidebar::SidebarMenu where T: gpui::styled::Styled
3629 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::sidebar::SidebarMenuItem where T: gpui::styled::Styled
3630 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::skeleton::Skeleton where T: gpui::styled::Styled
3631 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::slider::Slider where T: gpui::styled::Styled
3632 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::speech::SpeechButton where T: gpui::styled::Styled
3633 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::speech::SpeechWaveform where T: gpui::styled::Styled
3634 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::status_bar::StatusBar where T: gpui::styled::Styled
3635 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::stepper::Stepper where T: gpui::styled::Styled
3636 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::stepper::StepperItem where T: gpui::styled::Styled
3637 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::switch::Switch where T: gpui::styled::Styled
3638 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::tab::Tab where T: gpui::styled::Styled
3639 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::tab::TabBar where T: gpui::styled::Styled
3640 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::table::Table where T: gpui::styled::Styled
3641 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::table::TableBody where T: gpui::styled::Styled
3642 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::table::TableCaption where T: gpui::styled::Styled
3643 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::table::TableCell where T: gpui::styled::Styled
3644 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::table::TableFooter where T: gpui::styled::Styled
3645 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::table::TableHead where T: gpui::styled::Styled
3646 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::table::TableHeader where T: gpui::styled::Styled
3647 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::table::TableRow where T: gpui::styled::Styled
3648 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::tag::Tag where T: gpui::styled::Styled
3649 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::text::TextView where T: gpui::styled::Styled
3650 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::time_field::TimeField where T: gpui::styled::Styled
3651 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::toolbar::Toolbar where T: gpui::styled::Styled
3652 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::toolbar::ToolbarGroup where T: gpui::styled::Styled
3653 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::tooltip::Tooltip where T: gpui::styled::Styled
3654 impl<T> gpui_base::layout_direction::LogicalStyledExt for gpui_component::tree::Tree where T: gpui::styled::Styled
3655 impl<T> gpui_component::StyleSized<T> for gpui_component::live_region::LiveRegion where T: gpui::styled::Styled
3656 impl<T> gpui_component::ThemeStyled for gpui_component::live_region::LiveRegion where T: gpui::styled::Styled
3657 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_component::ThemeLoadError where T: ?core::marker::Sized
3658 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_component::ThemeLoadError where T: ?core::marker::Sized
3659 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_component::diff::DiffSpanHighlight where T: ?core::marker::Sized
3660 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_component::diff::DiffTextPosition where T: ?core::marker::Sized
3661 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_component::input::GutterStyle where T: ?core::marker::Sized
3662 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_component::input::ReplaceAll where T: ?core::marker::Sized
3663 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_component::input::ReplaceNext where T: ?core::marker::Sized
3664 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_component::live_region::LiveRegion where T: ?core::marker::Sized
3665 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_component::menu::ShowContextMenu where T: ?core::marker::Sized
3666 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_component::setting::SettingSection where T: ?core::marker::Sized
3667 impl<T> objc2::rc::autorelease::AutoreleaseSafe for gpui_component::setting::SettingsState where T: ?core::marker::Sized
3668 impl<T> tracing::instrument::Instrument for gpui_component::ThemeLoadError
3669 impl<T> tracing::instrument::Instrument for gpui_component::ThemeLoadError
3670 impl<T> tracing::instrument::Instrument for gpui_component::diff::DiffSpanHighlight
3671 impl<T> tracing::instrument::Instrument for gpui_component::diff::DiffTextPosition
3672 impl<T> tracing::instrument::Instrument for gpui_component::input::GutterStyle
3673 impl<T> tracing::instrument::Instrument for gpui_component::input::ReplaceAll
3674 impl<T> tracing::instrument::Instrument for gpui_component::input::ReplaceNext
3675 impl<T> tracing::instrument::Instrument for gpui_component::live_region::LiveRegion
3676 impl<T> tracing::instrument::Instrument for gpui_component::menu::ShowContextMenu
3677 impl<T> tracing::instrument::Instrument for gpui_component::setting::SettingSection
3678 impl<T> tracing::instrument::Instrument for gpui_component::setting::SettingsState
3679 impl<T> tracing::instrument::WithSubscriber for gpui_component::ThemeLoadError
3680 impl<T> tracing::instrument::WithSubscriber for gpui_component::ThemeLoadError
3681 impl<T> tracing::instrument::WithSubscriber for gpui_component::diff::DiffSpanHighlight
3682 impl<T> tracing::instrument::WithSubscriber for gpui_component::diff::DiffTextPosition
3683 impl<T> tracing::instrument::WithSubscriber for gpui_component::input::GutterStyle
3684 impl<T> tracing::instrument::WithSubscriber for gpui_component::input::ReplaceAll
3685 impl<T> tracing::instrument::WithSubscriber for gpui_component::input::ReplaceNext
3686 impl<T> tracing::instrument::WithSubscriber for gpui_component::live_region::LiveRegion
3687 impl<T> tracing::instrument::WithSubscriber for gpui_component::menu::ShowContextMenu
3688 impl<T> tracing::instrument::WithSubscriber for gpui_component::setting::SettingSection
3689 impl<T> tracing::instrument::WithSubscriber for gpui_component::setting::SettingsState
3690 impl<T> typenum::type_operators::Same for gpui_component::ThemeLoadError
3691 impl<T> typenum::type_operators::Same for gpui_component::ThemeLoadError
3692 impl<T> typenum::type_operators::Same for gpui_component::diff::DiffSpanHighlight
3693 impl<T> typenum::type_operators::Same for gpui_component::diff::DiffTextPosition
3694 impl<T> typenum::type_operators::Same for gpui_component::input::GutterStyle
3695 impl<T> typenum::type_operators::Same for gpui_component::input::ReplaceAll
3696 impl<T> typenum::type_operators::Same for gpui_component::input::ReplaceNext
3697 impl<T> typenum::type_operators::Same for gpui_component::live_region::LiveRegion
3698 impl<T> typenum::type_operators::Same for gpui_component::menu::ShowContextMenu
3699 impl<T> typenum::type_operators::Same for gpui_component::setting::SettingSection
3700 impl<T> typenum::type_operators::Same for gpui_component::setting::SettingsState
3701 impl<T> yoke::erased::ErasedDestructor for gpui_component::ThemeLoadError where T: 'static
3702 impl<T> yoke::erased::ErasedDestructor for gpui_component::ThemeLoadError where T: 'static
3703 impl<T> yoke::erased::ErasedDestructor for gpui_component::diff::DiffSpanHighlight where T: 'static
3704 impl<T> yoke::erased::ErasedDestructor for gpui_component::diff::DiffTextPosition where T: 'static
3705 impl<T> yoke::erased::ErasedDestructor for gpui_component::input::GutterStyle where T: 'static
3706 impl<T> yoke::erased::ErasedDestructor for gpui_component::input::ReplaceAll where T: 'static
3707 impl<T> yoke::erased::ErasedDestructor for gpui_component::input::ReplaceNext where T: 'static
3708 impl<T> yoke::erased::ErasedDestructor for gpui_component::live_region::LiveRegion where T: 'static
3709 impl<T> yoke::erased::ErasedDestructor for gpui_component::menu::ShowContextMenu where T: 'static
3710 impl<T> yoke::erased::ErasedDestructor for gpui_component::setting::SettingSection where T: 'static
3711 impl<T> yoke::erased::ErasedDestructor for gpui_component::setting::SettingsState where T: 'static
3712 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_component::ThemeLoadError where T: ?core::marker::Sized
3713 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_component::ThemeLoadError where T: ?core::marker::Sized
3714 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_component::diff::DiffSpanHighlight where T: ?core::marker::Sized
3715 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_component::diff::DiffTextPosition where T: ?core::marker::Sized
3716 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_component::input::GutterStyle where T: ?core::marker::Sized
3717 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_component::input::ReplaceAll where T: ?core::marker::Sized
3718 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_component::input::ReplaceNext where T: ?core::marker::Sized
3719 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_component::live_region::LiveRegion where T: ?core::marker::Sized
3720 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_component::menu::ShowContextMenu where T: ?core::marker::Sized
3721 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_component::setting::SettingSection where T: ?core::marker::Sized
3722 impl<T> zerocopy::pointer::invariant::Read<zerocopy::pointer::invariant::Exclusive, zerocopy::pointer::invariant::BecauseExclusive> for gpui_component::setting::SettingsState where T: ?core::marker::Sized
3723 impl<V, T> ppv_lite86::types::VZip<V> for gpui_component::ThemeLoadError where V: ppv_lite86::types::MultiLane<T>
3724 impl<V, T> ppv_lite86::types::VZip<V> for gpui_component::ThemeLoadError where V: ppv_lite86::types::MultiLane<T>
3725 impl<V, T> ppv_lite86::types::VZip<V> for gpui_component::diff::DiffSpanHighlight where V: ppv_lite86::types::MultiLane<T>
3726 impl<V, T> ppv_lite86::types::VZip<V> for gpui_component::diff::DiffTextPosition where V: ppv_lite86::types::MultiLane<T>
3727 impl<V, T> ppv_lite86::types::VZip<V> for gpui_component::input::GutterStyle where V: ppv_lite86::types::MultiLane<T>
3728 impl<V, T> ppv_lite86::types::VZip<V> for gpui_component::input::ReplaceAll where V: ppv_lite86::types::MultiLane<T>
3729 impl<V, T> ppv_lite86::types::VZip<V> for gpui_component::input::ReplaceNext where V: ppv_lite86::types::MultiLane<T>
3730 impl<V, T> ppv_lite86::types::VZip<V> for gpui_component::live_region::LiveRegion where V: ppv_lite86::types::MultiLane<T>
3731 impl<V, T> ppv_lite86::types::VZip<V> for gpui_component::menu::ShowContextMenu where V: ppv_lite86::types::MultiLane<T>
3732 impl<V, T> ppv_lite86::types::VZip<V> for gpui_component::setting::SettingSection where V: ppv_lite86::types::MultiLane<T>
3733 impl<V, T> ppv_lite86::types::VZip<V> for gpui_component::setting::SettingsState where V: ppv_lite86::types::MultiLane<T>
3734 pub const gpui_component::ThemeLoadError::ALIGN: usize
3735 pub const gpui_component::ThemeLoadError::ALIGN: usize
3736 pub const gpui_component::diff::DiffSpanHighlight::ALIGN: usize
3737 pub const gpui_component::diff::DiffTextPosition::ALIGN: usize
3738 pub const gpui_component::input::GutterStyle::ALIGN: usize
3739 pub const gpui_component::input::ReplaceAll::ALIGN: usize
3740 pub const gpui_component::input::ReplaceNext::ALIGN: usize
3741 pub const gpui_component::live_region::LiveRegion::ALIGN: usize
3742 pub const gpui_component::menu::ShowContextMenu::ALIGN: usize
3743 pub const gpui_component::setting::SettingSection::ALIGN: usize
3744 pub const gpui_component::setting::SettingsState::ALIGN: usize
3749 pub fn gpui_component::ThemeLoadError::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
3750 pub fn gpui_component::ThemeLoadError::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
3751 pub fn gpui_component::ThemeLoadError::borrow(&self) -> &T
3752 pub fn gpui_component::ThemeLoadError::borrow(&self) -> &T
3753 pub fn gpui_component::ThemeLoadError::borrow_mut(&mut self) -> &mut T
3754 pub fn gpui_component::ThemeLoadError::borrow_mut(&mut self) -> &mut T
3755 pub fn gpui_component::ThemeLoadError::clone(&self) -> gpui_component::ThemeLoadError
3756 pub fn gpui_component::ThemeLoadError::clone(&self) -> gpui_component::ThemeLoadError
3757 pub fn gpui_component::ThemeLoadError::clone_into(&self, &mut T)
3758 pub fn gpui_component::ThemeLoadError::clone_into(&self, &mut T)
3759 pub fn gpui_component::ThemeLoadError::eq(&self, &gpui_component::ThemeLoadError) -> bool
3760 pub fn gpui_component::ThemeLoadError::eq(&self, &gpui_component::ThemeLoadError) -> bool
3761 pub fn gpui_component::ThemeLoadError::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
3762 pub fn gpui_component::ThemeLoadError::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
3763 pub fn gpui_component::ThemeLoadError::from(T) -> T
3764 pub fn gpui_component::ThemeLoadError::from(T) -> T
3765 pub fn gpui_component::ThemeLoadError::into(self) -> U
3766 pub fn gpui_component::ThemeLoadError::into(self) -> U
3767 pub fn gpui_component::ThemeLoadError::to_owned(&self) -> T
3768 pub fn gpui_component::ThemeLoadError::to_owned(&self) -> T
3769 pub fn gpui_component::ThemeLoadError::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
3770 pub fn gpui_component::ThemeLoadError::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
3771 pub fn gpui_component::ThemeLoadError::try_into(self) -> core::result::Result<U, <U as core::convert::TryFrom<T>>::Error>
3772 pub fn gpui_component::ThemeLoadError::try_into(self) -> core::result::Result<U, <U as core::convert::TryFrom<T>>::Error>
3773 pub fn gpui_component::ThemeLoadError::type_id(&self) -> core::any::TypeId
3774 pub fn gpui_component::ThemeLoadError::type_id(&self) -> core::any::TypeId
3775 pub fn gpui_component::ThemeLoadError::vzip(self) -> V
3776 pub fn gpui_component::ThemeLoadError::vzip(self) -> V
3777 pub fn gpui_component::ThemeRegistry::failed_files(&self) -> &[gpui_component::ThemeLoadError]
3778 pub fn gpui_component::ThemeRegistry::failed_files(&self) -> &[gpui_component::ThemeLoadError]
3779 pub fn gpui_component::ThemeRegistry::theme_path(&self, &str) -> core::option::Option<&std::path::Path>
3780 pub fn gpui_component::ThemeRegistry::theme_path(&self, &str) -> core::option::Option<&std::path::Path>
3781 pub fn gpui_component::button::Button::aria_expanded(self, bool) -> Self
3782 pub fn gpui_component::button::ButtonCustomVariant::hover_foreground(self, gpui::color::Hsla) -> Self
3783 pub fn gpui_component::chart::AreaChart<T, X, Y>::accessibility_label(&self) -> core::option::Option<gpui_shared_string::SharedString>
3784 pub fn gpui_component::chart::AreaChart<T, X, Y>::accessibility_label(self, impl core::convert::Into<gpui_shared_string::SharedString>) -> Self
3785 pub fn gpui_component::chart::BarChart<T, B, V>::accessibility_label(&self) -> core::option::Option<gpui_shared_string::SharedString>
3786 pub fn gpui_component::chart::BarChart<T, B, V>::accessibility_label(self, impl core::convert::Into<gpui_shared_string::SharedString>) -> Self
3787 pub fn gpui_component::chart::CandlestickChart<T, X, Y>::accessibility_label(&self) -> core::option::Option<gpui_shared_string::SharedString>
3788 pub fn gpui_component::chart::CandlestickChart<T, X, Y>::accessibility_label(self, impl core::convert::Into<gpui_shared_string::SharedString>) -> Self
3789 pub fn gpui_component::chart::CandlestickChart<T, X, Y>::prepaint(&mut self, gpui::geometry::Bounds<gpui::geometry::Pixels>, &mut gpui::window::Window, &mut gpui::app::App) -> alloc::vec::Vec<gpui::element::AnyElement>
3790 pub fn gpui_component::chart::LineChart<T, X, Y>::accessibility_label(&self) -> core::option::Option<gpui_shared_string::SharedString>
3791 pub fn gpui_component::chart::LineChart<T, X, Y>::accessibility_label(self, impl core::convert::Into<gpui_shared_string::SharedString>) -> Self
3792 pub fn gpui_component::chart::PieChart<T>::accessibility_label(&self) -> core::option::Option<gpui_shared_string::SharedString>
3793 pub fn gpui_component::chart::PieChart<T>::accessibility_label(self, impl core::convert::Into<gpui_shared_string::SharedString>) -> Self
3794 pub fn gpui_component::chart::RadarChart<T, Y>::accessibility_label(&self) -> core::option::Option<gpui_shared_string::SharedString>
3795 pub fn gpui_component::chart::RadarChart<T, Y>::accessibility_label(self, impl core::convert::Into<gpui_shared_string::SharedString>) -> Self
3796 pub fn gpui_component::chart::SankeyChart<T>::accessibility_label(&self) -> core::option::Option<gpui_shared_string::SharedString>
3797 pub fn gpui_component::chart::SankeyChart<T>::accessibility_label(self, impl core::convert::Into<gpui_shared_string::SharedString>) -> Self
3798 pub fn gpui_component::checkbox::Checkbox::indeterminate(self, bool) -> Self
3799 pub fn gpui_component::clipboard::Clipboard::label(self, impl core::convert::Into<gpui_shared_string::SharedString>) -> Self
3800 pub fn gpui_component::combobox::Combobox<D>::highlight_matches(self, bool) -> Self
3801 pub fn gpui_component::command::Command::highlight_matches(self, bool) -> Self
3802 pub fn gpui_component::command::Command::large(self) -> Self
3803 pub fn gpui_component::command::Command::large(self) -> Self
3804 pub fn gpui_component::command::Command::small(self) -> Self
3805 pub fn gpui_component::command::Command::small(self) -> Self
3806 pub fn gpui_component::command::Command::with_size(self, impl core::convert::Into<gpui_component::Size>) -> Self
3807 pub fn gpui_component::command::Command::with_size(self, impl core::convert::Into<gpui_component::Size>) -> Self
3808 pub fn gpui_component::command::Command::xsmall(self) -> Self
3809 pub fn gpui_component::command::Command::xsmall(self) -> Self
3812 pub fn gpui_component::diff::Diff::on_text_click<F>(self, F) -> Self where F: core::ops::function::Fn(&gpui_component::diff::DiffTextPosition, &gpui::interactive::ClickEvent, &mut gpui::window::Window, &mut gpui::app::App) -> bool + 'static
3813 pub fn gpui_component::diff::Diff::on_text_hover<F>(self, F) -> Self where F: core::ops::function::Fn(core::option::Option<&gpui_component::diff::DiffTextPosition>, gpui::platform::keystroke::Modifiers, &mut gpui::window::Window, &mut gpui::app::App) + 'static
3815 pub fn gpui_component::diff::Diff::split_ratio(self, f32) -> Self
3816 pub fn gpui_component::diff::Diff::sticky_header(self, bool) -> Self
3817 pub fn gpui_component::diff::Diff::text_cursor(self, gpui::platform::CursorStyle) -> Self
3818 pub fn gpui_component::diff::DiffFile::excerpts<'a>(impl core::convert::Into<gpui_shared_string::SharedString>, impl core::iter::traits::collect::IntoIterator<Item = (usize, &'a str)>) -> Self
3820 pub fn gpui_component::diff::DiffSpanHighlight::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
3824 pub fn gpui_component::diff::DiffSpanHighlight::clone(&self) -> gpui_component::diff::DiffSpanHighlight
3825 pub fn gpui_component::diff::DiffSpanHighlight::clone_into(&self, &mut T)
3832 pub fn gpui_component::diff::DiffSpanHighlight::to_owned(&self) -> T
3833 pub fn gpui_component::diff::DiffSpanHighlight::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
3836 pub fn gpui_component::diff::DiffSpanHighlight::vzip(self) -> V
3840 pub fn gpui_component::diff::DiffState::has_line(&self, &gpui_component::diff::DiffLinePosition) -> bool
3841 pub fn gpui_component::diff::DiffState::set_all_files_collapsed(&mut self, bool, &mut gpui::app::context::Context<'_, Self>)
3842 pub fn gpui_component::diff::DiffState::set_files_collapsed(&mut self, impl core::iter::traits::collect::IntoIterator<Item = gpui_shared_string::SharedString>, bool, &mut gpui::app::context::Context<'_, Self>)
3843 pub fn gpui_component::diff::DiffTextPosition::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
3846 pub fn gpui_component::diff::DiffTextPosition::clone(&self) -> gpui_component::diff::DiffTextPosition
3847 pub fn gpui_component::diff::DiffTextPosition::clone_into(&self, &mut T)
3848 pub fn gpui_component::diff::DiffTextPosition::eq(&self, &gpui_component::diff::DiffTextPosition) -> bool
3849 pub fn gpui_component::diff::DiffTextPosition::equivalent(&self, &K) -> bool
3850 pub fn gpui_component::diff::DiffTextPosition::equivalent(&self, &K) -> bool
3851 pub fn gpui_component::diff::DiffTextPosition::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
3857 pub fn gpui_component::diff::DiffTextPosition::to_owned(&self) -> T
3858 pub fn gpui_component::diff::DiffTextPosition::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
3861 pub fn gpui_component::diff::DiffTextPosition::vzip(self) -> V
3864 pub fn gpui_component::dock::DockSkin::is_split_divider_line_visible(&self) -> bool
3866 pub fn gpui_component::dock::DockSkin::set_split_divider_line_visible(&self, bool, &mut gpui::app::App)
3867 pub fn gpui_component::highlighter::SyntaxHighlighter::drop(&mut self)
3868 pub fn gpui_component::input::GutterStyle::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
3873 pub fn gpui_component::input::GutterStyle::clone_into(&self, &mut T)
3883 pub fn gpui_component::input::GutterStyle::to_owned(&self) -> T
3884 pub fn gpui_component::input::GutterStyle::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
3887 pub fn gpui_component::input::GutterStyle::vzip(self) -> V
3893 pub fn gpui_component::input::Input::list<D: gpui_component::list::ListDelegate>(self, &gpui::app::entity_map::Entity<gpui_component::list::ListState<D>>) -> Self
3894 pub fn gpui_component::input::NumberInput::stepper(self, bool) -> Self
3895 pub fn gpui_component::input::ReplaceAll::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
3896 pub fn gpui_component::input::ReplaceAll::action_json_schema(&mut schemars::generate::SchemaGenerator) -> core::option::Option<schemars::schema::Schema>
3899 pub fn gpui_component::input::ReplaceAll::boxed_clone(&self) -> alloc::boxed::Box<dyn gpui::action::Action>
3900 pub fn gpui_component::input::ReplaceAll::build(serde_json::value::Value) -> anyhow::Result<alloc::boxed::Box<dyn gpui::action::Action>>
3901 pub fn gpui_component::input::ReplaceAll::clone(&self) -> gpui_component::input::ReplaceAll
3902 pub fn gpui_component::input::ReplaceAll::clone_into(&self, &mut T)
3903 pub fn gpui_component::input::ReplaceAll::default() -> gpui_component::input::ReplaceAll
3904 pub fn gpui_component::input::ReplaceAll::deprecated_aliases() -> &'static [&'static str]
3905 pub fn gpui_component::input::ReplaceAll::deprecation_message() -> core::option::Option<&'static str>
3906 pub fn gpui_component::input::ReplaceAll::documentation() -> core::option::Option<&'static str>
3907 pub fn gpui_component::input::ReplaceAll::eq(&self, &gpui_component::input::ReplaceAll) -> bool
3908 pub fn gpui_component::input::ReplaceAll::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
3911 pub fn gpui_component::input::ReplaceAll::name(&self) -> &'static str
3912 pub fn gpui_component::input::ReplaceAll::name_for_type() -> &'static str where Self: core::marker::Sized
3913 pub fn gpui_component::input::ReplaceAll::partial_eq(&self, &dyn gpui::action::Action) -> bool
3914 pub fn gpui_component::input::ReplaceAll::to_owned(&self) -> T
3915 pub fn gpui_component::input::ReplaceAll::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
3918 pub fn gpui_component::input::ReplaceAll::vzip(self) -> V
3919 pub fn gpui_component::input::ReplaceNext::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
3920 pub fn gpui_component::input::ReplaceNext::action_json_schema(&mut schemars::generate::SchemaGenerator) -> core::option::Option<schemars::schema::Schema>
3923 pub fn gpui_component::input::ReplaceNext::boxed_clone(&self) -> alloc::boxed::Box<dyn gpui::action::Action>
3924 pub fn gpui_component::input::ReplaceNext::build(serde_json::value::Value) -> anyhow::Result<alloc::boxed::Box<dyn gpui::action::Action>>
3925 pub fn gpui_component::input::ReplaceNext::clone(&self) -> gpui_component::input::ReplaceNext
3926 pub fn gpui_component::input::ReplaceNext::clone_into(&self, &mut T)
3927 pub fn gpui_component::input::ReplaceNext::default() -> gpui_component::input::ReplaceNext
3928 pub fn gpui_component::input::ReplaceNext::deprecated_aliases() -> &'static [&'static str]
3929 pub fn gpui_component::input::ReplaceNext::deprecation_message() -> core::option::Option<&'static str>
3930 pub fn gpui_component::input::ReplaceNext::documentation() -> core::option::Option<&'static str>
3931 pub fn gpui_component::input::ReplaceNext::eq(&self, &gpui_component::input::ReplaceNext) -> bool
3932 pub fn gpui_component::input::ReplaceNext::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
3935 pub fn gpui_component::input::ReplaceNext::name(&self) -> &'static str
3936 pub fn gpui_component::input::ReplaceNext::name_for_type() -> &'static str where Self: core::marker::Sized
3937 pub fn gpui_component::input::ReplaceNext::partial_eq(&self, &dyn gpui::action::Action) -> bool
3938 pub fn gpui_component::input::ReplaceNext::to_owned(&self) -> T
3939 pub fn gpui_component::input::ReplaceNext::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
3942 pub fn gpui_component::input::ReplaceNext::vzip(self) -> V
3943 pub fn gpui_component::input::default_context_menu(gpui_component::native_menu::NativeMenu, gpui_base::input::base::InputContextMenuCapabilities) -> gpui_component::native_menu::NativeMenu
3944 pub fn gpui_component::input::spelling_context_menu(gpui_component::native_menu::NativeMenu, core::option::Option<&gpui_base::input::spelling::Misspelling>) -> gpui_component::native_menu::NativeMenu
3945 pub fn gpui_component::kbd::Kbd::label(impl core::convert::Into<gpui_shared_string::SharedString>) -> Self
3946 pub fn gpui_component::label::Label::id(self, impl core::convert::Into<gpui::window::ElementId>) -> Self
3947 pub fn gpui_component::live_region::LiveRegion::a11y_role(&self) -> core::option::Option<accesskit::Role>
3951 pub fn gpui_component::live_region::LiveRegion::button_text_size(self, gpui_component::Size) -> T
3952 pub fn gpui_component::live_region::LiveRegion::focus_ring_style(self, &gpui::window::Window, &gpui::app::App) -> T where T: gpui::element::ParentElement
3955 pub fn gpui_component::live_region::LiveRegion::input_h(self, gpui_component::Size) -> T
3956 pub fn gpui_component::live_region::LiveRegion::input_pl(self, gpui_component::Size) -> T
3957 pub fn gpui_component::live_region::LiveRegion::input_pr(self, gpui_component::Size) -> T
3958 pub fn gpui_component::live_region::LiveRegion::input_px(self, gpui_component::Size) -> T
3959 pub fn gpui_component::live_region::LiveRegion::input_py(self, gpui_component::Size) -> T
3960 pub fn gpui_component::live_region::LiveRegion::input_size(self, gpui_component::Size) -> T
3961 pub fn gpui_component::live_region::LiveRegion::input_text_size(self, gpui_component::Size) -> T
3963 pub fn gpui_component::live_region::LiveRegion::into_element(self) -> <T as gpui::element::IntoElement>::Element
3964 pub fn gpui_component::live_region::LiveRegion::list_px(self, gpui_component::Size) -> T
3965 pub fn gpui_component::live_region::LiveRegion::list_py(self, gpui_component::Size) -> T
3966 pub fn gpui_component::live_region::LiveRegion::list_size(self, gpui_component::Size) -> T
3969 pub fn gpui_component::live_region::LiveRegion::popover_style(self, &gpui::app::App) -> T
3972 pub fn gpui_component::live_region::LiveRegion::rounded_full_style(self, &gpui::app::App) -> Self
3973 pub fn gpui_component::live_region::LiveRegion::size_with(self, gpui_component::Size) -> T
3976 pub fn gpui_component::live_region::LiveRegion::table_cell_size(self, gpui_component::Size) -> T
3977 pub fn gpui_component::live_region::LiveRegion::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
3980 pub fn gpui_component::live_region::LiveRegion::vzip(self) -> V
3981 pub fn gpui_component::live_region::LiveRegion::write_a11y_info(&self, &mut accesskit::Node)
3982 pub fn gpui_component::menu::PopupMenu::accessibility_label(self, impl core::convert::Into<gpui_shared_string::SharedString>) -> Self
3983 pub fn gpui_component::menu::PopupMenuItem::accessibility_label(self, impl core::convert::Into<gpui_shared_string::SharedString>) -> Self
3984 pub fn gpui_component::menu::PopupMenuItem::danger(self) -> Self
3985 pub fn gpui_component::menu::ShowContextMenu::__clone_box(&self, dyn_clone::sealed::Private) -> *mut ()
3986 pub fn gpui_component::menu::ShowContextMenu::action_json_schema(&mut schemars::generate::SchemaGenerator) -> core::option::Option<schemars::schema::Schema>
3989 pub fn gpui_component::menu::ShowContextMenu::boxed_clone(&self) -> alloc::boxed::Box<dyn gpui::action::Action>
3990 pub fn gpui_component::menu::ShowContextMenu::build(serde_json::value::Value) -> anyhow::Result<alloc::boxed::Box<dyn gpui::action::Action>>
3991 pub fn gpui_component::menu::ShowContextMenu::clone(&self) -> gpui_component::menu::ShowContextMenu
3992 pub fn gpui_component::menu::ShowContextMenu::clone_into(&self, &mut T)
3993 pub fn gpui_component::menu::ShowContextMenu::default() -> gpui_component::menu::ShowContextMenu
3994 pub fn gpui_component::menu::ShowContextMenu::deprecated_aliases() -> &'static [&'static str]
3995 pub fn gpui_component::menu::ShowContextMenu::deprecation_message() -> core::option::Option<&'static str>
3996 pub fn gpui_component::menu::ShowContextMenu::documentation() -> core::option::Option<&'static str>
3997 pub fn gpui_component::menu::ShowContextMenu::eq(&self, &gpui_component::menu::ShowContextMenu) -> bool
3998 pub fn gpui_component::menu::ShowContextMenu::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
4001 pub fn gpui_component::menu::ShowContextMenu::name(&self) -> &'static str
4002 pub fn gpui_component::menu::ShowContextMenu::name_for_type() -> &'static str where Self: core::marker::Sized
4003 pub fn gpui_component::menu::ShowContextMenu::partial_eq(&self, &dyn gpui::action::Action) -> bool
4004 pub fn gpui_component::menu::ShowContextMenu::to_owned(&self) -> T
4005 pub fn gpui_component::menu::ShowContextMenu::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
4008 pub fn gpui_component::menu::ShowContextMenu::vzip(self) -> V
4009 pub fn gpui_component::message_scroller::MessageScrollerState::scroll_to_offset(&mut self, gpui::elements::list::ListOffset, &mut gpui::app::context::Context<'_, Self>) -> bool
4010 pub fn gpui_component::message_scroller::MessageScrollerState::with_uniform_item_height(self, gpui::geometry::Pixels) -> Self
4011 pub fn gpui_component::popover::Popover::boundary(self, gpui::geometry::Bounds<gpui::geometry::Pixels>) -> Self
4012 pub fn gpui_component::searchable_list::SearchableListItem::render_highlighted(&self, &str, &mut gpui::window::Window, &mut gpui::app::App) -> impl gpui::element::IntoElement
4013 pub fn gpui_component::select::Select<D>::highlight_matches(self, bool) -> Self
4014 pub fn gpui_component::select::SelectItem::render_highlighted(&self, &str, &mut gpui::window::Window, &mut gpui::app::App) -> impl gpui::element::IntoElement
4015 pub fn gpui_component::setting::SelectIndex::eq(&self, &gpui_component::setting::SelectIndex) -> bool
4016 pub fn gpui_component::setting::SelectIndex::equivalent(&self, &K) -> bool
4017 pub fn gpui_component::setting::SelectIndex::equivalent(&self, &K) -> bool
4018 pub fn gpui_component::setting::SelectIndex::fmt(&self, &mut core::fmt::Formatter<'_>) -> core::fmt::Result
4026 pub fn gpui_component::setting::SettingSection::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
4029 pub fn gpui_component::setting::SettingSection::vzip(self) -> V
4034 pub fn gpui_component::setting::SettingsState::focus_handle(&self, &gpui::app::App) -> gpui::window::FocusHandle
4041 pub fn gpui_component::setting::SettingsState::try_from(U) -> core::result::Result<T, <T as core::convert::TryFrom<U>>::Error>
4044 pub fn gpui_component::setting::SettingsState::vzip(self) -> V
4046 pub fn gpui_component::slider::Slider::tab_index(self, isize) -> Self
4047 pub fn gpui_component::slider::Slider::tab_stop(self, bool) -> Self
4048 pub fn gpui_component::switch::Switch::label_side(self, gpui_base::geometry::Side) -> Self
4049 pub fn gpui_component::tab::Tab::track_focus(self, &gpui::window::FocusHandle) -> Self
4057 pub gpui_component::ThemeColor::list_highlight_foreground: gpui::color::Hsla
4058 pub gpui_component::ThemeConfigColors::list_highlight_foreground: core::option::Option<gpui_shared_string::SharedString>
4059 pub gpui_component::ThemeLoadError::message: gpui_shared_string::SharedString
4060 pub gpui_component::ThemeLoadError::path: std::path::PathBuf
4061 pub gpui_component::ThemeTokens::list_highlight_foreground: gpui_component::ThemeToken
4066 pub gpui_component::menu::PopupMenuItem::ElementItem::accessibility_label: core::option::Option<gpui_shared_string::SharedString>
4067 pub gpui_component::menu::PopupMenuItem::Item::danger: bool
4068 pub gpui_component::theme::ThemeColor::list_highlight_foreground: gpui::color::Hsla
4069 pub gpui_component::theme::ThemeConfigColors::list_highlight_foreground: core::option::Option<gpui_shared_string::SharedString>
4070 pub gpui_component::theme::ThemeLoadError::message: gpui_shared_string::SharedString
4071 pub gpui_component::theme::ThemeLoadError::path: std::path::PathBuf
4072 pub gpui_component::theme::ThemeTokens::list_highlight_foreground: gpui_component::ThemeToken
4083 pub type gpui_component::ThemeLoadError::Error = <U as core::convert::TryFrom<T>>::Error
4084 pub type gpui_component::ThemeLoadError::Error = <U as core::convert::TryFrom<T>>::Error
4085 pub type gpui_component::ThemeLoadError::Error = never
4086 pub type gpui_component::ThemeLoadError::Error = never
4087 pub type gpui_component::ThemeLoadError::Init = T
4088 pub type gpui_component::ThemeLoadError::Init = T
4089 pub type gpui_component::ThemeLoadError::Output = T
4090 pub type gpui_component::ThemeLoadError::Output = T
4091 pub type gpui_component::ThemeLoadError::Owned = T
4092 pub type gpui_component::ThemeLoadError::Owned = T
4093 pub type gpui_component::diff::DiffSpanHighlight::Error = <U as core::convert::TryFrom<T>>::Error
4094 pub type gpui_component::diff::DiffSpanHighlight::Error = never
4095 pub type gpui_component::diff::DiffSpanHighlight::Init = T
4096 pub type gpui_component::diff::DiffSpanHighlight::Output = T
4097 pub type gpui_component::diff::DiffSpanHighlight::Owned = T
4098 pub type gpui_component::diff::DiffTextPosition::Error = <U as core::convert::TryFrom<T>>::Error
4099 pub type gpui_component::diff::DiffTextPosition::Error = never
4100 pub type gpui_component::diff::DiffTextPosition::Init = T
4101 pub type gpui_component::diff::DiffTextPosition::Output = T
4102 pub type gpui_component::diff::DiffTextPosition::Owned = T
4103 pub type gpui_component::input::GutterStyle::Error = <U as core::convert::TryFrom<T>>::Error
4104 pub type gpui_component::input::GutterStyle::Error = never
4105 pub type gpui_component::input::GutterStyle::Init = T
4106 pub type gpui_component::input::GutterStyle::Output = T
4107 pub type gpui_component::input::GutterStyle::Owned = T
4108 pub type gpui_component::input::ReplaceAll::Error = <U as core::convert::TryFrom<T>>::Error
4109 pub type gpui_component::input::ReplaceAll::Error = never
4110 pub type gpui_component::input::ReplaceAll::Init = T
4111 pub type gpui_component::input::ReplaceAll::Output = T
4112 pub type gpui_component::input::ReplaceAll::Owned = T
4113 pub type gpui_component::input::ReplaceNext::Error = <U as core::convert::TryFrom<T>>::Error
4114 pub type gpui_component::input::ReplaceNext::Error = never
4115 pub type gpui_component::input::ReplaceNext::Init = T
4116 pub type gpui_component::input::ReplaceNext::Output = T
4117 pub type gpui_component::input::ReplaceNext::Owned = T
4118 pub type gpui_component::live_region::LiveRegion::Element = T
4119 pub type gpui_component::live_region::LiveRegion::Error = <U as core::convert::TryFrom<T>>::Error
4120 pub type gpui_component::live_region::LiveRegion::Error = never
4121 pub type gpui_component::live_region::LiveRegion::Init = T
4122 pub type gpui_component::live_region::LiveRegion::Output = T
4125 pub type gpui_component::menu::ShowContextMenu::Error = <U as core::convert::TryFrom<T>>::Error
4126 pub type gpui_component::menu::ShowContextMenu::Error = never
4127 pub type gpui_component::menu::ShowContextMenu::Init = T
4128 pub type gpui_component::menu::ShowContextMenu::Output = T
4129 pub type gpui_component::menu::ShowContextMenu::Owned = T
4130 pub type gpui_component::setting::SettingSection::Error = <U as core::convert::TryFrom<T>>::Error
4131 pub type gpui_component::setting::SettingSection::Error = never
4132 pub type gpui_component::setting::SettingSection::Init = T
4133 pub type gpui_component::setting::SettingSection::Output = T
4134 pub type gpui_component::setting::SettingsState::Error = <U as core::convert::TryFrom<T>>::Error
4135 pub type gpui_component::setting::SettingsState::Error = never
4136 pub type gpui_component::setting::SettingsState::Init = T
4137 pub type gpui_component::setting::SettingsState::Output = T
4138 pub unsafe fn gpui_component::ThemeLoadError::clone_to_uninit(&self, *mut u8)
4139 pub unsafe fn gpui_component::ThemeLoadError::clone_to_uninit(&self, *mut u8)
4140 pub unsafe fn gpui_component::ThemeLoadError::deref<'a>(usize) -> &'a T
4141 pub unsafe fn gpui_component::ThemeLoadError::deref<'a>(usize) -> &'a T
4142 pub unsafe fn gpui_component::ThemeLoadError::deref_mut<'a>(usize) -> &'a mut T
4143 pub unsafe fn gpui_component::ThemeLoadError::deref_mut<'a>(usize) -> &'a mut T
4144 pub unsafe fn gpui_component::ThemeLoadError::drop(usize)
4145 pub unsafe fn gpui_component::ThemeLoadError::drop(usize)
4146 pub unsafe fn gpui_component::ThemeLoadError::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
4147 pub unsafe fn gpui_component::ThemeLoadError::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
4148 pub unsafe fn gpui_component::diff::DiffSpanHighlight::clone_to_uninit(&self, *mut u8)
4149 pub unsafe fn gpui_component::diff::DiffSpanHighlight::deref<'a>(usize) -> &'a T
4150 pub unsafe fn gpui_component::diff::DiffSpanHighlight::deref_mut<'a>(usize) -> &'a mut T
4151 pub unsafe fn gpui_component::diff::DiffSpanHighlight::drop(usize)
4152 pub unsafe fn gpui_component::diff::DiffSpanHighlight::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
4153 pub unsafe fn gpui_component::diff::DiffTextPosition::clone_to_uninit(&self, *mut u8)
4154 pub unsafe fn gpui_component::diff::DiffTextPosition::deref<'a>(usize) -> &'a T
4155 pub unsafe fn gpui_component::diff::DiffTextPosition::deref_mut<'a>(usize) -> &'a mut T
4156 pub unsafe fn gpui_component::diff::DiffTextPosition::drop(usize)
4157 pub unsafe fn gpui_component::diff::DiffTextPosition::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
4158 pub unsafe fn gpui_component::input::GutterStyle::clone_to_uninit(&self, *mut u8)
4159 pub unsafe fn gpui_component::input::GutterStyle::deref<'a>(usize) -> &'a T
4160 pub unsafe fn gpui_component::input::GutterStyle::deref_mut<'a>(usize) -> &'a mut T
4161 pub unsafe fn gpui_component::input::GutterStyle::drop(usize)
4162 pub unsafe fn gpui_component::input::GutterStyle::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
4163 pub unsafe fn gpui_component::input::ReplaceAll::clone_to_uninit(&self, *mut u8)
4164 pub unsafe fn gpui_component::input::ReplaceAll::deref<'a>(usize) -> &'a T
4165 pub unsafe fn gpui_component::input::ReplaceAll::deref_mut<'a>(usize) -> &'a mut T
4166 pub unsafe fn gpui_component::input::ReplaceAll::drop(usize)
4167 pub unsafe fn gpui_component::input::ReplaceAll::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
4168 pub unsafe fn gpui_component::input::ReplaceNext::clone_to_uninit(&self, *mut u8)
4169 pub unsafe fn gpui_component::input::ReplaceNext::deref<'a>(usize) -> &'a T
4170 pub unsafe fn gpui_component::input::ReplaceNext::deref_mut<'a>(usize) -> &'a mut T
4171 pub unsafe fn gpui_component::input::ReplaceNext::drop(usize)
4172 pub unsafe fn gpui_component::input::ReplaceNext::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
4173 pub unsafe fn gpui_component::live_region::LiveRegion::deref<'a>(usize) -> &'a T
4174 pub unsafe fn gpui_component::live_region::LiveRegion::deref_mut<'a>(usize) -> &'a mut T
4175 pub unsafe fn gpui_component::live_region::LiveRegion::drop(usize)
4176 pub unsafe fn gpui_component::live_region::LiveRegion::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
4177 pub unsafe fn gpui_component::menu::ShowContextMenu::clone_to_uninit(&self, *mut u8)
4178 pub unsafe fn gpui_component::menu::ShowContextMenu::deref<'a>(usize) -> &'a T
4179 pub unsafe fn gpui_component::menu::ShowContextMenu::deref_mut<'a>(usize) -> &'a mut T
4180 pub unsafe fn gpui_component::menu::ShowContextMenu::drop(usize)
4181 pub unsafe fn gpui_component::menu::ShowContextMenu::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
4182 pub unsafe fn gpui_component::setting::SettingSection::deref<'a>(usize) -> &'a T
4183 pub unsafe fn gpui_component::setting::SettingSection::deref_mut<'a>(usize) -> &'a mut T
4184 pub unsafe fn gpui_component::setting::SettingSection::drop(usize)
4185 pub unsafe fn gpui_component::setting::SettingSection::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
4186 pub unsafe fn gpui_component::setting::SettingsState::deref<'a>(usize) -> &'a T
4187 pub unsafe fn gpui_component::setting::SettingsState::deref_mut<'a>(usize) -> &'a mut T
4188 pub unsafe fn gpui_component::setting::SettingsState::drop(usize)
4189 pub unsafe fn gpui_component::setting::SettingsState::init(<T as crossbeam_epoch::atomic::Pointable>::Init) -> usize
````

</details>

<details><summary>Component removals (8)</summary>

````text
4209 impl core::marker::Freeze for gpui_component::highlighter::SyntaxHighlighter
4212 impl<E> core::marker::Send for gpui_component::sidebar::SidebarGroup<E> where alloc::vec::Vec<E>: core::marker::Send
4213 impl<E> core::marker::Sync for gpui_component::sidebar::SidebarGroup<E> where alloc::vec::Vec<E>: core::marker::Sync
4214 impl<E> core::panic::unwind_safe::RefUnwindSafe for gpui_component::sidebar::SidebarGroup<E> where alloc::vec::Vec<E>: core::panic::unwind_safe::RefUnwindSafe
4215 impl<E> core::panic::unwind_safe::UnwindSafe for gpui_component::sidebar::SidebarGroup<E> where alloc::vec::Vec<E>: core::panic::unwind_safe::UnwindSafe
4216 impl<T, X, Y> core::marker::Freeze for gpui_component::chart::CandlestickChart<T, X, Y> where alloc::vec::Vec<T>: core::marker::Freeze, core::option::Option<alloc::rc::Rc<dyn core::ops::function::Fn(&T) -> X>>: core::marker::Freeze, core::option::Option<alloc::rc::Rc<dyn core::ops::function::Fn(&T) -> Y>>: core::marker::Freeze + core::marker::Freeze + core::marker::Freeze + core::marker::Freeze, TooltipContent<T>: core::marker::Freeze
4217 impl<T, X, Y> core::marker::Unpin for gpui_component::chart::CandlestickChart<T, X, Y> where alloc::vec::Vec<T>: core::marker::Unpin, core::option::Option<alloc::rc::Rc<dyn core::ops::function::Fn(&T) -> X>>: core::marker::Unpin, core::option::Option<alloc::rc::Rc<dyn core::ops::function::Fn(&T) -> Y>>: core::marker::Unpin + core::marker::Unpin + core::marker::Unpin + core::marker::Unpin, TooltipContent<T>: core::marker::Unpin
4218 impl<T, X, Y> core::marker::UnsafeUnpin for gpui_component::chart::CandlestickChart<T, X, Y> where alloc::vec::Vec<T>: core::marker::UnsafeUnpin, core::option::Option<alloc::rc::Rc<dyn core::ops::function::Fn(&T) -> X>>: core::marker::UnsafeUnpin, core::option::Option<alloc::rc::Rc<dyn core::ops::function::Fn(&T) -> Y>>: core::marker::UnsafeUnpin + core::marker::UnsafeUnpin + core::marker::UnsafeUnpin + core::marker::UnsafeUnpin, TooltipContent<T>: core::marker::UnsafeUnpin
````

</details>

### For review

[RustUI re-exports the entire Component crate](../../../../crates/rustui/src/lib.rs#L78-L80). Component records below use that crate route or, for the external string receivers, the public extension trait. Base records are listed when a specific public Component alias, module re-export, callback parameter or associated type exposes the same Base item or receiver. Input state routes specialize [EditorState](../../../../crates/rustui-gpui-base/src/input/editor/mod.rs#L105), [InputState](../../../../crates/rustui-gpui-base/src/input/input/mod.rs#L10) or [TextareaState](../../../../crates/rustui-gpui-base/src/input/textarea/mod.rs#L10). For the extras, see the [mode trait and associated type](../../../../crates/rustui-gpui-base/src/input/base/kind.rs#L193-L211), the [EditorMode assignment](../../../../crates/rustui-gpui-base/src/input/editor/mod.rs#L107-L111) and the [InputMode and TextareaMode assignments](../../../../crates/rustui-gpui-base/src/input/base/kind.rs#L398-L416). A path to a receiver is a review lead for its methods and traits. This is a reachability screen. Reviewers still need to check the effect on callers. Removed records refer to the corresponding historical item through the listed surface.

| Snapshot | RustUI path or receiver route | Source for route | Items | Report lines |
|---|---|---|---:|---|
| Base | `rustui::gpui_component::ElementExt::keep_text_selection` | [Component export or signature](../../../../crates/rustui-gpui-component/src/element_ext.rs#L3) | 1 | 1416 |
| Base | `rustui::gpui_component::Root` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 683 |
| Base | `rustui::gpui_component::Root::border_e` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1827 |
| Base | `rustui::gpui_component::Root::border_s` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1828 |
| Base | `rustui::gpui_component::Root::flex_row_dir` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1829 |
| Base | `rustui::gpui_component::Root::inset_e` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1830 |
| Base | `rustui::gpui_component::Root::inset_s` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1831 |
| Base | `rustui::gpui_component::Root::justify_flex_end` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1832 |
| Base | `rustui::gpui_component::Root::justify_flex_start` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1833 |
| Base | `rustui::gpui_component::Root::me` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1834 |
| Base | `rustui::gpui_component::Root::ms` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1835 |
| Base | `rustui::gpui_component::Root::pe` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1836 |
| Base | `rustui::gpui_component::Root::ps` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1837 |
| Base | `rustui::gpui_component::Root::rounded_e` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1838 |
| Base | `rustui::gpui_component::Root::rounded_s` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1839 |
| Base | `rustui::gpui_component::Root::text_end` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1840 |
| Base | `rustui::gpui_component::Root::text_start` | [Component export or signature](../../../../crates/rustui-gpui-component/src/lib.rs#L103) | 1 | 1841 |
| Base | `rustui::gpui_component::VirtualList` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 3 | 622, 709, 3048 |
| Base | `rustui::gpui_component::VirtualList::border_e` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2286 |
| Base | `rustui::gpui_component::VirtualList::border_s` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2287 |
| Base | `rustui::gpui_component::VirtualList::flex_row_dir` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2288 |
| Base | `rustui::gpui_component::VirtualList::inset_e` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2289 |
| Base | `rustui::gpui_component::VirtualList::inset_s` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2290 |
| Base | `rustui::gpui_component::VirtualList::justify_flex_end` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2291 |
| Base | `rustui::gpui_component::VirtualList::justify_flex_start` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2292 |
| Base | `rustui::gpui_component::VirtualList::me` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2293 |
| Base | `rustui::gpui_component::VirtualList::ms` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2294 |
| Base | `rustui::gpui_component::VirtualList::pe` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2295 |
| Base | `rustui::gpui_component::VirtualList::ps` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2296 |
| Base | `rustui::gpui_component::VirtualList::rounded_e` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2297 |
| Base | `rustui::gpui_component::VirtualList::rounded_s` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2298 |
| Base | `rustui::gpui_component::VirtualList::text_end` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2299 |
| Base | `rustui::gpui_component::VirtualList::text_start` | [Component export or signature](../../../../crates/rustui-gpui-component/src/virtual_list.rs#L1) | 1 | 2300 |
| Base | `rustui::gpui_component::calendar::CalendarState` | [Component export or signature](../../../../crates/rustui-gpui-component/src/time/calendar.rs#L11) | 3 | 100, 304, 3021 |
| Base | `rustui::gpui_component::calendar::CalendarState::handle_key` | [Component export or signature](../../../../crates/rustui-gpui-component/src/time/calendar.rs#L11) | 1 | 1179 |
| Base | `rustui::gpui_component::calendar::Date` | [Component export or signature](../../../../crates/rustui-gpui-component/src/time/calendar.rs#L11) | 4 | 150, 153, 3019–3020 |
| Base | `rustui::gpui_component::calendar::Date::Range` | [Component export or signature](../../../../crates/rustui-gpui-component/src/time/calendar.rs#L11) | 2 | 2800, 3141 |
| Base | `rustui::gpui_component::calendar::Date::Single` | [Component export or signature](../../../../crates/rustui-gpui-component/src/time/calendar.rs#L11) | 2 | 2801, 3142 |
| Base | `rustui::gpui_component::calendar::Date::from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/time/calendar.rs#L11) | 4 | 1276–1277, 3104–3105 |
| Base | `rustui::gpui_component::calendar::Matcher` | [Component export or signature](../../../../crates/rustui-gpui-component/src/time/calendar.rs#L11) | 2 | 322, 3058 |
| Base | `rustui::gpui_component::calendar::Matcher::Custom` | [Component export or signature](../../../../crates/rustui-gpui-component/src/time/calendar.rs#L11) | 2 | 2804, 3143 |
| Base | `rustui::gpui_component::dock::DockPlacement::physical` | [Component export or signature](../../../../crates/rustui-gpui-component/src/dock/mod.rs#L50-L56) | 1 | 2302 |
| Base | `rustui::gpui_component::grid_layout::GridItem` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 661–662 |
| Base | `rustui::gpui_component::grid_layout::GridItem::border_e` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1417–1418 |
| Base | `rustui::gpui_component::grid_layout::GridItem::border_s` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1419–1420 |
| Base | `rustui::gpui_component::grid_layout::GridItem::flex_row_dir` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1421–1422 |
| Base | `rustui::gpui_component::grid_layout::GridItem::inset_e` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1423–1424 |
| Base | `rustui::gpui_component::grid_layout::GridItem::inset_s` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1425–1426 |
| Base | `rustui::gpui_component::grid_layout::GridItem::justify_flex_end` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1427–1428 |
| Base | `rustui::gpui_component::grid_layout::GridItem::justify_flex_start` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1429–1430 |
| Base | `rustui::gpui_component::grid_layout::GridItem::keep_text_selection` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1431–1432 |
| Base | `rustui::gpui_component::grid_layout::GridItem::me` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1433–1434 |
| Base | `rustui::gpui_component::grid_layout::GridItem::ms` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1435–1436 |
| Base | `rustui::gpui_component::grid_layout::GridItem::pe` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1437–1438 |
| Base | `rustui::gpui_component::grid_layout::GridItem::ps` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1439–1440 |
| Base | `rustui::gpui_component::grid_layout::GridItem::rounded_e` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1441–1442 |
| Base | `rustui::gpui_component::grid_layout::GridItem::rounded_s` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1443–1444 |
| Base | `rustui::gpui_component::grid_layout::GridItem::text_end` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1445–1446 |
| Base | `rustui::gpui_component::grid_layout::GridItem::text_start` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1447–1448 |
| Base | `rustui::gpui_component::grid_layout::GridLayout` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 663–664 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::border_e` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1449–1450 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::border_s` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1451–1452 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::flex_row_dir` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1453–1454 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::inset_e` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1455–1456 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::inset_s` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1457–1458 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::justify_flex_end` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1459–1460 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::justify_flex_start` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1461–1462 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::me` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1463–1464 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::ms` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1465–1466 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::pe` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1467–1468 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::ps` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1469–1470 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::rounded_e` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1471–1472 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::rounded_s` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1473–1474 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::text_end` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1475–1476 |
| Base | `rustui::gpui_component::grid_layout::GridLayout::text_start` | [Component export or signature](../../../../crates/rustui-gpui-component/src/grid_layout.rs#L14) | 2 | 1477–1478 |
| Base | `rustui::gpui_component::input::CorrectSpelling` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 37 | 117, 131, 140, 185, 200, 215, 228, 244, 260, 275, 289, 300, 316, 328, 337, 374, 392, 410, 428, 446, 463, 480, 498, 516, 532, 549, 567, 583, 600, 726, 738, 745, 763, 781, 799, 817, 2834 |
| Base | `rustui::gpui_component::input::CorrectSpelling::ALIGN` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 836 |
| Base | `rustui::gpui_component::input::CorrectSpelling::Error` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 2 | 2874–2875 |
| Base | `rustui::gpui_component::input::CorrectSpelling::Init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2876 |
| Base | `rustui::gpui_component::input::CorrectSpelling::Owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2877 |
| Base | `rustui::gpui_component::input::CorrectSpelling::__clone_box` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2303 |
| Base | `rustui::gpui_component::input::CorrectSpelling::action_json_schema` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2304 |
| Base | `rustui::gpui_component::input::CorrectSpelling::borrow` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2305 |
| Base | `rustui::gpui_component::input::CorrectSpelling::borrow_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2306 |
| Base | `rustui::gpui_component::input::CorrectSpelling::boxed_clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2307 |
| Base | `rustui::gpui_component::input::CorrectSpelling::build` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2308 |
| Base | `rustui::gpui_component::input::CorrectSpelling::clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2309 |
| Base | `rustui::gpui_component::input::CorrectSpelling::clone_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2310 |
| Base | `rustui::gpui_component::input::CorrectSpelling::clone_to_uninit` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2955 |
| Base | `rustui::gpui_component::input::CorrectSpelling::deprecated_aliases` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2311 |
| Base | `rustui::gpui_component::input::CorrectSpelling::deprecation_message` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2312 |
| Base | `rustui::gpui_component::input::CorrectSpelling::deref` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2956 |
| Base | `rustui::gpui_component::input::CorrectSpelling::deref_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2957 |
| Base | `rustui::gpui_component::input::CorrectSpelling::deserialize` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2313 |
| Base | `rustui::gpui_component::input::CorrectSpelling::documentation` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2314 |
| Base | `rustui::gpui_component::input::CorrectSpelling::drop` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2958 |
| Base | `rustui::gpui_component::input::CorrectSpelling::eq` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2315 |
| Base | `rustui::gpui_component::input::CorrectSpelling::equivalent` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 2 | 2316–2317 |
| Base | `rustui::gpui_component::input::CorrectSpelling::from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2318 |
| Base | `rustui::gpui_component::input::CorrectSpelling::init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2959 |
| Base | `rustui::gpui_component::input::CorrectSpelling::into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2319 |
| Base | `rustui::gpui_component::input::CorrectSpelling::name` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2320 |
| Base | `rustui::gpui_component::input::CorrectSpelling::name_for_type` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2321 |
| Base | `rustui::gpui_component::input::CorrectSpelling::partial_eq` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2322 |
| Base | `rustui::gpui_component::input::CorrectSpelling::replacement` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2818 |
| Base | `rustui::gpui_component::input::CorrectSpelling::to_owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2323 |
| Base | `rustui::gpui_component::input::CorrectSpelling::try_from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2324 |
| Base | `rustui::gpui_component::input::CorrectSpelling::try_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2325 |
| Base | `rustui::gpui_component::input::CorrectSpelling::type_id` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2326 |
| Base | `rustui::gpui_component::input::CorrectSpelling::vzip` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2327 |
| Base | `rustui::gpui_component::input::EditorState` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 13 | 308–309, 2381–2391 |
| Base | `rustui::gpui_component::input::EditorState or rustui::gpui_component::input::InputState or rustui::gpui_component::input::TextareaState` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 24 | 323–324, 2359–2380 |
| Base | `rustui::gpui_component::input::GutterColumn` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 36 | 94, 118, 132, 141, 164, 178, 186, 201, 216, 229, 245, 261, 276, 290, 329, 338, 375, 393, 411, 429, 447, 464, 481, 499, 517, 533, 550, 568, 584, 601, 727, 746, 764, 782, 800, 818 |
| Base | `rustui::gpui_component::input::GutterColumn::ALIGN` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 837 |
| Base | `rustui::gpui_component::input::GutterColumn::Decorations` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2819 |
| Base | `rustui::gpui_component::input::GutterColumn::Error` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 2 | 2878–2879 |
| Base | `rustui::gpui_component::input::GutterColumn::FoldIcons` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2820 |
| Base | `rustui::gpui_component::input::GutterColumn::Icons` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2821 |
| Base | `rustui::gpui_component::input::GutterColumn::Init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2880 |
| Base | `rustui::gpui_component::input::GutterColumn::LineNumbers` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2822 |
| Base | `rustui::gpui_component::input::GutterColumn::Owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2881 |
| Base | `rustui::gpui_component::input::GutterColumn::__clone_box` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2343 |
| Base | `rustui::gpui_component::input::GutterColumn::borrow` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2344 |
| Base | `rustui::gpui_component::input::GutterColumn::borrow_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2345 |
| Base | `rustui::gpui_component::input::GutterColumn::clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2346 |
| Base | `rustui::gpui_component::input::GutterColumn::clone_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2347 |
| Base | `rustui::gpui_component::input::GutterColumn::clone_to_uninit` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2960 |
| Base | `rustui::gpui_component::input::GutterColumn::deref` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2961 |
| Base | `rustui::gpui_component::input::GutterColumn::deref_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2962 |
| Base | `rustui::gpui_component::input::GutterColumn::drop` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2963 |
| Base | `rustui::gpui_component::input::GutterColumn::eq` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2348 |
| Base | `rustui::gpui_component::input::GutterColumn::equivalent` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 2 | 2349–2350 |
| Base | `rustui::gpui_component::input::GutterColumn::fmt` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2351 |
| Base | `rustui::gpui_component::input::GutterColumn::from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2352 |
| Base | `rustui::gpui_component::input::GutterColumn::init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2964 |
| Base | `rustui::gpui_component::input::GutterColumn::into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2353 |
| Base | `rustui::gpui_component::input::GutterColumn::to_owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2354 |
| Base | `rustui::gpui_component::input::GutterColumn::try_from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2355 |
| Base | `rustui::gpui_component::input::GutterColumn::try_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2356 |
| Base | `rustui::gpui_component::input::GutterColumn::type_id` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2357 |
| Base | `rustui::gpui_component::input::GutterColumn::vzip` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2358 |
| Base | `rustui::gpui_component::input::InputHit` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 36 | 98, 119, 133, 142, 165, 179, 187, 202, 217, 230, 246, 262, 277, 291, 330, 339, 376, 394, 412, 430, 448, 465, 482, 500, 518, 534, 551, 569, 585, 602, 728, 747, 765, 783, 801, 819 |
| Base | `rustui::gpui_component::input::InputHit::ALIGN` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 838 |
| Base | `rustui::gpui_component::input::InputHit::Error` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 2 | 2882–2883 |
| Base | `rustui::gpui_component::input::InputHit::Init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2884 |
| Base | `rustui::gpui_component::input::InputHit::Owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2885 |
| Base | `rustui::gpui_component::input::InputHit::__clone_box` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2399 |
| Base | `rustui::gpui_component::input::InputHit::area` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2824 |
| Base | `rustui::gpui_component::input::InputHit::borrow` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2400 |
| Base | `rustui::gpui_component::input::InputHit::borrow_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2401 |
| Base | `rustui::gpui_component::input::InputHit::clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2402 |
| Base | `rustui::gpui_component::input::InputHit::clone_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2403 |
| Base | `rustui::gpui_component::input::InputHit::clone_to_uninit` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2965 |
| Base | `rustui::gpui_component::input::InputHit::deref` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2966 |
| Base | `rustui::gpui_component::input::InputHit::deref_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2967 |
| Base | `rustui::gpui_component::input::InputHit::drop` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2968 |
| Base | `rustui::gpui_component::input::InputHit::eq` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2404 |
| Base | `rustui::gpui_component::input::InputHit::equivalent` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 2 | 2405–2406 |
| Base | `rustui::gpui_component::input::InputHit::fmt` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2407 |
| Base | `rustui::gpui_component::input::InputHit::from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2408 |
| Base | `rustui::gpui_component::input::InputHit::init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2969 |
| Base | `rustui::gpui_component::input::InputHit::into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2409 |
| Base | `rustui::gpui_component::input::InputHit::row` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2825 |
| Base | `rustui::gpui_component::input::InputHit::spacer` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2826 |
| Base | `rustui::gpui_component::input::InputHit::to_owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2410 |
| Base | `rustui::gpui_component::input::InputHit::try_from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2411 |
| Base | `rustui::gpui_component::input::InputHit::try_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2412 |
| Base | `rustui::gpui_component::input::InputHit::type_id` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2413 |
| Base | `rustui::gpui_component::input::InputHit::vzip` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2414 |
| Base | `rustui::gpui_component::input::InputHitArea` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 36 | 95, 120, 134, 143, 166, 180, 188, 203, 218, 231, 247, 263, 278, 292, 331, 340, 377, 395, 413, 431, 449, 466, 483, 501, 519, 535, 552, 570, 586, 603, 729, 748, 766, 784, 802, 820 |
| Base | `rustui::gpui_component::input::InputHitArea::ALIGN` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 839 |
| Base | `rustui::gpui_component::input::InputHitArea::Error` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 2 | 2886–2887 |
| Base | `rustui::gpui_component::input::InputHitArea::Gutter` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 96 |
| Base | `rustui::gpui_component::input::InputHitArea::Gutter::column` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2827 |
| Base | `rustui::gpui_component::input::InputHitArea::Init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2888 |
| Base | `rustui::gpui_component::input::InputHitArea::Owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2889 |
| Base | `rustui::gpui_component::input::InputHitArea::Text` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 97 |
| Base | `rustui::gpui_component::input::InputHitArea::Text::offset` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2828 |
| Base | `rustui::gpui_component::input::InputHitArea::__clone_box` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2415 |
| Base | `rustui::gpui_component::input::InputHitArea::borrow` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2416 |
| Base | `rustui::gpui_component::input::InputHitArea::borrow_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2417 |
| Base | `rustui::gpui_component::input::InputHitArea::clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2418 |
| Base | `rustui::gpui_component::input::InputHitArea::clone_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2419 |
| Base | `rustui::gpui_component::input::InputHitArea::clone_to_uninit` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2970 |
| Base | `rustui::gpui_component::input::InputHitArea::deref` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2971 |
| Base | `rustui::gpui_component::input::InputHitArea::deref_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2972 |
| Base | `rustui::gpui_component::input::InputHitArea::drop` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2973 |
| Base | `rustui::gpui_component::input::InputHitArea::eq` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2420 |
| Base | `rustui::gpui_component::input::InputHitArea::equivalent` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 2 | 2421–2422 |
| Base | `rustui::gpui_component::input::InputHitArea::fmt` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2423 |
| Base | `rustui::gpui_component::input::InputHitArea::from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2424 |
| Base | `rustui::gpui_component::input::InputHitArea::init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2974 |
| Base | `rustui::gpui_component::input::InputHitArea::into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2425 |
| Base | `rustui::gpui_component::input::InputHitArea::to_owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2426 |
| Base | `rustui::gpui_component::input::InputHitArea::try_from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2427 |
| Base | `rustui::gpui_component::input::InputHitArea::try_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2428 |
| Base | `rustui::gpui_component::input::InputHitArea::type_id` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2429 |
| Base | `rustui::gpui_component::input::InputHitArea::vzip` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2430 |
| Base | `rustui::gpui_component::input::InputMode::Extras` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 4 | 2890–2891, 3156–3157 |
| Base | `rustui::gpui_component::input::InputModeKind::Extras via EditorMode` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L52) | 10 | 2330–2339 |
| Base | `rustui::gpui_component::input::InputModeKind::Extras via EditorMode, InputMode or TextareaMode` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L52) | 5 | 2394–2398 |
| Base | `rustui::gpui_component::input::InputModeKind::Extras via InputMode or TextareaMode` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L52) | 78 | 160, 195, 210, 238, 254, 270, 284, 298, 310–311, 349, 384, 402, 420, 438, 456, 490, 508, 526, 559, 577, 610, 736, 755, 773, 791, 809, 827, 846, 2560–2600, 2841, 2916–2918, 3005–3008 |
| Base | `rustui::gpui_component::input::InputState` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2392 |
| Base | `rustui::gpui_component::input::LearnSpelling` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 35 | 121, 144, 158, 167, 189, 204, 219, 232, 248, 264, 279, 293, 301, 347, 378, 396, 414, 432, 450, 467, 484, 502, 520, 536, 553, 571, 587, 604, 730, 749, 767, 785, 803, 821, 2835 |
| Base | `rustui::gpui_component::input::LearnSpelling::ALIGN` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 840 |
| Base | `rustui::gpui_component::input::LearnSpelling::Error` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 2 | 2892–2893 |
| Base | `rustui::gpui_component::input::LearnSpelling::Init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2894 |
| Base | `rustui::gpui_component::input::LearnSpelling::Owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2895 |
| Base | `rustui::gpui_component::input::LearnSpelling::__clone_box` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2432 |
| Base | `rustui::gpui_component::input::LearnSpelling::action_json_schema` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2433 |
| Base | `rustui::gpui_component::input::LearnSpelling::borrow` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2434 |
| Base | `rustui::gpui_component::input::LearnSpelling::borrow_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2435 |
| Base | `rustui::gpui_component::input::LearnSpelling::boxed_clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2436 |
| Base | `rustui::gpui_component::input::LearnSpelling::build` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2437 |
| Base | `rustui::gpui_component::input::LearnSpelling::clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2438 |
| Base | `rustui::gpui_component::input::LearnSpelling::clone_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2439 |
| Base | `rustui::gpui_component::input::LearnSpelling::clone_to_uninit` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2975 |
| Base | `rustui::gpui_component::input::LearnSpelling::default` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2440 |
| Base | `rustui::gpui_component::input::LearnSpelling::deprecated_aliases` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2441 |
| Base | `rustui::gpui_component::input::LearnSpelling::deprecation_message` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2442 |
| Base | `rustui::gpui_component::input::LearnSpelling::deref` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2976 |
| Base | `rustui::gpui_component::input::LearnSpelling::deref_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2977 |
| Base | `rustui::gpui_component::input::LearnSpelling::documentation` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2443 |
| Base | `rustui::gpui_component::input::LearnSpelling::drop` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2978 |
| Base | `rustui::gpui_component::input::LearnSpelling::eq` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2444 |
| Base | `rustui::gpui_component::input::LearnSpelling::fmt` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2445 |
| Base | `rustui::gpui_component::input::LearnSpelling::from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2446 |
| Base | `rustui::gpui_component::input::LearnSpelling::init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2979 |
| Base | `rustui::gpui_component::input::LearnSpelling::into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2447 |
| Base | `rustui::gpui_component::input::LearnSpelling::name` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2448 |
| Base | `rustui::gpui_component::input::LearnSpelling::name_for_type` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2449 |
| Base | `rustui::gpui_component::input::LearnSpelling::partial_eq` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2450 |
| Base | `rustui::gpui_component::input::LearnSpelling::to_owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2451 |
| Base | `rustui::gpui_component::input::LearnSpelling::try_from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2452 |
| Base | `rustui::gpui_component::input::LearnSpelling::try_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2453 |
| Base | `rustui::gpui_component::input::LearnSpelling::type_id` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2454 |
| Base | `rustui::gpui_component::input::LearnSpelling::vzip` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2455 |
| Base | `rustui::gpui_component::input::LineDecoration` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 33 | 122, 145, 168, 190, 205, 220, 233, 249, 265, 280, 294, 312, 379, 397, 415, 433, 451, 468, 485, 503, 521, 537, 554, 572, 588, 605, 731, 750, 768, 786, 804, 822, 2836 |
| Base | `rustui::gpui_component::input::LineDecoration::ALIGN` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 841 |
| Base | `rustui::gpui_component::input::LineDecoration::Error` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 2 | 2896–2897 |
| Base | `rustui::gpui_component::input::LineDecoration::Init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2898 |
| Base | `rustui::gpui_component::input::LineDecoration::Owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2899 |
| Base | `rustui::gpui_component::input::LineDecoration::__clone_box` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2456 |
| Base | `rustui::gpui_component::input::LineDecoration::background` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2457 |
| Base | `rustui::gpui_component::input::LineDecoration::borrow` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2458 |
| Base | `rustui::gpui_component::input::LineDecoration::borrow_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2459 |
| Base | `rustui::gpui_component::input::LineDecoration::clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2460 |
| Base | `rustui::gpui_component::input::LineDecoration::clone_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2461 |
| Base | `rustui::gpui_component::input::LineDecoration::clone_to_uninit` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2980 |
| Base | `rustui::gpui_component::input::LineDecoration::deref` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2981 |
| Base | `rustui::gpui_component::input::LineDecoration::deref_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2982 |
| Base | `rustui::gpui_component::input::LineDecoration::drop` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2983 |
| Base | `rustui::gpui_component::input::LineDecoration::eq` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2462 |
| Base | `rustui::gpui_component::input::LineDecoration::fmt` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2463 |
| Base | `rustui::gpui_component::input::LineDecoration::from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2464 |
| Base | `rustui::gpui_component::input::LineDecoration::gutter_icon` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2465 |
| Base | `rustui::gpui_component::input::LineDecoration::init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2984 |
| Base | `rustui::gpui_component::input::LineDecoration::into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2466 |
| Base | `rustui::gpui_component::input::LineDecoration::new` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2467 |
| Base | `rustui::gpui_component::input::LineDecoration::row` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2468 |
| Base | `rustui::gpui_component::input::LineDecoration::to_owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2469 |
| Base | `rustui::gpui_component::input::LineDecoration::try_from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2470 |
| Base | `rustui::gpui_component::input::LineDecoration::try_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2471 |
| Base | `rustui::gpui_component::input::LineDecoration::type_id` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2472 |
| Base | `rustui::gpui_component::input::LineDecoration::vzip` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2473 |
| Base | `rustui::gpui_component::input::LineDecoration::with_background` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2474 |
| Base | `rustui::gpui_component::input::LineDecoration::with_gutter_icon` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2475 |
| Base | `rustui::gpui_component::input::LineDecorationCollection` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 31 | 108, 111, 123, 169, 191, 206, 234, 250, 266, 313, 380, 398, 416, 434, 452, 469, 486, 504, 522, 538, 555, 573, 589, 606, 732, 751, 769, 787, 805, 823, 2837 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::ALIGN` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 842 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::Error` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 2 | 2900–2901 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::Init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2902 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::Owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2903 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::__clone_box` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2476 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::borrow` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2477 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::borrow_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2478 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::clear` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2479 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2480 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::clone_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2481 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::clone_to_uninit` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2985 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::deref` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2986 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::deref_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2987 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::dispose` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2482 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::drop` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2988 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::fmt` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2483 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2484 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::has_provider` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2485 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2989 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2486 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::set_provider` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2487 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::to_owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2488 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::try_from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2489 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::try_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2490 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::type_id` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2491 |
| Base | `rustui::gpui_component::input::LineDecorationCollection::vzip` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2492 |
| Base | `rustui::gpui_component::input::LineDecorationProvider` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2843 |
| Base | `rustui::gpui_component::input::LineDecorationProvider::has_gutter_icons` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2493 |
| Base | `rustui::gpui_component::input::LineDecorationProvider::line_decorations` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2494 |
| Base | `rustui::gpui_component::input::Misspelling` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 35 | 124, 135, 146, 170, 192, 207, 221, 235, 251, 267, 281, 295, 332, 341, 381, 399, 417, 435, 453, 470, 487, 505, 523, 539, 556, 574, 590, 607, 733, 752, 770, 788, 806, 824, 2838 |
| Base | `rustui::gpui_component::input::Misspelling::ALIGN` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 843 |
| Base | `rustui::gpui_component::input::Misspelling::Error` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 2 | 2904–2905 |
| Base | `rustui::gpui_component::input::Misspelling::Init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2906 |
| Base | `rustui::gpui_component::input::Misspelling::Owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2907 |
| Base | `rustui::gpui_component::input::Misspelling::__clone_box` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2495 |
| Base | `rustui::gpui_component::input::Misspelling::borrow` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2496 |
| Base | `rustui::gpui_component::input::Misspelling::borrow_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2497 |
| Base | `rustui::gpui_component::input::Misspelling::clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2498 |
| Base | `rustui::gpui_component::input::Misspelling::clone_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2499 |
| Base | `rustui::gpui_component::input::Misspelling::clone_to_uninit` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2990 |
| Base | `rustui::gpui_component::input::Misspelling::deref` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2991 |
| Base | `rustui::gpui_component::input::Misspelling::deref_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2992 |
| Base | `rustui::gpui_component::input::Misspelling::drop` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2993 |
| Base | `rustui::gpui_component::input::Misspelling::eq` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2500 |
| Base | `rustui::gpui_component::input::Misspelling::equivalent` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 2 | 2501–2502 |
| Base | `rustui::gpui_component::input::Misspelling::fmt` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2503 |
| Base | `rustui::gpui_component::input::Misspelling::from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2504 |
| Base | `rustui::gpui_component::input::Misspelling::guesses` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2829 |
| Base | `rustui::gpui_component::input::Misspelling::init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2994 |
| Base | `rustui::gpui_component::input::Misspelling::into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2505 |
| Base | `rustui::gpui_component::input::Misspelling::range` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2830 |
| Base | `rustui::gpui_component::input::Misspelling::to_owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2506 |
| Base | `rustui::gpui_component::input::Misspelling::try_from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2507 |
| Base | `rustui::gpui_component::input::Misspelling::try_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2508 |
| Base | `rustui::gpui_component::input::Misspelling::type_id` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2509 |
| Base | `rustui::gpui_component::input::Misspelling::vzip` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2510 |
| Base | `rustui::gpui_component::input::Misspelling::word` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2831 |
| Base | `rustui::gpui_component::input::ShowHover` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 35 | 125, 147, 159, 171, 193, 208, 222, 236, 252, 268, 282, 296, 302, 348, 382, 400, 418, 436, 454, 471, 488, 506, 524, 540, 557, 575, 591, 608, 734, 753, 771, 789, 807, 825, 2839 |
| Base | `rustui::gpui_component::input::ShowHover::ALIGN` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 844 |
| Base | `rustui::gpui_component::input::ShowHover::Error` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 2 | 2908–2909 |
| Base | `rustui::gpui_component::input::ShowHover::Init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2910 |
| Base | `rustui::gpui_component::input::ShowHover::Owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2911 |
| Base | `rustui::gpui_component::input::ShowHover::__clone_box` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2511 |
| Base | `rustui::gpui_component::input::ShowHover::action_json_schema` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2512 |
| Base | `rustui::gpui_component::input::ShowHover::borrow` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2513 |
| Base | `rustui::gpui_component::input::ShowHover::borrow_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2514 |
| Base | `rustui::gpui_component::input::ShowHover::boxed_clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2515 |
| Base | `rustui::gpui_component::input::ShowHover::build` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2516 |
| Base | `rustui::gpui_component::input::ShowHover::clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2517 |
| Base | `rustui::gpui_component::input::ShowHover::clone_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2518 |
| Base | `rustui::gpui_component::input::ShowHover::clone_to_uninit` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2995 |
| Base | `rustui::gpui_component::input::ShowHover::default` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2519 |
| Base | `rustui::gpui_component::input::ShowHover::deprecated_aliases` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2520 |
| Base | `rustui::gpui_component::input::ShowHover::deprecation_message` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2521 |
| Base | `rustui::gpui_component::input::ShowHover::deref` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2996 |
| Base | `rustui::gpui_component::input::ShowHover::deref_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2997 |
| Base | `rustui::gpui_component::input::ShowHover::documentation` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2522 |
| Base | `rustui::gpui_component::input::ShowHover::drop` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2998 |
| Base | `rustui::gpui_component::input::ShowHover::eq` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2523 |
| Base | `rustui::gpui_component::input::ShowHover::fmt` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2524 |
| Base | `rustui::gpui_component::input::ShowHover::from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2525 |
| Base | `rustui::gpui_component::input::ShowHover::init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2999 |
| Base | `rustui::gpui_component::input::ShowHover::into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2526 |
| Base | `rustui::gpui_component::input::ShowHover::name` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2527 |
| Base | `rustui::gpui_component::input::ShowHover::name_for_type` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2528 |
| Base | `rustui::gpui_component::input::ShowHover::partial_eq` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2529 |
| Base | `rustui::gpui_component::input::ShowHover::to_owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2530 |
| Base | `rustui::gpui_component::input::ShowHover::try_from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2531 |
| Base | `rustui::gpui_component::input::ShowHover::try_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2532 |
| Base | `rustui::gpui_component::input::ShowHover::type_id` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2533 |
| Base | `rustui::gpui_component::input::ShowHover::vzip` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2534 |
| Base | `rustui::gpui_component::input::Spacer` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 33 | 126, 148, 172, 194, 209, 223, 237, 253, 269, 283, 297, 314, 383, 401, 419, 437, 455, 472, 489, 507, 525, 541, 558, 576, 592, 609, 735, 754, 772, 790, 808, 826, 2840 |
| Base | `rustui::gpui_component::input::Spacer::ALIGN` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 845 |
| Base | `rustui::gpui_component::input::Spacer::Error` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 2 | 2912–2913 |
| Base | `rustui::gpui_component::input::Spacer::Init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2914 |
| Base | `rustui::gpui_component::input::Spacer::Owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2915 |
| Base | `rustui::gpui_component::input::Spacer::__clone_box` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2535 |
| Base | `rustui::gpui_component::input::Spacer::above` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2536 |
| Base | `rustui::gpui_component::input::Spacer::background` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2537 |
| Base | `rustui::gpui_component::input::Spacer::below` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2538 |
| Base | `rustui::gpui_component::input::Spacer::borrow` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2539 |
| Base | `rustui::gpui_component::input::Spacer::borrow_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2540 |
| Base | `rustui::gpui_component::input::Spacer::clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2541 |
| Base | `rustui::gpui_component::input::Spacer::clone_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2542 |
| Base | `rustui::gpui_component::input::Spacer::clone_to_uninit` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 3000 |
| Base | `rustui::gpui_component::input::Spacer::deref` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 3001 |
| Base | `rustui::gpui_component::input::Spacer::deref_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 3002 |
| Base | `rustui::gpui_component::input::Spacer::drop` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 3003 |
| Base | `rustui::gpui_component::input::Spacer::eq` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2543 |
| Base | `rustui::gpui_component::input::Spacer::fmt` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2544 |
| Base | `rustui::gpui_component::input::Spacer::from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2545 |
| Base | `rustui::gpui_component::input::Spacer::init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 3004 |
| Base | `rustui::gpui_component::input::Spacer::into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2546 |
| Base | `rustui::gpui_component::input::Spacer::is_above` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2547 |
| Base | `rustui::gpui_component::input::Spacer::line` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2548 |
| Base | `rustui::gpui_component::input::Spacer::rows` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2549 |
| Base | `rustui::gpui_component::input::Spacer::to_owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2550 |
| Base | `rustui::gpui_component::input::Spacer::try_from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2551 |
| Base | `rustui::gpui_component::input::Spacer::try_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2552 |
| Base | `rustui::gpui_component::input::Spacer::type_id` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2553 |
| Base | `rustui::gpui_component::input::Spacer::vzip` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2554 |
| Base | `rustui::gpui_component::input::Spacer::with_background` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2555 |
| Base | `rustui::gpui_component::input::SpacerProvider` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2844 |
| Base | `rustui::gpui_component::input::SpacerProvider::spacers` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2556 |
| Base | `rustui::gpui_component::input::SpellChecker` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2845 |
| Base | `rustui::gpui_component::input::SpellChecker::guesses` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2557 |
| Base | `rustui::gpui_component::input::SpellChecker::learn` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2558 |
| Base | `rustui::gpui_component::input::SpellChecker::misspelled_words` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 1 | 2559 |
| Base | `rustui::gpui_component::input::TextareaMode::Extras` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L51-L52) | 4 | 2919–2920, 3158–3159 |
| Base | `rustui::gpui_component::input::TextareaState` | [Component export or signature](../../../../crates/rustui-gpui-component/src/input/mod.rs#L30-L50) | 1 | 2393 |
| Base | `rustui::gpui_component::plot::Plot::accessibility_label` | [Component export or signature](../../../../crates/rustui-gpui-component/src/plot/mod.rs#L6) | 1 | 2602 |
| Base | `rustui::gpui_component::plot::PlotAppearScope` | [Component export or signature](../../../../crates/rustui-gpui-component/src/plot/mod.rs#L6) | 2 | 623, 3049 |
| Base | `rustui::gpui_component::plot::PlotElement` | [Component export or signature](../../../../crates/rustui-gpui-component/src/plot/mod.rs#L6) | 2 | 624, 3060 |
| Base | `rustui::gpui_component::plot::PlotElement::a11y_role` | [Component export or signature](../../../../crates/rustui-gpui-component/src/plot/mod.rs#L6) | 1 | 2603 |
| Base | `rustui::gpui_component::plot::PlotElement::write_a11y_info` | [Component export or signature](../../../../crates/rustui-gpui-component/src/plot/mod.rs#L6) | 1 | 2604 |
| Base | `rustui::gpui_component::resizable::ResizeHandle` | [Component export or signature](../../../../crates/rustui-gpui-component/src/resizable.rs#L18-L21) | 3 | 321, 615, 3071 |
| Base | `rustui::gpui_component::resizable::ResizeHandle::Element` | [Component export or signature](../../../../crates/rustui-gpui-component/src/resizable.rs#L18-L21) | 2 | 2864, 3155 |
| Base | `rustui::gpui_component::resizable::ResizeHandle::Output` | [Component export or signature](../../../../crates/rustui-gpui-component/src/resizable.rs#L18-L21) | 1 | 2865 |
| Base | `rustui::gpui_component::resizable::ResizeHandle::a11y_disabled` | [Component export or signature](../../../../crates/rustui-gpui-component/src/resizable.rs#L18-L21) | 1 | 1825 |
| Base | `rustui::gpui_component::resizable::ResizeHandle::into_element` | [Component export or signature](../../../../crates/rustui-gpui-component/src/resizable.rs#L18-L21) | 2 | 1826, 3138 |
| Base | `rustui::gpui_component::scroll::ScrollableMask` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 2 | 618, 3059 |
| Base | `rustui::gpui_component::scroll::Scrollbar` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 2 | 619, 3045 |
| Base | `rustui::gpui_component::scroll::Scrollbar::placement` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1843 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 39 | 115, 130, 139, 156, 163, 177, 183, 199, 214, 227, 242, 258, 274, 288, 306, 327, 336, 345, 372, 390, 408, 426, 444, 461, 478, 496, 514, 530, 547, 565, 581, 598, 724, 743, 761, 779, 797, 815, 850 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::ALIGN` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 833 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::BottomLeft` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 2808 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::BottomRight` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 2809 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::Error` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 2 | 2866–2867 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::Init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 2868 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::Owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 2869 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::TopLeft` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 2810 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::TopRight` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 2811 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::__clone_box` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1844 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::borrow` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1845 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::borrow_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1846 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1847 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::clone_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1848 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::clone_to_uninit` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 2945 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::default` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1849 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::deref` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 2946 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::deref_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 2947 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::drop` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 2948 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::eq` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1850 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::equivalent` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 2 | 1851–1852 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::fmt` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1853 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1854 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 2949 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1855 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::is_left` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1856 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::is_top` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1857 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::to_owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1858 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::try_from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1859 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::try_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1860 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::type_id` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1861 |
| Base | `rustui::gpui_component::scroll::ScrollbarPlacement::vzip` | [Component export or signature](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8) | 1 | 1862 |
| Base | `rustui::gpui_component::slider::SliderState` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 8 | 102, 105, 109, 112, 3026, 3030, 3036–3037 |
| Base | `rustui::gpui_component::slider::SliderState::mapping` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2670 |
| Base | `rustui::gpui_component::slider::ValueMapping` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 34 | 101, 104, 107, 110, 116, 151–152, 157, 184, 243, 259, 307, 346, 373, 391, 409, 427, 445, 462, 479, 497, 515, 531, 548, 566, 582, 599, 725, 744, 762, 780, 798, 816, 851 |
| Base | `rustui::gpui_component::slider::ValueMapping::ALIGN` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 834 |
| Base | `rustui::gpui_component::slider::ValueMapping::Custom` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2813 |
| Base | `rustui::gpui_component::slider::ValueMapping::Custom::from_normalized` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2814 |
| Base | `rustui::gpui_component::slider::ValueMapping::Custom::to_normalized` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2815 |
| Base | `rustui::gpui_component::slider::ValueMapping::Error` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 2 | 2870–2871 |
| Base | `rustui::gpui_component::slider::ValueMapping::Init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2872 |
| Base | `rustui::gpui_component::slider::ValueMapping::Linear` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2816 |
| Base | `rustui::gpui_component::slider::ValueMapping::Logarithmic` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2817 |
| Base | `rustui::gpui_component::slider::ValueMapping::Owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2873 |
| Base | `rustui::gpui_component::slider::ValueMapping::__clone_box` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2268 |
| Base | `rustui::gpui_component::slider::ValueMapping::borrow` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2269 |
| Base | `rustui::gpui_component::slider::ValueMapping::borrow_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2270 |
| Base | `rustui::gpui_component::slider::ValueMapping::clone` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2271 |
| Base | `rustui::gpui_component::slider::ValueMapping::clone_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2272 |
| Base | `rustui::gpui_component::slider::ValueMapping::clone_to_uninit` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2950 |
| Base | `rustui::gpui_component::slider::ValueMapping::custom` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2273 |
| Base | `rustui::gpui_component::slider::ValueMapping::default` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2274 |
| Base | `rustui::gpui_component::slider::ValueMapping::deref` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2951 |
| Base | `rustui::gpui_component::slider::ValueMapping::deref_mut` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2952 |
| Base | `rustui::gpui_component::slider::ValueMapping::drop` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2953 |
| Base | `rustui::gpui_component::slider::ValueMapping::from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 3 | 2275–2277 |
| Base | `rustui::gpui_component::slider::ValueMapping::init` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2954 |
| Base | `rustui::gpui_component::slider::ValueMapping::into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2278 |
| Base | `rustui::gpui_component::slider::ValueMapping::is_linear` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2279 |
| Base | `rustui::gpui_component::slider::ValueMapping::is_logarithmic` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2280 |
| Base | `rustui::gpui_component::slider::ValueMapping::to_owned` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2281 |
| Base | `rustui::gpui_component::slider::ValueMapping::try_from` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2282 |
| Base | `rustui::gpui_component::slider::ValueMapping::try_into` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2283 |
| Base | `rustui::gpui_component::slider::ValueMapping::type_id` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2284 |
| Base | `rustui::gpui_component::slider::ValueMapping::vzip` | [Component export or signature](../../../../crates/rustui-gpui-component/src/slider.rs#L4-L6) | 1 | 2285 |
| Base | `rustui::gpui_component::text::TextView::link → gpui_base::text::Link` | [Component export or signature](../../../../crates/rustui-gpui-component/src/text/compat.rs#L190-L195) | 67 | 99, 127, 136, 149, 173, 196, 211, 224, 239, 255, 271, 285, 299, 315, 333, 342, 385, 403, 421, 439, 457, 473, 491, 509, 527, 542, 560, 578, 593, 611, 737, 756, 774, 792, 810, 828, 847, 2735–2753, 2832–2833, 2921–2924, 3009–3013 |
| Base | `rustui::gpui_component::time_field::TimeFieldEvent::Change` | [Component export or signature](../../../../crates/rustui-gpui-component/src/time/time_field.rs#L14) | 2 | 2812, 3144 |
| Base | `rustui::gpui_component::tree::TreeState` | [Component export or signature](../../../../crates/rustui-gpui-component/src/tree.rs#L15) | 1 | 303 |
| Base | `rustui::gpui_component::tree::TreeState::focus_handle` | [Component export or signature](../../../../crates/rustui-gpui-component/src/tree.rs#L15) | 1 | 2267 |
| Component | `rustui::gpui_component::Icon` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3509 |
| Component | `rustui::gpui_component::ThemeColor::list_highlight_foreground` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4057 |
| Component | `rustui::gpui_component::ThemeConfigColors::list_highlight_foreground` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4058 |
| Component | `rustui::gpui_component::ThemeLoadError` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 65 | 3207, 3220–3221, 3230–3231, 3244–3245, 3252–3253, 3263–3264, 3272–3273, 3280–3281, 3289–3290, 3300–3301, 3312–3313, 3320–3321, 3357–3358, 3368–3369, 3379–3380, 3390–3391, 3401–3402, 3415–3416, 3423–3424, 3434–3435, 3445–3446, 3456–3457, 3464–3465, 3475–3476, 3486–3487, 3494–3495, 3657–3658, 3668–3669, 3679–3680, 3690–3691, 3701–3702, 3712–3713, 3723–3724 |
| Component | `rustui::gpui_component::ThemeLoadError::ALIGN` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3734–3735 |
| Component | `rustui::gpui_component::ThemeLoadError::Error` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 4 | 4083–4086 |
| Component | `rustui::gpui_component::ThemeLoadError::Init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4087–4088 |
| Component | `rustui::gpui_component::ThemeLoadError::Output` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4089–4090 |
| Component | `rustui::gpui_component::ThemeLoadError::Owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4091–4092 |
| Component | `rustui::gpui_component::ThemeLoadError::__clone_box` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3749–3750 |
| Component | `rustui::gpui_component::ThemeLoadError::borrow` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3751–3752 |
| Component | `rustui::gpui_component::ThemeLoadError::borrow_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3753–3754 |
| Component | `rustui::gpui_component::ThemeLoadError::clone` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3755–3756 |
| Component | `rustui::gpui_component::ThemeLoadError::clone_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3757–3758 |
| Component | `rustui::gpui_component::ThemeLoadError::clone_to_uninit` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4138–4139 |
| Component | `rustui::gpui_component::ThemeLoadError::deref` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4140–4141 |
| Component | `rustui::gpui_component::ThemeLoadError::deref_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4142–4143 |
| Component | `rustui::gpui_component::ThemeLoadError::drop` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4144–4145 |
| Component | `rustui::gpui_component::ThemeLoadError::eq` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3759–3760 |
| Component | `rustui::gpui_component::ThemeLoadError::fmt` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3761–3762 |
| Component | `rustui::gpui_component::ThemeLoadError::from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3763–3764 |
| Component | `rustui::gpui_component::ThemeLoadError::init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4146–4147 |
| Component | `rustui::gpui_component::ThemeLoadError::into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3765–3766 |
| Component | `rustui::gpui_component::ThemeLoadError::message` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4059 |
| Component | `rustui::gpui_component::ThemeLoadError::path` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4060 |
| Component | `rustui::gpui_component::ThemeLoadError::to_owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3767–3768 |
| Component | `rustui::gpui_component::ThemeLoadError::try_from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3769–3770 |
| Component | `rustui::gpui_component::ThemeLoadError::try_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3771–3772 |
| Component | `rustui::gpui_component::ThemeLoadError::type_id` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3773–3774 |
| Component | `rustui::gpui_component::ThemeLoadError::vzip` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3775–3776 |
| Component | `rustui::gpui_component::ThemeRegistry::failed_files` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3777–3778 |
| Component | `rustui::gpui_component::ThemeRegistry::theme_path` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3779–3780 |
| Component | `rustui::gpui_component::ThemeTokens::list_highlight_foreground` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4061 |
| Component | `rustui::gpui_component::TitleBar` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3510 |
| Component | `rustui::gpui_component::accordion::Accordion` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3511 |
| Component | `rustui::gpui_component::accordion::AccordionItem` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3512 |
| Component | `rustui::gpui_component::alert::Alert` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3513 |
| Component | `rustui::gpui_component::attachment::Attachment` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3514 |
| Component | `rustui::gpui_component::attachment::AttachmentActions` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3515 |
| Component | `rustui::gpui_component::attachment::AttachmentContent` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3516 |
| Component | `rustui::gpui_component::attachment::AttachmentDescription` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3517 |
| Component | `rustui::gpui_component::attachment::AttachmentGroup` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3518 |
| Component | `rustui::gpui_component::attachment::AttachmentMedia` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3519 |
| Component | `rustui::gpui_component::attachment::AttachmentTitle` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3520 |
| Component | `rustui::gpui_component::avatar::Avatar` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3521 |
| Component | `rustui::gpui_component::avatar::AvatarGroup` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3522 |
| Component | `rustui::gpui_component::breadcrumb::Breadcrumb` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3523 |
| Component | `rustui::gpui_component::breadcrumb::BreadcrumbItem` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3524 |
| Component | `rustui::gpui_component::bubble::Bubble` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3525 |
| Component | `rustui::gpui_component::bubble::BubbleContent` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3526 |
| Component | `rustui::gpui_component::bubble::BubbleGroup` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3527 |
| Component | `rustui::gpui_component::bubble::BubbleReactions` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3528 |
| Component | `rustui::gpui_component::button::Button` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3529 |
| Component | `rustui::gpui_component::button::Button::aria_expanded` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3781 |
| Component | `rustui::gpui_component::button::ButtonCustomVariant::hover_foreground` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3782 |
| Component | `rustui::gpui_component::button::ButtonGroup` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3530 |
| Component | `rustui::gpui_component::button::DropdownButton` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3531 |
| Component | `rustui::gpui_component::button::Toggle` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3532 |
| Component | `rustui::gpui_component::button::ToggleGroup` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3533 |
| Component | `rustui::gpui_component::calendar::Calendar` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3534 |
| Component | `rustui::gpui_component::carousel::Carousel` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3535 |
| Component | `rustui::gpui_component::carousel::CarouselContent` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3536 |
| Component | `rustui::gpui_component::carousel::CarouselItem` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3537 |
| Component | `rustui::gpui_component::carousel::CarouselNext` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3538 |
| Component | `rustui::gpui_component::carousel::CarouselPagination` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3539 |
| Component | `rustui::gpui_component::carousel::CarouselPaginationItem` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3540 |
| Component | `rustui::gpui_component::carousel::CarouselPrevious` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3541 |
| Component | `rustui::gpui_component::chart::AreaChart::accessibility_label` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3783–3784 |
| Component | `rustui::gpui_component::chart::BarChart::accessibility_label` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3785–3786 |
| Component | `rustui::gpui_component::chart::CandlestickChart` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 6 | 3412–3414, 4216–4218 |
| Component | `rustui::gpui_component::chart::CandlestickChart::accessibility_label` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3787–3788 |
| Component | `rustui::gpui_component::chart::CandlestickChart::prepaint` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3789 |
| Component | `rustui::gpui_component::chart::LineChart::accessibility_label` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3790–3791 |
| Component | `rustui::gpui_component::chart::PieChart::accessibility_label` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3792–3793 |
| Component | `rustui::gpui_component::chart::RadarChart::accessibility_label` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3794–3795 |
| Component | `rustui::gpui_component::chart::SankeyChart::accessibility_label` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3796–3797 |
| Component | `rustui::gpui_component::checkbox::Checkbox` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3542 |
| Component | `rustui::gpui_component::checkbox::Checkbox::indeterminate` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3798 |
| Component | `rustui::gpui_component::clipboard::Clipboard::label` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3799 |
| Component | `rustui::gpui_component::collapsible::Collapsible` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3543 |
| Component | `rustui::gpui_component::color_picker::ColorPicker` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3544 |
| Component | `rustui::gpui_component::color_picker::ColorSelect` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3545 |
| Component | `rustui::gpui_component::combobox::Combobox` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3546 |
| Component | `rustui::gpui_component::combobox::Combobox::highlight_matches` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3800 |
| Component | `rustui::gpui_component::command::Command` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 3 | 3334–3335, 3547 |
| Component | `rustui::gpui_component::command::Command::highlight_matches` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3801 |
| Component | `rustui::gpui_component::command::Command::large` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3802–3803 |
| Component | `rustui::gpui_component::command::Command::small` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3804–3805 |
| Component | `rustui::gpui_component::command::Command::with_size` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3806–3807 |
| Component | `rustui::gpui_component::command::Command::xsmall` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3808–3809 |
| Component | `rustui::gpui_component::date_picker::DatePicker` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3548 |
| Component | `rustui::gpui_component::date_picker::DateRangePresetValue::Range` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4062, 4221 |
| Component | `rustui::gpui_component::date_picker::DateRangePresetValue::Single` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4063, 4222 |
| Component | `rustui::gpui_component::date_picker::DateTime` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 4 | 3238–3239, 4207–4208 |
| Component | `rustui::gpui_component::date_picker::DateTime::Range` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4064, 4223 |
| Component | `rustui::gpui_component::date_picker::DateTime::Single` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4065, 4224 |
| Component | `rustui::gpui_component::date_picker::DateTime::from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 4 | 3810–3811, 4219–4220 |
| Component | `rustui::gpui_component::dialog::AlertDialog` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3549 |
| Component | `rustui::gpui_component::dialog::Dialog` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3550 |
| Component | `rustui::gpui_component::dialog::DialogContent` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3551 |
| Component | `rustui::gpui_component::dialog::DialogDescription` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3552 |
| Component | `rustui::gpui_component::dialog::DialogFooter` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3553 |
| Component | `rustui::gpui_component::dialog::DialogHeader` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3554 |
| Component | `rustui::gpui_component::dialog::DialogTitle` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3555 |
| Component | `rustui::gpui_component::diff::Diff` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3556 |
| Component | `rustui::gpui_component::diff::Diff::on_text_click` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3812 |
| Component | `rustui::gpui_component::diff::Diff::on_text_hover` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3813 |
| Component | `rustui::gpui_component::diff::Diff::span_highlights` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3814 |
| Component | `rustui::gpui_component::diff::Diff::split_ratio` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3815 |
| Component | `rustui::gpui_component::diff::Diff::sticky_header` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3816 |
| Component | `rustui::gpui_component::diff::Diff::text_cursor` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3817 |
| Component | `rustui::gpui_component::diff::DiffFile::excerpts` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3818 |
| Component | `rustui::gpui_component::diff::DiffFile::source_lines` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3819 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 31 | 3222, 3254, 3265, 3282, 3291, 3302, 3314, 3322, 3336, 3359, 3370, 3381, 3392, 3403, 3417, 3425, 3436, 3447, 3458, 3466, 3477, 3488, 3496, 3659, 3670, 3681, 3692, 3703, 3714, 3725, 4074 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::ALIGN` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3736 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::Error` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4093–4094 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::Init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4095 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::Output` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4096 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::Owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4097 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::__clone_box` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3820 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::background` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3821 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::borrow` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3822 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::borrow_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3823 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::clone` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3824 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::clone_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3825 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::clone_to_uninit` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4148 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::deref` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4149 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::deref_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4150 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::drop` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4151 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::foreground` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3826 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3827 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4152 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3828 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::new` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3829 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::position` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3830 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::span` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3831 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::to_owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3832 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::try_from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3833 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::try_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3834 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::type_id` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3835 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::vzip` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3836 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::with_background` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3837 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::with_foreground` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3838 |
| Component | `rustui::gpui_component::diff::DiffSpanHighlight::with_underline` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3839 |
| Component | `rustui::gpui_component::diff::DiffState::has_line` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3840 |
| Component | `rustui::gpui_component::diff::DiffState::set_all_files_collapsed` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3841 |
| Component | `rustui::gpui_component::diff::DiffState::set_files_collapsed` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3842 |
| Component | `rustui::gpui_component::diff::DiffTextPosition` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 37 | 3223, 3228, 3232, 3246, 3255, 3266, 3274, 3283, 3292, 3303, 3315, 3323, 3337, 3349, 3351, 3360, 3371, 3382, 3393, 3404, 3418, 3426, 3437, 3448, 3459, 3467, 3478, 3489, 3497, 3660, 3671, 3682, 3693, 3704, 3715, 3726, 4075 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::ALIGN` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3737 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::Error` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4098–4099 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::Init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4100 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::Output` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4101 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::Owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4102 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::__clone_box` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3843 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::borrow` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3844 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::borrow_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3845 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::clone` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3846 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::clone_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3847 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::clone_to_uninit` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4153 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::deref` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4154 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::deref_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4155 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::drop` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4156 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::eq` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3848 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::equivalent` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3849–3850 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::fmt` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3851 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3852 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4157 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3853 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::offset` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3854 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::position` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3855 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::text` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3856 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::to_owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3857 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::try_from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3858 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::try_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3859 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::type_id` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3860 |
| Component | `rustui::gpui_component::diff::DiffTextPosition::vzip` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3861 |
| Component | `rustui::gpui_component::dock::CLOSED_BOTTOM_STRIP` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4190 |
| Component | `rustui::gpui_component::dock::DockSkin::closed_dock_extent` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3862 |
| Component | `rustui::gpui_component::dock::DockSkin::is_collapsed_tab_bar_visible` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3863 |
| Component | `rustui::gpui_component::dock::DockSkin::is_split_divider_line_visible` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3864 |
| Component | `rustui::gpui_component::dock::DockSkin::set_collapsed_tab_bar_visible` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3865 |
| Component | `rustui::gpui_component::dock::DockSkin::set_split_divider_line_visible` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3866 |
| Component | `rustui::gpui_component::empty::Empty` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3557 |
| Component | `rustui::gpui_component::empty::EmptyContent` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3558 |
| Component | `rustui::gpui_component::empty::EmptyDescription` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3559 |
| Component | `rustui::gpui_component::empty::EmptyHeader` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3560 |
| Component | `rustui::gpui_component::empty::EmptyMedia` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3561 |
| Component | `rustui::gpui_component::empty::EmptyTitle` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3562 |
| Component | `rustui::gpui_component::form::Field` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3563 |
| Component | `rustui::gpui_component::form::Form` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3564 |
| Component | `rustui::gpui_component::group_box::GroupBox` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3565 |
| Component | `rustui::gpui_component::highlighter::SyntaxHighlighter` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 3 | 3209, 3311, 4209 |
| Component | `rustui::gpui_component::highlighter::SyntaxHighlighter::drop` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3867 |
| Component | `rustui::gpui_component::hover_card::HoverCard` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3566 |
| Component | `rustui::gpui_component::input::CorrectSpelling` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4191 |
| Component | `rustui::gpui_component::input::GutterColumn` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4192 |
| Component | `rustui::gpui_component::input::GutterStyle` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 36 | 3224, 3233, 3240, 3247, 3256, 3267, 3275, 3284, 3293, 3304, 3316, 3324, 3338, 3353, 3361, 3372, 3383, 3394, 3405, 3419, 3427, 3438, 3449, 3460, 3468, 3479, 3490, 3498, 3661, 3672, 3683, 3694, 3705, 3716, 3727, 4076 |
| Component | `rustui::gpui_component::input::GutterStyle::ALIGN` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3738 |
| Component | `rustui::gpui_component::input::GutterStyle::Error` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4103–4104 |
| Component | `rustui::gpui_component::input::GutterStyle::Init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4105 |
| Component | `rustui::gpui_component::input::GutterStyle::Output` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4106 |
| Component | `rustui::gpui_component::input::GutterStyle::Owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4107 |
| Component | `rustui::gpui_component::input::GutterStyle::__clone_box` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3868 |
| Component | `rustui::gpui_component::input::GutterStyle::active_line_number_color` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3869 |
| Component | `rustui::gpui_component::input::GutterStyle::borrow` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3870 |
| Component | `rustui::gpui_component::input::GutterStyle::borrow_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3871 |
| Component | `rustui::gpui_component::input::GutterStyle::clone` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3872 |
| Component | `rustui::gpui_component::input::GutterStyle::clone_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3873 |
| Component | `rustui::gpui_component::input::GutterStyle::clone_to_uninit` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4158 |
| Component | `rustui::gpui_component::input::GutterStyle::default` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3874 |
| Component | `rustui::gpui_component::input::GutterStyle::deref` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4159 |
| Component | `rustui::gpui_component::input::GutterStyle::deref_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4160 |
| Component | `rustui::gpui_component::input::GutterStyle::drop` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4161 |
| Component | `rustui::gpui_component::input::GutterStyle::eq` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3875 |
| Component | `rustui::gpui_component::input::GutterStyle::fmt` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3876 |
| Component | `rustui::gpui_component::input::GutterStyle::from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3877 |
| Component | `rustui::gpui_component::input::GutterStyle::gap` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3878 |
| Component | `rustui::gpui_component::input::GutterStyle::init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4162 |
| Component | `rustui::gpui_component::input::GutterStyle::into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3879 |
| Component | `rustui::gpui_component::input::GutterStyle::line_number_color` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3880 |
| Component | `rustui::gpui_component::input::GutterStyle::line_number_font_family` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3881 |
| Component | `rustui::gpui_component::input::GutterStyle::line_number_font_size` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3882 |
| Component | `rustui::gpui_component::input::GutterStyle::to_owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3883 |
| Component | `rustui::gpui_component::input::GutterStyle::try_from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3884 |
| Component | `rustui::gpui_component::input::GutterStyle::try_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3885 |
| Component | `rustui::gpui_component::input::GutterStyle::type_id` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3886 |
| Component | `rustui::gpui_component::input::GutterStyle::vzip` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3887 |
| Component | `rustui::gpui_component::input::GutterStyle::with_active_line_number_color` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3888 |
| Component | `rustui::gpui_component::input::GutterStyle::with_gap` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3889 |
| Component | `rustui::gpui_component::input::GutterStyle::with_line_number_color` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3890 |
| Component | `rustui::gpui_component::input::GutterStyle::with_line_number_font_family` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3891 |
| Component | `rustui::gpui_component::input::GutterStyle::with_line_number_font_size` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3892 |
| Component | `rustui::gpui_component::input::Input` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3567 |
| Component | `rustui::gpui_component::input::Input::list` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3893 |
| Component | `rustui::gpui_component::input::InputGroup` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3568 |
| Component | `rustui::gpui_component::input::InputGroupAddon` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3569 |
| Component | `rustui::gpui_component::input::InputGroupButton` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3570 |
| Component | `rustui::gpui_component::input::InputGroupText` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3571 |
| Component | `rustui::gpui_component::input::InputHit` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4193 |
| Component | `rustui::gpui_component::input::InputHitArea` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4194 |
| Component | `rustui::gpui_component::input::InputToken` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3572 |
| Component | `rustui::gpui_component::input::LearnSpelling` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4195 |
| Component | `rustui::gpui_component::input::LineDecoration` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4196 |
| Component | `rustui::gpui_component::input::LineDecorationCollection` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4197 |
| Component | `rustui::gpui_component::input::LineDecorationProvider` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4198 |
| Component | `rustui::gpui_component::input::Misspelling` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4199 |
| Component | `rustui::gpui_component::input::NumberInput` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3573 |
| Component | `rustui::gpui_component::input::NumberInput::stepper` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3894 |
| Component | `rustui::gpui_component::input::ReplaceAll` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 36 | 3225, 3234, 3241, 3248, 3257, 3268, 3276, 3285, 3294, 3305, 3317, 3325, 3328, 3354, 3362, 3373, 3384, 3395, 3406, 3420, 3428, 3439, 3450, 3461, 3469, 3480, 3491, 3499, 3662, 3673, 3684, 3695, 3706, 3717, 3728, 4077 |
| Component | `rustui::gpui_component::input::ReplaceAll::ALIGN` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3739 |
| Component | `rustui::gpui_component::input::ReplaceAll::Error` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4108–4109 |
| Component | `rustui::gpui_component::input::ReplaceAll::Init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4110 |
| Component | `rustui::gpui_component::input::ReplaceAll::Output` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4111 |
| Component | `rustui::gpui_component::input::ReplaceAll::Owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4112 |
| Component | `rustui::gpui_component::input::ReplaceAll::__clone_box` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3895 |
| Component | `rustui::gpui_component::input::ReplaceAll::action_json_schema` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3896 |
| Component | `rustui::gpui_component::input::ReplaceAll::borrow` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3897 |
| Component | `rustui::gpui_component::input::ReplaceAll::borrow_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3898 |
| Component | `rustui::gpui_component::input::ReplaceAll::boxed_clone` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3899 |
| Component | `rustui::gpui_component::input::ReplaceAll::build` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3900 |
| Component | `rustui::gpui_component::input::ReplaceAll::clone` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3901 |
| Component | `rustui::gpui_component::input::ReplaceAll::clone_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3902 |
| Component | `rustui::gpui_component::input::ReplaceAll::clone_to_uninit` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4163 |
| Component | `rustui::gpui_component::input::ReplaceAll::default` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3903 |
| Component | `rustui::gpui_component::input::ReplaceAll::deprecated_aliases` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3904 |
| Component | `rustui::gpui_component::input::ReplaceAll::deprecation_message` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3905 |
| Component | `rustui::gpui_component::input::ReplaceAll::deref` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4164 |
| Component | `rustui::gpui_component::input::ReplaceAll::deref_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4165 |
| Component | `rustui::gpui_component::input::ReplaceAll::documentation` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3906 |
| Component | `rustui::gpui_component::input::ReplaceAll::drop` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4166 |
| Component | `rustui::gpui_component::input::ReplaceAll::eq` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3907 |
| Component | `rustui::gpui_component::input::ReplaceAll::fmt` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3908 |
| Component | `rustui::gpui_component::input::ReplaceAll::from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3909 |
| Component | `rustui::gpui_component::input::ReplaceAll::init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4167 |
| Component | `rustui::gpui_component::input::ReplaceAll::into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3910 |
| Component | `rustui::gpui_component::input::ReplaceAll::name` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3911 |
| Component | `rustui::gpui_component::input::ReplaceAll::name_for_type` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3912 |
| Component | `rustui::gpui_component::input::ReplaceAll::partial_eq` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3913 |
| Component | `rustui::gpui_component::input::ReplaceAll::to_owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3914 |
| Component | `rustui::gpui_component::input::ReplaceAll::try_from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3915 |
| Component | `rustui::gpui_component::input::ReplaceAll::try_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3916 |
| Component | `rustui::gpui_component::input::ReplaceAll::type_id` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3917 |
| Component | `rustui::gpui_component::input::ReplaceAll::vzip` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3918 |
| Component | `rustui::gpui_component::input::ReplaceNext` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 36 | 3226, 3235, 3242, 3249, 3258, 3269, 3277, 3286, 3295, 3306, 3318, 3326, 3329, 3355, 3363, 3374, 3385, 3396, 3407, 3421, 3429, 3440, 3451, 3462, 3470, 3481, 3492, 3500, 3663, 3674, 3685, 3696, 3707, 3718, 3729, 4078 |
| Component | `rustui::gpui_component::input::ReplaceNext::ALIGN` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3740 |
| Component | `rustui::gpui_component::input::ReplaceNext::Error` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4113–4114 |
| Component | `rustui::gpui_component::input::ReplaceNext::Init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4115 |
| Component | `rustui::gpui_component::input::ReplaceNext::Output` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4116 |
| Component | `rustui::gpui_component::input::ReplaceNext::Owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4117 |
| Component | `rustui::gpui_component::input::ReplaceNext::__clone_box` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3919 |
| Component | `rustui::gpui_component::input::ReplaceNext::action_json_schema` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3920 |
| Component | `rustui::gpui_component::input::ReplaceNext::borrow` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3921 |
| Component | `rustui::gpui_component::input::ReplaceNext::borrow_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3922 |
| Component | `rustui::gpui_component::input::ReplaceNext::boxed_clone` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3923 |
| Component | `rustui::gpui_component::input::ReplaceNext::build` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3924 |
| Component | `rustui::gpui_component::input::ReplaceNext::clone` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3925 |
| Component | `rustui::gpui_component::input::ReplaceNext::clone_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3926 |
| Component | `rustui::gpui_component::input::ReplaceNext::clone_to_uninit` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4168 |
| Component | `rustui::gpui_component::input::ReplaceNext::default` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3927 |
| Component | `rustui::gpui_component::input::ReplaceNext::deprecated_aliases` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3928 |
| Component | `rustui::gpui_component::input::ReplaceNext::deprecation_message` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3929 |
| Component | `rustui::gpui_component::input::ReplaceNext::deref` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4169 |
| Component | `rustui::gpui_component::input::ReplaceNext::deref_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4170 |
| Component | `rustui::gpui_component::input::ReplaceNext::documentation` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3930 |
| Component | `rustui::gpui_component::input::ReplaceNext::drop` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4171 |
| Component | `rustui::gpui_component::input::ReplaceNext::eq` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3931 |
| Component | `rustui::gpui_component::input::ReplaceNext::fmt` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3932 |
| Component | `rustui::gpui_component::input::ReplaceNext::from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3933 |
| Component | `rustui::gpui_component::input::ReplaceNext::init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4172 |
| Component | `rustui::gpui_component::input::ReplaceNext::into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3934 |
| Component | `rustui::gpui_component::input::ReplaceNext::name` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3935 |
| Component | `rustui::gpui_component::input::ReplaceNext::name_for_type` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3936 |
| Component | `rustui::gpui_component::input::ReplaceNext::partial_eq` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3937 |
| Component | `rustui::gpui_component::input::ReplaceNext::to_owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3938 |
| Component | `rustui::gpui_component::input::ReplaceNext::try_from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3939 |
| Component | `rustui::gpui_component::input::ReplaceNext::try_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3940 |
| Component | `rustui::gpui_component::input::ReplaceNext::type_id` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3941 |
| Component | `rustui::gpui_component::input::ReplaceNext::vzip` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3942 |
| Component | `rustui::gpui_component::input::ShowHover` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4200 |
| Component | `rustui::gpui_component::input::Spacer` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4201 |
| Component | `rustui::gpui_component::input::SpacerProvider` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4202 |
| Component | `rustui::gpui_component::input::SpellChecker` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4203 |
| Component | `rustui::gpui_component::input::Textarea` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3574 |
| Component | `rustui::gpui_component::input::default_context_menu` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3943 |
| Component | `rustui::gpui_component::input::spelling_context_menu` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3944 |
| Component | `rustui::gpui_component::kbd::Kbd` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3575 |
| Component | `rustui::gpui_component::kbd::Kbd::label` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3945 |
| Component | `rustui::gpui_component::label::Label` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3576 |
| Component | `rustui::gpui_component::label::Label::id` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3946 |
| Component | `rustui::gpui_component::link::Link` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3577 |
| Component | `rustui::gpui_component::list::List` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3578 |
| Component | `rustui::gpui_component::list::ListItem` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3579 |
| Component | `rustui::gpui_component::live_region` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4073 |
| Component | `rustui::gpui_component::live_region::LiveRegion` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 37 | 3210, 3212, 3214, 3217, 3259, 3296, 3307, 3331–3332, 3339, 3346–3348, 3364, 3375, 3386, 3397, 3408, 3430, 3441, 3452, 3471, 3482, 3501, 3505, 3508, 3580, 3655–3656, 3664, 3675, 3686, 3697, 3708, 3719, 3730, 4079 |
| Component | `rustui::gpui_component::live_region::LiveRegion::ALIGN` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3741 |
| Component | `rustui::gpui_component::live_region::LiveRegion::Element` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4118 |
| Component | `rustui::gpui_component::live_region::LiveRegion::Error` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4119–4120 |
| Component | `rustui::gpui_component::live_region::LiveRegion::Init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4121 |
| Component | `rustui::gpui_component::live_region::LiveRegion::Output` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4122 |
| Component | `rustui::gpui_component::live_region::LiveRegion::PrepaintState` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4123 |
| Component | `rustui::gpui_component::live_region::LiveRegion::RequestLayoutState` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4124 |
| Component | `rustui::gpui_component::live_region::LiveRegion::a11y_role` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3947 |
| Component | `rustui::gpui_component::live_region::LiveRegion::assertive` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3948 |
| Component | `rustui::gpui_component::live_region::LiveRegion::borrow` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3949 |
| Component | `rustui::gpui_component::live_region::LiveRegion::borrow_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3950 |
| Component | `rustui::gpui_component::live_region::LiveRegion::button_text_size` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3951 |
| Component | `rustui::gpui_component::live_region::LiveRegion::deref` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4173 |
| Component | `rustui::gpui_component::live_region::LiveRegion::deref_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4174 |
| Component | `rustui::gpui_component::live_region::LiveRegion::drop` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4175 |
| Component | `rustui::gpui_component::live_region::LiveRegion::focus_ring_style` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3952 |
| Component | `rustui::gpui_component::live_region::LiveRegion::from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3953 |
| Component | `rustui::gpui_component::live_region::LiveRegion::id` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3954 |
| Component | `rustui::gpui_component::live_region::LiveRegion::init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4176 |
| Component | `rustui::gpui_component::live_region::LiveRegion::input_h` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3955 |
| Component | `rustui::gpui_component::live_region::LiveRegion::input_pl` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3956 |
| Component | `rustui::gpui_component::live_region::LiveRegion::input_pr` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3957 |
| Component | `rustui::gpui_component::live_region::LiveRegion::input_px` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3958 |
| Component | `rustui::gpui_component::live_region::LiveRegion::input_py` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3959 |
| Component | `rustui::gpui_component::live_region::LiveRegion::input_size` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3960 |
| Component | `rustui::gpui_component::live_region::LiveRegion::input_text_size` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3961 |
| Component | `rustui::gpui_component::live_region::LiveRegion::into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3962 |
| Component | `rustui::gpui_component::live_region::LiveRegion::into_element` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3963 |
| Component | `rustui::gpui_component::live_region::LiveRegion::list_px` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3964 |
| Component | `rustui::gpui_component::live_region::LiveRegion::list_py` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3965 |
| Component | `rustui::gpui_component::live_region::LiveRegion::list_size` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3966 |
| Component | `rustui::gpui_component::live_region::LiveRegion::new` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3967 |
| Component | `rustui::gpui_component::live_region::LiveRegion::paint` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3968 |
| Component | `rustui::gpui_component::live_region::LiveRegion::popover_style` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3969 |
| Component | `rustui::gpui_component::live_region::LiveRegion::prepaint` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3970 |
| Component | `rustui::gpui_component::live_region::LiveRegion::request_layout` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3971 |
| Component | `rustui::gpui_component::live_region::LiveRegion::rounded_full_style` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3972 |
| Component | `rustui::gpui_component::live_region::LiveRegion::size_with` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3973 |
| Component | `rustui::gpui_component::live_region::LiveRegion::source_location` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3974 |
| Component | `rustui::gpui_component::live_region::LiveRegion::style` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3975 |
| Component | `rustui::gpui_component::live_region::LiveRegion::table_cell_size` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3976 |
| Component | `rustui::gpui_component::live_region::LiveRegion::try_from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3977 |
| Component | `rustui::gpui_component::live_region::LiveRegion::try_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3978 |
| Component | `rustui::gpui_component::live_region::LiveRegion::type_id` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3979 |
| Component | `rustui::gpui_component::live_region::LiveRegion::vzip` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3980 |
| Component | `rustui::gpui_component::live_region::LiveRegion::write_a11y_info` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3981 |
| Component | `rustui::gpui_component::marker::Marker` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3581 |
| Component | `rustui::gpui_component::marker::MarkerContent` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3582 |
| Component | `rustui::gpui_component::marker::MarkerIcon` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3583 |
| Component | `rustui::gpui_component::menu::ContextMenu` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 3 | 3506, 3584, 4211 |
| Component | `rustui::gpui_component::menu::PopupMenu::accessibility_label` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3982 |
| Component | `rustui::gpui_component::menu::PopupMenuItem::ElementItem::accessibility_label` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4066 |
| Component | `rustui::gpui_component::menu::PopupMenuItem::Item::danger` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4067 |
| Component | `rustui::gpui_component::menu::PopupMenuItem::accessibility_label` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3983 |
| Component | `rustui::gpui_component::menu::PopupMenuItem::danger` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3984 |
| Component | `rustui::gpui_component::menu::ShowContextMenu` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 36 | 3227, 3236, 3243, 3250, 3260, 3270, 3278, 3287, 3297, 3308, 3319, 3327, 3330, 3356, 3365, 3376, 3387, 3398, 3409, 3422, 3431, 3442, 3453, 3463, 3472, 3483, 3493, 3502, 3665, 3676, 3687, 3698, 3709, 3720, 3731, 4080 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::ALIGN` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3742 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::Error` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4125–4126 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::Init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4127 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::Output` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4128 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::Owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4129 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::__clone_box` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3985 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::action_json_schema` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3986 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::borrow` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3987 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::borrow_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3988 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::boxed_clone` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3989 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::build` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3990 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::clone` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3991 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::clone_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3992 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::clone_to_uninit` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4177 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::default` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3993 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::deprecated_aliases` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3994 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::deprecation_message` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3995 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::deref` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4178 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::deref_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4179 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::documentation` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3996 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::drop` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4180 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::eq` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3997 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::fmt` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3998 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3999 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4181 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4000 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::name` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4001 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::name_for_type` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4002 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::partial_eq` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4003 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::to_owned` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4004 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::try_from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4005 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::try_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4006 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::type_id` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4007 |
| Component | `rustui::gpui_component::menu::ShowContextMenu::vzip` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4008 |
| Component | `rustui::gpui_component::message::Message` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3585 |
| Component | `rustui::gpui_component::message::MessageAvatar` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3586 |
| Component | `rustui::gpui_component::message::MessageContent` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3587 |
| Component | `rustui::gpui_component::message::MessageFooter` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3588 |
| Component | `rustui::gpui_component::message::MessageGroup` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3589 |
| Component | `rustui::gpui_component::message::MessageHeader` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3590 |
| Component | `rustui::gpui_component::message_scroller::MessageScroller` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3591 |
| Component | `rustui::gpui_component::message_scroller::MessageScrollerState::scroll_to_offset` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4009 |
| Component | `rustui::gpui_component::message_scroller::MessageScrollerState::with_uniform_item_height` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4010 |
| Component | `rustui::gpui_component::notification::Notification` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3592 |
| Component | `rustui::gpui_component::pagination::Pagination` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3593 |
| Component | `rustui::gpui_component::plot::tooltip::Tooltip` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3594 |
| Component | `rustui::gpui_component::popover::Popover` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3595 |
| Component | `rustui::gpui_component::popover::Popover::boundary` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4011 |
| Component | `rustui::gpui_component::progress::Progress` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3596 |
| Component | `rustui::gpui_component::progress::ProgressCircle` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3597 |
| Component | `rustui::gpui_component::questionnaire::Questionnaire` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3598 |
| Component | `rustui::gpui_component::questionnaire::QuestionnaireActions` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3599 |
| Component | `rustui::gpui_component::questionnaire::QuestionnaireChoice` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3600 |
| Component | `rustui::gpui_component::questionnaire::QuestionnaireChoiceDescription` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3601 |
| Component | `rustui::gpui_component::questionnaire::QuestionnaireChoices` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3602 |
| Component | `rustui::gpui_component::questionnaire::QuestionnaireDescription` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3603 |
| Component | `rustui::gpui_component::questionnaire::QuestionnaireError` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3604 |
| Component | `rustui::gpui_component::questionnaire::QuestionnaireInput` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3605 |
| Component | `rustui::gpui_component::questionnaire::QuestionnaireItem` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3606 |
| Component | `rustui::gpui_component::questionnaire::QuestionnaireNext` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3607 |
| Component | `rustui::gpui_component::questionnaire::QuestionnairePrevious` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3608 |
| Component | `rustui::gpui_component::questionnaire::QuestionnaireProgress` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3609 |
| Component | `rustui::gpui_component::questionnaire::QuestionnaireSkip` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3610 |
| Component | `rustui::gpui_component::questionnaire::QuestionnaireSubmit` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3611 |
| Component | `rustui::gpui_component::questionnaire::QuestionnaireTitle` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3612 |
| Component | `rustui::gpui_component::radio::Radio` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3613 |
| Component | `rustui::gpui_component::radio::RadioGroup` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3614 |
| Component | `rustui::gpui_component::rating::Rating` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3615 |
| Component | `rustui::gpui_component::scroll::Scrollable` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3616 |
| Component | `rustui::gpui_component::scroll::ScrollbarPlacement` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4204 |
| Component | `rustui::gpui_component::searchable_list::SearchableListItem::render_highlighted` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4012 |
| Component | `rustui::gpui_component::searchable_list::SearchableListItem::render_highlighted` | [Component export or signature](../../../../crates/rustui-gpui-component/src/searchable_list.rs#L10) | 6 | 3745–3748, 4055–4056 |
| Component | `rustui::gpui_component::searchable_list::SearchableListItemElement` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 3617–3618 |
| Component | `rustui::gpui_component::select::Select` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3619 |
| Component | `rustui::gpui_component::select::Select::highlight_matches` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4013 |
| Component | `rustui::gpui_component::select::SelectItem::render_highlighted` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4014 |
| Component | `rustui::gpui_component::separator::Separator` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3620 |
| Component | `rustui::gpui_component::setting::SelectIndex` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 6 | 3229, 3237, 3251, 3279, 3350, 3352 |
| Component | `rustui::gpui_component::setting::SelectIndex::eq` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4015 |
| Component | `rustui::gpui_component::setting::SelectIndex::equivalent` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4016–4017 |
| Component | `rustui::gpui_component::setting::SelectIndex::fmt` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4018 |
| Component | `rustui::gpui_component::setting::SettingField` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3621 |
| Component | `rustui::gpui_component::setting::SettingGroup` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3622 |
| Component | `rustui::gpui_component::setting::SettingSection` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 27 | 3211, 3213, 3215, 3218, 3261, 3298, 3309, 3340, 3366, 3377, 3388, 3399, 3410, 3432, 3443, 3454, 3473, 3484, 3503, 3666, 3677, 3688, 3699, 3710, 3721, 3732, 4081 |
| Component | `rustui::gpui_component::setting::SettingSection::ALIGN` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3743 |
| Component | `rustui::gpui_component::setting::SettingSection::Error` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4130–4131 |
| Component | `rustui::gpui_component::setting::SettingSection::Init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4132 |
| Component | `rustui::gpui_component::setting::SettingSection::Output` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4133 |
| Component | `rustui::gpui_component::setting::SettingSection::borrow` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4019 |
| Component | `rustui::gpui_component::setting::SettingSection::borrow_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4020 |
| Component | `rustui::gpui_component::setting::SettingSection::deref` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4182 |
| Component | `rustui::gpui_component::setting::SettingSection::deref_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4183 |
| Component | `rustui::gpui_component::setting::SettingSection::drop` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4184 |
| Component | `rustui::gpui_component::setting::SettingSection::from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4021 |
| Component | `rustui::gpui_component::setting::SettingSection::init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4185 |
| Component | `rustui::gpui_component::setting::SettingSection::into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4022 |
| Component | `rustui::gpui_component::setting::SettingSection::new` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4023 |
| Component | `rustui::gpui_component::setting::SettingSection::page` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4024 |
| Component | `rustui::gpui_component::setting::SettingSection::pages` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4025 |
| Component | `rustui::gpui_component::setting::SettingSection::try_from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4026 |
| Component | `rustui::gpui_component::setting::SettingSection::try_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4027 |
| Component | `rustui::gpui_component::setting::SettingSection::type_id` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4028 |
| Component | `rustui::gpui_component::setting::SettingSection::vzip` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4029 |
| Component | `rustui::gpui_component::setting::Settings::section` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4030 |
| Component | `rustui::gpui_component::setting::Settings::state` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4031 |
| Component | `rustui::gpui_component::setting::SettingsState` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 28 | 3216, 3219, 3262, 3271, 3288, 3299, 3310, 3333, 3341, 3367, 3378, 3389, 3400, 3411, 3433, 3444, 3455, 3474, 3485, 3504, 3667, 3678, 3689, 3700, 3711, 3722, 3733, 4082 |
| Component | `rustui::gpui_component::setting::SettingsState::ALIGN` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3744 |
| Component | `rustui::gpui_component::setting::SettingsState::Error` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 2 | 4134–4135 |
| Component | `rustui::gpui_component::setting::SettingsState::Init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4136 |
| Component | `rustui::gpui_component::setting::SettingsState::Output` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4137 |
| Component | `rustui::gpui_component::setting::SettingsState::borrow` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4032 |
| Component | `rustui::gpui_component::setting::SettingsState::borrow_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4033 |
| Component | `rustui::gpui_component::setting::SettingsState::deref` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4186 |
| Component | `rustui::gpui_component::setting::SettingsState::deref_mut` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4187 |
| Component | `rustui::gpui_component::setting::SettingsState::drop` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4188 |
| Component | `rustui::gpui_component::setting::SettingsState::focus_handle` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4034 |
| Component | `rustui::gpui_component::setting::SettingsState::from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4035 |
| Component | `rustui::gpui_component::setting::SettingsState::init` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4189 |
| Component | `rustui::gpui_component::setting::SettingsState::into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4036 |
| Component | `rustui::gpui_component::setting::SettingsState::new` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4037 |
| Component | `rustui::gpui_component::setting::SettingsState::selected_index` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4038 |
| Component | `rustui::gpui_component::setting::SettingsState::set_query` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4039 |
| Component | `rustui::gpui_component::setting::SettingsState::set_selected_index` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4040 |
| Component | `rustui::gpui_component::setting::SettingsState::try_from` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4041 |
| Component | `rustui::gpui_component::setting::SettingsState::try_into` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4042 |
| Component | `rustui::gpui_component::setting::SettingsState::type_id` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4043 |
| Component | `rustui::gpui_component::setting::SettingsState::vzip` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4044 |
| Component | `rustui::gpui_component::sheet::Sheet` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3623 |
| Component | `rustui::gpui_component::shimmer::ShimmerText` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3624 |
| Component | `rustui::gpui_component::sidebar::Sidebar` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3625 |
| Component | `rustui::gpui_component::sidebar::SidebarFooter` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3626 |
| Component | `rustui::gpui_component::sidebar::SidebarGroup` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 8 | 3342–3345, 4212–4215 |
| Component | `rustui::gpui_component::sidebar::SidebarGroup::suffix` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4045 |
| Component | `rustui::gpui_component::sidebar::SidebarHeader` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3627 |
| Component | `rustui::gpui_component::sidebar::SidebarMenu` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3628 |
| Component | `rustui::gpui_component::sidebar::SidebarMenuItem` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3629 |
| Component | `rustui::gpui_component::skeleton::Skeleton` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3630 |
| Component | `rustui::gpui_component::slider::Slider` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3631 |
| Component | `rustui::gpui_component::slider::Slider::tab_index` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4046 |
| Component | `rustui::gpui_component::slider::Slider::tab_stop` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4047 |
| Component | `rustui::gpui_component::slider::ValueMapping` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4205 |
| Component | `rustui::gpui_component::speech::SpeechButton` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3632 |
| Component | `rustui::gpui_component::speech::SpeechWaveform` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3633 |
| Component | `rustui::gpui_component::status_bar::StatusBar` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3634 |
| Component | `rustui::gpui_component::stepper::Stepper` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3635 |
| Component | `rustui::gpui_component::stepper::StepperItem` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3636 |
| Component | `rustui::gpui_component::switch::Switch` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3637 |
| Component | `rustui::gpui_component::switch::Switch::label_side` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4048 |
| Component | `rustui::gpui_component::tab::Tab` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3638 |
| Component | `rustui::gpui_component::tab::Tab::track_focus` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4049 |
| Component | `rustui::gpui_component::tab::TabBar` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3639 |
| Component | `rustui::gpui_component::tab::TabBar::context_menu` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4050 |
| Component | `rustui::gpui_component::table::DataTable::scrollbar_mode` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4051 |
| Component | `rustui::gpui_component::table::Table` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3640 |
| Component | `rustui::gpui_component::table::TableBody` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3641 |
| Component | `rustui::gpui_component::table::TableCaption` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3642 |
| Component | `rustui::gpui_component::table::TableCell` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3643 |
| Component | `rustui::gpui_component::table::TableFooter` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3644 |
| Component | `rustui::gpui_component::table::TableHead` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3645 |
| Component | `rustui::gpui_component::table::TableHeader` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3646 |
| Component | `rustui::gpui_component::table::TableRow` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3647 |
| Component | `rustui::gpui_component::table::TableRow::hover` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4052 |
| Component | `rustui::gpui_component::table::TableRow::id` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4053 |
| Component | `rustui::gpui_component::tag::Tag` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3648 |
| Component | `rustui::gpui_component::text::TextView` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 3 | 3507, 3649, 4210 |
| Component | `rustui::gpui_component::text::TextView::link` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4054 |
| Component | `rustui::gpui_component::theme::ThemeColor::list_highlight_foreground` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4068 |
| Component | `rustui::gpui_component::theme::ThemeConfigColors::list_highlight_foreground` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4069 |
| Component | `rustui::gpui_component::theme::ThemeLoadError` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3208 |
| Component | `rustui::gpui_component::theme::ThemeLoadError::message` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4070 |
| Component | `rustui::gpui_component::theme::ThemeLoadError::path` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4071 |
| Component | `rustui::gpui_component::theme::ThemeTokens::list_highlight_foreground` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 4072 |
| Component | `rustui::gpui_component::time_field::TimeField` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3650 |
| Component | `rustui::gpui_component::toolbar::Toolbar` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3651 |
| Component | `rustui::gpui_component::toolbar::ToolbarGroup` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3652 |
| Component | `rustui::gpui_component::tooltip::Tooltip` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3653 |
| Component | `rustui::gpui_component::tree::Tree` | [Component re-export](../../../../crates/rustui/src/lib.rs#L80) | 1 | 3654 |

## Kit consumer review

Keep [`rustui::gpui_component`](../../../../crates/rustui/src/lib.rs#L80) through U-2 under option B (15 Dec 2026). Review removals and changed signatures first. No entry here grants compatibility approval. **K** below denotes that public crate path. The comparison runs from the shipped v0.6.0 snapshots to the saved foundation report at `1b1f86d2`. Pristine upstream serves a separate origin check.

| Snapshot | Removals | Changed pairs | Additions |
|---|---:|---:|---:|
| Base via Component | 26 | 32 | 1,142 |
| Component | 18 | 17 | 999 |
| Total | 44 | 49 | 2,141 |

The [exposure index](#for-review) gives the 2,185 removal and addition routes. The 49 pairs come separately from the [82-pair table](#changed-pairs). Each old declaration below occurs in the corresponding shipped snapshot, including repeated associated types. Numbers identify report lines. A replacement line points to the current form and does not explain its origin by itself. The cause column carries forward only the earlier [group evidence](#evidence-backed-groups) or linked pair evidence. Consumer actions describe affected uses, without assuming every caller breaks.

### Removals to review

| Item · old line | Public path or receiver | v0.6.0 → now (new line) | Cause | Consumer impact |
|---|---|---|---|---|
| From · 3019 | `K::calendar::Date` | tuple elements `chrono::NaiveDate` → `jiff::civil::Date` (150) | Chrono-to-jiff constructors, conversions and variants | Convert both endpoints before calling from or into. |
| From · 3020 | `K::calendar::Date` | input `chrono::NaiveDate` → `jiff::civil::Date` (153) | Chrono-to-jiff constructors, conversions and variants | Convert the value before calling from or into. |
| Freeze · 3021 | `K::calendar::CalendarState` | positive → `!Freeze` (100) | Calendar month-grid storage | Do not assume the type is free of interior mutability. |
| Send · 3026 | `K::slider::SliderState` | positive → `!Send` (102) | UNEXPLAINED | Keep the value on its owning thread. |
| Sync · 3030 | `K::slider::SliderState` | positive → `!Sync` (105) | UNEXPLAINED | Do not share a reference across threads without synchronization. |
| RefUnwindSafe · 3036 | `K::slider::SliderState` | positive → `!RefUnwindSafe` (109) | UNEXPLAINED | Recheck shared captures across catch_unwind. |
| UnwindSafe · 3037 | `K::slider::SliderState` | positive → `!UnwindSafe` (112) | UNEXPLAINED | Recheck by-value captures across catch_unwind. |
| IntoElement · 3045 | `K::scroll::Scrollbar` | specific impl → blanket impl for Element (619) | UNEXPLAINED | Check the Element bound on generic uses. Conversion still appears. |
| IntoElement · 3048 | `K::VirtualList` | specific impl → blanket impl for Element (622) | UNEXPLAINED | Check the Element bound on generic uses. Conversion still appears. |
| IntoElement · 3049 | `K::plot::PlotAppearScope` | specific impl → blanket impl for Element (623) | UNEXPLAINED | Check the Element bound on generic uses. Conversion still appears. |
| From · 3058 | `K::calendar::Matcher` | predicate argument `chrono::NaiveDate` → `jiff::civil::Date` (322) | Chrono-to-jiff constructors, conversions and variants | Accept a borrowed jiff date in the predicate. |
| IntoElement · 3059 | `K::scroll::ScrollableMask` | specific impl → blanket impl for Element (618) | UNEXPLAINED | Check the Element bound on generic uses. Conversion still appears. |
| IntoElement · 3060 | `K::plot::PlotElement` | specific impl → blanket impl for Element (624) | UNEXPLAINED | Check the Element bound on generic uses. Conversion still appears. |
| IntoElement · 3071 | `K::resizable::ResizeHandle` | specific impl → blanket impl for Element (615) | Explicit IntoElement to the Fast blanket implementation | Check the Element bound on generic uses. Conversion still appears. |
| from · 3104 | `K::calendar::Date::from` | tuple elements `chrono::NaiveDate` → `jiff::civil::Date` (1276) | Chrono-to-jiff constructors, conversions and variants | Convert both endpoints before calling from or into. |
| from · 3105 | `K::calendar::Date::from` | input `chrono::NaiveDate` → `jiff::civil::Date` (1277) | Chrono-to-jiff constructors, conversions and variants | Convert the value before calling from or into. |
| into_element · 3138 | `K::resizable::ResizeHandle::into_element` | `Self::Element` → `<T as IntoElement>::Element` (1826) | Explicit IntoElement to the Fast blanket implementation | Check associated-type constraints. The blanket result is the receiver. |
| Range · 3141 | `K::calendar::Date::Range` | both endpoints `chrono::NaiveDate` → `jiff::civil::Date` (2800) | Chrono-to-jiff constructors, conversions and variants | Update construction and destructuring, preserving any Option layer. |
| Single · 3142 | `K::calendar::Date::Single` | payload `chrono::NaiveDate` → `jiff::civil::Date` (2801) | Chrono-to-jiff constructors, conversions and variants | Update construction and destructuring, preserving any Option layer. |
| Custom · 3143 | `K::calendar::Matcher::Custom` | predicate argument `chrono::NaiveDate` → `jiff::civil::Date` (2804) | UNEXPLAINED | Accept a borrowed jiff date in the predicate. |
| Change · 3144 | `K::time_field::TimeFieldEvent::Change` | event payload `chrono::NaiveTime` → `jiff::civil::Time` (2812) | UNEXPLAINED | Handle a civil time in the change listener. |
| Element · 3155 | `K::resizable::ResizeHandle::Element` | `ResizeHandle<T, E>` → blanket receiver `T` (2864) | Explicit IntoElement to the Fast blanket implementation | Check associated-type constraints. The blanket result is the receiver. |
| Extras · 3156 | `<K::input::InputMode as K::input::InputModeKind>::Extras` | `()` → `TextareaExtras` (2890) | Input mode decoration storage | Remove unit equality constraints and unit initializers. |
| Extras · 3157 | `<K::input::InputMode as K::input::InputModeKind>::Extras` | `()` → `TextareaExtras` (2891) | Input mode decoration storage | Remove unit equality constraints and unit initializers. |
| Extras · 3158 | `<K::input::TextareaMode as K::input::InputModeKind>::Extras` | `()` → `TextareaExtras` (2919) | Input mode decoration storage | Remove unit equality constraints and unit initializers. |
| Extras · 3159 | `<K::input::TextareaMode as K::input::InputModeKind>::Extras` | `()` → `TextareaExtras` (2920) | Input mode decoration storage | Remove unit equality constraints and unit initializers. |
| From · 4207 | `K::date_picker::DateTime` | tuple elements `chrono::NaiveDateTime` → `jiff::civil::DateTime` (3238) | Chrono-to-jiff constructors, conversions and variants | Convert both endpoints before calling from or into. |
| From · 4208 | `K::date_picker::DateTime` | input `chrono::NaiveDateTime` → `jiff::civil::DateTime` (3239) | Chrono-to-jiff constructors, conversions and variants | Convert the value before calling from or into. |
| Freeze · 4209 | `K::highlighter::SyntaxHighlighter` | positive → `!Freeze` (3209) | UNEXPLAINED | Do not assume the type is free of interior mutability. |
| IntoElement · 4210 | `K::text::TextView` | specific impl → blanket impl for Element (3507) | Explicit IntoElement to the Fast blanket implementation | Check the Element bound on generic uses. Conversion still appears. |
| IntoElement · 4211 | `K::menu::ContextMenu` | specific impl → blanket impl for Element (3506) | Explicit IntoElement to the Fast blanket implementation | Check the Element bound on generic uses. Conversion still appears. |
| Send · 4212 | `K::sidebar::SidebarGroup` | conditional on Vec<E> → `!Send` (3342) | UNEXPLAINED | Keep the value on its owning thread. |
| Sync · 4213 | `K::sidebar::SidebarGroup` | conditional on Vec<E> → `!Sync` (3343) | UNEXPLAINED | Do not share a reference across threads without synchronization. |
| RefUnwindSafe · 4214 | `K::sidebar::SidebarGroup` | conditional on Vec<E> → `!RefUnwindSafe` (3344) | UNEXPLAINED | Recheck shared captures across catch_unwind. |
| UnwindSafe · 4215 | `K::sidebar::SidebarGroup` | conditional on Vec<E> → `!UnwindSafe` (3345) | UNEXPLAINED | Recheck by-value captures across catch_unwind. |
| Freeze · 4216 | `K::chart::CandlestickChart` | conditional → `!Freeze` (3412) | UNEXPLAINED | Do not assume the type is free of interior mutability. |
| Unpin · 4217 | `K::chart::CandlestickChart` | conditional → also bounds `Option<(Pixels, OnceCell<ScaleBand<X>>)>` (3413) | UNEXPLAINED | Check the cache field bound before relying on the trait. |
| UnsafeUnpin · 4218 | `K::chart::CandlestickChart` | conditional → also bounds `Option<(Pixels, OnceCell<ScaleBand<X>>)>` (3414) | UNEXPLAINED | Check the cache field bound before relying on the trait. |
| from · 4219 | `K::date_picker::DateTime::from` | tuple elements `chrono::NaiveDateTime` → `jiff::civil::DateTime` (3810) | Chrono-to-jiff constructors, conversions and variants | Convert both endpoints before calling from or into. |
| from · 4220 | `K::date_picker::DateTime::from` | input `chrono::NaiveDateTime` → `jiff::civil::DateTime` (3811) | Chrono-to-jiff constructors, conversions and variants | Convert the value before calling from or into. |
| Range · 4221 | `K::date_picker::DateRangePresetValue::Range` | both endpoints `chrono::NaiveDate` → `jiff::civil::Date` (4062) | Chrono-to-jiff constructors, conversions and variants | Update construction and destructuring, preserving any Option layer. |
| Single · 4222 | `K::date_picker::DateRangePresetValue::Single` | payload `chrono::NaiveDate` → `jiff::civil::Date` (4063) | Chrono-to-jiff constructors, conversions and variants | Update construction and destructuring, preserving any Option layer. |
| Range · 4223 | `K::date_picker::DateTime::Range` | both endpoints `chrono::NaiveDateTime` → `jiff::civil::DateTime` (4064) | Chrono-to-jiff constructors, conversions and variants | Update construction and destructuring, preserving any Option layer. |
| Single · 4224 | `K::date_picker::DateTime::Single` | payload `chrono::NaiveDateTime` → `jiff::civil::DateTime` (4065) | Chrono-to-jiff constructors, conversions and variants | Update construction and destructuring, preserving any Option layer. |

### Changed signatures to review

Use the [Component baseline](gpui-component-fast-rust.txt) `pub use` entries and the [calendar](../../../../crates/rustui-gpui-component/src/time/calendar.rs#L11), [scroll](../../../../crates/rustui-gpui-component/src/scroll/mod.rs#L4-L8), [time](../../../../crates/rustui-gpui-component/src/time/time_field.rs#L14), [virtual list](../../../../crates/rustui-gpui-component/src/lib.rs#L123) and [plot](../../../../crates/rustui-gpui-component/src/plot/mod.rs#L6) exports for the Base routes. Count each pair once. The [Component Calendar](../../../../crates/rustui-gpui-component/src/time/calendar.rs#L38) and [Editor](../../../../crates/rustui-gpui-component/src/input/editor.rs#L18) are distinct wrappers, so Base lines 3, 69 and 71 do not add routes. No Component export was identified for Base lines 37–42, 47–50, 73–78 or 83–86. The 20 Fast pairs belong to separate snapshots. In the table, `Element` on a receiver denotes its IntoElement associated type. The blanket parameter `T` denotes the complete receiver, independent of the receiver’s own generic names.

| Item · lines | Public path or receiver | v0.6.0 → now | Cause | Consumer impact |
|---|---|---|---|---|
| activate_date · 5–6 | `K::calendar::CalendarState::activate_date` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Pass the jiff value instead of its chrono counterpart. |
| days · 7–8 | `K::calendar::CalendarState::days` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Read civil dates in every returned grid cell. |
| keyboard_cursor · 9–10 | `K::calendar::CalendarState::keyboard_cursor` | `chrono::NaiveDate` → `jiff::civil::Date` | [Calendar keyboard cursor](#calendar-keyboard-cursor) | Handle a civil value inside the returned Option. |
| month_days · 11–12 | `K::calendar::CalendarState::month_days` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Read civil dates in every returned grid cell. |
| right_to_left · 13–14 | `K::calendar::CalendarState::right_to_left` | `(&self)` → `(&self, &App)` | [Calendar scoped direction](#calendar-scoped-direction) | Pass the current application context. |
| select_date · 15–16 | `K::calendar::CalendarState::select_date` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Pass the jiff value instead of its chrono counterpart. |
| set_keyboard_cursor · 17–18 | `K::calendar::CalendarState::set_keyboard_cursor` | `chrono::NaiveDate` → `jiff::civil::Date` | [Calendar keyboard cursor](#calendar-keyboard-cursor) | Wrap the civil date in Some or pass None. |
| today · 19–20 | `K::calendar::CalendarState::today` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Update the return annotation or convert the result. |
| end · 21–22 | `K::calendar::Date::end` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Handle a civil value inside the returned Option. |
| is_active · 23–24 | `K::calendar::Date::is_active` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Borrow a civil date at the call site. |
| is_in_range · 25–26 | `K::calendar::Date::is_in_range` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Borrow a civil date at the call site. |
| start · 27–28 | `K::calendar::Date::start` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Handle a civil value inside the returned Option. |
| custom · 29–30 | `K::calendar::Matcher::custom` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Accept a borrowed civil date in the callback. |
| interval · 31–32 | `K::calendar::Matcher::interval` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Supply civil dates for both endpoints. |
| matched · 33–34 | `K::calendar::Matcher::matched` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Borrow a civil date at the call site. |
| range · 35–36 | `K::calendar::Matcher::range` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Supply civil dates for both endpoints. |
| into_element · 43–44 | `K::scroll::ScrollableMask::into_element` | `Self::Element` → `<T as IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | Check projected return types. No conversion loss shown. |
| into_element · 45–46 | `K::scroll::Scrollbar::into_element` | `Self::Element` → `<T as IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | Check projected return types. No conversion loss shown. |
| set_time · 51–52 | `K::time_field::TimeFieldState::set_time` | `chrono::NaiveTime` → `jiff::civil::Time` | [Civil date and time types](#civil-date-and-time-types) | Pass the jiff value instead of its chrono counterpart. |
| time · 53–54 | `K::time_field::TimeFieldState::time` | `chrono::NaiveTime` → `jiff::civil::Time` | [Civil date and time types](#civil-date-and-time-types) | Update the return annotation or convert the result. |
| truncate · 55–56 | `K::time_field::TimePrecision::truncate` | `chrono::NaiveTime` → `jiff::civil::Time` | [Civil date and time types](#civil-date-and-time-types) | Convert both the argument and the result at chrono boundaries. |
| into_element · 57–58 | `K::VirtualList::into_element` | `Self::Element` → `<T as IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | Check projected return types. No conversion loss shown. |
| get · 59–60 | `K::plot::PathCache::get` | `scene::Path<Pixels>` → `path_builder::Path` | [Kit plot path type](#kit-plot-path-type) | Change the builder return type and cached result. |
| into_element · 61–62 | `K::plot::PlotAppearScope::into_element` | `Self::Element` → `<T as IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | Check projected return types. No conversion loss shown. |
| into_element · 63–64 | `K::plot::PlotElement::into_element` | `Self::Element` → `<T as IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | Check projected return types. No conversion loss shown. |
| polygon · 65–66 | `K::plot::polygon` | `scene::Path<Pixels>` → `path_builder::Path` | [Kit plot path type](#kit-plot-path-type) | Drop the pixel type argument on the returned path. |
| sankey_link_path · 67–68 | `K::plot::shape::sankey_link_path` | `scene::Path<Pixels>` → `path_builder::Path` | [Kit plot path type](#kit-plot-path-type) | Drop the pixel type argument on the returned path. |
| Element · 79–80 | `K::scroll::ScrollableMask::Element` | `ScrollableMask<H>` → blanket `T` | [Blanket IntoElement](#blanket-intoelement) | The projection still resolves to the receiver. Check generic bounds. |
| Element · 81–82 | `K::scroll::Scrollbar::Element` | `Scrollbar` → blanket `T` | [Blanket IntoElement](#blanket-intoelement) | The projection still resolves to the receiver. Check generic bounds. |
| Element · 87–88 | `K::VirtualList::Element` | `VirtualList` → blanket `T` | [Blanket IntoElement](#blanket-intoelement) | The projection still resolves to the receiver. Check generic bounds. |
| Element · 89–90 | `K::plot::PlotAppearScope::Element` | `PlotAppearScope` → blanket `T` | [Blanket IntoElement](#blanket-intoelement) | The projection still resolves to the receiver. Check generic bounds. |
| Element · 91–92 | `K::plot::PlotElement::Element` | `PlotElement<P>` → blanket `T` | [Blanket IntoElement](#blanket-intoelement) | The projection still resolves to the receiver. Check generic bounds. |
| first_day_of_week · 3172–3173 | `K::calendar::Calendar::first_day_of_week` | `chrono::Weekday` → `jiff::civil::Weekday` | [Civil date and time types](#civil-date-and-time-types) | Pass the jiff value instead of its chrono counterpart. |
| default_time · 3174–3175 | `K::date_picker::DatePickerState::default_time` | `chrono::NaiveTime` → `jiff::civil::Time` | [Civil date and time types](#civil-date-and-time-types) | Pass the jiff value instead of its chrono counterpart. |
| first_day_of_week · 3176–3177 | `K::date_picker::DatePickerState::first_day_of_week` | `chrono::Weekday` → `jiff::civil::Weekday` | [Civil date and time types](#civil-date-and-time-types) | Pass the jiff value instead of its chrono counterpart. |
| set_week_start · 3178–3179 | `K::date_picker::DatePickerState::set_week_start` | `chrono::Weekday` → `jiff::civil::Weekday` | [Date Picker week start](#date-picker-week-start) | Pass the jiff value instead of its chrono counterpart. |
| week_start · 3180–3181 | `K::date_picker::DatePickerState::week_start` | `chrono::Weekday` → `jiff::civil::Weekday` | [Date Picker week start](#date-picker-week-start) | Update the return annotation or convert the result. |
| range · 3182–3183 | `K::date_picker::DateRangePreset::range` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Supply civil dates for both endpoints. |
| single · 3184–3185 | `K::date_picker::DateRangePreset::single` | `chrono::NaiveDate` → `jiff::civil::Date` | [Civil date and time types](#civil-date-and-time-types) | Pass the jiff value instead of its chrono counterpart. |
| end · 3186–3187 | `K::date_picker::DateTime::end` | `chrono::NaiveDateTime` → `jiff::civil::DateTime` | [Civil date and time types](#civil-date-and-time-types) | Handle a civil value inside the returned Option. |
| start · 3188–3189 | `K::date_picker::DateTime::start` | `chrono::NaiveDateTime` → `jiff::civil::DateTime` | [Civil date and time types](#civil-date-and-time-types) | Handle a civil value inside the returned Option. |
| description · 3190–3191 | `K::dialog::AlertDialog::description` | `IntoElement` → `IntoElement + 'static` | [Dialog labels](#dialog-labels) | Own any borrowed label data that would expire. |
| title · 3192–3193 | `K::dialog::AlertDialog::title` | `IntoElement` → `IntoElement + 'static` | [Dialog labels](#dialog-labels) | Own any borrowed label data that would expire. |
| title · 3194–3195 | `K::dialog::Dialog::title` | `IntoElement` → `IntoElement + 'static` | [Dialog labels](#dialog-labels) | Own any borrowed label data that would expire. |
| into_element · 3196–3197 | `K::menu::ContextMenu::into_element` | `Self::Element` → `<T as IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | Check projected return types. No conversion loss shown. |
| into_element · 3198–3199 | `K::text::TextView::into_element` | `Self::Element` → `<T as IntoElement>::Element` | [Blanket IntoElement](#blanket-intoelement) | Check projected return types. No conversion loss shown. |
| context_menu · 3200–3201 | `K::tree::Tree::context_menu` | `Context<TreeState>` → `Context<PopupMenu>` | [Tree submenu context](#tree-submenu-context) | Update the callback and capture the tree handle separately if needed. |
| Element · 3202–3203 | `K::menu::ContextMenu::Element` | `ContextMenu<E>` → blanket `T` | [Blanket IntoElement](#blanket-intoelement) | The projection still resolves to the receiver. Check generic bounds. |
| Element · 3204–3205 | `K::text::TextView::Element` | `TextView` → blanket `T` | [Blanket IntoElement](#blanket-intoelement) | The projection still resolves to the receiver. Check generic bounds. |

### Reachable additions by module

Group the addition lines in [For review](#for-review) by the first module after K. Root items, including their members, count under K. Use the listed route once per occurrence.

| Public module | Base | Component | Total |
|---|---:|---:|---:|
| `K::input` | 802 | 239 | 1041 |
| `K` | 34 | 126 | 160 |
| `K::diff` | 0 | 141 | 141 |
| `K::setting` | 0 | 111 | 111 |
| `K::live_region` | 0 | 85 | 85 |
| `K::menu` | 0 | 78 | 78 |
| `K::scroll` | 75 | 2 | 77 |
| `K::slider` | 72 | 4 | 76 |
| `K::text` | 67 | 3 | 70 |
| `K::grid_layout` | 66 | 0 | 66 |
| `K::chart` | 0 | 18 | 18 |
| `K::questionnaire` | 0 | 15 | 15 |
| `K::calendar` | 11 | 1 | 12 |
| `K::command` | 0 | 12 | 12 |
| `K::table` | 0 | 11 | 11 |
| `K::sidebar` | 0 | 10 | 10 |
| `K::date_picker` | 0 | 9 | 9 |
| `K::searchable_list` | 0 | 9 | 9 |
| `K::attachment` | 0 | 7 | 7 |
| `K::button` | 0 | 7 | 7 |
| `K::carousel` | 0 | 7 | 7 |
| `K::dialog` | 0 | 7 | 7 |
| `K::dock` | 1 | 6 | 7 |
| `K::empty` | 0 | 6 | 6 |
| `K::message` | 0 | 6 | 6 |
| `K::plot` | 5 | 1 | 6 |
| `K::resizable` | 6 | 0 | 6 |
| `K::theme` | 0 | 6 | 6 |
| `K::bubble` | 0 | 4 | 4 |
| `K::tab` | 0 | 4 | 4 |
| `K::highlighter` | 0 | 3 | 3 |
| `K::marker` | 0 | 3 | 3 |
| `K::message_scroller` | 0 | 3 | 3 |
| `K::select` | 0 | 3 | 3 |
| `K::tree` | 2 | 1 | 3 |
| `K::accordion` | 0 | 2 | 2 |
| `K::avatar` | 0 | 2 | 2 |
| `K::breadcrumb` | 0 | 2 | 2 |
| `K::checkbox` | 0 | 2 | 2 |
| `K::color_picker` | 0 | 2 | 2 |
| `K::combobox` | 0 | 2 | 2 |
| `K::form` | 0 | 2 | 2 |
| `K::kbd` | 0 | 2 | 2 |
| `K::label` | 0 | 2 | 2 |
| `K::list` | 0 | 2 | 2 |
| `K::popover` | 0 | 2 | 2 |
| `K::progress` | 0 | 2 | 2 |
| `K::radio` | 0 | 2 | 2 |
| `K::speech` | 0 | 2 | 2 |
| `K::stepper` | 0 | 2 | 2 |
| `K::switch` | 0 | 2 | 2 |
| `K::time_field` | 1 | 1 | 2 |
| `K::toolbar` | 0 | 2 | 2 |
| `K::alert` | 0 | 1 | 1 |
| `K::clipboard` | 0 | 1 | 1 |
| `K::collapsible` | 0 | 1 | 1 |
| `K::group_box` | 0 | 1 | 1 |
| `K::hover_card` | 0 | 1 | 1 |
| `K::link` | 0 | 1 | 1 |
| `K::notification` | 0 | 1 | 1 |
| `K::pagination` | 0 | 1 | 1 |
| `K::rating` | 0 | 1 | 1 |
| `K::separator` | 0 | 1 | 1 |
| `K::sheet` | 0 | 1 | 1 |
| `K::shimmer` | 0 | 1 | 1 |
| `K::skeleton` | 0 | 1 | 1 |
| `K::status_bar` | 0 | 1 | 1 |
| `K::tag` | 0 | 1 | 1 |
| `K::tooltip` | 0 | 1 | 1 |
| **Total** | 1,142 | 999 | 2,141 |

## Fast consumer review

**G** denotes [`rustui::gpui`](../../../../crates/rustui/src/lib.rs#L78-L80). Option B retains this re-export through U-2. Review removals and changed signatures first. This list grants no API approval. Compare shipped v0.6.0 with the saved report at `1b1f86d2`. Upstream origin is a separate question.

| Snapshot | Removals | Changed pairs | Additions | Total records |
|---|---:|---:|---:|---:|
| [Default](gpui-fast-default.txt) | 433 | 10 | 1,550 | 1,993 |
| [Test support](gpui-fast-test-support.txt) | 435 | 10 | 1,564 | 2,009 |
| Both snapshots, counting occurrences | 868 | 20 | 3,114 | 4,002 |
| Test-support-only surface within the second snapshot | 2 | 0 | 13 | 15 |

Use the [report ranges](#changed-pairs) as occurrence IDs. Within each configuration start with the committed listing minus its header, subtract removals and old signatures, then add additions and new signatures. Compare full lines as multisets. Every default delta recurs in test support. Of the 16 extra occurrences, 15 have no default counterpart on the corresponding side (15 of 2,009 test-support records). Line 6547 is the second copy of the same `IteratorRandom` implementation on `CursorStyleIter` already present once in default. The additional copy does not make the impl exclusive to tests.

The re-export exposes Fast’s crate surface. For impls use the receiver or the public trait, including `G::IntoElement` on strings. The shipped glob `pub use gpui::<<gpui_shared_string::*>>` supplies `G::SharedString`. For the old internal LayerContent spelling, review the conversion from the public `G::Scene` side. The listing does not establish a nameable public `fast::layers::scene` module. Generated records, including compiler traits, count even where callers cannot name a trait directly. Repeated rows identify separate report occurrences, not separate breakages.

### Fast removals to review

The item column identifies the declaration in the saved report. The path names its public receiver, member or trait route. The change column distinguishes a vanished type or member from a projection change or a lower occurrence count. Observing a replacement does not prove its cause. See the [changed pairs](#changed-pairs) for full signatures.

| Item · line | Configuration | Public path or receiver | v0.6.0 → now | Cause | Consumer impact |
|---|---|---|---|---|---|
| `PathVertex<P>` · 5799 | default | `G::PathVertex` | `repr(C) struct → absent` | UNEXPLAINED | Replace the old vertex layout and any ABI assumptions. |
| `Clone` · 5800 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Eq` · 5801 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `PartialEq` · 5802 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `From<Path<ScaledPixels>>` · 5803 | default | `G::Primitive` | `scaled Path → PaintedPath` | UNEXPLAINED | Convert the painted representation to Primitive. |
| `From<Path<ScaledPixels>>` · 5804 | default | `G::Primitive` | `scaled Path → PaintedPath` | UNEXPLAINED | Convert the painted representation to Primitive. |
| `From<Scene>` · 5805 | default | `G::Scene → G::LayerContent` | `internal LayerContent spelling → root export` | UNEXPLAINED | Conversion still appears. Use the root type if naming the result. |
| `Debug` · 5806 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Hash` · 5807 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Copy` · 5808 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Freeze` · 5809 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Send` · 5810 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `StructuralPartialEq` · 5811 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Sync` · 5812 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Unpin` · 5813 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `UnsafeUnpin` · 5814 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `RefUnwindSafe` · 5815 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `UnwindSafe` · 5816 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `IntoElement` · 5817 | default | `<&'static str as G::IntoElement>` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5818 | default | `<&'static str as G::IntoElement>` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5819 | default | `G::Anchored` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5820 | default | `G::Anchored` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5821 | default | `G::Anchored` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5822 | default | `G::AnyElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5823 | default | `G::AnyElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5824 | default | `G::AnyElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5825 | default | `G::ContainerQuery` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5826 | default | `G::ContainerQuery` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5827 | default | `G::ContainerQuery` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5828 | default | `G::Deferred` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5829 | default | `G::Deferred` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5830 | default | `G::Deferred` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5831 | default | `G::Div` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5832 | default | `G::Div` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5833 | default | `G::Div` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5834 | default | `G::Empty` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5835 | default | `G::Empty` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5836 | default | `G::Empty` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5837 | default | `G::ImageCacheElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5838 | default | `G::ImageCacheElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5839 | default | `G::ImageCacheElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5840 | default | `G::Img` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5841 | default | `G::Img` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5842 | default | `G::Img` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5843 | default | `G::InteractiveText` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5844 | default | `G::InteractiveText` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5845 | default | `G::InteractiveText` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5846 | default | `G::List` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5847 | default | `G::List` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5848 | default | `G::List` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5849 | default | `G::StyledText` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5850 | default | `G::StyledText` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5851 | default | `G::StyledText` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5852 | default | `G::Surface` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5853 | default | `G::Surface` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5854 | default | `G::Surface` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5855 | default | `G::Svg` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5856 | default | `G::Svg` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5857 | default | `G::Svg` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5858 | default | `G::Text` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5859 | default | `G::Text` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5860 | default | `G::Text` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5861 | default | `G::UniformList` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5862 | default | `G::UniformList` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5863 | default | `G::UniformList` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5864 | default | `<G::SharedString as G::IntoElement>` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5865 | default | `<G::SharedString as G::IntoElement>` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `inherent impl` · 5866 | default | `G::Path` | `generic impl → absent` | UNEXPLAINED | Review the individual removed path methods below. |
| `inherent impl` · 5867 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `IntoElement` · 5868 | default | `G::AnimationElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5869 | default | `G::AnimationElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5870 | default | `G::AnimationElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5871 | default | `G::SpringAnimationElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5872 | default | `G::SpringAnimationElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5873 | default | `G::SpringAnimationElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5874 | default | `G::Stateful` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5875 | default | `G::Stateful` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5876 | default | `G::Stateful` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `Clone` · 5877 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Clone` · 5878 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Debug` · 5879 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Debug` · 5880 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Freeze` · 5881 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Freeze` · 5882 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Send` · 5883 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Send` · 5884 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Sync` · 5885 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Sync` · 5886 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Unpin` · 5887 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Unpin` · 5888 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `UnsafeUnpin` · 5889 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `UnsafeUnpin` · 5890 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `RefUnwindSafe` · 5891 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `RefUnwindSafe` · 5892 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `UnwindSafe` · 5893 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `UnwindSafe` · 5894 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `equivalent::Equivalent<K>` · 5895 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `hashbrown::Equivalent<K>` · 5896 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `CastableFrom<ST, Initialized, Initialized>` · 5897 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `CastableFrom<ST, Initialized, Initialized>` · 5898 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `CastableFrom<ST, Initialized, Initialized>` · 5899 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `CastableFrom<ST, Uninit, Uninit>` · 5900 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `CastableFrom<ST, Uninit, Uninit>` · 5901 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `CastableFrom<ST, Uninit, Uninit>` · 5902 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Into<U>` · 5903 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Into<U>` · 5904 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Into<U>` · 5905 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `TryFrom<U>` · 5906 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `TryFrom<U>` · 5907 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `TryFrom<U>` · 5908 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `TryInto<U>` · 5909 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `TryInto<U>` · 5910 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `TryInto<U>` · 5911 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `IntoElement` · 5912 | default | `G::Canvas` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5913 | default | `G::Canvas` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 5914 | default | `G::Canvas` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `alloc::borrow::ToOwned` · 5915 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `alloc::borrow::ToOwned` · 5916 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `alloc::borrow::ToOwned` · 5917 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `core::any::Any` · 5918 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `core::any::Any` · 5919 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `core::any::Any` · 5920 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `core::borrow::Borrow<T>` · 5921 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `core::borrow::Borrow<T>` · 5922 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `core::borrow::Borrow<T>` · 5923 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `core::borrow::BorrowMut<T>` · 5924 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `core::borrow::BorrowMut<T>` · 5925 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `core::borrow::BorrowMut<T>` · 5926 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `CloneToUninit` · 5927 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `CloneToUninit` · 5928 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `CloneToUninit` · 5929 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `From<T>` · 5930 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `From<T>` · 5931 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `From<T>` · 5932 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `crossbeam_epoch::atomic::Pointable` · 5933 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `crossbeam_epoch::atomic::Pointable` · 5934 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `crossbeam_epoch::atomic::Pointable` · 5935 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `dyn_clone::DynClone` · 5936 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `dyn_clone::DynClone` · 5937 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `dyn_clone::DynClone` · 5938 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `either::into_either::IntoEither` · 5939 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `either::into_either::IntoEither` · 5940 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `either::into_either::IntoEither` · 5941 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `inherent impl` · 5942 | default | `G::Path` | `generic impl → absent` | UNEXPLAINED | Review the individual removed path methods below. |
| `objc2::rc::autorelease::AutoreleaseSafe` · 5943 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `objc2::rc::autorelease::AutoreleaseSafe` · 5944 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `objc2::rc::autorelease::AutoreleaseSafe` · 5945 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `tracing::instrument::Instrument` · 5946 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `tracing::instrument::Instrument` · 5947 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `tracing::instrument::Instrument` · 5948 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `tracing::instrument::WithSubscriber` · 5949 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `tracing::instrument::WithSubscriber` · 5950 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `tracing::instrument::WithSubscriber` · 5951 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `yoke::erased::ErasedDestructor` · 5952 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `yoke::erased::ErasedDestructor` · 5953 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `yoke::erased::ErasedDestructor` · 5954 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Read<Exclusive, BecauseExclusive>` · 5955 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Read<Exclusive, BecauseExclusive>` · 5956 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Read<Exclusive, BecauseExclusive>` · 5957 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `ppv_lite86::types::VZip<V>` · 5958 | default | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `ppv_lite86::types::VZip<V>` · 5959 | default | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `ppv_lite86::types::VZip<V>` · 5960 | default | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `ALIGN` · 5961 | default | `G::Path::ALIGN` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `ALIGN` · 5962 | default | `G::PathId::ALIGN` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `ALIGN` · 5963 | default | `G::PathVertex::ALIGN` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `into_any_element` · 5964 | default | `<&'static str as G::IntoElement>::into_any_element` | `2 → 0 receiver entries` | UNEXPLAINED | Use the blanket trait method. |
| `into_any_element` · 5965 | default | `<&'static str as G::IntoElement>::into_any_element` | `2 → 0 receiver entries` | UNEXPLAINED | Use the blanket trait method. |
| `into_element` · 5966 | default | `<&'static str as G::IntoElement>::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 5967 | default | `<&'static str as G::IntoElement>::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 5968 | default | `G::Anchored::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 5969 | default | `G::Anchored::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 5970 | default | `G::Anchored::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 5971 | default | `G::Anchored::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 5972 | default | `G::Anchored::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 5973 | default | `G::AnimationElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 5974 | default | `G::AnimationElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 5975 | default | `G::AnimationElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 5976 | default | `G::AnimationElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 5977 | default | `G::AnimationElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 5978 | default | `G::AnyElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 5979 | default | `G::AnyElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 5980 | default | `G::AnyElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 5981 | default | `G::AnyElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 5982 | default | `G::AnyElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 5983 | default | `G::Canvas::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 5984 | default | `G::Canvas::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 5985 | default | `G::Canvas::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 5986 | default | `G::Canvas::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 5987 | default | `G::Canvas::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 5988 | default | `G::ContainerQuery::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 5989 | default | `G::ContainerQuery::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 5990 | default | `G::ContainerQuery::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 5991 | default | `G::ContainerQuery::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 5992 | default | `G::ContainerQuery::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 5993 | default | `G::Deferred::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 5994 | default | `G::Deferred::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 5995 | default | `G::Deferred::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 5996 | default | `G::Deferred::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 5997 | default | `G::Deferred::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 5998 | default | `G::Div::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 5999 | default | `G::Div::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 6000 | default | `G::Div::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6001 | default | `G::Div::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6002 | default | `G::Div::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 6003 | default | `G::Empty::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 6004 | default | `G::Empty::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 6005 | default | `G::Empty::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6006 | default | `G::Empty::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6007 | default | `G::Empty::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 6008 | default | `G::ImageCacheElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 6009 | default | `G::ImageCacheElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 6010 | default | `G::ImageCacheElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6011 | default | `G::ImageCacheElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6012 | default | `G::ImageCacheElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 6013 | default | `G::Img::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 6014 | default | `G::Img::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 6015 | default | `G::Img::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6016 | default | `G::Img::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6017 | default | `G::Img::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 6018 | default | `G::InteractiveText::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 6019 | default | `G::InteractiveText::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 6020 | default | `G::InteractiveText::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6021 | default | `G::InteractiveText::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6022 | default | `G::InteractiveText::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 6023 | default | `G::List::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 6024 | default | `G::List::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 6025 | default | `G::List::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6026 | default | `G::List::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6027 | default | `G::List::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `__clone_box` · 6028 | default | `G::Path::__clone_box` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `borrow` · 6029 | default | `G::Path::borrow` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `borrow_mut` · 6030 | default | `G::Path::borrow_mut` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `clone` · 6031 | default | `G::Path::clone` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `clone_into` · 6032 | default | `G::Path::clone_into` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `fmt` · 6033 | default | `G::Path::fmt` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `from` · 6034 | default | `G::Path::from` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `into` · 6035 | default | `G::Path::into` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `to_owned` · 6036 | default | `G::Path::to_owned` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `try_from` · 6037 | default | `G::Path::try_from` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `try_into` · 6038 | default | `G::Path::try_into` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `type_id` · 6039 | default | `G::Path::type_id` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `vzip` · 6040 | default | `G::Path::vzip` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `clipped_bounds` · 6041 | default | `G::Path::clipped_bounds` | `clipped_bounds() → absent` | UNEXPLAINED | Compute clipping independently of the old path helper. |
| `curve_to` · 6042 | default | `G::Path::curve_to` | `Path method → PathBuilder method` | UNEXPLAINED | Build the curve before finishing the path. |
| `line_to` · 6043 | default | `G::Path::line_to` | `Path method → PathBuilder method` | UNEXPLAINED | Add segments to the builder. |
| `move_to` · 6044 | default | `G::Path::move_to` | `Path method → PathBuilder method` | UNEXPLAINED | Move the cursor on the builder. |
| `new` · 6045 | default | `G::Path::new` | `new(point) → absent` | UNEXPLAINED | Choose a builder and supply the starting point. |
| `push_triangle` · 6046 | default | `G::Path::push_triangle` | `push_triangle → absent` | UNEXPLAINED | Review direct triangle submission separately. |
| `scale` · 6047 | default | `G::Path::scale` | `scaled path result → absent` | UNEXPLAINED | Move scaling to the builder and check the transform. |
| `build_path` · 6048 | default | `G::PathBuilder::build_path` | `VertexBuffers helper → absent` | UNEXPLAINED | Replace the direct tessellation-buffer conversion. |
| `__clone_box` · 6049 | default | `G::PathId::__clone_box` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `borrow` · 6050 | default | `G::PathId::borrow` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `borrow_mut` · 6051 | default | `G::PathId::borrow_mut` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `clone` · 6052 | default | `G::PathId::clone` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `clone_into` · 6053 | default | `G::PathId::clone_into` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `eq` · 6054 | default | `G::PathId::eq` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `equivalent` · 6055 | default | `G::PathId::equivalent` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `equivalent` · 6056 | default | `G::PathId::equivalent` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `fmt` · 6057 | default | `G::PathId::fmt` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `from` · 6058 | default | `G::PathId::from` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `hash` · 6059 | default | `G::PathId::hash` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `into` · 6060 | default | `G::PathId::into` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `to_owned` · 6061 | default | `G::PathId::to_owned` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `try_from` · 6062 | default | `G::PathId::try_from` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `try_into` · 6063 | default | `G::PathId::try_into` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `type_id` · 6064 | default | `G::PathId::type_id` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `vzip` · 6065 | default | `G::PathId::vzip` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `__clone_box` · 6066 | default | `G::PathVertex::__clone_box` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `borrow` · 6067 | default | `G::PathVertex::borrow` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `borrow_mut` · 6068 | default | `G::PathVertex::borrow_mut` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `clone` · 6069 | default | `G::PathVertex::clone` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `clone_into` · 6070 | default | `G::PathVertex::clone_into` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `fmt` · 6071 | default | `G::PathVertex::fmt` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `from` · 6072 | default | `G::PathVertex::from` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `into` · 6073 | default | `G::PathVertex::into` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `to_owned` · 6074 | default | `G::PathVertex::to_owned` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `try_from` · 6075 | default | `G::PathVertex::try_from` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `try_into` · 6076 | default | `G::PathVertex::try_into` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `type_id` · 6077 | default | `G::PathVertex::type_id` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `vzip` · 6078 | default | `G::PathVertex::vzip` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `scale` · 6079 | default | `G::PathVertex::scale` | `scaled vertex result → absent` | UNEXPLAINED | Replace vertex-level scaling. |
| `from(Path<ScaledPixels>)` · 6080 | default | `G::Primitive` | `scaled Path → PaintedPath` | UNEXPLAINED | Convert the painted representation to Primitive. |
| `from(Path<ScaledPixels>)` · 6081 | default | `G::Primitive` | `scaled Path → PaintedPath` | UNEXPLAINED | Convert the painted representation to Primitive. |
| `into_any_element` · 6082 | default | `G::SpringAnimationElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 6083 | default | `G::SpringAnimationElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 6084 | default | `G::SpringAnimationElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6085 | default | `G::SpringAnimationElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6086 | default | `G::SpringAnimationElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 6087 | default | `G::Stateful::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 6088 | default | `G::Stateful::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 6089 | default | `G::Stateful::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6090 | default | `G::Stateful::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6091 | default | `G::Stateful::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 6092 | default | `G::StyledText::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 6093 | default | `G::StyledText::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 6094 | default | `G::StyledText::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6095 | default | `G::StyledText::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6096 | default | `G::StyledText::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 6097 | default | `G::Surface::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 6098 | default | `G::Surface::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 6099 | default | `G::Surface::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6100 | default | `G::Surface::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6101 | default | `G::Surface::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 6102 | default | `G::Svg::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 6103 | default | `G::Svg::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 6104 | default | `G::Svg::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6105 | default | `G::Svg::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6106 | default | `G::Svg::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 6107 | default | `G::Text::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 6108 | default | `G::Text::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 6109 | default | `G::Text::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6110 | default | `G::Text::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6111 | default | `G::Text::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 6112 | default | `G::UniformList::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 6113 | default | `G::UniformList::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 6114 | default | `G::UniformList::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6115 | default | `G::UniformList::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6116 | default | `G::UniformList::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `from(Scene)` · 6117 | default | `G::Scene → G::LayerContent` | `internal LayerContent spelling → root export` | UNEXPLAINED | Conversion still appears. Use the root type if naming the result. |
| `into_any_element` · 6118 | default | `<G::SharedString as G::IntoElement>::into_any_element` | `2 → 0 receiver entries` | UNEXPLAINED | Use the blanket trait method. |
| `into_any_element` · 6119 | default | `<G::SharedString as G::IntoElement>::into_any_element` | `2 → 0 receiver entries` | UNEXPLAINED | Use the blanket trait method. |
| `into_element` · 6120 | default | `<G::SharedString as G::IntoElement>::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 6121 | default | `<G::SharedString as G::IntoElement>::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `pad` · 6122 | default | `G::MonochromeSprite::pad` | `pad: u32 → absent` | UNEXPLAINED | Update struct literals for the new animation field. |
| `bounds` · 6123 | default | `G::Path::bounds` | `G::Bounds<P> field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `color` · 6124 | default | `G::Path::color` | `G::Background field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `content_mask` · 6125 | default | `G::Path::content_mask` | `G::ContentMask<P> field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `id` · 6126 | default | `G::Path::id` | `G::PathId field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `order` · 6127 | default | `G::Path::order` | `G::DrawOrder field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `vertices` · 6128 | default | `G::Path::vertices` | `alloc::vec::Vec<G::PathVertex<P>> field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `Fill` · 6129 | default | `G::PathStyle::Fill` | `lyon FillOptions → G::FillOptions` | UNEXPLAINED | Use Fast’s fill options in variant construction. |
| `Stroke` · 6130 | default | `G::PathStyle::Stroke` | `lyon StrokeOptions → G::StrokeOptions` | UNEXPLAINED | Use Fast’s stroke options in variant construction. |
| `content_mask` · 6131 | default | `G::PathVertex::content_mask` | `G::ContentMask<P> field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `st_position` · 6132 | default | `G::PathVertex::st_position` | `G::Point<f32> field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `xy_position` · 6133 | default | `G::PathVertex::xy_position` | `G::Point<P> field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `Path` · 6134 | default | `G::Primitive::Path` | `Path<ScaledPixels> → PaintedPath` | UNEXPLAINED | Update variant construction and pattern bindings. |
| `layers` · 6135 | default | `G::Scene::layers` | `internal SceneLayers path → G::SceneLayers` | UNEXPLAINED | Use the public type for the field. |
| `paths` · 6136 | default | `G::Scene::paths` | `Vec<Path<ScaledPixels>> → Vec<PaintedPath>` | UNEXPLAINED | Update the element type and iteration code. |
| `element_bounds` · 6137 | default | `G::Shadow::element_bounds` | `element_bounds → shape_bounds` | UNEXPLAINED | Review field access and struct literals. |
| `element_corner_radii` · 6138 | default | `G::Shadow::element_corner_radii` | `element_corner_radii → shape_corner_radii` | UNEXPLAINED | Review field access and struct literals. |
| `inset` · 6139 | default | `G::Shadow::inset` | `u32 → PaddedBool32` | UNEXPLAINED | Replace integer assignments and comparisons. |
| `PathId` · 6140 | default | `G::PathId` | `tuple struct → absent` | UNEXPLAINED | Remove the old numeric path ID dependency. |
| `Element` · 6141 | default | `<&'static str as G::IntoElement>::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6142 | default | `<&'static str as G::IntoElement>::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6143 | default | `G::Anchored::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6144 | default | `G::Anchored::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6145 | default | `G::Anchored::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6146 | default | `G::AnimationElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6147 | default | `G::AnimationElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6148 | default | `G::AnimationElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6149 | default | `G::AnyElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6150 | default | `G::AnyElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6151 | default | `G::AnyElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6152 | default | `G::Canvas::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6153 | default | `G::Canvas::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6154 | default | `G::Canvas::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6155 | default | `G::ContainerQuery::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6156 | default | `G::ContainerQuery::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6157 | default | `G::ContainerQuery::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6158 | default | `G::Deferred::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6159 | default | `G::Deferred::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6160 | default | `G::Deferred::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6161 | default | `G::Div::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6162 | default | `G::Div::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6163 | default | `G::Div::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6164 | default | `G::Empty::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6165 | default | `G::Empty::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6166 | default | `G::Empty::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6167 | default | `G::ImageCacheElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6168 | default | `G::ImageCacheElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6169 | default | `G::ImageCacheElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6170 | default | `G::Img::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6171 | default | `G::Img::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6172 | default | `G::Img::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6173 | default | `G::InteractiveText::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6174 | default | `G::InteractiveText::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6175 | default | `G::InteractiveText::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6176 | default | `G::List::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6177 | default | `G::List::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6178 | default | `G::List::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Error = <U as core::convert::TryFrom<T>>::Error` · 6179 | default | `G::Path::Error` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Error = never` · 6180 | default | `G::Path::Error` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Init = T` · 6181 | default | `G::Path::Init` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Owned = T` · 6182 | default | `G::Path::Owned` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Error = <U as core::convert::TryFrom<T>>::Error` · 6183 | default | `G::PathId::Error` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Error = never` · 6184 | default | `G::PathId::Error` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Init = T` · 6185 | default | `G::PathId::Init` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Owned = T` · 6186 | default | `G::PathId::Owned` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Error = <U as core::convert::TryFrom<T>>::Error` · 6187 | default | `G::PathVertex::Error` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Error = never` · 6188 | default | `G::PathVertex::Error` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Init = T` · 6189 | default | `G::PathVertex::Init` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Owned = T` · 6190 | default | `G::PathVertex::Owned` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `PathVertex_ScaledPixels` · 6191 | default | `G::PathVertex_ScaledPixels` | `alias → absent` | UNEXPLAINED | Remove the scaled vertex alias from signatures. |
| `Element` · 6192 | default | `G::SpringAnimationElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6193 | default | `G::SpringAnimationElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6194 | default | `G::SpringAnimationElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6195 | default | `G::Stateful::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6196 | default | `G::Stateful::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6197 | default | `G::Stateful::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6198 | default | `G::StyledText::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6199 | default | `G::StyledText::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6200 | default | `G::StyledText::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6201 | default | `G::Surface::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6202 | default | `G::Surface::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6203 | default | `G::Surface::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6204 | default | `G::Svg::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6205 | default | `G::Svg::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6206 | default | `G::Svg::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6207 | default | `G::Text::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6208 | default | `G::Text::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6209 | default | `G::Text::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6210 | default | `G::UniformList::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6211 | default | `G::UniformList::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6212 | default | `G::UniformList::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6213 | default | `<G::SharedString as G::IntoElement>::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 6214 | default | `<G::SharedString as G::IntoElement>::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `clone_to_uninit` · 6215 | default | `G::Path::clone_to_uninit` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `deref` · 6216 | default | `G::Path::deref` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `deref_mut` · 6217 | default | `G::Path::deref_mut` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `drop` · 6218 | default | `G::Path::drop` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `init` · 6219 | default | `G::Path::init` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `clone_to_uninit` · 6220 | default | `G::PathId::clone_to_uninit` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `deref` · 6221 | default | `G::PathId::deref` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `deref_mut` · 6222 | default | `G::PathId::deref_mut` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `drop` · 6223 | default | `G::PathId::drop` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `init` · 6224 | default | `G::PathId::init` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `clone_to_uninit` · 6225 | default | `G::PathVertex::clone_to_uninit` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `deref` · 6226 | default | `G::PathVertex::deref` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `deref_mut` · 6227 | default | `G::PathVertex::deref_mut` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `drop` · 6228 | default | `G::PathVertex::drop` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `init` · 6229 | default | `G::PathVertex::init` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `FillOptions` · 6230 | default | `G::FillOptions` | `lyon re-export → Fast struct` | UNEXPLAINED | Check constructors, fields and type identity. |
| `StrokeOptions` · 6231 | default | `G::StrokeOptions` | `lyon re-export → Fast struct` | UNEXPLAINED | Check constructors, fields and type identity. |
| `PathVertex<P>` · 7820 | test-support | `G::PathVertex` | `repr(C) struct → absent` | UNEXPLAINED | Replace the old vertex layout and any ABI assumptions. |
| `Clone` · 7821 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Eq` · 7822 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `PartialEq` · 7823 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `From<Path<ScaledPixels>>` · 7824 | test-support | `G::Primitive` | `scaled Path → PaintedPath` | UNEXPLAINED | Convert the painted representation to Primitive. |
| `From<Path<ScaledPixels>>` · 7825 | test-support | `G::Primitive` | `scaled Path → PaintedPath` | UNEXPLAINED | Convert the painted representation to Primitive. |
| `From<Scene>` · 7826 | test-support | `G::Scene → G::LayerContent` | `internal LayerContent spelling → root export` | UNEXPLAINED | Conversion still appears. Use the root type if naming the result. |
| `Debug` · 7827 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Hash` · 7828 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Copy` · 7829 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Freeze` · 7830 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Send` · 7831 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `StructuralPartialEq` · 7832 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Sync` · 7833 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Unpin` · 7834 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `UnsafeUnpin` · 7835 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `RefUnwindSafe` · 7836 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `UnwindSafe` · 7837 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `IntoElement` · 7838 | test-support | `<&'static str as G::IntoElement>` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7839 | test-support | `<&'static str as G::IntoElement>` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7840 | test-support | `G::Anchored` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7841 | test-support | `G::Anchored` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7842 | test-support | `G::Anchored` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7843 | test-support | `G::AnyElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7844 | test-support | `G::AnyElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7845 | test-support | `G::AnyElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7846 | test-support | `G::ContainerQuery` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7847 | test-support | `G::ContainerQuery` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7848 | test-support | `G::ContainerQuery` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7849 | test-support | `G::Deferred` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7850 | test-support | `G::Deferred` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7851 | test-support | `G::Deferred` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7852 | test-support | `G::Div` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7853 | test-support | `G::Div` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7854 | test-support | `G::Div` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7855 | test-support | `G::Empty` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7856 | test-support | `G::Empty` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7857 | test-support | `G::Empty` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7858 | test-support | `G::ImageCacheElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7859 | test-support | `G::ImageCacheElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7860 | test-support | `G::ImageCacheElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7861 | test-support | `G::Img` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7862 | test-support | `G::Img` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7863 | test-support | `G::Img` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7864 | test-support | `G::InteractiveText` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7865 | test-support | `G::InteractiveText` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7866 | test-support | `G::InteractiveText` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7867 | test-support | `G::List` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7868 | test-support | `G::List` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7869 | test-support | `G::List` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7870 | test-support | `G::StyledText` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7871 | test-support | `G::StyledText` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7872 | test-support | `G::StyledText` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7873 | test-support | `G::Surface` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7874 | test-support | `G::Surface` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7875 | test-support | `G::Surface` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7876 | test-support | `G::Svg` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7877 | test-support | `G::Svg` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7878 | test-support | `G::Svg` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7879 | test-support | `G::Text` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7880 | test-support | `G::Text` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7881 | test-support | `G::Text` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7882 | test-support | `G::UniformList` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7883 | test-support | `G::UniformList` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7884 | test-support | `G::UniformList` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7885 | test-support | `<G::SharedString as G::IntoElement>` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7886 | test-support | `<G::SharedString as G::IntoElement>` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `inherent impl` · 7887 | test-support | `G::Path` | `generic impl → absent` | UNEXPLAINED | Review the individual removed path methods below. |
| `inherent impl` · 7888 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `IntoElement` · 7889 | test-support | `G::AnimationElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7890 | test-support | `G::AnimationElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7891 | test-support | `G::AnimationElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7892 | test-support | `G::SpringAnimationElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7893 | test-support | `G::SpringAnimationElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7894 | test-support | `G::SpringAnimationElement` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7895 | test-support | `G::Stateful` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7896 | test-support | `G::Stateful` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7897 | test-support | `G::Stateful` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `Clone` · 7898 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Clone` · 7899 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Debug` · 7900 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Debug` · 7901 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Freeze` · 7902 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Freeze` · 7903 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Send` · 7904 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Send` · 7905 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Sync` · 7906 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Sync` · 7907 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Unpin` · 7908 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Unpin` · 7909 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `UnsafeUnpin` · 7910 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `UnsafeUnpin` · 7911 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `RefUnwindSafe` · 7912 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `RefUnwindSafe` · 7913 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `UnwindSafe` · 7914 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `UnwindSafe` · 7915 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `equivalent::Equivalent<K>` · 7916 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `hashbrown::Equivalent<K>` · 7917 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `CastableFrom<ST, Initialized, Initialized>` · 7918 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `CastableFrom<ST, Initialized, Initialized>` · 7919 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `CastableFrom<ST, Initialized, Initialized>` · 7920 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `CastableFrom<ST, Uninit, Uninit>` · 7921 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `CastableFrom<ST, Uninit, Uninit>` · 7922 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `CastableFrom<ST, Uninit, Uninit>` · 7923 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Into<U>` · 7924 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Into<U>` · 7925 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Into<U>` · 7926 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `TryFrom<U>` · 7927 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `TryFrom<U>` · 7928 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `TryFrom<U>` · 7929 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `TryInto<U>` · 7930 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `TryInto<U>` · 7931 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `TryInto<U>` · 7932 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `IntoElement` · 7933 | test-support | `G::Canvas` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7934 | test-support | `G::Canvas` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `IntoElement` · 7935 | test-support | `G::Canvas` | `specific impl → blanket for Element` | UNEXPLAINED | Check Element bounds. Conversion remains available through the blanket impl. |
| `alloc::borrow::ToOwned` · 7936 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `alloc::borrow::ToOwned` · 7937 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `alloc::borrow::ToOwned` · 7938 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `core::any::Any` · 7939 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `core::any::Any` · 7940 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `core::any::Any` · 7941 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `core::borrow::Borrow<T>` · 7942 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `core::borrow::Borrow<T>` · 7943 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `core::borrow::Borrow<T>` · 7944 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `core::borrow::BorrowMut<T>` · 7945 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `core::borrow::BorrowMut<T>` · 7946 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `core::borrow::BorrowMut<T>` · 7947 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `CloneToUninit` · 7948 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `CloneToUninit` · 7949 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `CloneToUninit` · 7950 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `From<T>` · 7951 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `From<T>` · 7952 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `From<T>` · 7953 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `crossbeam_epoch::atomic::Pointable` · 7954 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `crossbeam_epoch::atomic::Pointable` · 7955 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `crossbeam_epoch::atomic::Pointable` · 7956 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `dyn_clone::DynClone` · 7957 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `dyn_clone::DynClone` · 7958 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `dyn_clone::DynClone` · 7959 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `either::into_either::IntoEither` · 7960 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `either::into_either::IntoEither` · 7961 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `either::into_either::IntoEither` · 7962 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `inherent impl` · 7963 | test-support | `G::Path` | `generic impl → absent` | UNEXPLAINED | Review the individual removed path methods below. |
| `objc2::rc::autorelease::AutoreleaseSafe` · 7964 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `objc2::rc::autorelease::AutoreleaseSafe` · 7965 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `objc2::rc::autorelease::AutoreleaseSafe` · 7966 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `tracing::instrument::Instrument` · 7967 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `tracing::instrument::Instrument` · 7968 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `tracing::instrument::Instrument` · 7969 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `tracing::instrument::WithSubscriber` · 7970 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `tracing::instrument::WithSubscriber` · 7971 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `tracing::instrument::WithSubscriber` · 7972 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `yoke::erased::ErasedDestructor` · 7973 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `yoke::erased::ErasedDestructor` · 7974 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `yoke::erased::ErasedDestructor` · 7975 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Read<Exclusive, BecauseExclusive>` · 7976 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Read<Exclusive, BecauseExclusive>` · 7977 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Read<Exclusive, BecauseExclusive>` · 7978 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `ppv_lite86::types::VZip<V>` · 7979 | test-support | `G::Path` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `ppv_lite86::types::VZip<V>` · 7980 | test-support | `G::PathId` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `ppv_lite86::types::VZip<V>` · 7981 | test-support | `G::PathVertex` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `ALIGN` · 7982 | test-support | `G::Path::ALIGN` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `ALIGN` · 7983 | test-support | `G::PathId::ALIGN` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `ALIGN` · 7984 | test-support | `G::PathVertex::ALIGN` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `into_any_element` · 7985 | test-support | `<&'static str as G::IntoElement>::into_any_element` | `2 → 0 receiver entries` | UNEXPLAINED | Use the blanket trait method. |
| `into_any_element` · 7986 | test-support | `<&'static str as G::IntoElement>::into_any_element` | `2 → 0 receiver entries` | UNEXPLAINED | Use the blanket trait method. |
| `into_element` · 7987 | test-support | `<&'static str as G::IntoElement>::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 7988 | test-support | `<&'static str as G::IntoElement>::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 7989 | test-support | `G::Anchored::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 7990 | test-support | `G::Anchored::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 7991 | test-support | `G::Anchored::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 7992 | test-support | `G::Anchored::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 7993 | test-support | `G::Anchored::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 7994 | test-support | `G::AnimationElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 7995 | test-support | `G::AnimationElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 7996 | test-support | `G::AnimationElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 7997 | test-support | `G::AnimationElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 7998 | test-support | `G::AnimationElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 7999 | test-support | `G::AnyElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8000 | test-support | `G::AnyElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8001 | test-support | `G::AnyElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8002 | test-support | `G::AnyElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8003 | test-support | `G::AnyElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8004 | test-support | `G::Canvas::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8005 | test-support | `G::Canvas::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8006 | test-support | `G::Canvas::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8007 | test-support | `G::Canvas::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8008 | test-support | `G::Canvas::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8009 | test-support | `G::ContainerQuery::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8010 | test-support | `G::ContainerQuery::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8011 | test-support | `G::ContainerQuery::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8012 | test-support | `G::ContainerQuery::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8013 | test-support | `G::ContainerQuery::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8014 | test-support | `G::Deferred::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8015 | test-support | `G::Deferred::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8016 | test-support | `G::Deferred::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8017 | test-support | `G::Deferred::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8018 | test-support | `G::Deferred::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8019 | test-support | `G::Div::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8020 | test-support | `G::Div::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8021 | test-support | `G::Div::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8022 | test-support | `G::Div::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8023 | test-support | `G::Div::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8024 | test-support | `G::Empty::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8025 | test-support | `G::Empty::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8026 | test-support | `G::Empty::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8027 | test-support | `G::Empty::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8028 | test-support | `G::Empty::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8029 | test-support | `G::ImageCacheElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8030 | test-support | `G::ImageCacheElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8031 | test-support | `G::ImageCacheElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8032 | test-support | `G::ImageCacheElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8033 | test-support | `G::ImageCacheElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8034 | test-support | `G::Img::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8035 | test-support | `G::Img::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8036 | test-support | `G::Img::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8037 | test-support | `G::Img::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8038 | test-support | `G::Img::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8039 | test-support | `G::InteractiveText::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8040 | test-support | `G::InteractiveText::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8041 | test-support | `G::InteractiveText::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8042 | test-support | `G::InteractiveText::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8043 | test-support | `G::InteractiveText::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8044 | test-support | `G::List::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8045 | test-support | `G::List::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8046 | test-support | `G::List::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8047 | test-support | `G::List::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8048 | test-support | `G::List::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `__clone_box` · 8049 | test-support | `G::Path::__clone_box` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `borrow` · 8050 | test-support | `G::Path::borrow` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `borrow_mut` · 8051 | test-support | `G::Path::borrow_mut` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `clone` · 8052 | test-support | `G::Path::clone` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `clone_into` · 8053 | test-support | `G::Path::clone_into` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `fmt` · 8054 | test-support | `G::Path::fmt` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `from` · 8055 | test-support | `G::Path::from` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `into` · 8056 | test-support | `G::Path::into` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `to_owned` · 8057 | test-support | `G::Path::to_owned` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `try_from` · 8058 | test-support | `G::Path::try_from` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `try_into` · 8059 | test-support | `G::Path::try_into` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `type_id` · 8060 | test-support | `G::Path::type_id` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `vzip` · 8061 | test-support | `G::Path::vzip` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `clipped_bounds` · 8062 | test-support | `G::Path::clipped_bounds` | `clipped_bounds() → absent` | UNEXPLAINED | Compute clipping independently of the old path helper. |
| `curve_to` · 8063 | test-support | `G::Path::curve_to` | `Path method → PathBuilder method` | UNEXPLAINED | Build the curve before finishing the path. |
| `line_to` · 8064 | test-support | `G::Path::line_to` | `Path method → PathBuilder method` | UNEXPLAINED | Add segments to the builder. |
| `move_to` · 8065 | test-support | `G::Path::move_to` | `Path method → PathBuilder method` | UNEXPLAINED | Move the cursor on the builder. |
| `new` · 8066 | test-support | `G::Path::new` | `new(point) → absent` | UNEXPLAINED | Choose a builder and supply the starting point. |
| `push_triangle` · 8067 | test-support | `G::Path::push_triangle` | `push_triangle → absent` | UNEXPLAINED | Review direct triangle submission separately. |
| `scale` · 8068 | test-support | `G::Path::scale` | `scaled path result → absent` | UNEXPLAINED | Move scaling to the builder and check the transform. |
| `build_path` · 8069 | test-support | `G::PathBuilder::build_path` | `VertexBuffers helper → absent` | UNEXPLAINED | Replace the direct tessellation-buffer conversion. |
| `__clone_box` · 8070 | test-support | `G::PathId::__clone_box` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `borrow` · 8071 | test-support | `G::PathId::borrow` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `borrow_mut` · 8072 | test-support | `G::PathId::borrow_mut` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `clone` · 8073 | test-support | `G::PathId::clone` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `clone_into` · 8074 | test-support | `G::PathId::clone_into` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `eq` · 8075 | test-support | `G::PathId::eq` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `equivalent` · 8076 | test-support | `G::PathId::equivalent` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `equivalent` · 8077 | test-support | `G::PathId::equivalent` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `fmt` · 8078 | test-support | `G::PathId::fmt` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `from` · 8079 | test-support | `G::PathId::from` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `hash` · 8080 | test-support | `G::PathId::hash` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `into` · 8081 | test-support | `G::PathId::into` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `to_owned` · 8082 | test-support | `G::PathId::to_owned` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `try_from` · 8083 | test-support | `G::PathId::try_from` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `try_into` · 8084 | test-support | `G::PathId::try_into` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `type_id` · 8085 | test-support | `G::PathId::type_id` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `vzip` · 8086 | test-support | `G::PathId::vzip` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `__clone_box` · 8087 | test-support | `G::PathVertex::__clone_box` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `borrow` · 8088 | test-support | `G::PathVertex::borrow` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `borrow_mut` · 8089 | test-support | `G::PathVertex::borrow_mut` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `clone` · 8090 | test-support | `G::PathVertex::clone` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `clone_into` · 8091 | test-support | `G::PathVertex::clone_into` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `fmt` · 8092 | test-support | `G::PathVertex::fmt` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `from` · 8093 | test-support | `G::PathVertex::from` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `into` · 8094 | test-support | `G::PathVertex::into` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `to_owned` · 8095 | test-support | `G::PathVertex::to_owned` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `try_from` · 8096 | test-support | `G::PathVertex::try_from` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `try_into` · 8097 | test-support | `G::PathVertex::try_into` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `type_id` · 8098 | test-support | `G::PathVertex::type_id` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `vzip` · 8099 | test-support | `G::PathVertex::vzip` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `scale` · 8100 | test-support | `G::PathVertex::scale` | `scaled vertex result → absent` | UNEXPLAINED | Replace vertex-level scaling. |
| `from(Path<ScaledPixels>)` · 8101 | test-support | `G::Primitive` | `scaled Path → PaintedPath` | UNEXPLAINED | Convert the painted representation to Primitive. |
| `from(Path<ScaledPixels>)` · 8102 | test-support | `G::Primitive` | `scaled Path → PaintedPath` | UNEXPLAINED | Convert the painted representation to Primitive. |
| `into_any_element` · 8103 | test-support | `G::SpringAnimationElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8104 | test-support | `G::SpringAnimationElement::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8105 | test-support | `G::SpringAnimationElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8106 | test-support | `G::SpringAnimationElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8107 | test-support | `G::SpringAnimationElement::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8108 | test-support | `G::Stateful::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8109 | test-support | `G::Stateful::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8110 | test-support | `G::Stateful::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8111 | test-support | `G::Stateful::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8112 | test-support | `G::Stateful::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8113 | test-support | `G::StyledText::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8114 | test-support | `G::StyledText::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8115 | test-support | `G::StyledText::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8116 | test-support | `G::StyledText::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8117 | test-support | `G::StyledText::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8118 | test-support | `G::Surface::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8119 | test-support | `G::Surface::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8120 | test-support | `G::Surface::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8121 | test-support | `G::Surface::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8122 | test-support | `G::Surface::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8123 | test-support | `G::Svg::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8124 | test-support | `G::Svg::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8125 | test-support | `G::Svg::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8126 | test-support | `G::Svg::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8127 | test-support | `G::Svg::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8128 | test-support | `G::Text::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8129 | test-support | `G::Text::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8130 | test-support | `G::Text::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8131 | test-support | `G::Text::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8132 | test-support | `G::Text::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_any_element` · 8133 | test-support | `G::UniformList::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_any_element` · 8134 | test-support | `G::UniformList::into_any_element` | `3 → 1 receiver entries` | UNEXPLAINED | One identical entry remains. No method loss shown. |
| `into_element` · 8135 | test-support | `G::UniformList::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8136 | test-support | `G::UniformList::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8137 | test-support | `G::UniformList::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `dismiss_system_notification` · 8138 | test-support only | `G::VisualTestPlatform::dismiss_system_notification` | `() → Task<()>` | UNEXPLAINED | Handle the returned task in test-platform callers. |
| `dismiss_system_notification` · 8139 | test-support only | `G::VisualTestPlatform::dismiss_system_notification` | `() → Task<()>` | UNEXPLAINED | Handle the returned task in test-platform callers. |
| `from(Scene)` · 8140 | test-support | `G::Scene → G::LayerContent` | `internal LayerContent spelling → root export` | UNEXPLAINED | Conversion still appears. Use the root type if naming the result. |
| `into_any_element` · 8141 | test-support | `<G::SharedString as G::IntoElement>::into_any_element` | `2 → 0 receiver entries` | UNEXPLAINED | Use the blanket trait method. |
| `into_any_element` · 8142 | test-support | `<G::SharedString as G::IntoElement>::into_any_element` | `2 → 0 receiver entries` | UNEXPLAINED | Use the blanket trait method. |
| `into_element` · 8143 | test-support | `<G::SharedString as G::IntoElement>::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `into_element` · 8144 | test-support | `<G::SharedString as G::IntoElement>::into_element` | `Self::Element → <T as IntoElement>::Element` | UNEXPLAINED | Check projected result types for the blanket receiver. |
| `pad` · 8145 | test-support | `G::MonochromeSprite::pad` | `pad: u32 → absent` | UNEXPLAINED | Update struct literals for the new animation field. |
| `bounds` · 8146 | test-support | `G::Path::bounds` | `G::Bounds<P> field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `color` · 8147 | test-support | `G::Path::color` | `G::Background field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `content_mask` · 8148 | test-support | `G::Path::content_mask` | `G::ContentMask<P> field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `id` · 8149 | test-support | `G::Path::id` | `G::PathId field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `order` · 8150 | test-support | `G::Path::order` | `G::DrawOrder field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `vertices` · 8151 | test-support | `G::Path::vertices` | `alloc::vec::Vec<G::PathVertex<P>> field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `Fill` · 8152 | test-support | `G::PathStyle::Fill` | `lyon FillOptions → G::FillOptions` | UNEXPLAINED | Use Fast’s fill options in variant construction. |
| `Stroke` · 8153 | test-support | `G::PathStyle::Stroke` | `lyon StrokeOptions → G::StrokeOptions` | UNEXPLAINED | Use Fast’s stroke options in variant construction. |
| `content_mask` · 8154 | test-support | `G::PathVertex::content_mask` | `G::ContentMask<P> field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `st_position` · 8155 | test-support | `G::PathVertex::st_position` | `G::Point<f32> field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `xy_position` · 8156 | test-support | `G::PathVertex::xy_position` | `G::Point<P> field → absent` | UNEXPLAINED | Replace direct field access and struct literals. |
| `Path` · 8157 | test-support | `G::Primitive::Path` | `Path<ScaledPixels> → PaintedPath` | UNEXPLAINED | Update variant construction and pattern bindings. |
| `layers` · 8158 | test-support | `G::Scene::layers` | `internal SceneLayers path → G::SceneLayers` | UNEXPLAINED | Use the public type for the field. |
| `paths` · 8159 | test-support | `G::Scene::paths` | `Vec<Path<ScaledPixels>> → Vec<PaintedPath>` | UNEXPLAINED | Update the element type and iteration code. |
| `element_bounds` · 8160 | test-support | `G::Shadow::element_bounds` | `element_bounds → shape_bounds` | UNEXPLAINED | Review field access and struct literals. |
| `element_corner_radii` · 8161 | test-support | `G::Shadow::element_corner_radii` | `element_corner_radii → shape_corner_radii` | UNEXPLAINED | Review field access and struct literals. |
| `inset` · 8162 | test-support | `G::Shadow::inset` | `u32 → PaddedBool32` | UNEXPLAINED | Replace integer assignments and comparisons. |
| `PathId` · 8163 | test-support | `G::PathId` | `tuple struct → absent` | UNEXPLAINED | Remove the old numeric path ID dependency. |
| `Element` · 8164 | test-support | `<&'static str as G::IntoElement>::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8165 | test-support | `<&'static str as G::IntoElement>::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8166 | test-support | `G::Anchored::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8167 | test-support | `G::Anchored::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8168 | test-support | `G::Anchored::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8169 | test-support | `G::AnimationElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8170 | test-support | `G::AnimationElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8171 | test-support | `G::AnimationElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8172 | test-support | `G::AnyElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8173 | test-support | `G::AnyElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8174 | test-support | `G::AnyElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8175 | test-support | `G::Canvas::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8176 | test-support | `G::Canvas::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8177 | test-support | `G::Canvas::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8178 | test-support | `G::ContainerQuery::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8179 | test-support | `G::ContainerQuery::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8180 | test-support | `G::ContainerQuery::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8181 | test-support | `G::Deferred::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8182 | test-support | `G::Deferred::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8183 | test-support | `G::Deferred::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8184 | test-support | `G::Div::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8185 | test-support | `G::Div::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8186 | test-support | `G::Div::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8187 | test-support | `G::Empty::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8188 | test-support | `G::Empty::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8189 | test-support | `G::Empty::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8190 | test-support | `G::ImageCacheElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8191 | test-support | `G::ImageCacheElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8192 | test-support | `G::ImageCacheElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8193 | test-support | `G::Img::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8194 | test-support | `G::Img::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8195 | test-support | `G::Img::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8196 | test-support | `G::InteractiveText::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8197 | test-support | `G::InteractiveText::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8198 | test-support | `G::InteractiveText::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8199 | test-support | `G::List::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8200 | test-support | `G::List::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8201 | test-support | `G::List::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Error = <U as core::convert::TryFrom<T>>::Error` · 8202 | test-support | `G::Path::Error` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Error = never` · 8203 | test-support | `G::Path::Error` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Init = T` · 8204 | test-support | `G::Path::Init` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Owned = T` · 8205 | test-support | `G::Path::Owned` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `Error = <U as core::convert::TryFrom<T>>::Error` · 8206 | test-support | `G::PathId::Error` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Error = never` · 8207 | test-support | `G::PathId::Error` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Init = T` · 8208 | test-support | `G::PathId::Init` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Owned = T` · 8209 | test-support | `G::PathId::Owned` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Error = <U as core::convert::TryFrom<T>>::Error` · 8210 | test-support | `G::PathVertex::Error` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Error = never` · 8211 | test-support | `G::PathVertex::Error` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Init = T` · 8212 | test-support | `G::PathVertex::Init` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `Owned = T` · 8213 | test-support | `G::PathVertex::Owned` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `PathVertex_ScaledPixels` · 8214 | test-support | `G::PathVertex_ScaledPixels` | `alias → absent` | UNEXPLAINED | Remove the scaled vertex alias from signatures. |
| `Element` · 8215 | test-support | `G::SpringAnimationElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8216 | test-support | `G::SpringAnimationElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8217 | test-support | `G::SpringAnimationElement::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8218 | test-support | `G::Stateful::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8219 | test-support | `G::Stateful::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8220 | test-support | `G::Stateful::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8221 | test-support | `G::StyledText::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8222 | test-support | `G::StyledText::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8223 | test-support | `G::StyledText::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8224 | test-support | `G::Surface::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8225 | test-support | `G::Surface::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8226 | test-support | `G::Surface::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8227 | test-support | `G::Svg::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8228 | test-support | `G::Svg::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8229 | test-support | `G::Svg::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8230 | test-support | `G::Text::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8231 | test-support | `G::Text::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8232 | test-support | `G::Text::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8233 | test-support | `G::UniformList::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8234 | test-support | `G::UniformList::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8235 | test-support | `G::UniformList::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8236 | test-support | `<G::SharedString as G::IntoElement>::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `Element` · 8237 | test-support | `<G::SharedString as G::IntoElement>::Element` | `concrete receiver → blanket T` | UNEXPLAINED | The associated type still denotes the receiver. |
| `clone_to_uninit` · 8238 | test-support | `G::Path::clone_to_uninit` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `deref` · 8239 | test-support | `G::Path::deref` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `deref_mut` · 8240 | test-support | `G::Path::deref_mut` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `drop` · 8241 | test-support | `G::Path::drop` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `init` · 8242 | test-support | `G::Path::init` | `Path<P> → Path` | UNEXPLAINED | Drop the type parameter. The concrete record remains. |
| `clone_to_uninit` · 8243 | test-support | `G::PathId::clone_to_uninit` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `deref` · 8244 | test-support | `G::PathId::deref` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `deref_mut` · 8245 | test-support | `G::PathId::deref_mut` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `drop` · 8246 | test-support | `G::PathId::drop` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `init` · 8247 | test-support | `G::PathId::init` | `PathId → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `clone_to_uninit` · 8248 | test-support | `G::PathVertex::clone_to_uninit` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `deref` · 8249 | test-support | `G::PathVertex::deref` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `deref_mut` · 8250 | test-support | `G::PathVertex::deref_mut` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `drop` · 8251 | test-support | `G::PathVertex::drop` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `init` · 8252 | test-support | `G::PathVertex::init` | `PathVertex<P> → absent` | UNEXPLAINED | Replace uses of the removed receiver before relying on this member or bound. |
| `FillOptions` · 8253 | test-support | `G::FillOptions` | `lyon re-export → Fast struct` | UNEXPLAINED | Check constructors, fields and type identity. |
| `StrokeOptions` · 8254 | test-support | `G::StrokeOptions` | `lyon re-export → Fast struct` | UNEXPLAINED | Check constructors, fields and type identity. |

### Fast changed signatures to review

| Item · lines | Configuration | Public path | v0.6.0 → now | Cause | Consumer impact |
|---|---|---|---|---|---|
| `dismiss_system_notification` · 4227–4228 | default | `G::App::dismiss_system_notification` | `() → Task<()>` | [Notification task](#notification-task) | Handle the returned task and check callers expecting unit. |
| `default` · 4229–4230 | default | `G::FontFeatures::default` | `FontFeatures → Self` | [Shared font default](#shared-font-default) | Same concrete return type. No call-site edit indicated. |
| `build` · 4231–4232 | default | `G::PathBuilder::build` | `Result<Path<Pixels>, Error> → Result<Path, Error>` | [Fast path rendering](#fast-path-rendering) | Remove the pixel parameter from success type annotations. |
| `dismiss_system_notification` · 4233–4234 | default | `G::Platform::dismiss_system_notification` | `() → Task<()>` | [Notification task](#notification-task) | Return a task from platform implementations. |
| `paint_path` · 4235–4236 | default | `G::Window::paint_path` | `Path<Pixels> → Path` | [Fast path rendering](#fast-path-rendering) | Change path argument annotations and construction. |
| `centered` · 4237–4238 | default | `G::WindowBounds::centered` | `(Size, &App) → (Option<DisplayId>, Size, &App)` | [Window display choice](#window-display-choice) | Pass a display choice or None first. |
| `layout_line` · 4239–4240 | default | `G::WindowTextSystem::layout_line` | `&str → Text: AsRef<str>, SharedString: From<Text>` | [Owned shaped text](#owned-shaped-text) | Check borrowed lifetimes and supply owned text if conversion requires it. |
| `Path` · 4241–4242 | default | `G::Path` | `Path<P> → Path` | [Fast path rendering](#fast-path-rendering) | Remove generic arguments and replace field-based construction. |
| `Element` · 4243–4244 | default | `G::Element` | `'static + IntoElement → 'static + Sized` | [Fast Element bounds](#fast-element-bounds) | Check object use and remove conflicting explicit IntoElement impls. |
| `Element` · 4245–4246 | default | `G::prelude::Element` | `'static + IntoElement → 'static + Sized` | [Fast Element bounds](#fast-element-bounds) | Same trait via prelude. Check generic bounds and impl coherence. |
| `dismiss_system_notification` · 6234–6235 | test-support | `G::App::dismiss_system_notification` | `() → Task<()>` | [Notification task](#notification-task) | Handle the returned task and check callers expecting unit. |
| `default` · 6236–6237 | test-support | `G::FontFeatures::default` | `FontFeatures → Self` | [Shared font default](#shared-font-default) | Same concrete return type. No call-site edit indicated. |
| `build` · 6238–6239 | test-support | `G::PathBuilder::build` | `Result<Path<Pixels>, Error> → Result<Path, Error>` | [Fast path rendering](#fast-path-rendering) | Remove the pixel parameter from success type annotations. |
| `dismiss_system_notification` · 6240–6241 | test-support | `G::Platform::dismiss_system_notification` | `() → Task<()>` | [Notification task](#notification-task) | Return a task from platform implementations. |
| `paint_path` · 6242–6243 | test-support | `G::Window::paint_path` | `Path<Pixels> → Path` | [Fast path rendering](#fast-path-rendering) | Change path argument annotations and construction. |
| `centered` · 6244–6245 | test-support | `G::WindowBounds::centered` | `(Size, &App) → (Option<DisplayId>, Size, &App)` | [Window display choice](#window-display-choice) | Pass a display choice or None first. |
| `layout_line` · 6246–6247 | test-support | `G::WindowTextSystem::layout_line` | `&str → Text: AsRef<str>, SharedString: From<Text>` | [Owned shaped text](#owned-shaped-text) | Check borrowed lifetimes and supply owned text if conversion requires it. |
| `Path` · 6248–6249 | test-support | `G::Path` | `Path<P> → Path` | [Fast path rendering](#fast-path-rendering) | Remove generic arguments and replace field-based construction. |
| `Element` · 6250–6251 | test-support | `G::Element` | `'static + IntoElement → 'static + Sized` | [Fast Element bounds](#fast-element-bounds) | Check object use and remove conflicting explicit IntoElement impls. |
| `Element` · 6252–6253 | test-support | `G::prelude::Element` | `'static + IntoElement → 'static + Sized` | [Fast Element bounds](#fast-element-bounds) | Same trait via prelude. Check generic bounds and impl coherence. |

### Fast additions by module

All additions route through the crate root. The [original index](#additions-and-removals-index) separates eight generic receiver entries in each snapshot. These route through `G::IntoElement` on T (default lines 4671–4672, 5049–5052 and 5569–5570). For readability the root is split below by its first item or receiver after `G::`. Use the impl receiver after `for` rather than the trait’s module. The last column counts entries absent from the default surface. The extra `CursorStyleIter` copy is counted only in the test-support total.

| Root item or receiver group | Default | Test support | Test-support only |
|---|---:|---:|---:|
| `G::NativeView` | 82 | 82 | 0 |
| `G::TileCoord` | 74 | 74 | 0 |
| `G::TimedTransformation` | 73 | 73 | 0 |
| `G::CursorStyleIter` | 71 | 72 | 0 |
| `G::Easing` | 70 | 70 | 0 |
| `G::SpriteAnimationId` | 67 | 67 | 0 |
| `G::NativeViewId` | 64 | 66 | 2 |
| `G::PathTile` | 66 | 66 | 0 |
| `G::ClusterAffinity` | 64 | 64 | 0 |
| `G::LayerKey` | 64 | 64 | 0 |
| `G::StrokeOptions` | 64 | 64 | 0 |
| `G::VisualSide` | 64 | 64 | 0 |
| `G::LayerContent` | 63 | 63 | 0 |
| `G::PathCurve` | 63 | 63 | 0 |
| `G::FillOptions` | 61 | 61 | 0 |
| `G::LayerFrame` | 60 | 60 | 0 |
| `G::PaintNativeView` | 60 | 60 | 0 |
| `G::PaintedPath` | 59 | 59 | 0 |
| `G::PathPaint` | 59 | 59 | 0 |
| `G::SvgTextFont` | 58 | 58 | 0 |
| `G::Path` | 52 | 52 | 0 |
| `G::SceneLayers` | 47 | 47 | 0 |
| `G::Primitive` | 10 | 10 | 0 |
| `G::IntoElement (generic T)` | 8 | 8 | 0 |
| `G::VisualTestPlatform` | 0 | 8 | 8 |
| `G::PlatformWindow` | 7 | 7 | 0 |
| `G::ScaledPixels` | 7 | 7 | 0 |
| `G::App` | 5 | 5 | 0 |
| `G::Svg` | 4 | 4 | 0 |
| `G::Window` | 4 | 4 | 0 |
| `G::Anchored` | 3 | 3 | 0 |
| `G::AnimationElement` | 3 | 3 | 0 |
| `G::AnyElement` | 3 | 3 | 0 |
| `G::Canvas` | 3 | 3 | 0 |
| `G::ContainerQuery` | 3 | 3 | 0 |
| `G::CursorStyle` | 3 | 3 | 0 |
| `G::Deferred` | 3 | 3 | 0 |
| `G::Div` | 3 | 3 | 0 |
| `G::Empty` | 3 | 3 | 0 |
| `G::ImageCacheElement` | 3 | 3 | 0 |
| `G::Img` | 3 | 3 | 0 |
| `G::InteractiveText` | 3 | 3 | 0 |
| `G::LineLayout` | 3 | 3 | 0 |
| `G::List` | 3 | 3 | 0 |
| `G::Platform` | 3 | 3 | 0 |
| `G::Scene` | 3 | 3 | 0 |
| `G::Shadow` | 3 | 3 | 0 |
| `G::SpringAnimationElement` | 3 | 3 | 0 |
| `G::Stateful` | 3 | 3 | 0 |
| `G::StyledText` | 3 | 3 | 0 |
| `G::Surface` | 3 | 3 | 0 |
| `G::Text` | 3 | 3 | 0 |
| `G::UniformList` | 3 | 3 | 0 |
| `G::WrappedLineLayout` | 3 | 3 | 0 |
| `G::Animation` | 2 | 2 | 0 |
| `G::BackendWrappedRow` | 2 | 2 | 0 |
| `G::PaddedBool32` | 2 | 2 | 0 |
| `G::PathStyle` | 2 | 2 | 0 |
| `G::TestAppContext` | 0 | 2 | 2 |
| `G::Transformation` | 2 | 2 | 0 |
| `G::WrappedGlyphCluster` | 2 | 2 | 0 |
| `G::Bounds` | 1 | 1 | 0 |
| `G::FocusHandle` | 1 | 1 | 0 |
| `G::GraphicalEnvironment` | 1 | 1 | 0 |
| `G::HeadlessAppContext` | 0 | 1 | 1 |
| `G::LAYER_TILE_TEXTURE_BASE` | 1 | 1 | 0 |
| `G::LineCap` | 1 | 1 | 0 |
| `G::LineJoin` | 1 | 1 | 0 |
| `G::MonochromeSprite` | 1 | 1 | 0 |
| `G::PrimitiveBatch` | 1 | 1 | 0 |
| `G::SvgRenderer` | 1 | 1 | 0 |
| `G::decode_layer_tile` | 1 | 1 | 0 |
| `G::heartbeat` | 1 | 1 | 0 |
| `G::layer_tile_id` | 1 | 1 | 0 |
| `G::layer_tile_texture_id` | 1 | 1 | 0 |
| `G::painted_path_key` | 1 | 1 | 0 |
| `G::quad_depth` | 1 | 1 | 0 |
| `G::quad_depth_scale` | 1 | 1 | 0 |
| **G total** | 1,550 | 1,564 | 13 |

Test-support-only additions occur on lines 6524, 7149, 7244, 7417–7418 and 7487–7494. The two removal occurrences are lines 8138–8139. No changed pair requires test support.

## Fast upstream origin and Kit retry

**15 Dec 2026 · no new listings.** All six locked, offline Cargo tree queries exited 101 before any listing build. No complete pair of pristine releases was available. The [Kit 0.9.1 listings](#kit-upstream-origin-check) remain the only upstream listings from these two passes. Shipped v0.6.0 remains the consumer baseline.

| Snapshot | Explained changed pairs | Explained additions / removals | UNEXPLAINED additions / removals | Total additions and removals |
|---|---:|---:|---:|---:|
| Fast default | 10 | 0 / 0 | 1,550 / 433 | 1,983 |
| Fast test support | 10 | 0 / 0 | 1,564 / 435 | 1,999 |
| Kit Base | 45 | 400 / 111 | 2,520 / 44 | 3,075 |
| Kit Component | 17 | 221 / 10 | 778 / 8 | 1,017 |
| **All** | **82** | **621 / 121** | **6,412 / 920** | **8,074** |

For Fast, every occurrence in lines 4248–5797, 5799–6231, 6255–7818 and 7820–8254 stays **UNEXPLAINED**. The [review list](#fast-consumer-review) describes observed replacements. It cannot establish upstream origin. Credit requires an exact item comparison at matching features and evidence for the specific export or generated implementation. No change to the previous [Kit classifications](#part-2--kit).

### Offline resolution

Use the [R-PRE-1 trees](../../upstream/INVENTORY.md#L23-L33) in separate Git archives outside the RustUI checkout. Their Cargo configurations do not select the RustUI vendor directory. No source replacement was added. The same-name registry package cannot substitute for a pinned Git source.

| Workspace | Selections | First confirmed blocker in both selections |
|---|---|---|
| Kit 0.12.0 · `7fa360ad` | Base and Component | [gpui-shell](https://github.com/longbridge/gpui-kit/blob/7fa360ad951364126c9d76b4842e2765b054c19f/crates/shell/Cargo.toml#L73) requires `wry ^0.57.3`, locked to 0.57.3. Cargo found only 0.24.8. |
| Fast 0.1.20 · `9eae2548` | Default and test support | [Workspace patch](https://github.com/longbridge/gpui-fast/blob/9eae2548d314a508cc3c7c03edfe90d47c73ec12/Cargo.toml#L462) requires `async-process 2.5.0` at `0b6d6713570af61806e1e5cb40e0f757cb93fd9d`. Cargo could not check out that revision offline. |
| Fast 0.1.14 · `a427a7d9` | Default and test support | [Workspace patch](https://github.com/longbridge/gpui-fast/blob/a427a7d9a6072473ad092b1673cd5235f99284cc/Cargo.toml#L461) requires the same unavailable `async-process` revision. |

Run `rustup run nightly-2026-09-01 cargo tree --offline --locked --target aarch64-apple-darwin -e normal,build --prefix none --format '{p}|{f}'` with one selection below. The [snapshot configurations](CONFIGURATIONS.md#L10-L13) use the published Fast package name. Both pristine workspaces name the crate `gpui` in `crates/gpui/Cargo.toml:2`. Defaults include font-kit, wayland, x11 and windows-manifest. Test support enables proptest.

```text
Kit Base        -p gpui-base --no-default-features --features gpui-fast
Kit Component   -p gpui-component --no-default-features --features gpui-fast,tree-sitter,tree-sitter-rust
Fast default    -p gpui --features windows-manifest-provided-by-host
Fast tests      -p gpui --features windows-manifest-provided-by-host,test-support
```

### Locked package inventory

The inventory checks every package in each pristine lock, including other targets and optional dependencies. Cargo stopped before emitting any selected graph. The missing sets below are therefore workspace-wide availability gaps. Only the first errors above are confirmed blockers for these queries. No claim that all missing archives would be compiled on macOS.

For each `[[package]]`, check path manifests by name and version, Git objects by source and exact revision, and the active crates.io sparse index by package, version and checksum. Hash the compressed archive against the lock checksum. Missing index rows also lack the archive. Count them once. None of the missing archives had an unpacked source or a matching archive in the other local cache. All three lock hashes stayed unchanged.

| Workspace | Locked | Local paths | Registry verified | Git found | Index and archive missing | Archive only missing | Git packages missing | Total missing |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Kit 0.12.0 | 1,226 | 40 | 1,154 | 0 | 2 | 30 | 0 | 32 |
| Fast 0.1.20 | 1,088 | 35 | 895 | 5 | 9 | 124 | 20 | 153 |
| Fast 0.1.14 | 1,072 | 35 | 881 | 5 | 9 | 122 | 20 | 151 |

Local inventories and Cargo errors are in `~/rustui2-tools/api-explain-3-m5pIzGed/`. Each of `kit-0.12.0.tsv`, `fast-0.1.20.tsv` and `fast-0.1.14.tsv` lists every locked identity, source and availability result. The corresponding `<workspace>-<selection>.log` files use selections `base`, `component`, `default` and `test-support`.

<details><summary>Exact missing package versions by workspace and source</summary>

Each entry is counted once in each named workspace. Git rows give the repository and exact revision from the pristine locks.

| Workspaces | Missing source | Packages per workspace | Locked names and versions |
|---|---|---:|---|
| Fast 0.1.14 | Registry archive | 1 | `lyon_extra@1.0.3` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `adler32@1.2.0`, `anstyle-wincon@3.0.10`, `ashpd@0.13.5`, `async-compression@0.4.32`, `async-executor@1.13.3`, `async-signal@0.2.13`, `aws-lc-rs@1.17.1`, `aws-lc-sys@0.42.0` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `cmake@0.1.56`, `codespan-reporting@0.13.0`, `command-fds@0.3.2`, `compression-codecs@0.4.31`, `ctrlc@3.5.0`, `deflate64@0.1.10`, `deranged@0.5.4`, `endi@1.1.0` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `erased-serde@0.4.9`, `font-types@0.10.0`, `font-types@0.11.0`, `globset@0.4.17`, `glow@0.18.0`, `gpui-pre-apple@0.3.7`, `gpui-pre-collections@0.3.7`, `gpui-pre-derive-refineable@0.3.7` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `gpui-pre-http-client@0.3.7`, `gpui-pre-linux@0.3.7`, `gpui-pre-macos@0.3.7`, `gpui-pre-macros@0.3.7`, `gpui-pre-platform@0.3.7`, `gpui-pre-refineable@0.3.7`, `gpui-pre-scheduler@0.3.7`, `gpui-pre-shared-string@0.3.7` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `gpui-pre-sum-tree@0.3.7`, `gpui-pre-util@0.3.7`, `gpui-pre-web@0.3.7`, `gpui-pre-wgpu@0.3.7`, `gpui-pre-windows@0.3.7`, `gpui-pre-ztracing-macro@0.3.7`, `gpui-pre-ztracing@0.3.7`, `gpui-pre@0.3.7` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `harfrust@0.5.0`, `hdrhistogram@7.5.4`, `hermit-abi@0.5.2`, `jiff-static@0.2.15`, `libbz2-rs-sys@0.2.2`, `libflate_lz77@2.3.0`, `libfuzzer-sys@0.4.10`, `libredox@0.1.10` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `mio@1.2.0`, `ntapi@0.4.1`, `once_cell_polyfill@1.70.1`, `open@5.3.2`, `portable-atomic-util@0.2.4`, `portable-atomic@1.11.1`, `psm@0.1.30`, `quick-xml@0.30.0` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `quick-xml@0.37.5`, `quick-xml@0.39.3`, `rand@0.8.6`, `range-alloc@0.1.4`, `rangemap@1.7.1`, `rle-decode-fast@1.0.3`, `rust-embed-impl@8.11.0`, `rust-embed-utils@8.11.0` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `rust-embed@8.11.0`, `rustls@0.23.40`, `schannel@0.1.28`, `self_cell@1.2.2`, `sval@2.15.0`, `sval_buffer@2.15.0`, `sval_dynamic@2.15.0`, `sval_fmt@2.15.0` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `sval_json@2.15.0`, `sval_nested@2.15.0`, `sval_ref@2.15.0`, `sval_serde@2.15.0`, `system-configuration@0.8.0`, `tokio-socks@0.5.2`, `tokio@1.52.1`, `tracing-tracy@0.11.4` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `tracy-client-sys@0.27.0`, `tracy-client@0.18.3`, `uds_windows@1.1.0`, `value-bag-serde1@1.12.0`, `value-bag-sval2@1.12.0`, `value-bag@1.12.0`, `wasip2@1.0.1+wasi-0.2.4`, `wasip3@0.4.0+wasi-0.3.0-rc-2026-01-06` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `wasm-encoder@0.244.0`, `wasm-metadata@0.244.0`, `wasmparser@0.244.0`, `wayland-backend@0.3.15`, `wayland-client@0.31.11`, `wayland-cursor@0.31.11`, `wayland-protocols-plasma@0.3.9`, `wayland-protocols-wlr@0.3.9` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `wayland-protocols@0.32.9`, `wayland-scanner@0.31.7`, `webpki-roots@1.0.8`, `which@8.0.5`, `winnow@1.0.2`, `wit-bindgen-core@0.51.0`, `wit-bindgen-rust-macro@0.51.0`, `wit-bindgen-rust@0.51.0` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 8 | `wit-bindgen@0.46.0`, `wit-bindgen@0.51.0`, `wit-component@0.244.0`, `wit-parser@0.244.0`, `xcb@1.6.0`, `xcursor@0.3.10`, `xml-rs@0.8.28`, `yeslogic-fontconfig-sys@6.0.0` |
| Fast 0.1.20, Fast 0.1.14 | Registry archive | 7 | `zbus@5.13.2`, `zbus_macros@5.13.2`, `zbus_names@4.3.2`, `zbus_xml@5.1.1`, `zvariant@5.11.0`, `zvariant_derive@5.11.0`, `zvariant_utils@3.3.1` |
| Fast 0.1.20, Fast 0.1.14 | Registry index and archive | 8 | `gpui-pre-perf@0.3.7`, `gpui-pre-util-macros@0.3.7`, `gpui-pre-zlog@0.3.7`, `include-flate-codegen@0.3.4`, `include-flate-compress@0.3.4`, `include-flate@0.3.4`, `libflate@2.3.2`, `proc-macro-error-attr3@3.1.1` |
| Fast 0.1.20, Fast 0.1.14 | Registry index and archive | 1 | `proc-macro-error3@3.1.1` |
| Fast 0.1.20, Fast 0.1.14 | `gfx-rs/wgpu @ cddb2f5d80dc0009b2ef6767635140cacf90a007` | 8 | `naga-types@30.0.0`, `naga@30.0.0`, `wgpu-core-deps-apple@30.0.0`, `wgpu-core-deps-emscripten@30.0.0`, `wgpu-core-deps-linux-android-bsd@30.0.0`, `wgpu-core-deps-wasm@30.0.0`, `wgpu-core-deps-windows@30.0.0`, `wgpu-core@30.0.0` |
| Fast 0.1.20, Fast 0.1.14 | `gfx-rs/wgpu @ cddb2f5d80dc0009b2ef6767635140cacf90a007` | 5 | `wgpu-hal@30.0.0`, `wgpu-naga-bridge@30.0.0`, `wgpu-sync@30.0.0`, `wgpu-types@30.0.0`, `wgpu@30.0.0` |
| Fast 0.1.20, Fast 0.1.14 | `zed-industries/async-process.git @ 0b6d6713570af61806e1e5cb40e0f757cb93fd9d` | 1 | `async-process@2.5.0` |
| Fast 0.1.20, Fast 0.1.14 | `zed-industries/async-task.git @ 015845a19fc31752c02367567d3b8900a406f9da` | 1 | `async-task@4.7.1` |
| Fast 0.1.20, Fast 0.1.14 | `zed-industries/calloop @ eb6b4fd17b9af5ecc226546bdd04185391b3e265` | 1 | `calloop@0.14.3` |
| Fast 0.1.20, Fast 0.1.14 | `zed-industries/khronos-egl @ 42214b36347b108fd9630ca6254b96dde59e04fe` | 1 | `khronos-egl@6.0.0` |
| Fast 0.1.20, Fast 0.1.14 | `zed-industries/reqwest.git @ 33bc764aa15ff7b200bf7c93bd96e24878d53e14` | 1 | `zed-reqwest@0.12.15-zed` |
| Fast 0.1.20, Fast 0.1.14 | `zed-industries/wasm_thread @ 0cf96c7708dfb97ccf3da50347e25edcf75d6937` | 1 | `wasm_thread@0.3.3` |
| Fast 0.1.20, Fast 0.1.14 | `zed-industries/windows-capture.git @ f0d6c1b6691db75461b732f6d5ff56eed002eeb9` | 1 | `windows-capture@1.4.3` |
| Kit 0.12.0 | Registry archive | 8 | `accesskit_atspi_common@0.21.1`, `accesskit_consumer@0.39.2`, `accesskit_macos@0.27.2`, `accesskit_unix@0.24.1`, `accesskit_windows@0.35.2`, `crypto-bigint@0.7.11`, `cssparser@0.38.0`, `ctutils@0.4.8` |
| Kit 0.12.0 | Registry archive | 8 | `dirs@7.0.0`, `gpui-pre-http-client-tls@0.3.15`, `gpui-pre-linux@0.3.15`, `gpui-pre-macos@0.3.15`, `gpui-pre-platform@0.3.15`, `gpui-pre-reqwest-client@0.3.15`, `gpui-pre-windows@0.3.15`, `html5ever@0.40.1` |
| Kit 0.12.0 | Registry archive | 8 | `markup5ever@0.40.0`, `phf_codegen@0.14.0`, `selectors@0.41.0`, `servo_arc@0.5.0`, `string_cache@0.11.0`, `string_cache_codegen@0.11.2`, `web_atoms@0.3.0`, `webkit2gtk-sys@2.0.2` |
| Kit 0.12.0 | Registry archive | 1 | `webkit2gtk@2.0.2` |
| Kit 0.12.0 | Registry index and archive | 2 | `dom_query@0.29.0`, `wry@0.57.3` |
| Kit 0.12.0, Fast 0.1.20 | Registry archive | 3 | `jiff-core@1.0.0`, `jiff-static@1.0.0`, `jiff@1.0.0` |
| Kit 0.12.0, Fast 0.1.20, Fast 0.1.14 | Registry archive | 2 | `webview2-com-sys@0.39.1`, `webview2-com@0.39.1` |

</details>
