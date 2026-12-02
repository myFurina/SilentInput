use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use subtle::ConstantTimeEq;

use crate::i18n::{ltxt, Locale};
use crate::paths::SilentInputPaths;

static CONFIG_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn config_mutex() -> &'static Mutex<()> {
    CONFIG_LOCK.get_or_init(|| Mutex::new(()))
}

pub fn default_port() -> u16 {
    53318
}

pub fn default_token_expire_mode() -> String {
    "1h".to_string()
}

pub fn default_true() -> bool {
    true
}

pub fn default_access_control_mode() -> String {
    "localhost_only".to_string()
}

pub fn default_whitelist() -> Vec<String> {
    vec![
        "127.0.0.1".to_string(),
        "10.*".to_string(),
        "192.168.*".to_string(),
        "100.64.0.0/10".to_string(),
        "172.16.0.0/12".to_string(),
    ]
}

pub fn default_gui_language() -> String {
    "system".to_string()
}

pub fn default_gui_theme() -> String {
    "system".to_string()
}

pub fn default_gui_light_theme_preset() -> String {
    "default_light".to_string()
}

pub fn default_gui_dark_theme_preset() -> String {
    "default_dark".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SilentInputConfig {
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub auth_token: String,
    #[serde(default)]
    pub token_created_at: f64,
    #[serde(default = "default_token_expire_mode")]
    pub token_expire_mode: String,
    #[serde(default = "default_true")]
    pub enable_tls: bool,
    #[serde(default = "default_true")]
    pub allow_usb_unauthenticated: bool,
    #[serde(default = "default_true")]
    pub restore_clipboard: bool,
    #[serde(default = "default_true")]
    pub allow_clipboard_read: bool,
    #[serde(default = "default_true")]
    pub enable_udp_mouse: bool,
    #[serde(default = "default_access_control_mode")]
    pub access_control_mode: String,
    #[serde(default = "default_whitelist")]
    pub whitelist: Vec<String>,
    #[serde(default)]
    pub blacklist: Vec<String>,
    #[serde(default)]
    pub blocked_bluetooth_devices: Vec<String>,
    #[serde(default = "default_gui_language")]
    pub gui_language: String,
    #[serde(default = "default_gui_theme")]
    pub gui_theme: String,
    #[serde(default = "default_gui_light_theme_preset")]
    pub gui_light_theme_preset: String,
    #[serde(default = "default_gui_dark_theme_preset")]
    pub gui_dark_theme_preset: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for SilentInputConfig {
    fn default() -> Self {
        Self {
            port: default_port(),
            auth_token: String::new(),
            token_created_at: 0.0,
            token_expire_mode: default_token_expire_mode(),
            enable_tls: true,
            allow_usb_unauthenticated: true,
            restore_clipboard: true,
            allow_clipboard_read: true,
            enable_udp_mouse: true,
            access_control_mode: default_access_control_mode(),
            whitelist: default_whitelist(),
            blacklist: Vec::new(),
            blocked_bluetooth_devices: Vec::new(),
            gui_language: default_gui_language(),
            gui_theme: default_gui_theme(),
            gui_light_theme_preset: default_gui_light_theme_preset(),
            gui_dark_theme_preset: default_gui_dark_theme_preset(),
            extra: Map::new(),
        }
    }
}

pub fn unix_timestamp_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub const TOKEN_PREFIX: &str = "si_";
pub const STRONG_TOKEN_LEN: usize = 46;

pub fn encode_base64_std(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[(triple >> 18) & 0x3f] as char);
        out.push(TABLE[(triple >> 12) & 0x3f] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(triple >> 6) & 0x3f] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[triple & 0x3f] as char
        } else {
            '='
        });
    }
    out
}

pub fn decode_base64_std(input: &str) -> Option<Vec<u8>> {
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if clean.is_empty() || !clean.len().is_multiple_of(4) {
        return None;
    }
    let val = |c: u8| -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let mut out = Vec::with_capacity((clean.len() / 4) * 3);
    for (idx, chunk) in clean.chunks(4).enumerate() {
        let is_last = (idx + 1) * 4 == clean.len();
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        let pad2 = chunk[2] == b'=';
        let pad3 = chunk[3] == b'=';
        if (pad2 || pad3) && !is_last {
            return None;
        }
        if pad2 && !pad3 {
            return None;
        }
        let c = if pad2 { 0 } else { val(chunk[2])? };
        let d = if pad3 { 0 } else { val(chunk[3])? };
        let t = (a << 18) | (b << 12) | (c << 6) | d;
        out.push(((t >> 16) & 0xff) as u8);
        if !pad2 {
            out.push(((t >> 8) & 0xff) as u8);
        }
        if !pad3 {
            out.push((t & 0xff) as u8);
        }
    }
    Some(out)
}

pub fn encode_base64url_nopad(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[(triple >> 18) & 0x3f] as char);
        out.push(TABLE[(triple >> 12) & 0x3f] as char);
        if chunk.len() > 1 {
            out.push(TABLE[(triple >> 6) & 0x3f] as char);
        }
        if chunk.len() > 2 {
            out.push(TABLE[triple & 0x3f] as char);
        }
    }
    out
}

pub fn generate_pairing_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    format!("{TOKEN_PREFIX}{}", encode_base64url_nopad(&bytes))
}

pub fn is_valid_strong_token(token: &str) -> bool {
    let t = token.trim();
    let Some(body) = t.strip_prefix(TOKEN_PREFIX) else {
        return false;
    };
    if body.len() != 43 {
        return false;
    }
    let bytes = body.as_bytes();
    if !bytes
        .iter()
        .all(|b| matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'))
    {
        return false;
    }
    let last_val = match bytes[42] {
        b'A'..=b'Z' => bytes[42] - b'A',
        b'a'..=b'z' => bytes[42] - b'a' + 26,
        b'0'..=b'9' => bytes[42] - b'0' + 52,
        b'-' => 62,
        b'_' => 63,
        _ => return false,
    };
    (last_val & 0x03) == 0
}

pub fn generate_token_hex(byte_len: usize) -> String {
    let mut bytes = vec![0u8; byte_len];
    rand::thread_rng().fill_bytes(&mut bytes);
    let mut out = String::with_capacity(byte_len * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

pub fn constant_time_token_eq(provided: &str, expected: &str) -> bool {
    let p = provided.trim();
    let e = expected.trim();
    if p.is_empty() || e.is_empty() {
        return false;
    }
    bool::from(p.as_bytes().ct_eq(e.as_bytes()))
}

pub fn get_token_expire_seconds(mode: &str) -> u64 {
    match mode {
        "1h" => 3600,
        "24h" => 86_400,
        "7d" => 604_800,
        _ => 0,
    }
}

pub fn get_token_status_text_at(
    config: &SilentInputConfig,
    locale: Locale,
    now_secs: f64,
) -> String {
    let mode = config.token_expire_mode.as_str();
    if mode == "never" {
        return ltxt("永不过期", "永不過期", "Never expires", "Bez wygasania")
            .get(locale)
            .to_string();
    }

    let expire_sec = get_token_expire_seconds(mode);
    if expire_sec == 0 {
        return mode.to_string();
    }
    let created_at = config.token_created_at;
    if created_at <= 0.0 {
        return mode.to_string();
    }

    let elapsed = now_secs - created_at;
    let remaining = (expire_sec as f64) - elapsed;
    if remaining <= 0.0 {
        return ltxt(
            "{0} (已到期，下次连接时轮换)",
            "{0} (已到期，下次連線時輪換)",
            "{0} (expired, rotates on next connect)",
            "{0} (wygasł, zmiana przy kolejnym połączeniu)",
        )
        .fmt1(locale, &mode);
    }

    let total_secs = remaining as u64;
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    if hours > 0 {
        ltxt(
            "{0} (剩余 {1}小时{2}分)",
            "{0} (剩餘 {1}小時{2}分)",
            "{0} ({1}h {2}m left)",
            "{0} (pozostało {1}h {2}m)",
        )
        .fmt3(locale, &mode, &hours, &minutes)
    } else {
        ltxt(
            "{0} (剩余 {1}分钟)",
            "{0} (剩餘 {1}分鐘)",
            "{0} ({1}m left)",
            "{0} (pozostało {1}m)",
        )
        .fmt2(locale, &mode, &minutes)
    }
}

pub fn get_token_status_text(config: &SilentInputConfig, locale: Locale) -> String {
    get_token_status_text_at(config, locale, unix_timestamp_secs())
}

/// Concise countdown text for GUI settings where the duration dropdown is already shown.
pub fn get_token_remaining_text_at(
    config: &SilentInputConfig,
    locale: Locale,
    now_secs: f64,
) -> Option<String> {
    let mode = config.token_expire_mode.as_str();
    if mode == "never" {
        return None;
    }
    let expire_sec = get_token_expire_seconds(mode);
    if expire_sec == 0 || config.token_created_at <= 0.0 {
        return None;
    }
    let remaining = (expire_sec as f64) - (now_secs - config.token_created_at);
    if remaining <= 0.0 {
        return Some(
            ltxt(
                "已到期，下次连接时轮换",
                "已到期，下次連線時輪換",
                "Expired, rotates on next connect",
                "Wygasł, zmiana przy kolejnym połączeniu",
            )
            .get(locale)
            .to_string(),
        );
    }

    let total_secs = remaining as u64;
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    Some(if hours > 0 {
        ltxt(
            "剩余 {0}小时{1}分",
            "剩餘 {0}小時{1}分",
            "{0}h {1}m left",
            "Pozostało {0}h {1}m",
        )
        .fmt2(locale, &hours, &minutes)
    } else {
        ltxt(
            "剩余 {0}分钟",
            "剩餘 {0}分鐘",
            "{0}m left",
            "Pozostało {0}m",
        )
        .fmt1(locale, &minutes)
    })
}

pub fn get_token_remaining_text(config: &SilentInputConfig, locale: Locale) -> Option<String> {
    get_token_remaining_text_at(config, locale, unix_timestamp_secs())
}

pub fn ensure_config_dir_at(paths: &SilentInputPaths) -> std::io::Result<()> {
    fs::create_dir_all(&paths.config_dir)?;
    let _ = fs::set_permissions(&paths.config_dir, fs::Permissions::from_mode(0o700));
    Ok(())
}

pub fn atomic_write_private_file(dir: &Path, target: &Path, contents: &[u8]) -> std::io::Result<()> {
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let tmp_name = format!(".tmp.{pid}.{seq}.tmp");
    let tmp_path = dir.join(tmp_name);

    let write_res = (|| -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp_path)?;
        file.write_all(contents)?;
        file.sync_all()?;
        drop(file);
        let _ = fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o600));
        fs::rename(&tmp_path, target)?;
        Ok(())
    })();

    if write_res.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    write_res
}

fn check_and_rotate_token_locked(paths: &SilentInputPaths, config: &mut SilentInputConfig) -> bool {
    let expire_sec = get_token_expire_seconds(&config.token_expire_mode);
    let now = unix_timestamp_secs();

    let mut need_new = false;
    if !is_valid_strong_token(&config.auth_token) {
        need_new = true;
    } else if expire_sec > 0 {
        let created_at = config.token_created_at;
        if created_at <= 0.0 || (now - created_at) >= expire_sec as f64 {
            need_new = true;
        }
    }

    if need_new {
        config.auth_token = generate_pairing_token();
        config.token_created_at = now;
        let _ = save_config_unlocked(paths, config);
        return true;
    }
    false
}

fn save_config_unlocked(paths: &SilentInputPaths, config: &SilentInputConfig) -> std::io::Result<()> {
    ensure_config_dir_at(paths)?;
    let serialized = serde_json::to_string_pretty(config)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    atomic_write_private_file(&paths.config_dir, &paths.config_file(), serialized.as_bytes())
}

fn load_config_inner_at(paths: &SilentInputPaths, rotate_token: bool) -> SilentInputConfig {
    let _guard = config_mutex().lock().unwrap_or_else(|e| e.into_inner());
    let _ = ensure_config_dir_at(paths);

    let cfg_path = paths.config_file();
    let mut config = SilentInputConfig::default();

    if cfg_path.exists() {
        let _ = fs::set_permissions(&cfg_path, fs::Permissions::from_mode(0o600));
        match fs::read_to_string(&cfg_path) {
            Ok(raw) => match serde_json::from_str::<SilentInputConfig>(&raw) {
                Ok(parsed) => {
                    config = parsed;
                }
                Err(err) => {
                    eprintln!(
                        "[SilentInput Config] Warning: Failed to parse {}: {err}",
                        cfg_path.display()
                    );
                }
            },
            Err(err) => {
                eprintln!(
                    "[SilentInput Config] Warning: Failed to read {}: {err}",
                    cfg_path.display()
                );
            }
        }
    }

    if rotate_token {
        check_and_rotate_token_locked(paths, &mut config);
    }
    config
}

pub fn load_config_at(paths: &SilentInputPaths) -> SilentInputConfig {
    load_config_inner_at(paths, true)
}

pub fn load_config_without_rotation_at(paths: &SilentInputPaths) -> SilentInputConfig {
    load_config_inner_at(paths, false)
}

pub fn save_config_at(paths: &SilentInputPaths, config: &SilentInputConfig) -> std::io::Result<()> {
    let _guard = config_mutex().lock().unwrap_or_else(|e| e.into_inner());
    save_config_unlocked(paths, config)
}

pub fn regenerate_token_at(paths: &SilentInputPaths) -> String {
    let mut config = load_config_at(paths);
    let new_token = generate_pairing_token();
    config.auth_token = new_token.clone();
    config.token_created_at = unix_timestamp_secs();
    let _ = save_config_at(paths, &config);
    new_token
}

pub fn set_tls_enabled_at(paths: &SilentInputPaths, enable: bool) -> bool {
    let mut config = load_config_at(paths);
    config.enable_tls = enable;
    let _ = save_config_at(paths, &config);
    config.enable_tls
}

pub fn set_udp_mouse_enabled_at(paths: &SilentInputPaths, enable: bool) -> bool {
    let mut config = load_config_at(paths);
    config.enable_udp_mouse = enable;
    let _ = save_config_at(paths, &config);
    config.enable_udp_mouse
}

pub fn load_config() -> SilentInputConfig {
    load_config_at(&SilentInputPaths::system())
}

pub fn load_config_without_rotation() -> SilentInputConfig {
    load_config_without_rotation_at(&SilentInputPaths::system())
}

pub fn save_config(config: &SilentInputConfig) -> std::io::Result<()> {
    save_config_at(&SilentInputPaths::system(), config)
}

pub fn regenerate_token() -> String {
    regenerate_token_at(&SilentInputPaths::system())
}

pub fn set_tls_enabled(enable: bool) -> bool {
    set_tls_enabled_at(&SilentInputPaths::system(), enable)
}

pub fn set_udp_mouse_enabled(enable: bool) -> bool {
    set_udp_mouse_enabled_at(&SilentInputPaths::system(), enable)
}

pub fn open_private_append_file(path: &Path) -> std::io::Result<File> {
    let f = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(path)?;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    Ok(f)
}
