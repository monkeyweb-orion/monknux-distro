# Changelog

All notable changes to **Monknux OS** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.1] - 2026-12-12

### Added
- Official Monknux OS visual branding: hexagonal cyber-monkey icon (`assets/monknux-icon*.png`, `LOGO=monknux` in `/etc/os-release`) and `1024×768` GRUB `gfxterm` boot splash (`assets/grub-splash.png`) with serial fallback.
- Debian-signed UEFI Secure Boot support (`shim-signed` + `grub-efi-amd64-signed`) for VPS images and installed bare-metal systems.
- `user.password_hash` (`chpasswd -e`) support in `install.yaml` for password-free GitOps/unattended deployments.
- Automated `SHA256SUMS` generation (`build/generate-checksums.sh`, `make checksums`, and optional GPG signing via `make sign-releases`).
- Friendly root privilege checks (`euid == 0`) in `monknuxctl` and `monknux-install`.
- Expanded offline ISO E2E test modes (`entire-disk`, `server-multi`, `raid1`, `luks-lvm`, `password-hash`, `password-only`) and Ratatui render tests.

### Changed
- Moved `monknuxctl` installation path in `monknux-base` from `/usr/local/bin/monknuxctl` to `/usr/bin/monknuxctl` (Debian Policy §9.1.2).
- `monknux-install` localized titles now dynamically embed `CARGO_PKG_VERSION`.
- Hardened SSH (`PubkeyAuthentication yes`, `PermitEmptyPasswords no`, `LoginGraceTime 30`) and `sysctl` (`tcp_rfc1337`, `unprivileged_bpf_disabled`, `yama.ptrace_scope`, `protected_hardlinks/symlinks`, loose `rp_filter = 2`).
- Enabled periodic automatic security updates via `/etc/apt/apt.conf.d/20auto-upgrades` in `monknux-firewall` and declared `DEBIAN/conffiles` across all `monknux-*` packages.

### Security
- Redacted LUKS2 passphrases and user passwords/hashes from `Debug` output and installer progress logs.
- Fixed OpenSSH drop-in precedence (`50-monknux-password-auth.conf` before `99-monknux-hardening.conf`) for password-only ISO installations.
- Enforced `0600` permissions when saving `install.yaml`.
- Hardened `InstallConfig::validate()` against newline/option injection and path traversal across passwords, mirrors, timezones, mountpoints, VG names, usernames, and DNS entries.
- Added IP/CIDR validation in `monknuxctl fw allow-ip|deny-ip` and Docker GPG fingerprint verification (`9DC858229FC7DD38854AE2D88D81803C0EBFCD88`).

## [0.1.0] - 2026-12-12

### Added
- Initial Alpha release of **Monknux OS** built on **Debian 13 Stable (`trixie`, `x86_64`)**.
- Four pre-built hybrid BIOS + UEFI VPS `.qcow2` flavors (`base`, `secure`, `docker`, `podman`) with `cloud-init`, `growpart`, `qemu-guest-agent`, and serial console support.
- 100% offline installable hybrid BIOS + UEFI ISO (`monknux-os-0.1.0-x86_64.iso`) with embedded offline APT repository.
- Custom Rust TUI & unattended installer (`monknux-install`) with 4 languages (`en_US`, `es_ES`, `pt_BR`, `fr_FR`), locality/timezone/mirror selection, live keyboard testing, and Debian-style storage layouts (Entire Disk, LVM, LUKS2+LVM, Server Multi-Partition, RAID 1, and Manual Partition Editor).
- Management CLI (`monknuxctl`) for system status, `fwbull` firewall profiles/rules, and Docker/Podman module management.
- Native [`fwbull`](https://github.com/monkeyweb-orion/fwbull) firewall integration with `minimal`, `web`, `containers`, and `bastion` production profiles.
- Automated QEMU/KVM (with TCG fallback) BIOS + UEFI smoke tests and 100% offline ISO installation E2E tests.
- GitHub Actions CI pipeline for Rust formatting, Clippy, unit tests, version consistency, and ShellCheck.
