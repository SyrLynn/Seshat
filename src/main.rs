#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod fonts;
mod lang;

use eframe::egui::{self, Align2, FontFamily, FontId, Sense, StrokeKind, Vec2};
use fonts::{Face, char_code, char_name};
use lang::Lang;
use std::sync::Arc;

/// The egui font family holding only the chosen font.
const PREVIEW: &str = "preview";

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).expect("a valid PNG");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 720.0])
            .with_min_inner_size([780.0, 480.0])
            .with_icon(icon),
        centered: true,
        ..Default::default()
    };
    let lang = Lang::load();
    eframe::run_native(title(lang), options, Box::new(move |cc| Ok(Box::new(App::new(&cc.egui_ctx, lang)))))
}

fn title(lang: Lang) -> &'static str {
    lang.t("Seshat 字體查看", "Seshat Font Viewer")
}

struct App {
    lang: Lang,
    /// The window has been moved to the centre of the screen.
    centered: bool,
    db: fontdb::Database,
    faces: Vec<Face>,
    /// The interface's fonts, without the chosen one.
    ui_fonts: egui::FontDefinitions,
    current: usize,
    filter: String,
    /// The font list was open in the last frame.
    picker_open: bool,
    /// The characters the chosen font has; `None` until egui has loaded it (the frame after `select`).
    chars: Option<Vec<char>>,
    selected: Option<char>,
    grid_size: f32,
    text_size: f32,
    text: String,
}

impl App {
    fn new(ctx: &egui::Context, lang: Lang) -> Self {
        ctx.all_styles_mut(|s| {
            s.text_styles.values_mut().for_each(|font| font.size = 16.0);
            s.spacing.interact_size.y = 30.0;
            s.spacing.button_padding = Vec2::new(10.0, 4.0);
            s.spacing.scroll = egui::style::ScrollStyle {
                bar_width: 14.0, // like VS Code's editor
                // Long lists would shrink the handle to a dot.
                handle_min_length: 48.0,
                ..egui::style::ScrollStyle::solid()
            };
        });
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        let faces = fonts::list(&db, lang);

        let mut ui_fonts = egui::FontDefinitions::default();
        let family = [fontdb::Family::Name("Microsoft JhengHei")];
        let id = db.query(&fontdb::Query { families: &family, ..Default::default() });
        let jhenghei = faces.iter().position(|f| Some(f.id) == id).unwrap_or(0);
        if let Some(data) = faces.get(jhenghei).and_then(|f| fonts::data(&db, f.id)) {
            ui_fonts.font_data.insert("ui".into(), Arc::new(data));
            ui_fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "ui".into());
        }
        let mut app = Self {
            lang,
            centered: false,
            db,
            faces,
            ui_fonts,
            current: 0,
            filter: String::new(),
            picker_open: false,
            chars: None,
            selected: None,
            grid_size: 28.0,
            text_size: 40.0,
            text: "天地玄黃，宇宙洪荒。\nThe quick brown fox jumps over the lazy dog.\n0123456789".into(),
        };
        app.select(ctx, jhenghei);
        app
    }

    fn select(&mut self, ctx: &egui::Context, index: usize) {
        self.current = index;
        self.chars = None;
        self.selected = None;
        let mut fonts = self.ui_fonts.clone();
        let data = self.faces.get(index).and_then(|f| fonts::data(&self.db, f.id));
        // The family must always exist (egui panics on an unknown one); without fonts it shows boxes.
        fonts.families.insert(FontFamily::Name(PREVIEW.into()), data.iter().map(|_| PREVIEW.into()).collect());
        if let Some(data) = data {
            fonts.font_data.insert(PREVIEW.into(), Arc::new(data));
        }
        ctx.set_fonts(fonts);
        ctx.request_repaint();
    }

    fn language_picker(&mut self, ui: &mut egui::Ui) {
        let mut lang = self.lang;
        let combo = egui::ComboBox::from_id_salt("language")
            .selected_text(lang.t("繁體中文", "English"))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut lang, Lang::Zh, "繁體中文");
                ui.selectable_value(&mut lang, Lang::En, "English");
            })
            .response;
        let label = ui.label(self.lang.t("語言", "Language"));
        combo.labelled_by(label.id);
        if lang != self.lang {
            self.lang = lang;
            lang.save();
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Title(title(lang).into()));
            // The font names and their order depend on the language.
            let id = self.faces.get(self.current).map(|f| f.id);
            self.faces = fonts::list(&self.db, lang);
            self.current = self.faces.iter().position(|f| Some(f.id) == id).unwrap_or(0);
        }
    }

    fn font_picker(&mut self, ui: &mut egui::Ui, label: egui::Id) {
        let mut picked = None;
        let name =
            self.faces.get(self.current).map_or(self.lang.t("（找不到字型）", "(no fonts found)"), |f| &f.name);
        let combo = egui::ComboBox::from_id_salt("font")
            .selected_text(name)
            .width(260.0)
            .height(460.0)
            .truncate()
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show_ui(ui, |ui| {
                if !self.picker_open {
                    self.filter.clear();
                }
                let search = ui.add(
                    egui::TextEdit::singleline(&mut self.filter)
                        .hint_text(self.lang.t("搜尋字型", "Search fonts"))
                        .desired_width(f32::INFINITY),
                );
                if !self.picker_open {
                    search.request_focus();
                }
                let filter = self.filter.trim().to_lowercase();
                let found: Vec<usize> =
                    (0..self.faces.len()).filter(|&i| self.faces[i].search.contains(&filter)).collect();
                let row_h = ui.spacing().interact_size.y;
                egui::ScrollArea::vertical().max_height(380.0).auto_shrink([false, true]).show_rows(
                    ui,
                    row_h,
                    found.len(),
                    |ui, rows| {
                        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                            for &i in &found[rows] {
                                let item = egui::Button::selectable(i == self.current, &self.faces[i].name)
                                    .truncate()
                                    .min_size(Vec2::new(0.0, row_h));
                                if ui.add(item).clicked() {
                                    picked = Some(i);
                                    ui.close();
                                }
                            }
                        });
                    },
                );
            });
        self.picker_open = combo.inner.is_some();
        combo.response.labelled_by(label);
        if let Some(i) = picked {
            self.select(ui.ctx(), i);
        }
    }

    fn grid(&mut self, ui: &mut egui::Ui) {
        let Some(chars) = &self.chars else { return };
        let font = FontId::new(self.grid_size, FontFamily::Name(PREVIEW.into()));
        let cell = (self.grid_size * 1.6).round().max(24.0);
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let width = ui.available_width() - ui.spacing().scroll.allocated_width();
        let columns = ((width / cell) as usize).max(1);
        // The columns share what is left of the width.
        let cell = Vec2::new((width / columns as f32).floor(), cell);
        egui::ScrollArea::vertical().id_salt(self.current).auto_shrink(false).show_rows(
            ui,
            cell.y,
            chars.len().div_ceil(columns),
            |ui, rows| {
                for row in rows {
                    let (line, _) = ui.allocate_exact_size(Vec2::new(cell.x * columns as f32, cell.y), Sense::hover());
                    for (column, &c) in chars.iter().skip(row * columns).take(columns).enumerate() {
                        let min = line.min + Vec2::new(column as f32 * cell.x, 0.0);
                        let rect = egui::Rect::from_min_size(min, cell);
                        let r = ui.interact(rect, egui::Id::unique(("cell", c)), Sense::click());
                        if r.clicked() {
                            r.request_focus();
                        }
                        // Focus also moves with the arrow keys.
                        if r.clicked() || r.gained_focus() {
                            self.selected = Some(c);
                        }
                        if r.double_clicked() {
                            self.text.push(c);
                        }
                        let on = self.selected == Some(c);
                        r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, char_name(c)));
                        let visuals = ui.visuals();
                        let (fill, color) = if on {
                            (visuals.selection.bg_fill, visuals.selection.stroke.color)
                        } else if r.hovered() {
                            (visuals.widgets.hovered.weak_bg_fill, visuals.strong_text_color())
                        } else {
                            (visuals.extreme_bg_color, visuals.strong_text_color())
                        };
                        let border = visuals.widgets.noninteractive.bg_stroke;
                        let painter = ui.painter_at(rect);
                        painter.rect(rect, 0.0, fill, border, StrokeKind::Inside);
                        painter.text(rect.center(), Align2::CENTER_CENTER, c, font.clone(), color);
                    }
                }
            },
        );
    }

    fn preview(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let label = ui.label(self.lang.t("文字展示", "Sample text"));
            ui.add(size_slider(&mut self.text_size)).labelled_by(label.id);
            let add = egui::Button::new(self.lang.t("加入所選字元", "Add selected"));
            if ui.add_enabled(self.selected.is_some(), add).clicked() {
                self.text.extend(self.selected);
            }
            if ui.button(self.lang.t("複製文字", "Copy text")).clicked() {
                ui.ctx().copy_text(self.text.clone());
            }
            if ui.button(self.lang.t("清除", "Clear")).clicked() {
                self.text.clear();
            }
        });
        let height = ui.available_height() - 4.0;
        egui::ScrollArea::vertical().id_salt("text").auto_shrink(false).show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut self.text)
                    .font(FontId::new(self.text_size, FontFamily::Name(PREVIEW.into())))
                    .text_color(ui.visuals().strong_text_color())
                    .desired_width(f32::INFINITY)
                    .desired_rows(1)
                    .min_size(Vec2::new(0.0, height)),
            );
        });
    }
}

fn size_slider(size: &mut f32) -> egui::Slider<'_> {
    egui::Slider::new(size, 8.0..=200.0).step_by(1.0).suffix(" px")
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // eframe's `centered` leaves out the title bar and borders.
        if !self.centered
            && let Some(command) = egui::ViewportCommand::center_on_screen(ui.ctx())
        {
            self.centered = true;
            ui.ctx().send_viewport_cmd(command);
        }
        if self.chars.is_none() {
            let family = FontFamily::Name(PREVIEW.into());
            let chars = ui.fonts_mut(|f| f.characters(&family).keys().copied().filter(|c| !c.is_control()).collect());
            self.chars = Some(chars);
        }
        egui::Panel::top("top").show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let label = ui.label(self.lang.t("字型", "Font"));
                self.font_picker(ui, label.id);
                let label = ui.label(self.lang.t("字元大小", "Size"));
                ui.add(size_slider(&mut self.grid_size)).labelled_by(label.id);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    self.language_picker(ui);
                });
            });
            ui.add_space(4.0);
        });
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                let hint = self.lang.t(
                    "點選字元查看名稱，按兩下加入文字",
                    "Click a character for its name, double-click to add it to the text",
                );
                ui.label(self.selected.map_or(hint.into(), char_name));
                if let Some(c) = self.selected
                    && ui.button(self.lang.t("複製代碼", "Copy code")).clicked()
                {
                    ui.ctx().copy_text(char_code(c));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let count = self.chars.as_ref().map_or(0, Vec::len);
                    ui.label(format!("{count} {}", self.lang.t("個字元", "characters")));
                });
            });
        });
        egui::Panel::bottom("preview").resizable(true).default_size(240.0).size_range(100.0..=500.0).show(ui, |ui| {
            ui.add_space(4.0);
            self.preview(ui);
        });
        egui::CentralPanel::default().show(ui, |ui| self.grid(ui));
    }
}
