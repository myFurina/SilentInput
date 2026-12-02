use std::net::IpAddr;

use ipnet::IpNet;

use crate::i18n::{Locale, LocalizedText};

use crate::config::SilentInputConfig;

/// Canonicalize IPv4-mapped IPv6 addresses (`::ffff:192.168.1.50` -> `192.168.1.50`).
pub fn normalize_ip_str(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Ok(ip) = trimmed.parse::<IpAddr>() {
        return ip.to_canonical().to_string();
    }
    trimmed.to_string()
}

fn fnmatch_simple(text: &str, pattern: &str) -> bool {
    let t: Vec<char> = text.chars().collect();
    let p: Vec<char> = pattern.chars().collect();
    let (mut ti, mut pi) = (0usize, 0usize);
    let (mut star_pi, mut match_ti) = (None, 0usize);

    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            ti += 1;
            pi += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_pi = Some(pi);
            match_ti = ti;
            pi += 1;
        } else if let Some(sp) = star_pi {
            pi = sp + 1;
            match_ti += 1;
            ti = match_ti;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

pub fn match_ip_pattern(ip_str: &str, pattern: &str) -> bool {
    let pattern = pattern.trim();
    if pattern.is_empty() {
        return false;
    }
    if matches!(pattern, "*" | "all" | "0.0.0.0/0") {
        return true;
    }

    let normalized_ip = normalize_ip_str(ip_str);
    if pattern.contains('/') {
        if let (Ok(ip), Ok(net)) = (normalized_ip.parse::<IpAddr>(), pattern.parse::<IpNet>()) {
            return net.contains(&ip);
        }
    }
    fnmatch_simple(&normalized_ip, pattern)
}

pub fn is_localhost_ip(client_ip: &str) -> bool {
    let normalized = normalize_ip_str(client_ip);
    matches!(normalized.as_str(), "127.0.0.1" | "::1" | "localhost")
}

pub fn is_ip_allowed(client_ip: &str, config: &SilentInputConfig) -> bool {
    let trimmed = client_ip.trim();
    if trimmed.is_empty() {
        return false;
    }
    if is_localhost_ip(trimmed) {
        return true;
    }
    if config
        .blacklist
        .iter()
        .any(|pat| match_ip_pattern(trimmed, pat))
    {
        return false;
    }

    match config.access_control_mode.as_str() {
        "localhost_only" => false,
        "all" | "blacklist" => true,
        "whitelist" => {
            if config.whitelist.is_empty() {
                return false;
            }
            config
                .whitelist
                .iter()
                .any(|pat| match_ip_pattern(trimmed, pat))
        }
        _ => true,
    }
}

/// Add a canonicalized IP or pattern to permanent blacklist, returning `Ok(true)` if inserted,
/// `Ok(false)` if already present, or `Err(reason)` if empty/localhost/invalid.
pub fn add_permanent_blacklist_ip(
    blacklist: &mut Vec<String>,
    raw_ip: &str,
) -> Result<bool, &'static str> {
    let normalized = normalize_ip_str(raw_ip);
    if normalized.is_empty() {
        return Err("IP cannot be empty");
    }
    if is_localhost_ip(&normalized) {
        return Err("Cannot block localhost USB interface");
    }
    validate_ip_pattern(&normalized)?;
    if blacklist
        .iter()
        .any(|existing| normalize_ip_str(existing) == normalized)
    {
        return Ok(false);
    }
    blacklist.push(normalized);
    Ok(true)
}

/// Remove an IP or pattern from permanent blacklist. Returns `true` if any entry was removed.
pub fn remove_permanent_blacklist_ip(blacklist: &mut Vec<String>, raw_ip: &str) -> bool {
    let trimmed = raw_ip.trim();
    if trimmed.is_empty() {
        return false;
    }
    let normalized = normalize_ip_str(trimmed);
    let before = blacklist.len();
    blacklist.retain(|existing| {
        existing.trim() != trimmed && normalize_ip_str(existing) != normalized
    });
    blacklist.len() != before
}

pub fn get_bind_addresses(config: &SilentInputConfig) -> Vec<String> {
    if config.access_control_mode == "localhost_only" {
        vec!["127.0.0.1".to_string()]
    } else {
        vec!["0.0.0.0".to_string()]
    }
}

const ERR_RULE_EMPTY: LocalizedText = LocalizedText::new(
    "规则不能为空",
    "規則不能為空",
    "Rule cannot be empty",
    "Reguła nie może być pusta",
);
const ERR_INVALID_CIDR: LocalizedText = LocalizedText::new(
    "无效的 CIDR 子网格式 (如 172.16.0.0/12)",
    "無效的 CIDR 子網格式 (如 172.16.0.0/12)",
    "Invalid CIDR subnet format (e.g. 172.16.0.0/12)",
    "Nieprawidłowy format podsieci CIDR (np. 172.16.0.0/12)",
);
const ERR_INVALID_IP_FORMAT: LocalizedText = LocalizedText::new(
    "无效的 IP/网段格式 (支持单个IP、192.168.* 通配符或 CIDR 如 172.16.0.0/12)",
    "無效的 IP/網段格式 (支援單一 IP、192.168.* 萬用字元或 CIDR 如 172.16.0.0/12)",
    "Invalid IP/subnet format (single IP, 192.168.* wildcard, or CIDR like 172.16.0.0/12)",
    "Nieprawidłowy format IP/podsieci (pojedyncze IP, maska 192.168.* lub CIDR np. 172.16.0.0/12)",
);

/// Validate a single IP rule pattern entered by the user.
/// Returns Ok(()) if the pattern is recognized, or Err(reason) if malformed.
pub fn validate_ip_pattern_text(pattern: &str) -> Result<(), &'static LocalizedText> {
    let p = pattern.trim();
    if p.is_empty() {
        return Err(&ERR_RULE_EMPTY);
    }
    if matches!(p, "*" | "all" | "0.0.0.0/0") {
        return Ok(());
    }
    // Single valid IPv4 or IPv6
    if p.parse::<IpAddr>().is_ok() {
        return Ok(());
    }
    // Standard CIDR notation (e.g. 172.16.0.0/12)
    if p.contains('/') {
        return if p.parse::<IpNet>().is_ok() {
            Ok(())
        } else {
            Err(&ERR_INVALID_CIDR)
        };
    }
    // Wildcard pattern (e.g. 192.168.*, 10.*, 10.17.*)
    let parts: Vec<&str> = p.split('.').collect();
    if parts.len() >= 2 && parts.len() <= 4 {
        let mut had_wildcard = false;
        let mut valid = true;
        for (i, &part) in parts.iter().enumerate() {
            if part == "*" {
                if i == 0 {
                    // "*.*" or similar is discouraged; use "*" instead
                    valid = false;
                    break;
                }
                had_wildcard = true;
            } else if had_wildcard {
                // Cannot have numbers after a wildcard (e.g. 192.*.1 is invalid)
                valid = false;
                break;
            } else if part.parse::<u8>().is_err() {
                valid = false;
                break;
            }
        }
        if valid && had_wildcard {
            return Ok(());
        }
    }

    Err(&ERR_INVALID_IP_FORMAT)
}

pub fn validate_ip_pattern(pattern: &str) -> Result<(), &'static str> {
    validate_ip_pattern_text(pattern).map_err(|t| t.zh_hans)
}

/// Check a list of IP rules and return a list of (invalid_item, reason) localized for `locale`.
pub fn find_invalid_ip_patterns_for(items: &[String], locale: Locale) -> Vec<(String, &'static str)> {
    items
        .iter()
        .filter_map(|s| {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                validate_ip_pattern_text(trimmed)
                    .err()
                    .map(|err| (trimmed.to_string(), err.get(locale)))
            }
        })
        .collect()
}

pub fn find_invalid_ip_patterns(items: &[String]) -> Vec<(String, &'static str)> {
    find_invalid_ip_patterns_for(items, Locale::ZhHans)
}

/// Canonicalize a Bluetooth device identifier (`"Bluetooth(/org/bluez/hci0/dev_aa_bb_cc_dd_ee_ff)"`,
/// `"aa-bb-cc-dd-ee-ff"`, etc.) into uppercase `AA:BB:CC:DD:EE:FF`.
pub fn normalize_bluetooth_mac(raw: &str) -> String {
    let trimmed = raw.trim();
    let candidate = trimmed
        .strip_prefix("Bluetooth(")
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(trimmed);
    let tail = if let Some(idx) = candidate.rfind("/dev_") {
        &candidate[idx + 5..]
    } else {
        candidate
    };
    tail.trim()
        .replace(['_', '-'], ":")
        .to_ascii_uppercase()
}

pub fn is_valid_bluetooth_mac(raw: &str) -> bool {
    let mac = normalize_bluetooth_mac(raw);
    let parts: Vec<&str> = mac.split(':').collect();
    parts.len() == 6
        && parts
            .iter()
            .all(|part| part.len() == 2 && part.chars().all(|c| c.is_ascii_hexdigit()))
}

pub fn is_bluetooth_device_blocked(mac: &str, config: &SilentInputConfig) -> bool {
    let normalized = normalize_bluetooth_mac(mac);
    if normalized.is_empty() {
        return false;
    }
    config
        .blocked_bluetooth_devices
        .iter()
        .any(|existing| normalize_bluetooth_mac(existing) == normalized)
}

pub fn add_permanent_blocked_bluetooth_device(
    blocked: &mut Vec<String>,
    raw_mac: &str,
) -> Result<bool, &'static str> {
    let normalized = normalize_bluetooth_mac(raw_mac);
    if !is_valid_bluetooth_mac(&normalized) {
        return Err("Invalid Bluetooth MAC address");
    }
    if blocked
        .iter()
        .any(|existing| normalize_bluetooth_mac(existing) == normalized)
    {
        return Ok(false);
    }
    blocked.push(normalized);
    Ok(true)
}

pub fn remove_permanent_blocked_bluetooth_device(blocked: &mut Vec<String>, raw_mac: &str) -> bool {
    let normalized = normalize_bluetooth_mac(raw_mac);
    if normalized.is_empty() {
        return false;
    }
    let before = blocked.len();
    blocked.retain(|existing| normalize_bluetooth_mac(existing) != normalized);
    blocked.len() != before
}
