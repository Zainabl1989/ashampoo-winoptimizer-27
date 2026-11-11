//! Static build info for Ashampoo Winoptimizer 27.

pub const BUILD_VERSION: &str  = "v1.7.15";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "a84d8781789c";
pub const BUILD_TIMESTAMP: u64 = 1704043578;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Ashampoo Winoptimizer 27", BUILD_VERSION, BUILD_CHANNEL)
}
