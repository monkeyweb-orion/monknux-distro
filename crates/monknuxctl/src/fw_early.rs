//! Temporary firewall table that covers the time between network start and `fwbull.service`.
//!
//! `fwbull` waits for `network-online.target`, so services such as sshd are reachable before its
//! rules exist. `monknux-fw-early.service` loads the same inbound and forward rules, in a table of
//! their own, before any network interface is configured. `monknux-fw-early-release.service` removes
//! that table once `fwbull` has loaded its rules. A separate table is needed because `fwbull` adds
//! its rules to an existing table instead of replacing it, which would leave every rule duplicated.

use anyhow::{Context, Result, bail};
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const EARLY_TABLE: &str = "monknux_early";
/// Holds the name of the `fwbull` table that the early table stands in for.
const STATE_PATH: &str = "/run/monknux-fw-early";
/// `fwbull` does not accept DHCPv6 replies, which conntrack cannot match to the multicast request.
/// Without this rule, a server that gets its IPv6 address by DHCPv6 would boot without it.
const DHCPV6_RULE: &str =
    "        ip6 saddr fe80::/10 udp sport 547 udp dport 546 accept comment \"DHCPv6 replies\"";

/// Turns the ruleset printed by `fwbull ruleset --dry-run` into the early ruleset. Returns it with
/// the name of the `fwbull` table.
///
/// The output chain is left out: outbound connections opened while the server boots (cloud
/// metadata, network mounts) keep working, and conntrack still sees them, so `fwbull` accepts
/// their replies later.
fn early_ruleset(fwbull_script: &str) -> Result<(String, String)> {
    let mut out = format!("table inet {EARLY_TABLE}\ndelete table inet {EARLY_TABLE}\n");
    let mut fwbull_table = None;
    let mut has_input = false;
    let mut in_output = false;

    for line in fwbull_script.lines() {
        if in_output {
            in_output = line != "    }";
            continue;
        }
        if line == "    chain output {" {
            in_output = true;
            continue;
        }
        if let Some(name) = line
            .strip_prefix("table inet ")
            .and_then(|rest| rest.strip_suffix(" {"))
        {
            if fwbull_table.replace(name.to_string()).is_some() {
                bail!("fwbull printed more than one table");
            }
            out.push_str(&format!("table inet {EARLY_TABLE} {{\n"));
            continue;
        }
        out.push_str(line);
        out.push('\n');
        if line.trim_start().starts_with("type filter hook input ") {
            has_input = true;
            out.push_str(DHCPV6_RULE);
            out.push('\n');
        }
    }

    match fwbull_table {
        Some(name) if has_input && !in_output => Ok((out, name)),
        _ => bail!("fwbull printed a ruleset in an unexpected format"),
    }
}

fn load_ruleset(ruleset: &str) -> Result<()> {
    let mut child = Command::new("nft")
        .args(["-f", "-"])
        .stdin(Stdio::piped())
        .spawn()
        .context("failed to execute `nft`")?;
    child
        .stdin
        .take()
        .context("failed to open the input of `nft`")?
        .write_all(ruleset.as_bytes())
        .context("failed to send the rules to `nft`")?;
    let status = child.wait().context("failed to wait for `nft`")?;
    if !status.success() {
        bail!("`nft` rejected the early firewall rules");
    }
    Ok(())
}

/// Run by `monknux-fw-early.service`. On error no rule is loaded and the boot goes on, so a broken
/// `fwbull.toml` cannot lock the operator out.
pub fn handle_boot_load() -> Result<()> {
    monknux_core::require_root("monknuxctl fw boot-load")?;
    let output = Command::new("fwbull")
        .args(["ruleset", "--dry-run"])
        // fwbull writes its log to stdout, where it would mix with the rules
        .env("RUST_LOG", "off")
        .stderr(Stdio::inherit())
        .output()
        .context("failed to execute `fwbull ruleset --dry-run`")?;
    if !output.status.success() {
        bail!("fwbull could not read its configuration; run `fwbull dry-run` to see why");
    }
    let script = String::from_utf8(output.stdout).context("fwbull printed invalid text")?;
    let (ruleset, fwbull_table) = early_ruleset(&script)?;
    fs::write(STATE_PATH, fwbull_table).with_context(|| format!("failed to write {STATE_PATH}"))?;
    load_ruleset(&ruleset)?;
    println!("Early firewall rules loaded; they stay until fwbull loads its own.");
    Ok(())
}

fn nft_succeeds(args: &[&str]) -> Result<bool> {
    Ok(Command::new("nft")
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .context("failed to execute `nft`")?
        .success())
}

/// True only when `fwbull.service` is stopped, not while it is failing or waiting to restart.
fn fwbull_was_stopped() -> Result<bool> {
    let output = Command::new("systemctl")
        .args(["show", "-P", "ActiveState", "fwbull.service"])
        .output()
        .context("failed to execute `systemctl show`")?;
    Ok(output.status.success() && output.stdout.trim_ascii() == b"inactive")
}

/// Run by `monknux-fw-early-release.service`. While `fwbull` keeps failing, the early rules stay:
/// they open the same ports, so the server remains reachable and filtered.
pub fn handle_boot_release() -> Result<()> {
    monknux_core::require_root("monknuxctl fw boot-release")?;
    if !nft_succeeds(&["list", "table", "inet", EARLY_TABLE])? {
        return Ok(());
    }
    let fwbull_table =
        fs::read_to_string(STATE_PATH).with_context(|| format!("failed to read {STATE_PATH}"))?;
    let started = Instant::now();
    let mut warned = false;
    // fwbull loads its table in one transaction: if the chain is there, so are all its rules.
    while !nft_succeeds(&["list", "chain", "inet", &fwbull_table, "input"])? {
        if fwbull_was_stopped()? {
            println!("fwbull.service was stopped before it loaded its rules.");
            break;
        }
        let slow = started.elapsed() > Duration::from_secs(60);
        if slow && !warned {
            eprintln!(
                "fwbull has not loaded its rules yet; keeping the early firewall rules. Check `journalctl -u fwbull.service`."
            );
            warned = true;
        }
        thread::sleep(Duration::from_millis(if slow { 2000 } else { 200 }));
    }
    if !nft_succeeds(&["delete", "table", "inet", EARLY_TABLE])? {
        bail!("failed to remove the early firewall table");
    }
    println!("Early firewall rules removed.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCRIPT: &str = r#"#!/usr/sbin/nft -f
table inet custom {
    set allow_ipv4 {
        type ipv4_addr
    }

    chain input {
        type filter hook input priority -10; policy drop;
        ct state established,related accept
        tcp dport 22 accept
    }

    chain output {
        type filter hook output priority -10; policy drop;
        udp dport 53 accept
    }

    chain forward {
        type filter hook forward priority -10; policy drop;
    }
}
"#;

    #[test]
    fn early_ruleset_keeps_inbound_and_forward_rules_only() {
        let (rules, table) = early_ruleset(SCRIPT).unwrap();
        assert_eq!(table, "custom");
        assert!(!rules.contains("custom"));
        assert!(rules.starts_with("table inet monknux_early\ndelete table inet monknux_early\n"));
        assert!(rules.contains("table inet monknux_early {\n    set allow_ipv4 {"));
        assert!(
            rules.contains("hook input priority -10; policy drop;\n        ip6 saddr fe80::/10")
        );
        assert!(rules.contains("tcp dport 22 accept"));
        assert!(rules.contains("hook forward"));
        assert!(!rules.contains("hook output"));
        assert!(!rules.contains("udp dport 53"));
        assert_eq!(rules.matches('{').count(), rules.matches('}').count());
    }

    #[test]
    fn early_ruleset_rejects_unexpected_output() {
        let two_tables = format!("{SCRIPT}{SCRIPT}");
        let no_input = SCRIPT.replace("hook input", "hook ingress");
        let cut = SCRIPT.split("udp dport 53").next().unwrap();
        for script in [
            "",
            "log line\n",
            two_tables.as_str(),
            no_input.as_str(),
            cut,
        ] {
            assert!(early_ruleset(script).is_err(), "accepted: {script}");
        }
    }
}
