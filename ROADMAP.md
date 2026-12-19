# Monknux OS Roadmap

This roadmap tracks planned capabilities for upcoming Monknux OS releases. Priorities may adjust based on community feedback and testing.

## `0.1.x` — Alpha / Public Preview *(Released — EOL)*
- Debian 13 Stable (`trixie`, **`x86_64` & `aarch64` / ARM64**) base with official APT repositories
- Native Rust firewall integration (`fwbull` + LFD + `fwbulltop` + container anti-bypass)
- 4 pre-built VPS `.qcow2` flavors (`base`, `secure`, `docker`, `podman`) + optional `.raw.zst` (`EMIT_RAW_ZST=1`) for both `x86_64` (BIOS + UEFI) and `aarch64` (UEFI)
- 100% offline installable ISO (`x86_64` hybrid BIOS + UEFI, `aarch64` UEFI) with Rust TUI & unattended installer (`monknux-install`)
- `monknuxctl` management CLI (`status [--json]`, `doctor [--json] [--strict]`, `fw`, `module`, `config export|restore`)
- Dynamic server MOTD and automated `SHA256SUMS` release checksums

## `0.2.1` — Safe Btrfs Rollbacks, GRUB Upgrades & Hardening *(Current)*
- **Rollback-Safe Btrfs Subvolumes & Checks:**
  - [x] Keep `/var/lib/dpkg` inside `@` (root subvolume) and isolate only high-churn paths (`@home`, `@var-log`, `@var-cache`, `@var-lib-docker`, `@snapshots`) so `monknuxctl snapshot rollback` keeps dpkg package state 100% synchronized with rolled-back binaries.
  - [x] Detect separate `/var` or `/boot` mounts during `monknuxctl snapshot rollback` and emit explicit operator warnings (e.g. LVM/LUKS separate `/boot`).
  - [x] Validate APT hook syntax (`apt-config dump`) in CI and run automated QEMU Btrfs install + APT hook + rollback + reboot E2E tests in CI and pre-release.
- **Bootloader & Security Update Completeness:**
  - [x] Install Debian GRUB trigger packages (`grub-cloud-amd64` on amd64 VPS, `grub-efi-arm64` on arm64, `grub-efi-amd64`/`grub-pc` on amd64 ISO) with debconf preseeding so GRUB and `shim-signed` upgrades update the disk and EFI System Partition automatically.
  - [x] Include official Docker Engine APT origin in `unattended-upgrades` (`99-monknux-docker-auto-upgrades`), and fix `monknuxctl module enable docker|podman` to enable `fwbull` container anti-bypass automatically.
  - [x] Make `sudo_nopasswd` optional (`false` by default) on passworded bare-metal ISO installs, enforce immutable release tags with `--prerelease --latest=false` for Alpha, and add detached GPG signing (`SHA256SUMS.asc`) support in the release workflow.
- **Installer & CLI Ergonomics (from `0.2.0`):**
  - [x] `monknux-install --validate <install.yaml> [--json]` (rootless CI/GitOps schema validation).
  - [x] Optional GitHub SSH key import (`gh:<username>`) with safe offline fallback.
  - [x] Firewall anti-lockout timer (`monknuxctl fw profile <p> --confirm 60` + `monknuxctl fw confirm`).

## `0.3.0` — Signed APT Repository & Package Update Channel *(Next)*
- **Signed APT Repository for Monknux Packages (`monknux-*` & `fwbull`):**
  - Publish a GPG-signed Debian APT repository (`apt.monknux.monkey.eng.br`) so installed servers receive `monknux-base`, `monknux-firewall`, `monknux-docker`, `monknux-podman`, `monknuxctl`, and `fwbull` security & bugfix updates directly via `apt upgrade` and `unattended-upgrades`.
  - Monotonic Debian versioning for `fwbull` packages (`<cargo_ver>+git<YYYYMMDD>.<sha>` / upstream version bumps) so APT upgrades cleanly.

## `0.3.x+` — Ecosystem & Enterprise Readiness
- Signed UEFI Secure Boot Live ISO (in addition to installed targets)
- Optional lightweight observability module (`node_exporter` + `fwbull` metrics restricted to private/VPN interfaces)
- SBOM generation and reproducible-build pinning (`SOURCE_DATE_EPOCH` + `snapshot.debian.org` option)
