//! In-built project Mini-Emulator runtime & Kotlin/Java interaction extractor.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};

use crate::android::manifest;

/// Actions extracted from Kotlin/Java `setOnClickListener` handlers.
#[derive(Clone, Default, Debug)]
pub struct ClickAction {
    pub toast: Option<String>,
    pub show_ids: Vec<String>,
    pub hide_ids: Vec<String>,
    pub set_texts: Vec<(String, String)>,
    pub dialog: Option<(String, String)>,
    pub target_activity: Option<String>,
}

/// Interactive Mini-Emulator state for Xia's 9:16 screen.
#[derive(Default)]
pub struct XiaRuntime {
    pub emulator_mode: bool,
    pub launcher_layout: Option<PathBuf>,
    pub current_screen: Option<PathBuf>,
    pub back_stack: Vec<PathBuf>,
    pub activity_layouts: HashMap<String, String>,

    pub edit_texts: HashMap<String, String>,
    pub seekbars: HashMap<String, f32>,
    pub switches: HashMap<String, bool>,
    pub visibility_overrides: HashMap<String, bool>,
    pub text_overrides: HashMap<String, String>,
    pub active_nav_index: usize,
    pub toast_message: Option<String>,
    pub active_dialog: Option<(String, String)>,

    pub click_actions: HashMap<String, ClickAction>,
    pub layouts_by_name: HashMap<String, PathBuf>,
    pub textures: HashMap<PathBuf, TextureHandle>,
}

impl XiaRuntime {
    /// Scans `AndroidManifest.xml`, `.kt`, `.java`, and `res/layout/*.xml` in the project.
    pub fn sync_from_project(&mut self, root: &Path) -> (usize, usize) {
        self.click_actions.clear();
        self.layouts_by_name.clear();
        self.activity_layouts.clear();
        self.reset_session();

        let mut code_files = Vec::new();
        walk_project(root, 0, &mut code_files, &mut self.layouts_by_name);

        for path in code_files {
            let class_name = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            if let Ok(src) = fs::read_to_string(&path) {
                manifest::extract_activity_layouts(&src, &class_name, &mut self.activity_layouts);
                parse_click_handlers(&src, &mut self.click_actions);
            }
        }

        let launcher = manifest::find_launcher_activity(root);
        self.launcher_layout = launcher
            .as_deref()
            .and_then(|act| self.activity_layouts.get(act))
            .and_then(|lay| self.layouts_by_name.get(lay))
            .cloned()
            .or_else(|| self.layouts_by_name.get("activity_main").cloned())
            .or_else(|| self.layouts_by_name.values().next().cloned());

        if self.emulator_mode {
            self.current_screen = self.launcher_layout.clone();
        }
        (self.click_actions.len(), self.layouts_by_name.len())
    }

    /// Resets transient runtime state and boots from the project's launcher screen.
    pub fn boot_emulator(&mut self, logs: &mut Vec<String>) {
        self.reset_session();
        self.emulator_mode = true;
        self.current_screen = self.launcher_layout.clone();
        if let Some(p) = &self.current_screen {
            let name = p.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
            logs.push(format!("Mini-Emulator booted: {name}"));
        } else {
            logs.push("Mini-Emulator: open an Android project folder first.".to_string());
        }
    }

    pub fn reset_session(&mut self) {
        self.back_stack.clear();
        self.visibility_overrides.clear();
        self.text_overrides.clear();
        self.toast_message = None;
        self.active_dialog = None;
    }

    pub fn go_back(&mut self, logs: &mut Vec<String>) {
        self.active_dialog = None;
        if let Some(prev) = self.back_stack.pop() {
            let name = prev
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.current_screen = Some(prev);
            logs.push(format!("Back -> {name}"));
        } else {
            logs.push("At root screen.".to_string());
        }
    }

    pub fn go_home(&mut self, logs: &mut Vec<String>) {
        self.reset_session();
        self.current_screen = self.launcher_layout.clone();
        logs.push("Returned to launcher screen.".to_string());
    }

    /// Executes any extracted click handler for `view_id` (`@+id/foo` -> `foo`).
    pub fn trigger_click(&mut self, view_id: &str, logs: &mut Vec<String>) {
        let short_id = strip_id(view_id);
        let Some(action) = self.click_actions.get(short_id).cloned() else {
            logs.push(format!("Tap: @{short_id}"));
            return;
        };

        for id in &action.show_ids {
            self.visibility_overrides.insert(id.clone(), true);
        }
        for id in &action.hide_ids {
            self.visibility_overrides.insert(id.clone(), false);
        }
        for (id, txt) in &action.set_texts {
            self.text_overrides.insert(id.clone(), txt.clone());
        }
        if let Some(dlg) = &action.dialog {
            self.active_dialog = Some(dlg.clone());
        }
        if let Some(msg) = &action.toast {
            self.toast_message = Some(msg.clone());
            logs.push(format!("Toast: \"{msg}\""));
        } else {
            logs.push(format!("Tap @{short_id} -> action applied"));
        }

        if let Some(act_name) = &action.target_activity {
            if let Some(layout_name) = self.activity_layouts.get(act_name) {
                if let Some(next_path) = self.layouts_by_name.get(layout_name).cloned() {
                    if let Some(curr) = self.current_screen.take() {
                        self.back_stack.push(curr);
                    }
                    self.current_screen = Some(next_path);
                    logs.push(format!("Navigate -> {act_name} ({layout_name}.xml)"));
                }
            }
        }
    }

    /// Loads and caches a PNG/JPG drawable as an `egui::TextureHandle`.
    pub fn get_or_load_texture(&mut self, ctx: &egui::Context, path: &Path) -> Option<TextureHandle> {
        if let Some(handle) = self.textures.get(path) {
            return Some(handle.clone());
        }
        let img = image::open(path).ok()?.to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let color_image = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        let handle = ctx.load_texture(
            path.to_string_lossy(),
            color_image,
            TextureOptions::LINEAR,
        );
        self.textures.insert(path.to_path_buf(), handle.clone());
        Some(handle)
    }
}

pub fn strip_id(raw: &str) -> &str {
    raw.trim()
        .strip_prefix("@+id/")
        .or_else(|| raw.trim().strip_prefix("@id/"))
        .unwrap_or(raw.trim())
}

fn walk_project(
    dir: &Path,
    depth: usize,
    code_files: &mut Vec<PathBuf>,
    layouts: &mut HashMap<String, PathBuf>,
) {
    if depth > 7 || !dir.is_dir() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let dir_name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
    for entry in entries.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "build" || name == "target" {
            continue;
        }
        if p.is_dir() {
            walk_project(&p, depth + 1, code_files, layouts);
            continue;
        }
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if dir_name.starts_with("layout") && ext == "xml" {
            if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                layouts.insert(stem.to_string(), p);
            }
        } else if matches!(ext, "kt" | "java") {
            code_files.push(p);
        }
    }
}

fn parse_click_handlers(src: &str, out: &mut HashMap<String, ClickAction>) {
    let mut rest = src;
    while let Some(idx) = rest.find(".setOnClickListener") {
        let before = &rest[..idx];
        let view_id = before
            .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
            .find(|s| !s.is_empty())
            .unwrap_or("")
            .to_string();

        let after = &rest[idx..];
        let body = extract_brace_block(after).unwrap_or("");
        if !view_id.is_empty() && !body.is_empty() {
            let mut act = ClickAction::default();
            if let Some(t_idx) = body.find("Toast.makeText") {
                act.toast = extract_quoted_after(&body[t_idx..]);
            }
            if body.contains("AlertDialog") {
                let title = body
                    .find(".setTitle")
                    .and_then(|i| extract_quoted_after(&body[i..]))
                    .unwrap_or_else(|| "Alert".to_string());
                let msg = body
                    .find(".setMessage")
                    .and_then(|i| extract_quoted_after(&body[i..]))
                    .unwrap_or_else(|| "Action triggered.".to_string());
                act.dialog = Some((title, msg));
            }
            if let Some(i_idx) = body.find("Intent(") {
                let slice = &body[i_idx..];
                if let Some(cls) = slice.find("::class").or_else(|| slice.find(".class")) {
                    let target: String = slice[..cls]
                        .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
                        .next()
                        .unwrap_or("")
                        .to_string();
                    if !target.is_empty() {
                        act.target_activity = Some(target);
                    }
                }
            }
            for line in body.lines() {
                if line.contains(".visibility") && line.contains("VISIBLE") {
                    if let Some(target) = first_view_ref(line) {
                        act.show_ids.push(target);
                    }
                } else if line.contains(".visibility") && line.contains("GONE") {
                    if let Some(target) = first_view_ref(line) {
                        act.hide_ids.push(target);
                    }
                } else if (line.contains(".text =") || line.contains(".setText("))
                    && !line.trim_start().starts_with("//")
                {
                    if let (Some(target), Some(val)) =
                        (first_view_ref(line), extract_quoted_after(line))
                    {
                        act.set_texts.push((target, val));
                    }
                }
            }
            out.insert(view_id, act);
        }
        rest = &rest[idx + ".setOnClickListener".len()..];
    }
}

fn first_view_ref(line: &str) -> Option<String> {
    line.split('.')
        .map(str::trim)
        .find(|p| !p.is_empty() && *p != "binding" && p.chars().all(|c| c.is_alphanumeric() || c == '_'))
        .map(str::to_string)
}

fn extract_quoted_after(s: &str) -> Option<String> {
    let q1 = s.find('"')?;
    let rest = &s[q1 + 1..];
    let q2 = rest.find('"')?;
    Some(rest[..q2].to_string())
}

fn extract_brace_block(s: &str) -> Option<&str> {
    let open = s.find('{')?;
    let mut depth = 0usize;
    for (i, ch) in s[open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&s[open + 1..open + i]);
                }
            }
            _ => {}
        }
    }
    None
}
