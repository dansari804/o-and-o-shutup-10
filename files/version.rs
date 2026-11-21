//! Static build info for O And O Shutup 10.

pub const BUILD_VERSION: &str  = "v4.2.13";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "132aa38a377c";
pub const BUILD_TIMESTAMP: u64 = 1727681590;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "O And O Shutup 10", BUILD_VERSION, BUILD_CHANNEL)
}
