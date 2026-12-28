use anyhow::{Result, bail};
use std::fs;

pub const MONKNUX_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const SCHEMA_VERSION_V1: u32 = 1;

pub mod config;
pub mod firewall;
pub mod install_engine;
pub mod ssh_keys;

pub fn parse_euid_from_proc_status(status: &str) -> Option<u32> {
    status
        .lines()
        .find(|line| line.starts_with("Uid:"))
        .and_then(|line| line.split_whitespace().nth(2))
        .and_then(|euid| euid.parse::<u32>().ok())
}

pub fn is_effective_root() -> bool {
    #[cfg(target_os = "linux")]
    {
        fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| parse_euid_from_proc_status(&s))
            == Some(0)
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

pub fn require_root(action: &str) -> Result<()> {
    if !is_effective_root() {
        bail!(
            "{} requires root privileges. Please re-run with `sudo`.",
            action
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_effective_uid_from_proc_status() {
        let root_status = "Name:\tmonknuxctl\nUid:\t1000\t0\t0\t0\nGid:\t1000\t1000\t1000\t1000\n";
        assert_eq!(parse_euid_from_proc_status(root_status), Some(0));

        let user_status = "Name:\tmonknuxctl\nUid:\t1000\t1000\t1000\t1000\n";
        assert_eq!(parse_euid_from_proc_status(user_status), Some(1000));

        assert_eq!(parse_euid_from_proc_status("Name:\ttest\n"), None);
    }
}
