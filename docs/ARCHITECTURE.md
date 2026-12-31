# System & Build Architecture

This document explains how **Monknux OS** is structured, how its Debian packages and Rust binaries fit together, and how multi-architecture (`x86_64` & `ARM64`) VPS images and 100% offline ISOs are constructed.

---

## 1. High-Level Design Principles

1. **Debian 13 Stable (`trixie`) Core + Focused Signed Monknux APT Channel:** All base OS and kernel packages come directly from official Debian APT repositories (`trixie`, `trixie-updates`, `trixie-security` with `main contrib non-free non-free-firmware`) — Monknux never forks or mirrors Debian. Only Monknux-specific packages (`monknux-*`, `monknuxctl`) and `fwbull` are delivered via the dedicated GPG-signed APT channel at [`https://apt.monknux.monkey.eng.br`](APT-REPOSITORY.md).
2. **Modular Debian Packaging:** All Monknux OS customizations live in four clean `.deb` packages (`monknux-base`, `monknux-firewall`, `monknux-docker`, `monknux-podman`) plus `fwbull`. Every config file is tracked in `DEBIAN/conffiles` for clean upgrades.
3. **Static Rust Tooling (`musl`):** Both `monknuxctl` and `monknux-install` (and `fwbull`) are compiled as static `musl` binaries (`x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`), eliminating glibc coupling inside the Live ISO and installed target.
4. **Single Source of Truth for Versioning:** The root [`VERSION`](../VERSION) file is read by `Cargo.toml`, `Makefile`, `build/*.sh`, `packages/*/DEBIAN/control`, `/etc/os-release`, GRUB menus, and release artifact filenames.

---

## 2. Repository Structure

```text
monknux-distro/
├── VERSION                    # Single distro version (e.g. 0.5.0)
├── Makefile                   # Top-level build, lint, SBOM, CVE scan, checksum, and QEMU test targets
├── Cargo.toml                 # Rust workspace (edition 2024, MSRV 1.88)
├── .cargo/config.toml         # Static musl linkers (rust-lld for aarch64)
├── crates/
│   ├── monknux-core/          # Shared library: InstallConfig & BtrfsConfig schema, fwbull TOML renderer,
│   │                          #   gh:<username> SSH resolver, root checks, and offline install engine
│   ├── monknuxctl/            # Server management CLI (/usr/bin/monknuxctl):
│   │                          #   status, doctor, fw (+ --confirm watchdog), snapshot (+ refresh-grub), module, config
│   └── monknux-install/       # Ratatui interactive TUI, rootless --validate, & unattended offline installer
├── packages/
│   ├── monknux-base/          # os-release, sysctl base, journald, ZRAM, MOTD, monknuxctl, pixmap,
│   │                          #   signed APT monknux.sources + keyring, 41_monknux_snapshots GRUB hook,
│   │                          #   APT 80-monknux-btrfs-snapshot hook
│   ├── monknux-firewall/      # fwbull profiles, SSH & sysctl hardening, AppArmor, auto-upgrades
│   ├── monknux-docker/        # Docker daemon.json (live-restore + log rotation) & auto-upgrades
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
│   ├── Dockerfile.builder     # Multi-arch Debian 13 builder image (mmdebstrap + grub + xorriso + qemu-user-static)
│   ├── arch-env.sh            # Shared amd64/arm64 mapping & binfmt_misc setup
│   ├── build-fwbull.sh        # Builds static fwbull .deb for target ARCH (pinned FWBULL_REF)
│   ├── build-debs.sh          # Assembles monknux-*.deb + local APT Packages index
│   ├── build-apt-repo.sh      # Builds GPG-signed Debian APT repository with immutability guard
│   ├── publish-apt-repo.sh    # Atomically syncs signed APT repo to Cloudflare R2
│   ├── build-rootfs.sh        # Bootstraps Debian 13 rootfs via mmdebstrap (+ exports dpkg-*.tsv for SBOM)
│   ├── build-vps.sh           # Packages rootfs into GPT hybrid/UEFI .qcow2 (+ optional .raw.zst)
│   ├── build-iso.sh           # Builds Live SquashFS + offline APT repo + Signed UEFI Secure Boot hybrid ISO
│   ├── generate-sbom.sh       # Generates deterministic SPDX 2.3 & CycloneDX 1.5 SBOMs
│   ├── scan-sbom-cves.sh      # Scans CycloneDX SBOM with Trivy (JSON + SARIF, fails on fixable CRITICAL)
│   └── generate-checksums.sh  # Generates unified out/SHA256SUMS (+ optional GPG .asc)
├── schemas/v1/                # Frozen Draft 2020-12 JSON Schemas for install.yaml & CLI --json outputs
├── tests/
│   ├── run-qemu.sh            # Interactive QEMU/KVM (or TCG) boot helper for x86_64 & ARM64
│   ├── smoke-test.sh          # Automated VPS cloud-init + SSH + Secure Boot + service verification
│   ├── test-iso-offline.sh    # Automated 100% offline (-nic none) ISO E2E installer & Btrfs rollback test
│   ├── test-apt-upgrade.sh    # Automated Debian 13 N-1 → N in-place apt-get upgrade test (Docker)
│   ├── test-qemu-upgrade.sh   # Automated live QEMU apt upgrade E2E verifying fwbull & SSH across reboot
│   ├── test-image-security.sh # Active QEMU penetration & hygiene audit (SSH, fwbull, shadow, SUID, sysctl)
│   ├── test-static-checks.sh  # Host-side lint, packaging, SBOM, schema, site & signed APT E2E checks
│   └── verify-provider.sh     # Standardized cloud/hypervisor verification & 24h soak script
├── site/                      # Zero-dependency static website (monknux.monkey.eng.br, EN/ES/PT/FR)
├── assets/                    # Official icons (256px/1024px) & 1024x768 GRUB boot splash
└── docs/                      # Operator, security, recovery, provider, build & release guides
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
                 └── xorriso -as mkisofs + Debian shim-signed & gcd{x64,aa64}.efi.signed
                     (+ grub-mkimage BIOS El Torito on x86_64)
                     ──▶ out/iso/monknux-os-<VER>-{arch}.iso
        │
        └──▶ [6] Supply-Chain Artifacts (generate-sbom.sh + scan-sbom-cves.sh + generate-checksums.sh)
                 └── out/monknux-os-<VER>-sbom.{spdx,cdx}.json + Trivy SARIF + SHA256SUMS[.asc]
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
