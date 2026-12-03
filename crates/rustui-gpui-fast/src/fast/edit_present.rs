use std::sync::OnceLock;

pub fn fast_immediate_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        crate::fast_g5_profile_enabled()
            || [
                "GPUI_FAST_IMMEDIATE_PRESENT",
                "GPUI_FAST_FORCE_LEGACY_LINK",
                "GPUI_FAST_VIEW_DISPLAY_LINK",
            ]
            .iter()
            .any(|key| std::env::var(key).as_deref() == Ok("1"))
    })
}

pub fn fast_draw_first_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    crate::fast_immediate_enabled()
        && *ON.get_or_init(|| {
            crate::fast_g5_profile_enabled()
                || std::env::var("RUSTUI_DRAW_FIRST").as_deref() == Ok("1")
        })
}
