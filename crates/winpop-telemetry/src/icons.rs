use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::desktop_apps::DesktopAppIndex;

const MAX_ICON_BYTES: usize = 512 * 1024;
const THEME_ORDER: &[&str] = &["Cosmic", "Pop", "hicolor", "Adwaita", "breeze"];
const SUBDIR_ORDER: &[&str] = &[
    "scalable/apps",
    "48x48/apps",
    "32x32/apps",
    "64x64/apps",
    "128x128/apps",
    "256x256/apps",
    "scalable/places",
    "scalable/categories",
    "48x48/categories",
];

#[derive(Debug, Default)]
pub struct IconResolver {
    icon_roots: Vec<PathBuf>,
    pixmap_dirs: Vec<PathBuf>,
    cache: HashMap<String, Option<String>>,
}

impl IconResolver {
    pub fn new() -> Self {
        let mut icon_roots = Vec::new();
        if let Ok(xdg) = env::var("XDG_DATA_HOME") {
            let p = PathBuf::from(xdg);
            icon_roots.push(p.join("icons"));
            icon_roots.push(p.join("flatpak/exports/share/icons"));
        } else if let Ok(home) = env::var("HOME") {
            let local = PathBuf::from(home).join(".local/share");
            icon_roots.push(local.join("icons"));
            icon_roots.push(local.join("flatpak/exports/share/icons"));
        }
        icon_roots.push(PathBuf::from("/var/lib/flatpak/exports/share/icons"));
        icon_roots.push(PathBuf::from("/usr/share/icons"));

        Self {
            icon_roots,
            pixmap_dirs: vec![PathBuf::from("/usr/share/pixmaps")],
            cache: HashMap::new(),
        }
    }

    pub fn resolve_batch(
        &mut self,
        apps: &DesktopAppIndex,
        queries: &[(String, String)],
    ) -> HashMap<String, String> {
        let mut out = HashMap::new();
        for (display_name, bin_name) in queries {
            let cache_key = format!("{display_name}\0{bin_name}");
            let resolved = if let Some(hit) = self.cache.get(&cache_key) {
                hit.clone()
            } else {
                let mut candidates = Vec::new();
                if let Some(icon_name) = apps.icon_name_for(display_name, bin_name) {
                    candidates.push(icon_name.to_string());
                }
                let low_bin = bin_name.to_lowercase();
                let low_disp = display_name.to_lowercase().replace(' ', "-");
                if !low_bin.is_empty() {
                    candidates.push(low_bin);
                }
                if !low_disp.is_empty() {
                    candidates.push(low_disp);
                }
                let found = candidates.into_iter().find_map(|c| self.find_data_uri(&c));
                self.cache.insert(cache_key, found.clone());
                found
            };
            if let Some(uri) = resolved {
                out.insert(display_name.clone(), uri);
            }
        }
        out
    }

    fn find_data_uri(&self, icon_spec: &str) -> Option<String> {
        let direct = Path::new(icon_spec);
        if direct.is_absolute() {
            return read_icon_as_data_uri(direct);
        }

        let exts = ["svg", "png"];
        for root in &self.icon_roots {
            for theme in THEME_ORDER {
                let theme_dir = root.join(theme);
                if !theme_dir.exists() {
                    continue;
                }
                for sub in SUBDIR_ORDER {
                    let dir = theme_dir.join(sub);
                    for ext in exts {
                        let cand = dir.join(format!("{icon_spec}.{ext}"));
                        if let Some(uri) = read_icon_as_data_uri(&cand) {
                            return Some(uri);
                        }
                    }
                }
            }
        }

        for dir in &self.pixmap_dirs {
            for ext in exts {
                let cand = dir.join(format!("{icon_spec}.{ext}"));
                if let Some(uri) = read_icon_as_data_uri(&cand) {
                    return Some(uri);
                }
            }
        }
        None
    }
}

fn read_icon_as_data_uri(path: &Path) -> Option<String> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() as usize > MAX_ICON_BYTES {
        return None;
    }
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    let mime = match ext.as_str() {
        "svg" | "svgz" => "image/svg+xml",
        "png" => "image/png",
        _ => return None,
    };
    if ext == "svgz" {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    Some(format!("data:{mime};base64,{}", encode_base64(&bytes)))
}

pub fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = chunk.get(1).copied().map_or(0, u32::from);
        let b2 = chunk.get(2).copied().map_or(0, u32::from);
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::encode_base64;

    #[test]
    fn encodes_base64_rfc4648() {
        assert_eq!(encode_base64(b""), "");
        assert_eq!(encode_base64(b"f"), "Zg==");
        assert_eq!(encode_base64(b"foobar"), "Zm9vYmFy");
    }
}
