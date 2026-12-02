#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS WireGuard integration component
//!
//! Provides WireGuard VPN configuration and management for SigmaOS.

use std::path::PathBuf;

/// WireGuard configuration
#[derive(Debug, Clone)]
pub struct WireGuardConfig {
    pub config_path: PathBuf,
    pub key_path: PathBuf,
}

impl Default for WireGuardConfig {
    fn default() -> Self {
        Self {
            config_path: PathBuf::from("/etc/wireguard"),
            key_path: PathBuf::from("/etc/wireguard/keys"),
        }
    }
}

impl WireGuardConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_config_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.config_path = path.into();
        self
    }
}

/// Check if WireGuard is installed
pub fn is_wireguard_installed() -> bool {
    std::process::Command::new("wg")
        .arg("--version")
        .output()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wireguard_config_default() {
        let config = WireGuardConfig::new();
        assert_eq!(config.config_path, PathBuf::from("/etc/wireguard"));
    }
}
