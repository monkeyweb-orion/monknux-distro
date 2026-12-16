# Monknux OS Roadmap

This roadmap tracks planned capabilities for upcoming Monknux OS releases. Priorities may adjust based on community feedback and testing.

## `0.1.x` — Alpha / Public Preview *(Released)*
- Debian 13 Stable (`trixie`, **`x86_64` & `aarch64` / ARM64**) base with full official APT repositories
- Native Rust firewall integration (`fwbull` + LFD + `fwbulltop` + container anti-bypass)
- 4 pre-built VPS `.qcow2` flavors (`base`, `secure`, `docker`, `podman`) + optional `.raw.zst` (`EMIT_RAW_ZST=1`) for both `x86_64` (BIOS + UEFI) and `aarch64` (UEFI)
- 100% offline installable ISO (`x86_64` hybrid BIOS + UEFI, `aarch64` UEFI) with Rust TUI & unattended installer (`monknux-install`)
- Debian-signed UEFI Secure Boot (`shim-signed` + `grub-efi-{amd64,arm64}-signed`) on VPS & installed bare-metal systems
- `monknuxctl` management CLI (`status [--json]`, `doctor [--json] [--strict]`, `fw`, `module`, `config export|restore`)
- Dynamic server MOTD and automated `SHA256SUMS` release checksums

## `0.2.0` — Safe Rollbacks & Ergonomics *(Current)*
- **Btrfs Subvolumes & Pre-Upgrade Snapshots:**
  - [x] When Btrfs is selected in `monknux-install`, automatically provision clean subvolumes (`@`, `@home`, `@var`, `@snapshots`) with `compress=zstd:3`, plus full customization via the optional `btrfs:` YAML block or interactive TUI (`b` key: flat Btrfs, compression level, custom subvolumes/mount options).
  - [x] Added lightweight APT `DPkg::Pre-Invoke` snapshot hook (`/etc/apt/apt.conf.d/80-monknux-btrfs-snapshot`) and `monknuxctl snapshot list|create|rollback|delete` helper with atomic top-level subvolume swap so `apt upgrade` can be rolled back safely without immutable-OS complexity.
- **Installer & CLI Ergonomics:**
  - [x] `monknux-install --validate <install.yaml> [--json]` for rootless CI/GitOps schema validation (with `deny_unknown_fields` typo detection).
  - [x] Optional GitHub SSH public key import (`gh:<username>`) when network is available, with safe offline fallback.
  - [x] Firewall anti-lockout confirmation timer (`monknuxctl fw profile <p> --confirm 60` + `monknuxctl fw confirm`) with detached `setsid` watchdog and automatic rollback if unconfirmed.

## `0.3.0`+ — Ecosystem & Enterprise Readiness
- Signed UEFI Secure Boot Live ISO (in addition to installed targets)
- Optional lightweight observability module (`node_exporter` + `fwbull` metrics restricted to private/VPN interfaces)
- Automated GitHub Releases workflow with signed `SHA256SUMS.asc` and SBOM generation
