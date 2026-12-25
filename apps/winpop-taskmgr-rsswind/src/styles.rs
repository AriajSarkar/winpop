//! Loads the real `apps/winpop-taskmgr/src/index.css` verbatim via `rsswind::css::parse_stylesheet`.

use rsswind::css::{Stylesheet, parse_stylesheet};
use rsswind::error::Result;

const INDEX_CSS: &str = include_str!("../../winpop-taskmgr/src/index.css");

/// Icon font binding matching `apps/winpop-taskmgr/src/icons.css` for `<i>` glyph nodes.
const ICON_FONT_CSS: &str = "\ni { font-family: \"remixicon\"; font-style: normal; }\n";

/// Parses the real Task Manager stylesheet verbatim plus the `remixicon` `<i>` family rule.
///
/// # Errors
/// Returns a CSS parse error if `index.css` fails to parse in `rsswind`.
pub fn load_taskmgr_stylesheet() -> Result<Stylesheet> {
    let mut combined = String::with_capacity(INDEX_CSS.len() + ICON_FONT_CSS.len());
    combined.push_str(INDEX_CSS);
    combined.push_str(ICON_FONT_CSS);
    parse_stylesheet(&combined)
}
