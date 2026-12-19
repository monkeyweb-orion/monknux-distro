# Security & Hardening Architecture

Monknux OS applies a **defense-in-depth** server security baseline out of the box on all hardened flavors (`vps-secure`, `vps-docker`, `vps-podman`, and ISO installs with `monknux-firewall` enabled). Every control listed below is continuously verifiable with `sudo monknuxctl doctor`.

> Found a vulnerability? Follow the responsible disclosure process in [SECURITY.md](../SECURITY.md).

---

## 1. Host Firewall & Intrusion Prevention (`fwbull`)

Monknux OS replaces legacy `iptables` / `ufw` / `fail2ban` stacks with **[`fwbull`](https://github.com/monkeyweb-orion/fwbull)**, a single native Rust daemon managing **`nftables`** (`table inet fwbull`) and real-time intrusion prevention:

- **Default-Deny Inbound Policy:** Only explicitly configured TCP/UDP ports are accepted (port `22/tcp` by default in `minimal` and `bastion`; `22, 80, 443` in `web` and `containers`).
- **Integrated Login Failure Daemon (LFD):** Watches `systemd-journald` units (`ssh`, `sshd`, `dropbear`, and `nginx` in `web`) and automatically bans brute-force sources (temporary ban escalating to permanent block after repeated offenses).
- **Portscan Detection:** Automatically bans hosts probing multiple closed ports within a 60-second window.
- **SYN Flood & SSH Port Flood Protection:** Enabled automatically in the `bastion` profile (`100/s` SYN rate limit, `10` SSH hits per `60s`).
- **Container Anti-Bypass (`filter_forward`):** Standard Docker `iptables` NAT rules can expose `-p 8080:8080` directly to the internet even when a host firewall denies `8080`. With `containers` enabled (`vps-docker`, `vps-podman`, or `monknuxctl fw profile containers`), `fwbull` enforces forward-chain filtering so container ports respect host firewall rules.

Configuration file: `/etc/fwbull/fwbull.toml` (permissions `0600`).

---

## 2. OpenSSH Hardening & Drop-In Precedence

`monknux-firewall` ships `/etc/ssh/sshd_config.d/99-monknux-hardening.conf`:

```text
PermitRootLogin prohibit-password
PubkeyAuthentication yes
PasswordAuthentication no
PermitEmptyPasswords no
KbdInteractiveAuthentication no
X11Forwarding no
LoginGraceTime 30
MaxAuthTries 4
ClientAliveInterval 300
ClientAliveCountMax 2
```

### Understanding OpenSSH First-Match Precedence
OpenSSH evaluates `Include /etc/ssh/sshd_config.d/*.conf` in lexical order and applies the **first** value seen for each directive:

- **VPS / key-only installs:** Only `99-monknux-hardening.conf` is present → password login is strictly disabled (`PasswordAuthentication no`).
- **Password-only ISO installs:** If you install via ISO with a password and **no** SSH public keys (without checking *Disable SSH password authentication*), `monknux-install` writes `/etc/ssh/sshd_config.d/50-monknux-password-auth.conf` (`PasswordAuthentication yes`) so it takes precedence over `99-monknux-hardening.conf` and prevents lockout. Once you add an SSH key, delete `50-monknux-password-auth.conf` and reload `sshd` to enforce key-only SSH.

Verify effective SSH policy at any time:
```bash
sudo sshd -T | grep -E 'permitrootlogin|passwordauthentication|permitemptypasswords'
sudo monknuxctl doctor
```

---

## 3. Kernel & Network Hardening (`sysctl`)

`monknux-firewall` installs `/etc/sysctl.d/99-monknux-security.conf`:

| Parameter | Value | Purpose |
|---|---|---|
| `net.ipv4.tcp_syncookies` | `1` | SYN flood resilience |
| `net.ipv4.tcp_rfc1337` | `1` | Mitigate TCP TIME-WAIT assassination |
| `net.ipv4.conf.{all,default}.rp_filter` | `2` | Loose reverse-path filtering (RFC 3704 — prevents spoofing without breaking WireGuard or multi-homed containers) |
| `net.ipv4.conf.{all,default}.accept_redirects` | `0` | Ignore IPv4 ICMP redirects |
| `net.ipv6.conf.{all,default}.accept_redirects` | `0` | Ignore IPv6 ICMP redirects |
| `net.ipv4.conf.all.send_redirects` | `0` | Do not send ICMP redirects |
| `net.ipv4.conf.all.accept_source_route` | `0` | Reject IPv4 source-routed packets |
| `net.ipv6.conf.all.accept_source_route` | `0` | Reject IPv6 source-routed packets |
| `kernel.kptr_restrict` | `1` | Hide kernel pointer addresses from unprivileged users |
| `kernel.dmesg_restrict` | `1` | Restrict `dmesg` kernel log reads to `CAP_SYSLOG` |
| `kernel.unprivileged_bpf_disabled` | `1` | Prevent unprivileged eBPF exploitation |
| `kernel.yama.ptrace_scope` | `1` | Restrict `ptrace` to direct parent processes |
| `fs.protected_hardlinks` | `1` | Prevent hardlink TOCTOU attacks |
| `fs.protected_symlinks` | `1` | Prevent symlink attacks in world-writable sticky dirs (`/tmp`) |

Base server tuning (`/etc/sysctl.d/99-monknux-base.conf`, included in `monknux-base`) also configures `vm.swappiness = 10`, `fs.inotify.max_user_watches = 524288`, `net.core.somaxconn = 4096`, and `net.core.default_qdisc = fq`.

---

## 4. Mandatory Access Control (AppArmor) & Automatic Security Patches

- **AppArmor:** Enabled by default in the Debian 13 kernel and verified by `monknuxctl doctor` (`kernel.apparmor`).
- **Automatic Security Updates:** `monknux-firewall` installs `unattended-upgrades` and activates periodic security patching via `/etc/apt/apt.conf.d/99-monknux-auto-upgrades` (deliberately named `99-*` to avoid `dpkg` conffile conflicts with upstream `20auto-upgrades`). When Docker is enabled (`monknux-docker` or `monknuxctl module enable docker`), `/etc/apt/apt.conf.d/99-monknux-docker-auto-upgrades` also enables automatic security updates for `origin=Docker`.
- **Pending Reboot Alerts:** Whenever a kernel or core library update creates `/var/run/reboot-required`, both the dynamic SSH MOTD (`/etc/update-motd.d/10-monknux`) and `monknuxctl doctor` alert the operator.

---

## 5. Container Runtime Hardening

- **Docker Engine (`monknux-docker`):**
  - Repository GPG key fingerprint is pinned and cryptographically verified (`9DC858229FC7DD38854AE2D88D81803C0EBFCD88`) at build time and during `monknuxctl module enable docker`.
  - `/etc/docker/daemon.json` enables `"live-restore": true` (containers keep running during daemon upgrades) and bounded JSON log rotation (`10m` max size, `3` files) to prevent disk exhaustion.
- **Podman (`monknux-podman`):**
  - Daemonless, rootless-ready OCI execution (`uidmap`, `slirp4netns`, `fuse-overlayfs`) with systemd Quadlet support.

---

## 6. Boot, Disk & Supply-Chain Security

- **UEFI Secure Boot & GRUB Upgrades:** All VPS images (`x86_64` and `ARM64`) and installed bare-metal systems include Debian-signed `shim-signed` + `grub-efi-{amd64,arm64}-signed` alongside the GRUB trigger packages (`grub-cloud-amd64`, `grub-efi-amd64`, `grub-pc`, or `grub-efi-arm64`) so `apt upgrade` updates GRUB and `shim` on disk and the EFI System Partition automatically.
- **Full-Disk Encryption (LUKS2 + LVM):** Supported directly in `monknux-install` (both interactive TUI and `install.yaml`), with sensitive passphrases redacted from debug logs and install progress output.
- **Mount-Point Hardening:** Multi-partition and LVM layouts mount `/var` and `/home` with `nodev,nosuid` and `/tmp` with `nodev,nosuid,noexec`.
- **Signed & Verifiable Releases:** Every release ships with `SHA256SUMS` and detached GPG signature `SHA256SUMS.asc` signed by the Monknux OS Release Signing Key (`https://monknux.monkey.eng.br/monknux-release.asc`, fingerprint `670D 26E4 92BD 24E5 24A1 36C9 0D0B BE03 AF19 F5DB`).
- **Safe Configuration Archives:** `monknuxctl config export` creates `0600` archives, and `config restore` validates every tar entry against path traversal, absolute paths, and symlinks inside an isolated `0700` staging directory.
- **Firewall Anti-Lockout Watchdog:** `sudo monknuxctl fw profile <profile> --confirm <5-600>` and `sudo monknuxctl module enable docker|podman --confirm <5-600>` back up `/etc/fwbull/fwbull.toml` (mode `0600`) and spawn a detached `setsid` watchdog immune to SSH `SIGHUP` disconnects; if not confirmed via `[Enter]` or `sudo monknuxctl fw confirm`, the previous ruleset is automatically restored.
- **Pre-Upgrade Btrfs Rollbacks:** On Btrfs installations, `/var/lib/dpkg` stays inside `@` (while `/var/log`, `/var/cache`, and `/var/lib/docker` use separate subvolumes), `/.snapshots` is restricted to mode `0750`, the APT `DPkg::Pre-Invoke` hook creates read-only snapshots before package upgrades, and `monknuxctl snapshot rollback <id>` atomically swaps `@` via `subvolid=5` while preserving the previous root as a `pre-rollback` snapshot — warning and aborting **before** modifying `@` if `/var` or `/boot` is mounted outside `@` (requiring `--force` to override).
- **GitOps Validation & GitHub SSH Key Hygiene:** `monknux-install --validate` enforces strict schema validation (`deny_unknown_fields`) without root privileges; optional `gh:<username>` imports enforce GitHub username syntax, HTTPS TLS 1.2+, and OpenSSH public key allow-listing.

---

## 7. Operator Hardening Checklist

### Admin `sudo` Posture
On bare-metal ISO installs with a user password, `monknux-install` defaults to password-prompted `sudo` (`ALL=(ALL:ALL) ALL`) with an opt-in `user.sudo_nopasswd: true` option; SSH-key-only headless ISO installs and `cloud-init` VPS images grant `NOPASSWD:ALL` for automation convenience. To change this on an existing node, use `visudo`:

```bash
sudo visudo -f /etc/sudoers.d/90-monknux-admin
# Change: admin ALL=(ALL) NOPASSWD:ALL
# To:     admin ALL=(ALL:ALL) ALL
```

### Live ISO Security
The Live installer ISO enables console autologin and sets a temporary Live password (`root:monknux`) that is **never** transferred to the installed target. Boot the installer ISO only on trusted networks or out-of-band BMC/IPMI consoles.

### Continuous Compliance in CI/CD
Gate server provisioning pipelines using strict mode:

```bash
sudo monknuxctl doctor --json --strict
```
