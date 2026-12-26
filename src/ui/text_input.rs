use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    div, pulsating_between, px, Animation, AnimationExt, ClipboardItem, Context, EventEmitter,
    FocusHandle, Focusable, KeyDownEvent, MouseButton, Render, SharedString, Window,
};

use crate::theme;

pub enum TextInputEvent {
    Change(String),
    Submit(String),
}

/// Reusable single-line text / password / numeric input built directly on GPUI.
pub struct TextInput {
    id: SharedString,
    value: String,
    placeholder: SharedString,
    cursor: usize,
    selected_all: bool,
    password: bool,
    numeric_only: bool,
    centered: bool,
    font_size: f32,
    height: f32,
    leading_pad: f32,
    focus_handle: FocusHandle,
}

impl EventEmitter<TextInputEvent> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TextInput {
    pub fn new(
        id: impl Into<SharedString>,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            id: id.into(),
            value: String::new(),
            placeholder: placeholder.into(),
            cursor: 0,
            selected_all: false,
            password: false,
            numeric_only: false,
            centered: false,
            font_size: 13.0,
            height: 36.0,
            leading_pad: 10.0,
            focus_handle: cx.focus_handle(),
        }
    }

    pub fn password(mut self, password: bool) -> Self {
        self.password = password;
        self
    }

    pub fn numeric_only(mut self, numeric_only: bool) -> Self {
        self.numeric_only = numeric_only;
        self
    }

    pub fn centered(mut self, centered: bool) -> Self {
        self.centered = centered;
        self
    }

    pub fn compact(mut self, height: f32, font_size: f32) -> Self {
        self.height = height;
        self.font_size = font_size;
        self
    }

    pub fn leading_padding(mut self, pad: f32) -> Self {
        self.leading_pad = pad;
        self
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn set_password(&mut self, password: bool, cx: &mut Context<Self>) {
        self.password = password;
        cx.notify();
    }

    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        self.value = value.into();
        self.cursor = self.value.len();
        self.selected_all = false;
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.value.clear();
        self.cursor = 0;
        self.selected_all = false;
        cx.notify();
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
    }

    fn insert_text(&mut self, text: &str, cx: &mut Context<Self>) {
        let filtered: String = if self.numeric_only {
            text.chars().filter(|ch| ch.is_ascii_digit()).collect()
        } else {
            text.chars()
                .filter(|ch| !matches!(ch, '\n' | '\r' | '\0'))
                .collect()
        };
        if filtered.is_empty() {
            return;
        }
        if self.selected_all {
            self.value.clear();
            self.cursor = 0;
            self.selected_all = false;
        }
        self.value.insert_str(self.cursor, &filtered);
        self.cursor += filtered.len();
        cx.emit(TextInputEvent::Change(self.value.clone()));
        cx.notify();
    }

    fn prev_boundary(&self, pos: usize) -> usize {
        if pos == 0 {
            return 0;
        }
        self.value[..pos]
            .char_indices()
            .last()
            .map(|(i, _)| i)
            .unwrap_or(0)
    }

    fn next_boundary(&self, pos: usize) -> usize {
        if pos >= self.value.len() {
            return self.value.len();
        }
        self.value[pos..]
            .chars()
            .next()
            .map(|ch| pos + ch.len_utf8())
            .unwrap_or(self.value.len())
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        let cmd = ks.modifiers.control || ks.modifiers.platform;
        let key = ks.key.as_str();

        if cmd && !ks.modifiers.alt {
            match key {
                "a" => {
                    self.selected_all = !self.value.is_empty();
                    self.cursor = self.value.len();
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                "c" => {
                    if !self.password && self.selected_all && !self.value.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                    }
                    cx.stop_propagation();
                    return;
                }
                "x" => {
                    if !self.password && self.selected_all && !self.value.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                        self.value.clear();
                        self.cursor = 0;
                        self.selected_all = false;
                        cx.emit(TextInputEvent::Change(self.value.clone()));
                        cx.notify();
                    }
                    cx.stop_propagation();
                    return;
                }
                "v" => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        self.insert_text(&text, cx);
                    }
                    cx.stop_propagation();
                    return;
                }
                "f" | "," => {
                    // Let app-level shortcuts (Ctrl+F, Ctrl+,) bubble up.
                    return;
                }
                _ => return,
            }
        }

        match key {
            "escape" => {
                // Allow global Escape handler to dismiss overlays.
                return;
            }
            "enter" => {
                cx.emit(TextInputEvent::Submit(self.value.clone()));
                cx.stop_propagation();
                return;
            }
            "backspace" => {
                if self.selected_all {
                    self.value.clear();
                    self.cursor = 0;
                    self.selected_all = false;
                    cx.emit(TextInputEvent::Change(self.value.clone()));
                    cx.notify();
                } else if self.cursor > 0 {
                    let prev = self.prev_boundary(self.cursor);
                    self.value.drain(prev..self.cursor);
                    self.cursor = prev;
                    cx.emit(TextInputEvent::Change(self.value.clone()));
                    cx.notify();
                }
                cx.stop_propagation();
                return;
            }
            "delete" => {
                if self.selected_all {
                    self.value.clear();
                    self.cursor = 0;
                    self.selected_all = false;
                    cx.emit(TextInputEvent::Change(self.value.clone()));
                    cx.notify();
                } else if self.cursor < self.value.len() {
                    let next = self.next_boundary(self.cursor);
                    self.value.drain(self.cursor..next);
                    cx.emit(TextInputEvent::Change(self.value.clone()));
                    cx.notify();
                }
                cx.stop_propagation();
                return;
            }
            "left" => {
                self.selected_all = false;
                self.cursor = self.prev_boundary(self.cursor);
                cx.stop_propagation();
                cx.notify();
                return;
            }
            "right" => {
                self.selected_all = false;
                self.cursor = self.next_boundary(self.cursor);
                cx.stop_propagation();
                cx.notify();
                return;
            }
            "home" => {
                self.selected_all = false;
                self.cursor = 0;
                cx.stop_propagation();
                cx.notify();
                return;
            }
            "end" => {
                self.selected_all = false;
                self.cursor = self.value.len();
                cx.stop_propagation();
                cx.notify();
                return;
            }
            "tab" => {
                return;
            }
            _ => {}
        }

        if let Some(ch) = ks.key_char.as_deref() {
            if !ks.modifiers.control && !ks.modifiers.platform {
                self.insert_text(ch, cx);
                cx.stop_propagation();
                return;
            }
        } else if key.chars().count() == 1 && !ks.modifiers.control && !ks.modifiers.platform {
            let text = if ks.modifiers.shift {
                key.to_uppercase()
            } else {
                key.to_string()
            };
            self.insert_text(&text, cx);
            cx.stop_propagation();
            return;
        } else if key == "space" && !ks.modifiers.control && !ks.modifiers.platform {
            self.insert_text(" ", cx);
            cx.stop_propagation();
            return;
        }

        let _ = window;
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus_handle.is_focused(window);
        let display_value = if self.password {
            "•".repeat(self.value.chars().count())
        } else {
            self.value.clone()
        };
        let char_cursor = self.value[..self.cursor].chars().count();
        let (before, after): (String, String) = if self.password {
            let chars: Vec<char> = display_value.chars().collect();
            let split = char_cursor.min(chars.len());
            (
                chars[..split].iter().collect(),
                chars[split..].iter().collect(),
            )
        } else {
            let split = self.cursor.min(self.value.len());
            (self.value[..split].to_string(), self.value[split..].to_string())
        };

        let is_empty = self.value.is_empty();
        let bg = if focused {
            theme::bg_input_focus()
        } else {
            theme::bg_input()
        };
        let border = if focused {
            theme::border_active()
        } else {
            theme::border_subtle()
        };

        let caret = |id: SharedString, height_px: f32| {
            div()
                .w(px(1.5))
                .h(px(height_px))
                .flex_shrink_0()
                .rounded_full()
                .bg(theme::accent())
                .with_animation(
                    id,
                    Animation::new(Duration::from_millis(1000))
                        .repeat()
                        .with_max_fps(20.0)
                        .with_easing(pulsating_between(0.15, 1.0)),
                    |el, opacity| el.opacity(opacity),
                )
        };
        let caret_id_empty: SharedString = format!("{}-caret-empty", self.id).into();
        let caret_id_inline: SharedString = format!("{}-caret-inline", self.id).into();

        div()
            .id(self.id.clone())
            .track_focus(&self.focus_handle)
            .font_family(theme::FONT_FAMILY)
            .w_full()
            .h(px(self.height))
            .pl(px(self.leading_pad))
            .pr(px(10.0))
            .rounded(px(12.0))
            .bg(bg)
            .border_1()
            .border_color(border)
            .when(focused, |this| {
                this.shadow(vec![theme::glow_focus_ring(), theme::glow_soft()])
            })
            .flex()
            .items_center()
            .when(self.centered, |this| this.justify_center())
            .overflow_hidden()
            .cursor_text()
            .text_size(px(self.font_size))
            .text_color(theme::text_primary())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _event, window, cx| {
                    this.selected_all = false;
                    this.cursor = this.value.len();
                    window.focus(&this.focus_handle, cx);
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_key_down(cx.listener(Self::handle_key_down))
            .child(if is_empty {
                div()
                    .flex()
                    .items_center()
                    .when(focused, |this| {
                        this.child(caret(caret_id_empty, self.font_size + 2.0))
                    })
                    .child(
                        div()
                            .text_color(theme::text_muted())
                            .truncate()
                            .child(self.placeholder.clone()),
                    )
                    .into_any_element()
            } else if self.selected_all && focused {
                div()
                    .px(px(2.0))
                    .rounded(px(3.0))
                    .bg(theme::accent_strong())
                    .text_color(theme::text_primary())
                    .truncate()
                    .child(display_value)
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .items_center()
                    .min_w_0()
                    .child(div().flex_shrink_0().child(before))
                    .when(focused, |this| {
                        this.child(caret(caret_id_inline, self.font_size + 2.0))
                    })
                    .child(div().min_w_0().truncate().child(after))
                    .into_any_element()
            })
    }
}
