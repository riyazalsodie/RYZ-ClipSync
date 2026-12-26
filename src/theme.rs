use gpui::{point, px, rgba, BoxShadow, Hsla};

/// Bundled font family loaded from `assets/fonts/Inter.ttf`.
pub const FONT_FAMILY: &str = "Inter";

// OLED Black + Neon Green palette matching the original theme.css / tray.css.
pub fn bg_primary() -> Hsla {
    rgba(0x0000_00ff).into()
}

pub fn bg_secondary() -> Hsla {
    rgba(0x0a0a_0aff).into()
}

pub fn bg_elevated() -> Hsla {
    rgba(0x0e11_0fff).into()
}

pub fn bg_settings_card() -> Hsla {
    rgba(0x0d10_0eff).into()
}

pub fn bg_card() -> Hsla {
    rgba(0xffff_ff08).into()
}

pub fn bg_card_hover() -> Hsla {
    rgba(0x00ff_880d).into()
}

pub fn bg_card_pinned() -> Hsla {
    rgba(0x00ff_880e).into()
}

pub fn bg_card_redacted() -> Hsla {
    rgba(0xff4d_6a10).into()
}

pub fn bg_overlay() -> Hsla {
    rgba(0x0000_00cc).into()
}

pub fn bg_titlebar() -> Hsla {
    rgba(0x0507_06ff).into()
}

pub fn bg_input() -> Hsla {
    rgba(0x00ff_8806).into()
}

pub fn bg_input_focus() -> Hsla {
    rgba(0x00ff_880f).into()
}

pub fn bg_hover_green() -> Hsla {
    rgba(0x00ff_8817).into()
}

pub fn bg_hover_danger() -> Hsla {
    rgba(0xff4d_6a1a).into()
}

pub fn border_subtle() -> Hsla {
    rgba(0x00ff_8812).into()
}

pub fn border_tray() -> Hsla {
    rgba(0x00ff_881c).into()
}

pub fn border_hover() -> Hsla {
    rgba(0x00ff_882a).into()
}

pub fn border_active() -> Hsla {
    rgba(0x00ff_8852).into()
}

pub fn border_danger() -> Hsla {
    rgba(0xff4d_6a40).into()
}

pub fn text_primary() -> Hsla {
    rgba(0xe8ff_e8ff).into()
}

pub fn text_secondary() -> Hsla {
    rgba(0xe8ff_e899).into()
}

pub fn text_muted() -> Hsla {
    rgba(0xe8ff_e852).into()
}

pub fn accent() -> Hsla {
    rgba(0x00ff_88ff).into()
}

pub fn accent_dim() -> Hsla {
    rgba(0x00cc_6aff).into()
}

pub fn accent_soft() -> Hsla {
    rgba(0x00ff_8824).into()
}

pub fn accent_strong() -> Hsla {
    rgba(0x00ff_8842).into()
}

pub fn danger() -> Hsla {
    rgba(0xff4d_6aff).into()
}

pub fn danger_soft() -> Hsla {
    rgba(0xff4d_6a33).into()
}

pub fn warning() -> Hsla {
    rgba(0xffb8_4dff).into()
}

pub fn swatch_blue() -> Hsla {
    rgba(0x00d4_ffff).into()
}

pub fn control_bg() -> Hsla {
    rgba(0xffff_ff14).into()
}

pub fn control_bg_strong() -> Hsla {
    rgba(0xffff_ff22).into()
}

// Titlebar macOS-style window control dots matching original theme.css.
pub fn dot_minimize() -> Hsla {
    rgba(0xffbd_2eff).into()
}

pub fn dot_close() -> Hsla {
    rgba(0xff5f_57ff).into()
}

pub fn dot_plate() -> Hsla {
    rgba(0xffff_ff1f).into()
}

pub fn dot_plate_hover() -> Hsla {
    rgba(0xffff_ff2e).into()
}

// BoxShadow glow helpers matching the original cyber aesthetic.
pub fn glow_soft() -> BoxShadow {
    BoxShadow {
        color: rgba(0x00ff_8817).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(18.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

pub fn glow_accent() -> BoxShadow {
    BoxShadow {
        color: rgba(0x00ff_8833).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(12.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

pub fn glow_accent_strong() -> BoxShadow {
    BoxShadow {
        color: rgba(0x00ff_8855).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(14.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

pub fn glow_focus_ring() -> BoxShadow {
    BoxShadow {
        color: rgba(0x00ff_8826).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(3.0),
        inset: false,
    }
}

pub fn glow_danger() -> BoxShadow {
    BoxShadow {
        color: rgba(0xff4d_6a40).into(),
        offset: point(px(0.0), px(4.0)),
        blur_radius: px(16.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

pub fn glow_minimize() -> BoxShadow {
    BoxShadow {
        color: rgba(0xffbd_2e66).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(10.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

pub fn glow_close() -> BoxShadow {
    BoxShadow {
        color: rgba(0xff5f_5780).into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(10.0),
        spread_radius: px(0.0),
        inset: false,
    }
}

pub fn shadow_elevated() -> BoxShadow {
    BoxShadow {
        color: rgba(0x0000_00a8).into(),
        offset: point(px(0.0), px(14.0)),
        blur_radius: px(36.0),
        spread_radius: px(0.0),
        inset: false,
    }
}
