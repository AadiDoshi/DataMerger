#![cfg_attr(target_os = "windows", windows_subsystem = "windows")] // no black window behind the app on Windows
#![allow(non_snake_case)] // the app is called "Day"
mod merge;

use eframe::egui;
use std::{error::Error, fs, path::{Path, PathBuf}};

/// Your logo, built into the app
fn app_icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/logo.png")).unwrap_or_default()
}

#[derive(PartialEq, Clone, Copy, Default)]
enum Format { #[default] Pdf, Excel, Csv }

#[derive(PartialEq, Clone, Copy, Default)]
enum Tab { #[default] Home, MergePdf, ShrinkPdf, Settings }

#[derive(Default)]
struct App {
    files: Vec<PathBuf>,
    loose: bool,     // continue even with messy files
    ask: bool,       // show the warning box
    pdf_files: Vec<PathBuf>,
    shrink_file: Option<PathBuf>,
    table: merge::Table,
    format: Format,
    status: String,
    tab: Tab,
    light: bool,
    zoom: f32,
    open_after: bool,
    accent: egui::Color32,
    title: String,
    logo: Option<egui::TextureHandle>,
    buttons: [egui::Color32; 3], // add, preview, save
}


/// Open a file using the system's default application
fn open_path(path: &Path) -> std::io::Result<std::process::Child> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer").arg(path).spawn()
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(path).spawn()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        std::process::Command::new("xdg-open").arg(path).spawn()
    }
}

/// Settings are kept in a small file next to the app
fn settings_file() -> PathBuf {
    std::env::current_exe().unwrap_or_default().with_file_name("settings.txt")
}

fn save_excel(t: &merge::Table, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut book = rust_xlsxwriter::Workbook::new();
    let sheet = book.add_worksheet();
    sheet.write_string(0, 0, "Name")?;
    for (c, title) in t.columns.iter().enumerate() {
        sheet.write_string(0, c as u16 + 1, title)?;
    }
    for (r, (name, values)) in t.rows.iter().enumerate() {
        sheet.write_string(r as u32 + 1, 0, name)?;
        for (c, value) in values.iter().enumerate() {
            sheet.write_string(r as u32 + 1, c as u16 + 1, value)?;
        }
    }
    book.save(path)?;
    Ok(())
}

impl App {
    /// Load the logo once, then reuse it
    fn logo(&mut self, ctx: &egui::Context) -> egui::TextureId {
        self.logo.get_or_insert_with(|| {
            let icon = app_icon();
            let size = [icon.width as usize, icon.height as usize];
            let picture = egui::ColorImage::from_rgba_unmultiplied(size, &icon.rgba);
            ctx.load_texture("logo", picture, Default::default())
        }).id()
    }

    fn load() -> Self {
        let text = fs::read_to_string(settings_file()).unwrap_or_default();
        let mut lines = text.lines();
        let mut words = lines.next().unwrap_or("").split_whitespace();
        let title = lines.next().filter(|t| *t != "DATA MERGE").unwrap_or("Day").to_string();
        App {
            light: words.next() == Some("true"),
            zoom: words.next().and_then(|w| w.parse().ok()).unwrap_or(1.2),
            open_after: words.next() == Some("true"),
            format: match words.next() {
                Some("xlsx") => Format::Excel,
                Some("csv") => Format::Csv,
                _ => Format::Pdf,
            },
            accent: {
                let mut next = |d: u8| words.next().and_then(|w| w.parse().ok()).unwrap_or(d);
                egui::Color32::from_rgb(next(255), next(122), next(41))
            },
            title,
            buttons: {
                let saved: Vec<u8> = lines.next().unwrap_or("")
                    .split_whitespace().filter_map(|w| w.parse().ok()).collect();
                let mut colours = [CYAN, PINK, LIME];
                for (colour, rgb) in colours.iter_mut().zip(saved.chunks_exact(3)) {
                    *colour = egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                }
                colours
            },
            ..Default::default()
        }
    }

    fn store(&mut self) {
        let format = match self.format { Format::Pdf => "pdf", Format::Excel => "xlsx", Format::Csv => "csv" };
        let [r, g, b, _] = self.accent.to_array();
        let text = format!("{} {} {} {format} {r} {g} {b}\n{}", self.light, self.zoom, self.open_after, self.title);
        let buttons: String = self.buttons.iter()
            .map(|c| format!("{} {} {} ", c.r(), c.g(), c.b()))
            .collect();
        if fs::write(settings_file(), format!("{text}\n{buttons}")).is_err() {
            self.status = "Could not save settings".to_string();
        }
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        let mut changed = false;
        card(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label("Theme:");
                changed |= ui.radio_value(&mut self.light, false, "🌙 Dark").changed();
                changed |= ui.radio_value(&mut self.light, true, "☀ Light").changed();
            });
            ui.horizontal(|ui| {
                ui.label("Size:");
                for (name, size) in [("Small", 1.0), ("Medium", 1.2), ("Large", 1.5)] {
                    changed |= ui.radio_value(&mut self.zoom, size, name).changed();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Default file type:");
                changed |= ui.radio_value(&mut self.format, Format::Pdf, "PDF").changed();
                changed |= ui.radio_value(&mut self.format, Format::Excel, "Excel").changed();
                changed |= ui.radio_value(&mut self.format, Format::Csv, "CSV").changed();
            });
            changed |= ui.checkbox(&mut self.open_after, "Open the file after saving").changed();
            ui.horizontal(|ui| {
                ui.label("Accent colour:");
                changed |= ui.color_edit_button_srgba(&mut self.accent).changed();
            });
            ui.horizontal(|ui| {
                ui.label("App title:");
                changed |= ui.text_edit_singleline(&mut self.title).changed();
            });
            ui.horizontal(|ui| {
                for (name, colour) in ["Add files", "Preview", "Save"].iter().zip(&mut self.buttons) {
                    ui.label(format!("{name} button:"));
                    changed |= ui.color_edit_button_srgba(colour).changed();
                }
            });
            if ui.button("Reset colours and title").clicked() {
                self.buttons = [CYAN, PINK, LIME];
                self.accent = ORANGE;
                self.title = "Day".to_string();
                changed = true;
            }
        });
        if changed {
            theme(ui.ctx(), self.light, self.zoom, self.accent);
            self.store();
        }
        ui.label(&self.status);
    }

    fn merge(&mut self) {
        self.table = merge::Table { loose: self.loose, ..Default::default() };
        for file in &self.files {
            let name = file.to_string_lossy().into_owned();
            if let Err(e) = self.table.read(&name) {
                self.table.notes.push(format!("Could not read {name}: {e}"));
            }
        }
        self.ask = !self.loose && !self.table.unsure.is_empty();
        self.status.clear();
    }

    fn write(&self, path: &Path) -> Result<(), Box<dyn Error>> {
        match self.format {
            Format::Pdf => self.table.save_pdf(path),
            Format::Excel => save_excel(&self.table, path),
            Format::Csv => fs::write(path, self.table.to_csv()).map_err(Into::into),
        }
    }

    /// Make a temporary copy and open it, without saving it anywhere permanent
    fn preview(&mut self) {
        let ext = match self.format {
            Format::Pdf => "pdf",
            Format::Excel => "xlsx",
            Format::Csv => "csv",
        };
        // A new name each time, in case an older preview is still open
        let time = std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_secs());
        let path = std::env::temp_dir().join(format!("preview_{time}.{ext}"));
        let result = self.write(&path).and_then(|()| {
            open_path(&path)?;
            Ok(())
        });
        self.status = match result {
            Ok(()) => "Preview opened. Use Save to keep the file.".to_string(),
            Err(e) => format!("Could not preview: {e}"),
        };
    }

    fn save(&mut self) {
        let (label, ext) = match self.format {
            Format::Pdf => ("PDF", "pdf"),
            Format::Excel => ("Excel", "xlsx"),
            Format::Csv => ("CSV", "csv"),
        };
        let Some(path) = rfd::FileDialog::new()
            .add_filter(label, &[ext])
            .set_file_name(format!("merged.{ext}"))
            .save_file() else { return };
        let result = self.write(&path);
        if result.is_ok() && self.open_after {
            let _ = open_path(&path);
        }
        self.status = match result {
            Ok(()) => format!("Saved: {}", path.display()),
            Err(e) => format!("Could not save: {e}"),
        };
    }

    fn merge_pdfs_save(&mut self) {
        let Some(out) = rfd::FileDialog::new()
            .add_filter("PDF", &["pdf"])
            .set_file_name("merged_all.pdf")
            .save_file() else { return };
        let result = merge::merge_pdfs(&self.pdf_files, &out);
        if result.is_ok() && self.open_after {
            let _ = open_path(&out);
        }
        self.status = match result {
            Ok(()) => format!("Merged {} PDFs -> {}", self.pdf_files.len(), out.display()),
            Err(e) => format!("Could not merge PDFs: {e}"),
        };
    }

    fn shrink_pdf_save(&mut self) {
        let Some(input) = self.shrink_file.clone() else { return };
        let default_name = format!(
            "{}_shrunk.pdf",
            input.file_stem().unwrap_or_default().to_string_lossy()
        );
        let Some(out) = rfd::FileDialog::new()
            .add_filter("PDF", &["pdf"])
            .set_file_name(default_name)
            .save_file() else { return };
        let result = merge::shrink_pdf(&input, &out);
        if result.is_ok() && self.open_after {
            let _ = open_path(&out);
        }
        self.status = match result {
            Ok((before, after)) => {
                let pct = if before > 0 {
                    100.0 * (1.0 - after as f64 / before as f64)
                } else {
                    0.0
                };
                format!(
                    "Saved: {} ({:.1} KB -> {:.1} KB, {:.1}% smaller)",
                    out.display(),
                    before as f64 / 1024.0,
                    after as f64 / 1024.0,
                    pct
                )
            }
            Err(e) => format!("Could not shrink PDF: {e}"),
        };
    }

    fn ui_merge_pdf(&mut self, ui: &mut egui::Ui) {
        ui.label("Add as many PDF files as you want (or drag & drop them here) to combine them into one PDF.");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let add = egui::Button::new(
                egui::RichText::new("➕ Add PDFs").strong().color(text_on(self.buttons[0])),
            )
            .fill(self.buttons[0]);
            if ui.add(add).clicked() {
                if let Some(picked) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).pick_files() {
                    self.pdf_files.extend(picked);
                }
            }
            if ui.button("Clear").clicked() {
                self.pdf_files.clear();
            }
        });
        card(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if self.pdf_files.is_empty() {
                ui.label("📂 No PDFs added yet. Drop PDF files here!");
            }
            let mut remove_idx = None;
            let mut move_up = None;
            let mut move_down = None;
            let count = self.pdf_files.len();
            for (i, file) in self.pdf_files.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.colored_label(
                        if self.light { PINK } else { LIME },
                        format!("{}. 📄 {}", i + 1, file.file_name().unwrap_or_default().to_string_lossy()),
                    );
                    if i > 0 && ui.small_button("⬆").clicked() { move_up = Some(i); }
                    if i + 1 < count && ui.small_button("⬇").clicked() { move_down = Some(i); }
                    if ui.small_button("✖").clicked() { remove_idx = Some(i); }
                });
            }
            if let Some(i) = move_up { self.pdf_files.swap(i, i - 1); }
            if let Some(i) = move_down { self.pdf_files.swap(i, i + 1); }
            if let Some(i) = remove_idx { self.pdf_files.remove(i); }
        });
        ui.add_space(8.0);
        let ready = self.pdf_files.len() >= 2;
        let btn = egui::Button::new(
            egui::RichText::new(format!("📎 Merge {} PDFs", self.pdf_files.len()))
                .size(20.0)
                .strong()
                .color(text_on(self.buttons[2])),
        )
        .fill(self.buttons[2]);
        if ui.add_enabled(ready, btn).clicked() {
            self.merge_pdfs_save();
        }
        ui.label(&self.status);
    }

    fn ui_shrink_pdf(&mut self, ui: &mut egui::Ui) {
        ui.label("Pick a PDF (or drag & drop one here) to compress streams and remove unused objects.");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let pick = egui::Button::new(
                egui::RichText::new("📄 Choose PDF").strong().color(text_on(self.buttons[0])),
            )
            .fill(self.buttons[0]);
            if ui.add(pick).clicked() {
                if let Some(picked) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).pick_file() {
                    self.shrink_file = Some(picked);
                    self.status.clear();
                }
            }
            if self.shrink_file.is_some() && ui.button("Clear").clicked() {
                self.shrink_file = None;
                self.status.clear();
            }
        });
        card(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            match &self.shrink_file {
                Some(file) => {
                    let kb = fs::metadata(file).map(|m| m.len() as f64 / 1024.0).unwrap_or(0.0);
                    ui.colored_label(
                        if self.light { PINK } else { LIME },
                        format!("📄 {} ({:.1} KB)", file.file_name().unwrap_or_default().to_string_lossy(), kb),
                    );
                }
                None => {
                    ui.label("📂 No PDF selected yet. Drop a PDF here!");
                }
            }
        });
        ui.add_space(8.0);
        let ready = self.shrink_file.is_some();
        let btn = egui::Button::new(
            egui::RichText::new("🗜 Shrink & Save PDF")
                .size(20.0)
                .strong()
                .color(text_on(self.buttons[2])),
        )
        .fill(self.buttons[2]);
        if ui.add_enabled(ready, btn).clicked() {
            self.shrink_pdf_save();
        }
        ui.label(&self.status);
    }
}

const PINK: egui::Color32 = egui::Color32::from_rgb(255, 45, 135);
const CYAN: egui::Color32 = egui::Color32::from_rgb(0, 224, 255);
const LIME: egui::Color32 = egui::Color32::from_rgb(124, 240, 80);

/// Colourful title banner that fades from purple to pink to orange
fn banner(ui: &mut egui::Ui, title: &str, accent: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 72.0), egui::Sense::hover());
    let colours = [egui::Color32::from_rgb(124, 58, 237), PINK, accent];
    let mut mesh = egui::Mesh::default();
    for (i, colour) in colours.iter().enumerate() {
        let x = rect.left() + rect.width() * i as f32 / 2.0;
        mesh.colored_vertex(egui::pos2(x, rect.top()), *colour);
        mesh.colored_vertex(egui::pos2(x, rect.bottom()), *colour);
    }
    for i in [0, 2] {
        mesh.add_triangle(i, i + 1, i + 2);
        mesh.add_triangle(i + 1, i + 3, i + 2);
    }
    ui.painter().add(egui::Shape::mesh(mesh));
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, format!("🔥 {title}"),
        egui::FontId::proportional(32.0), egui::Color32::WHITE);
}

/// Black text on light buttons, white text on dark ones
fn text_on(c: egui::Color32) -> egui::Color32 {
    let brightness = (c.r() as u32 * 3 + c.g() as u32 * 6 + c.b() as u32) / 10;
    if brightness > 130 { egui::Color32::BLACK } else { egui::Color32::WHITE }
}

const ORANGE: egui::Color32 = egui::Color32::from_rgb(255, 122, 41);
const CARD: egui::Color32 = egui::Color32::from_rgb(34, 36, 54);

fn card(ui: &egui::Ui) -> egui::Frame {
    egui::Frame::none().fill(ui.visuals().extreme_bg_color).stroke(egui::Stroke::new(2.0_f32, CYAN)).rounding(14.0).inner_margin(16.0)
}

fn theme(ctx: &egui::Context, light: bool, zoom: f32, accent: egui::Color32) {
    let mut v = if light { egui::Visuals::light() } else { egui::Visuals::dark() };
    let purple = egui::Color32::from_rgb(124, 58, 237);
    if !light {
        v.panel_fill = egui::Color32::from_rgb(20, 21, 33);
        v.extreme_bg_color = CARD;
        v.faint_bg_color = egui::Color32::from_rgb(48, 50, 74); // table stripes
        v.widgets.inactive.fg_stroke.color = egui::Color32::WHITE;
    }
    v.selection.bg_fill = accent;
    if !light {
        v.widgets.inactive.weak_bg_fill = purple; // buttons
        v.widgets.inactive.bg_fill = purple; // radio circles
    }
    v.widgets.hovered.weak_bg_fill = accent;
    v.widgets.hovered.bg_fill = accent;
    ctx.set_visuals(v);
    ctx.set_zoom_factor(zoom);
    ctx.style_mut(|s| {
        s.spacing.button_padding = egui::vec2(16.0, 8.0);
        s.spacing.item_spacing = egui::vec2(10.0, 10.0);
    });
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        // Files dragged onto the window
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        let mut changed = false;
        if !dropped.is_empty() {
            match self.tab {
                Tab::MergePdf => {
                    self.pdf_files.extend(dropped.into_iter().filter(|p| {
                        p.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("pdf")).unwrap_or(false)
                    }));
                }
                Tab::ShrinkPdf => {
                    if let Some(p) = dropped.into_iter().find(|p| {
                        p.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("pdf")).unwrap_or(false)
                    }) {
                        self.shrink_file = Some(p);
                        self.status.clear();
                    }
                }
                _ => {
                    self.files.extend(dropped);
                    changed = true;
                }
            }
        }

        // Left sidebar navigation
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .default_width(150.0)
            .show(ctx, |ui| {
                ui.add_space(12.0);
                let logo = self.logo(ctx);
                ui.vertical_centered(|ui| {
                    ui.add(egui::Image::new((logo, egui::vec2(80.0, 80.0))).rounding(16.0));
                });
                ui.add_space(8.0);
                ui.vertical_centered_justified(|ui| {
                    ui.selectable_value(&mut self.tab, Tab::Home, "🏠 Home");
                    ui.selectable_value(&mut self.tab, Tab::MergePdf, "📎 Merge PDFs");
                    ui.selectable_value(&mut self.tab, Tab::ShrinkPdf, "🗜 Shrink PDF");
                    ui.separator();
                    ui.selectable_value(&mut self.tab, Tab::Settings, "⚙ Settings");
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::both().show(ui, |ui| {
                banner(ui, &self.title, self.accent);
                ui.add_space(8.0);
                match self.tab {
                    Tab::Settings => { self.settings(ui); return; }
                    Tab::MergePdf => { self.ui_merge_pdf(ui); return; }
                    Tab::ShrinkPdf => { self.ui_shrink_pdf(ui); return; }
                    Tab::Home => {}
                }
                ui.label("Add files or drag them into this window.");
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let add = egui::Button::new(egui::RichText::new("➕ Add files").strong().color(text_on(self.buttons[0]))).fill(self.buttons[0]);
                    if ui.add(add).clicked() {
                        if let Some(picked) = rfd::FileDialog::new().pick_files() {
                            self.files.extend(picked);
                            changed = true;
                        }
                    }
                    if ui.button("Clear").clicked() {
                        self.files.clear();
                        changed = true;
                    }
                });
                card(ui).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if self.files.is_empty() {
                        ui.label("📂 No files yet. Drop them here!");
                    }
                    for file in &self.files {
                        ui.colored_label(if self.light { PINK } else { LIME }, format!("📄 {}", file.file_name().unwrap_or_default().to_string_lossy()));
                    }
                });

                egui::Grid::new("preview").striped(true).min_col_width(100.0).show(ui, |ui| {
                    if self.table.rows.is_empty() { return; }
                    ui.label(egui::RichText::new("Name").strong().color(self.accent));
                    for c in &self.table.columns { ui.label(egui::RichText::new(c).strong().color(self.accent)); }
                    ui.end_row();
                    for (name, values) in &self.table.rows {
                        ui.label(name);
                        for v in values { ui.label(v); }
                        ui.end_row();
                    }
                });
                for note in &self.table.notes {
                    ui.colored_label(egui::Color32::from_rgb(200, 120, 0), note);
                }
                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    ui.label("Save as:");
                    ui.radio_value(&mut self.format, Format::Pdf, "PDF");
                    ui.radio_value(&mut self.format, Format::Excel, "Excel");
                    ui.radio_value(&mut self.format, Format::Csv, "CSV");
                });
                let ready = !self.table.rows.is_empty();
                let look = egui::Button::new(egui::RichText::new("👁 Preview file").size(20.0).strong().color(text_on(self.buttons[1]))).fill(self.buttons[1]);
                if ui.add_enabled(ready, look).clicked() {
                    self.preview();
                }
                if ui.add_enabled(ready, egui::Button::new(egui::RichText::new("💾 Save merged file").size(20.0).strong().color(text_on(self.buttons[2]))).fill(self.buttons[2])).clicked() {
                    self.save();
                }
                ui.label(&self.status);
            });
        });

        if changed {
            self.loose = false; // ask again when the files change
            self.merge();
        }

        if self.ask {
            egui::Window::new("⚠ The output may be wrong")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label("These files are not in the proper layout:");
                    for file in &self.table.unsure {
                        let name = Path::new(file).file_name().unwrap_or_default().to_string_lossy();
                        ui.label(format!("• {name}"));
                    }
                    ui.label("Do you want to continue? Check the result carefully.");
                    ui.horizontal(|ui| {
                        if ui.button("Continue").clicked() {
                            self.loose = true;
                            self.merge();
                        }
                        if ui.button("Skip these files").clicked() {
                            self.ask = false;
                        }
                    });
                });
        }
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "Day",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_icon(app_icon()),
            ..Default::default()
        },
        Box::new(|cc| {
            let app = App::load();
            theme(&cc.egui_ctx, app.light, app.zoom, app.accent);
            Ok(Box::new(app))
        }),
    )
}
