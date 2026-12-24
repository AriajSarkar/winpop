use std::fs;
use std::path::PathBuf;

use crate::settings::config_dir;
use crate::types::{CustomSource, CustomSourcesFile};

#[must_use]
pub fn sources_file_path() -> Option<PathBuf> {
    config_dir().map(|d| d.join("updates-sources.toml"))
}

#[must_use]
pub fn is_valid_github_repo(repo: &str) -> bool {
    let Some((owner, name)) = repo.split_once('/') else {
        return false;
    };
    !owner.is_empty()
        && !name.is_empty()
        && !name.contains('/')
        && owner
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

#[must_use]
pub fn load_custom_sources() -> Vec<CustomSource> {
    let Some(path) = sources_file_path() else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    toml::from_str::<CustomSourcesFile>(&raw).map_or_default(|f| f.sources)
}

pub fn save_custom_sources(sources: &[CustomSource]) -> Result<(), String> {
    let Some(path) = sources_file_path() else {
        return Err(String::from("Could not resolve XDG config directory."));
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Create config dir failed: {e}"))?;
    }
    let body = toml::to_string_pretty(&CustomSourcesFile {
        sources: sources.to_vec(),
    })
    .map_err(|e| format!("Serialize custom sources failed: {e}"))?;
    fs::write(path, body).map_err(|e| format!("Write updates-sources.toml failed: {e}"))
}

pub fn add_custom_source(source: CustomSource) -> Result<Vec<CustomSource>, String> {
    if source.name.trim().is_empty() {
        return Err(String::from("App name is required."));
    }
    if !is_valid_github_repo(&source.repo) {
        return Err(String::from(
            "Invalid GitHub repository slug. Use owner/repo (e.g. AriajSarkar/winpop).",
        ));
    }
    if source.kind != "deb" && source.kind != "appimage" {
        return Err(String::from("Kind must be 'deb' or 'appimage'."));
    }
    if source.asset_pattern.trim().is_empty() {
        return Err(String::from(
            "Asset pattern is required (e.g. .deb or .AppImage).",
        ));
    }
    let mut list = load_custom_sources();
    if list
        .iter()
        .any(|s| s.id == source.id || s.repo == source.repo)
    {
        return Err(String::from("This source is already registered."));
    }
    list.push(source);
    save_custom_sources(&list)?;
    Ok(list)
}

pub fn remove_custom_source(id: &str) -> Result<Vec<CustomSource>, String> {
    let mut list = load_custom_sources();
    list.retain(|s| s.id != id);
    save_custom_sources(&list)?;
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::is_valid_github_repo;

    #[test]
    fn validates_github_repo_slugs() {
        assert!(is_valid_github_repo("AriajSarkar/winpop"));
        assert!(is_valid_github_repo("org-1/my.app_2"));
        assert!(!is_valid_github_repo("https://github.com/a/b"));
        assert!(!is_valid_github_repo("a/b/c"));
        assert!(!is_valid_github_repo("../evil"));
    }
}
