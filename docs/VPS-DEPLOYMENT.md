# VPS & Cloud Deployment Guide (`x86_64` & `ARM64`)

Monknux OS ships **four ready-to-boot cloud images** for both **`x86_64` (`amd64`)** and **`ARM64` (`aarch64`)** architectures. Every image includes `cloud-init`, `growpart` (automatic root filesystem expansion), `qemu-guest-agent`, compressed `zram` swap, and UEFI Secure Boot (`shim-signed`).

---

## 1. Choosing a VPS Flavor

| Flavor | Filename (`{arch}` = `x86_64` or `aarch64`) | Included Stack | Best For |
|---|---|---|---|
| **Base** | `monknux-os-0.5.0-vps-base-{arch}.qcow2` | Debian 13 minimal, `cloud-init`, `growpart`, `qemu-guest-agent`, ZRAM, `monknuxctl` *(no firewall, SSH hardening, or auto-upgrades)* | Private subnets & custom Ansible/Packer golden images *(use **Secure** for public VPS)* |
| **Secure** | `monknux-os-0.5.0-vps-secure-{arch}.qcow2` | Base + **`fwbull`** (`nftables` + LFD + portscan + `fwbulltop`) + SSH/`sysctl` hardening + AppArmor + `unattended-upgrades` | Internet-facing VPS, edge nodes, and bastion hosts |
| **Docker** | `monknux-os-0.5.0-vps-docker-{arch}.qcow2` | Secure + official **Docker Engine** (`live-restore`, log rotation) + `fwbull` `containers` anti-bypass profile | Docker Compose & production container hosts |
| **Podman** | `monknux-os-0.5.0-vps-podman-{arch}.qcow2` | Secure + **Podman** (rootless + systemd Quadlets) + `fwbull` `containers` profile | Daemonless / rootless OCI workloads |

> **Smallest hardware tested:** a virtual machine with 512 MB of RAM and an 8 GB disk. For containers, use at least 1 GB of RAM.

### Architecture & Boot Details

| Architecture | Firmware | Serial Console | Cloud Providers / Hypervisors |
|---|---|---|---|
| `x86_64` | Hybrid BIOS + UEFI (Secure Boot `shim-signed`) | `ttyS0` (115200) | Proxmox, KVM/QEMU, OpenStack, Hetzner Cloud, Vultr, DigitalOcean, Linode |
| `aarch64` (ARM64) | UEFI (Secure Boot `shim-signed`) | `ttyAMA0` | Hetzner CAX, AWS Graviton, Oracle Cloud Ampere, Scaleway, Raspberry Pi / ARM KVM |

> **Need `.raw.zst` instead of `.qcow2`?** Build locally with `EMIT_RAW_ZST=1` (see [BUILDING.md](BUILDING.md#optional-build-flags)) or convert any `.qcow2` via `qemu-img convert -f qcow2 -O raw image.qcow2 image.raw`.

---

## 2. Verify Downloaded Images

Always verify checksums against `SHA256SUMS` from the [GitHub Release](https://github.com/monkeyweb-orion/monknux-distro/releases/tag/v0.5.0):

```bash
sha256sum -c --ignore-missing SHA256SUMS

# For signed releases with SHA256SUMS.asc (fingerprint: 670D 26E4 92BD 24E5 24A1 36C9 0D0B BE03 AF19 F5DB):
curl -fsSL https://monknux.monkey.eng.br/monknux-release.asc | gpg --import
gpg --verify SHA256SUMS.asc SHA256SUMS

# Optional: verify GitHub SLSA Build Provenance + SPDX SBOM attestation
gh attestation verify monknux-os-0.5.0-vps-secure-x86_64.qcow2 --owner monkeyweb-orion
```

---

## 3. Cloud-Init Configuration (`user-data`)

Monknux OS VPS images rely on `cloud-init` (`ConfigDrive`, `NoCloud`, `OpenStack`, `Hetzner`, `DigitalOcean`, `EC2`, etc. — with `ConfigDrive` prioritized ahead of `NoCloud` for DigitalOcean custom-image compatibility) for first-boot user creation, SSH keys, hostname, and networking.

### Minimal `user-data` Example

```yaml
#cloud-config
hostname: edge-node-01
manage_etc_hosts: true
timezone: UTC

users:
  - name: admin
    groups: [sudo]
    shell: /bin/bash
    sudo: ALL=(ALL) NOPASSWD:ALL
    ssh_authorized_keys:
      - ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIExampleKey admin@workstation

package_update: false
runcmd:
  - [monknuxctl, status]
```

> **Security note on `secure`/`docker`/`podman` flavors:** `monknux-firewall` enforces key-only SSH (`PasswordAuthentication no`, `PermitRootLogin prohibit-password`). Always provide at least one SSH public key in `cloud-init` so you can log in immediately after boot.

---

## 4. Deploy on Proxmox VE

The example below creates a reusable **Cloud-Init VM Template** (ID `9000`) on Proxmox VE using `monknux-os-0.5.0-vps-secure-x86_64.qcow2`:

```bash
VMID=9000
STORAGE=local-lvm
IMAGE=monknux-os-0.5.0-vps-secure-x86_64.qcow2

# 1. Create VM (Q35 + UEFI/OVMF + VirtIO SCSI + Serial console + Guest Agent)
qm create $VMID \
  --name monknux-0.5.0-secure \
  --memory 2048 --cores 2 --cpu host \
  --machine q35 --bios ovmf \
  --efidisk0 ${STORAGE}:1,efitype=4m,pre-enrolled-keys=1 \
  --net0 virtio,bridge=vmbr0 \
  --scsihw virtio-scsi-single \
  --serial0 socket --vga serial0 \
  --agent enabled=1

# 2. Import the .qcow2 disk and attach it
qm importdisk $VMID "$IMAGE" "$STORAGE"
qm set $VMID --scsi0 ${STORAGE}:vm-${VMID}-disk-0,discard=on,ssd=1
qm set $VMID --boot order=scsi0

# 3. Attach Cloud-Init drive and convert to template
qm set $VMID --ide2 ${STORAGE}:cloudinit
qm template $VMID
```

### Clone & Launch a VM from the Template

```bash
qm clone 9000 101 --name app-server-01 --full
qm resize 101 scsi0 +20G
qm set 101 --ciuser admin --sshkeys ~/.ssh/id_ed25519.pub --ipconfig0 ip=dhcp
qm start 101
```

On first boot, `growpart` automatically expands the root filesystem to fill the resized disk, and `qemu-guest-agent` reports the VM's IP directly in the Proxmox UI.

---

## 5. Deploy on KVM / `libvirt` (`virt-install`)

### `x86_64` Host

```bash
# Resize copy of base image to 20 GB
cp monknux-os-0.5.0-vps-docker-x86_64.qcow2 /var/lib/libvirt/images/monknux-docker.qcow2
qemu-img resize /var/lib/libvirt/images/monknux-docker.qcow2 20G

# Provision with cloud-init (requires virt-install >= 3.2; use --os-variant debian13 if supported by your host's osinfo-db)
virt-install \
  --name monknux-docker \
  --memory 2048 --vcpus 2 \
  --os-variant debian12 \
  --disk path=/var/lib/libvirt/images/monknux-docker.qcow2,bus=virtio \
  --network network=default,model=virtio \
  --cloud-init user-data=./user-data \
  --graphics none \
  --boot uefi \
  --import
```

### `ARM64` (`aarch64`) Host

```bash
cp monknux-os-0.5.0-vps-secure-aarch64.qcow2 /var/lib/libvirt/images/monknux-arm64.qcow2
qemu-img resize /var/lib/libvirt/images/monknux-arm64.qcow2 20G

virt-install \
  --name monknux-arm64 \
  --arch aarch64 --machine virt \
  --memory 2048 --vcpus 2 \
  --os-variant debian12 \
  --disk path=/var/lib/libvirt/images/monknux-arm64.qcow2,bus=virtio \
  --network network=default,model=virtio \
  --cloud-init user-data=./user-data \
  --graphics none \
  --boot uefi \
  --import
```

---

## 6. Local Quick Test with QEMU

If you cloned this repository, use the bundled helper script (automatically generates a `NoCloud` seed ISO and detects `x86_64` vs `aarch64` UEFI firmware):

```bash
# x86_64
tests/run-qemu.sh --image out/vps/monknux-os-0.5.0-vps-secure-x86_64.qcow2 --mode uefi --ssh-port 2222

# ARM64 (aarch64)
tests/run-qemu.sh --image out/vps/monknux-os-0.5.0-vps-secure-aarch64.qcow2 --ssh-port 2222
```

---

## 7. Cloud Providers (DigitalOcean, OpenStack, Hetzner, Oracle Cloud, AWS)

For the full provider status table and automated 24-hour verification script (`tests/verify-provider.sh`), see [PROVIDER-COMPATIBILITY.md](PROVIDER-COMPATIBILITY.md).

### DigitalOcean (Custom Images)
Monknux OS prioritizes `ConfigDrive` ahead of `NoCloud` in `cloud-init` and allows outbound UDP port `67` in `fwbull` so unicast DHCP renewals never drop on DigitalOcean Droplets:

1. In DigitalOcean **Backups & Snapshots → Custom Images → Import via URL**, paste the direct `.qcow2` release URL (e.g. `https://github.com/monkeyweb-orion/monknux-distro/releases/download/v0.5.0/monknux-os-0.5.0-vps-secure-x86_64.qcow2`), select **Distribution: Debian**, and choose your region.
2. Create a Droplet from the imported image and attach your SSH key (remember `vps-secure` disables password SSH).
3. Verify networking, `cloud-init`, and `fwbull` with `sudo monknuxctl doctor` (or `sudo bash tests/verify-provider.sh --provider "DigitalOcean"`).

### OpenStack (Glance)
```bash
openstack image create "Monknux OS 0.5.0 Secure (x86_64)" \
  --file monknux-os-0.5.0-vps-secure-x86_64.qcow2 \
  --disk-format qcow2 --container-format bare \
  --property hw_firmware_type=uefi \
  --property hw_qemu_guest_agent=yes \
  --public
```

### Hetzner Cloud / Rescue Mode Raw Flash
On providers without custom image upload APIs, convert to `.raw.zst` (or build with `EMIT_RAW_ZST=1`), boot the server in Rescue Mode, and stream directly to disk:

```bash
zstdcat monknux-os-0.5.0-vps-secure-x86_64.raw.zst | dd of=/dev/sda bs=4M status=progress oflag=sync
reboot
```

> When flashing raw images without a cloud metadata service, inject SSH keys via a mounted root partition (`/home/admin/.ssh/authorized_keys` or `/root/.ssh/authorized_keys`) or prefer the [Offline ISO Installer](INSTALLATION.md).

---

## 8. Post-Boot Verification & Day-2 Operations

Once logged in via SSH, you will see the dynamic Monknux OS MOTD showing system load, memory, disk, `fwbull` status, and any failed services or pending reboots.

Run the built-in health & security audit:

```bash
monknuxctl status
sudo monknuxctl doctor
```

Next steps:
- Configure firewall profiles & ports: [MONKNUXCTL.md](MONKNUXCTL.md#3-firewall-management-monknuxctl-fw)
- Upgrade a `secure` VPS to `docker` or `podman` later: `sudo monknuxctl module enable docker`
- Export a backup of all server configs: `sudo monknuxctl config export /root/server-backup.tar.gz`
