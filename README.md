# Monknux OS (`0.1.0`)

**Monknux OS** is a minimalist Linux distribution for **servers and VPS**, built on **Debian 13 Stable (`trixie`, `x86_64`)**, featuring the native Rust firewall **[`fwbull`](https://github.com/monkeyweb-orion/fwbull)** (`nftables` + LFD + `fwbulltop`), full official Debian Stable APT repositories (`main contrib non-free non-free-firmware`), and a custom Subiquity/Debian-style offline installer in Rust (`monknux-install`).

## Key Features

- **Centralized Versioning (`VERSION`):** single version file (`0.1.0`) stamped across `/etc/os-release`, Debian packages (`monknux-*`), `monknuxctl`, `monknux-install`, GRUB, and output images.
- **Official Debian 13 Stable Repositories Enabled:** users can install any Debian package via `apt` (`trixie`, `trixie-updates`, `trixie-security` with `main contrib non-free non-free-firmware`) without needing a private online mirror.
- **Pre-built VPS Flavors (`.qcow2`)** with hybrid **BIOS + UEFI**, serial console (`ttyS0`), `cloud-init`, `growpart`, and `qemu-guest-agent`:
  - `monknux-os-0.1.0-vps-base-x86_64.qcow2` — clean minimal server
  - `monknux-os-0.1.0-vps-secure-x86_64.qcow2` — base + **`fwbull`** (firewall + LFD + portscan + `fwbulltop`) + SSH/sysctl hardening
  - `monknux-os-0.1.0-vps-docker-x86_64.qcow2` — base + **`fwbull`** (container anti-bypass profile) + official Docker Engine (`download.docker.com`)
  - `monknux-os-0.1.0-vps-podman-x86_64.qcow2` — base + **`fwbull`** (container profile) + Podman (rootless + Quadlets)
- **100% Offline Installable ISO (`monknux-os-0.1.0-x86_64.iso`)** hybrid BIOS + UEFI with embedded offline APT repository (`fwbull`, Docker Engine, Podman, `lvm2`, `cryptsetup-initramfs`, `mdadm`, cloud kernel) and **`monknux-install`**:
  - **4 Languages (English default):** English (`en_US.UTF-8`), Español (`es_ES.UTF-8`), Português (`pt_BR.UTF-8`), and Français (`fr_FR.UTF-8`)
  - **Locality & APT Mirror:** Country/Region selection with regional timezones and Debian mirrors
  - **Keyboards:** `us`, `us-intl`, `br-abnt2`, `pt`, `es`, `fr`, `de` with live console test box
  - **Debian-Style Disk Configuration:** Entire Disk, **LVM (`monknux-vg`)**, **LUKS2 + LVM**, Server Multi-Partition (`/`, `/var`, `/home`, `/tmp`), **RAID 1 (`mdadm`)**, and **Manual Partition Editor** (add/edit/delete partitions)
  - **Unattended Mode:** `--config install.yaml` or `MONKNUXCFG` volume label
- **Management CLI (`monknuxctl`):** `monknuxctl status`, `monknuxctl fw status|top|audit|reload|allow-ip|deny-ip|profile`, `monknuxctl module list|enable`.

## Build & Test Commands

```bash
make builder      # Build Debian 13 (Trixie) builder Docker image
make fwbull       # Compile static fwbull binaries & build .cache/debs/fwbull.deb
make rust-bins    # Compile static musl binaries (monknuxctl, monknux-install)
make vps-all      # Build all 4 versioned VPS flavors
make iso          # Build 100% offline Monknux OS 0.1.0 ISO
make test-iso     # Run 100% offline ISO install + UEFI reboot test in QEMU
```
