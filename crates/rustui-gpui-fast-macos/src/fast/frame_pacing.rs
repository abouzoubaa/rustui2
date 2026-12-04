/// The upstream NSView CADisplayLink is the shipping source on macOS 14+.
pub(crate) fn use_view_link(supported_os: bool, has_selector: bool, force_legacy: bool) -> bool {
    supported_os && has_selector && !force_legacy
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shipping_view_link_and_cv_fallback() {
        assert!(use_view_link(true, true, false));
        assert!(!use_view_link(false, true, false));
        assert!(!use_view_link(true, false, false));
        assert!(!use_view_link(true, true, true));
    }
}
