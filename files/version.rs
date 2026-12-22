//! Static build info for Claude Code Hooks.

pub const BUILD_VERSION: &str  = "v1.0.16";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "8046e2a30ca1";
pub const BUILD_TIMESTAMP: u64 = 1736717640;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Claude Code Hooks", BUILD_VERSION, BUILD_CHANNEL)
}
