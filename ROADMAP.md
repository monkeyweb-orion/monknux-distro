# Monknux OS Roadmap

This roadmap tracks completed milestones and planned capabilities for upcoming Monknux OS releases. Upcoming items are listed in order, without dates. Priorities may adjust based on community feedback and testing.

## `0.1.x` — Alpha / Public Preview *(Released — EOL)*
- Debian 13 Stable (`trixie`, **`x86_64` & `aarch64` / ARM64**) base with official APT repositories
- Native Rust firewall integration (`fwbull` + LFD + `fwbulltop` + container anti-bypass)
- 4 pre-built VPS `.qcow2` flavors (`base`, `secure`, `docker`, `podman`) + optional `.raw.zst` (`EMIT_RAW_ZST=1`) for both `x86_64` (BIOS + UEFI) and `aarch64` (UEFI)
- 100% offline installable ISO (`x86_64` hybrid BIOS + UEFI, `aarch64` UEFI) with Rust TUI & unattended installer (`monknux-install`)
- `monknuxctl` management CLI (`status [--json]`, `doctor [--json] [--strict]`, `fw`, `module`, `config export|restore`)
- Dynamic server MOTD and automated `SHA256SUMS` release checksums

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

## `0.2.2` — Bootloader, Firewall & Rollback Hardening + Signed Releases *(Released)*
- **GRUB & `shim-signed` Upgrade Fixes:**
  - [x] Fix UEFI Secure Boot (`--bootloader-id=debian` & `GRUB_DISTRIBUTOR="Debian"` matching Debian's signed `grub-efi-{amd64,arm64}-signed` hardcoded `/EFI/debian` prefix) and create `/etc/grub.d/enable_cloud` in `x86_64` VPS images so `grub-cloud-amd64` and `shim-signed` triggers execute cleanly on `apt upgrade` (verified in `smoke-test.sh` & `test-iso-offline.sh`).
- **Operator Safety & Anti-Lockout:**
  - [x] Surgically patch only `[containers]` in `/etc/fwbull/fwbull.toml` during `monknuxctl module enable docker|podman` (preserving custom SSH/TCP/UDP ports and IP lists), add `--confirm <SECONDS>` rollback timer support, and guard `.deb` `postinst` scripts with `cmp -s`.
  - [x] Emit separate `/var` and `/boot` warnings **before** touching `@` during `monknuxctl snapshot rollback` and require `--force` to override.
- **GPG-Signed Releases:**
  - [x] Publish the Ed25519 release signing public key (`https://monknux.monkey.eng.br/monknux-release.asc`, fingerprint `670D 26E4 92BD 24E5 24A1 36C9 0D0B BE03 AF19 F5DB`) and attach `SHA256SUMS.asc` via GitHub Actions (`RELEASE_GPG_PRIVATE_KEY`) and `make sign-releases`.

## `0.3.x` — Signed APT Repository & Package Update Channel *(Released: `0.3.0`, `0.3.1`)*
- **Signed APT Repository for Monknux Packages (`monknux-*` & `fwbull`):**
  - [x] Publish a GPG-signed Debian APT repository (`https://apt.monknux.monkey.eng.br` on Cloudflare R2) so installed servers receive `monknux-base`, `monknux-firewall`, `monknux-docker`, `monknux-podman`, `monknuxctl`, and `fwbull` security & bugfix updates directly via `apt upgrade` and `unattended-upgrades` (`amd64` + `arm64`).
  - [x] Embed `/usr/share/keyrings/monknux-archive-keyring.asc` and `/etc/apt/sources.list.d/monknux.sources` in `monknux-base`, add `"origin=Monknux,codename=${distro_codename}"` to `unattended-upgrades`, and enforce pool immutability + atomic R2 publishing via `.github/workflows/apt-repo.yml` and `.github/workflows/release.yml`.
  - [x] Monotonic Debian versioning for `fwbull` packages (`<cargo_ver>+git<YYYYMMDD>.<sha>`) and automated Debian 13 in-place `apt-get upgrade` CI verification (`tests/test-apt-upgrade.sh`).
  - [x] DigitalOcean custom-image compatibility (`ConfigDrive` before `NoCloud` + outbound UDP port `67` in `fwbull`), LGPD opt-in website consent, `cargo-audit`, Dependabot, and emergency release runbook (`docs/EMERGENCY-RELEASE.md`).

## `0.4.0` — Recovery, Signed Live ISO, SBOM, CVE Scans & Frozen Schemas *(Released)*
- **GRUB Snapshot Boot & Recovery Guide:**
  - [x] Boot a known-good Btrfs snapshot directly from the GRUB menu (`41_monknux_snapshots` → `Monknux OS Snapshots (Recovery)`) when the primary root fails to boot, accompanied by `monknuxctl snapshot refresh-grub` and a tested operator recovery guide (`docs/RECOVERY.md`).
- **QEMU End-to-End Upgrade & Active Security Verification:**
  - [x] Automated QEMU live upgrade test (`tests/test-qemu-upgrade.sh`, `make test-qemu-upgrade`) verifying `apt upgrade` completes cleanly and that both `fwbull` (`nftables`) and SSH remain active across upgrades and reboots.
  - [x] Automated QEMU active security & penetration test suite (`tests/test-image-security.sh`, `make test-image-security`) validating external SSH password rejection, active `fwbull` port blocking (`18888`), `/etc/shadow`, listening ports, SUID allowlist, live `sysctl`, AppArmor, and `monknuxctl doctor` (`fail == 0`).
- **Signed UEFI Secure Boot Live ISO (`x86_64` & `ARM64`):**
  - [x] Replace unsigned `grub-mkrescue` with Debian-signed `shim-signed` + `gcd{x64,aa64}.efi.signed` in a hybrid GPT + El Torito ISO (`build/build-iso.sh`) verified under OVMF/AAVMF UEFI Secure Boot in `tests/test-iso-offline.sh`.
- **SPDX/CycloneDX SBOM, Trivy CVE Scanning & SLSA Attestations:**
  - [x] Generate deterministic SPDX 2.3 and CycloneDX 1.5 SBOMs (`build/generate-sbom.sh`, `make sbom`) covering Rust crates, Debian packages, and release artifact digests.
  - [x] Scan CycloneDX SBOMs with Trivy (`build/scan-sbom-cves.sh`, `make security-scan`) in CI, QEMU E2E, and releases with SARIF Code Scanning upload and fixable `CRITICAL` gating.
  - [x] Publish GitHub SLSA Build Provenance (`actions/attest-build-provenance@v2`) and SPDX SBOM attestations (`actions/attest-sbom@v2`) in `.github/workflows/release.yml`.
- **Frozen `v1` Schemas & Provider Compatibility Matrix:**
  - [x] Freeze Draft 2020-12 JSON Schemas in `schemas/v1/` (published at `https://monknux.monkey.eng.br/schemas/v1/`) for `install.yaml` and all `monknuxctl` / `monknux-install` `--json` outputs (with `schema_version: 1` and Rust CI contract tests), plus `docs/PROVIDER-COMPATIBILITY.md` and `tests/verify-provider.sh`.

## `0.4.1` — Firewall Safety Fixes *(Released)*
- [x] Make `monknuxctl fw profile --confirm` survive a reboot: if the server restarts before the change is confirmed, the previous firewall configuration is restored.
- [x] Keep the operator's `filter_outbound` choice when `monknuxctl fw profile` rewrites `/etc/fwbull/fwbull.toml`.
- [x] Set `send_redirects = 0` for `default` and every interface in addition to `all`, and test the value on each network interface.

## `0.4.2` — Firewall Rules From Boot *(Released)*
- [x] Load the inbound and forward firewall rules before the network starts, so no service is reachable without them while the server boots.

## `0.4.3` — VM Networking and Monknux Branding *(Released)*
- [x] Suggest the `cloud` kernel in the installer only when it can drive the VM's network cards, so VirtualBox and VMware VMs are not left without a network.
- [x] Let regular users run `ping`, and show at login when the firewall is still starting.
- [x] Show the Monknux name in the GRUB menu and at the console login.

## `0.5.0` — Foundation for Optional Packages *(Released)*
- [x] Let `monknuxctl` run optional tools (`monknuxctl harden`, `monknuxctl backup`) only when their package is installed, and show how to install them otherwise.
- [x] Define a small, versioned contract so optional packages can add their own checks to `monknuxctl doctor` without changing its frozen `v1` JSON schema.
- [x] Start the APT repository work listed under `1.0.0`: indexes are published with `Acquire-By-Hash`, so `apt update` does not fail while a new version is being published.
- [x] Document the optional packages in English, Portuguese, Spanish, and French, and the smallest hardware tested (512 MB of RAM and an 8 GB disk).

## `0.5.1` — Private Access and Visible Boot *(Current)*
- [x] Run the optional package `monknux-tunnel` with `monknuxctl tunnel`.
- [x] Show the list of services on the screen while systems installed from the ISO start.

## Optional Packages

These packages have their own repositories and version numbers. They are installed with `apt`, are never included in the images or the ISO, and **do not block `1.0.0`**. They are listed in the order we plan to work on them.

1. **`monknux-harden` `0.1` — Report only *(Released)*.** Checks the server against rules based on ANSSI BP-028 and the Ubuntu 24.04 STIG, and reports the result rule by rule without changing anything. See the [decision for each rule](https://monknux.monkey.eng.br/hardening-rules.html).
2. **`monknux-harden` `0.2` — Apply and undo *(Released)*.** Shows the changes first, applies kernel, SSH, and `sudo` settings, and rolls back if access is not confirmed.
3. **`monknux-backup` `0.1` (beta) — Encrypted off-server backups *(Released)*.** Not yet tested against real R2 or S3 buckets. Daily backups to Cloudflare R2, Amazon S3, or compatible storage, with automatic restore tests.
4. **`monknux-harden` `0.3` — Auditing and file integrity *(Released)*.** Records changes to accounts and uses of privileged programs with `auditd`, and checks files every day with AIDE. Updates from Debian packages need no review.
5. **`monknux-tunnel` `0.1` — Private access with WireGuard *(Released)*.** Reach SSH, admin panels, and databases without exposing them to the internet. Adds and removes devices, with a QR code for phones, and opens its port in `fwbull`. Limiting SSH to the tunnel is optional, and is undone if access is not confirmed.

`monknux-harden` is not a certification and does not claim STIG compliance.

## `1.0.0` — Production Exit Criteria
- **Lifecycle & Compatibility Commitment:** Published support lifecycle with concrete dates and documented Debian 14 (`forky`) upgrade plan (frozen `v1` `install.yaml` / CLI JSON schemas already landed in `schemas/v1/`).
- **APT Repository & Key Governance Hardening:** `Valid-Until` (with automated re-sign cadence) on `apt.monknux.monkey.eng.br`, offline primary GPG key with dedicated CI signing subkey, and active GitHub Security Advisories.
- **Real-World Cloud Soak Tests (24h):** Complete logged 24-hour stability runs via `tests/verify-provider.sh` on Hetzner (`x86_64` & `CAX ARM64`), DigitalOcean (custom image `ConfigDrive` + DHCP renewal), and Oracle Cloud ARM.
- **Versioned & Portuguese Documentation:** Versioned documentation snapshots with complete Portuguese (PT-BR) guides alongside English.
- **Dogfooding & Production Fleet:** Real production servers running Monknux OS continuously in daily operation before cutting `1.0.0`.

## After `1.0.0`
- **`monknux-harden`:** password and account lockout policies, and a maximum level with physical security keys (FIDO2) and kernel lockdown.
- **`monknux-backup`:** a protected mode that keeps an intruder on the server from deleting existing backups.
