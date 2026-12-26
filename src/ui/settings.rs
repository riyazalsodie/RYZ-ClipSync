use gpui::prelude::*;
use gpui::{div, px, AnimationExt, AnyElement, App, FontWeight, MouseButton, Window};

use ryz_clipsync_lib::model::Settings;
use crate::theme;
use crate::ui::components::{svg_icon, toggle_switch};

pub fn render_settings_panel(
    open: bool,
    settings: &Settings,
    auto_startup: bool,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
    on_toggle_setting: impl Fn(&'static str, bool, &mut Window, &mut App) + Clone + 'static,
    on_toggle_startup: impl Fn(bool, &mut Window, &mut App) + 'static,
    on_retention: impl Fn(i64, &mut Window, &mut App) + Clone + 'static,
    on_export: impl Fn(&mut Window, &mut App) + 'static,
    on_import: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let group_label = |label: &'static str| {
        div()
            .pt(px(12.0))
            .pb(px(4.0))
            .text_size(px(10.0))
            .font_weight(FontWeight::BOLD)
            .text_color(theme::accent())
            .child(label.to_uppercase())
    };

    let setting_row = |id: &'static str,
                       name: &'static str,
                       desc: &'static str,
                       checked: bool,
                       on_toggle: Box<dyn Fn(&mut Window, &mut App)>| {
        div()
            .py(px(9.0))
            .px(px(11.0))
            .rounded(px(12.0))
            .bg(theme::bg_settings_card())
            .border_1()
            .border_color(theme::border_subtle())
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::text_primary())
                            .child(name),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme::text_secondary())
                            .child(desc),
                    ),
            )
            .child(toggle_switch(id, checked, move |w, cx| on_toggle(w, cx)))
    };

    let make_setting = |key: &'static str, next: bool| {
        let cb = on_toggle_setting.clone();
        Box::new(move |w: &mut Window, cx: &mut App| cb(key, next, w, cx))
            as Box<dyn Fn(&mut Window, &mut App)>
    };

    let retention_options: &[(i64, &'static str)] =
        &[(0, "Never"), (1, "1 day"), (7, "7 days"), (30, "30 days")];

    div()
        .id("settings-panel")
        .absolute()
        .top(px(48.0))
        .left(px(1.0))
        .right(px(1.0))
        .bottom(px(1.0))
        .rounded_b(px(23.0))
        .overflow_hidden()
        .bg(theme::bg_primary())
        .border_t_1()
        .border_color(theme::border_subtle())
        .flex()
        .flex_col()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .px(px(16.0))
                .py(px(12.0))
                .bg(theme::bg_primary())
                .border_b_1()
                .border_color(theme::border_subtle())
                .flex()
                .items_center()
                .justify_between()
                .flex_shrink_0()
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text_primary())
                        .child("Settings"),
                )
                .child(
                    div()
                        .id("settings-close-btn")
                        .size(px(28.0))
                        .rounded(px(8.0))
                        .bg(theme::bg_settings_card())
                        .border_1()
                        .border_color(theme::border_subtle())
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|s| s.bg(theme::bg_hover_green()).border_color(theme::border_hover()))
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            cx.stop_propagation();
                            on_close(window, cx);
                        })
                        .child(svg_icon("icons/close.svg", 14.0, theme::text_secondary())),
                ),
        )
        .child(
            div()
                .id("settings-scroll")
                .flex_1()
                .min_h_0()
                .bg(theme::bg_primary())
                .overflow_y_scroll()
                .px(px(16.0))
                .pb(px(20.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(group_label("Privacy"))
                .child(setting_row(
                    "set-skip-secrets",
                    "Skip passwords & keys",
                    "Never store tokens, private keys or credentials",
                    settings.skip_secrets,
                    make_setting("skipSecrets", !settings.skip_secrets),
                ))
                .child(group_label("Capture"))
                .child(setting_row(
                    "set-monitor",
                    "Watch the clipboard",
                    "Master switch for recording new clips",
                    settings.monitor_clipboard,
                    make_setting("monitorClipboard", !settings.monitor_clipboard),
                ))
                .child(setting_row(
                    "set-images",
                    "Capture images",
                    "Screenshots and copied pictures",
                    settings.capture_images,
                    make_setting("captureImages", !settings.capture_images),
                ))
                .child(setting_row(
                    "set-html",
                    "Keep rich text",
                    "Preserve formatting when pasting back",
                    settings.capture_html,
                    make_setting("captureHtml", !settings.capture_html),
                ))
                .child(setting_row(
                    "set-merge",
                    "Merge duplicates",
                    "Count repeats instead of stacking them",
                    settings.merge_duplicates,
                    make_setting("mergeDuplicates", !settings.merge_duplicates),
                ))
                .child(group_label("Behaviour"))
                .child(setting_row(
                    "set-paste",
                    "Paste into previous app",
                    "Send Ctrl+V back where you came from",
                    settings.paste_into_previous,
                    make_setting("pasteIntoPrevious", !settings.paste_into_previous),
                ))
                .child(group_label("Startup"))
                .child(setting_row(
                    "set-autostart",
                    "Auto startup",
                    "Launch at login and open in the tray",
                    auto_startup,
                    Box::new(move |w, cx| on_toggle_startup(!auto_startup, w, cx)),
                ))
                .child(group_label("Retention"))
                .child(
                    div()
                        .p(px(11.0))
                        .rounded(px(12.0))
                        .bg(theme::bg_settings_card())
                        .border_1()
                        .border_color(theme::border_subtle())
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme::text_primary())
                                        .child("Auto-delete old clips"),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(theme::text_secondary())
                                        .child("A clip is deleted once it is this old. Pinned is always kept."),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .gap(px(6.0))
                                .children(retention_options.iter().map(|(days, label)| {
                                    let days = *days;
                                    let active = settings.retention_days == days;
                                    let cb = on_retention.clone();
                                    div()
                                        .id(format!("ret-chip-{days}"))
                                        .flex_1()
                                        .py(px(6.0))
                                        .rounded(px(8.0))
                                        .bg(if active {
                                            theme::accent_soft()
                                        } else {
                                            theme::bg_input()
                                        })
                                        .border_1()
                                        .border_color(if active {
                                            theme::accent()
                                        } else {
                                            theme::border_subtle()
                                        })
                                        .when(active, |el| el.shadow(vec![theme::glow_accent()]))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(if active {
                                            theme::accent()
                                        } else {
                                            theme::text_secondary()
                                        })
                                        .cursor_pointer()
                                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                            cx.stop_propagation();
                                            cb(days, window, cx);
                                        })
                                        .child(*label)
                                })),
                        ),
                )
                .child(group_label("Backup & Restore"))
                .child(
                    div()
                        .p(px(11.0))
                        .rounded(px(12.0))
                        .bg(theme::bg_settings_card())
                        .border_1()
                        .border_color(theme::border_subtle())
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme::text_primary())
                                        .child("Encrypted Backup Containers"),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(theme::text_secondary())
                                        .child("Export or restore clips, screenshots & settings (.clipsyncbak)"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .id("btn-export-backup")
                                        .flex_1()
                                        .h(px(34.0))
                                        .rounded(px(9.0))
                                        .bg(theme::accent_soft())
                                        .border_1()
                                        .border_color(theme::border_hover())
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .gap(px(6.0))
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::accent())
                                        .cursor_pointer()
                                        .hover(|s| {
                                            s.border_color(theme::accent())
                                                .shadow(vec![theme::glow_soft()])
                                        })
                                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                            cx.stop_propagation();
                                            on_export(window, cx);
                                        })
                                        .child(svg_icon("icons/upload.svg", 13.0, theme::accent()))
                                        .child("Export"),
                                )
                                .child(
                                    div()
                                        .id("btn-import-backup")
                                        .flex_1()
                                        .h(px(34.0))
                                        .rounded(px(9.0))
                                        .bg(theme::bg_input())
                                        .border_1()
                                        .border_color(theme::border_hover())
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .gap(px(6.0))
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(theme::text_primary())
                                        .cursor_pointer()
                                        .hover(|s| {
                                            s.border_color(theme::accent())
                                                .shadow(vec![theme::glow_soft()])
                                        })
                                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                            cx.stop_propagation();
                                            on_import(window, cx);
                                        })
                                        .child(svg_icon(
                                            "icons/download.svg",
                                            13.0,
                                            theme::text_primary(),
                                        ))
                                        .child("Restore"),
                                ),
                        ),
                )
                .when(!settings.skip_secrets, |this| {
                    this.child(
                        div()
                            .mt(px(8.0))
                            .p(px(10.0))
                            .rounded(px(10.0))
                            .bg(theme::bg_card_redacted())
                            .border_1()
                            .border_color(theme::border_danger())
                            .text_size(px(11.0))
                            .text_color(theme::danger())
                            .child("Password and API-key filtering is off. Anything you copy will be stored verbatim."),
                    )
                }),
        )
        .with_spring(
            "settings-panel-spring",
            gpui::SpringAnimation::new(gpui::SpringConfig::new(360.0, 32.0, 1.0))
                .to(if open { 1.0_f32 } else { 0.0_f32 })
                .from(0.0_f32)
                .with_epsilon(0.004),
            |el, t| {
                let clamped = t.clamp(0.0, 1.0);
                let offset = (1.0 - clamped) * 26.0;
                el.left(px(1.0 + offset)).opacity(clamped)
            },
        )
        .into_any_element()
}
