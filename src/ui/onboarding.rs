use gpui::prelude::*;
use gpui::{
    div, img, linear_color_stop, linear_gradient, px, rgb, AnimationExt, AnyElement, App,
    FontWeight, ImageSource, MouseButton, Resource, Window,
};

use crate::theme;
use crate::ui::components::{kbd_chip, pill_badge, svg_icon, toggle_switch};

pub const OB_STEPS: usize = 5;
pub const OB_DEMO_TEXT: &str = "RYZ ClipSync — this snippet is now in your history.";

pub struct OnboardingState {
    pub step: usize,
    pub startup: bool,
    pub skip_secrets: bool,
    pub copied: bool,
    pub copy_label: &'static str,
}

impl OnboardingState {
    pub fn new(startup: bool, skip_secrets: bool) -> Self {
        Self {
            step: 0,
            startup,
            skip_secrets,
            copied: false,
            copy_label: "Copy this clip",
        }
    }
}

pub fn render_onboarding(
    state: &OnboardingState,
    on_copy_demo: impl Fn(&mut Window, &mut App) + 'static,
    on_toggle_startup: impl Fn(&mut Window, &mut App) + 'static,
    on_toggle_privacy: impl Fn(&mut Window, &mut App) + 'static,
    on_back: impl Fn(&mut Window, &mut App) + 'static,
    on_next: impl Fn(&mut Window, &mut App) + 'static,
    on_skip: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let step = state.step;

    let body: AnyElement = match step {
        0 => div()
            .flex()
            .flex_col()
            .items_center()
            .text_center()
            .gap(px(12.0))
            .child(
                div()
                    .size(px(80.0))
                    .rounded(px(22.0))
                    .bg(theme::bg_card())
                    .border_1()
                    .border_color(theme::border_hover())
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .child(
                        img(ImageSource::Resource(Resource::Embedded("logo.png".into())))
                            .size(px(58.0)),
                    ),
            )
            .child(
                div()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::accent())
                    .child("WELCOME"),
            )
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::text_primary())
                    .child("Your clipboard, remembered."),
            )
            .child(
                div()
                    .max_w(px(300.0))
                    .text_size(px(13.0))
                    .text_color(theme::text_secondary())
                    .child("ClipSync quietly keeps everything you copy, so you never lose a link, snippet or screenshot again. Nothing leaves your machine."),
            )
            .into_any_element(),

        1 => div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::accent())
                    .child("TRY IT NOW"),
            )
            .child(
                div()
                    .text_size(px(20.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::text_primary())
                    .child("Copy something real."),
            )
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(theme::text_secondary())
                    .child("This is a genuine clip. Hit copy and watch it land in your history — the same thing happens to anything you copy."),
            )
            .child(
                div()
                    .p(px(14.0))
                    .rounded(px(14.0))
                    .bg(theme::bg_card())
                    .border_1()
                    .border_color(theme::border_hover())
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(pill_badge("TEXT"))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme::text_muted())
                                    .child("sample clip"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(theme::text_primary())
                            .child(OB_DEMO_TEXT),
                    )
                    .child(
                        div()
                            .id("ob-copy-btn")
                            .h(px(36.0))
                            .rounded(px(10.0))
                            .bg(if state.copied {
                                theme::accent()
                            } else {
                                theme::accent_soft()
                            })
                            .border_1()
                            .border_color(theme::accent())
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(8.0))
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(if state.copied {
                                rgb(0x000000).into()
                            } else {
                                theme::accent()
                            })
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                on_copy_demo(window, cx);
                            })
                            .child(svg_icon(
                                "icons/copy.svg",
                                14.0,
                                if state.copied {
                                    rgb(0x000000).into()
                                } else {
                                    theme::accent()
                                },
                            ))
                            .child(state.copy_label),
                    ),
            )
            .when(state.copied, |this| {
                this.child(
                    div()
                        .p(px(12.0))
                        .rounded(px(12.0))
                        .bg(theme::bg_card_pinned())
                        .border_1()
                        .border_color(theme::border_active())
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .flex()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme::accent())
                                        .child("CAPTURED"),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(theme::text_muted())
                                        .child("Your history"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(pill_badge("TEXT"))
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(theme::text_primary())
                                        .truncate()
                                        .child(OB_DEMO_TEXT),
                                ),
                        )
                        .with_animation(
                            ("ob-demo-reveal", 0u64),
                            gpui::Animation::new(std::time::Duration::from_millis(240))
                                .with_easing(gpui::ease_out_quint()),
                            |el, t| el.opacity(t).mt(px((1.0 - t) * 8.0)),
                        ),
                )
            })
            .into_any_element(),

        2 => div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::accent())
                    .child("IMAGES TOO"),
            )
            .child(
                div()
                    .text_size(px(20.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::text_primary())
                    .child("Screenshots, captured."),
            )
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(theme::text_secondary())
                    .child("Copy an image anywhere and it shows up here instantly — with its dimensions, ready to paste back."),
            )
            .child(
                div()
                    .p(px(14.0))
                    .rounded(px(14.0))
                    .bg(theme::bg_card())
                    .border_1()
                    .border_color(theme::border_hover())
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(pill_badge("IMAGE"))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme::text_muted())
                                    .child("gradient swatch"),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .h(px(116.0))
                            .rounded(px(10.0))
                            .bg(linear_gradient(
                                135.0,
                                linear_color_stop(theme::accent(), 0.0),
                                linear_color_stop(theme::swatch_blue(), 1.0),
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(theme::text_secondary())
                            .child("240 × 120"),
                    ),
            )
            .into_any_element(),

        3 => div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .size(px(52.0))
                    .rounded(px(16.0))
                    .bg(theme::accent_soft())
                    .border_1()
                    .border_color(theme::border_hover())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(svg_icon("icons/sun.svg", 24.0, theme::accent())),
            )
            .child(
                div()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::accent())
                    .child("STAY READY"),
            )
            .child(
                div()
                    .text_size(px(20.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::text_primary())
                    .child("Two keys. Secrets skipped."),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .p(px(11.0))
                            .rounded(px(11.0))
                            .bg(theme::bg_card())
                            .border_1()
                            .border_color(theme::border_subtle())
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(svg_icon("icons/zap.svg", 15.0, theme::accent()))
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(px(12.0))
                                    .text_color(theme::text_primary())
                                    .child("Open ClipSync anywhere"),
                            )
                            .child(kbd_chip("Ctrl"))
                            .child(kbd_chip("Shift"))
                            .child(kbd_chip("V")),
                    )
                    .child(
                        div()
                            .p(px(11.0))
                            .rounded(px(11.0))
                            .bg(theme::bg_card())
                            .border_1()
                            .border_color(theme::border_subtle())
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(svg_icon("icons/shield.svg", 15.0, theme::accent()))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(theme::text_primary())
                                    .child("Passwords & keys auto-skipped"),
                            ),
                    ),
            )
            .child(
                div()
                    .p(px(12.0))
                    .rounded(px(12.0))
                    .bg(theme::bg_card())
                    .border_1()
                    .border_color(theme::border_hover())
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text_primary())
                                    .child("Start on login"),
                            )
                            .child(toggle_switch("ob-startup-toggle", state.startup, on_toggle_startup)),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(theme::text_secondary())
                            .child("Runs quietly in the tray. Opens hidden."),
                    ),
            )
            .into_any_element(),

        _ => div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::accent())
                    .child("YOURS TO TUNE"),
            )
            .child(
                div()
                    .text_size(px(20.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::text_primary())
                    .child("Settings, not surprises."),
            )
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(theme::text_secondary())
                    .child("Everything above is a switch. Turn secret filtering on or off, choose when old clips expire, keep images or drop them."),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .p(px(11.0))
                            .rounded(px(11.0))
                            .bg(theme::bg_card())
                            .border_1()
                            .border_color(theme::border_subtle())
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(svg_icon("icons/shield.svg", 15.0, theme::accent()))
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(px(12.0))
                                    .text_color(theme::text_primary())
                                    .child("Secret filtering"),
                            )
                            .child(pill_badge("On / Off")),
                    )
                    .child(
                        div()
                            .p(px(11.0))
                            .rounded(px(11.0))
                            .bg(theme::bg_card())
                            .border_1()
                            .border_color(theme::border_subtle())
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(svg_icon("icons/clock.svg", 15.0, theme::accent()))
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(px(12.0))
                                    .text_color(theme::text_primary())
                                    .child("Auto-expire history"),
                            )
                            .child(pill_badge("1 / 7 / 30d")),
                    ),
            )
            .child(
                div()
                    .p(px(12.0))
                    .rounded(px(12.0))
                    .bg(theme::bg_card())
                    .border_1()
                    .border_color(theme::border_hover())
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text_primary())
                                    .child("Skip passwords & keys"),
                            )
                            .child(toggle_switch(
                                "ob-privacy-toggle",
                                state.skip_secrets,
                                on_toggle_privacy,
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(theme::text_secondary())
                            .child("Leave this on unless you specifically want raw secrets stored."),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .text_size(px(11.0))
                    .text_color(theme::text_muted())
                    .child("Settings live behind the gear icon, or press")
                    .child(kbd_chip("Ctrl"))
                    .child(kbd_chip(",")),
            )
            .into_any_element(),
    };

    div()
        .id("onboarding-overlay")
        .absolute()
        .inset(px(1.0))
        .rounded(px(theme::WINDOW_INNER_RADIUS))
        .overflow_hidden()
        .bg(theme::bg_primary())
        .p(px(22.0))
        .flex()
        .flex_col()
        .justify_between()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .children((0..OB_STEPS).map(|index| {
                    let color = if index == step {
                        theme::accent()
                    } else if index < step {
                        theme::accent_dim()
                    } else {
                        theme::control_bg()
                    };
                    div().flex_1().h(px(3.0)).rounded_full().bg(color)
                })),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .justify_center()
                .py(px(16.0))
                .child(body)
                .with_animation(
                    ("ob-step", step),
                    gpui::Animation::new(std::time::Duration::from_millis(240))
                        .with_easing(gpui::ease_out_quint()),
                    |el, t| el.opacity(t).mt(px((1.0 - t) * 12.0)),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(if step < OB_STEPS - 1 {
                    div()
                        .id("ob-skip-btn")
                        .px(px(12.0))
                        .py(px(8.0))
                        .text_size(px(12.5))
                        .text_color(theme::text_muted())
                        .cursor_pointer()
                        .hover(|s| s.text_color(theme::text_primary()))
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            cx.stop_propagation();
                            on_skip(window, cx);
                        })
                        .child("Skip")
                        .into_any_element()
                } else {
                    div().into_any_element()
                })
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .when(step > 0, |this| {
                            this.child(
                                div()
                                    .id("ob-back-btn")
                                    .px(px(16.0))
                                    .h(px(36.0))
                                    .rounded(px(10.0))
                                    .bg(theme::control_bg())
                                    .border_1()
                                    .border_color(theme::border_subtle())
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text_primary())
                                    .cursor_pointer()
                                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                        cx.stop_propagation();
                                        on_back(window, cx);
                                    })
                                    .child("Back"),
                            )
                        })
                        .child(
                            div()
                                .id("ob-next-btn")
                                .px(px(18.0))
                                .h(px(36.0))
                                .rounded(px(10.0))
                                .bg(theme::accent())
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(0x000000))
                                .cursor_pointer()
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    cx.stop_propagation();
                                    on_next(window, cx);
                                })
                                .child(if step == OB_STEPS - 1 {
                                    "Start copying"
                                } else {
                                    "Next"
                                }),
                        ),
                ),
        )
        .into_any_element()
}
