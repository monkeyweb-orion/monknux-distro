use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::Path;
use std::str::FromStr;

pub const FWBULL_CONFIG_PATH: &str = "/etc/fwbull/fwbull.toml";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FwbullProfile {
    Minimal,
    Web,
    Containers,
    Bastion,
}

impl FwbullProfile {
    pub fn as_str(&self) -> &'static str {
        match self {
            FwbullProfile::Minimal => "minimal",
            FwbullProfile::Web => "web",
            FwbullProfile::Containers => "containers",
            FwbullProfile::Bastion => "bastion",
        }
    }

    pub fn default_tcp_ports(&self) -> &'static [u16] {
        match self {
            FwbullProfile::Minimal => &[22],
            FwbullProfile::Web => &[22, 80, 443],
            FwbullProfile::Containers => &[22, 80, 443],
            FwbullProfile::Bastion => &[22],
        }
    }

    pub fn all() -> &'static [FwbullProfile] {
        &[
            FwbullProfile::Minimal,
            FwbullProfile::Web,
            FwbullProfile::Containers,
            FwbullProfile::Bastion,
        ]
    }
}

impl fmt::Display for FwbullProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for FwbullProfile {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "minimal" => Ok(FwbullProfile::Minimal),
            "web" => Ok(FwbullProfile::Web),
            "containers" | "docker" | "podman" => Ok(FwbullProfile::Containers),
            "bastion" => Ok(FwbullProfile::Bastion),
            other => bail!(
                "unknown fwbull profile '{}': expected minimal, web, containers, or bastion",
                other
            ),
        }
    }
}

pub fn parse_extra_ports(raw: &str) -> Result<Vec<u16>> {
    let mut out = BTreeSet::new();
    for tok in raw.split(|c: char| c == ',' || c.is_whitespace()) {
        let t = tok.trim();
        if t.is_empty() {
            continue;
        }
        let port: u16 = t
            .parse()
            .with_context(|| format!("invalid TCP port '{}'", t))?;
        if port == 0 {
            bail!("port cannot be 0");
        }
        out.insert(port);
    }
    Ok(out.into_iter().collect())
}

/// Outbound rules of the `[ports]` section. The port lists are ready-to-write TOML arrays,
/// because `fwbull` accepts both numbers and ranges such as `"8000-8080"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutboundSettings {
    pub filter_outbound: bool,
    pub tcp_out: String,
    pub udp_out: String,
    pub icmp_out: bool,
    pub tcp_deny_out: String,
    pub udp_deny_out: String,
}

impl Default for OutboundSettings {
    fn default() -> Self {
        OutboundSettings {
            filter_outbound: false,
            tcp_out: "[22, 53, 80, 443]".to_string(),
            udp_out: "[53, 67, 123]".to_string(),
            icmp_out: true,
            tcp_deny_out: "[]".to_string(),
            udp_deny_out: "[]".to_string(),
        }
    }
}

/// Read the outbound rules that are in effect in an existing `fwbull.toml`.
/// The allow lists only matter with `filter_outbound = true`; when it is off, the current
/// defaults are used, so that an old, unused list is not carried over. The deny lists
/// apply when filtering is off, so they are always kept.
pub fn outbound_settings_from_toml(raw: &str) -> Result<OutboundSettings> {
    let parsed: toml::Table =
        toml::from_str(raw).context("existing fwbull.toml is not valid TOML")?;
    let mut out = OutboundSettings::default();
    let ports = match parsed.get("ports") {
        Some(toml::Value::Table(t)) => t,
        Some(_) => bail!("existing fwbull.toml has a non-table `ports` key"),
        None => return Ok(out),
    };

    let flag = |key: &str, default: bool| match ports.get(key) {
        Some(toml::Value::Boolean(b)) => Ok(*b),
        Some(_) => bail!("`{}` in [ports] is not true or false", key),
        None => Ok(default),
    };
    let list = |key: &str, default: String| match ports.get(key) {
        Some(v @ toml::Value::Array(_)) => Ok(v.to_string()),
        Some(_) => bail!("`{}` in [ports] is not a list", key),
        None => Ok(default),
    };

    out.filter_outbound = flag("filter_outbound", false)?;
    out.tcp_deny_out = list("tcp_deny_out", out.tcp_deny_out)?;
    out.udp_deny_out = list("udp_deny_out", out.udp_deny_out)?;
    if out.filter_outbound {
        out.tcp_out = list("tcp_out", out.tcp_out)?;
        out.udp_out = list("udp_out", out.udp_out)?;
        out.icmp_out = flag("icmp_out", true)?;
    }
    Ok(out)
}

pub fn render_fwbull_toml(
    profile: FwbullProfile,
    extra_tcp_ports: &[u16],
    enable_containers: bool,
) -> String {
    render_fwbull_toml_with_outbound(
        profile,
        extra_tcp_ports,
        enable_containers,
        &OutboundSettings::default(),
    )
}

pub fn render_fwbull_toml_with_outbound(
    profile: FwbullProfile,
    extra_tcp_ports: &[u16],
    enable_containers: bool,
    outbound: &OutboundSettings,
) -> String {
    let mut tcp_ports = BTreeSet::new();
    tcp_ports.insert(22);
    for &p in profile.default_tcp_ports() {
        tcp_ports.insert(p);
    }
    for &p in extra_tcp_ports {
        if p > 0 {
            tcp_ports.insert(p);
        }
    }

    let tcp_in_str = tcp_ports
        .iter()
        .map(|p| p.to_string())
        .collect::<Vec<_>>()
        .join(", ");

    let udp_in_str = match profile {
        FwbullProfile::Web => "443",
        _ => "",
    };

    let containers_on = enable_containers || profile == FwbullProfile::Containers;
    let (allow_ips, ignore_ips) = if containers_on {
        (
            r#"["172.17.0.0/16"]"#,
            r#"["127.0.0.1/32", "::1/128", "172.17.0.0/16"]"#,
        )
    } else {
        ("[]", r#"["127.0.0.1/32", "::1/128"]"#)
    };

    let (max_failures, temp_ban, perm_count, max_scans, extra_hardening) = match profile {
        FwbullProfile::Bastion => (
            3,
            7200,
            2,
            3,
            r#"
[synflood]
enabled = true
rate = "100/second"
burst = 150

[portflood]
enabled = true
ports = [22]
max_hits = 10
window_secs = 60
"#,
        ),
        _ => (5, 3600, 4, 5, ""),
    };

    let journal_units = match profile {
        FwbullProfile::Web => r#"["ssh", "sshd", "dropbear", "nginx"]"#,
        _ => r#"["ssh", "sshd", "dropbear"]"#,
    };

    format!(
        r#"# monknux-profile: {profile}
# Generated by Monknux OS (powered by fwbull)

[general]
testing_mode = false
log_dropped_packets = true
log_prefix = "fwbull-drop: "
log_rate_limit = "10/minute"
log_burst_limit = 5
log_ignore_broadcast_multicast = true

[ports]
tcp_in = [{tcp_in_str}]
tcp_deny_in = []
udp_deny_in = []
tcp_out = {tcp_out}
tcp_deny_out = {tcp_deny_out}
udp_deny_out = {udp_deny_out}
filter_outbound = {filter_outbound}
udp_in = [{udp_in_str}]
udp_out = {udp_out}
icmp_in = true
icmp_out = {icmp_out}

[network]
table_name = "fwbull"
enable_ipv6 = true

[lists]
allow_ips = {allow_ips}
deny_ips = []
ignore_ips = {ignore_ips}

[lfd]
enabled = true
backend = "auto"
journal_units = {journal_units}
max_failures = {max_failures}
failure_window_secs = 300
temp_ban_secs = {temp_ban}
perm_block_enabled = true
perm_block_count = {perm_count}
perm_block_window_secs = 86400

[portscan]
enabled = true
max_scans = {max_scans}
scan_window_secs = 60
temp_ban_secs = {temp_ban}
log_prefix = "fwbull-scan: "
log_rate_limit = "10/minute"
log_burst_limit = 5
{extra_hardening}
[containers]
enabled = {containers_on}
docker_support = {containers_on}
k8s_support = false
custom_interfaces = {custom_ifaces}
filter_forward = {containers_on}
"#,
        profile = profile.as_str(),
        tcp_out = outbound.tcp_out,
        udp_out = outbound.udp_out,
        icmp_out = outbound.icmp_out,
        tcp_deny_out = outbound.tcp_deny_out,
        udp_deny_out = outbound.udp_deny_out,
        filter_outbound = outbound.filter_outbound,
        custom_ifaces = if containers_on {
            r#"["podman*"]"#
        } else {
            "[]"
        },
    )
}

pub fn write_fwbull_config(
    path: impl AsRef<Path>,
    profile: FwbullProfile,
    extra_tcp_ports: &[u16],
    enable_containers: bool,
) -> Result<()> {
    let body = render_fwbull_toml(profile, extra_tcp_ports, enable_containers);
    write_config_body(path.as_ref(), &body)
}

/// Write a profile over an existing `fwbull.toml`, keeping its outbound rules.
/// The inner result is the settings used, or the reason why the existing ones could not be
/// read. That case still writes the profile with the defaults, because applying a profile is
/// also the documented way to replace a broken configuration.
pub fn write_fwbull_config_keeping_outbound(
    path: impl AsRef<Path>,
    profile: FwbullProfile,
    extra_tcp_ports: &[u16],
    enable_containers: bool,
) -> Result<Result<OutboundSettings>> {
    let path = path.as_ref();
    let outbound = match fs::read_to_string(path) {
        Ok(raw) => outbound_settings_from_toml(&raw),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(OutboundSettings::default()),
        Err(e) => Err(e).with_context(|| format!("failed to read {}", path.display())),
    };
    let defaults = OutboundSettings::default();
    let body = render_fwbull_toml_with_outbound(
        profile,
        extra_tcp_ports,
        enable_containers,
        outbound.as_ref().unwrap_or(&defaults),
    );
    write_config_body(path, &body)?;
    Ok(outbound)
}

fn write_config_body(path: &Path, body: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, body).with_context(|| format!("failed to write {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn parse_section_header(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if !trimmed.starts_with('[') {
        return None;
    }
    // Strip trailing inline comment outside quotes.
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    let mut end_idx = trimmed.len();
    for (idx, ch) in trimmed.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_double => escaped = true,
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            '#' if !in_double && !in_single => {
                end_idx = idx;
                break;
            }
            _ => {}
        }
    }
    let header = trimmed[..end_idx].trim();
    if header.starts_with("[[") && header.ends_with("]]") {
        Some(header[2..header.len() - 2].trim().to_string())
    } else if header.starts_with('[') && header.ends_with(']') {
        Some(header[1..header.len() - 1].trim().to_string())
    } else {
        None
    }
}

fn parse_key_name(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('[') {
        return None;
    }
    let (lhs, _) = trimmed.split_once('=')?;
    Some(lhs.trim())
}

fn bracket_balance_delta(s: &str) -> i32 {
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    let mut delta = 0i32;
    for ch in s.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_double => escaped = true,
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            '#' if !in_double && !in_single => break,
            '[' if !in_double && !in_single => delta += 1,
            ']' if !in_double && !in_single => delta -= 1,
            _ => {}
        }
    }
    delta
}

/// Surgically enable container anti-bypass in an existing `fwbull.toml`,
/// modifying ONLY the `[containers]` section while preserving all other
/// sections (ports, custom SSH port, allow/deny/ignore IP lists, LFD, comments).
pub fn patch_fwbull_containers_toml(
    raw: &str,
    enable_docker: bool,
    enable_podman: bool,
) -> Result<String> {
    let parsed: toml::Table =
        toml::from_str(raw).context("existing fwbull.toml is not valid TOML")?;

    let existing_containers = match parsed.get("containers") {
        Some(toml::Value::Table(t)) => Some(t),
        Some(_) => bail!("existing fwbull.toml has a non-table `containers` key"),
        None => None,
    };

    let existing_docker = existing_containers
        .and_then(|t| t.get("docker_support"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let existing_k8s = existing_containers
        .and_then(|t| t.get("k8s_support"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let mut ifaces: Vec<String> = existing_containers
        .and_then(|t| t.get("custom_interfaces"))
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(ToString::to_string))
                .collect()
        })
        .unwrap_or_default();
    if enable_podman && !ifaces.iter().any(|s| s == "podman*") {
        ifaces.push("podman*".to_string());
    }

    let docker_support = enable_docker || existing_docker;
    let ifaces_toml =
        toml::Value::Array(ifaces.into_iter().map(toml::Value::String).collect()).to_string();

    let desired_entries: [(&str, String); 5] = [
        ("enabled", "enabled = true".to_string()),
        (
            "docker_support",
            format!("docker_support = {}", docker_support),
        ),
        ("k8s_support", format!("k8s_support = {}", existing_k8s)),
        (
            "custom_interfaces",
            format!("custom_interfaces = {}", ifaces_toml),
        ),
        ("filter_forward", "filter_forward = true".to_string()),
    ];

    let had_trailing_newline = raw.ends_with('\n');
    let lines: Vec<&str> = raw.lines().collect();

    let mut section_start: Option<usize> = None;
    let mut section_end: usize = lines.len();
    for (idx, line) in lines.iter().enumerate() {
        if let Some(header) = parse_section_header(line) {
            if section_start.is_none() {
                if header == "containers" {
                    section_start = Some(idx);
                }
            } else {
                section_end = idx;
                break;
            }
        }
    }

    let mut out_lines: Vec<String> = Vec::with_capacity(lines.len() + 8);
    if let Some(start) = section_start {
        for line in &lines[..=start] {
            out_lines.push((*line).to_string());
        }

        let mut seen = [false; 5];
        let mut body_lines: Vec<String> = Vec::new();
        let mut i = start + 1;
        while i < section_end {
            let line = lines[i];
            if let Some(key) = parse_key_name(line)
                && let Some(pos) = desired_entries.iter().position(|(k, _)| *k == key)
            {
                // Skip continuation lines if the existing value was a multi-line array.
                let (_, rhs) = line.split_once('=').unwrap_or(("", ""));
                let mut depth = bracket_balance_delta(rhs);
                while depth > 0 && i + 1 < section_end {
                    i += 1;
                    depth += bracket_balance_delta(lines[i]);
                }
                if !seen[pos] {
                    body_lines.push(desired_entries[pos].1.clone());
                    seen[pos] = true;
                }
                i += 1;
                continue;
            }
            body_lines.push(line.to_string());
            i += 1;
        }

        // Insert any missing keys before trailing blank lines of the [containers] section.
        let mut trailing_blanks = Vec::new();
        while body_lines.last().is_some_and(|l| l.trim().is_empty()) {
            trailing_blanks.push(body_lines.pop().unwrap());
        }
        for (pos, (_, entry)) in desired_entries.iter().enumerate() {
            if !seen[pos] {
                body_lines.push(entry.clone());
            }
        }
        trailing_blanks.reverse();
        body_lines.extend(trailing_blanks);

        out_lines.extend(body_lines);
        for line in &lines[section_end..] {
            out_lines.push((*line).to_string());
        }
    } else {
        if existing_containers.is_some() {
            bail!(
                "fwbull.toml defines `containers` without a [containers] table header; update it manually"
            );
        }
        for line in &lines {
            out_lines.push((*line).to_string());
        }
        if out_lines.last().is_some_and(|l| !l.trim().is_empty()) {
            out_lines.push(String::new());
        }
        out_lines.push("[containers]".to_string());
        for (_, entry) in &desired_entries {
            out_lines.push(entry.clone());
        }
    }

    let mut result = out_lines.join("\n");
    if had_trailing_newline || section_start.is_none() {
        result.push('\n');
    }

    // Invariant verification: valid TOML, containers enabled, and EVERY non-containers section identical.
    let patched_parsed: toml::Table =
        toml::from_str(&result).context("internal error: patched fwbull.toml is not valid TOML")?;
    let c_tbl = patched_parsed
        .get("containers")
        .and_then(|v| v.as_table())
        .context("internal error: patched fwbull.toml is missing [containers] table")?;
    if c_tbl.get("enabled").and_then(|v| v.as_bool()) != Some(true)
        || c_tbl.get("filter_forward").and_then(|v| v.as_bool()) != Some(true)
    {
        bail!("internal error: failed to enable [containers] anti-bypass fields");
    }
    for (key, orig_val) in &parsed {
        if key == "containers" {
            continue;
        }
        if patched_parsed.get(key) != Some(orig_val) {
            bail!(
                "internal error: patching [containers] unexpectedly modified section [{}]",
                key
            );
        }
    }

    Ok(result)
}

/// Enable container anti-bypass in `path` without touching existing ports,
/// IP lists, or other fwbull settings. Creates a default `containers` profile
/// only if `path` does not exist yet. Returns `Ok(true)` if the file was modified.
pub fn enable_containers_in_fwbull_config(
    path: impl AsRef<Path>,
    enable_docker: bool,
    enable_podman: bool,
) -> Result<bool> {
    let path = path.as_ref();
    if !path.is_file() {
        write_fwbull_config(path, FwbullProfile::Containers, &[], true)?;
        return Ok(true);
    }

    let raw =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    let patched = patch_fwbull_containers_toml(&raw, enable_docker, enable_podman)?;
    if patched == raw {
        return Ok(false);
    }

    fs::write(path, patched).with_context(|| format!("failed to write {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ports_of(raw: &str) -> toml::Table {
        let parsed: toml::Table = toml::from_str(raw).unwrap();
        parsed["ports"].as_table().unwrap().clone()
    }

    #[test]
    fn profile_change_keeps_operator_outbound_rules() {
        let path = std::env::temp_dir().join(format!("monknux-outbound-{}", std::process::id()));
        let existing = render_fwbull_toml(FwbullProfile::Minimal, &[], false)
            .replace("filter_outbound = false", "filter_outbound = true")
            .replace(
                "tcp_out = [22, 53, 80, 443]",
                "tcp_out = [\n  443, # https\n  \"8000-8080\",\n]",
            )
            .replace("udp_out = [53, 67, 123]", "udp_out = [53, 51820]")
            .replace("icmp_out = true", "icmp_out = false");
        fs::write(&path, &existing).unwrap();

        for profile in FwbullProfile::all() {
            let kept = write_fwbull_config_keeping_outbound(&path, *profile, &[8443], false)
                .unwrap()
                .unwrap();
            assert!(kept.filter_outbound);
            let raw = fs::read_to_string(&path).unwrap();
            assert!(raw.contains(&format!("# monknux-profile: {profile}\n")));
            let ports = ports_of(&raw);
            assert_eq!(ports["filter_outbound"].as_bool(), Some(true));
            assert_eq!(ports["icmp_out"].as_bool(), Some(false));
            assert_eq!(ports["tcp_out"], ports_of(&existing)["tcp_out"]);
            assert_eq!(ports["udp_out"], ports_of(&existing)["udp_out"]);
            assert!(
                ports["tcp_in"]
                    .as_array()
                    .unwrap()
                    .contains(&toml::Value::Integer(8443))
            );
        }
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn unused_outbound_allow_lists_are_refreshed_but_deny_lists_are_kept() {
        let out = outbound_settings_from_toml(
            "[ports]\nudp_out = [53, 123]\ntcp_deny_out = [25]\nfilter_outbound = false\n",
        )
        .unwrap();
        assert!(!out.filter_outbound);
        assert_eq!(out.udp_out, "[53, 67, 123]");
        assert_eq!(out.tcp_deny_out, "[25]");
    }

    #[test]
    fn unreadable_outbound_settings_are_reported_and_profile_still_applies() {
        assert!(outbound_settings_from_toml("[ports]\nfilter_outbound = \"yes\"\n").is_err());
        assert!(
            outbound_settings_from_toml("[ports]\nfilter_outbound = true\ntcp_out = 22\n").is_err()
        );

        let path = std::env::temp_dir().join(format!("monknux-broken-{}", std::process::id()));
        fs::write(&path, "[ports\nbroken").unwrap();
        let outcome =
            write_fwbull_config_keeping_outbound(&path, FwbullProfile::Minimal, &[], false)
                .unwrap();
        assert!(outcome.is_err());
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            render_fwbull_toml(FwbullProfile::Minimal, &[], false)
        );
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn parses_extra_ports() {
        assert_eq!(
            parse_extra_ports("8080, 9000 8080").unwrap(),
            vec![8080, 9000]
        );
        assert_eq!(parse_extra_ports("").unwrap(), Vec::<u16>::new());
        assert!(parse_extra_ports("0").is_err());
        assert!(parse_extra_ports("abc").is_err());
    }

    #[test]
    fn renders_valid_fwbull_toml_with_containers() {
        let toml_str = render_fwbull_toml(FwbullProfile::Minimal, &[8080, 443], true);
        assert!(toml_str.contains("testing_mode = false"));
        assert!(toml_str.contains("tcp_in = [22, 443, 8080]"));
        assert!(toml_str.contains("udp_out = [53, 67, 123]"));
        assert!(toml_str.contains("docker_support = true"));
        let _: toml::Value = toml::from_str(&toml_str).expect("valid TOML");
    }

    #[test]
    fn renders_bastion_profile() {
        let toml_str = render_fwbull_toml(FwbullProfile::Bastion, &[], false);
        assert!(toml_str.contains("[synflood]"));
        assert!(toml_str.contains("[portflood]"));
        let _: toml::Value = toml::from_str(&toml_str).expect("valid TOML");
    }

    #[test]
    fn patches_only_containers_section_preserving_custom_ports_and_lists() {
        let custom = r#"# monknux-profile: bastion
# Custom operator comment

[general]
testing_mode = false

[ports]
tcp_in = [2222, 8443, 9090]
udp_in = [51820]

[lists]
allow_ips = ["203.0.113.10/32", "10.0.0.0/8"]
deny_ips = ["198.51.100.77/32"]
ignore_ips = ["127.0.0.1/32", "203.0.113.10/32"]

[containers]
enabled = false
docker_support = false
k8s_support = true
custom_interfaces = [
  "wg0",
]
filter_forward = false

[synflood]
enabled = true
rate = "100/second"
"#;

        let docker_patched = patch_fwbull_containers_toml(custom, true, false).unwrap();
        assert!(docker_patched.contains("# Custom operator comment"));
        assert!(docker_patched.contains("tcp_in = [2222, 8443, 9090]"));
        assert!(docker_patched.contains("udp_in = [51820]"));
        assert!(docker_patched.contains(r#"allow_ips = ["203.0.113.10/32", "10.0.0.0/8"]"#));
        assert!(docker_patched.contains(r#"deny_ips = ["198.51.100.77/32"]"#));
        assert!(docker_patched.contains("enabled = true"));
        assert!(docker_patched.contains("docker_support = true"));
        assert!(docker_patched.contains("k8s_support = true"));
        assert!(docker_patched.contains(r#"custom_interfaces = ["wg0"]"#));
        assert!(docker_patched.contains("filter_forward = true"));
        assert!(docker_patched.contains("[synflood]"));

        // Enabling podman afterwards keeps docker_support = true and adds podman*
        let both_patched = patch_fwbull_containers_toml(&docker_patched, false, true).unwrap();
        assert!(both_patched.contains("docker_support = true"));
        assert!(both_patched.contains(r#"custom_interfaces = ["wg0", "podman*"]"#));
        // Idempotent second pass
        assert_eq!(
            patch_fwbull_containers_toml(&both_patched, false, true).unwrap(),
            both_patched
        );
    }

    #[test]
    fn appends_containers_section_when_missing() {
        let minimal_custom = "[ports]\ntcp_in = [2222]\n";
        let patched = patch_fwbull_containers_toml(minimal_custom, false, true).unwrap();
        assert!(patched.contains("tcp_in = [2222]"));
        assert!(patched.contains("[containers]\nenabled = true\n"));
        assert!(patched.contains("docker_support = false"));
        assert!(patched.contains(r#"custom_interfaces = ["podman*"]"#));
        assert!(patched.contains("filter_forward = true"));
    }

    #[test]
    fn rejects_invalid_toml_without_modifying_file() {
        let path = std::env::temp_dir().join(format!(
            "monknux-fw-patch-invalid-{}.toml",
            std::process::id()
        ));
        fs::write(&path, "[ports\ninvalid = ").unwrap();
        assert!(enable_containers_in_fwbull_config(&path, true, false).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "[ports\ninvalid = ");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn enable_containers_sets_0600_is_idempotent_and_creates_default_when_missing() {
        let dir = std::env::temp_dir().join(format!("monknux-fw-enable-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        // 1. Missing file creates default containers profile with mode 0600
        let missing_cfg = dir.join("fresh.toml");
        assert!(enable_containers_in_fwbull_config(&missing_cfg, true, false).unwrap());
        let fresh_body = fs::read_to_string(&missing_cfg).unwrap();
        assert!(fresh_body.contains("docker_support = true"));
        assert!(fresh_body.contains("filter_forward = true"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&missing_cfg).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        // 2. Existing custom file preserves SSH port & IP lists and is idempotent on 2nd run
        let custom_cfg = dir.join("custom.toml");
        fs::write(
            &custom_cfg,
            "[ports]\ntcp_in = [2222]\n\n[lists]\nallow_ips = [\"203.0.113.5/32\"]\n\n[containers]\nenabled = false\ndocker_support = false\nfilter_forward = false\n",
        )
        .unwrap();
        assert!(enable_containers_in_fwbull_config(&custom_cfg, true, false).unwrap());
        assert!(!enable_containers_in_fwbull_config(&custom_cfg, true, false).unwrap());
        let updated = fs::read_to_string(&custom_cfg).unwrap();
        assert!(updated.contains("tcp_in = [2222]"));
        assert!(updated.contains(r#"allow_ips = ["203.0.113.5/32"]"#));
        assert!(updated.contains("docker_support = true"));
        assert!(updated.contains("filter_forward = true"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&custom_cfg).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bundled_fwbull_profile_tomls_are_valid_and_patchable() {
        let profiles_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../packages/monknux-firewall/usr/share/monknux/fwbull-profiles");
        for name in [
            "minimal.toml",
            "web.toml",
            "containers.toml",
            "bastion.toml",
        ] {
            let path = profiles_dir.join(name);
            let raw = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("failed to read {}: {}", path.display(), e));
            let parsed: toml::Table = toml::from_str(&raw)
                .unwrap_or_else(|e| panic!("invalid TOML in {}: {}", path.display(), e));
            assert!(parsed.contains_key("ports"), "{} missing [ports]", name);
            let udp_out = parsed
                .get("ports")
                .and_then(|v| v.as_table())
                .and_then(|t| t.get("udp_out"))
                .and_then(|v| v.as_array())
                .unwrap_or_else(|| panic!("{} missing [ports].udp_out array", name));
            assert!(
                udp_out.iter().any(|v| v.as_integer() == Some(67)),
                "{} must allow outbound UDP 67 for DHCP lease renewals",
                name
            );
            assert!(
                parsed.contains_key("containers"),
                "{} missing [containers]",
                name
            );

            // Patching any bundled profile for Docker and Podman must produce valid TOML
            let docker_patched = patch_fwbull_containers_toml(&raw, true, false).unwrap();
            assert!(docker_patched.contains("docker_support = true"));
            assert!(docker_patched.contains("filter_forward = true"));
            let podman_patched = patch_fwbull_containers_toml(&raw, false, true).unwrap();
            assert!(podman_patched.contains("podman*"));
            assert!(podman_patched.contains("filter_forward = true"));
        }
    }
}
