//! Checks that optional packages add to `monknuxctl doctor`.
//!
//! The contract is in `docs/DOCTOR-CHECKS.md` and `schemas/v1/monknuxctl-doctor-checks.schema.json`.
//! A program that breaks it becomes a warning, and never stops the other checks.

use crate::doctor::{CheckStatus, DoctorCheck};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

pub const PROGRAM_DIR: &str = "/usr/libexec/monknux/doctor.d";
pub const TIMEOUT: Duration = Duration::from_secs(5);
const MAX_OUTPUT: u64 = 64 * 1024;

/// Categories and ID prefixes of the built-in checks
const RESERVED: [&str; 7] = [
    "firewall",
    "fw",
    "ssh",
    "updates",
    "kernel",
    "system",
    "containers",
];

/// ID of the warning about the program itself, as in `backup.doctor`
const OWN_ID: &str = "doctor";

#[derive(Deserialize)]
struct Version {
    schema_version: u32,
}

#[derive(Deserialize)]
struct Output {
    checks: Vec<Check>,
}

#[derive(Deserialize)]
struct Check {
    id: String,
    status: CheckStatus,
    message: String,
    hint: Option<String>,
}

/// Runs every program in `dir` at the same time. The order of the result is the order of the names.
pub fn run_all(dir: &Path, timeout: Duration) -> Vec<DoctorCheck> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    // Other names are ignored, such as the `.dpkg-new` files of an upgrade
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|name| is_name(name, b'-') && !RESERVED.contains(&name.as_str()))
        .collect();
    names.sort();

    thread::scope(|scope| {
        let running: Vec<_> = names
            .iter()
            .map(|name| scope.spawn(move || checks_of(dir, name, timeout)))
            .collect();
        running
            .into_iter()
            .flat_map(|r| r.join().expect("a doctor.d thread panicked"))
            .collect()
    })
}

fn checks_of(dir: &Path, name: &str, timeout: Duration) -> Vec<DoctorCheck> {
    let program = dir.join(name);
    run(&program, timeout)
        .and_then(|output| parse(name, &output))
        .unwrap_or_else(|e| {
            vec![DoctorCheck {
                id: format!("{name}.{OWN_ID}"),
                category: name.to_string(),
                status: CheckStatus::Warn,
                message: one_line(&format!("Could not get the checks of {name}: {e:#}")),
                hint: Some(format!(
                    "Run `{}` to see the problem, and check for updates of its package.",
                    program.display()
                )),
            }]
        })
}

fn run(program: &Path, timeout: Duration) -> Result<Vec<u8>> {
    let deadline = Instant::now() + timeout;
    let mut child = Command::new(program)
        .env_clear()
        .env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin")
        .env("LC_ALL", "C.UTF-8")
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .context("it could not be started")?;
    let result = read(&mut child, deadline);
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    let (output, status) = result?;
    ensure!(status.success(), "it failed ({status})");
    Ok(output)
}

fn read(child: &mut Child, deadline: Instant) -> Result<(Vec<u8>, ExitStatus)> {
    let stdout = child.stdout.take().context("it has no output")?;
    let (sender, receiver) = mpsc::channel();
    // Not joined: a process left behind by the program could keep the output open
    thread::spawn(move || {
        let mut output = Vec::new();
        let result = stdout.take(MAX_OUTPUT + 1).read_to_end(&mut output);
        let _ = sender.send(result.map(|_| output));
    });
    let output = receiver
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .ok()
        .context("it took too long")?
        .context("its output could not be read")?;
    ensure!(output.len() as u64 <= MAX_OUTPUT, "its output is too long");
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok((output, status));
        }
        ensure!(Instant::now() < deadline, "it took too long");
        thread::sleep(Duration::from_millis(5));
    }
}

fn parse(name: &str, output: &[u8]) -> Result<Vec<DoctorCheck>> {
    // The version comes first: the rest of another version may be different
    let version: Version = serde_json::from_slice(output).context("invalid output")?;
    if version.schema_version != monknux_core::SCHEMA_VERSION_V1 {
        bail!(
            "version {} of its output is not supported by this version of Monknux OS",
            version.schema_version
        );
    }
    let output: Output = serde_json::from_slice(output).context("invalid output")?;
    let mut seen = HashSet::new();
    let mut checks = Vec::new();
    for check in output.checks {
        ensure!(
            is_name(&check.id, b'_') && check.id != OWN_ID,
            "invalid check ID {:?}",
            check.id
        );
        ensure!(
            seen.insert(check.id.clone()),
            "repeated check ID {}",
            check.id
        );
        let message = one_line(&check.message);
        ensure!(!message.is_empty(), "check {} has no message", check.id);
        checks.push(DoctorCheck {
            id: format!("{name}.{}", check.id),
            category: name.to_string(),
            status: check.status,
            message,
            hint: check.hint.map(|h| one_line(&h)).filter(|h| !h.is_empty()),
        });
    }
    Ok(checks)
}

/// Lowercase letters, digits, and `separator`, starting with a letter
fn is_name(name: &str, separator: u8) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == separator)
}

/// Keeps line breaks and terminal codes out of the report
fn one_line(text: &str) -> String {
    text.split(|c: char| c.is_control() || c.is_whitespace())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"{"schema_version": 1, "checks": [
        {"id": "last_run", "status": "ok", "message": "Last backup: 3 hours ago"},
        {"id": "timer", "status": "fail", "message": "Off\n\u001b[2Jnow", "hint": "Turn it on"}]}"#;

    #[test]
    fn adds_the_name_and_removes_terminal_codes() {
        let checks = parse("backup", GOOD.as_bytes()).unwrap();
        assert_eq!(checks[0].id, "backup.last_run");
        assert_eq!(checks[0].category, "backup");
        assert_eq!(checks[0].status, CheckStatus::Ok);
        assert_eq!(checks[0].hint, None);
        assert_eq!(checks[1].status, CheckStatus::Fail);
        assert_eq!(checks[1].message, "Off [2Jnow");
        assert_eq!(checks[1].hint.as_deref(), Some("Turn it on"));
        assert!(
            parse("backup", br#"{"schema_version": 1, "checks": []}"#)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn rejects_output_outside_the_contract() {
        let error = |text: &str| format!("{:#}", parse("x", text.as_bytes()).err().unwrap());
        let one = |check: &str| format!(r#"{{"schema_version": 1, "checks": [{check}]}}"#);
        let ok = r#"{"id": "a", "status": "ok", "message": "m"}"#;

        assert!(error("").contains("invalid output"));
        assert!(error(r#"{"checks": []}"#).contains("schema_version"));
        assert!(error(r#"{"schema_version": 2, "other": 1}"#).contains("version 2"));
        assert!(error(&one(&ok.replace("ok", "info"))).contains("info"));
        assert!(error(&one(&ok.replace("\"m\"", "\" \\n\""))).contains("no message"));
        assert!(error(&one(&format!("{ok}, {ok}"))).contains("repeated"));
        for id in ["", "A", "1a", "a.b", "doctor"] {
            assert!(error(&one(&ok.replace("\"a\"", &format!("\"{id}\"")))).contains("check ID"));
        }
    }

    /// Written by another process: a program that this process still has open for writing cannot
    /// run, and tests in other threads can hold it open by starting processes.
    fn install(dir: &Path, name: &str, script: &str) {
        let status = Command::new("sh")
            .args(["-c", r#"printf '%s' "$2" > "$1" && chmod 755 "$1""#, "sh"])
            .arg(dir.join(name))
            .arg(format!("#!/bin/sh\n{script}\n"))
            .status()
            .unwrap();
        assert!(status.success());
    }

    #[test]
    fn a_broken_program_does_not_stop_the_others() {
        let dir = std::env::temp_dir().join(format!("monknux-doctor-d-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        install(&dir, "good", &format!("cat <<'EOF'\n{GOOD}\nEOF"));
        install(&dir, "failed", "exit 3");
        install(&dir, "large", "exec head -c 100000 /dev/zero");
        install(&dir, "slow", "exec sleep 30");
        install(&dir, "leftover", "sleep 4 &");
        // Ignored: the name of a built-in category, and a file of an upgrade
        install(&dir, "ssh", "exit 3");
        install(&dir, "good.dpkg-new", "exit 3");
        fs::write(dir.join("not-executable"), "").unwrap();

        let start = Instant::now();
        let checks = run_all(&dir, Duration::from_secs(2));
        assert!(start.elapsed() < Duration::from_secs(4), "not in parallel");
        fs::remove_dir_all(&dir).unwrap();

        let found: Vec<(&str, &str)> = checks
            .iter()
            .map(|c| (c.id.as_str(), c.message.as_str()))
            .collect();
        let expected = [
            ("failed.doctor", "exit status: 3"),
            ("good.last_run", "3 hours ago"),
            ("good.timer", "Off"),
            ("large.doctor", "too long"),
            ("leftover.doctor", "took too long"),
            ("not-executable.doctor", "could not be started"),
            ("slow.doctor", "took too long"),
        ];
        assert_eq!(found.len(), expected.len(), "{found:?}");
        for ((id, message), (expected_id, part)) in found.iter().zip(expected) {
            assert_eq!(*id, expected_id);
            assert!(message.contains(part), "{id}: {message}");
        }
        assert!(
            checks
                .iter()
                .filter(|c| c.id.ends_with(".doctor"))
                .all(|c| c.status == CheckStatus::Warn)
        );
        assert!(
            run_all(&dir, TIMEOUT).is_empty(),
            "a missing folder is not an error"
        );
    }

    #[test]
    fn schema_matches_the_code() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../schemas/v1/monknuxctl-doctor-checks.schema.json");
        let schema: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let version = &schema["properties"]["schema_version"]["const"];
        assert_eq!(version, monknux_core::SCHEMA_VERSION_V1);
        let check = &schema["properties"]["checks"]["items"];
        assert_eq!(
            check["required"],
            serde_json::json!(["id", "status", "message"])
        );
        let fields: Vec<&String> = check["properties"].as_object().unwrap().keys().collect();
        assert_eq!(fields.len(), 4, "{fields:?}");
        for status in check["properties"]["status"]["enum"].as_array().unwrap() {
            serde_json::from_value::<CheckStatus>(status.clone()).unwrap();
        }
        assert_eq!(
            check["properties"]["status"]["enum"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        assert_eq!(check["properties"]["id"]["pattern"], "^[a-z][a-z0-9_]*$");
        assert_eq!(check["properties"]["id"]["not"]["const"], OWN_ID);
    }
}
