use serde::Serialize;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::PathBuf;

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
                window_bg: [25, 26, 29],
                view_bg: [32, 33, 37],
                card_bg: [41, 43, 49],
                border: [62, 65, 74],
                fg: [242, 244, 248],
                accent: [96, 165, 250],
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
                card_bg: [246, 247, 249],
                border: [212, 216, 223],
                fg: [20, 23, 30],
                accent: [14, 116, 204],
                accent_fg: [255, 255, 255],
                destructive: [220, 38, 38],
                success: [22, 163, 74],
            }
        }
    }
}

fn xdg_config_dir() -> Option<PathBuf> {
    if let Ok(xdg) = env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg));
        }
    }
    env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".config"))
}

fn read_cosmic_is_dark(config_dir: &std::path::Path) -> Option<bool> {
    let mode_path = config_dir.join("cosmic/com.system76.CosmicTheme.Mode/v1/is_dark");
    let raw = fs::read_to_string(mode_path).ok()?;
    match raw.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn parse_rgb_fn(expr: &str) -> Option<[u8; 3]> {
    let inner = expr
        .trim()
        .strip_prefix("rgba(")
        .or_else(|| expr.trim().strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let mut parts = inner.split(',').map(str::trim);
    let red = parts.next()?.parse::<u8>().ok()?;
    let green = parts.next()?.parse::<u8>().ok()?;
    let blue = parts.next()?.parse::<u8>().ok()?;
    Some([red, green, blue])
}

pub fn parse_gtk_css_palette(raw: &str, cosmic_dark_hint: Option<bool>) -> SystemThemePalette {
    let mut colors: HashMap<&str, [u8; 3]> = HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("@define-color ") else {
            continue;
        };
        let rest = rest.trim_end_matches(';').trim();
        let Some((name, value)) = rest.split_once(char::is_whitespace) else {
            continue;
        };
        if let Some(rgb) = parse_rgb_fn(value) {
            colors.insert(name, rgb);
        }
    }

    let window_bg = colors.get("window_bg_color").copied();
    let is_dark = cosmic_dark_hint.unwrap_or_else(|| {
        window_bg.is_none_or(|c| {
            let luma = u32::from(c[0]) * 299 + u32::from(c[1]) * 587 + u32::from(c[2]) * 114;
            luma < 128_000
        })
    });

    let mut palette = SystemThemePalette::fallback(is_dark);
    if colors.is_empty() {
        return palette;
    }

    palette.source = String::from("cosmic-gtk");
    if let Some(c) = window_bg {
        palette.window_bg = c;
    }
    if let Some(c) = colors.get("view_bg_color") {
        palette.view_bg = *c;
    }
    if let Some(c) = colors.get("card_bg_color") {
        palette.card_bg = *c;
    }
    if let Some(c) = colors
        .get("headerbar_border_color_color")
        .or_else(|| colors.get("headerbar_border_color"))
    {
        palette.border = *c;
    }
    if let Some(c) = colors
        .get("view_fg_color")
        .or_else(|| colors.get("window_fg_color"))
    {
        palette.fg = *c;
    }
    if let Some(c) = colors
        .get("accent_bg_color")
        .or_else(|| colors.get("accent_color"))
    {
        palette.accent = *c;
    }
    if let Some(c) = colors.get("accent_fg_color") {
        palette.accent_fg = *c;
    }
    if let Some(c) = colors
        .get("destructive_color")
        .or_else(|| colors.get("error_color"))
    {
        palette.destructive = *c;
    }
    if let Some(c) = colors.get("success_color") {
        palette.success = *c;
    }
    palette
}

pub fn read_system_theme() -> SystemThemePalette {
    let Some(config_dir) = xdg_config_dir() else {
        return SystemThemePalette::fallback(true);
    };
    let dark_hint = read_cosmic_is_dark(&config_dir);
    for rel in ["gtk-4.0/gtk.css", "gtk-3.0/gtk.css"] {
        if let Ok(raw) = fs::read_to_string(config_dir.join(rel)) {
            let parsed = parse_gtk_css_palette(&raw, dark_hint);
            if parsed.source == "cosmic-gtk" {
                return parsed;
            }
        }
    }
    SystemThemePalette::fallback(dark_hint.unwrap_or(true))
}

fn write_if_changed(path: &std::path::Path, bytes: &[u8]) {
    if let Ok(existing) = fs::read(path) {
        if existing == bytes {
            return;
        }
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, bytes);
}

pub fn ensure_xdg_desktop_icon() {
    if std::path::Path::new("/usr/share/applications/Task Manager.desktop").exists()
        || std::path::Path::new("/usr/share/applications/winpop-taskmgr.desktop").exists()
    {
        return;
    }
    if let Ok(exe) = env::current_exe() {
        if exe.starts_with("/usr/bin") || exe.starts_with("/usr/local/bin") {
            return;
        }
    }
    let data_home = env::var("XDG_DATA_HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/share"))
        });
    let Some(data_dir) = data_home else {
        return;
    };

    let icon_32 = include_bytes!("../icons/32x32.png");
    let icon_128 = include_bytes!("../icons/128x128.png");
    let icon_256 = include_bytes!("../icons/128x128@2x.png");
    let _ = fs::remove_file(data_dir.join("icons/hicolor/scalable/apps/winpop-taskmgr.svg"));
    write_if_changed(
        &data_dir.join("icons/hicolor/32x32/apps/winpop-taskmgr.png"),
        icon_32,
    );
    write_if_changed(
        &data_dir.join("icons/hicolor/128x128/apps/winpop-taskmgr.png"),
        icon_128,
    );
    write_if_changed(
        &data_dir.join("icons/hicolor/256x256/apps/winpop-taskmgr.png"),
        icon_256,
    );

    let exe_cmd = env::current_exe()
        .ok()
        .map_or_else(|| String::from("Task Manager"), |p| p.display().to_string());
    let exec_line = if exe_cmd.contains(' ') {
        format!("\"{exe_cmd}\"")
    } else {
        exe_cmd
    };
    let desktop = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Task Manager\n\
         GenericName=System Monitor\n\
         Comment=Windows-style Task Manager and live system monitor for Pop!_OS\n\
         Exec={exec_line}\n\
         Icon=winpop-taskmgr\n\
         Terminal=false\n\
         Categories=System;Monitor;\n\
         StartupWMClass=Task Manager\n"
    );
    write_if_changed(
        &data_dir.join("applications/winpop-taskmgr.desktop"),
        desktop.as_bytes(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cosmic_gtk_palette_correctly() {
        let css = "\
/* GENERATED BY COSMIC */
@define-color window_bg_color rgba(18, 26, 0, 1.00);
@define-color view_bg_color rgba(29, 38, 8, 1.00);
@define-color card_bg_color rgba(37, 46, 16, 1.00);
@define-color headerbar_border_color_color rgba(62, 69, 48, 1.00);
@define-color view_fg_color rgba(255, 255, 255, 1.00);
@define-color accent_bg_color rgba(212, 186, 88, 1.00);
@define-color accent_fg_color rgba(0, 0, 0, 1.00);
@define-color success_color rgba(146, 207, 156, 1.00);
";
        let theme = parse_gtk_css_palette(css, Some(true));
        assert!(theme.is_dark);
        assert_eq!(theme.source, "cosmic-gtk");
        assert_eq!(theme.window_bg, [18, 26, 0]);
        assert_eq!(theme.view_bg, [29, 38, 8]);
        assert_eq!(theme.card_bg, [37, 46, 16]);
        assert_eq!(theme.border, [62, 69, 48]);
        assert_eq!(theme.accent, [212, 186, 88]);
        assert_eq!(theme.accent_fg, [0, 0, 0]);
        assert_eq!(theme.success, [146, 207, 156]);
    }
}
