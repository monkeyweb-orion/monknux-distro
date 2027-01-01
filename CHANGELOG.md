# Changelog

All notable changes to **Monknux OS** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.1] - 2027-01-01

### Added
- **Command of `monknux-tunnel`:** `monknuxctl tunnel` runs the new optional package `monknux-tunnel`, which gives private access to the server with WireGuard. If it is not installed, the command shows how to install it.

### Changed
- **Services Shown While the System Starts:** Systems installed from the ISO on a machine with a screen now show the list of services, with `[  OK  ]` for each one. The screen becomes the main console, so LUKS asks for its passphrase there and not on the serial port. Login and kernel messages still work on both. VPS images and servers already installed do not change. To use the serial port again, see [`docs/INSTALLATION.md`](docs/INSTALLATION.md#boot--serial-console-support).

## [0.5.0] - 2026-12-31

### Added
- **Commands of Optional Packages:** `monknuxctl harden` and `monknuxctl backup` run `monknux-harden` and `monknux-backup` if they are installed, and otherwise show how to install them and exit with status `127`.
- **Checks of Optional Packages in `monknuxctl doctor`:** A package can add its own checks by installing a program in `/usr/libexec/monknux/doctor.d/`. The contract is in [`docs/DOCTOR-CHECKS.md`](docs/DOCTOR-CHECKS.md). A program that fails or takes more than 5 seconds becomes a warning, and the JSON schema of `doctor` does not change.
- **Guide to the Optional Packages:** How to install, use, and remove `monknux-harden`, `monknux-backup`, and `monknux-file-explorer`, in [`docs/OPTIONAL-PACKAGES.md`](docs/OPTIONAL-PACKAGES.md) and on the website in 4 languages.
- **Smallest Hardware Tested:** The requirements now state the smallest virtual machine tested: 512 MB of RAM and an 8 GB disk.

### Changed
- **APT Repository:** Indexes are also published under their own hash (`Acquire-By-Hash`), so `apt update` does not fail while a new version is being published.
- **Website:** The security and hardening rules pages say what `monknux-harden` `0.2` already checks, instead of describing it as planned.

### Fixed
- **Installation With 512 MB of RAM:** The installer could run out of memory while extracting the system from the ISO. It now uses much smaller buffers.

## [0.4.3] - 2026-12-30

### Changed
- **Boot Menu Branding:** The GRUB menu of installed systems and VPS images now says `Monknux GNU/Linux` instead of `Debian GNU/Linux`, and uses the Monknux colors (white on black, cyan selection) instead of the Debian blue. Upgraded servers get the new menu when `monknux-base` is upgraded. The EFI directory stays `/EFI/debian`, which Debian's signed GRUB requires for Secure Boot.
- **Console Login Branding:** The login prompt shows the Monknux version instead of `Debian GNU/Linux 13`, and `/etc/motd` presents the system as Monknux OS, based on Debian. Texts customized by the operator are kept.

### Fixed
- **No Network in VirtualBox and VMware VMs Installed From the ISO:** In a VM, the installer always suggested the `cloud` kernel, which has no driver for the Intel network cards these hypervisors emulate by default (`e1000`, `e1000e`). The server had no network, and `fwbull` started only after a two-minute wait. The installer now suggests `cloud` only when it can drive every network card, and warns if it is chosen anyway. On servers already installed, boot the standard kernel from the GRUB advanced options or switch the VM to a virtio card.
- **`ping` Required Root:** Regular users got `missing cap_net_raw+p capability or setuid?`. On upgraded servers, the fix takes effect at the next reboot or after `sudo sysctl --system`.
- **Firewall Status at Login:** The login message printed `inactive` twice while `fwbull` was waiting for the network. It now says that the firewall is starting.

## [0.4.2] - 2026-12-30

### Fixed
- **No Inbound Filtering During Early Boot:** `fwbull` starts only after the network is online, so SSH and other services could be reached for a short time before any firewall rule was loaded. `monknux-fw-early.service` now loads the same inbound and forward rules before the network starts, and `monknux-fw-early-release.service` removes them once `fwbull` has loaded its own. With `filter_outbound = true`, this also fixes SSH sessions opened in that interval, which used to hang. Outbound filtering still starts with `fwbull`.

## [0.4.1] - 2026-12-29

### Fixed
- **Outbound Firewall Documentation:** The README, security policy, guides, and website said the built-in `fwbull` profiles filter outbound traffic. They do not: every profile ships with `filter_outbound = false`. The texts now say so and explain how to turn filtering on.
- **Unconfirmed Firewall Changes Survived a Reboot:** If the server restarted during `monknuxctl fw profile --confirm` or `monknuxctl module enable docker|podman --confirm`, the unconfirmed change stayed in place. The previous configuration is now saved on disk before the change and restored by `monknux-fw-rollback.service` before `fwbull` starts. Other `monknuxctl` firewall profile and container module changes are refused while a confirmation timer is running, and a missing backup is now an error instead of being ignored.
- **`monknuxctl fw profile` Turned Outbound Filtering Off:** Applying a profile now keeps the operator's `filter_outbound` choice, outbound deny lists, and, while filtering is on, the allowed outbound ports and `icmp_out`.
- **ICMP Redirects per Interface:** Set `send_redirects = 0` for `default` and for every existing interface (`net.ipv4.conf.*`). With only `all` set to `0`, the kernel could still send redirects on interfaces that kept their own default of `1`. On servers that are upgraded, it takes effect at the next reboot or after `sudo sysctl --system`.

## [0.4.0] - 2026-12-28

### Added
- **Signed UEFI Secure Boot Live ISO (`x86_64` & `ARM64`):** Replaced unsigned `grub-mkrescue` in `build/build-iso.sh` with Debian-signed `shim-signed` + `gcd{x64,aa64}.efi.signed` inside a hybrid GPT + El Torito ESP (`xorriso -as mkisofs` + `grub-mkimage` for BIOS fallback on `x86_64`), verified under OVMF/AAVMF UEFI Secure Boot (`MONKNUX_LIVE_SECURE_BOOT=1`) in `tests/test-iso-offline.sh`.
- **GRUB Btrfs Snapshot Recovery Boot & Operator Guide:** Added `/etc/grub.d/41_monknux_snapshots` (`Monknux OS Snapshots (Recovery)` submenu), `monknuxctl snapshot refresh-grub`, automatic booted-snapshot detection in `monknuxctl snapshot list`/`rollback`, and the full recovery runbook ([`docs/RECOVERY.md`](docs/RECOVERY.md)).
- **Deterministic SPDX 2.3 & CycloneDX 1.5 SBOMs, Trivy CVE Scans & SLSA Attestations:** Added `build/generate-sbom.sh` (`make sbom`) covering Rust crates, Debian 13 / Monknux image packages (`dpkg-*.tsv`), and SHA-256 artifact digests; added `build/scan-sbom-cves.sh` (`make security-scan`, Trivy JSON + SARIF upload to GitHub Code Scanning, failing on fixable `CRITICAL` CVEs) across CI, QEMU E2E, and release workflows; added GitHub SLSA Build Provenance (`actions/attest-build-provenance@v2`) and SPDX SBOM (`actions/attest-sbom@v2`) attestations in `.github/workflows/release.yml`.
- **Active QEMU Image Security & Live Upgrade E2E Suites:** Added `tests/test-image-security.sh` (`make test-image-security`) verifying external SSH password rejection, active `fwbull` blocking on closed port `18888`, `/etc/shadow`, listening ports, SUID allowlist, live `sysctl`, AppArmor, and `monknuxctl doctor` (`fail == 0`), plus `tests/test-qemu-upgrade.sh` (`make test-qemu-upgrade`) verifying live `apt upgrade` preserves `fwbull` (`nftables`) and SSH across reboots.
- **Frozen `v1` JSON Schemas (`schemas/v1/`):** Added Draft 2020-12 JSON Schemas with `schema_version: 1` and Rust CI contract tests for `install.yaml`, `monknux-install --validate --json`, `monknuxctl status --json`, `monknuxctl doctor --json`, and `monknuxctl snapshot list --json`, published alongside the website via `.github/workflows/pages.yml`.
- **Provider Compatibility Matrix & Verification Script:** Added [`docs/PROVIDER-COMPATIBILITY.md`](docs/PROVIDER-COMPATIBILITY.md) and `tests/verify-provider.sh` for standardized cloud/hypervisor verification and 24-hour soak testing ahead of `v1.0.0`.

### Fixed
- **Disabled `systemd-resolved` LLMNR & mDNS (`packages/monknux-base`):** Added `/etc/systemd/resolved.conf.d/99-monknux.conf` (`LLMNR=no`, `MulticastDNS=no`) to eliminate unnecessary TCP/UDP `5355` listening sockets on servers and prevent local-network LLMNR/mDNS spoofing (caught by `tests/test-image-security.sh`).
- **Upgrade-Safe `fwbull` Validation & Loud APT Publish Failures:** `fwbull` and `monknux-firewall` `postinst` scripts now validate `/etc/fwbull/fwbull.toml` via `/usr/sbin/fwbull dry-run` before `systemctl try-restart fwbull.service` and log errors via `logger`; `publish-apt` in `.github/workflows/release.yml` now fails loudly instead of silently skipping publication when secrets are absent.
- **Release Workflow Resilience (`.github/workflows/release.yml`):** Added optional `RELEASE_GH_TOKEN` PAT fallback and `source_run_id` artifact reuse input to retry release publishing without rebuilding all multi-arch images.

## [0.3.1] - 2026-12-26

### Fixed
- **DigitalOcean Cloud-Init Datasource Order (`build/build-rootfs.sh`):** Ordered `ConfigDrive` ahead of `NoCloud` in `/etc/cloud/cloud.cfg.d/99-monknux.cfg` (`datasource_list: [ConfigDrive, NoCloud, OpenStack, Hetzner, DigitalOcean, Ec2, None]`) so custom-image Droplets provision cleanly without breaking NoCloud (`cidata`) hypervisors.
- **DHCP Lease Renewal Under `fwbull` (`udp_out` Port 67):** Added outbound UDP port `67` (`udp_out = [53, 67, 123]`) to `crates/monknux-core/src/firewall.rs` and all four bundled `fwbull` profiles (`minimal`, `web`, `containers`, `bastion`) so unicast DHCP renewals (such as DigitalOcean custom images) are never blocked when outbound filtering is enabled.
- **Scoped APT Pool `KEEP_EXISTING` Guard (`build/build-apt-repo.sh`):** Restricted `KEEP_EXISTING=1` to an explicit package allowlist (`KEEP_EXISTING_PACKAGES`, default `fwbull`) across `build-apt-repo.sh`, `.github/workflows/release.yml`, and `.github/workflows/apt-repo.yml` so unbumped `monknux-*` changes fail loudly instead of being silently discarded.
- **Upgrade-Safe Package `postinst` Scripts & APT Upgrade CI:** Hardened `monknux-*` maintainer scripts for clean `N-1 → N` in-place upgrades and added automated Debian 13 `apt-get upgrade` CI coverage (`tests/test-apt-upgrade.sh`).
- **Website Accuracy (`site/`):** Aligned homepage, docs (`#apt-repository`), and browser simulator copy across all 4 languages (EN/ES/PT/FR) for the signed Monknux APT channel (`apt.monknux.monkey.eng.br`), UEFI Secure Boot scope (installed systems & VPS images vs. Live installer ISO), and ARM64 platform/cross-build details.

### Added
- **LGPD Opt-In Consent & Privacy Policy (`site/privacy.html`, `site/consent.js`):** Gated optional Google Tag Manager loading behind explicit user opt-in (honoring Global Privacy Control) with automated static regression checks.
- **Supply-Chain & Governance Hardening:** Added `cargo-audit` in CI, Dependabot configuration (`.github/dependabot.yml`), emergency hotfix/key-rotation runbook ([`docs/EMERGENCY-RELEASE.md`](docs/EMERGENCY-RELEASE.md)), `CODEOWNERS`, and `CODE_OF_CONDUCT.md`.

## [0.3.0] - 2026-12-24

### Added
- **Signed Debian APT Repository on Cloudflare R2 (`https://apt.monknux.monkey.eng.br`):**
  - Launched the official GPG-signed Debian 13 (`trixie`) package channel delivering `monknux-base`, `monknux-firewall`, `monknux-docker`, `monknux-podman`, `monknuxctl`, and `fwbull` updates for both `amd64` and `arm64` via standard `apt upgrade` and `unattended-upgrades`.
  - Embedded `/usr/share/keyrings/monknux-archive-keyring.asc` (copied from `site/monknux-release.asc`, Ed25519 fingerprint `670D 26E4 92BD 24E5 24A1 36C9 0D0B BE03 AF19 F5DB`) and `/etc/apt/sources.list.d/monknux.sources` (DEB822, tracked in `conffiles`) inside `monknux-base`, plus `"origin=Monknux,codename=${distro_codename}"` in `monknux-firewall`'s `99-monknux-auto-upgrades`.
  - Added stateless APT repository builder (`build/build-apt-repo.sh` with `apt-ftparchive`, GPG signing of `InRelease`/`Release.gpg`, and pool immutability guard), atomic Cloudflare R2 publisher (`build/publish-apt-repo.sh` + `Makefile` `apt-repo*` targets), standalone workflow (`.github/workflows/apt-repo.yml`), automatic post-release sync in `.github/workflows/release.yml`, and full setup/migration documentation ([`docs/APT-REPOSITORY.md`](docs/APT-REPOSITORY.md)).
  - Added signed APT repository E2E tests (ephemeral Ed25519 key, immutability guard, and real `apt-get update` + `apt-cache policy` for `amd64` and `arm64`) to `tests/test-static-checks.sh`, plus client-side keyring/source checks in `tests/smoke-test.sh` and `tests/test-iso-offline.sh`.
- **Homepage Visual Icon System (`site/`):** Added a CSS-driven SVG mask icon engine across Hero CTAs, trust strip, CLI tabs, feature cards, ISO/VPS flavor rows (with icon-only accessible download buttons), build commands, and roadmap items.

### Fixed
- **CI ShellCheck Cleanliness:** Resolved ShellCheck warnings (`SC2054`, `SC2097`/`SC2098`) in QEMU E2E test scripts.

## [0.2.2] - 2026-12-19

### Fixed
- **UEFI Secure Boot & Automatic GRUB/`shim-signed` Upgrades (`x86_64` VPS, `ARM64` VPS & UEFI ISO):** Fixed UEFI boot dropping to the `grub>` prompt after switching to `--force-extra-removable` — Debian's cryptographically signed `grubx64.efi.signed` and `grubaa64.efi.signed` binaries hardcode `/EFI/debian` as their embedded prefix, so `--bootloader-id` is now `debian` (matching `GRUB_DISTRIBUTOR="Debian"` in `99-monknux.cfg`) across `build/build-vps.sh`, `monknux-install`, and `shim-signed`/`grub-*` postinst hooks. Also created `/etc/grub.d/enable_cloud` in `build/build-vps.sh` so Debian's `grub-cloud-amd64` triggers execute on `apt upgrade` (removing the ineffective `grub-cloud-amd64` debconf preseed), and added `/boot/efi/EFI/debian/grub.cfg` + `enable_cloud` assertions to `tests/smoke-test.sh` and `tests/test-iso-offline.sh`.
- **Lockout-Safe `monknuxctl module enable docker|podman`:** Replaced full `fwbull.toml` regeneration with a surgical `[containers]`-only TOML patcher (`patch_fwbull_containers_toml` / `enable_containers_in_fwbull_config`) that preserves custom SSH/TCP/UDP ports, `allow_ips`/`deny_ips`/`ignore_ips`, LFD settings, and comments, restores the previous config automatically if `fwbull restart` fails, and supports `--confirm <SECONDS>` via the anti-lockout rollback watchdog. Hardened `monknux-docker` and `monknux-podman` `postinst` scripts (`cmp -s`) so operator-modified `fwbull.toml` files are never overwritten.
- **Pre-Flight Btrfs Rollback Safety Gate (`monknuxctl snapshot rollback`):** Moved separate `/var` and `/boot` mountpoint checks and warnings ahead of mounting `subvolid=5` or mutating `@`; rollback now prints warnings and aborts before modifying disk unless `--force` is explicitly passed.
- **Release GPG Signing & Public Key Publication:** Published the official Ed25519 release signing public key at `https://monknux.monkey.eng.br/monknux-release.asc` (`site/monknux-release.asc`, fingerprint `670D 26E4 92BD 24E5 24A1 36C9 0D0B BE03 AF19 F5DB`) and fixed passphrase-protected GPG key imports (`--pinentry-mode loopback --passphrase-fd 3`) in `.github/workflows/release.yml` so releases attach verified `SHA256SUMS.asc` signatures.

## [0.2.1] - 2026-12-18

### Fixed
- **Btrfs Rollback Consistency (`/var/lib/dpkg` inside `@`):** Replaced the default `@var` (`/var`) Btrfs subvolume with `@var-log` (`/var/log`), `@var-cache` (`/var/cache`), and `@var-lib-docker` (`/var/lib/docker`) alongside `@`, `@home`, and `@snapshots`. Keeping `/var/lib/dpkg` inside `@` ensures `monknuxctl snapshot rollback` restores package metadata atomically alongside binaries instead of leaving `dpkg` out of sync.
- **Rollback Safety Warnings (`monknuxctl snapshot rollback`):** Added `/proc/self/mountinfo` checks that warn operators if `/var` (legacy `@var` or separate partition) or `/boot` (LVM/LUKS2) is mounted outside `@`.
- **Automatic GRUB & `shim-signed` Disk/EFI Updates:** Added `grub-cloud-amd64` (amd64 VPS), `grub-efi-arm64` (arm64 VPS & ISO), and firmware-matched `grub-efi-amd64` / `grub-pc` (amd64 offline ISO) with `debconf-set-selections` preseeding (`grub2/force_efi_extra_removable=true` on UEFI, `grub-pc/install_devices` on BIOS) so future `apt upgrade` transactions automatically re-run `grub-install` on disk and the EFI System Partition.
- **Docker Automatic Security Updates:** Added `/etc/apt/apt.conf.d/99-monknux-docker-auto-upgrades` (`origin=Docker,codename=${distro_codename}`) to `monknux-docker` and `monknuxctl module enable docker` so `unattended-upgrades` covers Docker Engine packages.
- **`monknuxctl module enable docker|podman` Firewall Sync:** Automatically switches active `fwbull` installations to the `containers` anti-bypass profile (`filter_forward = true`) and restarts `fwbull`.
- **APT Btrfs Snapshot Hook & CI Validation:** Fixed `80-monknux-btrfs-snapshot` syntax (tagged cleanly in `v0.2.1`) and added `apt-config dump` validation in CI so malformed APT config drop-ins fail PR checks immediately.
- **Monotonic `fwbull` Package Versioning:** `build/build-fwbull.sh` now stamps `<cargo_ver>+git<YYYYMMDD>.<sha>` into `fwbull.deb` so future APT upgrades always sort newer than base `Cargo.toml` versions.
- **Release Hygiene:** `release.yml` now refuses to overwrite existing published tags, marks `0.x` releases with `--prerelease --latest=false`, supports detached GPG signing (`SHA256SUMS.asc` via `RELEASE_GPG_PRIVATE_KEY`), and gates releases on an automated QEMU Btrfs rollback E2E test.
- **Host Permissions on `make checksums`:** Added `out-dirs` host prerequisite in `Makefile` so Docker builds no longer leave `out/` owned by `root:root`.

### Changed
- **Optional `sudo_nopasswd` on Bare-Metal ISO:** Passworded ISO installs now default to password-prompted `sudo` (`ALL=(ALL:ALL) ALL`) with an opt-in `user.sudo_nopasswd: true` field and TUI checkbox (SSH-key-only headless installs without a password continue to grant `NOPASSWD:ALL` to prevent lockout).
- **Documentation & Trust Clarifications:** Updated `SECURITY.md` to `0.2.x`, added explicit warnings that `vps-base` omits firewall/SSH hardening/auto-upgrades (intended for private networks or custom golden images, not direct internet exposure), and replaced "Fully reproducible" wording with accurate "Automated multi-arch build" descriptions.

### Added
- **Automated QEMU Btrfs Rollback E2E Test (`make test-iso-btrfs` & `.github/workflows/qemu-e2e.yml`):** End-to-end offline ISO test verifying Btrfs subvolume layout (`/var/lib/dpkg` on `@`), GRUB trigger package installation, APT snapshot hook execution, `monknuxctl snapshot rollback`, and post-reboot state + `dpkg --audit` consistency in CI.

## [0.2.0] - 2026-12-15

### Added
- **Btrfs Subvolumes (`monknux-install`):** Selecting `btrfs` for `/` automatically provisions clean subvolumes (`@`, `@home`, `@var`, `@snapshots` mounted with `defaults,noatime,compress=zstd:3`, skipping `@home`/`@var` when explicit separate partitions/LVs exist), supports full customization via the optional `btrfs:` YAML block or the interactive TUI (`b` key on Storage: toggle flat Btrfs, compression `zstd[:1-15]|zlib[:1-9]|lzo|none`, and custom subvolumes/mount options), and uses `btrfs filesystem mkswapfile` when `swapfile` mode is selected on Btrfs.
- **Pre-Upgrade Btrfs Snapshots & Rollback (`monknuxctl snapshot`):** Added `monknuxctl snapshot list [--json] | create | rollback | delete` plus the APT `DPkg::Pre-Invoke` hook (`/etc/apt/apt.conf.d/80-monknux-btrfs-snapshot`) with automatic retention (`MONKNUX_APT_SNAPSHOT_KEEP`, default 10), debounce protection, and atomic top-level subvolume swap on rollback.
- **Rootless Manifest Validation (`monknux-install --validate <install.yaml> [--json]`):** Validates `install.yaml` schema (including rejecting unknown YAML fields via `deny_unknown_fields`) without root privileges or disk access for CI/GitOps workflows.
- **Optional GitHub SSH Key Import (`gh:<username>`):** Supports `gh:<username>` entries in `user.ssh_authorized_keys` and the interactive TUI (validated against GitHub username rules and fetched over HTTPS when network access is available, with safe offline fallback when another auth method is configured).
- **Firewall Anti-Lockout Timer (`monknuxctl fw profile <p> --confirm <SECONDS>` + `monknuxctl fw confirm`):** Stages a `0600` rollback backup and spawns a detached session watchdog (`setsid`) that automatically restores the previous `fwbull.toml` and restarts `fwbull` if the change is not confirmed within 5–600 seconds.

## [0.1.2] - 2026-12-14

### Added
- Full **ARM64 (`aarch64`)** multi-arch support (`ARCH=arm64`) across Rust static binaries (`aarch64-unknown-linux-musl` via `rust-lld`), `fwbull`, Debian packages (`monknux-*`), VPS `.qcow2` (+ optional `.raw.zst` via `EMIT_RAW_ZST=1`), UEFI offline ISO (`ttyAMA0`, `arm64-efi` + `shim-signed`), QEMU/AAVMF tests, and CI cross-compilation.
- `monknuxctl doctor [--json] [--strict]` for instant security and system health auditing (`fwbull`, `sshd`, `unattended-upgrades`, AppArmor, `sysctl`, `systemd`, disk/swap, container hardening) plus `monknuxctl status --json`.
- `monknuxctl config export` and `monknuxctl config restore [--dry-run] [--reload]` with `0600` archive permissions and path-traversal/symlink protection.
- Dynamic lightweight SSH MOTD (`10-monknux`) showing flavor, load, memory, disk usage, `fwbull` state, failed units, and reboot alerts.
- Official Monknux OS landing page in `./site` (`monknux.monkey.eng.br`) with interactive `x86_64` / `ARM64` download switcher and GitHub Pages deployment workflow.
- Documentation guides: [ROADMAP.md](ROADMAP.md), [docs/BUILDING.md](docs/BUILDING.md), and [docs/RELEASING.md](docs/RELEASING.md).

### Fixed
- Renamed `/etc/apt/apt.conf.d/20auto-upgrades` to `/etc/apt/apt.conf.d/99-monknux-auto-upgrades` in `monknux-firewall` to avoid `dpkg` conffile prompts against Debian's `unattended-upgrades`.
- Added automatic `binfmt_misc` registration for `arm64` inside the privileged builder container and disabled glibc `_FORTIFY_SOURCE` when cross-compiling `fwbull` against `musl`.

## [0.1.1] - 2026-12-12

### Added
- Official Monknux OS visual branding: hexagonal cyber-monkey icon (`assets/monknux-icon*.png`, `LOGO=monknux` in `/etc/os-release`) and `1024×768` GRUB `gfxterm` boot splash (`assets/grub-splash.png`) with serial fallback.
- Debian-signed UEFI Secure Boot support (`shim-signed` + `grub-efi-amd64-signed`) for VPS images and installed bare-metal systems.
- `user.password_hash` (`chpasswd -e`) support in `install.yaml` for password-free GitOps/unattended deployments.
- Automated `SHA256SUMS` generation (`build/generate-checksums.sh`, `make checksums`, and optional GPG signing via `make sign-releases`).
- Friendly root privilege checks (`euid == 0`) in `monknuxctl` and `monknux-install`.
- Expanded offline ISO E2E test modes (`entire-disk`, `server-multi`, `raid1`, `luks-lvm`, `password-hash`, `password-only`) and Ratatui render tests.

### Changed
- Moved `monknuxctl` installation path in `monknux-base` from `/usr/local/bin/monknuxctl` to `/usr/bin/monknuxctl` (Debian Policy §9.1.2).
- `monknux-install` localized titles now dynamically embed `CARGO_PKG_VERSION`.
- Hardened SSH (`PubkeyAuthentication yes`, `PermitEmptyPasswords no`, `LoginGraceTime 30`) and `sysctl` (`tcp_rfc1337`, `unprivileged_bpf_disabled`, `yama.ptrace_scope`, `protected_hardlinks/symlinks`, loose `rp_filter = 2`).
- Declared `DEBIAN/conffiles` across all `monknux-*` packages.

### Security
- Redacted LUKS2 passphrases and user passwords/hashes from `Debug` output and installer progress logs.
- Fixed OpenSSH drop-in precedence (`50-monknux-password-auth.conf` before `99-monknux-hardening.conf`) for password-only ISO installations.
- Enforced `0600` permissions when saving `install.yaml`.
- Hardened `InstallConfig::validate()` against newline/option injection and path traversal across passwords, mirrors, timezones, mountpoints, VG names, usernames, and DNS entries.
- Added IP/CIDR validation in `monknuxctl fw allow-ip|deny-ip` and Docker GPG fingerprint verification (`9DC858229FC7DD38854AE2D88D81803C0EBFCD88`).

## [0.1.0] - 2026-12-12

### Added
- Initial Alpha release of **Monknux OS** built on **Debian 13 Stable (`trixie`, `x86_64`)**.
- Four pre-built hybrid BIOS + UEFI VPS `.qcow2` flavors (`base`, `secure`, `docker`, `podman`) with `cloud-init`, `growpart`, `qemu-guest-agent`, and serial console support.
- 100% offline installable hybrid BIOS + UEFI ISO (`monknux-os-0.1.0-x86_64.iso`) with embedded offline APT repository.
- Custom Rust TUI & unattended installer (`monknux-install`) with 4 languages (`en_US`, `es_ES`, `pt_BR`, `fr_FR`), locality/timezone/mirror selection, live keyboard testing, and Debian-style storage layouts (Entire Disk, LVM, LUKS2+LVM, Server Multi-Partition, RAID 1, and Manual Partition Editor).
- Management CLI (`monknuxctl`) for system status, `fwbull` firewall profiles/rules, and Docker/Podman module management.
- Native [`fwbull`](https://github.com/monkeyweb-orion/fwbull) firewall integration with `minimal`, `web`, `containers`, and `bastion` production profiles.
- Automated QEMU/KVM (with TCG fallback) BIOS + UEFI smoke tests and 100% offline ISO installation E2E tests.
- GitHub Actions CI pipeline for Rust formatting, Clippy, unit tests, version consistency, and ShellCheck.
