# Nio Desktop Demo (Tauri v2 + `nioxs-sdk`)

Reference **Tauri v2** desktop application demonstrating how to run **Orca, Mink, and Owl** natively on Windows, macOS, and Linux using `nioxs-sdk`.

## How It Works

`nioxs-sdk` exposes the exact same 6 primitives as `@nio-labs/web-sdk`:

1. `NioSdk::init(models_dir, device_pref)` → `nio_init`
2. `NioSdk::catalog()` → `nio_catalog`
3. `NioSdk::pull(id, on_progress)` → `nio_pull` (emits `nio-pull-progress`)
4. `NioSdk::load(tier, lora)` / `NioSdk::unload()` → `nio_load` / `nio_unload`
5. `NioSdk::generate_stream(prompt, opts, on_token)` → `nio_generate` (emits `nio-token`)
6. `NioSdk::teach(trigger, fact)` / `NioSdk::memories()` → `nio_teach` / `nio_memories`

## Project Structure

- `src/` — Minimal Vue 3 + TypeScript UI calling Tauri commands (`src/nioDesktop.ts`).
- `src-tauri/` — Tauri v2 Rust backend wrapping `nioxs-sdk` (`src-tauri/src/lib.rs`).

## Prerequisites

- **Rust** (`rustup`), **Node.js 20+**
- **Windows:** Visual Studio C++ Build Tools (WebView2 is built-in)
- **macOS:** Xcode Command Line Tools
- **Linux / WSL2:**
  ```bash
  sudo apt update && sudo apt install -y pkg-config libwebkit2gtk-4.1-dev build-essential libssl-dev libxdo-dev libayatana-appindicator3-dev librsvg2-dev
  ```

## Run & Build

```bash
npm install
npm run tauri dev
```

Build native bundle (`.msi` / `.dmg` / `.AppImage`):

```bash
npm run tauri build
```
