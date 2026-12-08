//! VS Code / Antigravity-style XML editor helpers: syntax highlighting, line numbers, and formatting.

use eframe::egui::{self, Color32, FontId, RichText, TextFormat};

/// Builds a syntax-highlighted `LayoutJob` for Android XML in light mode.
pub fn highlight_xml(text: &str, wrap_width: f32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = wrap_width;

    let font = FontId::monospace(13.0);
    let default_fmt = TextFormat::simple(font.clone(), Color32::from_rgb(31, 41, 55));
    let tag_fmt = TextFormat::simple(font.clone(), Color32::from_rgb(13, 110, 253));
    let attr_fmt = TextFormat::simple(font.clone(), Color32::from_rgb(147, 51, 234));
    let str_fmt = TextFormat::simple(font.clone(), Color32::from_rgb(22, 130, 62));
    let comment_fmt = TextFormat::simple(font, Color32::from_rgb(148, 163, 184));

    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if text[i..].starts_with("<!--") {
            let end = text[i..].find("-->").map(|p| i + p + 3).unwrap_or(bytes.len());
            job.append(&text[i..end], 0.0, comment_fmt.clone());
            i = end;
        } else if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < bytes.len() && bytes[i] != b'"' {
                i += 1;
            }
            if i < bytes.len() {
                i += 1;
            }
            job.append(&text[start..i], 0.0, str_fmt.clone());
        } else if bytes[i] == b'<' {
            let start = i;
            i += 1;
            if i < bytes.len() && bytes[i] == b'/' {
                i += 1;
            }
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'_' | b'-' | b'.'))
            {
                i += 1;
            }
            job.append(&text[start..i], 0.0, tag_fmt.clone());
        } else if bytes[i] == b'>' || text[i..].starts_with("/>") {
            let len = if text[i..].starts_with("/>") { 2 } else { 1 };
            job.append(&text[i..i + len], 0.0, tag_fmt.clone());
            i += len;
        } else if bytes[i].is_ascii_alphabetic() {
            let start = i;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'_' | b'-' | b':'))
            {
                i += 1;
            }
            let fmt = if i < bytes.len() && bytes[i] == b'=' {
                attr_fmt.clone()
            } else {
                default_fmt.clone()
            };
            job.append(&text[start..i], 0.0, fmt);
        } else {
            let ch_len = text[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            job.append(&text[i..i + ch_len], 0.0, default_fmt.clone());
            i += ch_len;
        }
    }

    job
}

/// Renders a line-number gutter with red error and yellow unsaved-change indicators.
pub fn render_line_gutter(
    ui: &mut egui::Ui,
    line_count: usize,
    has_error: bool,
    is_dirty: bool,
) {
    let lines = line_count.max(1);
    ui.vertical(|ui| {
        ui.set_min_width(34.0);
        for idx in 1..=lines {
            let color = if has_error && idx == lines {
                Color32::from_rgb(220, 38, 38)
            } else if is_dirty {
                Color32::from_rgb(202, 138, 4)
            } else {
                Color32::from_rgb(148, 163, 184)
            };
            ui.label(
                RichText::new(format!("{idx:>3}"))
                    .monospace()
                    .size(13.0)
                    .color(color),
            );
        }
    });
}

/// Renders a VS Code-style minimap strip on the right edge of the editor.
pub fn render_minimap(ui: &mut egui::Ui, text: &str) {
    let width = 56.0;
    let height = ui.available_height().max(260.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let painter = ui.painter_at(rect);

    painter.rect_filled(rect, 0.0, Color32::from_rgb(250, 250, 252));
    painter.line_segment(
        [rect.left_top(), rect.left_bottom()],
        egui::Stroke::new(1.0_f32, Color32::from_rgb(229, 231, 235)),
    );

    let max_lines = ((height - 8.0) / 3.0).max(1.0) as usize;
    for (idx, line) in text.lines().take(max_lines).enumerate() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let indent = ((line.len() - trimmed.len()) as f32 * 0.8).min(18.0);
        let bar_len = (trimmed.len() as f32 * 0.9).clamp(4.0, width - indent - 6.0);
        let y = rect.top() + 6.0 + (idx as f32 * 3.0);

        let color = if trimmed.starts_with('<') {
            Color32::from_rgba_unmultiplied(37, 99, 235, 160)
        } else if trimmed.starts_with("<!--") || trimmed.starts_with("//") {
            Color32::from_rgba_unmultiplied(22, 163, 74, 150)
        } else if trimmed.contains('=') {
            Color32::from_rgba_unmultiplied(147, 51, 234, 130)
        } else {
            Color32::from_rgba_unmultiplied(100, 116, 139, 120)
        };

        painter.line_segment(
            [
                egui::pos2(rect.left() + 4.0 + indent, y),
                egui::pos2(rect.left() + 4.0 + indent + bar_len, y),
            ],
            egui::Stroke::new(1.8_f32, color),
        );
    }
}
