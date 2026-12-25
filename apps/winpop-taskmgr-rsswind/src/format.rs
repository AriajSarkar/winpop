//! Formatting utilities ported verbatim from `apps/winpop-taskmgr/src/lib/format.ts`.

/// Unit basis matching Task Manager's `UnitMode` (`binary` = Windows GiB labeled GB, `decimal` = SI GB).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UnitMode {
    #[default]
    Binary,
    Decimal,
}

impl UnitMode {
    #[must_use]
    pub const fn footer_label(self) -> &'static str {
        match self {
            Self::Binary => "Binary GiB",
            Self::Decimal => "Decimal SI",
        }
    }
}

/// Clamps and formats a percentage within `0..=100`.
#[must_use]
pub fn format_pct(val: f32, decimals: usize) -> String {
    let safe = if val.is_finite() {
        val.clamp(0.0, 100.0)
    } else {
        0.0
    };
    format!("{safe:.decimals$}%")
}

/// Windows 11-style percentage string (`0%` when below `0.05`, else `X.X%`).
#[must_use]
pub fn format_win_pct(val: f32) -> String {
    let safe = if val.is_finite() {
        val.clamp(0.0, 100.0)
    } else {
        0.0
    };
    if safe < 0.05 {
        "0%".to_owned()
    } else {
        format!("{safe:.1}%")
    }
}

/// Formats byte counts matching `formatBytes` (`6.8 GB` / `68.5 MB` in binary mode).
#[must_use]
pub fn format_bytes(bytes: u64, unit_mode: UnitMode) -> String {
    if bytes == 0 {
        return "0 MB".to_owned();
    }
    let div = match unit_mode {
        UnitMode::Decimal => 1000.0_f64,
        UnitMode::Binary => 1024.0_f64,
    };
    #[allow(clippy::cast_precision_loss)]
    let mb = bytes as f64 / (div * div);
    if mb < div {
        format!("{mb:.1} MB")
    } else {
        let gb = mb / div;
        match unit_mode {
            UnitMode::Decimal => format!("{gb:.2} GB"),
            UnitMode::Binary => format!("{gb:.1} GB"),
        }
    }
}

/// Formats CPU cache sizes as `KB` or `MB`, or an em-dash when absent.
#[must_use]
pub fn format_cache_size(bytes: u64) -> String {
    if bytes == 0 {
        return "—".to_owned();
    }
    #[allow(clippy::cast_precision_loss)]
    let kib = bytes as f64 / 1024.0;
    if kib < 1024.0 {
        format!("{} KB", kib.round())
    } else {
        format!("{:.1} MB", kib / 1024.0)
    }
}

/// Formats disk transfer throughput matching `formatDiskRate`.
#[must_use]
pub fn format_disk_rate(bytes_per_sec: f64) -> String {
    if !bytes_per_sec.is_finite() || bytes_per_sec <= 512.0 {
        return "0 MB/s".to_owned();
    }
    let mb = bytes_per_sec / (1024.0 * 1024.0);
    if mb < 0.1 {
        "0.1 MB/s".to_owned()
    } else {
        format!("{mb:.1} MB/s")
    }
}

/// Formats network throughput in `Kbps` or `Mbps` matching `formatNetRate`.
#[must_use]
pub fn format_net_rate(bps: f64) -> String {
    if !bps.is_finite() || bps < 100.0 {
        return "0 Mbps".to_owned();
    }
    let kbps = bps / 1000.0;
    if kbps < 1000.0 {
        format!("{kbps:.0} Kbps")
    } else {
        format!("{:.1} Mbps", kbps / 1000.0)
    }
}

/// Formats system uptime as `D:HH:MM:SS`.
#[must_use]
pub fn format_uptime(secs: u64) -> String {
    let d = secs / 86_400;
    let h = (secs % 86_400) / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    format!("{d}:{h:02}:{m:02}:{s:02}")
}

/// Formats accumulated CPU time as `H:MM:SS`.
#[must_use]
pub fn format_cpu_duration(secs: f64) -> String {
    let whole = if secs.is_finite() && secs > 0.0 {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        {
            secs.floor() as u64
        }
    } else {
        0
    };
    let h = whole / 3600;
    let m = (whole % 3600) / 60;
    let s = whole % 60;
    format!("{h}:{m:02}:{s:02}")
}

/// Returns the CSS variable name for heatmap background tint matching `heatBackground`.
#[must_use]
pub fn heat_var(ratio: f64) -> Option<&'static str> {
    if !ratio.is_finite() || ratio < 0.03 {
        None
    } else if ratio < 0.14 {
        Some("var(--wtm-heat-1)")
    } else if ratio < 0.35 {
        Some("var(--wtm-heat-2)")
    } else {
        Some("var(--wtm-heat-3)")
    }
}

/// Returns the Tailwind v4 utility class matching `heat_var` thresholds.
#[must_use]
pub fn heat_bg_class(ratio: f64) -> &'static str {
    match heat_var(ratio) {
        Some("var(--wtm-heat-1)") => "bg-(--wtm-heat-1)",
        Some("var(--wtm-heat-2)") => "bg-(--wtm-heat-2)",
        Some("var(--wtm-heat-3)") => "bg-(--wtm-heat-3)",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_percentages_matching_ts_tests() {
        assert_eq!(format_pct(42.34, 1), "42.3%");
        assert_eq!(format_pct(-5.0, 1), "0.0%");
        assert_eq!(format_pct(140.0, 1), "100.0%");
        assert_eq!(format_pct(f32::NAN, 0), "0%");
        assert_eq!(format_win_pct(0.01), "0%");
        assert_eq!(format_win_pct(12.5), "12.5%");
    }

    #[test]
    fn formats_bytes_rates_and_cache_matching_ts_tests() {
        assert_eq!(format_bytes(0, UnitMode::Binary), "0 MB");
        assert_eq!(format_bytes(512 * 1024 * 1024, UnitMode::Binary), "512.0 MB");
        assert_eq!(
            format_bytes(2_684_354_560, UnitMode::Binary),
            "2.5 GB"
        );
        assert_eq!(format_bytes(16_430_000_000, UnitMode::Decimal), "16.43 GB");
        assert_eq!(format_cache_size(0), "—");
        assert_eq!(format_cache_size(320 * 1024), "320 KB");
        assert_eq!(format_cache_size(1088 * 1024), "1.1 MB");
        assert_eq!(format_cache_size(9 * 1024 * 1024), "9.0 MB");
        assert_eq!(format_disk_rate(0.0), "0 MB/s");
        assert_eq!(format_disk_rate(15.0 * 1024.0 * 1024.0), "15.0 MB/s");
        assert_eq!(format_disk_rate(2048.0), "0.1 MB/s");
        assert_eq!(format_net_rate(50.0), "0 Mbps");
        assert_eq!(format_net_rate(250_000.0), "250 Kbps");
        assert_eq!(format_net_rate(2_500_000.0), "2.5 Mbps");
    }

    #[test]
    fn formats_uptime_duration_and_heat_thresholds() {
        assert_eq!(format_uptime(90_061), "1:01:01:01");
        assert_eq!(format_cpu_duration(3_725.8), "1:02:05");
        assert_eq!(heat_var(0.01), None);
        assert_eq!(heat_var(0.03), Some("var(--wtm-heat-1)"));
        assert_eq!(heat_var(0.1), Some("var(--wtm-heat-1)"));
        assert_eq!(heat_var(0.14), Some("var(--wtm-heat-2)"));
        assert_eq!(heat_var(0.3), Some("var(--wtm-heat-2)"));
        assert_eq!(heat_var(0.35), Some("var(--wtm-heat-3)"));
        assert_eq!(heat_var(0.6), Some("var(--wtm-heat-3)"));
    }
}
