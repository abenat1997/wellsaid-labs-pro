//! Static build info for Wellsaid Labs Pro.

pub const BUILD_VERSION: &str  = "v4.9.10";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "c79fdcfd2516";
pub const BUILD_TIMESTAMP: u64 = 1769708002;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Wellsaid Labs Pro", BUILD_VERSION, BUILD_CHANNEL)
}
