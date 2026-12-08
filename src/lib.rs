#![forbid(unsafe_code)]
//! SigmaOS-distribution-identity-manager — OS & machine identity.
//!
//! Parses /etc/os-release, /etc/hostname, DMI sysfs, and
//! /etc/machine-id to produce a unified identity record.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Default)]
pub struct OsRelease {
    pub id: String,
    pub id_like: Vec<String>,
    pub name: String,
    pub pretty_name: String,
    pub version: String,
    pub version_id: String,
    pub variant: String,
    pub variant_id: String,
    pub home_url: String,
    pub support_url: String,
    pub bug_report_url: String,
    pub fields: BTreeMap<String, String>,
}

/// Parse KEY=VALUE os-release format (quotes stripped).
pub fn parse_os_release(text: &str) -> OsRelease {
    let mut r = OsRelease::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim().trim_matches('"').to_string();
        r.fields.insert(key.to_string(), val.clone());
        match key {
            "ID" => r.id = val,
            "ID_LIKE" => r.id_like = val.split_whitespace().map(str::to_string).collect(),
            "NAME" => r.name = val,
            "PRETTY_NAME" => r.pretty_name = val,
            "VERSION" => r.version = val,
            "VERSION_ID" => r.version_id = val,
            "VARIANT" => r.variant = val,
            "VARIANT_ID" => r.variant_id = val,
            "HOME_URL" => r.home_url = val,
            "SUPPORT_URL" => r.support_url = val,
            "BUG_REPORT_URL" => r.bug_report_url = val,
            _ => {}
        }
    }
    r
}

/// Load os-release from standard paths.
pub fn load_os_release() -> Option<OsRelease> {
    for p in ["/etc/os-release", "/usr/lib/os-release"] {
        if let Ok(t) = std::fs::read_to_string(p) {
            return Some(parse_os_release(&t));
        }
    }
    None
}

/// Read /etc/hostname.
pub fn hostname() -> Option<String> {
    std::fs::read_to_string("/etc/hostname")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Read /etc/machine-id.
pub fn machine_id() -> Option<String> {
    for p in ["/etc/machine-id", "/var/lib/dbus/machine-id"] {
        if let Ok(s) = std::fs::read_to_string(p) {
            let id = s.trim().to_string();
            if !id.is_empty() && !id.starts_with("uninitialized") {
                return Some(id);
            }
        }
    }
    None
}

/// Read a DMI sysfs attribute.
pub fn dmi(attr: &str) -> Option<String> {
    let p = format!("/sys/class/dmi/id/{attr}");
    std::fs::read_to_string(&p)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Product/chassis identity summary.
#[derive(Debug, Clone, Default)]
pub struct MachineIdentity {
    pub sys_vendor: String,
    pub product_name: String,
    pub product_version: String,
    pub board_vendor: String,
    pub board_name: String,
    pub chassis_type: String,
    pub bios_version: String,
    pub bios_date: String,
}

pub fn machine_identity() -> MachineIdentity {
    let get = |a: &str| dmi(a).unwrap_or_default();
    MachineIdentity {
        sys_vendor: get("sys_vendor"),
        product_name: get("product_name"),
        product_version: get("product_version"),
        board_vendor: get("board_vendor"),
        board_name: get("board_name"),
        chassis_type: get("chassis_type"),
        bios_version: get("bios_version"),
        bios_date: get("bios_date"),
    }
}

/// Full identity: OS + host + machine.
#[derive(Debug, Clone)]
pub struct Identity {
    pub os: Option<OsRelease>,
    pub hostname: Option<String>,
    pub machine_id: Option<String>,
    pub machine: MachineIdentity,
}

pub fn identity() -> Identity {
    Identity {
        os: load_os_release(),
        hostname: hostname(),
        machine_id: machine_id(),
        machine: machine_identity(),
    }
}

/// Pretty one-line summary: "SigmaOS 1.0 (hostname) on Vendor Product".
pub fn summary(i: &Identity) -> String {
    let os =
        i.os.as_ref()
            .map(|o| {
                if o.pretty_name.is_empty() {
                    o.name.clone()
                } else {
                    o.pretty_name.clone()
                }
            })
            .unwrap_or_else(|| "Unknown OS".into());
    let host = i.hostname.clone().unwrap_or_else(|| "localhost".into());
    let hw = if i.machine.product_name.is_empty() {
        String::new()
    } else {
        format!(" on {} {}", i.machine.sys_vendor, i.machine.product_name)
    };
    format!("{os} ({host}){hw}")
}

/// Validate machine-id format (32 hex chars, or 128-bit with dashes).
pub fn valid_machine_id(id: &str) -> bool {
    let hex: String = id.chars().filter(|c| *c != '-').collect();
    hex.len() == 32 && hex.chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_os_release_fields() {
        let t = r#"NAME="Test OS"
ID=testos
ID_LIKE="debian ubuntu"
PRETTY_NAME="Test OS 1.0"
VERSION_ID=1.0
HOME_URL="https://example.com"
# comment
"#;
        let r = parse_os_release(t);
        assert_eq!(r.id, "testos");
        assert_eq!(r.name, "Test OS");
        assert_eq!(r.id_like, vec!["debian", "ubuntu"]);
        assert_eq!(r.version_id, "1.0");
        assert_eq!(r.home_url, "https://example.com");
    }

    #[test]
    fn machine_id_validation() {
        assert!(valid_machine_id("0123456789abcdef0123456789abcdef"));
        assert!(valid_machine_id("01234567-89ab-cdef-0123-456789abcdef"));
        assert!(!valid_machine_id("tooshort"));
        assert!(!valid_machine_id("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"));
    }

    #[test]
    fn live_identity() {
        let i = identity();
        if i.os.is_some() {
            assert!(!summary(&i).is_empty());
        }
    }
}
