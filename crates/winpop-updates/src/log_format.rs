pub(crate) fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if ('@'..='~').contains(&next) {
                    break;
                }
            }
            continue;
        }
        out.push(ch);
    }
    out
}

pub(crate) fn normalize_log_line(line: &str) -> Option<String> {
    let cleaned = strip_ansi(line);
    cleaned
        .rsplit('\r')
        .map(str::trim_end)
        .find(|s| !s.is_empty())
        .map(str::to_string)
}

fn is_bar_char(c: char) -> bool {
    matches!(
        c,
        '█' | '▏'
            | '▎'
            | '▍'
            | '▌'
            | '▋'
            | '▊'
            | '▉'
            | '▓'
            | '▒'
            | '░'
            | '━'
            | '╸'
            | '╺'
    )
}

fn strip_spinner_prefix(line: &str) -> Option<&str> {
    let bytes = line.as_bytes();
    if bytes.len() >= 4
        && bytes[0] == b'['
        && matches!(bytes[1], b'|' | b'/' | b'-' | b'\\' | b'+')
        && bytes[2] == b']'
        && bytes[3] == b' '
    {
        Some(&line[4..])
    } else {
        None
    }
}

fn collapse_repeated_status_word(rest: &str) -> String {
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    if tokens.len() >= 2 && tokens[0].eq_ignore_ascii_case(tokens[1]) {
        let mut out = String::with_capacity(rest.len());
        out.push_str(tokens[0]);
        for tok in &tokens[2..] {
            out.push(' ');
            out.push_str(tok);
        }
        out
    } else {
        tokens.join(" ")
    }
}

fn parse_step_ratio(line: &str) -> Option<(usize, usize, String)> {
    let rest = line
        .strip_prefix("Updating ")
        .or_else(|| line.strip_prefix("Installing "))?;
    let verb = if line.starts_with("Updating ") {
        "Updating"
    } else {
        "Installing"
    };
    let ratio = rest.split(['…', '.', ' ']).next()?;
    let (n_str, m_str) = ratio.split_once('/')?;
    let n = n_str.parse::<usize>().ok()?;
    let m = m_str.parse::<usize>().ok()?;
    if m == 0 || n == 0 || n > m {
        return None;
    }
    Some((n, m, format!("{verb} {n}/{m}")))
}

fn find_percent_token(line: &str) -> Option<u8> {
    for tok in line.split_whitespace() {
        if let Some(num) = tok.strip_suffix('%') {
            if !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) {
                if let Ok(val) = num.parse::<u8>() {
                    return Some(val.min(100));
                }
            }
        }
    }
    None
}

pub(crate) fn parse_progress_percent(line: &str) -> Option<(u8, String)> {
    if line.starts_with("ERROR:")
        || line.starts_with("Error:")
        || line.starts_with("Done:")
        || line.starts_with("Finished:")
    {
        return None;
    }
    if let Some((n, m, step_label)) = parse_step_ratio(line) {
        let item_pct = find_percent_token(line).unwrap_or(0);
        let scaled = ((n - 1)
            .saturating_mul(100)
            .saturating_add(usize::from(item_pct)))
            / m;
        #[allow(clippy::cast_possible_truncation)]
        return Some((scaled.min(100) as u8, step_label));
    }
    let first = line.split_whitespace().next()?;
    if let Some(num) = first.strip_suffix('%') {
        if !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) {
            let pct = num.parse::<u8>().ok()?.min(100);
            let rest = line[first.len()..].trim();
            return Some((pct, rest.to_string()));
        }
    }
    if line.chars().any(is_bar_char) {
        let pct = find_percent_token(line)?;
        return Some((pct, String::new()));
    }
    None
}

pub(crate) fn clean_log_line(raw: &str) -> Option<String> {
    let stripped = strip_ansi(raw);
    let trimmed = stripped.trim_end();
    if trimmed.is_empty() {
        return None;
    }
    let without_prompt = trimmed
        .trim_start()
        .strip_prefix("Do you want to continue [Y/n]?")
        .map_or(trimmed, str::trim_start);
    if without_prompt.trim().is_empty() {
        return None;
    }
    if without_prompt.chars().any(is_bar_char) {
        let compact: String = without_prompt
            .chars()
            .filter(|c| !is_bar_char(*c))
            .collect();
        let joined = compact.split_whitespace().collect::<Vec<_>>().join(" ");
        return (!joined.is_empty()).then_some(joined);
    }
    let Some(after_spinner) = strip_spinner_prefix(without_prompt) else {
        return Some(without_prompt.to_string());
    };
    let mut parts = after_spinner.split_whitespace();
    let pct_tok = parts.next()?;
    let rest: String = parts.collect::<Vec<_>>().join(" ");
    if pct_tok.ends_with('%') && !rest.is_empty() {
        let collapsed = collapse_repeated_status_word(&rest);
        Some(format!("{pct_tok} {collapsed}"))
    } else if rest.is_empty() {
        Some(pct_tok.to_string())
    } else {
        Some(format!("{pct_tok} {rest}"))
    }
}

pub(crate) fn progress_dedup_key(cleaned: &str) -> Option<String> {
    if cleaned.starts_with("ERROR:")
        || cleaned.starts_with("Error:")
        || cleaned.starts_with("Done:")
        || cleaned.starts_with("Finished:")
    {
        return None;
    }
    if let Some((_n, _m, step_label)) = parse_step_ratio(cleaned) {
        if let Some(pct) = find_percent_token(cleaned) {
            return Some(format!("fp|{step_label}|{}", pct / 25));
        }
        return Some(format!("fp-step|{step_label}"));
    }
    if let Some((pct_tok, rest)) = cleaned.split_once(' ') {
        if pct_tok == "100%" || pct_tok == "---%" {
            return Some(cleaned.to_string());
        }
        if pct_tok.ends_with('%')
            && pct_tok[..pct_tok.len() - 1]
                .bytes()
                .all(|b| b.is_ascii_digit())
        {
            let stage = rest.split(" (").next().unwrap_or(rest).trim();
            return Some(format!("{pct_tok}|{stage}"));
        }
    }
    Some(cleaned.to_string())
}

#[cfg(test)]
mod tests {
    use super::{
        clean_log_line, normalize_log_line, parse_progress_percent, progress_dedup_key, strip_ansi,
    };

    #[test]
    fn strips_ansi_and_normalizes_cr() {
        assert_eq!(
            strip_ansi("[/]  10% \x1b[1mDownloading\x1b[0m"),
            "[/]  10% Downloading"
        );
        assert_eq!(
            normalize_log_line("Reading... 0%\rReading... 50%\r\x1b[1mDone\x1b[0m\r"),
            Some(String::from("Done"))
        );
        assert_eq!(normalize_log_line("  \r  "), None);
    }

    #[test]
    fn cleans_aptdcon_prompt_spinners_and_doubled_status() {
        assert_eq!(clean_log_line("Do you want to continue [Y/n]?"), None);
        assert_eq!(
            clean_log_line("Do you want to continue [Y/n]?  Queuing"),
            Some(String::from("Queuing"))
        );
        assert_eq!(
            clean_log_line(
                "[/]  42% \x1b[1mDownloading\x1b[0m Downloading code (Downloaded 1.2MB)"
            ),
            Some(String::from("42% Downloading code (Downloaded 1.2MB)"))
        );
        assert_eq!(
            clean_log_line("[+] 100%  \x1b[1mSuccessful\x1b[0m   "),
            Some(String::from("100% Successful"))
        );
    }

    #[test]
    fn parses_and_dedups_flatpak_and_aptdcon_progress() {
        let f1 = clean_log_line("Updating 4/8... ████████ 51% 10.4 kB/s").unwrap();
        let f2 = clean_log_line("Updating 4/8... ████████ 56% 12.1 kB/s").unwrap();
        let f3 = clean_log_line("Updating 4/8... ████████ 80% 14.0 kB/s").unwrap();
        assert_eq!(f1, "Updating 4/8... 51% 10.4 kB/s");
        assert_eq!(progress_dedup_key(&f1), progress_dedup_key(&f2));
        assert_ne!(progress_dedup_key(&f2), progress_dedup_key(&f3));
        assert_eq!(
            parse_progress_percent(&f3),
            Some((47, String::from("Updating 4/8")))
        );
        assert_eq!(
            parse_progress_percent("42% Downloading code"),
            Some((42, String::from("Downloading code")))
        );
        assert_eq!(progress_dedup_key("ERROR: Lock held"), None);
        assert_eq!(progress_dedup_key("Done: updated 1 item(s) via APT."), None);
        assert_eq!(
            progress_dedup_key("Finished: 1 update(s) completed successfully."),
            None
        );
    }
}
