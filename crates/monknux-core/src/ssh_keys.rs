use anyhow::{Context, Result, bail};
use std::collections::HashSet;
use std::process::Command;

const ALLOWED_SSH_KEY_TYPES: &[&str] = &[
    "ssh-ed25519",
    "ssh-rsa",
    "ecdsa-sha2-nistp256",
    "ecdsa-sha2-nistp384",
    "ecdsa-sha2-nistp521",
    "sk-ssh-ed25519@openssh.com",
    "sk-ecdsa-sha2-nistp256@openssh.com",
];

/// Extract the GitHub username from a `gh:<username>` reference (case-insensitive prefix).
pub fn parse_github_key_ref(entry: &str) -> Option<&str> {
    let trimmed = entry.trim();
    if trimmed.len() >= 3 && trimmed[..3].eq_ignore_ascii_case("gh:") {
        Some(trimmed[3..].trim())
    } else {
        None
    }
}

/// Validate a GitHub username according to GitHub's naming rules
/// (1-39 ASCII alphanumeric or single hyphen chars; no leading/trailing/consecutive hyphens).
pub fn validate_github_username(username: &str) -> Result<()> {
    if username.is_empty()
        || username.len() > 39
        || username.starts_with('-')
        || username.ends_with('-')
        || username.contains("--")
        || !username
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        bail!(
            "invalid GitHub username '{}' in gh:<username> SSH key reference",
            username
        );
    }
    Ok(())
}

/// Validate a single `ssh_authorized_keys` entry (either a literal SSH public key
/// or a `gh:<username>` reference).
pub fn validate_ssh_key_entry(entry: &str) -> Result<()> {
    if entry.chars().any(|c| c.is_control()) {
        bail!("SSH authorized key entries must be single-line strings without control characters");
    }
    let trimmed = entry.trim();
    if trimmed.is_empty() {
        bail!("SSH authorized key entry cannot be empty");
    }
    if let Some(username) = parse_github_key_ref(trimmed) {
        validate_github_username(username)?;
    }
    Ok(())
}

/// Parse OpenSSH public keys from a multi-line body (e.g. `https://github.com/<user>.keys`).
pub fn parse_authorized_keys_body(raw: &str, default_comment: Option<&str>) -> Vec<String> {
    let mut keys = Vec::new();
    let mut seen = HashSet::new();

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.chars().any(|c| c.is_control())
        {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(key_type) = parts.next() else {
            continue;
        };
        let Some(key_blob) = parts.next() else {
            continue;
        };
        if !ALLOWED_SSH_KEY_TYPES.contains(&key_type) {
            continue;
        }
        if key_blob.len() < 16
            || !key_blob
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '='))
        {
            continue;
        }
        let existing_comment: Vec<&str> = parts.collect();
        let normalized = if !existing_comment.is_empty() {
            format!("{} {} {}", key_type, key_blob, existing_comment.join(" "))
        } else if let Some(tag) = default_comment {
            format!("{} {} {}", key_type, key_blob, tag)
        } else {
            format!("{} {}", key_type, key_blob)
        };

        let dedup_key = format!("{} {}", key_type, key_blob);
        if seen.insert(dedup_key) {
            keys.push(normalized);
        }
    }

    keys
}

/// Fetch public SSH keys for a GitHub user via HTTPS (`https://github.com/<username>.keys`).
pub fn fetch_github_ssh_keys(username: &str) -> Result<Vec<String>> {
    validate_github_username(username)?;
    let url = format!("https://github.com/{}.keys", username);
    let output = Command::new("curl")
        .args([
            "-fsSL",
            "--connect-timeout",
            "5",
            "--max-time",
            "15",
            "--proto",
            "=https",
            "--tlsv1.2",
            &url,
        ])
        .output()
        .with_context(|| format!("failed to run curl to fetch GitHub keys from {}", url))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!(
            "failed to fetch GitHub SSH keys for '{}' ({}): {}",
            username,
            url,
            stderr.trim()
        );
    }

    let body = String::from_utf8_lossy(&output.stdout);
    let tag = format!("gh:{}", username);
    let keys = parse_authorized_keys_body(&body, Some(&tag));
    if keys.is_empty() {
        bail!(
            "GitHub user '{}' has no supported public SSH keys at {}",
            username,
            url
        );
    }
    Ok(keys)
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ResolvedSshKeys {
    pub keys: Vec<String>,
    pub warnings: Vec<String>,
}

/// Resolve all configured `ssh_authorized_keys`, expanding `gh:<username>` entries
/// when network access is available. Any failed GitHub fetch is recorded as a warning
/// rather than immediately failing so offline installs with fallback auth still succeed.
pub fn resolve_ssh_authorized_keys(entries: &[String]) -> ResolvedSshKeys {
    resolve_ssh_authorized_keys_with(entries, fetch_github_ssh_keys)
}

fn resolve_ssh_authorized_keys_with<F>(entries: &[String], mut fetcher: F) -> ResolvedSshKeys
where
    F: FnMut(&str) -> Result<Vec<String>>,
{
    let mut out = ResolvedSshKeys::default();
    let mut seen = HashSet::new();

    for entry in entries {
        let trimmed = entry.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(username) = parse_github_key_ref(trimmed) {
            match fetcher(username) {
                Ok(fetched) => {
                    for k in fetched {
                        if seen.insert(k.clone()) {
                            out.keys.push(k);
                        }
                    }
                }
                Err(e) => {
                    out.warnings.push(format!(
                        "Could not import GitHub SSH keys for 'gh:{}': {}",
                        username, e
                    ));
                }
            }
        } else if seen.insert(trimmed.to_string()) {
            out.keys.push(trimmed.to_string());
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_validates_github_key_refs() {
        assert_eq!(parse_github_key_ref("gh:octocat"), Some("octocat"));
        assert_eq!(parse_github_key_ref("GH:monkey-web"), Some("monkey-web"));
        assert_eq!(parse_github_key_ref("ssh-ed25519 AAAA..."), None);

        validate_ssh_key_entry("gh:octocat").unwrap();
        validate_ssh_key_entry("gh:a1-b2").unwrap();
        validate_ssh_key_entry("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAITest user@host").unwrap();

        assert!(validate_ssh_key_entry("gh:").is_err());
        assert!(validate_ssh_key_entry("gh:-leading").is_err());
        assert!(validate_ssh_key_entry("gh:trailing-").is_err());
        assert!(validate_ssh_key_entry("gh:double--dash").is_err());
        assert!(validate_ssh_key_entry("gh:../etc/passwd").is_err());
        assert!(validate_ssh_key_entry("gh:user?foo=bar").is_err());
        assert!(validate_ssh_key_entry("gh:octocat\nssh-ed25519 evil").is_err());
        assert!(validate_ssh_key_entry("").is_err());
    }

    #[test]
    fn parses_github_keys_response_and_filters_invalid_lines() {
        let body = "\
# comment line
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINotARealKeyJustForUnitTesting1234
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINotARealKeyJustForUnitTesting1234 duplicate
ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQCTestKeyBlob1234567890== existing@comment
invalid-type AAAAB3NzaC1yc2EAAAADAQABAAABAQCTestKeyBlob1234567890==
ssh-ed25519 short
";
        let keys = parse_authorized_keys_body(body, Some("gh:octocat"));
        assert_eq!(keys.len(), 2);
        assert_eq!(
            keys[0],
            "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINotARealKeyJustForUnitTesting1234 gh:octocat"
        );
        assert_eq!(
            keys[1],
            "ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQCTestKeyBlob1234567890== existing@comment"
        );
    }

    #[test]
    fn resolves_mixed_static_and_github_keys_gracefully_offline() {
        let entries = vec![
            "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIStaticKey123456789012345 static@host".to_string(),
            "gh:octocat".to_string(),
            "gh:offline-user".to_string(),
        ];
        let resolved = resolve_ssh_authorized_keys_with(&entries, |user| {
            if user == "octocat" {
                Ok(vec![
                    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGitHubKey123456789012345 gh:octocat"
                        .to_string(),
                ])
            } else {
                bail!("network unreachable")
            }
        });
        assert_eq!(resolved.keys.len(), 2);
        assert_eq!(resolved.warnings.len(), 1);
        assert!(resolved.warnings[0].contains("gh:offline-user"));
    }
}
