# Monknux OS Documentation

Welcome to the official documentation for **Monknux OS (`0.5.1`)** — a minimalist Debian 13 Stable (`trixie`) server & VPS Linux distribution for **`x86_64`** and **`ARM64` (`aarch64`)**, hardened in Rust.

---

## Operator & User Guides

| Guide | What You Will Find |
|---|---|
| **[Installation & Unattended Guide](INSTALLATION.md)** | Bare-metal / VM installation using the 100% offline ISO, TUI walkthrough, all 6 disk layouts (LVM, LUKS2, RAID 1, Multi-Partition, Manual), customizable Btrfs subvolumes (`btrfs:`), `gh:<username>` SSH import, and rootless `--validate` for `install.yaml`. |
| **[VPS & Cloud Deployment Guide](VPS-DEPLOYMENT.md)** | Flavor comparison (`base`, `secure`, `docker`, `podman`), `cloud-init` templates, and step-by-step deployment for Proxmox VE, KVM/libvirt (`virt-install`), QEMU, OpenStack, and Hetzner (`x86_64` & `ARM64`). |
| **[Provider Compatibility Matrix](PROVIDER-COMPATIBILITY.md)** | Real-world cloud, hypervisor, and bare-metal compatibility matrix (QEMU/KVM, Proxmox, DigitalOcean, Hetzner, OCI, OpenStack, AWS) plus the automated 24h soak verification script (`tests/verify-provider.sh`). |
| **[Frozen `v1` JSON Schemas](../schemas/v1/README.md)** | Frozen Draft 2020-12 schemas and stability guarantees for `install.yaml` and all `monknuxctl` / `monknux-install` `--json` outputs. |
| **[`monknuxctl` CLI Reference](MONKNUXCTL.md)** | Full command reference for `status`, `doctor` (security & health checks, `--json`, `--strict`, exit codes), `fw` (`fwbull` profiles, egress defaults, `--confirm` anti-lockout timer & IP allow/deny), `snapshot` (Btrfs pre-APT rollbacks & GRUB refresh), `module` (Docker/Podman), and `config export/restore`. |
| **[Optional Packages](OPTIONAL-PACKAGES.md)** | Installing, using, and removing `monknux-harden` (security rules), `monknux-backup` (encrypted backups), `monknux-tunnel` (private access with WireGuard), and `monknux-file-explorer`. |
| **[Security & Hardening Architecture](SECURITY-ARCHITECTURE.md)** | Defense-in-depth overview: `fwbull` (`nftables` + LFD + container anti-bypass), OpenSSH drop-in precedence, `sysctl` hardening, AppArmor, `unattended-upgrades`, UEFI Secure Boot, and operator checklist. |
| **[System Recovery & Rollback Guide](RECOVERY.md)** | Booting a known-good Btrfs snapshot directly from GRUB (`Monknux OS Snapshots (Recovery)`), promoting it permanently with `monknuxctl snapshot rollback`, firewall/SSH lockout recovery, and Live ISO Rescue Shell procedures. |

## Developer & Maintainer Guides

| Guide | What You Will Find |
|---|---|
| **[Adding Checks to `monknuxctl doctor`](DOCTOR-CHECKS.md)** | Contract for packages that add their own checks to `monknuxctl doctor`: program location, JSON output, and rules. |
| **[System & Build Architecture](ARCHITECTURE.md)** | Repository layout, Debian packaging (`monknux-*`), static `musl` Rust workspace, multi-arch (`x86_64` + `ARM64`) build pipeline, offline installer internals, and how to extend Monknux OS. |
| **[Building & Testing Guide](BUILDING.md)** | Host prerequisites, `make` build pipeline for both `x86_64` and `ARM64`, optional flags (`EMIT_RAW_ZST`, `GPG_KEY`), and automated QEMU smoke & offline ISO tests. |
| **[Signed APT Repository (Cloudflare R2)](APT-REPOSITORY.md)** | Setup, GPG signing, atomic publishing, and GitHub Actions automation for `apt.monknux.monkey.eng.br` (`amd64` + `arm64`) on Cloudflare R2. |
| **[Release & Publishing Guide](RELEASING.md)** | Pre-release checklist, tagging, uploading multi-arch ISOs & VPS images to GitHub Releases (`gh` CLI & Web UI), optional Cloudflare R2 mirroring, and GitHub Pages deployment. |
| **[Emergency Release & Incident Runbook](EMERGENCY-RELEASE.md)** | Step-by-step continuity guide for urgent APT hotfixes, R2 token rotation, and GPG key revocation/recovery. |

## Project Governance

- **[README](../README.md)** — Project overview & quick start
- **[ROADMAP](../ROADMAP.md)** — `v0.4.0` (signed Live ISO, GRUB recovery, SBOM & frozen schemas), `v0.4.1` & `v0.4.2` (firewall safety fixes), `v0.4.3` (VM networking fixes), `v0.5.0` & `v0.5.1` (optional packages) & `v1.0.0` production criteria
- **[CHANGELOG](../CHANGELOG.md)** — Release history
- **[SECURITY](../SECURITY.md)** — Vulnerability reporting & supported versions
- **[CONTRIBUTING](../CONTRIBUTING.md)** — How to contribute & PR checklist
- **[LICENSE](../LICENSE)** — MIT License (Monknux OS source code, tooling, and scripts)
- **[THIRD-PARTY-LICENSES](../THIRD-PARTY-LICENSES.md)** — License scope, third-party package notices, GPL source compliance, and trademark disclaimers
