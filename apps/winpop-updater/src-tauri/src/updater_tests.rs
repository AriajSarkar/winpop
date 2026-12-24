use super::{clean_release_body, is_valid_https_endpoint};

#[test]
fn enforces_https_update_endpoints() {
    assert!(is_valid_https_endpoint(
        "https://github.com/example/winpop/releases/download/updates-latest/updates-latest.json"
    ));
    assert!(!is_valid_https_endpoint(
        "http://github.com/example/winpop/releases/download/updates-latest/updates-latest.json"
    ));
    assert!(!is_valid_https_endpoint(
        "https://example.com/../evil/updates-latest.json"
    ));
    assert!(!is_valid_https_endpoint(
        "https://evil..com/updates-latest.json"
    ));
    assert!(!is_valid_https_endpoint("file:///tmp/updates-latest.json"));
}

#[test]
fn extracts_whats_changed_section_without_changelog_footer() {
    let raw =
        "Intro\n\n## What's Changed\n* Fix updater\n\n**Full Changelog**: https://example.com";
    assert_eq!(
        clean_release_body(Some(raw)).as_deref(),
        Some("## What's Changed\n* Fix updater")
    );
    assert_eq!(clean_release_body(Some("   ")), None);
}
