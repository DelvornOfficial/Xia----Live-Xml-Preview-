//! Xia — Lightweight Android XML previewer, fast compiler, and future app protector.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod android;
mod engine;
mod ui;

use std::fs;
use std::path::PathBuf;

use android::resources::{self, ProjectResources};
use android::xml_parser;
use eframe::egui::{self, Color32, RichText};
use engine::preview;
use engine::runtime::XiaRuntime;
use ui::editor;
use ui::explorer::{self, TreeNode};

#[derive(Clone, Copy, PartialEq, Eq)]
enum DevicePreset {
    Compact,
    Pixel7,
}

impl DevicePreset {
    fn width(self) -> f32 {
        match self {
            DevicePreset::Compact => 280.0,
            DevicePreset::Pixel7 => 330.0,
        }
    }

    fn label(self) -> &'static str {
        match self {
            DevicePreset::Compact => "Compact (360dp)",
            DevicePreset::Pixel7 => "Pixel 7 (412dp)",
        }
    }
}

struct XiaApp {
    active_title: String,
    active_path: Option<PathBuf>,
    editor_text: String,
    dirty: bool,
    project_tree: Option<TreeNode>,
    project_root: Option<PathBuf>,
    resources: ProjectResources,
    runtime: XiaRuntime,
    show_explorer: bool,
    show_console: bool,
    device: DevicePreset,
    logs: Vec<String>,
}

impl Default for XiaApp {
    fn default() -> Self {
        Self {
            active_title: "untitled.xml".to_string(),
            active_path: None,
            editor_text: String::new(),
            dirty: false,
            project_tree: None,
            project_root: None,
            resources: ProjectResources::default(),
            runtime: XiaRuntime::default(),
            show_explorer: true,
            show_console: true,
            device: DevicePreset::Pixel7,
            logs: vec!["Xia Studio Lite v0.1 initialized.".to_string()],
        }
    }
}

impl XiaApp {
    fn push_log(&mut self, msg: impl Into<String>) {
        self.logs.push(msg.into());
        if self.logs.len() > 50 {
            self.logs.remove(0);
        }
    }

    fn new_file(&mut self) {
        self.active_title = "untitled.xml".to_string();
        self.active_path = None;
        self.editor_text = "<LinearLayout\n  android:orientation=\"vertical\"\n  android:background=\"#FFFFFF\"\n  android:padding=\"16dp\">\n\n  <TextView\n    android:text=\"New Layout\" />\n</LinearLayout>".to_string();
        self.dirty = true;
        self.push_log("Created new XML layout.");
    }

    fn open_file_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Android XML", &["xml"])
            .pick_file()
        {
            self.load_file_from_disk(path);
        }
    }

    fn open_folder_dialog(&mut self) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            if let Some(tree) = explorer::scan_dir(&folder, 0) {
                self.project_tree = Some(tree);
                self.project_root = Some(folder.clone());
                self.show_explorer = true;
                self.sync_resources(&folder);
                self.push_log(format!("Opened folder: {}", folder.display()));
            }
        }
    }

    fn sync_resources(&mut self, folder: &std::path::Path) {
        self.resources = resources::scan_project_resources(folder);
        let (handlers, layouts) = self.runtime.sync_from_project(folder);
        self.push_log(format!(
            "Xia Sync: {} colors, {} strings, {} drawables, {} PNGs, {} click-handlers ({} layouts).",
            self.resources.colors.len(),
            self.resources.strings.len(),
            self.resources.drawables.len(),
            self.resources.raster_images.len(),
            handlers,
            layouts
        ));
    }

    fn load_file_from_disk(&mut self, path: PathBuf) {
        match fs::read_to_string(&path) {
            Ok(content) => {
                self.active_title = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string());
                self.active_path = Some(path.clone());
                self.editor_text = content;
                self.dirty = false;
                self.push_log(format!("Opened {}", path.display()));
            }
            Err(err) => self.push_log(format!("Failed to open file: {err}")),
        }
    }

    fn save_current_file(&mut self) {
        if let Some(path) = &self.active_path {
            match fs::write(path, &self.editor_text) {
                Ok(_) => {
                    self.dirty = false;
                    self.push_log(format!("Saved {}", path.display()));
                }
                Err(err) => self.push_log(format!("Save failed: {err}")),
            }
        } else {
            self.save_as_dialog();
        }
    }

    fn save_as_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Android XML", &["xml"])
            .set_file_name(&self.active_title)
            .save_file()
        {
            match fs::write(&path, &self.editor_text) {
                Ok(_) => {
                    self.active_title = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.display().to_string());
                    self.active_path = Some(path.clone());
                    self.dirty = false;
                    self.push_log(format!("Saved as {}", path.display()));
                }
                Err(err) => self.push_log(format!("Save As failed: {err}")),
            }
        }
    }

    fn render_disk_tree(&mut self, ui: &mut egui::Ui, node: &TreeNode, depth: usize) {
        match node {
            TreeNode::Dir { name, children } => {
                egui::CollapsingHeader::new(
                    RichText::new(name)
                        .size(12.5)
                        .color(Color32::from_rgb(55, 65, 81)),
                )
                .default_open(depth == 0)
                .show(ui, |ui| {
                    for child in children {
                        self.render_disk_tree(ui, child, depth + 1);
                    }
                });
            }
            TreeNode::File { name, path } => {
                let is_active = self.active_path.as_ref() == Some(path);
                let (badge, badge_color) = file_badge(name);
                let bg = if is_active {
                    Color32::from_rgb(232, 238, 249)
                } else {
                    Color32::TRANSPARENT
                };
                let resp = egui::Frame::new()
                    .fill(bg)
                    .corner_radius(3)
                    .inner_margin(egui::Margin::symmetric(6, 3))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(badge)
                                    .monospace()
                                    .size(11.0)
                                    .strong()
                                    .color(badge_color),
                            );
                            ui.label(
                                RichText::new(name)
                                    .size(12.5)
                                    .color(Color32::from_rgb(31, 41, 55)),
                            );
                        });
                    })
                    .response
                    .interact(egui::Sense::click());
                if resp.clicked() {
                    self.load_file_from_disk(path.clone());
                }
            }
        }
    }
}

impl eframe::App for XiaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::S)) {
            self.save_current_file();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::N)) {
            self.new_file();
        }
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::O)) {
            self.open_file_dialog();
        }

        // 1. Unified Custom Titlebar + Menu Bar (Antigravity / VS Code style)
        egui::TopBottomPanel::top("xia_menubar").show(ctx, |ui| {
            ui.add_space(2.0);
            let bar_rect = ui.max_rect();
            let drag_resp = ui.interact(
                bar_rect,
                egui::Id::new("titlebar_drag"),
                egui::Sense::click_and_drag(),
            );
            if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if drag_resp.double_clicked() {
                let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
            }

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("X")
                        .strong()
                        .color(Color32::from_rgb(53, 116, 240)),
                );

                ui.visuals_mut().button_frame = false;
                ui.menu_button("File", |ui| {
                    ui.set_min_width(220.0);
                    if menu_item(ui, "New XML", "Ctrl+N") {
                        self.new_file();
                        ui.close_menu();
                    }
                    ui.separator();
                    if menu_item(ui, "Open File...", "Ctrl+O") {
                        self.open_file_dialog();
                        ui.close_menu();
                    }
                    if menu_item(ui, "Open Folder...", "") {
                        self.open_folder_dialog();
                        ui.close_menu();
                    }
                    ui.separator();
                    if menu_item(ui, "Save", "Ctrl+S") {
                        self.save_current_file();
                        ui.close_menu();
                    }
                    if menu_item(ui, "Save As...", "Ctrl+Shift+S") {
                        self.save_as_dialog();
                        ui.close_menu();
                    }
                    ui.separator();
                    if menu_item(ui, "Close Folder", "") {
                        self.project_tree = None;
                        ui.close_menu();
                    }
                    if menu_item(ui, "Exit", "Alt+F4") {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                ui.menu_button("View", |ui| {
                    ui.checkbox(&mut self.show_explorer, "Project Explorer");
                    ui.checkbox(&mut self.show_console, "Output Console");
                });
                ui.visuals_mut().button_frame = true;

                ui.separator();
                if ui.small_button("Save").clicked() {
                    self.save_current_file();
                }
                if let Some(root) = self.project_root.clone() {
                    if ui.small_button("Sync").clicked() {
                        self.sync_resources(&root);
                    }
                    let emu_label = if self.runtime.emulator_mode {
                        "Stop Emulator"
                    } else {
                        "Run Mini-Emulator"
                    };
                    if ui
                        .add(
                            egui::Button::new(RichText::new(emu_label).color(Color32::WHITE))
                                .fill(if self.runtime.emulator_mode {
                                    Color32::from_rgb(22, 163, 74)
                                } else {
                                    Color32::from_rgb(53, 116, 240)
                                }),
                        )
                        .clicked()
                    {
                        if self.runtime.emulator_mode {
                            self.runtime.emulator_mode = false;
                            self.push_log("Switched back to XML Preview mode.");
                        } else {
                            let mut boot_logs = Vec::new();
                            self.runtime.boot_emulator(&mut boot_logs);
                            for l in boot_logs {
                                self.push_log(l);
                            }
                        }
                    }
                }

                egui::ComboBox::from_id_salt("device_preset")
                    .selected_text(self.device.label())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.device,
                            DevicePreset::Compact,
                            DevicePreset::Compact.label(),
                        );
                        ui.selectable_value(
                            &mut self.device,
                            DevicePreset::Pixel7,
                            DevicePreset::Pixel7.label(),
                        );
                    });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    draw_window_controls(ui, ctx);
                });
            });
            // Centered title text
            let title_pos = bar_rect.center();
            ui.painter().text(
                title_pos,
                egui::Align2::CENTER_CENTER,
                "Xia Studio Lite",
                egui::FontId::proportional(12.5),
                Color32::from_rgb(107, 114, 128),
            );
            ui.add_space(2.0);
        });

        // 2. Bottom Compiler Console
        if self.show_console {
            egui::TopBottomPanel::bottom("xia_console")
                .resizable(true)
                .default_height(110.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Xia Compiler Output").strong().size(12.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Clear").clicked() {
                                self.logs.clear();
                            }
                        });
                    });
                    ui.separator();
                    egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                        for line in &self.logs {
                            ui.label(RichText::new(line).monospace().size(12.0));
                        }
                    });
                });
        }

        // 3. Far-Left Activity Bar (Android Studio / VS Code style icon rail)
        egui::SidePanel::left("xia_activity_bar")
            .resizable(false)
            .exact_width(42.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                ui.vertical_centered(|ui| {
                    if ui
                        .selectable_label(self.show_explorer, RichText::new("📁").size(18.0))
                        .on_hover_text("Project Explorer")
                        .clicked()
                    {
                        self.show_explorer = !self.show_explorer;
                    }
                    ui.add_space(8.0);
                    if ui
                        .selectable_label(self.show_console, RichText::new("💻").size(16.0))
                        .on_hover_text("Toggle Console")
                        .clicked()
                    {
                        self.show_console = !self.show_console;
                    }
                });
            });

        // 4. Collapsible Project Explorer
        if self.show_explorer {
            egui::SidePanel::left("xia_explorer")
                .default_width(210.0)
                .show(ctx, |ui| {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("PROJECT").strong().size(11.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Open Folder").clicked() {
                                self.open_folder_dialog();
                            }
                        });
                    });
                    ui.separator();

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        if let Some(tree) = self.project_tree.clone() {
                            self.render_disk_tree(ui, &tree, 0);
                        } else {
                            ui.label(
                                RichText::new("No folder opened.\nUse File -> Open Folder...")
                                    .size(12.0)
                                    .color(Color32::GRAY),
                            );
                        }
                    });
                });
        }

        // 5. Right Panel: Live Phone Preview / Project Mini-Emulator
        egui::SidePanel::right("xia_preview")
            .default_width(370.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                let emu_xml = if self.runtime.emulator_mode {
                    self.runtime
                        .current_screen
                        .as_ref()
                        .and_then(|p| {
                            if self.active_path.as_ref() == Some(p) {
                                Some(self.editor_text.clone())
                            } else {
                                fs::read_to_string(p).ok()
                            }
                        })
                } else {
                    None
                };
                let active_xml = emu_xml.as_deref().unwrap_or(&self.editor_text);
                let parsed = xml_parser::parse_xml(active_xml);

                ui.horizontal(|ui| {
                    let mode_title = if self.runtime.emulator_mode {
                        let screen_name = self
                            .runtime
                            .current_screen
                            .as_ref()
                            .and_then(|p| p.file_name())
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "NONE".into());
                        format!("MINI-EMULATOR ({screen_name})")
                    } else {
                        "LIVE XML PREVIEW".to_string()
                    };
                    ui.label(RichText::new(mode_title).strong().size(11.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if active_xml.trim().is_empty() {
                            ui.label(
                                RichText::new("Empty")
                                    .monospace()
                                    .size(11.0)
                                    .color(Color32::GRAY),
                            );
                        } else {
                            match &parsed {
                                Ok(tree) => {
                                    ui.label(
                                        RichText::new(format!("{} views", tree.count_nodes()))
                                            .monospace()
                                            .size(11.0)
                                            .color(Color32::from_rgb(22, 163, 74)),
                                    );
                                }
                                Err(_) => {
                                    ui.label(
                                        RichText::new("XML Error")
                                            .monospace()
                                            .size(11.0)
                                            .color(Color32::from_rgb(220, 38, 38)),
                                    );
                                }
                            }
                        }
                    });
                });
                ui.separator();

                if active_xml.trim().is_empty() {
                    ui.label(
                        RichText::new("Open or type XML to preview.")
                            .size(12.0)
                            .color(Color32::GRAY),
                    );
                } else {
                    match parsed {
                        Ok(tree) => {
                            let mut pending_logs = Vec::new();
                            preview::render_phone_preview(
                                ui,
                                &tree,
                                &self.resources,
                                &mut self.runtime,
                                self.device.width(),
                                &mut pending_logs,
                            );
                            for msg in pending_logs {
                                self.push_log(msg);
                            }
                        }
                        Err(err) => {
                            ui.colored_label(
                                Color32::from_rgb(220, 38, 38),
                                format!("Parse error: {err}"),
                            );
                        }
                    }
                }
            });

        // 6. Center Panel: Antigravity-style XML Code Editor
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::WHITE))
            .show(ctx, |ui| {
                let has_error = !self.editor_text.trim().is_empty()
                    && xml_parser::parse_xml(&self.editor_text).is_err();

                // Tab bar
                egui::Frame::new()
                    .fill(Color32::from_rgb(243, 244, 246))
                    .inner_margin(egui::Margin::symmetric(8, 0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let tab_title = if self.dirty {
                                format!("● {}", self.active_title)
                            } else {
                                self.active_title.clone()
                            };
                            let title_color = if has_error {
                                Color32::from_rgb(220, 38, 38)
                            } else if self.dirty {
                                Color32::from_rgb(202, 138, 4)
                            } else {
                                Color32::from_rgb(17, 24, 39)
                            };
                            egui::Frame::new()
                                .fill(Color32::WHITE)
                                .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(229, 231, 235)))
                                .inner_margin(egui::Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(tab_title)
                                            .size(12.5)
                                            .color(title_color),
                                    );
                                });
                        });
                    });

                // Breadcrumb bar
                let crumb = self
                    .active_path
                    .as_ref()
                    .map(|p| p.display().to_string().replace('\\', " > "))
                    .unwrap_or_else(|| format!("Xia > {}", self.active_title));
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .inner_margin(egui::Margin::symmetric(12, 4))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(crumb)
                                .size(11.5)
                                .color(Color32::from_rgb(107, 114, 128)),
                        );
                    });
                ui.separator();

                // Borderless full-height editor + line gutter + minimap
                ui.horizontal_top(|ui| {
                    let avail_w = (ui.available_width() - 62.0).max(160.0);
                    ui.allocate_ui(egui::vec2(avail_w, ui.available_height()), |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            ui.horizontal_top(|ui| {
                                let line_count = self.editor_text.lines().count().max(1);
                                editor::render_line_gutter(ui, line_count, has_error, self.dirty);
                                ui.add_space(4.0);

                                let mut layouter = |ui: &egui::Ui, buf: &str, wrap_width: f32| {
                                    let job = editor::highlight_xml(buf, wrap_width);
                                    ui.fonts(|f| f.layout_job(job))
                                };
                                let resp = ui.add(
                                    egui::TextEdit::multiline(&mut self.editor_text)
                                        .frame(false)
                                        .code_editor()
                                        .layouter(&mut layouter)
                                        .desired_width(f32::INFINITY)
                                        .desired_rows(32),
                                );
                                if resp.changed() {
                                    self.dirty = true;
                                }
                            });
                        });
                    });
                    editor::render_minimap(ui, &self.editor_text);
                });
            });
    }
}

fn file_badge(name: &str) -> (&'static str, Color32) {
    match name.rsplit('.').next() {
        Some("xml") => ("<>", Color32::from_rgb(37, 99, 235)),
        Some("rs") => ("R", Color32::from_rgb(234, 88, 12)),
        Some("md") => ("M", Color32::from_rgb(59, 130, 246)),
        Some("json") => ("{}", Color32::from_rgb(202, 138, 4)),
        Some("toml") => ("#", Color32::from_rgb(107, 114, 128)),
        _ => ("•", Color32::from_rgb(148, 163, 184)),
    }
}

fn menu_item(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
    let resp = ui.horizontal(|ui| {
        let clicked = ui.button(label).clicked();
        if !shortcut.is_empty() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(shortcut)
                        .size(11.5)
                        .color(Color32::from_rgb(156, 163, 175)),
                );
            });
        }
        clicked
    });
    resp.inner
}

fn draw_window_controls(ui: &mut egui::Ui, ctx: &egui::Context) {
    let btn_size = egui::vec2(34.0, 24.0);
    let icon_color = Color32::from_rgb(75, 85, 99);

    // Close (X)
    let (rect, resp) = ui.allocate_exact_size(btn_size, egui::Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, 3.0, Color32::from_rgb(232, 17, 35));
    }
    let c = rect.center();
    let stroke = egui::Stroke::new(
        1.2_f32,
        if resp.hovered() {
            Color32::WHITE
        } else {
            icon_color
        },
    );
    ui.painter()
        .line_segment([c + egui::vec2(-4.5, -4.5), c + egui::vec2(4.5, 4.5)], stroke);
    ui.painter()
        .line_segment([c + egui::vec2(4.5, -4.5), c + egui::vec2(-4.5, 4.5)], stroke);
    if resp.clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    // Maximize / Restore (square)
    let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let (rect, resp) = ui.allocate_exact_size(btn_size, egui::Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, 3.0, Color32::from_rgb(229, 231, 235));
    }
    let sq = egui::Rect::from_center_size(rect.center(), egui::vec2(9.0, 9.0));
    ui.painter().rect_stroke(
        sq,
        0.0,
        egui::Stroke::new(1.2_f32, icon_color),
        egui::StrokeKind::Middle,
    );
    if resp.clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
    }

    // Minimize (line)
    let (rect, resp) = ui.allocate_exact_size(btn_size, egui::Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, 3.0, Color32::from_rgb(229, 231, 235));
    }
    let c = rect.center();
    ui.painter().line_segment(
        [c + egui::vec2(-5.0, 0.0), c + egui::vec2(5.0, 0.0)],
        egui::Stroke::new(1.2_f32, icon_color),
    );
    if resp.clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_inner_size([1160.0, 740.0])
            .with_min_inner_size([780.0, 520.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Xia Studio Lite — XML Previewer & Compiler",
        options,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::light();
            visuals.panel_fill = Color32::from_rgb(247, 248, 250);
            visuals.window_fill = Color32::WHITE;
            visuals.extreme_bg_color = Color32::WHITE;
            visuals.selection.bg_fill = Color32::from_rgb(212, 226, 255);
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::new(XiaApp::default()))
        }),
    )
}
