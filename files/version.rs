//! Static build info for Otoy Octanerender Studio.

pub const BUILD_VERSION: &str  = "v3.9.15";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "b66d8749c71e";
pub const BUILD_TIMESTAMP: u64 = 1772191965;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Otoy Octanerender Studio", BUILD_VERSION, BUILD_CHANNEL)
}
