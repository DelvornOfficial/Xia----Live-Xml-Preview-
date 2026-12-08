//! Parses `AndroidManifest.xml` and maps Kotlin/Java Activities to layout XML names.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Finds the short class name of the MAIN/LAUNCHER activity from `AndroidManifest.xml`.
pub fn find_launcher_activity(root: &Path) -> Option<String> {
    let mut manifests = Vec::new();
    collect_manifests(root, 0, &mut manifests);

    for path in manifests {
        let Ok(xml) = fs::read_to_string(&path) else {
            continue;
        };
        if let Some(name) = parse_launcher_from_xml(&xml) {
            return Some(name);
        }
    }
    None
}

/// Maps `ActivityName` -> `layout_name` from `.kt`/`.java` files (`setContentView` / ViewBinding).
pub fn extract_activity_layouts(src: &str, class_name: &str, out: &mut HashMap<String, String>) {
    if let Some(idx) = src.find("R.layout.") {
        let rest = &src[idx + "R.layout.".len()..];
        let layout: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if !layout.is_empty() {
            out.insert(class_name.to_string(), layout);
            return;
        }
    }

    // ViewBinding pattern: ActivityMainBinding.inflate(...) -> activity_main
    if let Some(idx) = src.find("Binding.inflate") {
        let before = &src[..idx];
        let binding_prefix: String = before
            .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
            .next()
            .unwrap_or("")
            .to_string();
        if !binding_prefix.is_empty() {
            out.insert(class_name.to_string(), camel_to_snake(&binding_prefix));
        }
    }
}

fn camel_to_snake(s: &str) -> String {
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if ch.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(ch.to_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

fn parse_launcher_from_xml(xml: &str) -> Option<String> {
    let mut rest = xml;
    while let Some(act_idx) = rest.find("<activity") {
        let after_act = &rest[act_idx..];
        let end_act = after_act.find("</activity>").or_else(|| after_act.find("/>"))?;
        let block = &after_act[..end_act];
        if block.contains("android.intent.action.MAIN")
            && block.contains("android.intent.category.LAUNCHER")
        {
            if let Some(raw_name) = extract_attr(block, "android:name") {
                let short = raw_name.rsplit('.').next().unwrap_or(raw_name);
                return Some(short.to_string());
            }
        }
        rest = &after_act[end_act + 2..];
    }
    None
}

fn collect_manifests(dir: &Path, depth: usize, out: &mut Vec<std::path::PathBuf>) {
    if depth > 5 || !dir.is_dir() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "build" || name == "target" {
            continue;
        }
        if p.is_dir() {
            collect_manifests(&p, depth + 1, out);
        } else if name == "AndroidManifest.xml" {
            out.push(p);
        }
    }
}

fn extract_attr<'a>(attrs: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("{key}=\"");
    let idx = attrs.find(&needle)?;
    let after = &attrs[idx + needle.len()..];
    let end = after.find('"')?;
    Some(&after[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_launcher_activity_name() {
        let manifest = r#"
            <application>
                <activity android:name=".ui.SplashActivity">
                    <intent-filter>
                        <action android:name="android.intent.action.MAIN" />
                        <category android:name="android.intent.category.LAUNCHER" />
                    </intent-filter>
                </activity>
            </application>
        "#;
        assert_eq!(
            parse_launcher_from_xml(manifest).as_deref(),
            Some("SplashActivity")
        );
    }

    #[test]
    fn maps_view_binding_to_snake_case_layout() {
        let mut map = HashMap::new();
        let kt = "binding = ActivityMainBinding.inflate(layoutInflater)";
        extract_activity_layouts(kt, "MainActivity", &mut map);
        assert_eq!(map.get("MainActivity").map(String::as_str), Some("activity_main"));
    }
}
