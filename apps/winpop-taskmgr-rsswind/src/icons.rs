//! Runtime `RemixIcon` codepoints/font loader and bounded desktop PNG icon cache.
//!
//! Uses `winpop_telemetry::desktop_apps::DesktopAppIndex` without hardcoding any
//! user paths or committing font binaries.

use std::collections::{HashMap, VecDeque};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use winpop_telemetry::ProcessCategory;
use winpop_telemetry::desktop_apps::DesktopAppIndex;

pub use crate::icons_png::{DecodedIcon, decode_png_bytes, write_png_rgba8};
use crate::icons_png::read_png_file;

const MAX_DECODED_ICONS: usize = 128;

/// Exact `remixicon` codepoints copied verbatim from `apps/winpop-taskmgr/src/icons.css`.
pub mod ri {
    pub const ADD_BOX: &str = "\u{ea0f}";
    pub const APPS_2: &str = "\u{ea42}";
    pub const ARROW_DOWN_S: &str = "\u{ea4e}";
    pub const ARROW_RIGHT_S: &str = "\u{ea6e}";
    pub const ARROW_UP_S: &str = "\u{ea78}";
    pub const CHECK: &str = "\u{eb7b}";
    pub const CHECKBOX_BLANK: &str = "\u{eb7f}";
    pub const CLOSE: &str = "\u{eb99}";
    pub const CPU: &str = "\u{ebf0}";
    pub const GROUP: &str = "\u{ede3}";
    pub const HISTORY: &str = "\u{ee17}";
    pub const LAYOUT_GRID: &str = "\u{ee90}";
    pub const LAYOUT_ROW: &str = "\u{ee9d}";
    pub const LEAF_FILL: &str = "\u{eea2}";
    pub const LEAF: &str = "\u{eea3}";
    pub const LIST_UNORDERED: &str = "\u{eebe}";
    pub const MENU: &str = "\u{ef3e}";
    pub const MORE_FILL: &str = "\u{ef78}";
    pub const NODE_TREE: &str = "\u{ef90}";
    pub const PALETTE: &str = "\u{efc5}";
    pub const PAUSE: &str = "\u{efd8}";
    pub const PULSE: &str = "\u{f035}";
    pub const SCALES_3: &str = "\u{f0b7}";
    pub const SEARCH: &str = "\u{f0d1}";
    pub const SETTINGS_3: &str = "\u{f0e6}";
    pub const SETTINGS_4: &str = "\u{f0e8}";
    pub const SHIELD_CHECK: &str = "\u{f100}";
    pub const SPEED_MINI: &str = "\u{f179}";
    pub const SUBTRACT: &str = "\u{f1af}";
    pub const TERMINAL: &str = "\u{f1f8}";
    pub const USER_3: &str = "\u{f256}";
    pub const CONTRACT_UP_DOWN: &str = "\u{f303}";
    pub const SPEED_UP: &str = "\u{f371}";
    pub const PROHIBITED: &str = "\u{f3a0}";
}

const APP_ICON_PNG: &[u8] = include_bytes!("../../winpop-taskmgr/src/assets/app-icon.png");
const THEME_ORDER: &[&str] = &["Cosmic", "Pop", "hicolor", "Adwaita", "breeze"];
const PNG_SUBDIRS: &[&str] = &[
    "48x48/apps",
    "32x32/apps",
    "64x64/apps",
    "128x128/apps",
    "256x256/apps",
];

/// Bounded cache for the Task Manager brand icon and resolved desktop PNG icons.
pub struct IconCache {
    brand: Option<Arc<rsswind::ir::RgbaImage>>,
    png_roots: Vec<PathBuf>,
    decoded: HashMap<String, Option<Arc<rsswind::ir::RgbaImage>>>,
    order: VecDeque<String>,
}

impl Default for IconCache {
    fn default() -> Self {
        Self::new()
    }
}

impl IconCache {
    #[must_use]
    pub fn new() -> Self {
        let mut png_roots = Vec::new();
        if let Some(xdg) = env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
            png_roots.push(xdg.join("icons"));
            png_roots.push(xdg.join("flatpak/exports/share/icons"));
        } else if let Some(home) = env::var_os("HOME").map(PathBuf::from) {
            let local = home.join(".local/share");
            png_roots.push(local.join("icons"));
            png_roots.push(local.join("flatpak/exports/share/icons"));
        }
        png_roots.push(PathBuf::from("/var/lib/flatpak/exports/share/icons"));
        png_roots.push(PathBuf::from("/usr/share/icons"));

        Self {
            brand: decode_png_bytes(APP_ICON_PNG).map(into_rsswind_image),
            png_roots,
            decoded: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    #[must_use]
    pub fn brand_icon(&self) -> Option<Arc<rsswind::ir::RgbaImage>> {
        self.brand.clone()
    }

    /// Resolves an app or process PNG icon, returning `None` when only SVG or no icon exists.
    pub fn resolve_icon(
        &mut self,
        apps: &DesktopAppIndex,
        display_name: &str,
        bin_name: &str,
    ) -> Option<Arc<rsswind::ir::RgbaImage>> {
        let lower = display_name.to_lowercase();
        if lower.contains("task manager") || lower.contains("winpop-taskmgr") {
            return self.brand.clone();
        }
        let cache_key = format!("{display_name}\0{bin_name}");
        if let Some(hit) = self.decoded.get(&cache_key) {
            return hit.clone();
        }

        let mut candidates = Vec::with_capacity(3);
        if let Some(spec) = apps.icon_name_for(display_name, bin_name) {
            candidates.push(spec.to_owned());
        }
        let low_bin = bin_name.to_lowercase();
        let low_disp = lower.replace(' ', "-");
        if !low_bin.is_empty() {
            candidates.push(low_bin);
        }
        if !low_disp.is_empty() {
            candidates.push(low_disp);
        }
        let found = candidates
            .into_iter()
            .find_map(|spec| self.load_png_candidate(&spec))
            .map(into_rsswind_image);

        self.insert_cached(cache_key, found.clone());
        found
    }

    fn insert_cached(&mut self, key: String, val: Option<Arc<rsswind::ir::RgbaImage>>) {
        if !self.decoded.contains_key(&key) {
            while self.decoded.len() >= MAX_DECODED_ICONS {
                if let Some(oldest) = self.order.pop_front() {
                    self.decoded.remove(&oldest);
                } else {
                    break;
                }
            }
            self.order.push_back(key.clone());
        }
        self.decoded.insert(key, val);
    }

    fn load_png_candidate(&self, spec: &str) -> Option<DecodedIcon> {
        let direct = Path::new(spec);
        if direct.is_absolute() {
            return read_png_file(direct);
        }
        for root in &self.png_roots {
            for theme in THEME_ORDER {
                let theme_dir = root.join(theme);
                if !theme_dir.is_dir() {
                    continue;
                }
                for sub in PNG_SUBDIRS {
                    let cand = theme_dir.join(sub).join(format!("{spec}.png"));
                    if let Some(img) = read_png_file(&cand) {
                        return Some(img);
                    }
                }
            }
        }
        let pixmap = Path::new("/usr/share/pixmaps").join(format!("{spec}.png"));
        read_png_file(&pixmap)
    }
}

/// Fallback `RemixIcon` glyph and semantic color token for a process row without a PNG icon.
#[must_use]
pub fn fallback_row_glyph(name: &str, category: ProcessCategory) -> (&'static str, &'static str) {
    let lower = name.to_lowercase();
    if lower.contains("bash")
        || lower.contains("zsh")
        || lower.contains("fish")
        || lower.contains("sh")
    {
        (ri::TERMINAL, "text-(--wtm-success)")
    } else if category == ProcessCategory::App {
        (ri::APPS_2, "text-(--wtm-accent)")
    } else if category == ProcessCategory::Background {
        (ri::CPU, "text-(--wtm-muted)")
    } else {
        (ri::SETTINGS_4, "text-(--wtm-faint)")
    }
}

/// Locates `remixicon.ttf` dynamically via `$WINPOP_REMIXICON_TTF` or workspace-relative paths.
#[must_use]
pub fn load_remixicon_font_bytes() -> Option<Vec<u8>> {
    let mut candidates = Vec::new();
    if let Some(override_path) = env::var_os("WINPOP_REMIXICON_TTF") {
        candidates.push(PathBuf::from(override_path));
    }
    let rels = [
        "../winpop-taskmgr/node_modules/remixicon/fonts/remixicon.ttf",
        "../winpop-updater/node_modules/remixicon/fonts/remixicon.ttf",
        "apps/winpop-taskmgr/node_modules/remixicon/fonts/remixicon.ttf",
        "apps/winpop-updater/node_modules/remixicon/fonts/remixicon.ttf",
    ];
    for rel in rels {
        candidates.push(PathBuf::from(rel));
    }
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        for ancestor in dir.ancestors().take(5) {
            candidates.push(
                ancestor.join("apps/winpop-taskmgr/node_modules/remixicon/fonts/remixicon.ttf"),
            );
            candidates.push(
                ancestor.join("apps/winpop-updater/node_modules/remixicon/fonts/remixicon.ttf"),
            );
        }
    }
    candidates.into_iter().find_map(|p| fs::read(p).ok())
}

/// Moves a decoded icon into a stable `Arc<rsswind::ir::RgbaImage>` for GPU texture caching.
fn into_rsswind_image(icon: DecodedIcon) -> Arc<rsswind::ir::RgbaImage> {
    Arc::new(rsswind::ir::RgbaImage {
        width: icon.width,
        height: icon.height,
        rgba: icon.rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_embedded_brand_icon_and_bounds_cache() {
        let icon = decode_png_bytes(APP_ICON_PNG).expect("app-icon.png should decode");
        assert!(icon.width > 0 && icon.height > 0);
        assert_eq!(
            icon.rgba.len(),
            (icon.width as usize) * (icon.height as usize) * 4
        );
        assert_eq!(ri::SEARCH, "\u{f0d1}");
        assert_eq!(ri::SETTINGS_4, "\u{f0e8}");

        let mut cache = IconCache::new();
        for i in 0..(MAX_DECODED_ICONS + 40) {
            cache.insert_cached(format!("app-{i}"), None);
        }
        assert_eq!(cache.decoded.len(), MAX_DECODED_ICONS);
        assert!(!cache.decoded.contains_key("app-0"));
        assert!(cache.decoded.contains_key(&format!("app-{}", MAX_DECODED_ICONS + 39)));
    }
}
