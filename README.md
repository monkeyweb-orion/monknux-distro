<p align="center">
  <img src="assets/monknux-icon-256.png" alt="Monknux OS Icon" width="140" />
</p>

<h1 align="center">Monknux OS (<code>0.1.1</code>)</h1>

> **Status: Alpha / Public Preview (`0.1.1`)** — Monknux OS is under active development. Interfaces, package layouts, and `install.yaml` schemas may evolve before `1.0.0`. Please test in VMs/staging before production use.

**Monknux OS** is a minimalist Linux distribution for **servers and VPS**, built on **Debian 13 Stable (`trixie`, `x86_64`)**, featuring the native Rust firewall **[`fwbull`](https://github.com/monkeyweb-orion/fwbull)** (`nftables` + LFD + `fwbulltop`), full official Debian Stable APT repositories (`main contrib non-free non-free-firmware`), and a custom Subiquity/Debian-style offline installer in Rust (`monknux-install`).

## Key Features

- **Centralized Versioning (`VERSION`):** single version file (`0.1.1`) stamped across `/etc/os-release`, Debian packages (`monknux-*`), `monknuxctl`, `monknux-install`, GRUB, and output images.
- **Official Debian 13 Stable Repositories Enabled:** install any Debian package via `apt` (`trixie`, `trixie-updates`, `trixie-security` with `main contrib non-free non-free-firmware`) with no private online mirror required.
- **Pre-built VPS Flavors (`.qcow2`)** with hybrid **BIOS + UEFI**, serial console (`ttyS0`), `cloud-init`, `growpart`, and `qemu-guest-agent`:
  - `monknux-os-0.1.1-vps-base-x86_64.qcow2` — clean minimal server
  - `monknux-os-0.1.1-vps-secure-x86_64.qcow2` — base + **`fwbull`** (firewall + LFD + portscan + `fwbulltop`) + SSH/sysctl hardening
  - `monknux-os-0.1.1-vps-docker-x86_64.qcow2` — base + **`fwbull`** (container anti-bypass profile) + official Docker Engine (`download.docker.com`)
  - `monknux-os-0.1.1-vps-podman-x86_64.qcow2` — base + **`fwbull`** (container profile) + Podman (rootless + Quadlets)
- **100% Offline Installable ISO (`monknux-os-0.1.1-x86_64.iso`)** hybrid BIOS + UEFI with embedded offline APT repository (`fwbull`, Docker Engine, Podman, `lvm2`, `cryptsetup-initramfs`, `mdadm`, cloud kernel) and **`monknux-install`**:
  - **4 Languages (English default):** English (`en_US.UTF-8`), Español (`es_ES.UTF-8`), Português (`pt_BR.UTF-8`), and Français (`fr_FR.UTF-8`)
  - **Locality & APT Mirror:** Country/Region selection with regional timezones and Debian mirrors
  - **Keyboards:** `us`, `us-intl`, `br-abnt2`, `pt`, `es`, `fr`, `de` with live console test box
  - **Debian-Style Disk Configuration:** Entire Disk, **LVM (`monknux-vg`)**, **LUKS2 + LVM**, Server Multi-Partition (`/`, `/var`, `/home`, `/tmp`), **RAID 1 (`mdadm`)**, and **Manual Partition Editor** (add/edit/delete partitions)
  - **Unattended Mode:** `--config install.yaml`, kernel cmdline `monknux.config=<path>`, or an attached `MONKNUXCFG` volume containing `install.yaml`
- **Management CLI (`monknuxctl`):** `monknuxctl status`, `monknuxctl fw status|top|audit|reload|allow-ip|deny-ip|profile|render`, `monknuxctl module list|enable`.

## Repository Layout

```text
├── build/          # Docker builder + rootfs, .deb, fwbull, VPS qcow2, and ISO build scripts
├── crates/
│   ├── monknux-core/     # Shared config schema, fwbull TOML renderer, and offline install engine
│   ├── monknuxctl/       # Server management CLI
│   └── monknux-install/  # Ratatui interactive TUI & unattended offline installer
├── packages/       # Debian package definitions (monknux-base, -firewall, -docker, -podman)
├── profiles/       # mmdebstrap package lists for base, VPS, bare-metal, and optional modules
├── tests/          # QEMU/KVM (with TCG fallback) smoke tests and offline ISO E2E tests
├── Makefile        # Unified build, lint, and test targets
└── VERSION         # Centralized distro version
```

## Host Prerequisites

To build everything from source on Linux (`x86_64`):

- **Rust `>= 1.88`** (`edition = "2024"`) with the musl target and linker:
  ```bash
  rustup target add x86_64-unknown-linux-musl
  sudo apt-get install -y musl-tools dpkg
  ```
- **Docker** (used with `--privileged` for loop-device partitioning and chroot image builds)
- **QEMU + OVMF + xorriso** (for local VM testing):
  ```bash
  sudo apt-get install -y qemu-system-x86 qemu-utils ovmf xorriso
  ```

## Quick Start: Build & Test

Run the steps in order on a clean clone:

```bash
# 1. Verify code formatting, lints, and unit tests
make check

# 2. Build the Debian 13 (Trixie) Docker builder image
make builder

# 3. Clone (pinned commit) and compile static fwbull binaries into .cache/debs/fwbull.deb
make fwbull

# 4. Compile static musl binaries (monknuxctl, monknux-install)
make rust-bins

# 5. Build Monknux OS .deb packages
make debs

# 6. Build VPS images (all 4 flavors, or a single flavor such as `make vps-base`)
make vps-all

# 7. Build the 100% offline installable ISO & generate SHA256SUMS
make iso
make checksums

# 8. Run automated QEMU BIOS + UEFI smoke test & offline ISO install test
make test-vps-base
make test-iso
```

> **Tip:** To generate a starter unattended installation manifest (supports `password`, `password_hash` via `mkpasswd -m yescrypt`, or `ssh_authorized_keys`), run:
> ```bash
> cargo run -p monknux-install -- --example-config > install.yaml
> ```

## Security Notes

- **SSH Hardening:** `monknux-firewall` enforces key-based SSH (`PasswordAuthentication no`, `PermitRootLogin prohibit-password`). If you install via ISO with a password and no SSH keys (without checking *Disable SSH password authentication*), `monknux-install` writes `/etc/ssh/sshd_config.d/50-monknux-password-auth.conf` so SSH login remains accessible.
- **Admin `sudo`:** Initial admin users created by `cloud-init` or `monknux-install` receive `NOPASSWD:ALL` in `/etc/sudoers.d/`. Review and restrict this if your environment requires password-prompted `sudo`.
- **Live ISO Environment:** The installer Live image enables root autologin on `tty1`/`ttyS0` and sets a temporary Live password (`root:monknux`, never copied to the installed target). Avoid booting the installer ISO on untrusted networks.
- **UEFI Secure Boot:** VPS images and installed bare-metal systems include Debian-signed `shim-signed` + `grub-efi-amd64-signed` for UEFI Secure Boot support. Booting the Live installer ISO (`grub-mkrescue`) currently still requires Secure Boot disabled during installation.
- **Vulnerability Disclosure:** See [SECURITY.md](SECURITY.md).

## Contributing & License

- Contributions are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.
- Licensed under the [MIT License](LICENSE).
