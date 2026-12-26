use gpui::{point, px, rgba, BoxShadow, Hsla};

/// Bundled font family loaded from `assets/fonts/Inter.ttf`.
pub const FONT_FAMILY: &str = "Inter";

/// Shared outer and inner window corner radii for cohesive framing.
pub const WINDOW_RADIUS: f32 = 14.0;
pub const WINDOW_INNER_RADIUS: f32 = 13.0;

// True OLED Black + Alive Glowing Emerald palette.
pub fn bg_primary() -> Hsla {
    rgba(0x0000_00ff).into()
}

pub fn bg_secondary() -> Hsla {
    rgba(0x0205_03ff).into()
}

pub fn bg_elevated() -> Hsla {
    rgba(0x040b_07ff).into()
}

pub fn bg_card() -> Hsla {
    rgba(0x0308_05ff).into()
}

pub fn bg_card_hover() -> Hsla {
    rgba(0x0715_0cff).into()
}

pub fn bg_card_pinned() -> Hsla {
    rgba(0x0513_0bff).into()
}

pub fn bg_card_redacted() -> Hsla {
    rgba(0x1807_0bff).into()
}

pub fn bg_overlay() -> Hsla {
    rgba(0x0000_00d9).into()
}

pub fn bg_titlebar() -> Hsla {
    rgba(0x0206_04ff).into()
}

pub fn bg_input() -> Hsla {
    rgba(0x0308_05ff).into()
}

pub fn bg_input_focus() -> Hsla {
    rgba(0x0613_0bff).into()
}

pub fn bg_segment_active() -> Hsla {
    rgba(0x0820_12ff).into()
}

pub fn bg_hover_green() -> Hsla {
    rgba(0x00ff_881c).into()
}

pub fn bg_hover_danger() -> Hsla {
    rgba(0xff4d_6a1f).into()
}

pub fn bg_close_hover() -> Hsla {
    rgba(0xff4d_6a29).into()
}

pub fn border_window() -> Hsla {
    rgba(0x00ff_8842).into()
}

pub fn border_subtle() -> Hsla {
    rgba(0x00ff_881f).into()
}

pub fn border_tray() -> Hsla {
    rgba(0x00ff_8824).into()
}

pub fn border_hover() -> Hsla {
    rgba(0x00ff_8850).into()
}

pub fn border_pinned() -> Hsla {
    rgba(0x00ff_886b).into()
}

pub fn border_active() -> Hsla {
    rgba(0x00ff_88a6).into()
}

pub fn border_danger() -> Hsla {
    rgba(0xff4d_6a4f).into()
}

pub fn text_primary() -> Hsla {
    rgba(0xeaff_f3ff).into()
}

pub fn text_secondary() -> Hsla {
    rgba(0x88c4_a1ff).into()
}

pub fn text_muted() -> Hsla {
    rgba(0x4c7c_61ff).into()
}

pub fn accent() -> Hsla {
    rgba(0x00ff_88ff).into()
}

pub fn accent_solid() -> Hsla {
    rgba(0x00e6_7aff).into()
}

pub fn accent_dim() -> Hsla {
    rgba(0x00c2_68ff).into()
}

pub fn accent_soft() -> Hsla {
    rgba(0x00ff_8820).into()
}

pub fn accent_strong() -> Hsla {
    rgba(0x00ff_8838).into()
}

pub fn danger() -> Hsla {
    rgba(0xff4d_6aff).into()
}

pub fn danger_soft() -> Hsla {
    rgba(0xff4d_6a26).into()
}

pub fn warning() -> Hsla {
    rgba(0xffc2_33ff).into()
}

pub fn swatch_blue() -> Hsla {
    rgba(0x00e5_ffff).into()
}

pub fn control_bg() -> Hsla {
    rgba(0x00ff_8812).into()
}

pub fn control_bg_strong() -> Hsla {
    rgba(0x00ff_8824).into()
}

pub fn toggle_off_bg() -> Hsla {
    rgba(0x0816_0eff).into()
}

// Alive OLED emerald glows — restrained to edges, active controls, and hover states.
pub fn glow_subtle() -> BoxShadow {
    BoxShadow {
        color: rgba(0x00ff_881c).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(12.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

pub fn glow_accent() -> BoxShadow {
    BoxShadow {
        color: rgba(0x00ff_883d).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(12.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

pub fn glow_live() -> BoxShadow {
    BoxShadow {
        color: rgba(0x00ff_8870).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(9.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

pub fn glow_focus_ring() -> BoxShadow {
    BoxShadow {
        color: rgba(0x00ff_8828).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(10.0),
        spread_radius: px(1.0),
        inset: false,
    }
}

pub fn glow_danger() -> BoxShadow {
    BoxShadow {
        color: rgba(0xff4d_6a42).into(),
        offset: point(px(0.0), px(2.0)),
        blur_radius: px(16.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

pub fn shadow_elevated() -> BoxShadow {
    BoxShadow {
        color: rgba(0x0000_00bf).into(),
        offset: point(px(0.0), px(12.0)),
        blur_radius: px(28.0),
        spread_radius: px(0.0),
        inset: false,
    }
}
