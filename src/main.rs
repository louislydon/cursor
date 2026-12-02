use image::{Rgba, RgbaImage};
use serde::Deserialize;
use std::env;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::Command;

const DEFAULT_THEME_PREFIX: &str = "louis";
const DEFAULT_SCALE: f32 = 0.25;
const CURSOR_SIZE: u32 = 24;

#[derive(Deserialize, Default)]
struct CursorConfig {
    color: Option<String>,
    scale: Option<f32>,
    name: Option<String>,
}

fn parse_hex_color(hex: &str) -> Result<[u8; 4], String> {
    let hex = hex.trim().trim_start_matches('#');
    match hex.len() {
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).map_err(|e| e.to_string())?;
            let g = u8::from_str_radix(&hex[2..4], 16).map_err(|e| e.to_string())?;
            let b = u8::from_str_radix(&hex[4..6], 16).map_err(|e| e.to_string())?;
            Ok([r, g, b, 255])
        }
        8 => {
            let r = u8::from_str_radix(&hex[0..2], 16).map_err(|e| e.to_string())?;
            let g = u8::from_str_radix(&hex[2..4], 16).map_err(|e| e.to_string())?;
            let b = u8::from_str_radix(&hex[4..6], 16).map_err(|e| e.to_string())?;
            let a = u8::from_str_radix(&hex[6..8], 16).map_err(|e| e.to_string())?;
            Ok([r, g, b, a])
        }
        _ => Err("Provide a 6- or 8-digit hex color (e.g. #C1CD7D)".into()),
    }
}

fn load_config(home: &str) -> Result<(String, [u8; 4], f32), Box<dyn std::error::Error>> {
    if let Some(cli_hex) = env::args().nth(1) {
        let rgba = parse_hex_color(&cli_hex)?;
        return Ok((DEFAULT_THEME_PREFIX.to_string(), rgba, DEFAULT_SCALE));
    }

    let config_path = PathBuf::from(home).join(".local/share/icons/cursor.toml");
    let content = fs::read_to_string(&config_path)
        .map_err(|e| format!("Failed to read {}: {}", config_path.display(), e))?;

    let cfg: CursorConfig = toml::from_str(&content)?;
    let hex = cfg
        .color
        .ok_or("Missing 'color' field in ~/.local/share/icons/cursor.toml")?;
    let rgba = parse_hex_color(&hex)?;
    let prefix = cfg
        .name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_THEME_PREFIX.to_string());
    let scale = cfg.scale.unwrap_or(DEFAULT_SCALE).clamp(0.1, 0.95);

    Ok((prefix, rgba, scale))
}

fn render_dot(size: u32, rgba: [u8; 4], scale: f32) -> RgbaImage {
    let mut img = RgbaImage::new(size, size);
    let center = (size as f32 - 1.0) / 2.0;
    let radius = (size as f32 * scale) / 2.0;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();

            let coverage = (radius + 0.5 - dist).clamp(0.0, 1.0);
            if coverage > 0.0 {
                let alpha = (rgba[3] as f32 * coverage).round() as u8;
                img.put_pixel(x, y, Rgba([rgba[0], rgba[1], rgba[2], alpha]));
            }
        }
    }
    img
}

fn write_xcursor(path: &PathBuf, images: &[(u32, RgbaImage)]) -> std::io::Result<()> {
    let file = File::create(path)?;
    let mut w = BufWriter::new(file);

    const XCURSOR_MAGIC: u32 = 0x72756358;
    const HEADER_SIZE: u32 = 16;
    const FILE_VERSION: u32 = 0x0001_0000;
    const IMAGE_TYPE: u32 = 0xfffd_0002;
    const IMAGE_HEADER_SIZE: u32 = 36;
    const IMAGE_VERSION: u32 = 1;

    let ntoc = images.len() as u32;

    w.write_all(&XCURSOR_MAGIC.to_le_bytes())?;
    w.write_all(&HEADER_SIZE.to_le_bytes())?;
    w.write_all(&FILE_VERSION.to_le_bytes())?;
    w.write_all(&ntoc.to_le_bytes())?;

    let mut current_offset = HEADER_SIZE + (ntoc * 12);
    for (nominal_size, img) in images {
        w.write_all(&IMAGE_TYPE.to_le_bytes())?;
        w.write_all(&nominal_size.to_le_bytes())?;
        w.write_all(&current_offset.to_le_bytes())?;

        let pixel_bytes = img.width() * img.height() * 4;
        current_offset += IMAGE_HEADER_SIZE + pixel_bytes;
    }

    for (nominal_size, img) in images {
        let width = img.width();
        let height = img.height();
        let xhot = width / 2;
        let yhot = height / 2;
        let delay = 0u32;

        w.write_all(&IMAGE_HEADER_SIZE.to_le_bytes())?;
        w.write_all(&IMAGE_TYPE.to_le_bytes())?;
        w.write_all(&nominal_size.to_le_bytes())?;
        w.write_all(&IMAGE_VERSION.to_le_bytes())?;
        w.write_all(&width.to_le_bytes())?;
        w.write_all(&height.to_le_bytes())?;
        w.write_all(&xhot.to_le_bytes())?;
        w.write_all(&yhot.to_le_bytes())?;
        w.write_all(&delay.to_le_bytes())?;

        for pixel in img.pixels() {
            let [r, g, b, a] = pixel.0;
            let a_f = a as f32 / 255.0;
            let pr = (r as f32 * a_f).round() as u8;
            let pg = (g as f32 * a_f).round() as u8;
            let pb = (b as f32 * a_f).round() as u8;
            w.write_all(&[pb, pg, pr, a])?;
        }
    }

    w.flush()
}

fn cleanup_previous_themes(icons_dir: &PathBuf, prefix: &str) -> std::io::Result<()> {
    if !icons_dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(icons_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name == prefix || name.starts_with(&format!("{}_", prefix)) {
                    fs::remove_dir_all(&path)?;
                }
            }
        }
    }
    Ok(())
}

fn apply_live_cursor(home: &str, theme_name: &str) {
    let size_str = CURSOR_SIZE.to_string();

    let run_hyprctl = |args: &[&str]| {
        let mut cmd = Command::new("hyprctl");
        cmd.args(args);
        if let Ok(runtime_dir) = env::var("XDG_RUNTIME_DIR") {
            cmd.env("XDG_RUNTIME_DIR", runtime_dir);
        }
        if let Ok(sig) = env::var("HYPRLAND_INSTANCE_SIGNATURE") {
            cmd.env("HYPRLAND_INSTANCE_SIGNATURE", sig);
        }
        let _ = cmd.status();
    };

    run_hyprctl(&["setcursor", theme_name, &size_str]);
    run_hyprctl(&["setenv", "XCURSOR_THEME", theme_name]);
    run_hyprctl(&["setenv", "HYPRCURSOR_THEME", theme_name]);

    let default_icon_dir = PathBuf::from(home).join(".icons/default");
    if fs::create_dir_all(&default_icon_dir).is_ok() {
        let content = format!("[Icon Theme]\nInherits={}\n", theme_name);
        let _ = fs::write(default_icon_dir.join("index.theme"), content);
    }

    let _ = Command::new("gsettings")
        .args(["set", "org.gnome.desktop.interface", "cursor-theme", theme_name])
        .status();
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let home = env::var("HOME")?;
    let (prefix, rgba, scale) = load_config(&home)?;

    let hex_clean = format!("{:02x}{:02x}{:02x}", rgba[0], rgba[1], rgba[2]);
    let active_theme = format!("{}_{}", prefix, hex_clean);

    let icons_dir = PathBuf::from(&home).join(".local/share/icons");
    cleanup_previous_themes(&icons_dir, &prefix)?;

    let theme_dir = icons_dir.join(&active_theme);
    let cursors_dir = theme_dir.join("cursors");
    fs::create_dir_all(&cursors_dir)?;

    let sizes = [24, 32, 48, 64];
    let rendered: Vec<(u32, RgbaImage)> = sizes
        .iter()
        .map(|&s| (s, render_dot(s, rgba, scale)))
        .collect();

    let base_cursor = cursors_dir.join("default");
    write_xcursor(&base_cursor, &rendered)?;

    let aliases = [
        "left_ptr", "right_ptr", "center_ptr", "pointer", "hand", "hand1", "hand2",
        "pointing_hand", "text", "xterm", "ibeam", "vertical-text", "cross", "crosshair",
        "tcross", "plus", "move", "all-scroll", "fleur", "grab", "grabbing", "openhand",
        "closedhand", "dnd-move", "dnd-copy", "dnd-link", "dnd-none", "dnd-no-drop",
        "not-allowed", "no-drop", "forbidden", "circle", "crossed_circle", "pirate",
        "watch", "wait", "left_ptr_watch", "progress", "half-busy", "help", "question_arrow",
        "whats_this", "context-menu", "alias", "copy", "link", "cell", "zoom-in", "zoom-out",
        "sb_h_double_arrow", "sb_v_double_arrow", "sb_up_arrow", "sb_down_arrow",
        "sb_left_arrow", "sb_right_arrow", "h_double_arrow", "v_double_arrow",
        "col-resize", "row-resize", "ew-resize", "ns-resize", "nesw-resize", "nwse-resize",
        "n-resize", "s-resize", "e-resize", "w-resize", "ne-resize", "nw-resize",
        "se-resize", "sw-resize", "top_side", "bottom_side", "left_side", "right_side",
        "top_left_corner", "top_right_corner", "bottom_left_corner", "bottom_right_corner",
        "bd_double_arrow", "fd_double_arrow", "size_all", "size_bdiag", "size_fdiag",
        "size_hor", "size_ver", "split_h", "split_v", "up_arrow", "down_arrow", "arrow",
        "draft_large", "draft_small", "pencil", "color-picker",
        "08e8e1c95fe2fc01f976f1e063a24ccd", "3ecb610c1bf2410f44200f48c40d3599",
        "9d800788f1b08800ae810202380a0822", "e29285e634086352946a0e7090d73106",
        "4498f0e0c1937ffe01fd06f973665830", "9081237383d90e509aa00f00170e968f",
        "fcf21c00b30f7e3f83fe0dfd12e71cff", "00008160000006810000408080010102",
        "028006030e0e7ebffc7f7070c0600140", "14fef782d02440884392942c11205230",
        "2870a09082c103050810ffdffffe0204", "c7088f0f3e6c8088236ef8e1e3e70000",
        "fcf1c3c7cd4491d801f1e1c78f100000",
    ];

    for alias in aliases {
        let link_path = cursors_dir.join(alias);
        if !link_path.exists() {
            symlink("default", link_path)?;
        }
    }

    let index_content = format!(
        "[Icon Theme]\nName={}\nComment=Single-color dot cursor\n",
        active_theme
    );
    fs::write(theme_dir.join("index.theme"), index_content)?;

    apply_live_cursor(&home, &active_theme);

    println!(
        "Applied '{}' (#{:02X}{:02X}{:02X}, scale {})",
        active_theme, rgba[0], rgba[1], rgba[2], scale
    );
    Ok(())
}
