use std::collections::HashMap;
use std::fs;
use std::net::SocketAddr;
use std::path::Path;
use std::process::Command;

use nix::ifaddrs::getifaddrs;

use crate::types::NetworkMetrics;

#[derive(Debug, Clone, Default)]
pub struct NetBytesRaw {
    pub rx_bytes: u64,
    pub tx_bytes: u64,
}

pub fn discover_physical_nics() -> Vec<String> {
    let Ok(entries) = fs::read_dir("/sys/class/net") else {
        return Vec::new();
    };
    let mut nics: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            // Only real physical devices have /sys/class/net/<iface>/device (excludes lo, docker0, veth*).
            if e.path().join("device").exists() {
                Some(name)
            } else {
                None
            }
        })
        .collect();
    nics.sort();
    nics
}

pub fn read_net_counters(nics: &[String]) -> HashMap<String, NetBytesRaw> {
    let mut map = HashMap::new();
    for nic in nics {
        let base = Path::new("/sys/class/net").join(nic).join("statistics");
        let rx = fs::read_to_string(base.join("rx_bytes"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0);
        let tx = fs::read_to_string(base.join("tx_bytes"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .unwrap_or(0);
        map.insert(
            nic.clone(),
            NetBytesRaw {
                rx_bytes: rx,
                tx_bytes: tx,
            },
        );
    }
    map
}

fn read_ip_map() -> HashMap<String, (Option<String>, Option<String>)> {
    let mut map: HashMap<String, (Option<String>, Option<String>)> = HashMap::new();
    let Ok(addrs) = getifaddrs() else {
        return map;
    };
    for ifaddr in addrs {
        let Some(addr) = ifaddr.address else {
            continue;
        };
        let entry = map.entry(ifaddr.interface_name).or_insert((None, None));
        if let Some(v4) = addr.as_sockaddr_in() {
            if entry.0.is_none() {
                let ip = SocketAddr::V4(std::net::SocketAddrV4::new(v4.ip(), 0)).ip();
                entry.0 = Some(ip.to_string());
            }
        } else if let Some(v6) = addr.as_sockaddr_in6() {
            let ip = v6.ip();
            if entry.1.is_none() && !ip.is_unicast_link_local() {
                entry.1 = Some(ip.to_string());
            }
        }
    }
    map
}

pub fn parse_proc_net_wireless(raw: &str) -> HashMap<String, u8> {
    let mut map = HashMap::new();
    for line in raw.lines().skip(2) {
        let Some((iface, rest)) = line.split_once(':') else {
            continue;
        };
        let link = rest
            .split_whitespace()
            .nth(1)
            .and_then(|v| v.trim_end_matches('.').parse::<f32>().ok())
            .unwrap_or(0.0);
        let pct = ((link / 70.0) * 100.0).clamp(0.0, 100.0).round() as u8;
        map.insert(iface.trim().to_string(), pct);
    }
    map
}

fn read_wifi_link_info(iface: &str) -> (Option<String>, Option<u32>) {
    let Ok(out) = Command::new("iw").args(["dev", iface, "link"]).output() else {
        return (None, None);
    };
    if !out.status.success() {
        return (None, None);
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut ssid = None;
    let mut mbps = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(s) = trimmed.strip_prefix("SSID:") {
            ssid = Some(s.trim().to_string());
        } else if let Some(b) = trimmed
            .strip_prefix("rx bitrate:")
            .or_else(|| trimmed.strip_prefix("tx bitrate:"))
        {
            if mbps.is_none() {
                if let Some(val) = b
                    .split_whitespace()
                    .next()
                    .and_then(|n| n.parse::<f32>().ok())
                {
                    mbps = Some(val.round() as u32);
                }
            }
        }
    }
    (ssid, mbps)
}

pub fn compute_network_metrics<S: std::hash::BuildHasher>(
    nics: &[String],
    prev: &HashMap<String, NetBytesRaw, S>,
    curr: &HashMap<String, NetBytesRaw, S>,
    interval_ms: u64,
) -> Vec<NetworkMetrics> {
    let dt_secs = (interval_ms.max(1) as f64) / 1000.0;
    let ips = read_ip_map();
    let wireless_raw = fs::read_to_string("/proc/net/wireless").unwrap_or_default();
    let signals = parse_proc_net_wireless(&wireless_raw);

    nics.iter()
        .map(|nic| {
            let base = Path::new("/sys/class/net").join(nic);
            let is_wifi = base.join("wireless").exists();
            let kind = if is_wifi { "Wi-Fi" } else { "Ethernet" }.to_string();
            let operstate = fs::read_to_string(base.join("operstate"))
                .map_or_else(|_| "unknown".to_string(), |s| s.trim().to_string());

            let sysfs_speed = fs::read_to_string(base.join("speed"))
                .ok()
                .and_then(|s| s.trim().parse::<i32>().ok())
                .filter(|&v| v > 0)
                .map(|v| v as u32);

            let (ssid, wifi_speed) = if is_wifi && operstate == "up" {
                read_wifi_link_info(nic)
            } else {
                (None, None)
            };

            let (ipv4, ipv6) = ips.get(nic).cloned().unwrap_or((None, None));
            let (rx_bps, tx_bps) = match (prev.get(nic), curr.get(nic)) {
                (Some(p), Some(c)) => {
                    let drx = c.rx_bytes.saturating_sub(p.rx_bytes);
                    let dtx = c.tx_bytes.saturating_sub(p.tx_bytes);
                    ((drx as f64 * 8.0) / dt_secs, (dtx as f64 * 8.0) / dt_secs)
                }
                _ => (0.0, 0.0),
            };

            NetworkMetrics {
                interface: nic.clone(),
                kind,
                operstate,
                ssid,
                ipv4,
                ipv6,
                link_speed_mbps: sysfs_speed.or(wifi_speed),
                signal_pct: signals.get(nic).copied(),
                rx_bps,
                tx_bps,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_wireless_signal_percentage() {
        let sample = "\
Inter-| sta-|   Quality        |   Discarded packets
 face | tus | link level noise |  nwid  crypt   frag
wlan0: 0000   56.  -54.  -256        0      0      0
";
        let sig = parse_proc_net_wireless(sample);
        assert_eq!(sig.get("wlan0").copied(), Some(80));
    }
}
