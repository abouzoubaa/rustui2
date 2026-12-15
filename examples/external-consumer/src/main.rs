use rustui::gpui;
use rustui::gpui_component;
use rustui::prelude::*;
use rustui::theme::{AppearanceMode, activate_theme, parse_theme};

#[component]
struct Counter {
    #[state(0)]
    count: i32,
    #[state(String::new())]
    name: String,
}

impl Counter {
    fn increment(&mut self) {
        self.count += 1;
    }
}

impl View for Counter {
    fn body(&self) -> impl View {
        VStack::new()
            .spacing(12.0)
            .child(Text(format!("Count: {}", self.count())))
            .child(Button("Increment", self.action(Self::increment)))
            .child(TextField("Your name", self.name_binding()).id("name"))
            .child(Text(format!("Name: {}", self.name())))
    }
}

fn main() {
    let _component_initializer: fn(&mut gpui::App) = gpui_component::init;
    let theme = parse_theme(include_str!("../../../themes/macos27.json"))
        .expect("bundled RustUI theme must be valid");
    RustUI::new()
        .window_size(420.0, 240.0)
        .title("RustUI source consumer")
        .on_launch(move |cx| {
            activate_theme(&theme, Some(AppearanceMode::Dark), cx)
                .expect("bundled RustUI theme must activate");
        })
        .run(Counter::default());
}

#[cfg(test)]
mod tests {
    use super::Counter;
    use rustui::gpui::{Bounds, point, px, size};

    #[test]
    fn path_007_bounds_preserve_origin_and_size() {
        for (x, y) in [(0., 0.), (-12., 24.)] {
            let bounds = Bounds::new(point(px(x), px(y)), size(px(1200.), px(800.)));
            assert_eq!(bounds.origin.x, px(x));
            assert_eq!(bounds.origin.y, px(y));
            assert_eq!(bounds.size.width, px(1200.));
            assert_eq!(bounds.size.height, px(800.));
        }
    }

    #[test]
    fn macro_002_dispatch_increments_and_notifies() {
        let mut counter = Counter::default();
        let increment = counter.action(Counter::increment);
        assert_eq!(counter.count(), 0);
        assert!(increment.dispatch(&mut counter).should_notify());
        assert_eq!(counter.count(), 1);
    }
}
