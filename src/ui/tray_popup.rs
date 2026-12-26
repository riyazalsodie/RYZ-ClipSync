use gpui::prelude::*;
use gpui::{
    div, px, rgb, AnimationExt, AnyElement, Context, FontWeight, MouseButton, Render, Window,
};

use ryz_clipsync_lib::backend::{AppEvent, Backend};
use ryz_clipsync_lib::model::ClipItem;
use crate::theme;
use crate::ui::components::svg_icon;

pub struct TrayPopup {
    backend: Backend,
    recent: Vec<ClipItem>,
    monitoring: bool,
    auto_startup: bool,
}

impl TrayPopup {
    pub fn new(backend: Backend) -> Self {
        let recent = backend.recent_items(5);
        let monitoring = backend.monitoring();
        let auto_startup = backend.get_auto_startup();
        Self {
            backend,
            recent,
            monitoring,
            auto_startup,
        }
    }

    pub fn refresh(&mut self, history: Vec<ClipItem>, cx: &mut Context<Self>) {
        self.recent = history.into_iter().take(5).collect();
        cx.notify();
    }

    pub fn apply_monitoring(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.monitoring = enabled;
        cx.notify();
    }

    pub fn apply_auto_startup(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.auto_startup = enabled;
        cx.notify();
    }

    fn preview_text(item: &ClipItem) -> String {
        if item.is_image() {
            return match (item.width, item.height) {
                (Some(w), Some(h)) => format!("Image ({w}×{h})"),
                _ => "Image".to_string(),
            };
        }
        let cleaned = item
            .text
            .as_deref()
            .unwrap_or("")
            .replace(['\n', '\r'], " ");
        let chars: Vec<char> = cleaned.chars().collect();
        if chars.len() > 35 {
            let prefix: String = chars[..35].iter().collect();
            format!("{prefix}...")
        } else {
            cleaned
        }
    }

    fn menu_row(
        id: &'static str,
        icon: &'static str,
        label: &'static str,
        shortcut: Option<&'static str>,
        danger: bool,
        on_click: impl Fn(&mut Window, &mut gpui::App) + 'static,
    ) -> AnyElement {
        let base_color = if danger {
            theme::danger()
        } else {
            theme::text_primary()
        };
        let icon_color = if danger {
            theme::danger()
        } else {
            theme::text_muted()
        };

        div()
            .id(id)
            .px(px(12.0))
            .py(px(9.0))
            .rounded(px(8.0))
            .flex()
            .items_center()
            .gap(px(11.0))
            .cursor_pointer()
            .hover(move |s| {
                if danger {
                    s.bg(theme::bg_hover_danger()).text_color(theme::danger())
                } else {
                    s.bg(theme::bg_hover_green()).text_color(theme::accent())
                }
            })
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                on_click(window, cx);
            })
            .child(svg_icon(icon, 14.5, icon_color))
            .child(
                div()
                    .flex_1()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(base_color)
                    .child(label),
            )
            .when_some(shortcut, |this, sc| {
                this.child(
                    div()
                        .text_size(px(10.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text_muted())
                        .child(sc),
                )
            })
            .into_any_element()
    }
}

impl Render for TrayPopup {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let backend_open = self.backend.clone();
        let backend_latest = self.backend.clone();
        let latest_item = self.recent.first().cloned();
        let backend_mon = self.backend.clone();
        let backend_clear = self.backend.clone();
        let backend_startup = self.backend.clone();
        let backend_quit = self.backend.clone();
        let auto_startup = self.auto_startup;
        let monitoring = self.monitoring;

        div()
            .id("tray-popup-root")
            .font_family(theme::FONT_FAMILY)
            .size_full()
            .p(px(6.0))
            .rounded(px(12.0))
            .overflow_hidden()
            .bg(theme::bg_secondary())
            .border_1()
            .border_color(theme::border_window())
            .shadow(vec![theme::shadow_elevated(), theme::glow_subtle()])
            .flex()
            .flex_col()
            .gap(px(2.0))
            .text_color(theme::text_primary())
            .child(Self::menu_row(
                "tray-open-main",
                "icons/clipboard.svg",
                "Open RYZ ClipSync",
                Some("Ctrl+Shift+V"),
                false,
                move |window, _| {
                    window.remove_window();
                    let _ = backend_open.events.send(AppEvent::ShowMainWindow);
                },
            ))
            .child(Self::menu_row(
                "tray-copy-latest",
                "icons/copy.svg",
                "Copy Latest Item",
                None,
                false,
                move |window, _| {
                    if let Some(item) = latest_item.as_ref() {
                        let _ = backend_latest.copy_item(item);
                    }
                    window.remove_window();
                },
            ))
            .child(div().my(px(4.0)).mx(px(10.0)).h(px(1.0)).bg(theme::border_tray()))
            .child(
                div()
                    .px(px(12.0))
                    .pt(px(4.0))
                    .pb(px(3.0))
                    .text_size(px(9.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme::text_muted())
                    .child("RECENT CLIPS"),
            )
            .children(if self.recent.is_empty() {
                vec![div()
                    .px(px(38.0))
                    .py(px(7.0))
                    .text_size(px(11.5))
                    .text_color(theme::text_muted())
                    .child("No items")
                    .into_any_element()]
            } else {
                self.recent
                    .iter()
                    .take(5)
                    .enumerate()
                    .map(|(index, item)| {
                        let preview = format!("{}. {}", index + 1, Self::preview_text(item));
                        let cloned = item.clone();
                        let backend_copy = self.backend.clone();
                        div()
                            .id(format!("tray-recent-{index}"))
                            .px(px(12.0))
                            .pl(px(36.0))
                            .py(px(7.0))
                            .rounded(px(6.0))
                            .text_size(px(11.5))
                            .text_color(theme::text_secondary())
                            .truncate()
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::bg_card_hover()).text_color(theme::accent()))
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                let _ = backend_copy.copy_item(&cloned);
                                window.remove_window();
                            })
                            .child(preview)
                            .into_any_element()
                    })
                    .collect()
            })
            .child(div().my(px(4.0)).mx(px(10.0)).h(px(1.0)).bg(theme::border_tray()))
            .child(Self::menu_row(
                "tray-toggle-mon",
                if monitoring {
                    "icons/pause.svg"
                } else {
                    "icons/play.svg"
                },
                if monitoring {
                    "Pause Monitoring"
                } else {
                    "Resume Monitoring"
                },
                None,
                false,
                move |_, _| {
                    backend_mon.toggle_monitoring();
                },
            ))
            .child(Self::menu_row(
                "tray-clear-all",
                "icons/trash.svg",
                "Clear All History",
                None,
                true,
                move |window, _| {
                    let _ = backend_clear.delete_all();
                    window.remove_window();
                },
            ))
            .child(
                div()
                    .id("tray-toggle-startup")
                    .px(px(12.0))
                    .py(px(9.0))
                    .rounded(px(8.0))
                    .flex()
                    .items_center()
                    .gap(px(11.0))
                    .cursor_pointer()
                    .hover(|s| s.bg(theme::bg_hover_green()).text_color(theme::accent()))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            let next = !this.auto_startup;
                            if backend_startup.set_auto_startup(next) {
                                this.auto_startup = next;
                            }
                            cx.notify();
                        }),
                    )
                    .child(svg_icon("icons/rotate.svg", 14.5, theme::text_muted()))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .child("Auto Startup"),
                    )
                    .child(
                        div()
                            .w(px(32.0))
                            .h(px(16.0))
                            .rounded_full()
                            .relative()
                            .bg(if auto_startup {
                                theme::accent_solid()
                            } else {
                                theme::toggle_off_bg()
                            })
                            .border_1()
                            .border_color(if auto_startup {
                                theme::accent()
                            } else {
                                theme::border_subtle()
                            })
                            .when(auto_startup, |el| el.shadow(vec![theme::glow_accent()]))
                            .child(
                                div()
                                    .absolute()
                                    .top(px(1.5))
                                    .size(px(11.0))
                                    .rounded_full()
                                    .bg(if auto_startup {
                                        rgb(0x001409).into()
                                    } else {
                                        theme::text_muted()
                                    })
                                    .with_spring(
                                        "tray-startup-knob",
                                        gpui::SpringAnimation::new(gpui::SpringConfig::new(
                                            460.0, 30.0, 1.0,
                                        ))
                                        .to(if auto_startup { px(17.0) } else { px(2.0) })
                                        .with_epsilon(0.15),
                                        |knob, left| knob.left(left),
                                    ),
                            ),
                    ),
            )
            .child(div().my(px(4.0)).mx(px(10.0)).h(px(1.0)).bg(theme::border_tray()))
            .child(Self::menu_row(
                "tray-quit",
                "icons/quit.svg",
                "Quit RYZ ClipSync",
                None,
                false,
                move |_, _| {
                    let _ = backend_quit.events.send(AppEvent::Quit);
                },
            ))
            .with_animation(
                "tray-slide-up",
                gpui::Animation::new(std::time::Duration::from_millis(170))
                    .with_easing(gpui::ease_out_quint()),
                |el, t| el.opacity(t).mt(px((1.0 - t) * 8.0)),
            )
    }
}
