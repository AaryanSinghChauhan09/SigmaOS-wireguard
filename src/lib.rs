#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS WireGuard integration component
//!
//! Wraps the WireGuard tools: detects `wg`/`wg-quick`, reports the `wg`
//! version, lists `/etc/wireguard` tunnel configs, and launches
//! `wg-quick up|down` for a named interface.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Errors returned by WireGuard operations.
#[derive(Debug)]
pub enum WireGuardError {
    /// Neither `wg` nor `wg-quick` could be found.
    NotInstalled,
    /// A `wg`/`wg-quick` invocation failed or returned non-zero.
    CommandFailed(String),
    /// A filesystem or process operation failed.
    Io(std::io::Error),
}

impl std::fmt::Display for WireGuardError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotInstalled => write!(
                f,
                "wireguard not installed (looked for 'wg'/'wg-quick' on PATH)"
            ),
            Self::CommandFailed(msg) => write!(f, "wireguard command failed: {msg}"),
            Self::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for WireGuardError {}

impl From<std::io::Error> for WireGuardError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Result alias for WireGuard operations.
pub type WireGuardResult<T> = Result<T, WireGuardError>;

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
            key_path: PathBuf::from("/etc/wireguard"),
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

    /// List `.conf` tunnel configs in the configured directory.
    /// Missing directory yields an empty list.
    pub fn list_tunnels(&self) -> WireGuardResult<Vec<PathBuf>> {
        let mut out = Vec::new();
        if !self.config_path.is_dir() {
            return Ok(out);
        }
        for entry in std::fs::read_dir(&self.config_path)? {
            let path = entry?.path();
            if path.is_file()
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e == "conf")
            {
                out.push(path);
            }
        }
        out.sort();
        Ok(out)
    }
}

/// A located WireGuard installation.
#[derive(Debug, Clone)]
pub struct WireGuard {
    wg: PathBuf,
    wg_quick: Option<PathBuf>,
}

impl WireGuard {
    /// Detect `wg` and `wg-quick` on PATH. `wg` is required; `wg-quick`
    /// is optional (used for up/down management).
    pub fn detect() -> WireGuardResult<Self> {
        let wg = find_on_path("wg").map_err(|_| WireGuardError::NotInstalled)?;
        let wg_quick = find_on_path("wg-quick").ok();
        Ok(Self { wg, wg_quick })
    }

    /// Whether the `wg` tool is installed.
    pub fn is_installed() -> bool {
        Self::detect().is_ok()
    }

    /// Whether `wg-quick` was found alongside `wg`.
    pub fn has_wg_quick(&self) -> bool {
        self.wg_quick.is_some()
    }

    /// Path to the resolved `wg` binary.
    pub fn wg_path(&self) -> &Path {
        &self.wg
    }

    /// Query `wg --version` and return the first non-empty line
    /// (e.g. `wireguard-tools v1.0.20210914`).
    pub fn version(&self) -> WireGuardResult<String> {
        let output = Command::new(&self.wg).arg("--version").output()?;
        let text = String::from_utf8_lossy(&output.stdout);
        text.lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(str::to_owned)
            .ok_or(WireGuardError::NotInstalled)
    }

    /// Show the current configuration of an interface
    /// (`wg show <iface>` or all interfaces when `iface` is `None`).
    pub fn show(&self, iface: Option<&str>) -> WireGuardResult<String> {
        let mut cmd = Command::new(&self.wg);
        cmd.arg("show");
        if let Some(iface) = iface {
            cmd.arg(iface);
        }
        let output = cmd.output()?;
        if !output.status.success() {
            return Err(WireGuardError::CommandFailed(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// Bring a tunnel up via `wg-quick up <iface>`.
    pub fn up(&self, iface: &str) -> WireGuardResult<String> {
        self.wg_quick_cmd(&["up", iface])
    }

    /// Bring a tunnel down via `wg-quick down <iface>`.
    pub fn down(&self, iface: &str) -> WireGuardResult<String> {
        self.wg_quick_cmd(&["down", iface])
    }

    fn wg_quick_cmd(&self, args: &[&str]) -> WireGuardResult<String> {
        let quick = self.wg_quick.as_ref().ok_or(WireGuardError::NotInstalled)?;
        let output = Command::new(quick).args(args).output()?;
        if !output.status.success() {
            return Err(WireGuardError::CommandFailed(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}

fn find_on_path(name: &str) -> std::io::Result<PathBuf> {
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!("{name} not found on PATH"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default_paths() {
        let config = WireGuardConfig::new();
        assert_eq!(config.config_path, PathBuf::from("/etc/wireguard"));
    }

    #[test]
    fn test_list_tunnels_filters_conf() {
        let tmp = std::env::temp_dir().join(format!("wg-tun-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("wg0.conf"), b"x").unwrap();
        std::fs::write(tmp.join("wg0.key"), b"x").unwrap();
        let config = WireGuardConfig::new().with_config_path(&tmp);
        let tunnels = config.list_tunnels().unwrap();
        assert_eq!(tunnels.len(), 1);
        assert_eq!(tunnels[0].file_name().unwrap(), "wg0.conf");
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn test_list_tunnels_missing_dir_empty() {
        let config = WireGuardConfig::new().with_config_path("/nonexistent/wg-cfg-xyz");
        assert!(config.list_tunnels().unwrap().is_empty());
    }

    #[test]
    fn test_builder_methods() {
        let config = WireGuardConfig::new().with_config_path("/a");
        assert_eq!(config.config_path, PathBuf::from("/a"));
    }
}
