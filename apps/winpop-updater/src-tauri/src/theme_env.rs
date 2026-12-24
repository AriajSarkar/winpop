use serde::Serialize;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemThemePalette {
    pub is_dark: bool,
    pub source: String,
    pub window_bg: [u8; 3],
    pub view_bg: [u8; 3],
    pub card_bg: [u8; 3],
    pub border: [u8; 3],
    pub fg: [u8; 3],
    pub accent: [u8; 3],
    pub accent_fg: [u8; 3],
    pub destructive: [u8; 3],
    pub success: [u8; 3],
}

impl SystemThemePalette {
    fn fallback(is_dark: bool) -> Self {
        if is_dark {
            Self {
                is_dark: true,
                source: String::from("default-dark"),
                window_bg: [24, 25, 28],
                view_bg: [32, 33, 38],
                card_bg: [40, 42, 48],
                border: [52, 55, 64],
                fg: [243, 244, 246],
                accent: [96, 205, 255],
                accent_fg: [12, 16, 24],
                destructive: [248, 113, 113],
                success: [74, 222, 128],
            }
        } else {
            Self {
                is_dark: false,
                source: String::from("default-light"),
                window_bg: [243, 244, 246],
                view_bg: [255, 255, 255],
                card_bg: [248, 249, 250],
                border: [226, 228, 233],
                fg: [17, 24, 39],
                accent: [0, 120, 212],
                accent_fg: [255, 255, 255],
                destructive: [220, 38, 38],
                success: [22, 163, 74],
            }
        }
    }
}

fn xdg_config_dir() -> Option<PathBuf> {
    env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".config"))
        })
}

fn parse_rgb_fn(expr: &str) -> Option<[u8; 3]> {
    let inner = expr
        .trim()
        .strip_prefix("rgba(")
        .or_else(|| expr.trim().strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let mut parts = inner.split(',').map(str::trim);
    Some([
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ])
}

fn parse_hex_color(expr: &str) -> Option<[u8; 3]> {
    let hex = expr.trim().strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    Some([
        u8::from_str_radix(&hex[0..2], 16).ok()?,
        u8::from_str_radix(&hex[2..4], 16).ok()?,
        u8::from_str_radix(&hex[4..6], 16).ok()?,
    ])
}

fn parse_gtk_css(css: &str, is_dark: bool) -> SystemThemePalette {
    let mut vars = HashMap::new();
    for line in css.lines() {
        let Some(rest) = line.trim().strip_prefix("@define-color ") else {
            continue;
        };
        let rest = rest.trim_end_matches(';');
        let Some((name, val)) = rest.split_once(' ') else {
            continue;
        };
        if let Some(rgb) = parse_rgb_fn(val).or_else(|| parse_hex_color(val)) {
            vars.insert(name.trim().to_string(), rgb);
        }
    }
    let mut pal = SystemThemePalette::fallback(is_dark);
    if vars.is_empty() {
        return pal;
    }
    pal.source = String::from("cosmic-gtk");
    if let Some(c) = vars.get("window_bg_color") {
        pal.window_bg = *c;
    }
    if let Some(c) = vars.get("view_bg_color") {
        pal.view_bg = *c;
    }
    if let Some(c) = vars.get("card_bg_color") {
        pal.card_bg = *c;
    }
    if let Some(c) = vars.get("shade_color").or_else(|| vars.get("borders")) {
        pal.border = *c;
    }
    if let Some(c) = vars.get("window_fg_color") {
        pal.fg = *c;
    }
    if let Some(c) = vars
        .get("accent_bg_color")
        .or_else(|| vars.get("accent_color"))
    {
        pal.accent = *c;
    }
    if let Some(c) = vars.get("accent_fg_color") {
        pal.accent_fg = *c;
    }
    if let Some(c) = vars.get("destructive_bg_color") {
        pal.destructive = *c;
    }
    if let Some(c) = vars.get("success_bg_color") {
        pal.success = *c;
    }
    pal
}

fn read_cosmic_is_dark(cfg: &Path) -> bool {
    fs::read_to_string(cfg.join("cosmic/com.system76.CosmicTheme.Mode/v1/is_dark"))
        .map_or(true, |raw| raw.trim() != "false")
}

#[must_use]
pub fn read_system_theme() -> SystemThemePalette {
    let Some(cfg) = xdg_config_dir() else {
        return SystemThemePalette::fallback(true);
    };
    let is_dark = read_cosmic_is_dark(&cfg);
    let css_path = cfg.join("gtk-4.0/gtk.css");
    if let Ok(css) = fs::read_to_string(css_path) {
        return parse_gtk_css(&css, is_dark);
    }
    SystemThemePalette::fallback(is_dark)
}

#[must_use]
pub fn detect_cosmic_scale() -> f64 {
    if let Ok(raw) = env::var("WINPOP_UI_SCALE") {
        if let Ok(v) = raw.parse::<f64>() {
            if (0.8..=2.5).contains(&v) {
                return v;
            }
        }
    }
    1.15
}
