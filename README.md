# Cursor Tail Animation

[![Download for Windows](https://img.shields.io/badge/Download-Windows%20(.exe)-ff3b30?style=for-the-badge&logo=windows)](https://github.com/mohdaffan01/cursor-animation/releases/latest)

A lightweight, smooth **system-wide cursor tail overlay for Windows** built with pure **Rust + Win32** (zero external dependencies, single standalone `.exe`).

<p align="center">
  <img src="assets/tray-menu.jpg" alt="Cursor Tail Animation System Tray Menu" width="420" />
</p>

## Features
- **Smooth cursor tail** — fluid curved trail with soft outer glow and tapering width across all monitors
- **Click spark burst** — subtle spark effect on every left click anywhere on Windows (always active)
- **Trail Dust** — delicate motion particles while moving the cursor (toggleable ON/OFF)
- **Custom dynamic tray icon** — sleek comet icon that matches your selected trail color
- **Auto-start with Windows** — automatically sets itself to run on PC startup on first launch (can be toggled anytime from the tray menu, no admin rights required)
- **Zero-lag click-through overlay** — frameless, always-on-top, and completely invisible to mouse clicks
- **Color presets** — Red, Dark Blue, Cyan, Orange, Green, and Purple
- **Saved settings** — your preferences are automatically saved in `settings.json` next to the `.exe`

## Why Rust? (Ultra Lightweight)
Built with pure **Rust** and native **Win32 APIs** — no Electron, no Chromium, and **zero external crate dependencies**.
- **Tiny single `.exe`** — compiles to a compact standalone executable with LTO and symbol stripping
- **Minimal RAM & CPU usage** — designed to stay running in the background all day without slowing down your PC
- **Smart dirty-rect rendering** — only redraws the small area around the cursor instead of the full screen, keeping it super fast and battery-friendly
- **No installer or runtime needed** — just download and run

## How to Use
1. Click the **Download for Windows** button above and grab `cursor-tail-rust.exe`.
2. Double-click the `.exe` to start.
   - If Windows SmartScreen shows *"Windows protected your PC"*, click **More info → Run anyway** (normal for unsigned apps).
3. Look for the comet icon in the Windows system tray (`^` at the bottom-right).
   - **Right-click** the icon to access:
     - **Pause / Resume Tail** (or simply double-click the icon)
     - **Trail Dust** (ON / OFF)
     - **Start with Windows** (ON / OFF)
     - **Color presets**
     - **Reset Defaults**
     - **Quit**
---

<p align="center">
  <img src="assets/tray-menu.jpg" alt="Cursor Tail Animation System Tray Menu" width="420" />
</p>

---

## Contribution
Contributions, bug reports, and feature ideas are welcome!

- **Fork** the repo and create a new branch
- **Build & test** your changes with `cargo build --release`
- **Commit & push**, then open a Pull Request

Found a bug or have a suggestion? Open an [issue](https://github.com/mohdaffan01/cursor-animation/issues).
