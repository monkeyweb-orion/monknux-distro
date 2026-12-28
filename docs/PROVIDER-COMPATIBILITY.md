# Cloud, Hypervisor & Bare-Metal Compatibility Matrix

This document tracks **Monknux OS** platform compatibility across cloud providers, hypervisors, and bare-metal servers, along with the standardized **24-hour soak test & provider verification protocol** (`tests/verify-provider.sh`).

> **Verification Status Legend:**
> - **CI-Verified:** Automatically booted and verified in GitHub Actions (QEMU/KVM) on every PR/release (`smoke-test.sh`, `test-iso-offline.sh`, `test-qemu-upgrade.sh`).
> - **Field-Verified:** Verified on real infrastructure with documented fixes and regression tests.
> - **Ready for 24h Soak:** Architecture, firmware, console, and `cloud-init` datasource are supported; awaiting a logged 24-hour production soak report for `v1.0.0` sign-off.

---

## 1. Compatibility Matrix

| Provider / Platform | Architectures | Recommended Artifact | Firmware & Secure Boot | Cloud-Init Datasource | Serial Console | Status | Notes & Caveats |
|---|---|---|---|---|---|---|---|
| **QEMU / KVM (`libvirt`)** | `x86_64`, `aarch64` | `.qcow2` / `.iso` | BIOS + UEFI Secure Boot (`OVMF`/`AAVMF`) | `NoCloud` (`cidata`) | `ttyS0` / `ttyAMA0` | **CI-Verified** | Verified on every release: VPS smoke (BIOS + UEFI Secure Boot), live `apt upgrade`, offline ISO install + Btrfs snapshot rollback. |
| **Proxmox VE (8.x+)** | `x86_64` | `.qcow2` / `.iso` | BIOS + UEFI Secure Boot (`efitype=4m,pre-enrolled-keys=1`) | `NoCloud` (`cloudinit` drive) | `serial0` (`ttyS0`) | **Field-Verified** | `qemu-guest-agent` and `growpart` enabled out of the box. See [VPS-DEPLOYMENT.md](VPS-DEPLOYMENT.md#4-deploy-on-proxmox-ve). |
| **DigitalOcean (Custom Images)** | `x86_64` | `.qcow2` / `.raw.zst` | BIOS / UEFI | `ConfigDrive` *(prioritized before `NoCloud`)* | Web / `ttyS0` | **Field-Verified** *(24h soak pending)* | `v0.3.1` fixed `ConfigDrive` datasource priority and outbound UDP port `67` in `fwbull` for unicast DHCP lease renewals. |
| **Hetzner Cloud (CX / CPX / CAX)** | `x86_64`, `aarch64` (CAX) | `.raw.zst` (Rescue flash) / `.iso` | BIOS + UEFI (`x86_64`), UEFI (`arm64`) | `Hetzner` / `ConfigDrive` | `ttyS0` / `ttyAMA0` | **Ready for 24h Soak** | Build `.raw.zst` with `EMIT_RAW_ZST=1` for Rescue Mode `dd` streaming, or install via mounted custom ISO. |
| **Oracle Cloud Infrastructure (OCI)** | `aarch64` (Ampere), `x86_64` | `.qcow2` (Custom Image) | UEFI Secure Boot | `OpenStack` / `Ec2` | `ttyAMA0` / `ttyS0` | **Ready for 24h Soak** | Import `.qcow2` in Paravirtualized mode with UEFI enabled; `grub-efi-arm64` + `shim-signed` preinstalled. |
| **OpenStack (Glance)** | `x86_64`, `aarch64` | `.qcow2` | BIOS + UEFI (`hw_firmware_type=uefi`) | `OpenStack` / `ConfigDrive` | `ttyS0` / `ttyAMA0` | **Ready for 24h Soak** | Set `hw_qemu_guest_agent=yes` and `hw_firmware_type=uefi` on Glance image properties. |
| **AWS EC2 (x86_64 & Graviton)** | `x86_64`, `aarch64` | `.raw` (AMI Import) | UEFI (`uefi-preferred` / `uefi`) | `Ec2` | `ttyS0` / `ttyAMA0` | **Ready for 24h Soak** | Convert `.qcow2` to `.raw` (`qemu-img convert`) before `vmimport`. |
| **Vultr / Linode (Akamai)** | `x86_64` | `.iso` (Custom ISO) / `.raw` | BIOS / UEFI | `NoCloud` / Manual ISO | `ttyS0` | **Ready for 24h Soak** | Custom ISO mounts cleanly with signed UEFI Secure Boot and BIOS hybrid fallback. |
| **Bare-Metal Servers** | `x86_64`, `aarch64` | `.iso` (100% Offline) | Hybrid BIOS + Signed UEFI Secure Boot (`shim-signed` + `gcd*.efi.signed`) | N/A (`install.yaml` / TUI) | `tty0` + `ttyS0`/`ttyAMA0` | **CI-Verified (QEMU)** / **Ready for Hardware Matrix** | Hybrid GPT + El Torito ISO works from optical media, BMC/IPMI virtual media, and raw `dd` USB flash drives. |

---

## 2. Automated Provider Verification (`tests/verify-provider.sh`)

Run the bundled verification script on any live VPS or bare-metal server to validate boot firmware, `cloud-init`, networking, firewall, signed APT updates, and `monknuxctl doctor --strict`:

```bash
# Run on a live Monknux OS node (requires root / sudo)
sudo bash tests/verify-provider.sh --provider "Hetzner Cloud CAX11"

# Emit JSON report for CI / soak logs
sudo bash tests/verify-provider.sh --provider "DigitalOcean Droplet" --json > provider-report.json
```

The script checks:
1. **OS & Platform Metadata:** Monknux version, architecture, kernel, `systemd-detect-virt`, DMI vendor/product.
2. **Firmware & Secure Boot:** UEFI vs BIOS detection and `/sys/firmware/efi/efivars/SecureBoot-*` enforcement state.
3. **Provisioning & Networking:** `cloud-init` status + detected datasource, `systemd-networkd`, `systemd-resolved`, default route, and outbound UDP 67 rule in `fwbull.toml` (when `fwbull` is installed).
4. **Security & Health Posture:** `monknuxctl status --json`, `monknuxctl doctor --json --strict`, `fwbull.service` + `nft list table inet fwbull`, and `sshd` active status.
5. **Signed APT Channel:** Presence of `/etc/apt/sources.list.d/monknux.sources`, `/usr/share/keyrings/monknux-archive-keyring.asc`, and live `apt-get update` metadata signature check (skip with `--offline`).

---

## 3. 24-Hour Production Soak Test Protocol (`v1.0.0` Gate)

Before marking a cloud provider as **Production Soak-Verified** for `v1.0.0`, complete the following 24-hour checklist on a real instance:

1. **Provisioning (`T+0h`):**
   - Deploy `vps-secure` (or `vps-docker`) with `cloud-init` SSH keys and resized root disk (`>= 20 GB`).
   - Confirm `growpart` expanded `/`, SSH key login works, and password SSH is rejected.
   - Run `sudo bash tests/verify-provider.sh --provider "<Provider Name>"`.
2. **Reboot & Upgrade Resilience (`T+1h`):**
   - Run `sudo apt-get update && sudo apt-get upgrade -y`.
   - Reboot (`sudo reboot`) and verify SSH, `fwbull.service`, and `nft list table inet fwbull` come back active.
   - On Btrfs installations, verify a pre-APT snapshot was created (`sudo monknuxctl snapshot list`) and appears in GRUB (`grep 'Monknux OS Snapshots' /boot/grub/grub.cfg`).
3. **DHCP Lease Renewal & Network Stability (`T+12h` – `T+24h`):**
   - Confirm at least one DHCP lease renewal completes cleanly under `fwbull` (`journalctl -u systemd-networkd --since "24 hours ago"`).
   - Confirm zero unexpected `systemd` failed units (`systemctl --failed`) and zero OOM kills (`dmesg | grep -i oom`).
4. **Final Audit (`T+24h`):**
   - Re-run `sudo bash tests/verify-provider.sh --provider "<Provider Name>" --json`.
   - Submit the anonymized report in a PR or GitHub Discussion to update the matrix above.
