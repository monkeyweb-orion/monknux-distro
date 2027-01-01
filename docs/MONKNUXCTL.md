# `monknuxctl` CLI Reference

`monknuxctl` (`/usr/bin/monknuxctl`) is the built-in Rust server management CLI included in every Monknux OS installation and VPS image. It provides unified inspection, security auditing, `fwbull` firewall management, container runtime installation, Btrfs snapshot/rollback management, and safe configuration backup/restore.

```text
monknuxctl <COMMAND>

Commands:
  status    Show Monknux OS version, fwbull firewall/LFD, and container runtime status
  doctor    Run a comprehensive security and system health audit
  fw        Manage the Monknux OS firewall powered by fwbull
  module    Manage Monknux OS feature modules (fwbull, docker, podman)
  config    Export or restore server configuration backups
  snapshot  Manage Btrfs root filesystem snapshots and rollbacks
  harden    Check the server against security rules (optional package monknux-harden)
  backup    Encrypted backups outside the server (optional package monknux-backup)
  tunnel    Private access with WireGuard (optional package monknux-tunnel)
```

---

## 1. `monknuxctl status`

Displays OS version, installed flavor (`/etc/monknux/flavor`), locality, hostname, kernel, `fwbull` status (`systemd` + `nftables`), and installed container runtimes.

```bash
monknuxctl status
monknuxctl status --json
```

### Example JSON Output (`--json`)

Conformant with [`schemas/v1/monknuxctl-status.schema.json`](../schemas/v1/monknuxctl-status.schema.json):

```json
{
  "schema_version": 1,
  "os": "Monknux OS 0.5.1 (Debian 13 Trixie Minimal Server)",
  "version": "0.5.1",
  "flavor": "vps-docker",
  "locality": "US",
  "hostname": "edge-node-01",
  "kernel": "6.12.27-cloud-amd64",
  "fwbull_version": "fwbull 0.x.y",
  "fwbull_service": "active",
  "fwbull_nft_active": true,
  "docker_version": "Docker version 28.x.y",
  "podman_version": null
}
```

> **Privileges:** Can be run as a regular user. Note that inspecting the kernel `nft` table (`fwbull_nft_active`) requires `root` / `sudo`.

---

## 2. `monknuxctl doctor`

Audits host security posture and system health in under a second. Designed for both interactive troubleshooting and CI/CD / fleet compliance checks.

```bash
sudo monknuxctl doctor
sudo monknuxctl doctor --json
sudo monknuxctl doctor --strict
sudo monknuxctl doctor --json --strict
```

### Flags & Exit Codes

| Flag | Effect |
|---|---|
| `--json` | Emit a structured JSON report conforming to [`schemas/v1/monknuxctl-doctor.schema.json`](../schemas/v1/monknuxctl-doctor.schema.json) (`schema_version`, `version`, `hostname`, `running_as_root`, `summary`, `checks[]`). |
| `--strict` | Exit non-zero if **any** `WARN` check is reported (by default, only `FAIL` triggers a non-zero exit code). |

| Exit Code | Meaning |
|---|---|
| `0` | All checks passed (`0` failures; and `0` warnings when `--strict` is set). |
| `1` | One or more checks returned `FAIL` (or `WARN` with `--strict`). |

### Complete Check Reference

| Check ID | Category | What It Verifies |
|---|---|---|
| `fw.installed` | `firewall` | Whether the `fwbull` package is installed (`WARN` if absent). |
| `fw.service` | `firewall` | `systemctl is-active fwbull.service` (`FAIL` if inactive). |
| `fw.nftables` | `firewall` | Kernel `nftables` table `inet fwbull` is loaded *(root only)*. |
| `fw.testing_mode` | `firewall` | `testing_mode = false` in `/etc/fwbull/fwbull.toml` *(root only)*. |
| `ssh.root_login` | `ssh` | Effective `sshd -T` `PermitRootLogin` is `no`, `prohibit-password`, or `without-password` *(root only)*. |
| `ssh.password_auth` | `ssh` | Effective `sshd -T` `PasswordAuthentication` is `no` (`WARN` if enabled) *(root only)*. |
| `ssh.empty_passwords` | `ssh` | Effective `sshd -T` `PermitEmptyPasswords` is `no` (`FAIL` if `yes`) *(root only)*. |
| `updates.unattended` | `updates` | `unattended-upgrades` installed and `APT::Periodic::Unattended-Upgrade "1"` active. |
| `updates.reboot_required` | `updates` | Checks `/var/run/reboot-required` (`WARN` if a kernel/glibc reboot is pending). |
| `kernel.apparmor` | `kernel` | `/sys/module/apparmor/parameters/enabled` is `Y`. |
| `kernel.sysctl` | `kernel` | Verifies `tcp_syncookies`, `kptr_restrict`, `dmesg_restrict`, `unprivileged_bpf_disabled`, `protected_hardlinks`, `protected_symlinks` are `>= 1`. |
| `system.systemd` | `system` | `systemctl --failed` reports zero failed units (`FAIL` if any failed). |
| `system.disk_root` | `system` | Root `/` usage (`<80%` OK, `80–89%` WARN, `>=90%` FAIL). |
| `system.swap` | `system` | At least one active swap/ZRAM device in `/proc/swaps`. |
| `containers.docker_daemon` | `containers` | When `docker-ce` is installed: `/etc/docker/daemon.json` enables `live-restore: true` and `log-opts.max-size`. |
| `containers.fwbull_antibypass` | `containers` | When Docker or Podman is installed: `fwbull.toml` enables `filter_forward = true` (and `docker_support = true` for Docker). |

> **Conditional & non-root check IDs:** When run without `root` privileges, `doctor` emits `fw.privileges` and `ssh.privileges` (`WARN`) instead of inspecting `nftables`, `fwbull.toml`, or `sshd -T`. If `/etc/fwbull/fwbull.toml` is unreadable, `fw.config` (`FAIL`) is emitted; if `openssh-server` is not installed, `ssh.installed` (`OK`) is emitted.

> **Checks of optional packages (from `0.5.0`):** Packages can add checks in their own category, such as `backup.last_run`. If the program of a package does not work, `<name>.doctor` (`WARN`) is emitted instead. See [Adding Checks to `monknuxctl doctor`](DOCTOR-CHECKS.md).

---

## 3. Firewall Management (`monknuxctl fw`)

Wraps [`fwbull`](https://github.com/monkeyweb-orion/fwbull) (`nftables` + Login Failure Daemon + portscan detection) with curated production profiles.

### Subcommands

| Command | Root Required | Description |
|---|---|---|
| `monknuxctl fw status` | Yes | Show `fwbull` service status and active `nftables` ruleset. |
| `monknuxctl fw top` | Yes | Launch the live `fwbulltop` terminal monitor (blocked IPs, active hits, LFD events). |
| `monknuxctl fw audit` | Yes | Compare listening host sockets against allowed `fwbull` rules (`fwbull audit`). |
| `monknuxctl fw reload` | Yes | Restart/reload `fwbull` ruleset from `/etc/fwbull/fwbull.toml`. |
| `monknuxctl fw allow-ip <IP\|CIDR> [COMMENT]` | Yes | Permanently allow an IPv4/IPv6 address or CIDR (`fwbull -a`), validated before invocation. |
| `monknuxctl fw deny-ip <IP\|CIDR> [COMMENT]` | Yes | Permanently ban an IPv4/IPv6 address or CIDR (`fwbull -d`), validated before invocation. |
| `monknuxctl fw profile <PROFILE> [--extra-tcp PORTS] [--containers] [--confirm SECONDS]` | Yes | Render `/etc/fwbull/fwbull.toml` (mode `0600`) for `<PROFILE>` and restart `fwbull`. With `--confirm <5-600>`, activates an anti-lockout watchdog that rolls back automatically if unconfirmed, even if the server reboots first. Keeps your outbound rules (see [Built-In Profiles](#built-in-profiles)). |
| `monknuxctl fw confirm` | Yes | Confirm a pending `--confirm` firewall profile change (can be run from a second SSH session to verify connectivity before persisting). |
| `monknuxctl fw render [PROFILE] [--extra-tcp PORTS] [--containers]` | No | Preview the generated `fwbull.toml` on stdout without touching `/etc/fwbull/fwbull.toml`. |

### Built-In Profiles

All built-in profiles block inbound connections except on the ports listed below. **Outbound traffic is not filtered by default** (`filter_outbound = false`).

To restrict outbound connections from the host:

1. In `/etc/fwbull/fwbull.toml`, add every port your workloads need to `tcp_out` / `udp_out`, for example SMTP (`587`/`465`), external databases (`5432`/`3306`), or WireGuard.
2. Set `filter_outbound = true`.
3. Run `sudo monknuxctl fw reload`.

Applying a profile with `monknuxctl fw profile` rewrites the file but keeps your outbound rules: `filter_outbound`, the `tcp_deny_out` / `udp_deny_out` lists, and, while filtering is on, `tcp_out`, `udp_out`, and `icmp_out`. Comments and other manual changes are not kept. If the existing file cannot be read, the command warns you and applies the profile with outbound filtering off. To turn filtering off, set `filter_outbound = false` and reload. `monknuxctl fw render` always shows the profile defaults.

### Firewall Rules During Boot

`fwbull` starts only after the network is online. To cover the time before that, `monknux-fw-early.service` loads the inbound and forward rules from your `fwbull` configuration into a temporary table, `inet monknux_early`, before any network interface is configured. The table is removed as soon as `fwbull` has loaded its own rules.

- **Outbound traffic is not filtered until `fwbull` starts**, even with `filter_outbound = true`, so the server can still reach cloud metadata or network storage while it boots.
- If `fwbull` fails to start, the temporary rules stay in place: the server remains filtered, with the same inbound ports open. They are removed when `fwbull` recovers or when you stop `fwbull.service`.
- If `fwbull` cannot read its configuration, no temporary rules are loaded and the boot continues unfiltered. Check `systemctl status monknux-fw-early.service fwbull.service`.
- If you disable `fwbull.service`, the temporary rules are not loaded either.

### Unconfirmed Changes and Reboots

With `--confirm`, the previous configuration is saved in `/var/lib/monknux/fw-confirm/` before anything changes. If the server restarts before you confirm, `monknux-fw-rollback.service` restores it before `fwbull` starts. While a confirmation timer is running, other `fw profile` and `module enable docker|podman` changes are refused.

| Profile | Inbound TCP | Inbound UDP | Outbound List (only with `filter_outbound = true`) | LFD / Portscan Thresholds | Container Anti-Bypass |
|---|---|---|---|---|---|
| `minimal` | `22` | *(none)* | TCP `22,53,80,443`; UDP `53,67,123` | 5 failures → 1h ban; 4 temp bans → perm block; 5 scans | Off (unless `--containers`) |
| `web` | `22, 80, 443` | `443` (HTTP/3 QUIC) | TCP `22,53,80,443`; UDP `53,67,123` | Same as `minimal` + monitors `nginx` journal unit | Off (unless `--containers`) |
| `containers` | `22, 80, 443` | *(none)* | TCP `22,53,80,443`; UDP `53,67,123` | Same as `minimal` | **On** (`docker_support`, `filter_forward`, `podman*`, allows `172.17.0.0/16`) |
| `bastion` | `22` | *(none)* | TCP `22,53,80,443`; UDP `53,67,123` | **Strict:** 3 failures → 2h ban; 2 temp bans → perm block; 3 scans + SYN flood (`100/s`) + SSH port flood (`10/60s`) | Off (unless `--containers`) |

### Examples

```bash
# Preview the web profile with an extra port before applying
monknuxctl fw render web --extra-tcp 8443

# Apply containers profile with extra API ports (8080 and 9090)
sudo monknuxctl fw profile containers --extra-tcp 8080,9090

# Apply bastion profile safely over SSH with a 60-second anti-lockout rollback timer
sudo monknuxctl fw profile bastion --confirm 60

# (Optional, from a new SSH session) confirm connectivity and cancel rollback
sudo monknuxctl fw confirm

# Allow an office CIDR or ban an abusive IP
sudo monknuxctl fw allow-ip 203.0.113.0/24 "Office VPN"
sudo monknuxctl fw deny-ip 198.51.100.42 "Credential stuffing"

# Inspect live firewall telemetry
sudo monknuxctl fw top
```

---

## 4. Feature Modules (`monknuxctl module`)

List installed Monknux modules or install container runtimes post-deployment.

```bash
monknuxctl module list
sudo monknuxctl module enable docker
sudo monknuxctl module enable podman

# Optional: protect the fwbull reload with the anti-lockout confirmation timer (5-600s)
sudo monknuxctl module enable docker --confirm 60
```

What `module enable docker` does automatically:
1. Downloads the official Docker GPG key (`download.docker.com`) and **verifies its exact GPG fingerprint** (`9DC858229FC7DD38854AE2D88D81803C0EBFCD88`) in an isolated temporary keyring.
2. Configures the Debian 13 (`trixie`) Docker APT repository.
3. Installs `docker-ce`, `docker-ce-cli`, `containerd.io`, `docker-compose-plugin`, writes hardened `/etc/docker/daemon.json` (`live-restore: true`, JSON log rotation `10m × 3`), and enables Docker security updates in `unattended-upgrades` (`/etc/apt/apt.conf.d/99-monknux-docker-auto-upgrades`).
4. If `fwbull` is installed, updates **only** the `[containers]` section of `/etc/fwbull/fwbull.toml` (`enabled = true`, `docker_support = true`, `filter_forward = true`) — preserving all custom SSH/TCP/UDP ports, allow/deny/ignore IP lists, and LFD rules — and restarts `fwbull` (with automatic rollback if `fwbull restart` fails, or timed rollback if `--confirm <SECONDS>` is passed).

What `module enable podman` does automatically:
1. Installs `podman`, `uidmap`, `slirp4netns`, `passt`, `fuse-overlayfs`, and `dbus-user-session`.
2. If `fwbull` is installed, updates **only** the `[containers]` section of `/etc/fwbull/fwbull.toml` (`enabled = true`, `custom_interfaces` including `"podman*"`, `filter_forward = true`) while preserving all existing ports, IP lists, and LFD rules (and supporting `--confirm <SECONDS>`).

---

## 5. Configuration Backup & Restore (`monknuxctl config`)

Create portable, strict `0600` `.tar.gz` backups of server configuration for disaster recovery or cloning configuration across nodes.

```bash
# Export current server configuration (default path: /root/monknux-config-backup.tar.gz)
sudo monknuxctl config export /root/edge-node-01.tar.gz

# Inspect what would be restored without changing the system
sudo monknuxctl config restore /root/edge-node-01.tar.gz --dry-run

# Restore configuration and reload systemd, sysctl, and fwbull
sudo monknuxctl config restore /root/edge-node-01.tar.gz --reload
```

### Paths Included in Backup Archives

Every backup archive contains `monknux-manifest.json`, `packages-manual.txt` (`apt-mark showmanual`), and regular files from:

- `/etc/monknux`
- `/etc/fwbull`
- `/etc/ssh/sshd_config.d`
- `/etc/systemd/network`
- `/etc/systemd/journald.conf.d`
- `/etc/systemd/zram-generator.conf`
- `/etc/sysctl.d/99-monknux-base.conf` & `/etc/sysctl.d/99-monknux-security.conf`
- `/etc/apt/sources.list.d`, `/etc/apt/apt.conf.d/80-monknux-btrfs-snapshot`, `/etc/apt/apt.conf.d/99-monknux`, `/etc/apt/apt.conf.d/99-monknux-auto-upgrades`, `/etc/apt/apt.conf.d/99-monknux-docker-auto-upgrades`
- `/etc/docker/daemon.json`
- `/etc/containers/containers.conf.d`
- `/etc/hostname` & `/etc/timezone`

### Archive Safety Guarantees
- Created with strict `0600` permissions (never world-readable).
- During `restore`, entries are pre-validated against absolute paths, `..` path traversal, symlinks, and special files inside an isolated `0700` staging directory before any file is copied into `/etc`.

---

## 6. Btrfs Snapshots & Pre-Upgrade Rollbacks (`monknuxctl snapshot`)

When Monknux OS is installed on **Btrfs**, `monknux-install` automatically provisions rollback-safe subvolumes (`@`, `@home`, `@var-log`, `@var-cache`, `@var-lib-docker`, `@snapshots`) with `compress=zstd:3` — keeping `/var/lib/dpkg` inside `@` so package state rolls back atomically with binaries — and enables the APT `DPkg::Pre-Invoke` hook (`/etc/apt/apt.conf.d/80-monknux-btrfs-snapshot`). On LVM/LUKS layouts with a separate `/boot` partition (or legacy `@var` layouts), `monknuxctl snapshot rollback` prints the warning and aborts **before** touching `@`, requiring `--force` to proceed anyway.

Before `apt upgrade` or `apt install` modifies packages on a Btrfs root, Monknux automatically creates a read-only snapshot in `/.snapshots` (keeping the latest 10 `apt` snapshots by default; override with `MONKNUX_APT_SNAPSHOT_KEEP`, or skip with `MONKNUX_SKIP_SNAPSHOT=1`). On non-Btrfs filesystems (`ext4`/`xfs`), the APT hook is a silent no-op.

```bash
# List available Btrfs snapshots (JSON conforms to schemas/v1/monknuxctl-snapshot-list.schema.json;
# requires sudo since /.snapshots is 0750; also detects booted GRUB recovery snapshots via `booted_snapshot`)
sudo monknuxctl snapshot list
sudo monknuxctl snapshot list --json

# Create a manual read-only snapshot before a major change
# Optional flags: --trigger <TAG> (default: manual), --writable, --keep <N>
sudo monknuxctl snapshot create --description "before kernel upgrade"

# Roll back root subvolume (@) to a previous snapshot (saves current @ as pre-rollback unless --no-backup)
sudo monknuxctl snapshot rollback 20261215-160000-apt
# On layouts with a separate /boot or /var mount, pass --force after reviewing the warning
sudo monknuxctl snapshot rollback 20261215-160000-apt --force
sudo reboot

# Regenerate GRUB recovery boot menu entries (/etc/grub.d/41_monknux_snapshots)
sudo monknuxctl snapshot refresh-grub

# Remove an old snapshot
sudo monknuxctl snapshot delete 20261215-160000-pre-rollback
```

For booting a snapshot directly from GRUB when the primary root fails to boot, see [RECOVERY.md](RECOVERY.md).

---

## 7. Optional Packages (`monknuxctl harden`, `monknuxctl backup`, `monknuxctl tunnel`)

> Available from Monknux OS `0.5.0`, and `monknuxctl tunnel` from `0.5.1`.

These commands run programs that are not part of the images and have their own releases:

| Command | Package |
|---|---|
| `monknuxctl harden` | [`monknux-harden`](https://github.com/monkeyweb-orion/monknux-harden): checks the server against ANSSI BP-028 and Ubuntu 24.04 STIG rules |
| `monknuxctl backup` | [`monknux-backup`](https://github.com/monkeyweb-orion/monknux-backup): encrypted backups outside the server |
| `monknuxctl tunnel` | [`monknux-tunnel`](https://github.com/monkeyweb-orion/monknux-tunnel): private access with WireGuard |

```bash
sudo apt update && sudo apt install monknux-harden
sudo monknuxctl harden report
monknuxctl harden --help
```

All arguments, including `--help`, go to the program, and the exit status is the one it returns. If the package is not installed, the command shows how to install it and exits with status `127`.

See [OPTIONAL-PACKAGES.md](OPTIONAL-PACKAGES.md) for how to use each one.
