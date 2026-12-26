use gpui::prelude::*;
use gpui::{div, px, rgb, AnimationExt, AnyElement, App, Entity, FontWeight, MouseButton, Window};

use ryz_clipsync_lib::model::{ImportResult, SelectBackupResult};
use crate::theme;
use crate::ui::components::{cyber_checkbox, svg_icon};
use crate::ui::text_input::TextInput;

pub struct ExportModalState {
    pub encrypt: bool,
    pub include_images: bool,
    pub show_password: bool,
    pub error: String,
    pub busy: bool,
    pub password_input: Entity<TextInput>,
    pub confirm_input: Entity<TextInput>,
}

impl ExportModalState {
    pub fn new(cx: &mut App) -> Self {
        let password_input = cx.new(|cx| {
            TextInput::new("export-password-input", "Encryption password...", cx).password(true)
        });
        let confirm_input = cx.new(|cx| {
            TextInput::new("export-confirm-input", "Confirm password...", cx).password(true)
        });
        Self {
            encrypt: true,
            include_images: true,
            show_password: false,
            error: String::new(),
            busy: false,
            password_input,
            confirm_input,
        }
    }

    pub fn reset(&mut self, cx: &mut App) {
        self.encrypt = true;
        self.include_images = true;
        self.show_password = false;
        self.error.clear();
        self.busy = false;
        self.password_input.update(cx, |input, cx| {
            input.set_password(true, cx);
            input.clear(cx);
        });
        self.confirm_input.update(cx, |input, cx| {
            input.set_password(true, cx);
            input.clear(cx);
        });
    }

    pub fn toggle_show_password(&mut self, cx: &mut App) {
        self.show_password = !self.show_password;
        let masked = !self.show_password;
        self.password_input
            .update(cx, |input, cx| input.set_password(masked, cx));
        self.confirm_input
            .update(cx, |input, cx| input.set_password(masked, cx));
    }
}

pub struct ImportModalState {
    pub file: Option<SelectBackupResult>,
    pub show_password: bool,
    pub replace_mode: bool,
    pub error: String,
    pub busy: bool,
    pub password_input: Entity<TextInput>,
}

impl ImportModalState {
    pub fn new(cx: &mut App) -> Self {
        let password_input = cx.new(|cx| {
            TextInput::new("import-password-input", "Password to decrypt...", cx).password(true)
        });
        Self {
            file: None,
            show_password: false,
            replace_mode: false,
            error: String::new(),
            busy: false,
            password_input,
        }
    }

    pub fn open_with(&mut self, file: SelectBackupResult, cx: &mut App) {
        self.file = Some(file);
        self.show_password = false;
        self.replace_mode = false;
        self.error.clear();
        self.busy = false;
        self.password_input.update(cx, |input, cx| {
            input.set_password(true, cx);
            input.clear(cx);
        });
    }

    pub fn toggle_show_password(&mut self, cx: &mut App) {
        self.show_password = !self.show_password;
        let masked = !self.show_password;
        self.password_input
            .update(cx, |input, cx| input.set_password(masked, cx));
    }
}

pub fn render_confirm_modal(
    anim_gen: u64,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
    on_confirm: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let on_close_btn = std::rc::Rc::new(on_close);
    let on_close_bg = on_close_btn.clone();
    let (card_dur, card_ease) =
        gpui::sampled_easing(gpui::SpringConfig::new(300.0, 22.0, 1.0), 0.005);

    div()
        .id("confirm-modal-overlay")
        .absolute()
        .inset(px(1.0))
        .rounded(px(theme::WINDOW_INNER_RADIUS))
        .overflow_hidden()
        .bg(theme::bg_overlay())
        .flex()
        .items_center()
        .justify_center()
        .p(px(20.0))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            on_close_bg(window, cx);
        })
        .with_animation(
            ("confirm-backdrop-in", anim_gen),
            gpui::Animation::new(std::time::Duration::from_millis(180))
                .with_easing(gpui::ease_out_quint()),
            |el, t| el.opacity(t),
        )
        .child(
            div()
                .id("confirm-modal-card")
                .w_full()
                .max_w(px(330.0))
                .rounded(px(14.0))
                .bg(theme::bg_secondary())
                .border_1()
                .border_color(theme::border_danger())
                .shadow(vec![theme::shadow_elevated(), theme::glow_danger()])
                .p(px(22.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .size(px(46.0))
                        .rounded(px(14.0))
                        .bg(theme::danger_soft())
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg_icon("icons/trash.svg", 22.0, theme::danger())),
                )
                .child(
                    div()
                        .text_size(px(16.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::text_primary())
                        .child("Clear History?"),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(theme::text_secondary())
                        .text_center()
                        .child("This will permanently delete all clip history. This action cannot be undone."),
                )
                .child(
                    div()
                        .mt(px(8.0))
                        .w_full()
                        .flex()
                        .gap(px(10.0))
                        .child(
                            div()
                                .id("cancel-delete-btn")
                                .flex_1()
                                .h(px(38.0))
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
                                .hover(|s| s.bg(theme::control_bg_strong()))
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    cx.stop_propagation();
                                    on_close_btn(window, cx);
                                })
                                .child("Cancel"),
                        )
                        .child(
                            div()
                                .id("confirm-delete-btn")
                                .flex_1()
                                .h(px(38.0))
                                .rounded(px(10.0))
                                .bg(theme::danger())
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(0xffffff))
                                .cursor_pointer()
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    cx.stop_propagation();
                                    on_confirm(window, cx);
                                })
                                .child("Delete All"),
                        ),
                )
                .with_animation(
                    ("confirm-card-in", anim_gen),
                    gpui::Animation::new(card_dur).with_easing(card_ease),
                    |el, t| el.opacity(t.clamp(0.0, 1.0)).mt(px((1.0 - t) * 18.0)),
                ),
        )
        .into_any_element()
}

pub fn render_export_modal(
    anim_gen: u64,
    state: &ExportModalState,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
    on_toggle_encrypt: impl Fn(&mut Window, &mut App) + 'static,
    on_toggle_images: impl Fn(&mut Window, &mut App) + 'static,
    on_toggle_show_pwd: impl Fn(&mut Window, &mut App) + 'static,
    on_submit: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let on_close_btn = std::rc::Rc::new(on_close);
    let on_close_bg = on_close_btn.clone();
    let encrypt = state.encrypt;
    let include_images = state.include_images;
    let show_pwd = state.show_password;
    let error = state.error.clone();
    let busy = state.busy;
    let (card_dur, card_ease) =
        gpui::sampled_easing(gpui::SpringConfig::new(300.0, 22.0, 1.0), 0.005);

    div()
        .id("export-modal-overlay")
        .absolute()
        .inset(px(1.0))
        .rounded(px(theme::WINDOW_INNER_RADIUS))
        .overflow_hidden()
        .bg(theme::bg_overlay())
        .flex()
        .items_center()
        .justify_center()
        .p(px(18.0))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            on_close_bg(window, cx);
        })
        .with_animation(
            ("export-backdrop-in", anim_gen),
            gpui::Animation::new(std::time::Duration::from_millis(180))
                .with_easing(gpui::ease_out_quint()),
            |el, t| el.opacity(t),
        )
        .child(
            div()
                .id("export-modal-card")
                .w_full()
                .max_w(px(360.0))
                .rounded(px(14.0))
                .bg(theme::bg_secondary())
                .border_1()
                .border_color(theme::border_hover())
                .shadow(vec![theme::shadow_elevated(), theme::glow_subtle()])
                .p(px(20.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .size(px(44.0))
                                .rounded(px(13.0))
                                .bg(theme::accent_soft())
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(svg_icon("icons/upload.svg", 20.0, theme::accent())),
                        )
                        .child(
                            div()
                                .text_size(px(16.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::text_primary())
                                .child("Export Backup"),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(theme::text_secondary())
                                .text_center()
                                .child("Save your clipboard history, screenshots, and settings into a secure container."),
                        ),
                )
                .child(cyber_checkbox(
                    "export-encrypt-check",
                    encrypt,
                    "Encrypt with AES-256 password",
                    on_toggle_encrypt,
                ))
                .when(encrypt, |this| {
                    this.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(div().flex_1().child(state.password_input.clone()))
                                    .child(
                                        div()
                                            .id("export-show-pwd")
                                            .size(px(34.0))
                                            .rounded(px(9.0))
                                            .bg(theme::bg_input())
                                            .border_1()
                                            .border_color(theme::border_subtle())
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .hover(|s| s.border_color(theme::border_hover()))
                                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                                cx.stop_propagation();
                                                on_toggle_show_pwd(window, cx);
                                            })
                                            .child(svg_icon(
                                                if show_pwd {
                                                    "icons/eye-off.svg"
                                                } else {
                                                    "icons/eye.svg"
                                                },
                                                14.0,
                                                theme::text_secondary(),
                                            )),
                                    ),
                            )
                            .child(state.confirm_input.clone())
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme::text_muted())
                                    .child("Without this password, the backup cannot be recovered."),
                            ),
                    )
                })
                .child(cyber_checkbox(
                    "export-images-check",
                    include_images,
                    "Include saved screenshots & images",
                    on_toggle_images,
                ))
                .when(!error.is_empty(), |this| {
                    this.child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme::danger())
                            .child(error),
                    )
                })
                .child(
                    div()
                        .mt(px(6.0))
                        .flex()
                        .gap(px(10.0))
                        .child(
                            div()
                                .id("export-cancel-btn")
                                .flex_1()
                                .h(px(38.0))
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
                                .hover(|s| s.bg(theme::control_bg_strong()))
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    cx.stop_propagation();
                                    on_close_btn(window, cx);
                                })
                                .child("Cancel"),
                        )
                        .child(
                            div()
                                .id("export-confirm-btn")
                                .flex_1()
                                .h(px(38.0))
                                .rounded(px(10.0))
                                .bg(theme::accent())
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(0x000000))
                                .when(!busy, |this| {
                                    this.cursor_pointer().on_mouse_down(
                                        MouseButton::Left,
                                        move |_, window, cx| {
                                            cx.stop_propagation();
                                            on_submit(window, cx);
                                        },
                                    )
                                })
                                .child(if busy { "Exporting..." } else { "Export" }),
                        ),
                )
                .with_animation(
                    ("export-card-in", anim_gen),
                    gpui::Animation::new(card_dur).with_easing(card_ease),
                    |el, t| el.opacity(t.clamp(0.0, 1.0)).mt(px((1.0 - t) * 18.0)),
                ),
        )
        .into_any_element()
}

pub fn render_import_modal(
    anim_gen: u64,
    state: &ImportModalState,
    on_close: impl Fn(&mut Window, &mut App) + 'static,
    on_toggle_show_pwd: impl Fn(&mut Window, &mut App) + 'static,
    on_set_mode: impl Fn(bool, &mut Window, &mut App) + Clone + 'static,
    on_submit: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let (card_dur, card_ease) =
        gpui::sampled_easing(gpui::SpringConfig::new(300.0, 22.0, 1.0), 0.005);
    let on_close_btn = std::rc::Rc::new(on_close);
    let on_close_bg = on_close_btn.clone();
    let encrypted = state.file.as_ref().map(|f| f.is_encrypted).unwrap_or(false);
    let file_name = state
        .file
        .as_ref()
        .and_then(|f| f.file_name.clone())
        .unwrap_or_else(|| "backup.clipsyncbak".to_string());
    let item_count = state
        .file
        .as_ref()
        .and_then(|f| f.metadata.as_ref())
        .map(|m| m.item_count)
        .unwrap_or(0);
    let show_pwd = state.show_password;
    let replace = state.replace_mode;
    let error = state.error.clone();
    let busy = state.busy;
    let set_merge = on_set_mode.clone();
    let set_replace = on_set_mode;

    let mode_card = |id: &'static str,
                     active: bool,
                     title: &'static str,
                     desc: &'static str,
                     cb: Box<dyn Fn(&mut Window, &mut App)>| {
        div()
            .id(id)
            .w_full()
            .p(px(10.0))
            .rounded(px(11.0))
            .bg(if active {
                theme::bg_card_hover()
            } else {
                theme::bg_card()
            })
            .border_1()
            .border_color(if active {
                theme::border_active()
            } else {
                theme::border_subtle()
            })
            .flex()
            .items_center()
            .gap(px(10.0))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                cb(window, cx);
            })
            .child(
                div()
                    .size(px(16.0))
                    .flex_shrink_0()
                    .rounded_full()
                    .border_1()
                    .border_color(if active {
                        theme::accent()
                    } else {
                        theme::text_muted()
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(active, |this| {
                        this.child(div().size(px(8.0)).rounded_full().bg(theme::accent()))
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text_primary())
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme::text_secondary())
                            .child(desc),
                    ),
            )
    };

    div()
        .id("import-modal-overlay")
        .absolute()
        .inset(px(1.0))
        .rounded(px(theme::WINDOW_INNER_RADIUS))
        .overflow_hidden()
        .bg(theme::bg_overlay())
        .flex()
        .items_center()
        .justify_center()
        .p(px(18.0))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            on_close_bg(window, cx);
        })
        .with_animation(
            ("import-backdrop-in", anim_gen),
            gpui::Animation::new(std::time::Duration::from_millis(180))
                .with_easing(gpui::ease_out_quint()),
            |el, t| el.opacity(t),
        )
        .child(
            div()
                .id("import-modal-card")
                .w_full()
                .max_w(px(360.0))
                .rounded(px(14.0))
                .bg(theme::bg_secondary())
                .border_1()
                .border_color(theme::border_hover())
                .shadow(vec![theme::shadow_elevated(), theme::glow_subtle()])
                .p(px(20.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .size(px(44.0))
                                .rounded(px(13.0))
                                .bg(theme::accent_soft())
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(svg_icon("icons/download.svg", 20.0, theme::accent())),
                        )
                        .child(
                            div()
                                .text_size(px(16.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::text_primary())
                                .child("Restore Backup"),
                        )
                        .child(
                            div()
                                .px(px(10.0))
                                .py(px(3.0))
                                .rounded_full()
                                .bg(theme::accent_soft())
                                .border_1()
                                .border_color(theme::border_hover())
                                .text_size(px(11.0))
                                .text_color(theme::accent())
                                .child(format!("{file_name} ({item_count} items)")),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(theme::text_secondary())
                                .text_center()
                                .child(if encrypted {
                                    "This backup is encrypted. Enter password to restore."
                                } else {
                                    "Choose how to restore your backup."
                                }),
                        ),
                )
                .when(encrypted, |this| {
                    this.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::text_secondary())
                                    .child("Backup Password"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(div().flex_1().child(state.password_input.clone()))
                                    .child(
                                        div()
                                            .id("import-show-pwd")
                                            .size(px(34.0))
                                            .rounded(px(9.0))
                                            .bg(theme::bg_input())
                                            .border_1()
                                            .border_color(theme::border_subtle())
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .hover(|s| s.border_color(theme::border_hover()))
                                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                                cx.stop_propagation();
                                                on_toggle_show_pwd(window, cx);
                                            })
                                            .child(svg_icon(
                                                if show_pwd {
                                                    "icons/eye-off.svg"
                                                } else {
                                                    "icons/eye.svg"
                                                },
                                                14.0,
                                                theme::text_secondary(),
                                            )),
                                    ),
                            ),
                    )
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(mode_card(
                            "restore-mode-merge",
                            !replace,
                            "Merge (Recommended)",
                            "Add new clips to current history without overwriting",
                            Box::new(move |w, cx| set_merge(false, w, cx)),
                        ))
                        .child(mode_card(
                            "restore-mode-replace",
                            replace,
                            "Full Replace",
                            "Overwrite existing clips and restore exact state",
                            Box::new(move |w, cx| set_replace(true, w, cx)),
                        )),
                )
                .when(!error.is_empty(), |this| {
                    this.child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme::danger())
                            .child(error),
                    )
                })
                .child(
                    div()
                        .mt(px(6.0))
                        .flex()
                        .gap(px(10.0))
                        .child(
                            div()
                                .id("import-cancel-btn")
                                .flex_1()
                                .h(px(38.0))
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
                                .hover(|s| s.bg(theme::control_bg_strong()))
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    cx.stop_propagation();
                                    on_close_btn(window, cx);
                                })
                                .child("Cancel"),
                        )
                        .child(
                            div()
                                .id("import-confirm-btn")
                                .flex_1()
                                .h(px(38.0))
                                .rounded(px(10.0))
                                .bg(theme::accent())
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(0x000000))
                                .when(!busy, |this| {
                                    this.cursor_pointer().on_mouse_down(
                                        MouseButton::Left,
                                        move |_, window, cx| {
                                            cx.stop_propagation();
                                            on_submit(window, cx);
                                        },
                                    )
                                })
                                .child(if busy { "Restoring..." } else { "Restore" }),
                        ),
                )
                .with_animation(
                    ("import-card-in", anim_gen),
                    gpui::Animation::new(card_dur).with_easing(card_ease),
                    |el, t| el.opacity(t.clamp(0.0, 1.0)).mt(px((1.0 - t) * 18.0)),
                ),
        )
        .into_any_element()
}

#[allow(dead_code)]
fn _check_import_result(_r: &ImportResult) {}
