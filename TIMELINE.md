# Xia — 4-Year B.Tech Master Timeline & Checklist

> Tick off each milestone as you build it (`- [ ]` → `- [x]`).

---

## Year 1: Foundation — Ultra-Lite XML Live Previewer & Editor (Rust)

### Semester 1 (Current)
- [x] Install Rust toolchain (`rustc`, `cargo`)
- [x] Create `Xia` Rust project with `eframe` / `egui`
- [x] Build zero-dependency XML parser (`src/xml_parser.rs`) + unit tests
- [x] Build live Android phone preview renderer (`LinearLayout`, `TextView`, `Button`, `EditText`, `#hex`, `dp`/`sp`)
- [x] Configure release `.exe` without console window (`windows_subsystem = "windows"`)
- [x] Add Android Studio Light theme, `File | View` menu bar, `Save (Ctrl+S)`, and collapsible Project Explorer (`src/explorer.rs`)
- [ ] Add `colors.xml` and `strings.xml` live resolver (`@color/...`, `@string/...`)
- [ ] Support `ScrollView`, `ImageView` (placeholder/local PNG), and `View` dividers in preview
- [ ] Add multi-tab editor (open 3–5 XML files at once with close `x` buttons)

### Semester 2
- [ ] Support `FrameLayout` layering, `RelativeLayout` rules, and `layout_weight`
- [ ] Support `ConstraintLayout` basic constraints (`layout_constraintTop_toTopOf`, `Start_toStartOf`, etc.)
- [ ] Add Drag-and-Drop visual palette (drag `Button` / `TextView` onto phone screen to insert XML)
- [ ] Add XML auto-formatter & live syntax error line highlighting
- [ ] Publish **Xia v0.1** open-source on GitHub with Windows + Linux binaries

---

## Year 2: Fast Lite Build & Resource Engine

### Semester 3
- [ ] Integrate `aapt2` (compile `res/` XMLs & resources without Android Studio)
- [ ] Add live device/emulator connection via `adb` (push & test directly on USB phone)
- [ ] Add `@drawable/` shape XML renderer (`<shape>`, `<corners>`, `<solid>`, `<stroke>`)
- [ ] Add property inspector panel (click a widget in preview → edit text/color/padding visually)

### Semester 4
- [ ] Build fast incremental project indexer & XML autocomplete
- [ ] Add custom themes & Dark/Light preview toggle inside phone frame
- [ ] Support `RecyclerView` item-template preview (`tools:listitem`)
- [ ] Release **Xia v0.2** and onboard 100+ student/indie developers for feedback

---

## Year 3: Binary Internals, Code Protection & Linux/NDK

### Semester 5
- [ ] Learn Android `.dex` bytecode format & Linux ELF `.so` binary format
- [ ] Build an ELF `.so` parser & section inspector module in Rust
- [ ] Build string & asset encryption module for Android resources
- [ ] Implement APK signature & tamper-verification check in native C/Rust

### Semester 6
- [ ] Build **Xia Shield** (optional compile-time protection module):
  - [ ] Native `.so` `.text` section encryption + runtime `JNI_OnLoad` loader
  - [ ] Native RASP checks (Anti-Frida, Anti-Debug `ptrace`, Root/Emulator detection)
  - [ ] DEX class encryption / stub loader
- [ ] Experiment with custom LLVM obfuscation pass / mini bytecode VM (VMP) for critical functions

---

## Year 4: Scale, Telemetry & Startup Launch

### Semester 7
- [ ] Build **Xia Team / Pro** web dashboard (crash & tamper telemetry alerts)
- [ ] Add CLI mode (`xia-cli`) for GitHub Actions / Linux CI-CD pipelines
- [ ] Benchmark memory usage, parse speed, and protection strength against `JADX` / `apktool` / `Frida`

### Semester 8
- [ ] Package **Xia v1.0** (Free Lite XML Studio + Paid Pro Shield/CI-CD plan)
- [ ] Write technical documentation, landing page, and demo videos
- [ ] Onboard early design-partner startups (EdTech, Indie Games, Fintech)
- [ ] Launch publicly (Product Hunt / Hacker News / Startup incubators)
