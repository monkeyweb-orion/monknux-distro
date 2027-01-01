<p align="center">
  <img src="assets/monknux-icon-256.png" alt="Monknux OS Icon" width="140" />
</p>

<h1 align="center">Monknux OS (<code>0.5.1</code>)</h1>

<p align="center">
  <a href="https://monknux.monkey.eng.br">Website</a> &bull;
  <a href="docs/README.md">Documentation</a> &bull;
  <a href="https://apt.monknux.monkey.eng.br/index.html">APT Repo</a> &bull;
  <a href="https://github.com/monkeyweb-orion/monknux-distro/releases">Downloads</a> &bull;
  <a href="docs/BUILDING.md">Build Guide</a> &bull;
  <a href="ROADMAP.md">Roadmap</a> &bull;
  <a href="SECURITY.md">Security</a>
</p>

> **Status: Alpha / Public Preview (`0.5.1`)** — Monknux OS is an independent open-source project currently maintained by a single lead maintainer with automated CI/E2E gates. Interfaces, package layouts, and `install.yaml` schemas are converging toward `1.0.0` (with frozen `v1` JSON Schemas in [`schemas/v1/`](schemas/v1/README.md)). Please test in VMs/staging before production use; security reports are triaged within 72 hours (see [SECURITY.md](SECURITY.md)).

**Monknux OS** is a minimalist Linux distribution for **servers and VPS**, built on **Debian 13 Stable (`trixie`, `x86_64` & `aarch64` / ARM64)**, featuring the native Rust firewall **[`fwbull`](https://github.com/monkeyweb-orion/fwbull)** (`nftables` + LFD + `fwbulltop`), full official Debian Stable APT repositories (`main contrib non-free non-free-firmware`), and a custom Subiquity/Debian-style offline installer in Rust (`monknux-install`).

## Key Features

- **Centralized Versioning (`VERSION`):** single version file (`0.5.1`) stamped across `/etc/os-release`, Debian packages (`monknux-*`), `monknuxctl`, `monknux-install`, GRUB, and output images.
- **Official Debian 13 Stable + Signed Monknux APT Repository:** all base OS packages come straight from official Debian 13 (`trixie`, `trixie-updates`, `trixie-security` with `main contrib non-free non-free-firmware`), while `monknux-*` and `fwbull` receive GPG-signed updates via [`https://apt.monknux.monkey.eng.br`](docs/APT-REPOSITORY.md) (`apt upgrade` & `unattended-upgrades`).
- **Pre-built VPS Flavors (`.qcow2`, plus optional `.raw.zst` via `EMIT_RAW_ZST=1`)** for **`x86_64`** (hybrid BIOS + UEFI, `ttyS0`) and **`aarch64` / ARM64** (UEFI + `shim-signed`, `ttyAMA0`), with `cloud-init`, `growpart`, and `qemu-guest-agent`:
  - `monknux-os-0.5.1-vps-base-{x86_64,aarch64}.qcow2` — clean minimal server *(no firewall, SSH hardening, or auto-upgrades — intended for private subnets or custom Packer/Ansible images; use `vps-secure` for internet-facing hosts)*
  - `monknux-os-0.5.1-vps-secure-{x86_64,aarch64}.qcow2` — base + **`fwbull`** (firewall + LFD + portscan + `fwbulltop`) + SSH/sysctl hardening
  - `monknux-os-0.5.1-vps-docker-{x86_64,aarch64}.qcow2` — base + **`fwbull`** (container anti-bypass profile) + official Docker Engine (`download.docker.com`)
  - `monknux-os-0.5.1-vps-podman-{x86_64,aarch64}.qcow2` — base + **`fwbull`** (container profile) + Podman (rootless + Quadlets)
- **100% Offline Installable ISO (`monknux-os-0.5.1-{x86_64,aarch64}.iso`)** (`x86_64` hybrid BIOS + signed UEFI Secure Boot, `aarch64` signed UEFI Secure Boot) with embedded offline APT repository (`fwbull`, Docker Engine, Podman, `lvm2`, `cryptsetup-initramfs`, `mdadm`, cloud kernel) and **`monknux-install`**:
  - **4 Languages (English default):** English (`en_US.UTF-8`), Español (`es_ES.UTF-8`), Português (`pt_BR.UTF-8`), and Français (`fr_FR.UTF-8`)
  - **Locality & APT Mirror:** Country/Region selection with regional timezones and Debian mirrors
  - **Keyboards:** `us`, `us-intl`, `br-abnt2`, `pt`, `es`, `fr`, `de` with live console test box
  - **Debian-Style Disk Configuration:** Entire Disk, **LVM (`monknux-vg`)**, **LUKS2 + LVM**, Server Multi-Partition (`/`, `/var`, `/home`, `/tmp`), **RAID 1 (`mdadm`)**, and **Manual Partition Editor** (add/edit/delete partitions), plus rollback-safe **Btrfs subvolumes (`@`, `@home`, `@var-log`, `@var-cache`, `@var-lib-docker`, `@snapshots` with `compress=zstd:3`, keeping `/var/lib/dpkg` on `@`)** customizable via the TUI (`b` key) or `btrfs:` in `install.yaml`
  - **Unattended & GitOps Mode:** `--config install.yaml`, rootless `--validate <install.yaml> [--json]` for CI/GitOps, optional GitHub SSH key import (`gh:<username>`), kernel cmdline `monknux.config=<path>`, or an attached `MONKNUXCFG` volume containing `install.yaml`
- **Management CLI (`monknuxctl`):**
  - `monknuxctl status [--json]` — system, flavor, firewall, and container runtime overview
  - `sudo monknuxctl doctor [--json] [--strict]` — instant security & health posture audit (`fwbull`, `sshd -T`, `unattended-upgrades`, AppArmor, `sysctl`, `systemd`, disk/swap, and container hardening)
  - `monknuxctl fw status|top|audit|reload|allow-ip|deny-ip|profile|confirm|render` — `fwbull` firewall & profile control with **anti-lockout confirmation timer** (`--confirm 60`)
  - `monknuxctl snapshot list|create|rollback|delete|refresh-grub` — Btrfs root snapshot management paired with an automatic **APT `DPkg::Pre-Invoke` snapshot hook** (`80-monknux-btrfs-snapshot`) and **GRUB recovery snapshot boot entries** (`41_monknux_snapshots`)
  - `monknuxctl harden|backup|tunnel` — run the optional packages `monknux-harden`, `monknux-backup`, and `monknux-tunnel`, if installed
  - `monknuxctl module list|enable` — Docker Engine / Podman module management
  - `sudo monknuxctl config export|restore [--dry-run] [--reload]` — safe `0600` configuration backup & restore archives
- **Smart Dynamic MOTD:** lightweight SSH login banner showing flavor, load, memory, disk usage, `fwbull` state, failed systemd units, and pending reboot alerts.

- **Small Footprint:** the smallest hardware tested is a virtual machine with 512 MB of RAM and an 8 GB disk (use at least 1 GB of RAM for containers).

## Documentation

Full guides for operators, sysadmins, and contributors are available in [docs/README.md](docs/README.md):

| Guide | Description |
|---|---|
| [Installation & Unattended Guide](docs/INSTALLATION.md) | 100% offline ISO walkthrough, disk layouts (LVM, LUKS2, RAID 1), and complete `install.yaml` reference |
| [VPS & Cloud Deployment Guide](docs/VPS-DEPLOYMENT.md) | Proxmox VE, KVM/`virt-install`, QEMU, OpenStack, Hetzner & `cloud-init` (`x86_64` & `ARM64`) |
| [Provider Compatibility Matrix](docs/PROVIDER-COMPATIBILITY.md) | Cloud, hypervisor & bare-metal support matrix + 24h soak verification (`tests/verify-provider.sh`) |
| [Frozen `v1` JSON Schemas](schemas/v1/README.md) | Draft 2020-12 JSON Schemas for `install.yaml` and all CLI `--json` outputs |
| [`monknuxctl` CLI Reference](docs/MONKNUXCTL.md) | Every subcommand (`status`, `doctor`, `fw` + `--confirm`, `snapshot`, `module`, `config`), flags, exit codes, and `fwbull` profiles |
| [Optional Packages](docs/OPTIONAL-PACKAGES.md) | Installing and using `monknux-harden`, `monknux-backup`, and `monknux-file-explorer` |
| [Security & Hardening Architecture](docs/SECURITY-ARCHITECTURE.md) | `fwbull` anti-bypass & egress policy, OpenSSH drop-in precedence, `sysctl`, AppArmor, Secure Boot, and compliance checks |
| [System Recovery & Rollback Guide](docs/RECOVERY.md) | Booting Btrfs snapshots from GRUB, promoting rollbacks, firewall/SSH lockout recovery, and Live ISO Rescue Shell |
| [Signed APT Repository (Cloudflare R2)](docs/APT-REPOSITORY.md) | Client configuration, GPG signing, atomic publishing, and CI automation for `apt.monknux.monkey.eng.br` |
| [System & Build Architecture](docs/ARCHITECTURE.md) | Modular Debian packaging, Rust workspace, multi-arch pipeline, and extension guide |
| [Building & Testing Guide](docs/BUILDING.md) | Automated multi-arch local builds (`x86_64` & `ARM64`), SBOM/CVE scans, and QEMU verification matrix |
| [Release & Publishing Guide](docs/RELEASING.md) | Cutting releases, uploading assets to GitHub Releases (`gh` CLI), SBOM/SLSA attestations, and Cloudflare R2 mirroring |
| [Emergency Release & Incident Runbook](docs/EMERGENCY-RELEASE.md) | Fast-path APT security hotfixes, R2 token rotation, and GPG key revocation/recovery procedures |

## Repository Layout

```text
├── assets/         # Official icons (256px/1024px) and 1024x768 GRUB boot splash
├── build/          # Docker builder + rootfs, .deb, fwbull, VPS qcow2, and ISO build scripts
├── crates/
│   ├── monknux-core/     # Shared config schema, fwbull TOML renderer, and offline install engine
│   ├── monknuxctl/       # Server management CLI
│   └── monknux-install/  # Ratatui interactive TUI & unattended offline installer
├── docs/           # User, operator, security, architecture, build, release, and provider compatibility docs
├── packages/       # Debian package definitions (monknux-base, -firewall, -docker, -podman)
├── profiles/       # mmdebstrap package lists for base, VPS, bare-metal, arch, and optional modules
├── schemas/        # Frozen v1 JSON Schemas for install.yaml and CLI --json outputs
├── site/           # Static website for monknux.monkey.eng.br (EN / ES / PT / FR)
├── tests/          # QEMU/KVM (with TCG fallback) smoke tests and offline ISO E2E tests
├── Makefile        # Unified build, lint, checksum, and test targets
└── VERSION         # Centralized distro version
```

## Host Prerequisites

To build everything from source on Linux (`x86_64` and `arm64`/`aarch64`):

- **Rust `>= 1.88`** (`edition = "2024"`) with static musl targets (`rust-lld` handles `aarch64` linking automatically via `.cargo/config.toml`; `gcc-aarch64-linux-gnu` is needed on `x86_64` hosts to cross-compile `fwbull`'s `ring` crate for ARM64):
  ```bash
  rustup target add x86_64-unknown-linux-musl aarch64-unknown-linux-musl
  sudo apt-get install -y musl-tools gcc-aarch64-linux-gnu dpkg
  ```
- **Docker** (used with `--privileged` for loop-device partitioning and chroot image builds; for cross-building `arm64` on an `x86_64` host, register binfmt once: `docker run --privileged --rm tonistiigi/binfmt --install arm64`)
- **QEMU + OVMF/AAVMF + xorriso** (for local `x86_64` & `arm64` VM testing):
  ```bash
  sudo apt-get install -y qemu-system-x86 qemu-system-arm qemu-utils ovmf qemu-efi-aarch64 xorriso
  ```

## Quick Start: Build Both Architectures (`x86_64` & `ARM64`)

Run the steps in order on a clean clone (see [docs/BUILDING.md](docs/BUILDING.md) for the full multi-arch build, `.raw.zst`, GPG signing, and QEMU test matrix guide):

```bash
# 1. Verify formatting, Clippy, version consistency, and unit tests
make check

# 2. Build the multi-arch Debian 13 (Trixie) Docker builder image
make builder

# 3. Full x86_64 (amd64) build: fwbull + Rust binaries + 4 VPS .qcow2 + Offline ISO
make fwbull rust-bins vps-all iso

# 4. Full ARM64 (aarch64) build: fwbull + Rust binaries + 4 VPS .qcow2 + Offline UEFI ISO
make ARCH=arm64 fwbull rust-bins vps-all iso

# 5. Generate unified out/SHA256SUMS for both architectures
make checksums

# 6. Run automated QEMU smoke & offline ISO tests (x86_64 and ARM64)
make test-vps-base && make test-iso && make test-iso-btrfs
make ARCH=arm64 test-vps-base && make ARCH=arm64 test-iso
```

> **Tip:** To generate a starter unattended installation manifest (supports `password`, `password_hash` via `mkpasswd -m yescrypt`, or `ssh_authorized_keys`), run:
> ```bash
> cargo run -p monknux-install -- --example-config > install.yaml
> ```

## Security Notes

- **SSH Hardening:** `monknux-firewall` enforces key-based SSH (`PasswordAuthentication no`, `PermitRootLogin prohibit-password`). If you install via ISO with a password and no SSH keys (without checking *Disable SSH password authentication*), `monknux-install` writes `/etc/ssh/sshd_config.d/50-monknux-password-auth.conf` so SSH login remains accessible.
- **Admin `sudo`:** On bare-metal ISO installs with a user password, `monknux-install` defaults to password-prompted `sudo` (`ALL=(ALL:ALL) ALL`) with an opt-in `user.sudo_nopasswd: true` flag (or TUI toggle); SSH-key-only headless ISO installs and `cloud-init` VPS images grant `NOPASSWD:ALL` for automation convenience.
- **Live ISO Environment:** The installer Live image enables root autologin on `tty1`/`ttyS0` and sets a temporary Live password (`root:monknux`, never copied to the installed target). Avoid booting the installer ISO on untrusted networks.
- **UEFI Secure Boot & GRUB Upgrades:** Both the **Live installer ISO** (`shim-signed` + `gcd{x64,aa64}.efi.signed` in a hybrid GPT/El Torito ESP) and VPS images / installed bare-metal systems (`shim-signed` + `grub-efi-{amd64,arm64}-signed` alongside GRUB trigger packages `grub-cloud-amd64`, `grub-efi-amd64`, `grub-pc`, or `grub-efi-arm64`) support UEFI Secure Boot natively and update GRUB/`shim` automatically on `apt upgrade`.
- **Zero Telemetry & Privacy:** Monknux OS images, `monknux-install`, `monknuxctl`, and `fwbull` collect **zero telemetry**, phone-home metrics, or machine identifiers. Package updates only contact official Debian mirrors and `apt.monknux.monkey.eng.br` (plus optional `download.docker.com` when Docker is enabled). Website analytics on `monknux.monkey.eng.br` are strictly opt-in (LGPD / GPC compliant).
- **Firewall Outbound Filtering (`fwbull`):** Default `fwbull` profiles block inbound connections except on allowed ports, but do **not** filter outbound traffic (`filter_outbound = false`). See [Built-In Profiles](docs/MONKNUXCTL.md#built-in-profiles) to turn on outbound filtering.
- **Supply-Chain Transparency (SBOM, Trivy & SLSA):** Deterministic SPDX 2.3 and CycloneDX 1.5 SBOMs (`make sbom`), automated Trivy CVE scanning (`make security-scan`, failing on fixable `CRITICAL` CVEs), detached GPG signatures (`SHA256SUMS.asc`), and GitHub SLSA Build Provenance + SPDX SBOM attestations (`gh attestation verify <artifact> --owner monkeyweb-orion`).
- **Frozen `v1` Schemas:** Draft 2020-12 JSON Schemas in [`schemas/v1/`](schemas/v1/README.md) enforce backward-compatible contracts for `install.yaml` and all `monknuxctl` / `monknux-install` `--json` outputs in CI.
- **Vulnerability Disclosure:** See [SECURITY.md](SECURITY.md) (`security@monknux.monkey.eng.br` or GitHub Security Advisories).

## Roadmap, Contributing & License

- Upcoming `v1.0.0` production exit criteria (24-hour cloud soak tests via `tests/verify-provider.sh`, APT `Valid-Until`, offline primary GPG key, and versioned PT-BR docs) are tracked in [ROADMAP.md](ROADMAP.md).
- Contributions are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.
- **License Scope:** Monknux OS original source code, Rust tooling (`monknuxctl`, `monknux-install`, `monknux-core`), build scripts, packaging metadata, documentation, and website are licensed under the [MIT License](LICENSE).
- **Third-Party Software & Images:** Distributed `.iso`, `.qcow2`, and `.raw.zst` images aggregate upstream packages from Debian 13 Stable, `fwbull` (`GPL-3.0-or-later OR MIT`), Docker Engine, and Podman, each remaining under its own license (GPL, LGPL, Apache-2.0, BSD/ISC, etc.; full notices inside images at `/usr/share/doc/*/copyright`). See [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md) for license scope, GPL corresponding source compliance, and third-party notices.
- **Trademarks:** Debian® is a registered trademark of Software in the Public Interest, Inc. Linux® is a registered trademark of Linus Torvalds. Docker® is a registered trademark of Docker, Inc. Monknux OS is an independent project and is not affiliated with or endorsed by these entities.
