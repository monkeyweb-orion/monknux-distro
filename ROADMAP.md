# Monknux OS Roadmap

This roadmap tracks planned capabilities for upcoming Monknux OS releases. Priorities may adjust based on community feedback and testing.

## `0.1.x` — Alpha / Public Preview *(Released — EOL)*
- Debian 13 Stable (`trixie`, **`x86_64` & `aarch64` / ARM64**) base with official APT repositories
- Native Rust firewall integration (`fwbull` + LFD + `fwbulltop` + container anti-bypass)
- 4 pre-built VPS `.qcow2` flavors (`base`, `secure`, `docker`, `podman`) + optional `.raw.zst` (`EMIT_RAW_ZST=1`) for both `x86_64` (BIOS + UEFI) and `aarch64` (UEFI)
- 100% offline installable ISO (`x86_64` hybrid BIOS + UEFI, `aarch64` UEFI) with Rust TUI & unattended installer (`monknux-install`)
- `monknuxctl` management CLI (`status [--json]`, `doctor [--json] [--strict]`, `fw`, `module`, `config export|restore`)
- Dynamic server MOTD and automated `SHA256SUMS` release checksums

## `0.3.x` — Signed APT Repository & Package Update Channel *(Current: `0.3.1`)*
- **Signed APT Repository for Monknux Packages (`monknux-*` & `fwbull`):**
  - [x] Publish a GPG-signed Debian APT repository (`https://apt.monknux.monkey.eng.br` on Cloudflare R2) so installed servers receive `monknux-base`, `monknux-firewall`, `monknux-docker`, `monknux-podman`, `monknuxctl`, and `fwbull` security & bugfix updates directly via `apt upgrade` and `unattended-upgrades` (`amd64` + `arm64`).
  - [x] Embed `/usr/share/keyrings/monknux-archive-keyring.asc` and `/etc/apt/sources.list.d/monknux.sources` in `monknux-base`, add `"origin=Monknux,codename=${distro_codename}"` to `unattended-upgrades`, and enforce pool immutability + atomic R2 publishing via `.github/workflows/apt-repo.yml` and `.github/workflows/release.yml`.
  - [x] Monotonic Debian versioning for `fwbull` packages (`<cargo_ver>+git<YYYYMMDD>.<sha>`) and automated `apt-get update` E2E verification in CI.

## `0.2.2` — Bootloader, Firewall & Rollback Hardening + Signed Releases *(Released)*
- **GRUB & `shim-signed` Upgrade Fixes:**
  - [x] Fix UEFI Secure Boot (`--bootloader-id=debian` & `GRUB_DISTRIBUTOR="Debian"` matching Debian's signed `grub-efi-{amd64,arm64}-signed` hardcoded `/EFI/debian` prefix) and create `/etc/grub.d/enable_cloud` in `x86_64` VPS images so `grub-cloud-amd64` and `shim-signed` triggers execute cleanly on `apt upgrade` (verified in `smoke-test.sh` & `test-iso-offline.sh`).
- **Operator Safety & Anti-Lockout:**
  - [x] Surgically patch only `[containers]` in `/etc/fwbull/fwbull.toml` during `monknuxctl module enable docker|podman` (preserving custom SSH/TCP/UDP ports and IP lists), add `--confirm <SECONDS>` rollback timer support, and guard `.deb` `postinst` scripts with `cmp -s`.
  - [x] Emit separate `/var` and `/boot` warnings **before** touching `@` during `monknuxctl snapshot rollback` and require `--force` to override.
- **GPG-Signed Releases:**
  - [x] Publish the Ed25519 release signing public key (`https://monknux.monkey.eng.br/monknux-release.asc`, fingerprint `670D 26E4 92BD 24E5 24A1 36C9 0D0B BE03 AF19 F5DB`) and attach `SHA256SUMS.asc` via GitHub Actions (`RELEASE_GPG_PRIVATE_KEY`) and `make sign-releases`.

## `0.2.1` — Safe Btrfs Rollbacks, GRUB Upgrades & Hardening *(Released)*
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

## `0.4.0` — Recovery & Upgrade Resilience *(Next)*
- **GRUB Snapshot Boot & Recovery Guide:** Boot a known-good Btrfs snapshot directly from the GRUB menu when the primary root fails to boot, accompanied by a tested operator recovery guide (`docs/RECOVERY.md`).
- **QEMU End-to-End Upgrade Verification:** Automated QEMU upgrade test (`N-1 → N`) verifying `apt upgrade` completes cleanly and that both `fwbull` (`nftables`) and SSH remain active across upgrades and reboots.
- **Signed UEFI Secure Boot Live ISO:** Sign the Live installer ISO (`shim-signed` + `grub-efi-*-signed`) in addition to installed targets and VPS images.

## `1.0.0` — Production Exit Criteria
- **Lifecycle & Compatibility Commitment:** Published support lifecycle with concrete dates, documented Debian 14 (`forky`) upgrade plan, and frozen `install.yaml` / `monknuxctl --json` compatibility guarantees.
- **APT Repository & Supply-Chain Hardening:** `Valid-Until` and `Acquire-By-Hash` on `apt.monknux.monkey.eng.br`, offline primary GPG key with dedicated CI signing subkey, SPDX/CycloneDX SBOM + SLSA attestations, and active GitHub Security Advisories.
- **Real-World Cloud Soak Tests (24h):** Verified 24-hour stability runs on Hetzner (`x86_64` & `CAX ARM64`), DigitalOcean (custom image `ConfigDrive` + DHCP renewal), and Oracle Cloud ARM.
- **Versioned & Portuguese Documentation:** Versioned documentation snapshots with complete Portuguese (PT-BR) guides alongside English.
- **Dogfooding & Production Fleet:** Real production servers running Monknux OS continuously in daily operation before cutting `1.0.0`.
