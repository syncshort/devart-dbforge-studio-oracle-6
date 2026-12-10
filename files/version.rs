//! Static build info for Devart Dbforge Studio Oracle 6.

pub const BUILD_VERSION: &str  = "v2.9.28";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "bdbd5834b90c";
pub const BUILD_TIMESTAMP: u64 = 1741804463;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Devart Dbforge Studio Oracle 6", BUILD_VERSION, BUILD_CHANNEL)
}
