use gpui::prelude::*;
use gpui::{div, px, rgb, svg, AnimationExt, AnyElement, App, Hsla, SharedString, Window};

use ryz_clipsync_lib::model::now_ms;
use crate::theme;

pub fn format_timestamp(timestamp: i64) -> String {
    let diff = now_ms().saturating_sub(timestamp);
    if diff < 60_000 {
        return "Now".to_string();
    }
    if diff < 3_600_000 {
        return format!("{}m", diff / 60_000);
    }
    if diff < 86_400_000 {
        return format!("{}h", diff / 3_600_000);
    }
    let days = diff / 86_400_000;
    if days == 1 {
        return "1d".to_string();
    }
    if days < 7 {
        return format!("{days}d");
    }
    chrono::DateTime::from_timestamp_millis(timestamp)
        .map(|dt| {
            dt.with_timezone(&chrono::Local)
                .format("%b %-d")
                .to_string()
        })
        .unwrap_or_else(|| "Older".to_string())
}

pub fn format_count(n: usize) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*ch as char);
    }
    out
}

pub fn svg_icon(path: &'static str, size_px: f32, color: Hsla) -> impl IntoElement {
    svg()
        .path(path)
        .size(px(size_px))
        .flex_shrink_0()
        .text_color(color)
}

pub fn toggle_switch(
    id: impl Into<SharedString>,
    checked: bool,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let id_str: SharedString = id.into();
    let knob_id: SharedString = format!("knob-{id_str}").into();
    let track_bg = if checked {
        theme::accent_strong()
    } else {
        theme::control_bg()
    };
    let border = if checked {
        theme::border_active()
    } else {
        theme::border_subtle()
    };
    let knob_color = if checked {
        theme::accent()
    } else {
        theme::text_muted()
    };
    let target_left = if checked { px(18.0) } else { px(2.0) };

    div()
        .id(id_str)
        .w(px(36.0))
        .h(px(20.0))
        .flex_shrink_0()
        .rounded_full()
        .relative()
        .bg(track_bg)
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            on_toggle(window, cx);
        })
        .child(
            div()
                .absolute()
                .top(px(2.0))
                .size(px(14.0))
                .rounded_full()
                .bg(knob_color)
                .when(checked, |this| this.shadow(vec![theme::glow_accent()]))
                .with_spring(
                    knob_id,
                    gpui::SpringAnimation::new(gpui::SpringConfig::new(460.0, 30.0, 1.0))
                        .to(target_left)
                        .with_epsilon(0.15),
                    |knob, left| knob.left(left),
                ),
        )
        .into_any_element()
}

pub fn cyber_checkbox(
    id: impl Into<SharedString>,
    checked: bool,
    label: &'static str,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .id(id.into())
        .flex()
        .items_center()
        .gap(px(10.0))
        .cursor_pointer()
        .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            on_toggle(window, cx);
        })
        .child(
            div()
                .size(px(18.0))
                .flex_shrink_0()
                .rounded(px(5.0))
                .flex()
                .items_center()
                .justify_center()
                .bg(if checked {
                    theme::accent()
                } else {
                    theme::bg_input()
                })
                .border_1()
                .border_color(if checked {
                    theme::accent()
                } else {
                    theme::border_hover()
                })
                .when(checked, |this| {
                    this.child(svg_icon("icons/check.svg", 12.0, rgb(0x000000).into()))
                }),
        )
        .child(
            div()
                .text_size(px(12.5))
                .text_color(theme::text_primary())
                .child(label),
        )
        .into_any_element()
}

pub fn kbd_chip(label: &'static str) -> impl IntoElement {
    div()
        .px(px(6.0))
        .py(px(2.0))
        .rounded(px(5.0))
        .bg(theme::control_bg())
        .border_1()
        .border_color(theme::border_hover())
        .text_size(px(10.5))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme::text_primary())
        .child(label)
}

pub fn pill_badge(label: &'static str) -> impl IntoElement {
    div()
        .px(px(8.0))
        .py(px(2.0))
        .rounded_full()
        .bg(theme::accent_soft())
        .border_1()
        .border_color(theme::border_hover())
        .text_size(px(10.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme::accent())
        .child(label)
}
