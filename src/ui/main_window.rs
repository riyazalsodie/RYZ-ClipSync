use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    div, ease_out_quint, img, linear_color_stop, linear_gradient, pulsating_between, px,
    sampled_easing, Animation, AnimationExt, AnyElement, Context, Entity, FocusHandle, Focusable,
    FontWeight, ImageSource, KeyDownEvent, MouseButton, ObjectFit, Render, RenderImage, Resource,
    ScrollHandle, SpringAnimation, SpringConfig, Subscription, Transformation, Window,
    WindowControlArea,
};
use raw_window_handle::HasWindowHandle;

use crate::assets;
use crate::theme;
use ryz_clipsync_lib::backend::{AppEvent, Backend};
use ryz_clipsync_lib::model::{ClipItem, Settings};
use ryz_clipsync_lib::platform;
use crate::ui::components::{format_count, format_timestamp, svg_icon};
use crate::ui::modals::{
    render_confirm_modal, render_export_modal, render_import_modal, ExportModalState,
    ImportModalState,
};
use crate::ui::onboarding::{render_onboarding, OnboardingState, OB_DEMO_TEXT, OB_STEPS};
use crate::ui::settings::render_settings_panel;
use crate::ui::text_input::{TextInput, TextInputEvent};

const PAGE_SIZE: usize = 50;
const MAX_IMAGE_CACHE: usize = 256;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    All,
    Pinned,
}

#[derive(Clone)]
struct MenuState {
    x: f32,
    y: f32,
    history_index: usize,
    pinned: bool,
    can_open: bool,
}

pub struct MainWindow {
    backend: Backend,
    history: Vec<ClipItem>,
    settings: Settings,
    monitoring: bool,
    auto_startup: bool,
    always_on_top: bool,
    tab: Tab,
    page: usize,
    query: String,
    search_input: Entity<TextInput>,
    page_input: Entity<TextInput>,
    scroll_handle: ScrollHandle,
    image_cache: HashMap<String, Option<Arc<RenderImage>>>,
    settings_open: bool,
    settings_mounted: bool,
    settings_gen: u64,
    list_anim_gen: u64,
    menu_gen: u64,
    modal_gen: u64,
    confirm_open: bool,
    export_open: bool,
    import_open: bool,
    onboarding_open: bool,
    export_state: ExportModalState,
    import_state: ImportModalState,
    onboarding_state: OnboardingState,
    menu: Option<MenuState>,
    toast: Option<(String, u64)>,
    toast_gen: u64,
    root_focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl Focusable for MainWindow {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.root_focus.clone()
    }
}

impl MainWindow {
    pub fn new(backend: Backend, cx: &mut Context<Self>) -> Self {
        let history = backend.history();
        let settings = backend.settings();
        let monitoring = backend.monitoring();
        let auto_startup = backend.get_auto_startup();
        let onboarding_open = !backend.onboarded();

        let search_input = cx.new(|cx| {
            TextInput::new("search-input", "Search clipboard...", cx).leading_padding(36.0)
        });
        let page_input = cx.new(|cx| {
            let mut input = TextInput::new("page-input", "1", cx)
                .numeric_only(true)
                .centered(true)
                .compact(26.0, 11.5);
            input.set_value("1", cx);
            input
        });

        let sub_search = cx.subscribe(&search_input, |this, _, event: &TextInputEvent, cx| {
            if let TextInputEvent::Change(val) = event {
                this.query = val.clone();
                this.page = 1;
                this.list_anim_gen += 1;
                this.sync_page_input(cx);
                this.scroll_handle.set_offset(gpui::point(px(0.0), px(0.0)));
                cx.notify();
            }
        });

        let sub_page = cx.subscribe(&page_input, |this, _, event: &TextInputEvent, cx| {
            if let TextInputEvent::Submit(val) = event {
                let parsed = val.trim().parse::<usize>().unwrap_or(1).max(1);
                this.go_to_page(parsed, cx);
            }
        });

        let export_state = ExportModalState::new(cx);
        let import_state = ImportModalState::new(cx);
        let onboarding_state = OnboardingState::new(auto_startup, settings.skip_secrets);

        Self {
            backend,
            history,
            settings,
            monitoring,
            auto_startup,
            always_on_top: false,
            tab: Tab::All,
            page: 1,
            query: String::new(),
            search_input,
            page_input,
            scroll_handle: ScrollHandle::new(),
            image_cache: HashMap::new(),
            settings_open: false,
            settings_mounted: false,
            settings_gen: 0,
            list_anim_gen: 0,
            menu_gen: 0,
            modal_gen: 0,
            confirm_open: false,
            export_open: false,
            import_open: false,
            onboarding_open,
            export_state,
            import_state,
            onboarding_state,
            menu: None,
            toast: None,
            toast_gen: 0,
            root_focus: cx.focus_handle(),
            _subscriptions: vec![sub_search, sub_page],
        }
    }

    pub fn apply_clipboard_update(&mut self, history: Vec<ClipItem>, cx: &mut Context<Self>) {
        self.history = history;
        let total = self.total_pages();
        if self.page > total {
            self.page = total;
            self.sync_page_input(cx);
        }
        cx.notify();
    }

    pub fn apply_monitoring(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.monitoring = enabled;
        self.settings.monitor_clipboard = enabled;
        cx.notify();
    }

    pub fn apply_auto_startup(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.auto_startup = enabled;
        self.onboarding_state.startup = enabled;
        cx.notify();
    }

    pub fn show_toast(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.toast_gen += 1;
        let generation = self.toast_gen;
        self.toast = Some((message.into(), generation));
        cx.notify();

        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1600))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.toast.as_ref().map(|(_, g)| *g) == Some(generation) {
                    this.toast = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn filtered_indices(&self) -> Vec<usize> {
        let term = self.query.trim().to_lowercase();
        self.history
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                if self.tab == Tab::Pinned && !item.pinned {
                    return false;
                }
                if term.is_empty() {
                    return true;
                }
                if item.is_image() {
                    let dims = match (item.width, item.height) {
                        (Some(w), Some(h)) => format!("{w}x{h} {w}×{h}"),
                        _ => String::new(),
                    };
                    "image img photo picture screenshot".contains(&term) || dims.contains(&term)
                } else {
                    item.text
                        .as_deref()
                        .map(|t| t.to_lowercase().contains(&term))
                        .unwrap_or(false)
                }
            })
            .map(|(idx, _)| idx)
            .collect()
    }

    fn total_pages(&self) -> usize {
        let count = self.filtered_indices().len();
        (count.div_ceil(PAGE_SIZE)).max(1)
    }

    fn sync_page_input(&mut self, cx: &mut Context<Self>) {
        let value = self.page.to_string();
        self.page_input
            .update(cx, |input, cx| input.set_value(value, cx));
    }

    fn set_settings_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.settings_gen += 1;
        let gen = self.settings_gen;
        self.settings_open = open;
        if open {
            self.settings_mounted = true;
            cx.notify();
        } else {
            cx.notify();
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(260))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if !this.settings_open && this.settings_gen == gen {
                        this.settings_mounted = false;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    fn go_to_page(&mut self, next: usize, cx: &mut Context<Self>) {
        let clamped = next.clamp(1, self.total_pages());
        self.page = clamped;
        self.list_anim_gen += 1;
        self.sync_page_input(cx);
        self.scroll_handle.set_offset(gpui::point(px(0.0), px(0.0)));
        cx.notify();
    }

    fn cached_image(&mut self, item: &ClipItem) -> Option<Arc<RenderImage>> {
        let key = item
            .thumbnail
            .as_deref()
            .or(item.data_url.as_deref())
            .or(item.image_path.as_deref())?;
        if let Some(entry) = self.image_cache.get(key) {
            return entry.clone();
        }
        if self.image_cache.len() >= MAX_IMAGE_CACHE {
            self.image_cache.clear();
        }
        let decoded = assets::decode_render_image(key);
        self.image_cache.insert(key.to_string(), decoded.clone());
        decoded
    }

    fn copy_item(&mut self, history_index: usize, cx: &mut Context<Self>) {
        let Some(item) = self.history.get(history_index).cloned() else {
            return;
        };
        let ok = self.backend.copy_item(&item);
        let msg = if ok {
            if item.is_image() {
                "Image Copied!"
            } else {
                "Copied!"
            }
        } else {
            "Could not copy clip"
        };
        self.show_toast(msg, cx);
    }

    fn handle_menu_action(
        &mut self,
        action: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = self.menu.take() else {
            return;
        };
        match action {
            "copy" => self.copy_item(menu.history_index, cx),
            "paste" => {
                if let Some(item) = self.history.get(menu.history_index).cloned() {
                    let _ = self.backend.copy_item(&item);
                    let state = self.backend.state.clone();
                    let raw = HasWindowHandle::window_handle(window).ok().map(|h| h.as_raw());
                    let delivered = platform::paste_into_previous(&state, || {
                        platform::set_window_visible(raw, false);
                    });
                    self.show_toast(
                        if delivered {
                            "Pasted!"
                        } else {
                            "Copied — no previous app found"
                        },
                        cx,
                    );
                }
            }
            "pin" => {
                let (next, pinned) = self.backend.toggle_pin(menu.history_index);
                self.history = next;
                self.show_toast(if pinned { "Pinned" } else { "Unpinned" }, cx);
            }
            "open" => {
                if let Some(text) = self
                    .history
                    .get(menu.history_index)
                    .and_then(|item| item.text.as_deref())
                {
                    if !platform::open_url(text) {
                        self.show_toast("Not a valid link", cx);
                    }
                }
            }
            "delete" => {
                self.history = self.backend.delete_item(menu.history_index);
                let total = self.total_pages();
                if self.page > total {
                    self.page = total;
                    self.sync_page_input(cx);
                }
                self.show_toast("Deleted", cx);
            }
            _ => {}
        }
        cx.notify();
    }

    fn start_export_dialog(&mut self, cx: &mut Context<Self>) {
        if self.history.is_empty() {
            self.show_toast("Clipboard history is empty", cx);
            return;
        }
        self.export_state.reset(cx);
        self.modal_gen += 1;
        self.export_open = true;
        cx.notify();
    }

    fn submit_export(&mut self, cx: &mut Context<Self>) {
        let encrypt = self.export_state.encrypt;
        let include_images = self.export_state.include_images;
        let password = self.export_state.password_input.read(cx).value().to_string();
        let confirm = self.export_state.confirm_input.read(cx).value().to_string();

        if encrypt {
            if password.trim().is_empty() {
                self.export_state.error = "Please enter an encryption password.".to_string();
                cx.notify();
                return;
            }
            if password.len() < 4 {
                self.export_state.error = "Password must be at least 4 characters.".to_string();
                cx.notify();
                return;
            }
            if password != confirm {
                self.export_state.error = "Passwords do not match.".to_string();
                cx.notify();
                return;
            }
        }

        self.export_state.error.clear();
        self.export_state.busy = true;
        cx.notify();

        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    backend.export_backup_to_dialog(encrypt, password, include_images)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.export_state.busy = false;
                if result.canceled {
                    cx.notify();
                    return;
                }
                if result.success {
                    this.export_open = false;
                    this.show_toast(format!("Exported {} items!", result.item_count), cx);
                } else {
                    this.export_state.error = result
                        .error
                        .unwrap_or_else(|| "Failed to export backup.".to_string());
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn start_import_dialog(&mut self, cx: &mut Context<Self>) {
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { backend.select_backup_file() })
                .await;
            let _ = this.update(cx, |this, cx| {
                if result.canceled {
                    return;
                }
                if !result.success {
                    this.show_toast(
                        result
                            .error
                            .unwrap_or_else(|| "Could not read backup file".to_string()),
                        cx,
                    );
                    return;
                }
                this.import_state.open_with(result, cx);
                this.modal_gen += 1;
                this.import_open = true;
                cx.notify();
            });
        })
        .detach();
    }

    fn submit_import(&mut self, cx: &mut Context<Self>) {
        let Some(file) = self.import_state.file.clone() else {
            return;
        };
        let Some(file_path) = file.file_path.clone() else {
            return;
        };
        let password = self.import_state.password_input.read(cx).value().to_string();
        if file.is_encrypted && password.trim().is_empty() {
            self.import_state.error = "Please enter the decryption password.".to_string();
            cx.notify();
            return;
        }

        let mode = if self.import_state.replace_mode {
            "replace"
        } else {
            "merge"
        }
        .to_string();

        self.import_state.error.clear();
        self.import_state.busy = true;
        cx.notify();

        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { backend.import_backup(&file_path, &password, &mode) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.import_state.busy = false;
                if result.success {
                    this.history = this.backend.history();
                    this.settings = this.backend.settings();
                    this.monitoring = this.backend.monitoring();
                    this.page = 1;
                    this.sync_page_input(cx);
                    this.import_open = false;
                    this.show_toast(
                        format!("Restored {} items ({})!", result.added_count, result.mode),
                        cx,
                    );
                } else {
                    this.import_state.error = result
                        .error
                        .unwrap_or_else(|| "Failed to restore backup.".to_string());
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn finish_onboarding(&mut self, cx: &mut Context<Self>) {
        let startup = self.onboarding_state.startup;
        let skip_secrets = self.onboarding_state.skip_secrets;
        self.backend.set_onboarded(true);
        let _ = self.backend.set_auto_startup(startup);
        self.auto_startup = startup;
        self.settings = self.backend.set_bool_setting("skipSecrets", skip_secrets);
        self.onboarding_open = false;
        cx.notify();
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;
        let cmd = ks.modifiers.control || ks.modifiers.platform;
        match ks.key.as_str() {
            "escape" => {
                self.menu = None;
                self.confirm_open = false;
                self.export_open = false;
                self.import_open = false;
                if self.settings_open {
                    self.set_settings_open(false, cx);
                } else {
                    cx.notify();
                }
            }
            "," if cmd => {
                if !self.onboarding_open {
                    self.set_settings_open(!self.settings_open, cx);
                }
            }
            "f" if cmd => {
                if !self.onboarding_open && !self.settings_open {
                    self.search_input.update(cx, |input, cx| input.focus(window, cx));
                }
            }
            _ => {}
        }
    }

    fn render_title_bar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let settings_open = self.settings_open;
        let always_on_top = self.always_on_top;
        let win_active = window.is_window_active();

        let logo_base = div()
            .size(px(22.0))
            .rounded(px(6.0))
            .border_1()
            .border_color(theme::border_subtle())
            .overflow_hidden()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                img(ImageSource::Resource(Resource::Embedded("logo.png".into())))
                    .size(px(20.0)),
            );

        let logo_el: AnyElement = if win_active {
            logo_base
                .with_animation(
                    "logo-alive-pulse",
                    Animation::new(Duration::from_millis(2800))
                        .repeat()
                        .with_max_fps(30.0)
                        .with_easing(pulsating_between(0.0, 1.0)),
                    |el, p| {
                        let glow_alpha = (28.0_f32 + p * 60.0_f32).clamp(0.0, 255.0) as u8;
                        let border_alpha = (42.0_f32 + p * 84.0_f32).clamp(0.0, 255.0) as u8;
                        el.shadow(vec![gpui::BoxShadow {
                            color: gpui::rgba(0x00ff_8800_u32 | glow_alpha as u32).into(),
                            offset: gpui::point(px(0.0), px(0.0)),
                            blur_radius: px(8.0 + p * 8.0),
                            spread_radius: px(0.0),
                            inset: false,
                        }])
                        .border_color(gpui::rgba(0x00ff_8800_u32 | border_alpha as u32))
                    },
                )
                .into_any_element()
        } else {
            logo_base.into_any_element()
        };

        div()
            .id("title-bar")
            .relative()
            .h(px(44.0))
            .pl(px(14.0))
            .pr(px(8.0))
            .rounded_t(px(theme::WINDOW_INNER_RADIUS))
            .flex_shrink_0()
            .bg(theme::bg_titlebar())
            .border_b_1()
            .border_color(theme::border_subtle())
            .flex()
            .items_center()
            .gap(px(8.0))
            // Razor-thin luminous emerald shimmer line along the bottom of the title bar.
            .child(
                div()
                    .absolute()
                    .bottom(px(0.0))
                    .left(px(16.0))
                    .right(px(16.0))
                    .h(px(1.0))
                    .flex()
                    .child(div().flex_1().h_full().bg(linear_gradient(
                        90.0,
                        linear_color_stop(gpui::rgba(0x00ff_8800), 0.0),
                        linear_color_stop(gpui::rgba(0x00ff_8866), 1.0),
                    )))
                    .child(div().flex_1().h_full().bg(linear_gradient(
                        90.0,
                        linear_color_stop(gpui::rgba(0x00ff_8866), 0.0),
                        linear_color_stop(gpui::rgba(0x00ff_8800), 1.0),
                    ))),
            )
            // Dedicated drag region covering brand + flexible empty space;
            // sibling controls stay outside so clicks and hovers never hit HTCAPTION.
            .child(
                div()
                    .id("title-bar-drag")
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .window_control_area(WindowControlArea::Drag)
                    .child(logo_el)
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme::text_primary())
                            .truncate()
                            .child("RYZ ClipSync"),
                    ),
            )
            // Right-side action and window controls (clean ghost buttons, no gray circles)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(2.0))
                    .flex_shrink_0()
                    .child(
                        div()
                            .id("btn-settings")
                            .size(px(28.0))
                            .rounded(px(6.0))
                            .when(settings_open, |el| {
                                el.bg(theme::accent_soft())
                                    .shadow(vec![theme::glow_subtle()])
                            })
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| {
                                if settings_open {
                                    s.bg(theme::accent_strong())
                                } else {
                                    s.bg(theme::control_bg())
                                }
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.menu = None;
                                    this.set_settings_open(!this.settings_open, cx);
                                }),
                            )
                            .child(
                                gpui::svg()
                                    .path("icons/gear.svg")
                                    .size(px(14.0))
                                    .flex_shrink_0()
                                    .text_color(if settings_open {
                                        theme::accent()
                                    } else {
                                        theme::text_secondary()
                                    })
                                    .with_spring(
                                        "settings-gear-spin",
                                        SpringAnimation::new(SpringConfig::new(260.0, 22.0, 1.0))
                                            .to(if settings_open {
                                                std::f32::consts::FRAC_PI_2
                                            } else {
                                                0.0_f32
                                            })
                                            .with_epsilon(0.002),
                                        |el, angle| {
                                            el.with_transformation(Transformation::rotate(
                                                gpui::radians(angle),
                                            ))
                                        },
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("btn-pin-window")
                            .size(px(28.0))
                            .rounded(px(6.0))
                            .when(always_on_top, |el| {
                                el.bg(theme::accent_soft())
                                    .shadow(vec![theme::glow_subtle()])
                            })
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| {
                                if always_on_top {
                                    s.bg(theme::accent_strong())
                                } else {
                                    s.bg(theme::control_bg())
                                }
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.always_on_top = !this.always_on_top;
                                    let raw = HasWindowHandle::window_handle(window)
                                        .ok()
                                        .map(|h| h.as_raw());
                                    platform::set_window_always_on_top(raw, this.always_on_top);
                                    cx.notify();
                                }),
                            )
                            .child(svg_icon(
                                "icons/pin.svg",
                                13.5,
                                if always_on_top {
                                    theme::accent()
                                } else {
                                    theme::text_secondary()
                                },
                            )),
                    )
                    .child(
                        div()
                            .mx(px(4.0))
                            .w(px(1.0))
                            .h(px(14.0))
                            .bg(theme::border_subtle()),
                    )
                    .child(
                        div()
                            .id("btn-minimize")
                            .size(px(28.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::control_bg()))
                            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                                cx.stop_propagation();
                                window.minimize_window();
                            })
                            .child(svg_icon("icons/minus.svg", 12.0, theme::text_secondary())),
                    )
                    .child(
                        div()
                            .id("btn-close")
                            .size(px(28.0))
                            .rounded(px(6.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|s| s.bg(theme::bg_close_hover()))
                            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                                cx.stop_propagation();
                                platform::show_tray_notification();
                                #[cfg(windows)]
                                {
                                    let raw = HasWindowHandle::window_handle(window)
                                        .ok()
                                        .map(|h| h.as_raw());
                                    platform::set_window_visible(raw, false);
                                }
                                #[cfg(not(windows))]
                                {
                                    window.remove_window();
                                }
                            })
                            .child(svg_icon("icons/close.svg", 12.0, theme::text_secondary())),
                    ),
            )
    }

    fn render_clip_card(
        &mut self,
        history_index: usize,
        display_index: usize,
        slot: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(item) = self.history.get(history_index).cloned() else {
            return div().into_any_element();
        };

        let is_image = item.is_image();
        let pinned = item.pinned;
        let redacted = item.redacted;
        let timestamp = format_timestamp(item.timestamp);
        let can_open = !is_image
            && item
                .text
                .as_deref()
                .map(platform::is_http_url)
                .unwrap_or(false);

        let bg = if redacted {
            theme::bg_card_redacted()
        } else if pinned {
            theme::bg_card_pinned()
        } else {
            theme::bg_card()
        };
        let border = if redacted {
            theme::border_danger()
        } else if pinned {
            theme::border_pinned()
        } else {
            theme::border_subtle()
        };

        let thumb = if is_image {
            self.cached_image(&item)
        } else {
            None
        };

        let card = div()
            .id(format!("clip-card-{history_index}"))
            .w_full()
            .p(px(11.0))
            .rounded(px(10.0))
            .bg(bg)
            .border_1()
            .border_color(border)
            .when(pinned, |el| el.shadow(vec![theme::glow_subtle()]))
            .flex()
            .flex_col()
            .gap(px(7.0))
            .hover(|s| {
                s.bg(theme::bg_card_hover())
                    .border_color(if redacted {
                        theme::border_danger()
                    } else if pinned {
                        theme::border_active()
                    } else {
                        theme::border_hover()
                    })
                    .shadow(vec![if redacted {
                        theme::glow_danger()
                    } else if pinned {
                        theme::glow_accent()
                    } else {
                        theme::glow_subtle()
                    }])
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                    this.menu = None;
                    if event.click_count >= 2 {
                        this.copy_item(history_index, cx);
                    }
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.menu_gen += 1;
                    this.menu = Some(MenuState {
                        x: f32::from(event.position.x),
                        y: f32::from(event.position.y),
                        history_index,
                        pinned,
                        can_open,
                    });
                    cx.notify();
                }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme::text_muted())
                                    .child(format!("#{}", display_index + 1)),
                            )
                            .when(is_image, |this| {
                                this.child(
                                    div()
                                        .px(px(5.0))
                                        .py(px(1.5))
                                        .rounded(px(4.0))
                                        .bg(theme::control_bg())
                                        .border_1()
                                        .border_color(theme::border_subtle())
                                        .flex()
                                        .items_center()
                                        .gap(px(4.0))
                                        .text_size(px(9.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme::text_secondary())
                                        .child(svg_icon("icons/image.svg", 10.0, theme::accent()))
                                        .child("Image")
                                        .when_some(item.width.zip(item.height), |el, (w, h)| {
                                            el.child(
                                                div()
                                                    .text_color(theme::text_muted())
                                                    .child(format!("{w}×{h}")),
                                            )
                                        }),
                                )
                            }),
                    )
                    .when(pinned, |this| {
                        this.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .text_size(px(10.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::accent())
                                .child(svg_icon("icons/pin-tab.svg", 11.0, theme::accent()))
                                .child("Pinned"),
                        )
                    }),
            )
            .child(if is_image {
                if let Some(render_img) = thumb {
                    div()
                        .w_full()
                        .max_h(px(160.0))
                        .rounded(px(7.0))
                        .bg(theme::bg_primary())
                        .border_1()
                        .border_color(theme::border_subtle())
                        .overflow_hidden()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            img(ImageSource::Render(render_img))
                                .w_full()
                                .max_h(px(160.0))
                                .object_fit(ObjectFit::Contain),
                        )
                        .into_any_element()
                } else {
                    div()
                        .w_full()
                        .h(px(72.0))
                        .rounded(px(7.0))
                        .bg(theme::bg_primary())
                        .border_1()
                        .border_color(theme::border_subtle())
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap(px(6.0))
                        .text_size(px(11.5))
                        .text_color(theme::text_muted())
                        .child(svg_icon("icons/image.svg", 14.0, theme::text_muted()))
                        .child("Preview unavailable")
                        .into_any_element()
                }
            } else {
                let text = item.text.clone().unwrap_or_default();
                let preview = if text.chars().count() > 260 {
                    let truncated: String = text.chars().take(260).collect();
                    format!("{truncated}…")
                } else {
                    text
                };
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .line_height(px(18.0))
                            .text_color(if redacted {
                                theme::danger()
                            } else {
                                theme::text_primary()
                            })
                            .child(preview),
                    )
                    .when(redacted, |this| {
                        let note = item.badge.clone().unwrap_or_else(|| {
                            format!(
                                "{} — not saved",
                                item.reason.as_deref().unwrap_or("Secret")
                            )
                        });
                        this.child(
                            div()
                                .px(px(6.0))
                                .py(px(2.0))
                                .rounded(px(4.0))
                                .bg(theme::danger_soft())
                                .text_size(px(10.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme::danger())
                                .child(note),
                        )
                    })
                    .into_any_element()
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .text_size(px(10.5))
                                    .text_color(theme::text_muted())
                                    .child(svg_icon("icons/clock.svg", 10.5, theme::text_muted()))
                                    .child(timestamp),
                            )
                            .when_some(item.count.filter(|c| *c > 1), |this, count| {
                                this.child(
                                    div()
                                        .px(px(5.0))
                                        .py(px(1.0))
                                        .rounded(px(4.0))
                                        .bg(theme::control_bg())
                                        .text_size(px(10.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme::text_secondary())
                                        .child(format!("×{count}")),
                                )
                            }),
                    )
                    .child(
                        div()
                            .id(format!("tap-copy-{history_index}"))
                            .px(px(8.0))
                            .py(px(2.5))
                            .rounded(px(5.0))
                            .bg(theme::control_bg())
                            .border_1()
                            .border_color(theme::border_subtle())
                            .text_size(px(10.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::text_secondary())
                            .cursor_pointer()
                            .hover(|s| {
                                s.bg(theme::accent_soft())
                                    .border_color(theme::border_pinned())
                                    .text_color(theme::accent())
                                    .shadow(vec![theme::glow_subtle()])
                            })
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.copy_item(history_index, cx);
                                }),
                            )
                            .child("Copy"),
                    ),
            );

        if slot < 12 {
            card.with_animation(
                ("clip-card-in", self.list_anim_gen * 64 + slot as u64),
                Animation::new(Duration::from_millis(200 + (slot as u64) * 22))
                    .with_easing(ease_out_quint()),
                |el, t| el.opacity(t).mt(px((1.0 - t) * 10.0)),
            )
            .into_any_element()
        } else {
            card.into_any_element()
        }
    }

    fn render_context_menu(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(menu) = self.menu.clone() else {
            return div().into_any_element();
        };
        let bounds = window.bounds().size;
        let win_w = f32::from(bounds.width);
        let win_h = f32::from(bounds.height);
        let menu_w = 196.0_f32;
        let menu_h = if menu.can_open { 205.0_f32 } else { 172.0_f32 };
        let left = menu.x.min((win_w - menu_w - 8.0).max(8.0)).max(8.0);
        let top = menu.y.min((win_h - menu_h - 8.0).max(8.0)).max(8.0);

        let item_row = |id: &'static str,
                        icon: &'static str,
                        label: &'static str,
                        danger: bool,
                        action: &'static str,
                        cx: &mut Context<Self>| {
            let color = if danger {
                theme::danger()
            } else {
                theme::text_primary()
            };
            div()
                .id(id)
                .px(px(10.0))
                .py(px(8.0))
                .rounded(px(7.0))
                .flex()
                .items_center()
                .gap(px(9.0))
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .cursor_pointer()
                .hover(move |s| {
                    if danger {
                        s.bg(theme::bg_hover_danger()).text_color(theme::danger())
                    } else {
                        s.bg(theme::bg_hover_green()).text_color(theme::accent())
                    }
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.handle_menu_action(action, window, cx);
                    }),
                )
                .child(svg_icon(icon, 13.0, color))
                .child(label)
        };

        div()
            .id("context-menu-backdrop")
            .absolute()
            .inset_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.menu = None;
                    cx.notify();
                }),
            )
            .child(
                div()
                    .id("context-menu")
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .w(px(menu_w))
                    .p(px(5.0))
                    .rounded(px(10.0))
                    .bg(theme::bg_elevated())
                    .border_1()
                    .border_color(theme::border_hover())
                    .shadow(vec![theme::shadow_elevated(), theme::glow_subtle()])
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(item_row("ctx-copy", "icons/copy.svg", "Copy", false, "copy", cx))
                    .child(item_row(
                        "ctx-paste",
                        "icons/paste.svg",
                        "Paste into previous app",
                        false,
                        "paste",
                        cx,
                    ))
                    .child(item_row(
                        "ctx-pin",
                        "icons/pin-tab.svg",
                        if menu.pinned { "Unpin" } else { "Pin" },
                        false,
                        "pin",
                        cx,
                    ))
                    .when(menu.can_open, |this| {
                        this.child(item_row(
                            "ctx-open",
                            "icons/external.svg",
                            "Open link",
                            false,
                            "open",
                            cx,
                        ))
                    })
                    .child(div().my(px(3.0)).h(px(1.0)).bg(theme::border_subtle()))
                    .child(item_row("ctx-delete", "icons/trash.svg", "Delete", true, "delete", cx))
                    .with_animation(
                        ("ctx-menu-in", self.menu_gen),
                        Animation::new(Duration::from_millis(160))
                            .with_easing(ease_out_quint()),
                        move |el, t| el.top(px(top - (1.0 - t) * 6.0)).opacity(t),
                    ),
            )
            .into_any_element()
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let filtered = self.filtered_indices();
        let total_filtered = filtered.len();
        let total_pages = (total_filtered.div_ceil(PAGE_SIZE)).max(1);
        if self.page > total_pages {
            self.page = total_pages;
        }
        let start_idx = (self.page - 1) * PAGE_SIZE;
        let end_idx = (start_idx + PAGE_SIZE).min(total_filtered);
        let page_slice: Vec<(usize, usize)> = filtered
            .iter()
            .enumerate()
            .skip(start_idx)
            .take(PAGE_SIZE)
            .map(|(display_idx, &history_idx)| (history_idx, display_idx))
            .collect();

        let total_all = self.history.len();
        let total_pinned = self.history.iter().filter(|item| item.pinned).count();
        let searching = !self.query.trim().is_empty();

        let info = if total_filtered == 0 {
            "0 items".to_string()
        } else {
            format!(
                "{}–{} of {}",
                start_idx + 1,
                end_idx,
                format_count(total_filtered)
            )
        };

        let at_first = self.page == 1;
        let at_last = self.page >= total_pages;
        let empty = total_filtered == 0;

        let list_content: AnyElement = if page_slice.is_empty() {
            let empty_title = if searching {
                "No matches found"
            } else if self.tab == Tab::Pinned {
                "Nothing pinned yet"
            } else {
                "No items yet"
            };
            let empty_sub = if searching {
                "Try a different search term"
            } else if self.tab == Tab::Pinned {
                "Right-click any clip and choose Pin to keep it here"
            } else {
                "Copy something to get started"
            };

            div()
                .flex_1()
                .py(px(60.0))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .child(
                    div()
                        .size(px(50.0))
                        .rounded(px(16.0))
                        .bg(theme::bg_card())
                        .border_1()
                        .border_color(theme::border_subtle())
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg_icon(
                            if self.tab == Tab::Pinned && !searching {
                                "icons/pin-tab.svg"
                            } else {
                                "icons/clipboard.svg"
                            },
                            22.0,
                            theme::text_muted(),
                        )),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text_secondary())
                        .child(empty_title),
                )
                .child(
                    div()
                        .max_w(px(240.0))
                        .text_size(px(11.5))
                        .text_color(theme::text_muted())
                        .text_center()
                        .child(empty_sub),
                )
                .into_any_element()
        } else {
            let cards: Vec<AnyElement> = page_slice
                .into_iter()
                .enumerate()
                .map(|(slot, (h_idx, d_idx))| self.render_clip_card(h_idx, d_idx, slot, cx))
                .collect();
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .children(cards)
                .into_any_element()
        };

        let toast_pair = self.toast.as_ref().map(|(m, g)| (m.clone(), *g));
        let search_focused = self.search_input.read(cx).focus_handle(cx).is_focused(window);
        let win_active = window.is_window_active();
        let entity_for_settings = cx.entity().clone();
        let entity_for_export = cx.entity().clone();
        let entity_for_import = cx.entity().clone();
        let entity_for_confirm = cx.entity().clone();
        let entity_for_ob = cx.entity().clone();

        let status_dot_base = div().size(px(6.0)).rounded_full().bg(if self.monitoring {
            theme::accent()
        } else {
            theme::warning()
        });
        let status_dot: AnyElement = if self.monitoring && win_active {
            status_dot_base
                .shadow(vec![theme::glow_live()])
                .with_animation(
                    "status-dot-pulse",
                    Animation::new(Duration::from_millis(2000))
                        .repeat()
                        .with_max_fps(30.0)
                        .with_easing(pulsating_between(0.45, 1.0)),
                    |el, opacity| el.opacity(opacity),
                )
                .into_any_element()
        } else {
            status_dot_base.into_any_element()
        };

        div()
            .id("root-container")
            .track_focus(&self.root_focus)
            .font_family(theme::FONT_FAMILY)
            .relative()
            .size_full()
            .rounded(px(theme::WINDOW_RADIUS))
            .bg(theme::bg_primary())
            .border_1()
            .border_color(theme::border_window())
            .flex()
            .flex_col()
            .overflow_hidden()
            .text_color(theme::text_primary())
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.menu.is_some() {
                        this.menu = None;
                        cx.notify();
                    }
                }),
            )
            // Title bar
            .child(self.render_title_bar(window, cx))
            // Search bar
            .child(
                div()
                    .px(px(12.0))
                    .pt(px(10.0))
                    .pb(px(8.0))
                    .flex_shrink_0()
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .child(self.search_input.clone())
                            .child(
                                div()
                                    .absolute()
                                    .left(px(12.0))
                                    .child(svg_icon(
                                        "icons/search.svg",
                                        13.5,
                                        if search_focused {
                                            theme::accent()
                                        } else {
                                            theme::text_muted()
                                        },
                                    )),
                            )
                            .when(searching, |this| {
                                this.child(
                                    div()
                                        .id("search-clear-btn")
                                        .absolute()
                                        .right(px(6.0))
                                        .size(px(22.0))
                                        .rounded(px(5.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .hover(|s| s.bg(theme::control_bg()))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                cx.stop_propagation();
                                                this.query.clear();
                                                this.page = 1;
                                                this.list_anim_gen += 1;
                                                this.search_input
                                                    .update(cx, |input, cx| input.clear(cx));
                                                this.sync_page_input(cx);
                                                this.scroll_handle
                                                    .set_offset(gpui::point(px(0.0), px(0.0)));
                                                cx.notify();
                                            }),
                                        )
                                        .child(svg_icon(
                                            "icons/close.svg",
                                            11.0,
                                            theme::text_muted(),
                                        )),
                                )
                            }),
                    ),
            )
            // Unified inner top bar: segmented All / Pinned switcher + status & Clear
            .child(
                div()
                    .px(px(12.0))
                    .pb(px(9.0))
                    .border_b_1()
                    .border_color(theme::border_subtle())
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .p(px(2.0))
                            .rounded(px(8.0))
                            .bg(theme::bg_titlebar())
                            .border_1()
                            .border_color(theme::border_subtle())
                            .flex()
                            .items_center()
                            .gap(px(2.0))
                            .flex_shrink_0()
                            .child(
                                div()
                                    .id("tab-all")
                                    .h(px(26.0))
                                    .px(px(10.0))
                                    .rounded(px(6.0))
                                    .when(self.tab == Tab::All, |el| {
                                        el.bg(theme::bg_segment_active())
                                            .border_1()
                                            .border_color(theme::border_pinned())
                                            .shadow(vec![theme::glow_subtle()])
                                    })
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .text_size(px(12.0))
                                    .font_weight(if self.tab == Tab::All {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(if self.tab == Tab::All {
                                        theme::accent()
                                    } else {
                                        theme::text_secondary()
                                    })
                                    .cursor_pointer()
                                    .hover(|s| {
                                        if self.tab == Tab::All {
                                            s
                                        } else {
                                            s.text_color(theme::text_primary())
                                        }
                                    })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.tab = Tab::All;
                                            this.page = 1;
                                            this.list_anim_gen += 1;
                                            this.sync_page_input(cx);
                                            this.scroll_handle
                                                .set_offset(gpui::point(px(0.0), px(0.0)));
                                            cx.notify();
                                        }),
                                    )
                                    .child("All")
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(if self.tab == Tab::All {
                                                theme::accent_dim()
                                            } else {
                                                theme::text_muted()
                                            })
                                            .child(format_count(total_all)),
                                    ),
                            )
                            .child(
                                div()
                                    .id("tab-pinned")
                                    .h(px(26.0))
                                    .px(px(10.0))
                                    .rounded(px(6.0))
                                    .when(self.tab == Tab::Pinned, |el| {
                                        el.bg(theme::bg_segment_active())
                                            .border_1()
                                            .border_color(theme::border_pinned())
                                            .shadow(vec![theme::glow_subtle()])
                                    })
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .text_size(px(12.0))
                                    .font_weight(if self.tab == Tab::Pinned {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(if self.tab == Tab::Pinned {
                                        theme::accent()
                                    } else {
                                        theme::text_secondary()
                                    })
                                    .cursor_pointer()
                                    .hover(|s| {
                                        if self.tab == Tab::Pinned {
                                            s
                                        } else {
                                            s.text_color(theme::text_primary())
                                        }
                                    })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            this.tab = Tab::Pinned;
                                            this.page = 1;
                                            this.list_anim_gen += 1;
                                            this.sync_page_input(cx);
                                            this.scroll_handle
                                                .set_offset(gpui::point(px(0.0), px(0.0)));
                                            cx.notify();
                                        }),
                                    )
                                    .child(svg_icon(
                                        "icons/pin-tab.svg",
                                        11.0,
                                        if self.tab == Tab::Pinned {
                                            theme::accent()
                                        } else {
                                            theme::text_muted()
                                        },
                                    ))
                                    .child("Pinned")
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(if self.tab == Tab::Pinned {
                                                theme::accent_dim()
                                            } else {
                                                theme::text_muted()
                                            })
                                            .child(format_count(total_pinned)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .flex_shrink_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(5.0))
                                    .text_size(px(11.0))
                                    .text_color(theme::text_muted())
                                    .child(status_dot)
                                    .child(if searching {
                                        format_count(total_filtered)
                                    } else if self.monitoring {
                                        "Live".to_string()
                                    } else {
                                        "Paused".to_string()
                                    }),
                            )
                            .child(
                                div()
                                    .id("btn-clear-all")
                                    .h(px(26.0))
                                    .px(px(8.0))
                                    .rounded(px(6.0))
                                    .flex()
                                    .items_center()
                                    .gap(px(4.5))
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme::text_muted())
                                    .when(self.history.is_empty(), |el| el.opacity(0.4))
                                    .when(!self.history.is_empty(), |el| {
                                        el.cursor_pointer()
                                            .hover(|s| {
                                                s.bg(theme::bg_hover_danger())
                                                    .text_color(theme::danger())
                                            })
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    if !this.history.is_empty() {
                                                        this.modal_gen += 1;
                                                        this.confirm_open = true;
                                                        cx.notify();
                                                    }
                                                }),
                                            )
                                    })
                                    .child(svg_icon(
                                        "icons/trash.svg",
                                        11.5,
                                        if self.history.is_empty() {
                                            theme::text_muted()
                                        } else {
                                            theme::danger()
                                        },
                                    ))
                                    .child("Clear"),
                            ),
                    ),
            )
            // Scrollable clip list
            .child(
                div()
                    .id("clip-scroll")
                    .track_scroll(&self.scroll_handle)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(12.0))
                    .pt(px(10.0))
                    .pb(px(10.0))
                    .child(list_content),
            )
            // Pagination bar
            .child(
                div()
                    .px(px(14.0))
                    .py(px(8.0))
                    .flex_shrink_0()
                    .border_t_1()
                    .border_color(theme::border_subtle())
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme::text_muted())
                            .child(info),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .child(page_nav_btn(
                                "page-first",
                                "icons/first-page.svg",
                                empty || at_first,
                                cx.listener(|this, _, _, cx| this.go_to_page(1, cx)),
                            ))
                            .child(page_nav_btn(
                                "page-prev",
                                "icons/prev-page.svg",
                                empty || at_first,
                                cx.listener(|this, _, _, cx| {
                                    this.go_to_page(this.page.saturating_sub(1), cx)
                                }),
                            ))
                            .child(div().w(px(42.0)).child(self.page_input.clone()))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme::text_muted())
                                    .child(format!("/ {}", format_count(total_pages))),
                            )
                            .child(page_nav_btn(
                                "page-next",
                                "icons/next-page.svg",
                                empty || at_last,
                                cx.listener(move |this, _, _, cx| {
                                    this.go_to_page(this.page + 1, cx)
                                }),
                            ))
                            .child(page_nav_btn(
                                "page-last",
                                "icons/last-page.svg",
                                empty || at_last,
                                cx.listener(move |this, _, _, cx| {
                                    this.go_to_page(total_pages, cx)
                                }),
                            )),
                    ),
            )
            // Credit footer
            .child(
                div()
                    .py(px(5.0))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(4.0))
                    .text_size(px(10.0))
                    .text_color(theme::text_muted())
                    .child("Developed By")
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::accent())
                            .child("R ! Y 4 Z"),
                    ),
            )
            // Settings drawer
            .when(self.settings_mounted, |this| {
                let e_close = entity_for_settings.clone();
                let e_toggle = entity_for_settings.clone();
                let e_startup = entity_for_settings.clone();
                let e_ret = entity_for_settings.clone();
                let e_exp = entity_for_settings.clone();
                let e_imp = entity_for_settings.clone();

                this.child(render_settings_panel(
                    self.settings_open,
                    &self.settings,
                    self.auto_startup,
                    move |_, cx| {
                        e_close.update(cx, |this, cx| {
                            this.set_settings_open(false, cx);
                        });
                    },
                    move |key, value, _, cx| {
                        e_toggle.update(cx, |this, cx| {
                            this.settings = this.backend.set_bool_setting(key, value);
                            if key == "monitorClipboard" {
                                this.monitoring = this.settings.monitor_clipboard;
                            }
                            cx.notify();
                        });
                    },
                    move |enabled, _, cx| {
                        e_startup.update(cx, |this, cx| {
                            if this.backend.set_auto_startup(enabled) {
                                this.auto_startup = enabled;
                            } else {
                                this.show_toast("Could not update auto startup", cx);
                            }
                            cx.notify();
                        });
                    },
                    move |days, _, cx| {
                        e_ret.update(cx, |this, cx| {
                            let (s, h) = this.backend.set_retention_days(days);
                            this.settings = s;
                            this.history = h;
                            this.page = 1;
                            this.list_anim_gen += 1;
                            this.sync_page_input(cx);
                            let msg = if days == 0 {
                                "Clips are kept forever".to_string()
                            } else {
                                format!("Auto-deleting clips older than {days}d")
                            };
                            this.show_toast(msg, cx);
                        });
                    },
                    move |_, cx| {
                        e_exp.update(cx, |this, cx| this.start_export_dialog(cx));
                    },
                    move |_, cx| {
                        e_imp.update(cx, |this, cx| this.start_import_dialog(cx));
                    },
                ))
            })
            // Confirm clear modal
            .when(self.confirm_open, |this| {
                let e_close = entity_for_confirm.clone();
                let e_ok = entity_for_confirm.clone();
                this.child(render_confirm_modal(
                    self.modal_gen,
                    move |_, cx| {
                        e_close.update(cx, |this, cx| {
                            this.confirm_open = false;
                            cx.notify();
                        });
                    },
                    move |_, cx| {
                        e_ok.update(cx, |this, cx| {
                            this.confirm_open = false;
                            this.history = this.backend.delete_all();
                            this.image_cache.clear();
                            this.page = 1;
                            this.sync_page_input(cx);
                            this.show_toast("Cleared", cx);
                        });
                    },
                ))
            })
            // Export modal
            .when(self.export_open, |this| {
                let e_close = entity_for_export.clone();
                let e_enc = entity_for_export.clone();
                let e_img = entity_for_export.clone();
                let e_pwd = entity_for_export.clone();
                let e_sub = entity_for_export.clone();
                this.child(render_export_modal(
                    self.modal_gen,
                    &self.export_state,
                    move |_, cx| {
                        e_close.update(cx, |this, cx| {
                            this.export_open = false;
                            cx.notify();
                        });
                    },
                    move |_, cx| {
                        e_enc.update(cx, |this, cx| {
                            this.export_state.encrypt = !this.export_state.encrypt;
                            this.export_state.error.clear();
                            cx.notify();
                        });
                    },
                    move |_, cx| {
                        e_img.update(cx, |this, cx| {
                            this.export_state.include_images = !this.export_state.include_images;
                            cx.notify();
                        });
                    },
                    move |_, cx| {
                        e_pwd.update(cx, |this, cx| {
                            this.export_state.toggle_show_password(cx);
                            cx.notify();
                        });
                    },
                    move |_, cx| {
                        e_sub.update(cx, |this, cx| this.submit_export(cx));
                    },
                ))
            })
            // Import modal
            .when(self.import_open, |this| {
                let e_close = entity_for_import.clone();
                let e_pwd = entity_for_import.clone();
                let e_mode = entity_for_import.clone();
                let e_sub = entity_for_import.clone();
                this.child(render_import_modal(
                    self.modal_gen,
                    &self.import_state,
                    move |_, cx| {
                        e_close.update(cx, |this, cx| {
                            this.import_open = false;
                            this.import_state.file = None;
                            cx.notify();
                        });
                    },
                    move |_, cx| {
                        e_pwd.update(cx, |this, cx| {
                            this.import_state.toggle_show_password(cx);
                            cx.notify();
                        });
                    },
                    move |replace, _, cx| {
                        e_mode.update(cx, |this, cx| {
                            this.import_state.replace_mode = replace;
                            cx.notify();
                        });
                    },
                    move |_, cx| {
                        e_sub.update(cx, |this, cx| this.submit_import(cx));
                    },
                ))
            })
            // Onboarding overlay
            .when(self.onboarding_open, |this| {
                let e_demo = entity_for_ob.clone();
                let e_start = entity_for_ob.clone();
                let e_priv = entity_for_ob.clone();
                let e_back = entity_for_ob.clone();
                let e_next = entity_for_ob.clone();
                let e_skip = entity_for_ob.clone();
                this.child(render_onboarding(
                    &self.onboarding_state,
                    move |_, cx| {
                        e_demo.update(cx, |this, cx| {
                            let ok = this.backend.copy_and_record(OB_DEMO_TEXT);
                            this.history = this.backend.history();
                            this.onboarding_state.copied = true;
                            this.onboarding_state.copy_label = if ok {
                                "Copied — it's in your history"
                            } else {
                                "Copy failed"
                            };
                            cx.notify();
                        });
                    },
                    move |_, cx| {
                        e_start.update(cx, |this, cx| {
                            this.onboarding_state.startup = !this.onboarding_state.startup;
                            cx.notify();
                        });
                    },
                    move |_, cx| {
                        e_priv.update(cx, |this, cx| {
                            this.onboarding_state.skip_secrets = !this.onboarding_state.skip_secrets;
                            cx.notify();
                        });
                    },
                    move |_, cx| {
                        e_back.update(cx, |this, cx| {
                            this.onboarding_state.step =
                                this.onboarding_state.step.saturating_sub(1);
                            cx.notify();
                        });
                    },
                    move |_, cx| {
                        e_next.update(cx, |this, cx| {
                            if this.onboarding_state.step + 1 >= OB_STEPS {
                                this.finish_onboarding(cx);
                            } else {
                                this.onboarding_state.step += 1;
                                cx.notify();
                            }
                        });
                    },
                    move |_, cx| {
                        e_skip.update(cx, |this, cx| this.finish_onboarding(cx));
                    },
                ))
            })
            // Context menu
            .when(self.menu.is_some(), |this| {
                this.child(self.render_context_menu(window, cx))
            })
            // Toast notification
            .when_some(toast_pair, |this, (msg, gen)| {
                let (toast_dur, toast_ease) =
                    sampled_easing(SpringConfig::new(320.0, 22.0, 1.0), 0.005);
                this.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .child(
                            div()
                                .px(px(14.0))
                                .py(px(8.0))
                                .rounded_full()
                                .bg(theme::bg_elevated())
                                .border_1()
                                .border_color(theme::border_pinned())
                                .shadow(vec![theme::shadow_elevated(), theme::glow_accent()])
                                .flex()
                                .items_center()
                                .gap(px(7.0))
                                .text_size(px(12.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme::accent())
                                .child(svg_icon("icons/check.svg", 13.0, theme::accent()))
                                .child(msg),
                        )
                        .with_animation(
                            ("toast-pop", gen),
                            Animation::new(toast_dur).with_easing(toast_ease),
                            |el, t| el.bottom(px(34.0 + t * 24.0)).opacity(t.clamp(0.0, 1.0)),
                        ),
                )
            })
    }
}

fn page_nav_btn(
    id: &'static str,
    icon: &'static str,
    disabled: bool,
    on_click: impl Fn(&gpui::MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let color = if disabled {
        theme::text_muted()
    } else {
        theme::text_secondary()
    };
    div()
        .id(id)
        .size(px(26.0))
        .rounded(px(6.0))
        .bg(theme::bg_card())
        .border_1()
        .border_color(theme::border_subtle())
        .flex()
        .items_center()
        .justify_center()
        .when(!disabled, |this| {
            this.cursor_pointer()
                .hover(|s| {
                    s.bg(theme::bg_hover_green())
                        .border_color(theme::border_hover())
                        .shadow(vec![theme::glow_subtle()])
                })
                .on_mouse_down(MouseButton::Left, on_click)
        })
        .when(disabled, |this| this.opacity(0.4))
        .child(svg_icon(icon, 13.0, color))
}

#[allow(dead_code)]
fn _keep_event_import(_e: Option<AppEvent>) {}
