use gpui::{rgba, Hsla};

// OLED Black + Neon Green palette matching the original theme.css / tray.css.
pub fn bg_primary() -> Hsla {
    rgba(0x0000_00ff).into()
}

pub fn bg_secondary() -> Hsla {
    rgba(0x0a0a_0aff).into()
}

pub fn bg_elevated() -> Hsla {
    rgba(0x1012_11ff).into()
}

pub fn bg_card() -> Hsla {
    rgba(0xffff_ff08).into()
}

pub fn bg_card_hover() -> Hsla {
    rgba(0x00ff_880a).into()
}

pub fn bg_card_pinned() -> Hsla {
    rgba(0x00ff_880c).into()
}

pub fn bg_card_redacted() -> Hsla {
    rgba(0xff4d_6a0c).into()
}

pub fn bg_glass() -> Hsla {
    rgba(0x0a0a_0aeb).into()
}

pub fn bg_overlay() -> Hsla {
    rgba(0x0000_00cc).into()
}

pub fn bg_titlebar() -> Hsla {
    rgba(0x0000_00a6).into()
}

pub fn bg_input() -> Hsla {
    rgba(0xffff_ff0a).into()
}

pub fn bg_input_focus() -> Hsla {
    rgba(0x00ff_880d).into()
}

pub fn bg_hover_green() -> Hsla {
    rgba(0x00ff_8814).into()
}

pub fn bg_hover_danger() -> Hsla {
    rgba(0xff4d_6a14).into()
}

pub fn border_subtle() -> Hsla {
    rgba(0x00ff_880f).into()
}

pub fn border_tray() -> Hsla {
    rgba(0x00ff_881a).into()
}

pub fn border_hover() -> Hsla {
    rgba(0x00ff_8826).into()
}

pub fn border_active() -> Hsla {
    rgba(0x00ff_884d).into()
}

pub fn border_danger() -> Hsla {
    rgba(0xff4d_6a40).into()
}

pub fn text_primary() -> Hsla {
    rgba(0xe8ff_e8ff).into()
}

pub fn text_secondary() -> Hsla {
    rgba(0xe8ff_e88c).into()
}

pub fn text_muted() -> Hsla {
    rgba(0xe8ff_e84d).into()
}

pub fn accent() -> Hsla {
    rgba(0x00ff_88ff).into()
}

pub fn accent_dim() -> Hsla {
    rgba(0x00cc_6aff).into()
}

pub fn accent_soft() -> Hsla {
    rgba(0x00ff_8826).into()
}

pub fn accent_strong() -> Hsla {
    rgba(0x00ff_8840).into()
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
