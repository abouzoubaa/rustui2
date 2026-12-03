use std::sync::OnceLock;

/// Whether the default macOS latency profile is active. Set RUSTUI_G5_PROFILE=0 to opt out.
#[doc(hidden)]
pub fn fast_g5_profile_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    cfg!(target_os = "macos")
        && *ON
            .get_or_init(|| std::env::var_os("RUSTUI_G5_PROFILE").is_none_or(|value| value == "1"))
}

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

/// Whether the caller requested refresh-slot coalescing.
pub fn fast_refresh_slot_requested() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("GPUI_FAST_REFRESH_SLOT_COALESCE").as_deref() == Ok("1"))
}
