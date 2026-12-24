# System & Build Architecture

This document explains how **Monknux OS** is structured, how its Debian packages and Rust binaries fit together, and how multi-architecture (`x86_64` & `ARM64`) VPS images and 100% offline ISOs are constructed.

---

## 1. High-Level Design Principles

1. **Debian 13 Stable (`trixie`) Core, Zero Forked Mirrors:** Installed systems point directly to official Debian APT repositories (`trixie`, `trixie-updates`, `trixie-security` with `main contrib non-free non-free-firmware`). Users never depend on a custom online mirror for daily `apt upgrade`.
2. **Modular Debian Packaging:** All Monknux OS customizations live in four clean `.deb` packages (`monknux-base`, `monknux-firewall`, `monknux-docker`, `monknux-podman`) plus `fwbull`. Every config file is tracked in `DEBIAN/conffiles` for clean upgrades.
3. **Static Rust Tooling (`musl`):** Both `monknuxctl` and `monknux-install` (and `fwbull`) are compiled as static `musl` binaries (`x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`), eliminating glibc coupling inside the Live ISO and installed target.
4. **Single Source of Truth for Versioning:** The root [`VERSION`](../VERSION) file is read by `Cargo.toml`, `Makefile`, `build/*.sh`, `packages/*/DEBIAN/control`, `/etc/os-release`, GRUB menus, and release artifact filenames.

---

## 2. Repository Structure

```text
monknux-distro/
├── VERSION                    # Single distro version (e.g. 0.3.0)
├── Makefile                   # Top-level build, lint, checksum, and QEMU test targets
├── Cargo.toml                 # Rust workspace (edition 2024, MSRV 1.88)
├── .cargo/config.toml         # Static musl linkers (rust-lld for aarch64)
├── crates/
│   ├── monknux-core/          # Shared library: InstallConfig & BtrfsConfig schema, fwbull TOML renderer,
│   │                          #   gh:<username> SSH resolver, root checks, and offline install engine
│   ├── monknuxctl/            # Server management CLI (/usr/bin/monknuxctl):
│   │                          #   status, doctor, fw (+ --confirm watchdog), snapshot, module, config
│   └── monknux-install/       # Ratatui interactive TUI, rootless --validate, & unattended offline installer
├── packages/
│   ├── monknux-base/          # os-release, sysctl base, journald, ZRAM, MOTD, monknuxctl, pixmap,
│   │                          #   APT 80-monknux-btrfs-snapshot hook
│   ├── monknux-firewall/      # fwbull profiles, SSH & sysctl hardening, AppArmor, auto-upgrades
│   ├── monknux-docker/        # Docker daemon.json (live-restore + log rotation) & postinst
│   └── monknux-podman/        # Podman defaults & container profile integration
├── profiles/
│   ├── base.packages          # Common minimal Debian 13 package list
│   ├── vps.packages           # cloud-init, growpart, qemu-guest-agent
│   ├── baremetal.packages     # Hardware firmware, lvm2, cryptsetup, mdadm
│   ├── arch/                  # Per-arch kernels & UEFI Secure Boot bootloaders
│   │   ├── amd64-vps.packages
│   │   ├── amd64-baremetal.packages
│   │   ├── arm64-vps.packages
│   │   └── arm64-baremetal.packages
│   └── modules/               # Optional feature package sets (firewall, docker, podman)
├── build/
│   ├── Dockerfile.builder     # Multi-arch Debian 13 builder image (mmdebstrap + grub + qemu-user-static)
│   ├── arch-env.sh            # Shared amd64/arm64 mapping & binfmt_misc setup
│   ├── build-fwbull.sh        # Builds static fwbull .deb for target ARCH
│   ├── build-debs.sh          # Assembles monknux-*.deb + local APT Packages index
│   ├── build-rootfs.sh        # Bootstraps Debian 13 rootfs via mmdebstrap
│   ├── build-vps.sh           # Packages rootfs into GPT hybrid/UEFI .qcow2 (+ optional .raw.zst)
│   ├── build-iso.sh           # Builds Live SquashFS + embedded offline APT repo + GRUB ISO
│   └── generate-checksums.sh  # Generates unified out/SHA256SUMS (+ optional GPG .asc)
├── tests/
│   ├── run-qemu.sh            # Interactive QEMU/KVM (or TCG) boot helper for x86_64 & ARM64
│   ├── smoke-test.sh          # Automated VPS cloud-init + SSH + service verification
│   └── test-iso-offline.sh    # Automated 100% offline (-nic none) ISO E2E installer test
├── site/                      # Zero-dependency static website (monknux.monkey.eng.br, EN/ES/PT/FR)
├── assets/                    # Official icons (256px/1024px) & 1024x768 GRUB boot splash
└── docs/                      # Project documentation
```

---

## 3. Build Pipeline Overview

```text
  VERSION + crates/ + fwbull
        │
        ├──▶ [1] Rust Cross-Compile (musl static)
        │        ├── monknuxctl + monknux-install  ──▶ out/bin/{amd64,arm64}/
        │        └── fwbull.deb                    ──▶ .cache/debs/{amd64,arm64}/
        │
        ├──▶ [2] Debian Packaging (build-debs.sh)
        │        └── monknux-{base,firewall,docker,podman}.deb + Packages index
        │
        ├──▶ [3] Rootfs Bootstrap (mmdebstrap inside monknux-builder:trixie)
        │        └── Debian 13 trixie + profiles/*.packages + local monknux-*.deb
        │
        ├──▶ [4] VPS Image Assembly (build-vps.sh)
        │        └── GPT disk + EFI (shim-signed) [+ BIOS boot on x86_64]
        │            ──▶ out/vps/monknux-os-<VER>-vps-{base,secure,docker,podman}-{arch}.qcow2
        │
        └──▶ [5] 100% Offline ISO Assembly (build-iso.sh)
                 ├── Live SquashFS (monknux-install + GRUB splash + offline tools)
                 ├── Embedded offline APT pool (fwbull, Docker, Podman, LVM, LUKS2, RAID 1, kernels)
                 └── grub-mkrescue (x86_64 BIOS+UEFI / aarch64 UEFI)
                     ──▶ out/iso/monknux-os-<VER>-{arch}.iso
```

---

## 4. Multi-Architecture Support (`x86_64` & `ARM64`)

A single `x86_64` Linux host can build both architectures without needing separate ARM64 hardware:

- **Shared Architecture Resolver (`build/arch-env.sh`):** Normalizes `ARCH=amd64|x86_64` and `ARCH=arm64|aarch64` into consistent Debian arch (`amd64`/`arm64`), artifact arch (`x86_64`/`aarch64`), Rust musl target, kernel package names, and console device (`ttyS0` vs `ttyAMA0`).
- **Rust Cross-Compilation:** `.cargo/config.toml` configures `rust-lld` as the linker for `aarch64-unknown-linux-musl`. `build/build-fwbull.sh` uses `aarch64-linux-gnu-gcc` with `-U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=0 -fno-stack-protector` to cross-compile `ring` and `libmimalloc-sys` cleanly against musl.
- **Debian Multi-Arch Builder (`build/Dockerfile.builder`):** Enables `dpkg --add-architecture arm64`, extracts `/usr/lib/grub/arm64-efi` from `grub-efi-arm64-bin:arm64` alongside `grub-efi-amd64-bin` and `grub-pc-bin`, and bundles `qemu-user-static` + `arch-test` so `mmdebstrap` can bootstrap ARM64 chroots via `binfmt_misc`.

---

## 5. Offline Installer Engine (`monknux-core`)

`crates/monknux-core/src/install_engine.rs` implements the entire bare-metal installation pipeline shared by both the interactive TUI and unattended YAML mode:

1. Validates `InstallConfig` (block device paths, mountpoints, Btrfs subvolume/compression config, CIDR/IPs, timezone, LVM VG names, LUKS passphrase, and SSH/password credentials — also runnable rootless via `monknux-install --validate`).
2. Partitions target disk(s) with GPT (`sgdisk`), creating BIOS boot (on `x86_64`), EFI System Partition, optional `/boot`, and root/LVM/LUKS2/RAID 1 layers. When `/` uses Btrfs, provisions configured subvolumes (default `@`, `@home`, `@var-log`, `@var-cache`, `@var-lib-docker`, `@snapshots` with `compress=zstd:3`, keeping `/var/lib/dpkg` on `@`) on `subvolid=5` and mounts them in depth order.
3. Unpacks the base system from the Live ISO SquashFS (100% offline — zero network calls unless optional `gh:<username>` SSH keys are configured and reachable).
4. Installs selected optional packages (`fwbull`, `monknux-firewall`, Docker Engine, Podman, `lvm2`, `cryptsetup-initramfs`, `mdadm`, cloud kernel) from the ISO's embedded offline APT repository (with `MONKNUX_SKIP_SNAPSHOT=1`).
5. Generates `/etc/fstab`, `/etc/crypttab`, `/etc/mdadm/mdadm.conf`, `systemd-networkd` config, locale/keymap, user + SSH keys/drop-ins, `fwbull.toml`, and official Debian 13 `deb822` APT sources.
6. Rebuilds initramfs and installs GRUB (with `shim-signed` for UEFI Secure Boot and GRUB graphical splash).

---

## 6. Extending Monknux OS

- **Adding a package to an existing flavor:** Edit the appropriate file under `profiles/` (`base.packages`, `vps.packages`, `baremetal.packages`, or `profiles/arch/*.packages`).
- **Adding a new configuration file to `monknux-base` or `monknux-firewall`:** Place it under `packages/<pkg>/etc/...` and register its absolute path in `packages/<pkg>/DEBIAN/conffiles` so `dpkg` preserves user edits on upgrades.
- **Adding a new `monknuxctl doctor` check:** Add a check function in `crates/monknuxctl/src/doctor.rs` with a deterministic `<category>.<name>` ID and unit tests, then verify with `make check`.
- **Running CI locally:** Run `make check` before opening any pull request — it validates `rustfmt`, `clippy --all-targets -- -D warnings`, `VERSION` ↔ `Cargo.toml` sync, and all Rust unit tests.
