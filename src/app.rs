use std::path::PathBuf;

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
        pub success: Color32,
        pub warning: Color32,
    }

    impl Theme {
        pub fn dark() -> Self {
            Self {
                dark: true,
                bg: hex(0x151816),
                surface: hex(0x1D221F),
                surface_raised: hex(0x252B27),
                surface_subtle: hex(0x202622),
                border: hex(0x343C36),
                text_primary: hex(0xE8ECE8),
                text_secondary: hex(0xA5AEA7),
                text_muted: hex(0x78837B),
                text_on_accent: hex(0x151816),
                accent: hex(0x789681),
                accent_hover: hex(0x8BA995),
                accent_pressed: hex(0x607D69),
                selection: hex(0x34473A),
                danger: hex(0xC87979),
                success: hex(0x83A98A),
                warning: hex(0xC6A36D),
            }
        }

        pub fn light() -> Self {
            Self {
                dark: false,
                bg: hex(0xF1F2ED),
                surface: hex(0xFAFAF7),
                surface_raised: hex(0xFFFFFF),
                surface_subtle: hex(0xE9ECE6),
                border: hex(0xD8DED6),
                text_primary: hex(0x222923),
                text_secondary: hex(0x667168),
                text_muted: hex(0x818B83),
                text_on_accent: hex(0xFAFAF7),
                accent: hex(0x52745C),
                accent_hover: hex(0x42634D),
                accent_pressed: hex(0x365440),
                selection: hex(0xDCE8DD),
                danger: hex(0xA95050),
                success: hex(0x477D55),
                warning: hex(0x946E35),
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
            visuals.window_corner_radius = CornerRadius::same(10);
            visuals.menu_corner_radius = CornerRadius::same(8);
            visuals.extreme_bg_color = self.surface_subtle;
            visuals.faint_bg_color = self.surface_subtle;
            visuals.code_bg_color = self.surface_subtle;
            visuals.override_text_color = Some(self.text_primary);
            visuals.selection.bg_fill = self.selection;
            visuals.selection.stroke = Stroke::new(1.0, self.accent);
            visuals.hyperlink_color = self.accent;
            visuals.error_fg_color = self.danger;
            visuals.warn_fg_color = self.warning;

            let radius = CornerRadius::same(6);
            visuals.widgets.noninteractive.bg_fill = self.surface;
            visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.border);
            visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text_secondary);
            visuals.widgets.noninteractive.corner_radius = radius;

            visuals.widgets.inactive.bg_fill = self.surface_raised;
            visuals.widgets.inactive.weak_bg_fill = self.surface_raised;
            visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.border);
            visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text_primary);
            visuals.widgets.inactive.corner_radius = radius;

            let hover = mix(self.surface_raised, self.accent, 0.18);
            visuals.widgets.hovered.bg_fill = hover;
            visuals.widgets.hovered.weak_bg_fill = hover;
            visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, self.accent);
            visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, self.text_primary);
            visuals.widgets.hovered.corner_radius = radius;

            visuals.widgets.active.bg_fill = self.accent_pressed;
            visuals.widgets.active.weak_bg_fill = self.accent_pressed;
            visuals.widgets.active.bg_stroke = Stroke::new(1.0, self.accent_pressed);
            visuals.widgets.active.fg_stroke = Stroke::new(1.0, self.text_primary);
            visuals.widgets.active.corner_radius = radius;

            visuals.widgets.open.bg_fill = hover;
            visuals.widgets.open.weak_bg_fill = hover;
            visuals.widgets.open.bg_stroke = Stroke::new(1.0, self.accent);
            visuals.widgets.open.fg_stroke = Stroke::new(1.0, self.text_primary);
            visuals.widgets.open.corner_radius = radius;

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
                    FontId::new(18.0, FontFamily::Proportional),
                ),
                (TextStyle::Body, FontId::new(13.0, FontFamily::Proportional)),
                (
                    TextStyle::Button,
                    FontId::new(12.0, FontFamily::Proportional),
                ),
                (
                    TextStyle::Small,
                    FontId::new(11.0, FontFamily::Proportional),
                ),
                (
                    TextStyle::Monospace,
                    FontId::new(14.0, FontFamily::Monospace),
                ),
            ]
            .into();
            style.spacing.item_spacing = egui::vec2(12.0, 8.0);
            style.spacing.button_padding = egui::vec2(8.0, 4.0);
            style.spacing.window_margin = Margin::same(12);
            style.spacing.menu_margin = Margin::same(8);
            style.spacing.interact_size = egui::vec2(24.0, 24.0);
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

    fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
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
}

enum UnsavedChoice {
    Save,
    Discard,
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
    center_window: bool,
}

impl BlockoApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install(&cc.egui_ctx);
        Self {
            doc: Document::new(),
            buffer: String::new(),
            theme: Theme::dark(),
            dialog: None,
            pending: None,
            allow_close: false,
            window_title: String::new(),
            first_frame: true,
            center_window: false,
        }
    }

    fn sync_buffer(&mut self) {
        self.buffer.clear();
        self.buffer.push_str(self.doc.text());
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
            }
            PendingAction::Open(path) => match file_operations::read_text(&path) {
                Ok(text) => {
                    self.doc.load(path, text);
                    self.sync_buffer();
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
        let current = self.doc.path().map(|path| path.to_path_buf());
        match current {
            Some(path) => match file_operations::write_text(&path, self.doc.text()) {
                Ok(()) => {
                    self.doc.mark_saved();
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
                    self.doc.set_path(path);
                    self.doc.mark_saved();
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
        ctx.input_mut(|input| {
            save_as = input.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
            save = input.consume_key(Modifiers::COMMAND, Key::S);
            new_document = input.consume_key(Modifiers::COMMAND, Key::N);
            open = input.consume_key(Modifiers::COMMAND, Key::O);
            undo = input.consume_key(Modifiers::COMMAND, Key::Z);
            redo = input.consume_key(Modifiers::COMMAND, Key::Y);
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
            .inner_margin(Margin::symmetric(8, 4))
            .stroke(Stroke::new(1.0, self.theme.border));
        egui::Panel::top("barra_superior")
            .frame(frame)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Lorkhan Blocko")
                            .strong()
                            .color(self.theme.text_primary),
                    );
                    ui.add_space(8.0);
                    ui.menu_button("Archivo", |ui| {
                        if menu_item(ui, "Nuevo", "Ctrl+N", true, &self.theme).clicked() {
                            ui.close();
                            self.request(&ctx, PendingAction::New);
                        }
                        if menu_item(ui, "Abrir…", "Ctrl+O", true, &self.theme).clicked() {
                            ui.close();
                            self.open_document(&ctx);
                        }
                        if menu_item(ui, "Guardar", "Ctrl+S", true, &self.theme).clicked() {
                            ui.close();
                            self.save();
                        }
                        if menu_item(ui, "Guardar como…", "Ctrl+Shift+S", true, &self.theme)
                            .clicked()
                        {
                            ui.close();
                            self.save_as();
                        }
                    });
                    ui.menu_button("Editar", |ui| {
                        let can_undo = self.doc.can_undo();
                        if menu_item(ui, "Deshacer", "Ctrl+Z", can_undo, &self.theme).clicked() {
                            ui.close();
                            self.doc.undo();
                            self.sync_buffer();
                        }
                        let can_redo = self.doc.can_redo();
                        if menu_item(ui, "Rehacer", "Ctrl+Y", can_redo, &self.theme).clicked() {
                            ui.close();
                            self.doc.redo();
                            self.sync_buffer();
                        }
                    });
                    if primary_button(ui, "Guardar", &self.theme).clicked() {
                        self.save();
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.selectable_value(&mut dark, true, "Oscuro");
                        ui.selectable_value(&mut dark, false, "Claro");
                        ui.separator();
                        ui.label(RichText::new(self.doc.title()).color(self.theme.text_secondary));
                    });
                });
            });
        if dark != self.theme.dark {
            self.theme = if dark { Theme::dark() } else { Theme::light() };
            self.theme.set(&ctx);
        }
    }

    fn bottom_bar(&mut self, ui: &mut egui::Ui) {
        let frame = Frame::new()
            .fill(self.theme.surface)
            .inner_margin(Margin::symmetric(8, 4))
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
                                RichText::new("Cambios sin guardar").color(self.theme.warning),
                            );
                        } else if self.doc.path().is_some() {
                            ui.label(RichText::new("Guardado").color(self.theme.success));
                        } else {
                            ui.label(RichText::new("Documento nuevo").color(self.theme.text_muted));
                        }
                    });
                });
            });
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
                                .lock_focus(true),
                        );
                        if response.changed() {
                            self.doc.apply_edit(&self.buffer);
                        }
                        if self.first_frame {
                            response.request_focus();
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
                    ui.set_min_width(360.0);
                    ui.label(RichText::new("Error").heading().color(self.theme.danger));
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
                        ui.set_min_width(400.0);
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
                            if ui.button("Cancelar").clicked() {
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
        }
    }
}

impl eframe::App for BlockoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_shortcuts(&ctx);
        self.handle_close_request(&ctx);
        self.top_bar(ui);
        self.bottom_bar(ui);
        self.editor(ui);
        self.sync_window_title(&ctx);
        self.dialogs(&ctx);
        if self.first_frame {
            self.first_frame = false;
            let monitor_points = ctx
                .input(|input| input.viewport().monitor_size)
                .unwrap_or(egui::vec2(960.0, 540.0));
            let monitor_pixels = monitor_points * ctx.pixels_per_point();
            let target_scale = desktop_scale().unwrap_or_else(|| ctx.pixels_per_point());
            let desired_pixels = egui::vec2(
                (monitor_pixels.x * 0.72).clamp(720.0, 1440.0),
                (monitor_pixels.y * 0.78).clamp(460.0, 900.0),
            );
            ctx.set_pixels_per_point(target_scale);
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(desired_pixels / target_scale));
            self.center_window = true;
        } else if self.center_window {
            self.center_window = false;
            if let Some(command) = ViewportCommand::center_on_screen(&ctx) {
                ctx.send_viewport_cmd(command);
            }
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

fn menu_item(
    ui: &mut egui::Ui,
    label: &str,
    shortcut: &str,
    enabled: bool,
    theme: &Theme,
) -> egui::Response {
    ui.horizontal(|ui| {
        ui.set_min_width(240.0);
        ui.spacing_mut().item_spacing.x = 24.0;
        let response = ui.add_enabled(
            enabled,
            Button::new(RichText::new(label).color(theme.text_primary)),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(shortcut).small().color(theme.text_muted));
        });
        response
    })
    .inner
}

fn primary_button(ui: &mut egui::Ui, label: &str, theme: &Theme) -> egui::Response {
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
    let response = ui.add(Button::new(RichText::new(label).strong()));
    ui.visuals_mut().widgets = restore;
    response
}

fn destructive_button(ui: &mut egui::Ui, label: &str, theme: &Theme) -> egui::Response {
    ui.add(
        Button::new(RichText::new(label).color(theme.danger))
            .stroke(Stroke::new(1.0, theme.danger)),
    )
}
