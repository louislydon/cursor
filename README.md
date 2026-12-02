<br />

<div align="center">

`●`

### `cursor`

Dynamic, single-color dot Xcursor generator written in Rust.  
Built for minimal Wayland compositors and live [`matugen`](https://github.com/InioX/matugen) color syncing.

</div>

<br />

---

#### Overview

`cursor` encodes anti-aliased, multi-size (`24`–`64px`) Xcursor binaries directly from a hex value without external dependencies like `xcursorgen` or Python. Each invocation writes a cache-busting `<name>_<hex>` theme, prunes prior builds, and hot-reloads the active cursor across Hyprland, XWayland, and GTK.

#### Build

```bash
git clone [https://github.com/louislydon/cursor.git](https://github.com/louislydon/cursor.git)
cd cursor
cargo build --release
