// L-0178: exercise the Kit extension through its generated GPUI reflection table.
#[test]
fn reflected_h_flex_centers_children() {
    use gpui::{AlignItems, Div, Styled, div};
    let method = gpui_base::styled_ext_reflection_methods::<Div>()
        .into_iter()
        .find(|method| method.name == "h_flex")
        .expect("StyledExt::h_flex");
    let mut row = method.invoke(div());
    assert_eq!(row.style().align_items, Some(AlignItems::Center));
}

#[gpui_macros::derive_inspector_reflection]
trait DocSpacing: Sized {
    #[doc = " no indent"]
    #[doc = "  one indent"]
    #[doc = "unprefixed"]
    #[doc = ""]
    fn sample(self) -> Self {
        self
    }
}

impl DocSpacing for () {}

#[test]
fn reflected_docs_strip_at_most_one_space() {
    let method = doc_spacing_reflection::find_method::<()>("sample").unwrap();
    assert_eq!(
        method.documentation,
        Some("no indent\n one indent\nunprefixed\n")
    );
}
