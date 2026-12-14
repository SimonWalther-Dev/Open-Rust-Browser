# Open Rust Browser

A lightweight cross-platform browser shell built with Rust and Tauri 2.

**Early development:** version 0.1.0 uses the operating system WebView engine (WebView2 on Windows, WebKit on macOS and Linux). It is not a custom HTML/CSS/JavaScript engine.

## Included
- Rust backend and embedded system webview
- Address/search bar, back, forward, reload and home controls
- Dark interface with orange/yellow accents
- Tauri 2 + Vite desktop application
- GitHub Actions builds for Windows, macOS and Linux

## Planned
Tabs, bookmarks, downloads, history, private windows, permissions UI, tracker protection and localization.

## Requirements
Rust stable, Node.js 20+, and the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/).

## Run
```bash
npm install
npm run tauri dev
```

Build with `npm run tauri build`.

## License
MIT. See [LICENSE](LICENSE).
