# Xia — Ultra-Lightweight Android XML Studio & Interactive Runtime

**Xia** is a Rust-based lightweight Android XML editor, resource sync engine, and built-in interactive 9:16 preview runtime for PCs.

## Project Structure
```text
Xia/
├── Cargo.toml            # Dependencies (eframe, image, rfd)
├── TIMELINE.md           # 4-year B.Tech milestone checklist
└── src/
    ├── main.rs           # Application shell, titlebar, menus, and layout
    ├── ui/
    │   ├── editor.rs     # XML syntax highlighter, line gutter, and minimap
    │   └── explorer.rs   # Collapsible project directory scanner
    ├── android/
    │   ├── xml_parser.rs # Zero-dependency Android XML parser + unit tests
    │   └── resources.rs  # colors.xml, strings.xml, drawables, PNGs, menus sync
    └── engine/
        ├── runtime.rs    # Interactive widget state & Kotlin/Java click flows
        └── preview.rs    # 9:16 Android phone layout, vector & widget renderer
```

## Build & Run
```powershell
cd "d:\SERVER\Telegram Db\Xia"
cargo test
cargo build --release
& ".\target\release\xia.exe"
```
