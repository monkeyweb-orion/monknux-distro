# Security Policy

## Supported Versions & Release Lifecycle

Monknux OS is currently in **Alpha (`0.3.x`)**. Security fixes are applied to the `main` branch, delivered to installed servers via the signed APT repository (`https://apt.monknux.monkey.eng.br`), and published as new immutable release tags (published release artifacts are never overwritten in place).

| Series | Base OS | Status | Active Maintenance | Security / EOL Window |
| ------ | ------- | ------ | ------------------ | --------------------- |
| `1.x` *(planned)* | Debian 13 (`trixie`) | Upcoming Stable | Aligned with Debian 13 Stable (~mid-2028) | Aligned with Debian 13 LTS (~mid-2030) |
| `0.3.x` | Debian 13 (`trixie`) | **Current (Alpha)** | Active | Supported until `0.4.0` / `1.0.0` (in-place APT upgrade) |
| `0.2.x` | Debian 13 (`trixie`) | Maintenance / Migrate | Upgrade via [signed APT repo](docs/APT-REPOSITORY.md) | Security updates via upgrade to `0.3.x` |
| `0.1.x` | Debian 13 (`trixie`) | **EOL** | None | Unsupported |

### Debian 13 (`trixie`) → Debian 14 (`forky`) Transition Policy

- The entire `1.x` line of Monknux OS will track **Debian 13 (`trixie`)** without forced breaking OS upgrades during its lifecycle.
- After Debian 14 (`forky`) releases as Stable and settles, Monknux OS will open a dedicated `forky` suite on `apt.monknux.monkey.eng.br` (for `2.x`) alongside documented, tested in-place upgrade instructions and a Btrfs pre-upgrade snapshot workflow — while continuing `trixie` (`1.x`) security updates through the Debian 13 overlap window.

### Graduation Criteria for `1.0.0` (Production / Stable)

Before removing the `Alpha` label and committing to strict Semantic Versioning (no breaking changes to `install.yaml`, CLI `--json` contracts, or package layouts without a major version bump and deprecation notice):

1. Signed APT update channel (`apt.monknux.monkey.eng.br`) verified with automated in-place `apt upgrade` CI tests (`N-1 → N`).
2. Bootable Btrfs snapshot recovery via GRUB menu + console recovery runbook.
3. Automated supply-chain security gates (`cargo audit`, SBOM generation, and GitHub Artifact Attestations on releases).
4. Signed UEFI Secure Boot Live ISO (in addition to installed systems).
5. Real-world provider compatibility matrix verified on Hetzner, Proxmox VE, KVM/OpenStack, and ARM64 hardware, plus 30–60 days of production dogfooding without P0/P1 regressions.

### Security Advisories & Notifications

Urgent security fixes and advisories are published via **GitHub Security Advisories** and immutable **GitHub Releases**. Operators can subscribe directly via Atom/RSS feeds without creating an account:

- **Security Advisories feed:** `https://github.com/monkeyweb-orion/monknux-distro/security/advisories.atom`
- **Releases feed:** `https://github.com/monkeyweb-orion/monknux-distro/releases.atom`
- **Rust dependency auditing:** `cargo audit` runs automatically in CI on every push, pull request, and weekly schedule against the RustSec Advisory Database.

## Reporting a Vulnerability

Please **do not** open public GitHub issues for security vulnerabilities.

Instead, report vulnerabilities via one of the following private channels:

1. **GitHub Security Advisories** (preferred): use the *"Report a vulnerability"* button under the **Security** tab of `monkeyweb-orion/monknux-distro`.
2. **Email**: send details to `fernando@monkey.eng.br` with `[SECURITY] monknux-distro` in the subject line.

Please include:
- A clear description of the vulnerability and its potential impact.
- Steps to reproduce (flavor/ISO version, storage or firewall configuration, logs).
- Any suggested fix or mitigation, if available.

We aim to acknowledge reports within **72 hours** and coordinate disclosure once a fix is ready. Monknux OS is currently maintained by a single independent lead maintainer supported by automated CI (`cargo audit`, ShellCheck, and in-place APT upgrade tests) and a documented [emergency release runbook](docs/EMERGENCY-RELEASE.md).

## Release Signing Key (GPG)

Monknux OS release checksums (`SHA256SUMS`) are signed with a dedicated Ed25519 GPG key (`SHA256SUMS.asc` attached to signed releases):

- **Public Key URL:** `https://monknux.monkey.eng.br/monknux-release.asc` (also stored in [`site/monknux-release.asc`](site/monknux-release.asc))
- **UID:** `Monknux OS Release Signing Key <security@monknux.monkey.eng.br>`
- **Key Type:** `ed25519` (valid until `2028-12-18`)
- **Fingerprint:** `670D 26E4 92BD 24E5 24A1 36C9 0D0B BE03 AF19 F5DB`

```bash
curl -fsSL https://monknux.monkey.eng.br/monknux-release.asc | gpg --import
gpg --fingerprint 670D26E492BD24E524A136C90D0BBE03AF19F5DB
gpg --verify SHA256SUMS.asc SHA256SUMS
sha256sum -c --ignore-missing SHA256SUMS
```

## Security Model & Default Assumptions

To keep expectations transparent for operators:

- **Firewall (`fwbull`) & `vps-base` Scope:** The `secure`, `docker`, and `podman` flavors (and ISO installs with the firewall module enabled) enforce a default-deny `nftables` policy via [`fwbull`](https://github.com/monkeyweb-orion/fwbull) with LFD, port-scan protection, SSH hardening, and `unattended-upgrades`. The `vps-base` flavor intentionally omits `fwbull`, SSH hardening, and automatic updates for custom Packer/Ansible base images in private networks — **do not expose `vps-base` directly to the public internet**; use `vps-secure` instead. Note that the `containers` profile allowlists the default Docker bridge subnet (`172.17.0.0/16`) for container-to-host networking; bind host-only services to `127.0.0.1` or tighten `allow_ips` in `/etc/fwbull/fwbull.toml` when running untrusted containers.
- **UEFI Secure Boot & GRUB Upgrades:** VPS images and installed bare-metal systems ship Debian-signed `shim-signed` + `grub-efi-{amd64,arm64}-signed` alongside the GRUB trigger packages (`grub-cloud-amd64`, `grub-efi-amd64`, `grub-pc`, or `grub-efi-arm64`) so `apt upgrade` updates GRUB and `shim` on disk and the EFI System Partition automatically. Booting the Live installer ISO (`grub-mkrescue`) currently still requires Secure Boot disabled during installation.
- **SSH Hardening:** `monknux-firewall` ships `/etc/ssh/sshd_config.d/99-monknux-hardening.conf` (`PermitRootLogin prohibit-password`, `PasswordAuthentication no`). When installing from ISO with a password and **no** SSH keys (and without disabling SSH password auth), the installer writes `/etc/ssh/sshd_config.d/50-monknux-password-auth.conf` so you are not locked out.
- **Admin `sudo` Policy:** On bare-metal ISO installs with a user password, `monknux-install` defaults to password-prompted `sudo` (`ALL=(ALL:ALL) ALL`) with an opt-in `user.sudo_nopasswd: true` flag (or TUI toggle); SSH-key-only headless ISO installs and `cloud-init` VPS images grant `NOPASSWD:ALL` so operators without a local password are not locked out of `sudo`.
- **Live ISO Environment:** The offline installer ISO uses root autologin on `tty1`/`ttyS0` and sets the temporary Live environment password to `root:monknux` (not copied to the installed target system). Do not expose the booted installer ISO directly to untrusted networks.
- **Unattended Configs:** Exporting `install.yaml` from the TUI writes with `0600` permissions, as the file may contain user passwords or LUKS2 passphrases. Delete temporary config files after use.
