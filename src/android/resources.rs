//! Android project resource sync (`colors.xml`, `strings.xml`, `drawable/`, `mipmap/`, `menu/`).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// A single `<path>` inside an Android `<vector>` drawable.
#[derive(Clone, Default)]
pub struct VectorPath {
    pub path_data: String,
    pub fill_color: Option<String>,
}

/// Parsed visual properties of an Android XML drawable (`<shape>` or `<vector>`).
#[derive(Default, Clone)]
pub struct DrawableInfo {
    pub fill_color: Option<String>,
    pub stroke_color: Option<String>,
    pub corner_radius: Option<f32>,
    pub tint_color: Option<String>,
    pub viewport_w: f32,
    pub viewport_h: f32,
    pub vector_paths: Vec<VectorPath>,
}

/// Holds synced `@color/...`, `@string/...`, `@drawable/...`, raster images, and `@menu/...` data.
#[derive(Default, Clone)]
pub struct ProjectResources {
    pub colors: HashMap<String, String>,
    pub strings: HashMap<String, String>,
    pub drawables: HashMap<String, DrawableInfo>,
    pub raster_images: HashMap<String, PathBuf>,
    pub menus: HashMap<String, Vec<String>>,
}

impl ProjectResources {
    /// Resolves `@color/name` or `@drawable/name` to a color string if known.
    pub fn resolve_color<'a>(&'a self, raw: &'a str) -> &'a str {
        let trimmed = raw.trim();
        if let Some(key) = trimmed.strip_prefix("@color/") {
            self.colors.get(key).map(String::as_str).unwrap_or(raw)
        } else if let Some(key) = trimmed.strip_prefix("@drawable/") {
            if let Some(info) = self.drawables.get(key) {
                if let Some(fill) = info.fill_color.as_deref() {
                    return self.resolve_color(fill);
                }
            }
            raw
        } else {
            raw
        }
    }

    /// Returns parsed drawable metadata for `@drawable/name`.
    pub fn resolve_drawable(&self, raw: &str) -> Option<&DrawableInfo> {
        let key = raw.trim().strip_prefix("@drawable/")?;
        self.drawables.get(key)
    }

    /// Returns a raster PNG/JPG path for `@drawable/name` or `@mipmap/name`.
    pub fn resolve_raster(&self, raw: &str) -> Option<&Path> {
        let key = raw
            .trim()
            .strip_prefix("@drawable/")
            .or_else(|| raw.trim().strip_prefix("@mipmap/"))?;
        self.raster_images.get(key).map(PathBuf::as_path)
    }

    /// Returns menu item titles for `@menu/name`.
    pub fn resolve_menu(&self, raw: &str) -> Option<&[String]> {
        let key = raw.trim().strip_prefix("@menu/")?;
        self.menus.get(key).map(Vec::as_slice)
    }

    /// Resolves `@string/name` or returns the raw string with XML entities decoded.
    pub fn resolve_string(&self, raw: &str) -> String {
        let resolved = if let Some(key) = raw.trim().strip_prefix("@string/") {
            self.strings.get(key).map(String::as_str).unwrap_or(raw)
        } else {
            raw
        };
        decode_xml_entities(resolved)
    }
}

fn decode_xml_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

/// Scans an opened project folder for `colors.xml`, `strings.xml`, `drawable/`, `mipmap/`, and `menu/`.
pub fn scan_project_resources(root: &Path) -> ProjectResources {
    let mut res = ProjectResources::default();
    walk_dir(root, 0, &mut res);
    res
}

fn walk_dir(dir: &Path, depth: usize, res: &mut ProjectResources) {
    if depth > 6 || !dir.is_dir() {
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
            walk_dir(&p, depth + 1, res);
            continue;
        }

        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        let stem = p
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();

        if name == "colors.xml" {
            if let Ok(content) = fs::read_to_string(&p) {
                extract_tag_values(&content, "color", &mut res.colors);
            }
        } else if name == "strings.xml" {
            if let Ok(content) = fs::read_to_string(&p) {
                extract_tag_values(&content, "string", &mut res.strings);
            }
        } else if (dir_name.starts_with("drawable") || dir_name.starts_with("mipmap"))
            && matches!(ext, "png" | "jpg" | "jpeg")
            && !stem.is_empty()
        {
            res.raster_images.entry(stem).or_insert(p);
        } else if dir_name == "drawable" && ext == "xml" && !stem.is_empty() {
            if let Ok(content) = fs::read_to_string(&p) {
                res.drawables.insert(stem, parse_drawable_xml(&content));
            }
        } else if dir_name == "menu" && ext == "xml" && !stem.is_empty() {
            if let Ok(content) = fs::read_to_string(&p) {
                let titles = parse_menu_titles(&content);
                if !titles.is_empty() {
                    res.menus.insert(stem, titles);
                }
            }
        }
    }
}

fn parse_drawable_xml(content: &str) -> DrawableInfo {
    let fill_color = extract_tag_attr(content, "solid", "android:color")
        .or_else(|| extract_attr(content, "android:startColor"))
        .map(str::to_string);
    let stroke_color = extract_tag_attr(content, "stroke", "android:color").map(str::to_string);
    let corner_radius = extract_tag_attr(content, "corners", "android:radius")
        .and_then(|v| v.trim_end_matches("dp").parse::<f32>().ok());
    let tint_color = extract_attr(content, "android:tint")
        .or_else(|| extract_attr(content, "android:fillColor"))
        .map(str::to_string);

    let viewport_w = extract_attr(content, "android:viewportWidth")
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(24.0);
    let viewport_h = extract_attr(content, "android:viewportHeight")
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(24.0);

    let mut vector_paths = Vec::new();
    let mut rest = content;
    while let Some(idx) = rest.find("<path") {
        let slice = &rest[idx..];
        let Some(end) = slice.find('>') else {
            break;
        };
        let tag_body = &slice[..end];
        if let Some(pd) = extract_attr(tag_body, "android:pathData") {
            vector_paths.push(VectorPath {
                path_data: pd.to_string(),
                fill_color: extract_attr(tag_body, "android:fillColor").map(str::to_string),
            });
        }
        rest = &slice[end + 1..];
    }

    DrawableInfo {
        fill_color,
        stroke_color,
        corner_radius,
        tint_color,
        viewport_w,
        viewport_h,
        vector_paths,
    }
}

fn parse_menu_titles(content: &str) -> Vec<String> {
    let mut titles = Vec::new();
    let mut rest = content;
    while let Some(idx) = rest.find("<item") {
        let slice = &rest[idx..];
        let Some(end) = slice.find('>') else {
            break;
        };
        if let Some(title) = extract_attr(&slice[..end], "android:title") {
            titles.push(title.to_string());
        }
        rest = &slice[end + 1..];
    }
    titles
}

fn extract_tag_values(xml: &str, tag: &str, out: &mut HashMap<String, String>) {
    let open_prefix = format!("<{tag} ");
    let close_tag = format!("</{tag}>");
    let mut rest = xml;

    while let Some(start) = rest.find(&open_prefix) {
        let after_open = &rest[start + open_prefix.len()..];
        let Some(gt) = after_open.find('>') else {
            break;
        };
        let attrs = &after_open[..gt];
        let body_and_rest = &after_open[gt + 1..];
        let Some(end) = body_and_rest.find(&close_tag) else {
            break;
        };
        let value = body_and_rest[..end].trim();

        if let Some(name) = extract_attr(attrs, "name") {
            out.insert(name.to_string(), value.to_string());
        }
        rest = &body_and_rest[end + close_tag.len()..];
    }
}

fn extract_tag_attr<'a>(xml: &'a str, tag: &str, attr: &str) -> Option<&'a str> {
    let needle = format!("<{tag}");
    let idx = xml.find(&needle)?;
    let slice = &xml[idx..];
    let end = slice.find('>')?;
    extract_attr(&slice[..end], attr)
}

fn extract_attr<'a>(attrs: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("{key}=\"");
    let idx = attrs.find(&needle)?;
    let after = &attrs[idx + needle.len()..];
    let end = after.find('"')?;
    Some(&after[..end])
}
