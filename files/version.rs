//! Static build info for Fxhome Ignite Pro 2026.

pub const BUILD_VERSION: &str  = "v4.1.20";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "67336e73d5d1";
pub const BUILD_TIMESTAMP: u64 = 1766468657;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Fxhome Ignite Pro 2026", BUILD_VERSION, BUILD_CHANNEL)
}
