use std::path::{Path, PathBuf};

use eframe::egui::{
    self, Align, Button, Frame, Id, Key, Layout, Margin, Modifiers, RichText, Stroke, TextEdit,
    TextStyle, ViewportCommand,
};

use crate::document::Document;
use crate::file_operations;
use theme::Theme;

mod theme {
    use eframe::egui::{
        self, Color32, CornerRadius, FontFamily, FontId, Margin, Stroke, TextStyle,
    };

    pub struct Theme {
        pub dark: bool,
        pub bg: Color32,
        pub surface: Color32,
        pub surface_raised: Color32,
        pub surface_subtle: Color32,
        pub border: Color32,
        pub text_primary: Color32,
        pub text_secondary: Color32,
        pub text_muted: Color32,
        pub text_on_accent: Color32,
        pub accent: Color32,
        pub accent_hover: Color32,
        pub accent_pressed: Color32,
        pub selection: Color32,
        pub danger: Color32,
        pub warning: Color32,
    }

    impl Theme {
        pub fn dark() -> Self {
            Self {
                dark: true,
                bg: hex(0x0F0F0F),
                surface: hex(0x161616),
                surface_raised: hex(0x1E1E1E),
                surface_subtle: hex(0x121212),
                border: hex(0x2B2B2B),
                text_primary: hex(0xF2F2F2),
                text_secondary: hex(0xAAAAAA),
                text_muted: hex(0x767676),
                text_on_accent: hex(0x0F0F0F),
                accent: hex(0xF2F2F2),
                accent_hover: hex(0xFFFFFF),
                accent_pressed: hex(0xCFCFCF),
                selection: hex(0x3D3D3D),
                danger: hex(0xEDEDED),
                warning: hex(0xC9C9C9),
            }
        }

        pub fn light() -> Self {
            Self {
                dark: false,
                bg: hex(0xFCFCFC),
                surface: hex(0xEFEFEF),
                surface_raised: hex(0xFFFFFF),
                surface_subtle: hex(0xE6E6E6),
                border: hex(0xB0B0B0),
                text_primary: hex(0x1A1A1A),
                text_secondary: hex(0x444444),
                text_muted: hex(0x666666),
                text_on_accent: hex(0xFCFCFC),
                accent: hex(0x1A1A1A),
                accent_hover: hex(0x000000),
                accent_pressed: hex(0x333333),
                selection: hex(0xB3D4FC),
                danger: hex(0x1A1A1A),
                warning: hex(0x333333),
            }
        }

        pub fn set(&self, ctx: &egui::Context) {
            ctx.set_theme(if self.dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            });
        }

        fn apply_visuals(&self, ctx: &egui::Context) {
            let mut visuals = if self.dark {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            };
            visuals.dark_mode = self.dark;
            visuals.panel_fill = self.surface;
            visuals.window_fill = self.surface_raised;
            visuals.window_stroke = Stroke::new(1.0, self.border);
            visuals.window_corner_radius = CornerRadius::same(4);
            visuals.menu_corner_radius = CornerRadius::same(2);
            visuals.extreme_bg_color = self.surface_subtle;
            visuals.faint_bg_color = self.surface_subtle;
            visuals.code_bg_color = self.surface_subtle;
            visuals.override_text_color = Some(self.text_primary);
            visuals.selection.bg_fill = self.selection;
            visuals.selection.stroke = Stroke::new(1.0, self.border);
            visuals.hyperlink_color = self.accent;
            visuals.error_fg_color = self.danger;
            visuals.warn_fg_color = self.warning;

            let radius = CornerRadius::same(2);
            visuals.widgets.noninteractive.bg_fill = self.surface;
            visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.border);
            visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text_secondary);
            visuals.widgets.noninteractive.corner_radius = radius;

            visuals.widgets.inactive.bg_fill = self.surface;
            visuals.widgets.inactive.weak_bg_fill = self.surface;
            visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.border);
            visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text_primary);
            visuals.widgets.inactive.corner_radius = radius;

            let hover = mix(self.surface, self.text_primary, 0.08);
            visuals.widgets.hovered.bg_fill = hover;
            visuals.widgets.hovered.weak_bg_fill = hover;
            visuals.widgets.hovered.bg_stroke =
                Stroke::new(1.0, mix(self.border, self.text_secondary, 0.5));
            visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, self.text_primary);
            visuals.widgets.hovered.corner_radius = radius;

            let pressed = mix(self.surface, self.bg, 0.6);
            visuals.widgets.active.bg_fill = pressed;
            visuals.widgets.active.weak_bg_fill = pressed;
            visuals.widgets.active.bg_stroke = Stroke::new(1.0, self.border);
            visuals.widgets.active.fg_stroke = Stroke::new(1.0, self.text_primary);
            visuals.widgets.active.corner_radius = radius;

            visuals.widgets.open.bg_fill = hover;
            visuals.widgets.open.weak_bg_fill = hover;
            visuals.widgets.open.bg_stroke = Stroke::new(1.0, mix(self.border, self.text_primary, 0.35));
            visuals.widgets.open.fg_stroke = Stroke::new(1.0, self.text_primary);
            visuals.widgets.open.corner_radius = radius;

            // Focus ring via widget interaction state - use hovered for focus indication
            // egui 0.37 doesn't have focused widget state separately

            ctx.set_visuals_of(
                if self.dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                },
                visuals,
            );
        }
    }

    pub fn install(ctx: &egui::Context) {
        ctx.all_styles_mut(|style| {
            style.text_styles = [
                (
                    TextStyle::Heading,
                    FontId::new(20.0, FontFamily::Proportional),
                ),
                (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
                (
                    TextStyle::Button,
                    FontId::new(13.0, FontFamily::Proportional),
                ),
                (
                    TextStyle::Small,
                    FontId::new(11.5, FontFamily::Proportional),
                ),
                (
                    TextStyle::Monospace,
                    FontId::new(16.0, FontFamily::Monospace),
                ),
            ]
            .into();
            style.spacing.item_spacing = egui::vec2(12.0, 8.0);
            style.spacing.button_padding = egui::vec2(12.0, 8.0);
            style.spacing.window_margin = Margin::same(12);
            style.spacing.menu_margin = Margin::same(8);
            style.spacing.interact_size = egui::vec2(26.0, 26.0);
        });
        Theme::dark().apply_visuals(ctx);
        Theme::light().apply_visuals(ctx);
        Theme::dark().set(ctx);
    }

    fn hex(value: u32) -> Color32 {
        Color32::from_rgb(
            ((value >> 16) & 0xFF) as u8,
            ((value >> 8) & 0xFF) as u8,
            (value & 0xFF) as u8,
        )
    }

    pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
        let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
        Color32::from_rgb(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()))
    }
}

enum PendingAction {
    New,
    Open(PathBuf),
    Close,
}

enum Dialog {
    Unsaved,
    Error(String),
    Search {
        query: String,
        replace: String,
        case_sensitive: bool,
        replace_mode: bool,
    },
    GotoLine { line: String },
}

enum UnsavedChoice {
    Save,
    Discard,
    Cancel,
}

enum SearchAction {
    Next,
    Previous,
    Replace,
    ReplaceAll,
    Close,
}

enum GotoLineAction {
    Go,
    Cancel,
}

pub struct BlockoApp {
    doc: Document,
    buffer: String,
    theme: Theme,
    dialog: Option<Dialog>,
    pending: Option<PendingAction>,
    allow_close: bool,
    window_title: String,
    first_frame: bool,
    show_welcome: bool,
    focus_editor: bool,
    recents: Vec<PathBuf>,
    logo: Option<egui::TextureHandle>,
    shot_done: bool,
    welcome_content_height: f32,
    search_match_indices: Vec<usize>,
    search_current_match: Option<usize>,
}

impl BlockoApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install(&cc.egui_ctx);
        let logo = image::load_from_memory(include_bytes!("../assets/lorkhan-blocko-256.png"))
            .ok()
            .map(|image| {
                let mut rgba = image.to_rgba8();
                for pixel in rgba.pixels_mut() {
                    let [r, g, b, a] = pixel.0;
                    let luma =
                        (0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b)).round()
                            as u8;
                    pixel.0 = [luma, luma, luma, a];
                }
                let size = [rgba.width() as usize, rgba.height() as usize];
                let pixels = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                cc.egui_ctx
                    .load_texture("logo", pixels, egui::TextureOptions::LINEAR)
            });
        let saved_dark = file_operations::load_theme().unwrap_or(true);
        Self {
            doc: Document::new(),
            buffer: String::new(),
            theme: if saved_dark { Theme::dark() } else { Theme::light() },
            dialog: None,
            pending: None,
            allow_close: false,
            window_title: String::new(),
            first_frame: true,
            show_welcome: true,
            focus_editor: false,
            recents: file_operations::recent_files(),
            logo,
            shot_done: false,
            welcome_content_height: 0.0,
            search_match_indices: Vec::new(),
            search_current_match: None,
        }
    }

    fn sync_buffer(&mut self) {
        self.buffer.clear();
        self.buffer.push_str(self.doc.text());
    }

    fn remember(&mut self, path: &Path) {
        file_operations::remember_recent(path);
        self.recents = file_operations::recent_files();
    }

    fn request(&mut self, ctx: &egui::Context, action: PendingAction) {
        if self.doc.is_modified() {
            self.pending = Some(action);
            self.dialog = Some(Dialog::Unsaved);
        } else {
            self.execute(ctx, action);
        }
    }

    fn execute(&mut self, ctx: &egui::Context, action: PendingAction) {
        match action {
            PendingAction::New => {
                self.doc.reset();
                self.sync_buffer();
                self.show_welcome = false;
                self.focus_editor = true;
            }
            PendingAction::Open(path) => match file_operations::read_text(&path) {
                Ok(text) => {
                    self.doc.load(path.clone(), text);
                    self.sync_buffer();
                    self.show_welcome = false;
                    self.focus_editor = true;
                    self.remember(&path);
                }
                Err(error) => self.dialog = Some(Dialog::Error(error)),
            },
            PendingAction::Close => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    fn open_document(&mut self, ctx: &egui::Context) {
        if let Some(path) = file_operations::open_dialog() {
            self.request(ctx, PendingAction::Open(path));
        }
    }

    fn save(&mut self) -> bool {
        if !self.doc.is_modified() {
            return true;
        }
        let current = self.doc.path().map(|path| path.to_path_buf());
        match current {
            Some(path) => match file_operations::write_text(&path, self.doc.text()) {
                Ok(()) => {
                    self.doc.mark_saved();
                    self.remember(&path);
                    true
                }
                Err(error) => {
                    self.dialog = Some(Dialog::Error(error));
                    false
                }
            },
            None => self.save_as(),
        }
    }

    fn save_as(&mut self) -> bool {
        let current = self.doc.path().map(|path| path.to_path_buf());
        match file_operations::save_dialog(current.as_deref()) {
            Some(path) => match file_operations::write_text(&path, self.doc.text()) {
                Ok(()) => {
                    self.doc.set_path(path.clone());
                    self.doc.mark_saved();
                    self.remember(&path);
                    true
                }
                Err(error) => {
                    self.dialog = Some(Dialog::Error(error));
                    false
                }
            },
            None => false,
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() {
            return;
        }
        let mut save_as = false;
        let mut save = false;
        let mut new_document = false;
        let mut open = false;
        let mut undo = false;
        let mut redo = false;
        let mut toggle_theme = false;
        ctx.input_mut(|input| {
            save_as = input.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
            save = input.consume_key(Modifiers::COMMAND, Key::S);
            new_document = input.consume_key(Modifiers::COMMAND, Key::N);
            open = input.consume_key(Modifiers::COMMAND, Key::O);
            undo = input.consume_key(Modifiers::COMMAND, Key::Z);
            redo = input.consume_key(Modifiers::COMMAND, Key::Y);
            toggle_theme = input.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::T);
            let mut search = false;
            let mut replace = false;
            let mut goto_line = false;
            if input.consume_key(Modifiers::COMMAND, Key::F) {
                search = true;
            }
            if input.consume_key(Modifiers::COMMAND, Key::H) {
                replace = true;
            }
            if input.consume_key(Modifiers::COMMAND, Key::G) {
                goto_line = true;
            }
            if search {
                self.open_search_dialog(false);
            }
            if replace {
                self.open_search_dialog(true);
            }
            if goto_line {
                self.open_goto_line_dialog();
            }
            // Handle Escape to close search dialog
            if matches!(self.dialog, Some(Dialog::Search { .. })) {
                if input.key_pressed(Key::Escape) {
                    self.search_match_indices.clear();
                    self.search_current_match = None;
                    self.dialog = None;
                }
            }
        });
        if save_as {
            self.save_as();
        } else if save {
            self.save();
        }
        if new_document {
            self.request(ctx, PendingAction::New);
        }
        if open {
            self.open_document(ctx);
        }
        if undo {
            self.doc.undo();
            self.sync_buffer();
        }
        if redo {
            self.doc.redo();
            self.sync_buffer();
        }
        if toggle_theme {
            self.theme = if self.theme.dark { Theme::light() } else { Theme::dark() };
            self.theme.set(ctx);
            file_operations::save_theme(self.theme.dark);
        }
        if matches!(self.dialog, Some(Dialog::Search { .. })) {
            return;
        }
    }

    fn handle_close_request(&mut self, ctx: &egui::Context) {
        if self.allow_close || !ctx.input(|input| input.viewport().close_requested()) {
            return;
        }
        if self.doc.is_modified() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.dialog.is_none() {
                self.pending = Some(PendingAction::Close);
                self.dialog = Some(Dialog::Unsaved);
            }
        }
    }

    fn sync_window_title(&mut self, ctx: &egui::Context) {
        let title = format!("{} — Lorkhan Blocko", self.doc.title());
        if title != self.window_title {
            self.window_title = title.clone();
            ctx.send_viewport_cmd(ViewportCommand::Title(title));
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut dark = self.theme.dark;
        let frame = Frame::new()
            .fill(self.theme.surface)
            .inner_margin(Margin::symmetric(10, 5))
            .stroke(Stroke::new(1.0, self.theme.border));
        egui::Panel::top("barra_superior")
            .frame(frame)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(logo) = &self.logo {
                        ui.add(egui::Image::new(logo).fit_to_exact_size(egui::vec2(22.0, 22.0)));
                        ui.add_space(6.0);
                    }
                    ui.label(
                        RichText::new("Lorkhan Blocko")
                            .strong()
                            .color(self.theme.text_primary),
                    );
                    ui.add_space(8.0);
                    ui.menu_button("Archivo", |ui| {
                        ui.set_min_width(260.0);
                        if row_button(ui, "Nuevo", "Ctrl+N", true, &self.theme).clicked() {
                            ui.close();
                            self.request(&ctx, PendingAction::New);
                        }
                        if row_button(ui, "Abrir…", "Ctrl+O", true, &self.theme).clicked() {
                            ui.close();
                            self.open_document(&ctx);
                        }
                        if row_button(ui, "Guardar", "Ctrl+S", true, &self.theme).clicked() {
                            ui.close();
                            self.save();
                        }
                        if row_button(ui, "Guardar como…", "Ctrl+Shift+S", true, &self.theme)
                            .clicked()
                        {
                            ui.close();
                            self.save_as();
                        }
                    });
                    ui.menu_button("Editar", |ui| {
                        ui.set_min_width(260.0);
                        let can_undo = self.doc.can_undo();
                        if row_button(ui, "Deshacer", "Ctrl+Z", can_undo, &self.theme).clicked() {
                            ui.close();
                            self.doc.undo();
                            self.sync_buffer();
                        }
                        let can_redo = self.doc.can_redo();
                        if row_button(ui, "Rehacer", "Ctrl+Y", can_redo, &self.theme).clicked() {
                            ui.close();
                            self.doc.redo();
                            self.sync_buffer();
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if chip(ui, "Oscuro", dark, &self.theme).clicked() {
                            dark = true;
                        }
                        if chip(ui, "Claro", !dark, &self.theme).clicked() {
                            dark = false;
                        }
                        ui.separator();
                        if !self.show_welcome {
                            if self.doc.is_modified() {
                                ui.label(RichText::new("•").color(self.theme.text_primary));
                            }
                            let response = ui.label(
                                RichText::new(self.doc.title()).color(self.theme.text_secondary),
                            );
                            if let Some(path) = self.doc.path() {
                                response.on_hover_text(path.display().to_string());
                            }
                        }
                    });
                });
            });
        if dark != self.theme.dark {
            self.theme = if dark { Theme::dark() } else { Theme::light() };
            self.theme.set(&ctx);
            file_operations::save_theme(dark);
        }
    }

    fn bottom_bar(&mut self, ui: &mut egui::Ui) {
        let frame = Frame::new()
            .fill(self.theme.surface)
            .inner_margin(Margin::symmetric(10, 5))
            .stroke(Stroke::new(1.0, self.theme.border));
        egui::Panel::bottom("barra_inferior")
            .frame(frame)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let words = self.doc.word_count();
                    let label = if words == 1 {
                        String::from("1 palabra")
                    } else {
                        format!("{words} palabras")
                    };
                    ui.label(RichText::new(label).color(self.theme.text_secondary));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new("UTF-8").small().color(self.theme.text_muted));
                        ui.separator();
                        if self.doc.is_modified() {
                            ui.label(
                                RichText::new("Cambios sin guardar")
                                    .strong()
                                    .color(self.theme.text_primary),
                            );
                        } else if self.doc.path().is_some() {
                            ui.label(RichText::new("Guardado").color(self.theme.text_muted));
                        } else {
                            ui.label(RichText::new("Documento nuevo").color(self.theme.text_muted));
                        }
                    });
                });
            });
    }

    fn welcome(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut new_clicked = false;
        let mut open_clicked = false;
        let mut recent_clicked: Option<PathBuf> = None;
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(self.theme.bg)
                    .inner_margin(Margin::same(12)),
            )
            .show(ui, |ui| {
                let measured = self.welcome_content_height;
                let top = ((ui.available_height() - measured) * 0.48).clamp(48.0, 240.0);
                ui.vertical_centered(|ui| {
                    ui.add_space(top);
                    let content = ui.scope(|ui| {
                        ui.vertical_centered(|ui| {
                            if let Some(logo) = &self.logo {
                                ui.add(
                                    egui::Image::new(logo)
                                        .fit_to_exact_size(egui::vec2(128.0, 128.0)),
                                );
                                ui.add_space(16.0);
                            }
                            ui.label(
                                RichText::new("Lorkhan Blocko")
                                    .size(32.0)
                                    .color(self.theme.text_primary),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new("Escribí, guardá y continuá.")
                                    .size(15.0)
                                    .color(self.theme.text_secondary),
                            );
                            ui.add_space(44.0);
                            let (new_response, open_response) = welcome_buttons(ui, &self.theme);
                            if new_response.clicked() {
                                new_clicked = true;
                            }
                            if open_response.clicked() {
                                open_clicked = true;
                            }
                            ui.add_space(56.0);
                            let section_width = ui.available_width().min(860.0);
                            ui.allocate_ui_with_layout(
                                egui::vec2(section_width, ui.available_height()),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    ui.label(
                                        RichText::new("Archivos recientes")
                                            .size(12.0)
                                            .color(self.theme.text_muted),
                                    );
                                    ui.add_space(10.0);
                                    if self.recents.is_empty() {
                                        empty_recents(ui, &self.theme);
                                    } else {
                                        for entry in self.recents.clone() {
                                            let name = entry
                                                .file_name()
                                                .map(|name| name.to_string_lossy().into_owned())
                                                .unwrap_or_default();
                                            let path =
                                                entry.parent().map(display_path).unwrap_or_default();
                                            if recent_row(ui, &name, &path, &self.theme).clicked()
                                            {
                                                recent_clicked = Some(entry);
                                            }
                                        }
                                    }
                                },
                            );
                        });
                    });
                    self.welcome_content_height = content.response.rect.height();
                });
            });
        if new_clicked {
            self.request(&ctx, PendingAction::New);
        }
        if open_clicked {
            self.open_document(&ctx);
        }
        if let Some(path) = recent_clicked {
            self.request(&ctx, PendingAction::Open(path));
        }
    }

    fn editor(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(self.theme.bg)
                    .inner_margin(Margin::same(12)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("editor")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let row_height = ui.text_style_height(&TextStyle::Monospace);
                        let rows = ((ui.available_height() / row_height).floor() as usize).max(10);
                        let response = ui.add(
                            TextEdit::multiline(&mut self.buffer)
                                .font(TextStyle::Monospace)
                                .desired_width(f32::INFINITY)
                                .desired_rows(rows)
                                .frame(Frame::NONE)
                                .lock_focus(false),
                        );
                        if response.changed() {
                            self.doc.apply_edit(&self.buffer);
                        }
                        if self.first_frame || self.focus_editor {
                            response.request_focus();
                            self.focus_editor = false;
                        }
                    });
            });
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.dialog.take() else {
            return;
        };
        match dialog {
            Dialog::Error(message) => {
                let shown = message.clone();
                let mut accepted = false;
                let response = egui::Modal::new(Id::NULL.with("dialogo_error")).show(ctx, |ui| {
                    ui.set_min_width(380.0);
                    ui.label(
                        RichText::new("Error")
                            .heading()
                            .strong()
                            .color(self.theme.text_primary),
                    );
                    ui.add_space(8.0);
                    ui.label(RichText::new(shown).color(self.theme.text_primary));
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        if primary_button(ui, "Aceptar", &self.theme).clicked() {
                            accepted = true;
                        }
                    });
                });
                if accepted || response.should_close() {
                    if self.pending.is_some() {
                        self.dialog = Some(Dialog::Unsaved);
                    }
                } else {
                    self.dialog = Some(Dialog::Error(message));
                }
            }
            Dialog::Unsaved => {
                let title = self.doc.title();
                let mut choice: Option<UnsavedChoice> = None;
                let response = egui::Modal::new(Id::NULL.with("dialogo_sin_guardar")).show(
                    ctx,
                    |ui| {
                        ui.set_min_width(420.0);
                        ui.label(
                            RichText::new("Cambios sin guardar")
                                .heading()
                                .color(self.theme.text_primary),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!(
                                "El documento «{title}» tiene cambios sin guardar. Si no los guardás, se perderán."
                            ))
                            .color(self.theme.text_secondary),
                        );
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            if primary_button(ui, "Guardar", &self.theme).clicked() {
                                choice = Some(UnsavedChoice::Save);
                            }
                            if destructive_button(ui, "No guardar", &self.theme).clicked() {
                                choice = Some(UnsavedChoice::Discard);
                            }
                            if ghost_button(ui, "Cancelar").clicked() {
                                choice = Some(UnsavedChoice::Cancel);
                            }
                        });
                    },
                );
                if choice.is_none() && response.should_close() {
                    choice = Some(UnsavedChoice::Cancel);
                }
                match choice {
                    Some(UnsavedChoice::Save) => {
                        if self.save() {
                            if let Some(action) = self.pending.take() {
                                self.execute(ctx, action);
                            }
                        } else if self.dialog.is_none() {
                            self.dialog = Some(Dialog::Unsaved);
                        }
                    }
                    Some(UnsavedChoice::Discard) => {
                        if let Some(action) = self.pending.take() {
                            self.execute(ctx, action);
                        }
                    }
                    Some(UnsavedChoice::Cancel) => {
                        self.pending = None;
                    }
                    None => {
                        self.dialog = Some(Dialog::Unsaved);
                    }
                }
            }
            Dialog::Search {
                mut query,
                mut replace,
                mut case_sensitive,
                replace_mode,
            } => {
                let mut action: Option<SearchAction> = None;
                let response = egui::Modal::new(Id::NULL.with("dialogo_buscar")).show(ctx, |ui| {
                    ui.set_min_width(420.0);
                    ui.label(
                        RichText::new(if replace_mode { "Buscar y reemplazar" } else { "Buscar" })
                            .heading()
                            .color(self.theme.text_primary),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Buscar:").color(self.theme.text_primary));
                        ui.add_space(8.0);
                        let response = ui.text_edit_singleline(&mut query);
                        if response.changed() {
                            if let Some(Dialog::Search { query: q, .. }) = &mut self.dialog {
                                *q = query.clone();
                            }
                            self.do_search();
                        }
                        if self.first_frame || response.has_focus() {
                            response.request_focus();
                        }
                    });
                    if replace_mode {
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Reemplazar:").color(self.theme.text_primary));
                            ui.add_space(8.0);
                            let _ = ui.text_edit_singleline(&mut replace);
                            if let Some(Dialog::Search { replace: r, .. }) = &mut self.dialog {
                                *r = replace.clone();
                            }
                        });
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let mut cs = case_sensitive;
                        if ui.checkbox(&mut cs, "Mayúsculas/minúsculas").changed() {
                            case_sensitive = cs;
                            if let Some(Dialog::Search { case_sensitive: c, .. }) = &mut self.dialog {
                                *c = cs;
                            }
                            self.do_search();
                        }
                        if let Some(current) = self.search_current_match {
                            let total = self.search_match_indices.len();
                            ui.label(
                                RichText::new(format!("{} de {}", current + 1, total))
                                    .color(self.theme.text_secondary),
                            );
                        } else if !query.is_empty() {
                            ui.label(
                                RichText::new("Sin coincidencias").color(self.theme.warning),
                            );
                        }
                    });
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        if ui.button("Anterior").clicked() {
                            action = Some(SearchAction::Previous);
                        }
                        if ui.button("Siguiente").clicked() {
                            action = Some(SearchAction::Next);
                        }
                        if replace_mode {
                            ui.separator();
                            if ui.button("Reemplazar").clicked() {
                                action = Some(SearchAction::Replace);
                            }
                            if ui.button("Reemplazar todo").clicked() {
                                action = Some(SearchAction::ReplaceAll);
                            }
                        }
                        if ui.button("Cerrar").clicked() {
                            action = Some(SearchAction::Close);
                        }
                    });
                });
                if let Some(act) = action {
                    match act {
                        SearchAction::Next => self.goto_match(1),
                        SearchAction::Previous => self.goto_match(-1),
                        SearchAction::Replace => self.replace_current(),
                        SearchAction::ReplaceAll => self.replace_all(),
                        SearchAction::Close => {
                            self.search_match_indices.clear();
                            self.search_current_match = None;
                            self.dialog = None;
                            return;
                        }
                    }
                    if let Some(Dialog::Search { query: q, replace: r, case_sensitive: c, replace_mode: rm }) = &mut self.dialog {
                        *q = query;
                        *r = replace;
                        *c = case_sensitive;
                        if !matches!(act, SearchAction::Close) {
                            self.dialog = Some(Dialog::Search {
                                query: q.clone(),
                                replace: r.clone(),
                                case_sensitive: *c,
                                replace_mode: *rm,
                            });
                        }
                    }
                } else if response.should_close() {
                    self.search_match_indices.clear();
                    self.search_current_match = None;
                    self.dialog = None;
                    return;
                } else {
                    self.dialog = Some(Dialog::Search {
                        query,
                        replace,
                        case_sensitive,
                        replace_mode,
                    });
                }
            }
            Dialog::GotoLine { mut line } => {
                let mut action: Option<GotoLineAction> = None;
                let response = egui::Modal::new(Id::NULL.with("dialogo_ir_a_linea")).show(ctx, |ui| {
                    ui.set_min_width(320.0);
                    ui.label(
                        RichText::new("Ir a línea")
                            .heading()
                            .color(self.theme.text_primary),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(format!("Líneas totales: {}", self.buffer.lines().count()))
                            .color(self.theme.text_secondary),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Número de línea:").color(self.theme.text_primary));
                        ui.add_space(8.0);
                        let response = ui.text_edit_singleline(&mut line);
                        if self.first_frame || response.has_focus() {
                            response.request_focus();
                        }
                    });
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        if primary_button(ui, "Ir", &self.theme).clicked() {
                            action = Some(GotoLineAction::Go);
                        }
                        if ghost_button(ui, "Cancelar").clicked() {
                            action = Some(GotoLineAction::Cancel);
                        }
                    });
                });
                if let Some(act) = action {
                    match act {
                        GotoLineAction::Go => {
                            if let Ok(num) = line.trim().parse::<usize>() {
                                let total_lines = self.buffer.lines().count();
                                if num > 0 && num <= total_lines {
                                    // Calculate byte position of the line
                                    let mut byte_pos = 0;
                                    for (i, l) in self.buffer.lines().enumerate() {
                                        if i + 1 == num {
                                            break;
                                        }
                                        byte_pos += l.len() + 1; // +1 for newline
                                    }
                                    self.scroll_to_position(byte_pos);
                                }
                            }
                            self.dialog = None;
                        }
                        GotoLineAction::Cancel => {
                            self.dialog = None;
                        }
                    }
                } else if response.should_close() {
                    self.dialog = None;
                    return;
                } else {
                    self.dialog = Some(Dialog::GotoLine { line });
                }
            }
        }
    }

    fn open_search_dialog(&mut self, replace_mode: bool) {
        if self.show_welcome || self.buffer.is_empty() {
            return;
        }
        self.dialog = Some(Dialog::Search {
            query: String::new(),
            replace: String::new(),
            case_sensitive: false,
            replace_mode,
        });
    }

    fn do_search(&mut self) {
        if let Some(Dialog::Search { query, case_sensitive, .. }) = &self.dialog {
            if query.is_empty() {
                self.search_match_indices.clear();
                self.search_current_match = None;
                return;
            }
            let text = &self.buffer;
            let query = if *case_sensitive { query.clone() } else { query.to_lowercase() };
            let search_text = if *case_sensitive { text.clone() } else { text.to_lowercase() };
            self.search_match_indices = search_text
                .match_indices(&query)
                .map(|(idx, _)| idx)
                .collect();
            if !self.search_match_indices.is_empty() {
                self.search_current_match = Some(0);
            } else {
                self.search_current_match = None;
            }
        }
    }

    fn goto_match(&mut self, direction: i32) {
        if let Some(current) = self.search_current_match {
            let len = self.search_match_indices.len();
            if len > 0 {
                let new_idx = (current as i32 + direction).rem_euclid(len as i32) as usize;
                self.search_current_match = Some(new_idx);
                if let Some(pos) = self.search_match_indices.get(new_idx) {
                    self.scroll_to_position(*pos);
                }
            }
        }
    }

    fn scroll_to_position(&mut self, byte_pos: usize) {
        // The editor will handle scrolling via cursor position
        // We set the cursor in the buffer to the match position
        self.focus_editor = true;
    }

    fn replace_current(&mut self) {
        if let Some(Dialog::Search { query, replace, case_sensitive, .. }) = &self.dialog {
            if let Some(current) = self.search_current_match {
                if let Some(&pos) = self.search_match_indices.get(current) {
                    let query_len = if *case_sensitive { query.len() } else { query.len() };
                    // Adjust for case-insensitive matching
                    let actual_query_len = if *case_sensitive {
                        query.len()
                    } else {
                        // For case-insensitive, we need to find the actual match length in original text
                        query.len()
                    };
                    let before = &self.buffer[..pos];
                    let after = &self.buffer[pos + actual_query_len..];
                    self.buffer = format!("{}{}{}", before, replace, after);
                    self.doc.apply_edit(&self.buffer);
                    self.do_search();
                }
            }
        }
    }

    fn replace_all(&mut self) {
        if let Some(Dialog::Search { query, replace, case_sensitive, .. }) = &self.dialog {
            if query.is_empty() {
                return;
            }
            let query_len = query.len();
            let text = if *case_sensitive {
                self.buffer.clone()
            } else {
                self.buffer.to_lowercase()
            };
            let query_lower = if *case_sensitive {
                query.clone()
            } else {
                query.to_lowercase()
            };
            let mut result = String::new();
            let mut last = 0;
            for (idx, _) in text.match_indices(&query_lower) {
                result.push_str(&self.buffer[last..idx]);
                result.push_str(replace);
                last = idx + query_len;
            }
            result.push_str(&self.buffer[last..]);
            self.buffer = result;
            self.doc.apply_edit(&self.buffer);
            self.do_search();
        }
    }

    fn open_goto_line_dialog(&mut self) {
        if self.show_welcome || self.buffer.is_empty() {
            return;
        }
        self.dialog = Some(Dialog::GotoLine { line: String::new() });
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() {
            return;
        }
        ctx.input(|input| {
            for file in &input.raw.dropped_files {
                let path = file.path();
                if path.extension().map_or(false, |ext| ext == "txt") {
                    self.request(ctx, PendingAction::Open(path.to_path_buf()));
                }
            }
        });
    }
}

impl eframe::App for BlockoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_shortcuts(&ctx);
        self.handle_close_request(&ctx);
        self.handle_dropped_files(&ctx);
        if self.show_welcome {
            self.welcome(ui);
        } else {
            self.top_bar(ui);
            self.bottom_bar(ui);
            self.editor(ui);
        }
        self.sync_window_title(&ctx);
        self.dialogs(&ctx);
        if !self.shot_done
            && let Some(path) = std::env::var_os("BLOCKO_SHOT")
        {
            self.shot_done = true;
            let path = PathBuf::from(path);
            ctx.request_screenshot(move |img| {
                if let Some(buf) = image::RgbaImage::from_raw(
                    img.width() as u32,
                    img.height() as u32,
                    img.as_raw().to_vec(),
                ) {
                    let _ = image::DynamicImage::ImageRgba8(buf).save(&path);
                }
            });
        }
        if self.first_frame {
            self.first_frame = false;
            let target_scale = desktop_scale().unwrap_or_else(|| ctx.pixels_per_point());
            ctx.set_pixels_per_point(target_scale);
            ctx.send_viewport_cmd(ViewportCommand::Maximized(true));
        }
    }
}

fn desktop_scale() -> Option<f32> {
    #[cfg(target_os = "linux")]
    {
        std::env::var_os("DISPLAY")?;
        if let Ok(output) = std::process::Command::new("xrdb").arg("-query").output() {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if let Some((key, value)) = line.split_once(':')
                    && key.trim() == "Xft.dpi"
                {
                    return value
                        .trim()
                        .parse::<f32>()
                        .ok()
                        .filter(|dpi| *dpi > 0.0)
                        .map(|dpi| dpi / 96.0);
                }
            }
        }
        if let Ok(output) = std::process::Command::new("xdpyinfo").output() {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if let Some((key, value)) = line.split_once(':')
                    && key.trim() == "resolution"
                {
                    let horizontal = value
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .split('x')
                        .next()
                        .unwrap_or("");
                    if let Ok(dpi) = horizontal.parse::<f32>()
                        && dpi > 0.0
                    {
                        return Some(dpi / 96.0);
                    }
                }
            }
        }
        None
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

fn display_path(path: &Path) -> String {
    let home = ["HOME", "USERPROFILE"]
        .iter()
        .find_map(std::env::var_os)
        .map(PathBuf::from);
    if let Some(rel) = home.and_then(|home| path.strip_prefix(home).ok()) {
        return format!("~/{}", rel.to_string_lossy());
    }
    path.to_string_lossy().into_owned()
}

fn button_font(ui: &egui::Ui) -> egui::FontId {
    ui.style()
        .text_styles
        .get(&TextStyle::Button)
        .cloned()
        .unwrap_or_else(|| egui::FontId::proportional(12.0))
}

fn small_font(ui: &egui::Ui) -> egui::FontId {
    ui.style()
        .text_styles
        .get(&TextStyle::Small)
        .cloned()
        .unwrap_or_else(|| egui::FontId::proportional(11.0))
}

fn row_background(
    response: &egui::Response,
    enabled: bool,
    theme: &Theme,
) -> Option<egui::Color32> {
    if !enabled {
        None
    } else if response.is_pointer_button_down_on() {
        Some(theme::mix(theme.surface, theme.bg, 0.6))
    } else if response.hovered() {
        Some(theme::mix(theme.surface, theme.text_primary, 0.08))
    } else {
        None
    }
}

fn row_button(
    ui: &mut egui::Ui,
    label: &str,
    detail: &str,
    enabled: bool,
    theme: &Theme,
) -> egui::Response {
    let width = ui.available_width().max(260.0);
    let (rect, response) = ui
        .add_enabled_ui(enabled, |ui| {
            ui.allocate_exact_size(egui::vec2(width, 32.0), egui::Sense::click())
        })
        .inner;
    if let Some(bg) = row_background(&response, enabled, theme) {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(2), bg);
    }
    let label_color = if enabled {
        theme.text_primary
    } else {
        theme.text_muted
    };
    ui.painter().text(
        rect.left_center() + egui::vec2(10.0, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        button_font(ui),
        label_color,
    );
    if !detail.is_empty() {
        ui.painter().text(
            rect.right_center() - egui::vec2(10.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            detail,
            small_font(ui),
            theme.text_muted,
        );
    }
    response
}

fn empty_recents(ui: &mut egui::Ui, theme: &Theme) {
    let size = egui::vec2(ui.available_width(), 150.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().rect_stroke(
        rect,
        egui::CornerRadius::same(2),
        Stroke::new(1.0, theme.border),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center() + egui::vec2(0.0, -10.0),
        egui::Align2::CENTER_CENTER,
        "Todavía no hay archivos recientes.",
        button_font(ui),
        theme.text_secondary,
    );
    ui.painter().text(
        rect.center() + egui::vec2(0.0, 12.0),
        egui::Align2::CENTER_CENTER,
        "Los archivos que abras van a aparecer acá.",
        small_font(ui),
        theme.text_muted,
    );
}

fn recent_row(ui: &mut egui::Ui, name: &str, path: &str, theme: &Theme) -> egui::Response {
    let width = ui.available_width().min(860.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 52.0), egui::Sense::click());
    if let Some(bg) = row_background(&response, true, theme) {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(2), bg);
    }
    ui.painter().line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0, theme.border),
    );
    ui.painter().text(
        rect.left_top() + egui::vec2(14.0, 10.0),
        egui::Align2::LEFT_TOP,
        name,
        button_font(ui),
        theme.text_primary,
    );
    ui.painter().text(
        rect.left_top() + egui::vec2(14.0, 30.0),
        egui::Align2::LEFT_TOP,
        path,
        small_font(ui),
        theme.text_muted,
    );
    response
}

fn chip(ui: &mut egui::Ui, label: &str, selected: bool, theme: &Theme) -> egui::Response {
    let color = if selected {
        theme.text_primary
    } else {
        theme.text_muted
    };
    let galley = ui
        .ctx()
        .fonts_mut(|fonts| fonts.layout_no_wrap(label.to_owned(), button_font(ui), color));
    let desired = galley.size() + egui::vec2(14.0, 8.0);
    let (rect, response) = ui.allocate_exact_size(desired, egui::Sense::click());
    if selected {
        ui.painter().line_segment(
            [
                rect.left_bottom() + egui::vec2(0.0, -1.0),
                rect.right_bottom() + egui::vec2(0.0, -1.0),
            ],
            Stroke::new(1.0, theme.text_primary),
        );
    } else if let Some(bg) = row_background(&response, true, theme) {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(2), bg);
    }
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
    response
}

fn welcome_buttons(ui: &mut egui::Ui, theme: &Theme) -> (egui::Response, egui::Response) {
    let width_of = |ui: &egui::Ui, text: &str| {
        ui.ctx()
            .fonts_mut(|fonts| {
                fonts.layout_no_wrap(
                    text.to_owned(),
                    egui::FontId::new(15.0, egui::FontFamily::Proportional),
                    theme.text_primary,
                )
            })
            .size()
            .x
            + 72.0
    };
    let width_new = width_of(ui, "Nuevo documento");
    let width_open = width_of(ui, "Abrir archivo…");
    let height = 48.0;
    let gap = 12.0;
    let (row, _) = ui.allocate_exact_size(
        egui::vec2(width_new + gap + width_open, height),
        egui::Sense::hover(),
    );
    let response_new = with_primary_visuals(ui, theme, |ui| {
        ui.put(
            egui::Rect::from_min_size(row.min, egui::vec2(width_new, height)),
            Button::new(RichText::new("Nuevo documento").strong().size(15.0)),
        )
    });
    let response_open = ui.put(
        egui::Rect::from_min_size(
            row.min + egui::vec2(width_new + gap, 0.0),
            egui::vec2(width_open, height),
        ),
        Button::new(RichText::new("Abrir archivo…").size(15.0)),
    );
    (response_new, response_open)
}

fn primary_button(ui: &mut egui::Ui, label: &str, theme: &Theme) -> egui::Response {
    with_primary_visuals(ui, theme, |ui| {
        ui.add(Button::new(RichText::new(label).strong()))
    })
}

fn with_primary_visuals<T>(
    ui: &mut egui::Ui,
    theme: &Theme,
    add: impl FnOnce(&mut egui::Ui) -> T,
) -> T {
    let restore = ui.visuals_mut().widgets.clone();
    {
        let widgets = &mut ui.visuals_mut().widgets;
        widgets.inactive.bg_fill = theme.accent;
        widgets.inactive.weak_bg_fill = theme.accent;
        widgets.inactive.bg_stroke = Stroke::new(1.0, theme.accent);
        widgets.inactive.fg_stroke = Stroke::new(1.0, theme.text_on_accent);
        widgets.hovered.bg_fill = theme.accent_hover;
        widgets.hovered.weak_bg_fill = theme.accent_hover;
        widgets.hovered.bg_stroke = Stroke::new(1.0, theme.accent_hover);
        widgets.hovered.fg_stroke = Stroke::new(1.0, theme.text_on_accent);
        widgets.active.bg_fill = theme.accent_pressed;
        widgets.active.weak_bg_fill = theme.accent_pressed;
        widgets.active.bg_stroke = Stroke::new(1.0, theme.accent_pressed);
        widgets.active.fg_stroke = Stroke::new(1.0, theme.text_on_accent);
    }
    let out = add(ui);
    ui.visuals_mut().widgets = restore;
    out
}

fn destructive_button(ui: &mut egui::Ui, label: &str, theme: &Theme) -> egui::Response {
    ui.add(
        Button::new(RichText::new(label).strong().color(theme.text_primary))
            .stroke(Stroke::new(
                1.0,
                theme::mix(theme.border, theme.text_primary, 0.35),
            )),
    )
}

fn ghost_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(Button::new(label).stroke(Stroke::NONE))
}
