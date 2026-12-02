<div align="center">

<br />

●

# `cursor`

**Dynamic, single-color dot Xcursor generator written in pure Rust.**  
Built for minimal Wayland/Hyprland setups and live [`matugen`](https://github.com/InioX/matugen) color syncing.

<br />

![Rust](https://img.shields.io/badge/Rust-2021-1c1e18?style=flat-square&logo=rust&logoColor=c1cd7d)
![Wayland](https://img.shields.io/badge/Wayland-Hyprland-1c1e18?style=flat-square&logo=wayland&logoColor=c1cd7d)
![License](https://img.shields.io/badge/Zero_Dependencies-Pure_Xcursor-1c1e18?style=flat-square&color=1c1e18)

</div>

<br />

## Overview

Generic cursor themes break the cohesion of a carefully matched desktop palette. `cursor` generates a minimal, anti-aliased dot cursor directly into the binary Xcursor format on the fly—no `xcursorgen`, no Python scripts, and no bloated icon packs.

Every run renders a fresh `louis_<hex>` theme, cleans up previous builds, and hot-reloads your active cursor across Hyprland, XWayland, and GTK without restarting your session.

---

## Features

- **Pure Rust Xcursor Writer** — Directly encodes multi-size (`24px`, `32px`, `48px`, `64px`) premultiplied BGRA Xcursor binaries and symlinks standard X11/Wayland cursor aliases.
- **Cache-Busting Theme Rotation** — Outputs to `~/.local/share/icons/<name>_<hex>` and removes stale themes automatically so Wayland compositors and toolkits never get stuck on cached buffers.
- **Full Stack Sync** — Updates Hyprland (`hyprctl setcursor`), session environment variables (`XCURSOR_THEME`, `HYPRCURSOR_THEME`), `~/.icons/default/index.theme`, and `gsettings` in one pass.
- **Sub-Millisecond Execution** — Designed to run seamlessly inside a `matugen` `post_hook` every time your wallpaper changes.

---

## Installation

### Prerequisites
- Arch Linux (or any Linux distro with `cargo` / Rust toolchain)
- Hyprland (optional, for automatic live reload)

### Build from Source

```bash
git clone [https://github.com/louislydon/cursor.git](https://github.com/louislydon/cursor.git)
cd cursor
cargo build --release
