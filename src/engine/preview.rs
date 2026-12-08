//! In-built interactive Android layout & widget renderer for Xia's 9:16 screen.

use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, Pos2, RichText, Stroke};

use crate::android::resources::{DrawableInfo, ProjectResources};
use crate::android::xml_parser::XmlNode;
use crate::engine::runtime::{strip_id, XiaRuntime};

/// Parses `#RRGGBB` or `#AARRGGBB` color strings into `Color32`.
pub fn parse_hex_color(raw: &str) -> Option<Color32> {
    let hex = raw.trim().strip_prefix('#')?;
    match hex.len() {
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(Color32::from_rgb(r, g, b))
        }
        8 => {
            let a = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let r = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let g = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let b = u8::from_str_radix(&hex[6..8], 16).ok()?;
            Some(Color32::from_rgba_unmultiplied(r, g, b, a))
        }
        _ => None,
    }
}

/// Parses dimension strings like `"16dp"` or `"20sp"` into logical pixels.
pub fn parse_dp(raw: Option<&str>, default: f32) -> f32 {
    let Some(val) = raw else {
        return default;
    };
    let trimmed = val
        .trim()
        .trim_end_matches("dp")
        .trim_end_matches("sp")
        .trim_end_matches("px");
    trimmed.parse::<f32>().unwrap_or(default)
}

/// Renders an [`XmlNode`] subtree inside an interactive 9:16 Android device viewport.
pub fn render_phone_preview(
    ui: &mut egui::Ui,
    root: &XmlNode,
    res: &ProjectResources,
    runtime: &mut XiaRuntime,
    phone_width: f32,
    logs: &mut Vec<String>,
) {
    let bg = root
        .attr("background")
        .map(|v| res.resolve_color(v))
        .and_then(parse_hex_color)
        .unwrap_or(Color32::WHITE);

    let phone_height = (phone_width * 16.0_f32 / 9.0_f32).round();
    let shell = Frame::new()
        .fill(bg)
        .stroke(Stroke::new(3.0_f32, Color32::from_rgb(71, 85, 105)))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::same(0));

    ui.vertical_centered(|ui| {
        ui.set_max_width(phone_width);
        let resp = shell.show(ui, |ui| {
            ui.set_width(phone_width);
            ui.set_min_height(phone_height);

            // Top Android status bar
            Frame::new()
                .fill(Color32::from_rgba_unmultiplied(15, 23, 42, 210))
                .inner_margin(Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("09:15").size(11.0).color(Color32::WHITE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new("9:16 Live")
                                    .size(11.0)
                                    .color(Color32::from_rgb(148, 163, 184)),
                            );
                        });
                    });
                });

            let content_h = if runtime.emulator_mode {
                phone_height - 64.0
            } else {
                phone_height - 28.0
            };
            egui::ScrollArea::vertical()
                .max_height(content_h)
                .show(ui, |ui| {
                    render_node(ui, root, res, runtime, logs, 0);
                });

            if runtime.emulator_mode {
                Frame::new()
                    .fill(Color32::from_rgb(15, 23, 42))
                    .inner_margin(Margin::symmetric(14, 7))
                    .show(ui, |ui| {
                        ui.set_width(phone_width - 28.0);
                        ui.horizontal(|ui| {
                            let btn_w = (phone_width - 48.0) / 3.0;
                            if ui
                                .add_sized(
                                    [btn_w, 20.0],
                                    egui::Button::new(
                                        RichText::new("< Back").size(11.0).color(Color32::WHITE),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                runtime.go_back(logs);
                            }
                            if ui
                                .add_sized(
                                    [btn_w, 20.0],
                                    egui::Button::new(
                                        RichText::new("Home").size(11.0).color(Color32::WHITE),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                runtime.go_home(logs);
                            }
                            if ui
                                .add_sized(
                                    [btn_w, 20.0],
                                    egui::Button::new(
                                        RichText::new("Restart")
                                            .size(11.0)
                                            .color(Color32::from_rgb(56, 189, 248)),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                runtime.boot_emulator(logs);
                            }
                        });
                    });
            }
        });

        // Floating AlertDialog modal overlay
        if let Some((title, message)) = runtime.active_dialog.clone() {
            let rect = resp.response.rect;
            let box_rect =
                egui::Rect::from_center_size(rect.center(), egui::vec2(phone_width - 44.0, 126.0));
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(18),
                Color32::from_rgba_unmultiplied(0, 0, 0, 130),
            );
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(box_rect), |ui| {
                Frame::new()
                    .fill(Color32::WHITE)
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::same(14))
                    .show(ui, |ui| {
                        ui.set_min_size(box_rect.size() - egui::vec2(28.0, 28.0));
                        ui.label(
                            RichText::new(title)
                                .strong()
                                .size(14.0)
                                .color(Color32::from_rgb(17, 24, 39)),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(message)
                                .size(12.0)
                                .color(Color32::from_rgb(75, 85, 99)),
                        );
                        ui.add_space(10.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("OK").clicked() {
                                runtime.active_dialog = None;
                            }
                        });
                    });
            });
        }

        // Floating Android Toast overlay
        if let Some(toast) = runtime.toast_message.clone() {
            let rect = resp.response.rect;
            let toast_pos = Pos2::new(rect.center().x, rect.bottom() - 44.0);
            let painter = ui.painter();
            let text_galley = painter.layout_no_wrap(
                toast,
                egui::FontId::proportional(11.5),
                Color32::WHITE,
            );
            let pill = egui::Rect::from_center_size(
                toast_pos,
                text_galley.size() + egui::vec2(22.0, 12.0),
            );
            painter.rect_filled(
                pill,
                CornerRadius::same(14),
                Color32::from_rgba_unmultiplied(15, 23, 42, 235),
            );
            painter.galley(
                pill.min + egui::vec2(11.0, 6.0),
                text_galley,
                Color32::WHITE,
            );
        }
    });
}

fn is_node_visible(node: &XmlNode, runtime: &XiaRuntime) -> bool {
    if let Some(id) = node.attr("id") {
        if let Some(vis) = runtime.visibility_overrides.get(strip_id(id)) {
            return *vis;
        }
    }
    !matches!(node.attr("visibility"), Some("gone" | "invisible"))
}

fn render_node(
    ui: &mut egui::Ui,
    node: &XmlNode,
    res: &ProjectResources,
    runtime: &mut XiaRuntime,
    logs: &mut Vec<String>,
    depth: usize,
) {
    if !is_node_visible(node, runtime) {
        return;
    }

    let pad = parse_dp(node.attr("padding"), 0.0).clamp(0.0, 48.0) as i8;
    let margin_bottom = parse_dp(node.attr("marginBottom"), 4.0).clamp(0.0, 40.0);
    let bg_raw = node.attr("background");
    let bg_drawable = bg_raw.and_then(|v| res.resolve_drawable(v));
    let bg = bg_raw
        .map(|v| res.resolve_color(v))
        .and_then(parse_hex_color);
    let border_stroke = bg_drawable
        .and_then(|d| d.stroke_color.as_deref())
        .map(|c| res.resolve_color(c))
        .and_then(parse_hex_color)
        .map(|c| Stroke::new(1.0_f32, c))
        .unwrap_or(Stroke::NONE);
    let radius = bg_drawable
        .and_then(|d| d.corner_radius)
        .unwrap_or(8.0)
        .clamp(0.0, 28.0) as u8;
    let match_parent_w = node.attr("layout_width") == Some("match_parent");

    match node.tag.as_str() {
        "LinearLayout" => {
            let is_horizontal = node.attr("orientation") == Some("horizontal");
            Frame::new()
                .fill(bg.unwrap_or(Color32::TRANSPARENT))
                .stroke(border_stroke)
                .corner_radius(CornerRadius::same(radius))
                .inner_margin(Margin::same(pad))
                .show(ui, |ui| {
                    if match_parent_w {
                        ui.set_min_width(ui.available_width());
                    }
                    if is_horizontal {
                        render_horizontal_linear(ui, &node.children, res, runtime, logs, depth);
                    } else {
                        ui.vertical(|ui| {
                            for child in &node.children {
                                render_node(ui, child, res, runtime, logs, depth + 1);
                            }
                        });
                    }
                });
        }
        "RelativeLayout" => {
            Frame::new()
                .fill(bg.unwrap_or(Color32::TRANSPARENT))
                .stroke(border_stroke)
                .corner_radius(CornerRadius::same(radius))
                .inner_margin(Margin::same(pad))
                .show(ui, |ui| {
                    if match_parent_w {
                        ui.set_min_width(ui.available_width());
                    }
                    render_relative(ui, &node.children, res, runtime, logs, depth);
                });
        }
        "FrameLayout"
        | "ConstraintLayout"
        | "androidx.constraintlayout.widget.ConstraintLayout"
        | "androidx.swiperefreshlayout.widget.SwipeRefreshLayout"
        | "androidx.coordinatorlayout.widget.CoordinatorLayout" => {
            Frame::new()
                .fill(bg.unwrap_or(Color32::TRANSPARENT))
                .stroke(border_stroke)
                .corner_radius(CornerRadius::same(radius))
                .inner_margin(Margin::same(pad))
                .show(ui, |ui| {
                    if match_parent_w {
                        ui.set_min_width(ui.available_width());
                    }
                    ui.vertical(|ui| {
                        for child in &node.children {
                            render_node(ui, child, res, runtime, logs, depth + 1);
                        }
                    });
                });
        }
        "ScrollView" | "NestedScrollView" | "androidx.core.widget.NestedScrollView" => {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for child in &node.children {
                    render_node(ui, child, res, runtime, logs, depth + 1);
                }
            });
        }
        "HorizontalScrollView" => {
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    for child in &node.children {
                        render_node(ui, child, res, runtime, logs, depth + 1);
                    }
                });
            });
        }
        "CardView"
        | "androidx.cardview.widget.CardView"
        | "com.google.android.material.card.MaterialCardView" => {
            let card_bg = bg.unwrap_or(Color32::WHITE);
            Frame::new()
                .fill(card_bg)
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(226, 232, 240)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::same(pad.max(10)))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    for child in &node.children {
                        render_node(ui, child, res, runtime, logs, depth + 1);
                    }
                });
        }
        "TextView" => {
            let raw_text = node.attr("text").unwrap_or("TextView");
            let text = node
                .attr("id")
                .and_then(|id| runtime.text_overrides.get(strip_id(id)))
                .cloned()
                .unwrap_or_else(|| res.resolve_string(raw_text));
            let size = parse_dp(node.attr("textSize"), 13.5).clamp(10.0, 36.0);
            let color = node
                .attr("textColor")
                .map(|v| res.resolve_color(v))
                .and_then(parse_hex_color)
                .unwrap_or_else(|| Color32::from_rgb(17, 24, 39));
            let rich = if node.attr("textStyle") == Some("bold") {
                RichText::new(&text).size(size).color(color).strong()
            } else {
                RichText::new(&text).size(size).color(color)
            };

            let clickable = node.attr("clickable") == Some("true");
            let clicked = if bg.is_some() || border_stroke != Stroke::NONE || clickable {
                let frame_resp = Frame::new()
                    .fill(bg.unwrap_or(Color32::TRANSPARENT))
                    .stroke(border_stroke)
                    .corner_radius(CornerRadius::same(radius))
                    .inner_margin(Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        if match_parent_w {
                            ui.set_min_width(ui.available_width());
                        }
                        if node.attr("gravity") == Some("center") {
                            ui.centered_and_justified(|ui| ui.label(rich));
                        } else {
                            ui.label(rich);
                        }
                    });
                clickable && frame_resp.response.interact(egui::Sense::click()).clicked()
            } else {
                ui.add(egui::Label::new(rich).sense(egui::Sense::click())).clicked()
                    && clickable
            };

            if clicked {
                if let Some(id) = node.attr("id") {
                    runtime.trigger_click(id, logs);
                } else {
                    logs.push(format!("Tap: TextView(\"{text}\")"));
                }
            }
        }
        "Button" | "com.google.android.material.button.MaterialButton" => {
            let raw_text = node.attr("text").unwrap_or("Button");
            let text = node
                .attr("id")
                .and_then(|id| runtime.text_overrides.get(strip_id(id)))
                .cloned()
                .unwrap_or_else(|| res.resolve_string(raw_text));
            let fill = bg.unwrap_or_else(|| Color32::from_rgb(53, 116, 240));
            let text_color = node
                .attr("textColor")
                .map(|v| res.resolve_color(v))
                .and_then(parse_hex_color)
                .unwrap_or(Color32::WHITE);

            let btn = egui::Button::new(RichText::new(&text).color(text_color).strong())
                .fill(fill)
                .corner_radius(CornerRadius::same(radius));

            if ui.add_sized([ui.available_width().min(280.0), 34.0], btn).clicked() {
                if let Some(id) = node.attr("id") {
                    runtime.trigger_click(id, logs);
                } else {
                    logs.push(format!("Tap: Button(\"{text}\")"));
                }
            }
        }
        "EditText" => {
            let key = node
                .attr("id")
                .map(strip_id)
                .map(str::to_string)
                .unwrap_or_else(|| format!("edit_{depth}"));
            let hint = res.resolve_string(node.attr("hint").unwrap_or("Input..."));
            let val = runtime
                .edit_texts
                .entry(key)
                .or_insert_with(|| res.resolve_string(node.attr("text").unwrap_or("")));
            let fill = bg.unwrap_or_else(|| Color32::from_rgb(248, 250, 252));

            Frame::new()
                .fill(fill)
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(203, 213, 225)))
                .corner_radius(CornerRadius::same(radius))
                .inner_margin(Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(val)
                            .frame(false)
                            .hint_text(hint)
                            .desired_width(ui.available_width()),
                    );
                });
        }
        "SeekBar" => {
            let key = node
                .attr("id")
                .map(strip_id)
                .map(str::to_string)
                .unwrap_or_else(|| format!("seek_{depth}"));
            let max = parse_dp(node.attr("max"), 100.0).max(1.0);
            let val = runtime
                .seekbars
                .entry(key)
                .or_insert_with(|| parse_dp(node.attr("progress"), 50.0));
            ui.add(egui::Slider::new(val, 0.0..=max).show_value(false));
        }
        "Switch" | "CheckBox" | "androidx.appcompat.widget.SwitchCompat" => {
            let key = node
                .attr("id")
                .map(strip_id)
                .map(str::to_string)
                .unwrap_or_else(|| format!("toggle_{depth}"));
            let label = res.resolve_string(node.attr("text").unwrap_or(""));
            let state = runtime
                .switches
                .entry(key)
                .or_insert(node.attr("checked") == Some("true"));
            ui.checkbox(state, label);
        }
        "ImageView" => {
            render_image_view(ui, node, res, runtime, bg, radius);
        }
        "View" => {
            let h = parse_dp(node.attr("layout_height"), 1.0).clamp(1.0, 24.0);
            let line_color = bg.unwrap_or_else(|| Color32::from_rgb(226, 232, 240));
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), h), egui::Sense::hover());
            ui.painter().rect_filled(rect, 0.0, line_color);
        }
        "RecyclerView" | "androidx.recyclerview.widget.RecyclerView" => {
            Frame::new()
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(203, 213, 225)))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(8))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    for i in 1..=3 {
                        ui.label(
                            RichText::new(format!("Recycler Item #{i}"))
                                .size(12.0)
                                .color(Color32::from_rgb(100, 116, 139)),
                        );
                    }
                });
        }
        other => {
            if !node.children.is_empty() {
                Frame::new()
                    .fill(bg.unwrap_or(Color32::TRANSPARENT))
                    .inner_margin(Margin::same(pad))
                    .show(ui, |ui| {
                        for child in &node.children {
                            render_node(ui, child, res, runtime, logs, depth + 1);
                        }
                    });
            } else if other.contains("BottomNav") {
                render_bottom_nav(ui, node, res, runtime, logs);
            } else {
                let short = other.rsplit('.').next().unwrap_or(other);
                Frame::new()
                    .fill(bg.unwrap_or(Color32::TRANSPARENT))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(148, 163, 184)))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(6))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("<{short}>"))
                                .monospace()
                                .size(11.0)
                                .color(Color32::from_rgb(100, 116, 139)),
                        );
                    });
            }
        }
    }

    if margin_bottom > 0.0 {
        ui.add_space(margin_bottom);
    }
}

fn render_horizontal_linear(
    ui: &mut egui::Ui,
    children: &[XmlNode],
    res: &ProjectResources,
    runtime: &mut XiaRuntime,
    logs: &mut Vec<String>,
    depth: usize,
) {
    let visible: Vec<&XmlNode> = children
        .iter()
        .filter(|c| is_node_visible(c, runtime))
        .collect();
    if visible.is_empty() {
        return;
    }

    let total_weight: f32 = visible
        .iter()
        .map(|c| parse_dp(c.attr("layout_weight"), 0.0))
        .sum();

    if total_weight > 0.0 {
        let total_w = ui.available_width();
        ui.horizontal(|ui| {
            for child in visible {
                let w_ratio = parse_dp(child.attr("layout_weight"), 0.0);
                let slot_w = if w_ratio > 0.0 {
                    ((total_w - 16.0) * (w_ratio / total_weight)).max(40.0)
                } else {
                    parse_dp(child.attr("layout_width"), 48.0).clamp(24.0, 160.0)
                };
                ui.allocate_ui(egui::vec2(slot_w, 44.0), |ui| {
                    render_node(ui, child, res, runtime, logs, depth + 1);
                });
            }
        });
    } else {
        ui.horizontal_wrapped(|ui| {
            for child in visible {
                render_node(ui, child, res, runtime, logs, depth + 1);
            }
        });
    }
}

fn render_relative(
    ui: &mut egui::Ui,
    children: &[XmlNode],
    res: &ProjectResources,
    runtime: &mut XiaRuntime,
    logs: &mut Vec<String>,
    depth: usize,
) {
    let mut left_items = Vec::new();
    let mut right_items = Vec::new();

    for child in children {
        if !is_node_visible(child, runtime) {
            continue;
        }
        if child.attr("layout_alignParentEnd") == Some("true")
            || child.attr("layout_alignParentRight") == Some("true")
        {
            right_items.push(child);
        } else {
            left_items.push(child);
        }
    }

    if right_items.is_empty() {
        ui.vertical(|ui| {
            for child in left_items {
                render_node(ui, child, res, runtime, logs, depth + 1);
            }
        });
    } else {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                for child in left_items {
                    render_node(ui, child, res, runtime, logs, depth + 1);
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for child in right_items {
                    render_node(ui, child, res, runtime, logs, depth + 1);
                }
            });
        });
    }
}

fn render_bottom_nav(
    ui: &mut egui::Ui,
    node: &XmlNode,
    res: &ProjectResources,
    runtime: &mut XiaRuntime,
    logs: &mut Vec<String>,
) {
    let tabs = node
        .attr("app:menu")
        .or_else(|| node.attr("menu"))
        .and_then(|m| res.resolve_menu(m))
        .map(|s| s.to_vec())
        .unwrap_or_else(|| vec!["Home".into(), "Feed".into(), "Settings".into()]);

    Frame::new()
        .fill(Color32::from_rgb(248, 250, 252))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(226, 232, 240)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(8, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let per_w = (ui.available_width() / tabs.len().max(1) as f32).max(40.0);
                for (idx, title) in tabs.iter().enumerate() {
                    let active = runtime.active_nav_index == idx;
                    let text_color = if active {
                        Color32::from_rgb(53, 116, 240)
                    } else {
                        Color32::from_rgb(100, 116, 139)
                    };
                    if ui
                        .add_sized(
                            [per_w - 4.0, 26.0],
                            egui::Button::new(RichText::new(title).size(11.5).color(text_color))
                                .frame(active),
                        )
                        .clicked()
                    {
                        runtime.active_nav_index = idx;
                        logs.push(format!("BottomNav tab -> {title}"));
                    }
                }
            });
        });
}

fn render_image_view(
    ui: &mut egui::Ui,
    node: &XmlNode,
    res: &ProjectResources,
    runtime: &mut XiaRuntime,
    bg: Option<Color32>,
    radius: u8,
) {
    let w = parse_dp(node.attr("layout_width"), 24.0).clamp(16.0, 96.0);
    let h = parse_dp(node.attr("layout_height"), 24.0).clamp(16.0, 96.0);
    let src_raw = node.attr("src").or_else(|| node.attr("app:srcCompat"));

    if let Some(src) = src_raw {
        if let Some(raster_path) = res.resolve_raster(src).map(std::path::Path::to_path_buf) {
            if let Some(tex) = runtime.get_or_load_texture(ui.ctx(), &raster_path) {
                ui.add(egui::Image::new(&tex).fit_to_exact_size(egui::vec2(w, h)));
                return;
            }
        }
    }

    let drawable_info = src_raw.and_then(|s| res.resolve_drawable(s)).cloned();
    let tint = node
        .attr("tint")
        .or_else(|| node.attr("app:tint"))
        .or_else(|| {
            drawable_info
                .as_ref()
                .and_then(|d| d.tint_color.as_deref())
        })
        .map(|v| res.resolve_color(v))
        .and_then(parse_hex_color)
        .unwrap_or_else(|| Color32::from_rgb(71, 85, 105));

    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
    if let Some(fill) = bg {
        ui.painter().rect_filled(rect, CornerRadius::same(radius), fill);
    }

    if let Some(info) = drawable_info {
        if !info.vector_paths.is_empty() {
            draw_vector_drawable(ui, rect, &info, tint);
            return;
        }
    }

    ui.painter().circle_stroke(
        rect.center(),
        (w.min(h) * 0.34).max(4.0),
        Stroke::new(1.5_f32, tint),
    );
}

fn draw_vector_drawable(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    info: &DrawableInfo,
    fallback_tint: Color32,
) {
    let sx = rect.width() / info.viewport_w.max(1.0);
    let sy = rect.height() / info.viewport_h.max(1.0);
    let painter = ui.painter();

    for vp in &info.vector_paths {
        let color = vp
            .fill_color
            .as_deref()
            .and_then(parse_hex_color)
            .unwrap_or(fallback_tint);
        let stroke = Stroke::new(1.5_f32, color);

        let pts = parse_svg_points(&vp.path_data);
        for poly in pts {
            if poly.len() >= 2 {
                let mapped: Vec<Pos2> = poly
                    .into_iter()
                    .map(|(x, y)| Pos2::new(rect.left() + x * sx, rect.top() + y * sy))
                    .collect();
                painter.add(egui::Shape::line(mapped, stroke));
            }
        }
    }
}

fn parse_svg_points(data: &str) -> Vec<Vec<(f32, f32)>> {
    let mut polylines = Vec::new();
    let mut current = Vec::new();
    let mut cur = (0.0_f32, 0.0_f32);
    let mut start = (0.0_f32, 0.0_f32);

    let normalized = data.replace(',', " ");
    let mut tokens = Vec::new();
    let mut num = String::new();
    for ch in normalized.chars() {
        if ch.is_ascii_alphabetic() {
            if !num.is_empty() {
                tokens.push(std::mem::take(&mut num));
            }
            tokens.push(ch.to_string());
        } else if ch.is_whitespace() {
            if !num.is_empty() {
                tokens.push(std::mem::take(&mut num));
            }
        } else if ch == '-' && !num.is_empty() {
            tokens.push(std::mem::take(&mut num));
            num.push(ch);
        } else {
            num.push(ch);
        }
    }
    if !num.is_empty() {
        tokens.push(num);
    }

    let mut i = 0;
    let mut cmd = 'M';
    let next_f32 = |idx: &mut usize, toks: &[String]| -> Option<f32> {
        let val = toks.get(*idx)?.parse::<f32>().ok()?;
        *idx += 1;
        Some(val)
    };

    while i < tokens.len() {
        if tokens[i].len() == 1 && tokens[i].chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        {
            cmd = tokens[i].chars().next().unwrap();
            i += 1;
            if cmd == 'Z' || cmd == 'z' {
                if !current.is_empty() {
                    current.push(start);
                    polylines.push(std::mem::take(&mut current));
                }
                cur = start;
                continue;
            }
        }

        match cmd {
            'M' => {
                if let (Some(x), Some(y)) = (next_f32(&mut i, &tokens), next_f32(&mut i, &tokens)) {
                    if !current.is_empty() {
                        polylines.push(std::mem::take(&mut current));
                    }
                    cur = (x, y);
                    start = cur;
                    current.push(cur);
                    cmd = 'L';
                } else {
                    break;
                }
            }
            'm' => {
                if let (Some(dx), Some(dy)) =
                    (next_f32(&mut i, &tokens), next_f32(&mut i, &tokens))
                {
                    if !current.is_empty() {
                        polylines.push(std::mem::take(&mut current));
                    }
                    cur = (cur.0 + dx, cur.1 + dy);
                    start = cur;
                    current.push(cur);
                    cmd = 'l';
                } else {
                    break;
                }
            }
            'L' => {
                if let (Some(x), Some(y)) = (next_f32(&mut i, &tokens), next_f32(&mut i, &tokens)) {
                    cur = (x, y);
                    current.push(cur);
                } else {
                    break;
                }
            }
            'l' => {
                if let (Some(dx), Some(dy)) =
                    (next_f32(&mut i, &tokens), next_f32(&mut i, &tokens))
                {
                    cur = (cur.0 + dx, cur.1 + dy);
                    current.push(cur);
                } else {
                    break;
                }
            }
            'H' => {
                if let Some(x) = next_f32(&mut i, &tokens) {
                    cur.0 = x;
                    current.push(cur);
                } else {
                    break;
                }
            }
            'h' => {
                if let Some(dx) = next_f32(&mut i, &tokens) {
                    cur.0 += dx;
                    current.push(cur);
                } else {
                    break;
                }
            }
            'V' => {
                if let Some(y) = next_f32(&mut i, &tokens) {
                    cur.1 = y;
                    current.push(cur);
                } else {
                    break;
                }
            }
            'v' => {
                if let Some(dy) = next_f32(&mut i, &tokens) {
                    cur.1 += dy;
                    current.push(cur);
                } else {
                    break;
                }
            }
            _ => {
                if next_f32(&mut i, &tokens).is_none() {
                    i += 1;
                }
            }
        }
    }

    if !current.is_empty() {
        polylines.push(current);
    }
    polylines
}
