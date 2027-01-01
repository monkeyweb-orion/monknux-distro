# Installation & Unattended Provisioning Guide

This guide covers bare-metal and virtual-machine installation of **Monknux OS** using the 100% offline ISO (`monknux-os-0.5.1-x86_64.iso` or `monknux-os-0.5.1-aarch64.iso`), including interactive TUI installation and fully unattended provisioning with `install.yaml`.

> Looking for ready-to-boot cloud images (`.qcow2` / `.raw.zst`) for Proxmox, KVM, OpenStack, or VPS providers? See [VPS-DEPLOYMENT.md](VPS-DEPLOYMENT.md).

---

## 1. System Requirements

| Requirement | Minimum | Recommended |
|---|---|---|
| Architecture | `x86_64` (64-bit) or `ARM64` (`aarch64`) | Either |
| RAM | 512 MB (1 GB with containers) | 2 GB+ |
| Disk | 8 GB | 20 GB+ (LVM / LUKS2 / container workloads) |
| Firmware | `x86_64`: BIOS or UEFI Secure Boot; `ARM64`: UEFI Secure Boot | UEFI Secure Boot (`shim-signed` + `gcd*.efi.signed` on Live ISO & installed target) |
| Network | **Not required** during installation (100% offline ISO) | Optional post-install for `apt` upgrades |

> **Smallest hardware tested:** a virtual machine with 512 MB of RAM and an 8 GB disk. For containers, use at least 1 GB of RAM.

> **UEFI Secure Boot:** Both the **Live installer ISO** (`shim-signed` + Debian-signed `gcdx64.efi.signed` / `gcdaa64.efi.signed`) and installed bare-metal / VPS targets support UEFI Secure Boot out of the box on `x86_64` and `ARM64`. *(Earlier `0.3.x` Live ISOs required Secure Boot disabled during installation only.)*

---

## 2. Download & Verify Integrity

Download the ISO for your architecture and `SHA256SUMS` from the [GitHub Releases](https://github.com/monkeyweb-orion/monknux-distro/releases/tag/v0.5.1) page, then verify the checksum before writing to media:

```bash
sha256sum -c --ignore-missing SHA256SUMS
```

Verify the detached GPG signature (`SHA256SUMS.asc`) with the official Monknux OS release signing key (fingerprint `670D 26E4 92BD 24E5 24A1 36C9 0D0B BE03 AF19 F5DB`), and optionally verify GitHub SLSA Build Provenance:

```bash
curl -fsSL https://monknux.monkey.eng.br/monknux-release.asc | gpg --import
gpg --verify SHA256SUMS.asc SHA256SUMS

# Optional: verify GitHub SLSA Build Provenance + SPDX SBOM attestation
gh attestation verify monknux-os-0.5.1-x86_64.iso --owner monkeyweb-orion
```

---

## 3. Create Bootable Media

### Linux (`dd`)
Replace `/dev/sdX` with your target USB drive (check with `lsblk` first):

```bash
sudo dd if=monknux-os-0.5.1-x86_64.iso of=/dev/sdX bs=4M status=progress oflag=sync
```

> Both `x86_64` (hybrid ISO) and `aarch64` ISOs can be written raw to USB drives, attached to BMC/IPMI virtual media (iDRAC, iLO, Supermicro), or mounted in hypervisors (Proxmox, QEMU/KVM, VMware, VirtualBox).

### Boot & Serial Console Support
- **`x86_64`**: Boots on both legacy BIOS and UEFI systems, with console output on VGA (`tty1`) and serial (`ttyS0`, 115200 baud).
- **`ARM64` (`aarch64`)**: Boots via UEFI (`AAVMF`/EDK2) with console output on `ttyAMA0` and `tty1`.
- **Installed systems with a screen** show the services there as they start, and LUKS asks for its passphrase there too. Login and kernel messages also work on the serial port. If you unlock the disk or read the services over the serial port (such as IPMI SOL), make it the main console again **before** you restart:
  ```bash
  sudo rm /etc/default/grub.d/zz-monknux-console.cfg
  sudo update-grub
  ```
  Without a screen, the installer already keeps the serial port as the main console.
- The Live ISO automatically launches the `monknux-install` TUI on boot. To drop directly into a root troubleshooting shell (for manual Btrfs or GRUB repair — see [RECOVERY.md](RECOVERY.md#4-bare-metal--severe-recovery-via-monknux-live-iso-rescue-shell)), select **Rescue Shell** in the GRUB menu (passes `monknux.shell=1`).
- **Live environment security note:** The Live ISO enables root autologin on the console and sets a temporary Live password (`root:monknux`) solely for troubleshooting; it is **never** copied to the installed system. Avoid booting the installer ISO on untrusted networks.

---

## 4. Interactive Installation (`monknux-install` TUI)

Navigate with `Tab` / `Shift+Tab`, arrow keys (`↑`/`↓`/`←`/`→`), `Space`/`Enter`, or mouse clicks. Press **`S`** at the review step (or any supported step) to export your selections to `/tmp/install.yaml` (mode `0600`) for reuse on future servers.

### Wizard Steps

1. **Language** *(4 languages, English default)*
   - `English (United States)` — `en_US.UTF-8` *(default)*
   - `Español (España)` — `es_ES.UTF-8`
   - `Português (Brasil)` — `pt_BR.UTF-8`
   - `Français (France)` — `fr_FR.UTF-8`
2. **Locality, Timezone & Debian Mirror**
   - Country/Region presets (`US`, `BR`, `PT`, `ES`, `FR`, `AR`, `MX`, `GB`, `DE`, `Global / UTC`) automatically suggest matching timezones, keyboard layouts, and regional Debian 13 (`trixie`) APT mirrors.
   - Toggle `contrib non-free` repositories (`main non-free-firmware` is always enabled).
3. **Keyboard Layout**
   - `us`, `us-intl`, `br-abnt2`, `pt`, `es`, `fr`, `de` — includes a **live console test box** that applies the selected keymap immediately.
4. **Network & Hostname**
   - Choose `DHCP` (via `systemd-networkd`) or `Static` IPv4/IPv6 CIDR, gateway, DNS servers, and optional search domain.
5. **Storage & Partitioning**
   - **Filesystems:** `ext4` (`noatime,errors=remount-ro`), `xfs` (`noatime`), or `btrfs` (`noatime,compress=zstd:3` with rollback-safe `@`, `@home`, `@var-log`, `@var-cache`, `@var-lib-docker`, and `@snapshots` subvolumes keeping `/var/lib/dpkg` on `@`; press **`b`** in the TUI or set the optional `btrfs:` block in `install.yaml` to customize subvolumes, compression level, or switch to flat Btrfs).
   - **6 Debian-style disk layouts:**
     - **Entire Disk** (`entire-disk`): Single root partition (+ EFI/BIOS boot partition).
     - **LVM** (`lvm`): Volume Group `monknux-vg` with customizable logical volumes (default `/` + `/var` with `nodev,nosuid`).
     - **Encrypted LUKS2 + LVM** (`luks-lvm`): Full-disk LUKS2 encryption with LVM on top of the encrypted container and a dedicated unencrypted `/boot`.
     - **Server Multi-Partition** (`server-multi`): Separate `/`, `/var` (`nodev,nosuid`), `/home` (`nodev,nosuid`), and `/tmp` (`nodev,nosuid,noexec`).
     - **Software RAID 1** (`raid1`): Mirrored `mdadm` array across two disks.
     - **Manual Partition Editor** (`manual`): Add, edit, and delete custom mountpoints, sizes (`0` = use remaining space), filesystems, and mount options.
   - **Swap:** `zram` *(default — compressed zstd swap up to `min(RAM/2, 2048 MiB)`)*, `swapfile`, or `none`.
   - **Kernel Profile:** `standard` (broad bare-metal driver support) or `cloud` (lean VM kernel). The installer suggests `cloud` only in a VM whose network cards it can drive. It has no driver for the Intel cards that VirtualBox (`e1000`) and VMware (`e1000e`) emulate by default: keep `standard`, or switch the VM to a virtio (VirtualBox) or `vmxnet3` (VMware) card.
6. **Administrator User & SSH**
   - Create the sudo-enabled admin user (password-prompted `ALL=(ALL:ALL) ALL` by default when a password is set; opt-in `sudo_nopasswd: true` checkbox/field, or automatic on SSH-key-only headless installs; see [SECURITY-ARCHITECTURE.md](SECURITY-ARCHITECTURE.md#admin-sudo-posture)).
   - Provide a password, a pre-hashed password (`password_hash`), and/or SSH public keys (literal keys, `.pub` file path, or `gh:<username>` to import public keys from GitHub when network access is available).
   - Optional checkbox: **Disable SSH password authentication** (when left unchecked and installing with password-only auth, `monknux-install` writes `/etc/ssh/sshd_config.d/50-monknux-password-auth.conf` so you are not locked out).
7. **Security & Container Modules (100% Offline)**
   - **Firewall (`fwbull` + `monknux-firewall`):** Choose `minimal`, `web`, `containers`, or `bastion`, plus optional extra TCP ports.
   - **Container Runtime:** `none`, `docker` (official Docker Engine), or `podman` (rootless + systemd Quadlets). Selecting Docker or Podman automatically switches the `fwbull` profile to `containers` so anti-bypass rules are active on first boot.
8. **Review & Install**
   - Confirms destructive disk changes, executes the offline installation from the ISO's embedded APT repository, installs GRUB (BIOS/UEFI + Secure Boot `shim-signed`), and reboots into the installed system.

---

## 5. Unattended / Automated Installation (`install.yaml`)

Monknux OS supports zero-touch bare-metal and VM provisioning via a single YAML manifest.

### Generate & Validate a Manifest (CI / GitOps)

From a cloned repo, CI pipeline, or inside the Live ISO (completely **rootless** — no `sudo` or disk access required):

```bash
# Generate a starter install.yaml
monknux-install --example-config > install.yaml

# Validate schema, storage layout, SSH keys, and catch unknown YAML keys
monknux-install --validate install.yaml

# Machine-readable JSON validation output for CI pipelines
monknux-install --validate install.yaml --json
```

### Three Ways to Trigger Unattended Mode

1. **Attached `MONKNUXCFG` Volume *(Recommended for VMs & USB automation)***
   Create a small FAT32/ext4 partition or ISO labeled **`MONKNUXCFG`** containing `install.yaml` at its root, and attach it alongside the Monknux OS ISO. On boot, the Live environment detects `/dev/disk/by-label/MONKNUXCFG`, mounts it read-only, runs `monknux-install --config ... --reboot`, and reboots automatically when complete.

   Example creating a config ISO with `xorriso`:
   ```bash
   mkdir -p /tmp/cfg-iso
   cp install.yaml /tmp/cfg-iso/install.yaml
   xorriso -as mkisofs -o monknux-cfg.iso -volid MONKNUXCFG /tmp/cfg-iso
   ```

2. **Kernel Command Line (`monknux.config=<path>`)**
   Pass `monknux.config=/path/to/install.yaml` on the GRUB kernel command line (useful for PXE/iPXE or QEMU `-append`).

3. **Manual Invocation from the Live Shell**
   ```bash
   monknux-install --config /path/to/install.yaml --reboot
   ```

---

## 6. Complete `install.yaml` Schema Reference

The `install.yaml` manifest adheres to the frozen Draft 2020-12 JSON Schema in [`schemas/v1/install-config.schema.json`](../schemas/v1/install-config.schema.json) (also published at `https://monknux.monkey.eng.br/schemas/v1/install-config.schema.json`). Unknown fields are rejected (`deny_unknown_fields`).

### Recommended Production Example (LVM + SSH Key + `password_hash` + Docker)

```yaml
language: en-us                  # en-us | es-es | pt-br | fr-fr
locality: us                     # us | br | pt | es | fr | ar | mx | gb | de | global
keyboard: us                     # us | us-intl | br-abnt2 | pt | es | fr | de
debian_mirror: http://deb.debian.org/debian
enable_nonfree: true             # true = main contrib non-free non-free-firmware

disk: /dev/vda                   # Target block device (/dev/sda, /dev/nvme0n1, /dev/vda)
filesystem: ext4                 # ext4 | xfs | btrfs

# Optional: customize Btrfs subvolumes & compression (defaults keep /var/lib/dpkg in @:
#   @, @home, @var-log, @var-cache, @var-lib-docker, @snapshots + zstd:3)
# btrfs:
#   subvolumes_enabled: true     # false = flat Btrfs without subvolumes
#   compress: zstd:3             # zstd[:1-15] | zlib[:1-9] | lzo | none
#   subvolumes:                  # omit to use automatic Monknux defaults
#     - name: "@"
#       mountpoint: "/"
#     - name: "@home"
#       mountpoint: "/home"
#     - name: "@var-log"
#       mountpoint: "/var/log"
#       extra_mount_opts: noexec,nosuid
#     - name: "@var-cache"
#       mountpoint: "/var/cache"
#     - name: "@var-lib-docker"
#       mountpoint: "/var/lib/docker"
#     - name: "@snapshots"
#       mountpoint: "/.snapshots"

storage:
  layout: lvm                    # entire-disk | lvm | luks-lvm | server-multi | raid1 | manual
  vg_name: monknux-vg
  volumes:
    - mountpoint: /
      size_gb: 0                 # 0 = allocate remaining free space
      filesystem: ext4
    - mountpoint: /var
      size_gb: 8
      filesystem: ext4
      extra_mount_opts: nodev,nosuid

swap: zram                       # zram | none | { swapfile: { size_mb: 2048 } }
kernel: standard                 # standard | cloud
hostname: prod-node-01
timezone: UTC

network:
  mode: static                   # dhcp | static
  interface: ens3
  address: 192.168.10.20/24
  gateway: 192.168.10.1
  dns:
    - 1.1.1.1
    - 9.9.9.9
  search_domain: corp.internal

user:
  username: admin
  # Prefer password_hash (generated via `mkpasswd -m yescrypt`) over plaintext `password`
  password_hash: "$y$j9T$..."
  ssh_authorized_keys:
    - "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIExampleKey admin@workstation"
  disable_password_ssh: true
  sudo_nopasswd: false           # optional; auto-enabled when no password/password_hash is set

modules:
  firewall: true
  fwbull_profile: containers     # minimal | web | containers | bastion
  fwbull_extra_tcp_ports:
    - 8080
  container_runtime: docker      # none | docker | podman
```

### Generating a Secure `password_hash`

Avoid storing plaintext passwords in GitOps repos. Generate a `yescrypt` hash with `whois`:

```bash
mkpasswd -m yescrypt
```

Paste the resulting `$y$...` string into `user.password_hash` (single-quoted in YAML so `$` is not expanded).

### Storage Layout Variants

<details>
<summary><strong>Entire Disk (<code>entire-disk</code>)</strong></summary>

```yaml
storage:
  layout: entire-disk
```
</details>

<details>
<summary><strong>Encrypted LUKS2 + LVM (<code>luks-lvm</code>)</strong></summary>

```yaml
storage:
  layout: luks-lvm
  passphrase: "change-me-strong-passphrase"
  vg_name: monknux-vg
  volumes:
    - mountpoint: /
      size_gb: 0
      filesystem: ext4
    - mountpoint: /var
      size_gb: 6
      filesystem: ext4
      extra_mount_opts: nodev,nosuid
```
</details>

<details>
<summary><strong>Software RAID 1 (<code>raid1</code>)</strong></summary>

```yaml
disk: /dev/sda
storage:
  layout: raid1
  secondary_disk: /dev/sdb
```
</details>

<details>
<summary><strong>Server Multi-Partition / Manual (<code>server-multi</code> / <code>manual</code>)</strong></summary>

```yaml
storage:
  layout: server-multi
  partitions:
    - mountpoint: /
      size_gb: 0
      filesystem: ext4
    - mountpoint: /var
      size_gb: 8
      filesystem: ext4
      extra_mount_opts: nodev,nosuid
    - mountpoint: /home
      size_gb: 4
      filesystem: ext4
      extra_mount_opts: nodev,nosuid
    - mountpoint: /tmp
      size_gb: 2
      filesystem: ext4
      extra_mount_opts: nodev,nosuid,noexec
```
</details>

### Network Variants

```yaml
# Auto DHCP on default interface
network:
  mode: dhcp

# DHCP pinned to a specific interface
network:
  mode: dhcp
  interface: enp1s0
```

---

## 7. First Boot Verification

After rebooting into the newly installed system, verify system status and security posture:

```bash
monknuxctl status
sudo monknuxctl doctor
```

See [MONKNUXCTL.md](MONKNUXCTL.md) for day-2 firewall, container, snapshot, and backup management, and [RECOVERY.md](RECOVERY.md) for GRUB Btrfs snapshot recovery procedures.
