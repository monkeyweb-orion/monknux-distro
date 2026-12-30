# Security & Hardening Architecture

Monknux OS applies a **defense-in-depth** server security baseline out of the box on all hardened flavors (`vps-secure`, `vps-docker`, `vps-podman`, and ISO installs with `monknux-firewall` enabled). Every control listed below is continuously verifiable with `sudo monknuxctl doctor`.

> Found a vulnerability? Follow the responsible disclosure process in [SECURITY.md](../SECURITY.md) (`security@monknux.monkey.eng.br` or GitHub Security Advisories).

---

## 1. Host Firewall & Intrusion Prevention (`fwbull`)

Monknux OS replaces legacy `iptables` / `ufw` / `fail2ban` stacks with **[`fwbull`](https://github.com/monkeyweb-orion/fwbull)**, a single native Rust daemon managing **`nftables`** (`table inet fwbull`) and real-time intrusion prevention:

- **Default-Deny Inbound Policy:** Only explicitly configured TCP/UDP ports are accepted (port `22/tcp` by default in `minimal` and `bastion`; `22, 80, 443` in `web` and `containers`, plus `443/udp` in `web`).
- **Outbound (Egress) Traffic Is Not Filtered by Default:** All built-in profiles ship with `filter_outbound = false`, so the host can connect out on any port. Setting it to `true` limits outbound connections to `tcp_out = [22, 53, 80, 443]` and `udp_out = [53, 67, 123]` (SSH, DNS, HTTP/HTTPS, DHCP unicast renewal, NTP). See [Built-In Profiles](MONKNUXCTL.md#built-in-profiles) for the steps.
- **Integrated Login Failure Daemon (LFD):** Watches `systemd-journald` units (`ssh`, `sshd`, `dropbear`, and `nginx` in `web`) and automatically bans brute-force sources (temporary ban escalating to permanent block after repeated offenses).
- **Portscan Detection:** Automatically bans hosts probing multiple closed ports within a 60-second window.
- **SYN Flood & SSH Port Flood Protection:** Enabled automatically in the `bastion` profile (`100/s` SYN rate limit, `10` SSH hits per `60s`).
- **Container Anti-Bypass (`filter_forward`):** Standard Docker `iptables` NAT rules can expose `-p 8080:8080` directly to the internet even when a host firewall denies `8080`. With `containers` enabled (`vps-docker`, `vps-podman`, or `monknuxctl fw profile containers`), `fwbull` enforces forward-chain filtering so container ports respect host firewall rules. Note that the `containers` profile allowlists Docker's default bridge subnet (`172.17.0.0/16`) for container-to-host networking; bind host-only services to `127.0.0.1` or tighten `allow_ips` in `/etc/fwbull/fwbull.toml` when running untrusted containers.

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
| `net.ipv4.conf.{all,default,*}.send_redirects` | `0` | Do not send ICMP redirects on any interface |
| `net.ipv4.conf.all.accept_source_route` | `0` | Reject IPv4 source-routed packets |
| `net.ipv6.conf.all.accept_source_route` | `0` | Reject IPv6 source-routed packets |
| `kernel.kptr_restrict` | `1` | Hide kernel pointer addresses from unprivileged users |
| `kernel.dmesg_restrict` | `1` | Restrict `dmesg` kernel log reads to `CAP_SYSLOG` |
| `kernel.unprivileged_bpf_disabled` | `1` | Prevent unprivileged eBPF exploitation |
| `kernel.yama.ptrace_scope` | `1` | Restrict `ptrace` to direct parent processes |
| `fs.protected_hardlinks` | `1` | Prevent hardlink TOCTOU attacks |
| `fs.protected_symlinks` | `1` | Prevent symlink attacks in world-writable sticky dirs (`/tmp`) |

Base server tuning (`/etc/sysctl.d/99-monknux-base.conf`, included in `monknux-base`) also configures `vm.swappiness = 10`, `fs.inotify.max_user_watches = 524288`, `fs.inotify.max_user_instances = 1024`, `net.core.somaxconn = 4096`, and `net.core.default_qdisc = fq`.

---

## 4. Mandatory Access Control (AppArmor) & Automatic Security Patches

- **AppArmor:** Enabled by default in the Debian 13 kernel and verified by `monknuxctl doctor` (`kernel.apparmor`).
- **Automatic Security Updates:** `monknux-firewall` installs `unattended-upgrades` and activates periodic security patching via `/etc/apt/apt.conf.d/99-monknux-auto-upgrades` (deliberately named `99-*` to avoid `dpkg` conffile conflicts with upstream `20auto-upgrades`), covering both Debian security updates and `"origin=Monknux,codename=${distro_codename}"` from [`apt.monknux.monkey.eng.br`](APT-REPOSITORY.md). When Docker is enabled (`monknux-docker` or `monknuxctl module enable docker`), `/etc/apt/apt.conf.d/99-monknux-docker-auto-upgrades` also enables automatic security updates for `origin=Docker`.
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

- **UEFI Secure Boot & GRUB Upgrades:** Both the **Live installer ISO** (Debian-signed `shim-signed` + `gcd{x64,aa64}.efi.signed` in a hybrid GPT/El Torito ESP) and all VPS images / installed bare-metal systems (`shim-signed` + `grub-efi-{amd64,arm64}-signed` alongside GRUB trigger packages `grub-cloud-amd64`, `grub-efi-amd64`, `grub-pc`, or `grub-efi-arm64`) boot natively under UEFI Secure Boot and keep GRUB + `shim` updated automatically on `apt upgrade`.
- **Full-Disk Encryption (LUKS2 + LVM):** Supported directly in `monknux-install` (both interactive TUI and `install.yaml`), with sensitive passphrases redacted from debug logs and install progress output.
- **Mount-Point Hardening:** Multi-partition and LVM layouts mount `/var` and `/home` with `nodev,nosuid` and `/tmp` with `nodev,nosuid,noexec`.
- **Signed Releases, SBOMs & SLSA Attestations:** Every release ships with `SHA256SUMS`, detached GPG signature `SHA256SUMS.asc` (fingerprint `670D 26E4 92BD 24E5 24A1 36C9 0D0B BE03 AF19 F5DB`), deterministic **SPDX 2.3** (`*-sbom.spdx.json`) and **CycloneDX 1.5** (`*-sbom.cdx.json`) SBOMs, and GitHub **SLSA Build Provenance** + **SPDX SBOM** attestations verifiable via `gh attestation verify <artifact> --owner monkeyweb-orion`.
- **Safe Configuration Archives:** `monknuxctl config export` creates `0600` archives, and `config restore` validates every tar entry against path traversal, absolute paths, and symlinks inside an isolated `0700` staging directory.
- **Firewall Anti-Lockout Watchdog:** `sudo monknuxctl fw profile <profile> --confirm <5-600>` and `sudo monknuxctl module enable docker|podman --confirm <5-600>` back up `/etc/fwbull/fwbull.toml` (mode `0600`) and spawn a detached `setsid` watchdog immune to SSH `SIGHUP` disconnects; if not confirmed via `[Enter]` or `sudo monknuxctl fw confirm`, the previous ruleset is automatically restored. If the server reboots first, `monknux-fw-rollback.service` restores it before `fwbull` starts.
- **Inbound Filtering From Boot:** `monknux-fw-early.service` loads the inbound and forward rules from the `fwbull` configuration before any network interface is configured, and they stay until `fwbull` loads its own. Outbound filtering, when enabled, starts with `fwbull`. See [Firewall Rules During Boot](MONKNUXCTL.md#firewall-rules-during-boot).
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

### Continuous Compliance & Automated Image Security Suite
Every release and QEMU E2E run executes a multi-layer image security suite:

- **Active QEMU Penetration & Hygiene Audit (`make test-image-security` → `tests/test-image-security.sh`):** Boots `vps-secure` under UEFI Secure Boot and verifies external password-SSH rejection (user + `root`), active external `fwbull` blocking against a live TCP listener on closed port `18888`, zero empty/unlocked `/etc/shadow` passwords, strict non-loopback listening port allowlist (`:22` & `:68`), zero world-writable system files, minimal SUID binary allowlist, all 14 live `sysctl` controls, AppArmor enforcement, and `monknuxctl doctor --json` (`summary.fail == 0`).
- **Zero Telemetry & Network Transparency:** Monknux OS images, `monknux-install`, `monknuxctl`, and `fwbull` emit **zero telemetry**, analytics, or phone-home requests. The only outbound endpoints contacted by default are official Debian APT mirrors and `https://apt.monknux.monkey.eng.br` (plus `https://download.docker.com` if Docker is enabled, or `https://github.com/<user>.keys` only when `gh:<username>` is explicitly requested during installation).
- **SBOM CVE Vulnerability Scanning (`make security-scan` → `build/scan-sbom-cves.sh`):** Scans the CycloneDX 1.5 SBOM (all Debian 13 image packages + Rust Cargo crates) with **Trivy** (`trivy sbom`), reporting `HIGH,CRITICAL` severities (`REPORT_SEVERITY=HIGH,CRITICAL`) in JSON and SARIF formats (uploaded to GitHub Code Scanning) and failing the pipeline on **fixable `CRITICAL` CVEs** (`FAIL_SEVERITY=CRITICAL`, `IGNORE_UNFIXED=1` by default).
- **On-Host Strict Audit:** Gate server provisioning pipelines using strict mode:

```bash
sudo monknuxctl doctor --json --strict
```
