# System Recovery & Rollback Guide

This guide covers step-by-step recovery procedures for **Monknux OS** servers when a kernel, package upgrade, firewall change, or filesystem mistake prevents normal operation.

---

## 1. Booting a Btrfs Snapshot from GRUB (When the System Will Not Boot)

On Btrfs installations, Monknux OS automatically creates read-only pre-APT snapshots (`/.snapshots/<ID>`) before package transactions and updates `/boot/grub/grub.cfg` via `/etc/grub.d/41_monknux_snapshots`.

### Step-by-Step Recovery
1. **Open the server console** (VGA, BMC/IPMI KVM, Proxmox/libvirt console, or serial console `ttyS0` / `ttyAMA0`) and reboot the machine.
2. At the GRUB boot menu (3-second timeout on Live ISO, 2-second timeout on installed hosts; press `Esc` or `↓` to pause), select:
   ```text
   Monknux OS Snapshots (Recovery)
   ```
3. Choose the latest known-good snapshot (for example, the pre-APT snapshot created right before the failed upgrade):
   ```text
   Monknux OS Snapshot: 20261226-160512-apt (apt, 2026-12-26T16:05:12Z)
   ```
4. The kernel boots into that snapshot in **read-only recovery mode** (`ro rootflags=subvol=@snapshots/<ID>`). High-churn subvolumes (`@home`, `@var-log`, `@var-cache`, `@snapshots`) and tmpfs (`/run`, `/tmp`) mount normally so you can log in and inspect the system.
5. **Inspect what went wrong** on the previous failed boot:
   ```bash
   journalctl -b -1 -p err
   monknuxctl snapshot list
   ```
   `monknuxctl snapshot list` automatically detects that you are booted from a GRUB recovery snapshot and displays the exact rollback command.
6. **Promote the working snapshot permanently as `@` and reboot:**
   ```bash
   sudo monknuxctl snapshot rollback 20261226-160512-apt
   sudo reboot
   ```
   - `monknuxctl snapshot rollback` detects that you booted from `@snapshots/<ID>`, preserves the broken `@` as `<timestamp>-pre-rollback` for post-mortem inspection, clones `<ID>` into a writable `@`, and leaves GRUB ready to boot `@` normally on the next reboot.
7. **Verify after reboot:**
   ```bash
   monknuxctl status
   sudo monknuxctl doctor
   dpkg --audit
   ```
   Once satisfied, refresh GRUB entries and optionally remove the broken `pre-rollback` snapshot:
   ```bash
   sudo monknuxctl snapshot refresh-grub
   sudo monknuxctl snapshot delete <timestamp>-pre-rollback
   ```

> **Separate `/boot` partition (LVM / LUKS2+LVM):** When `/boot` is outside `@`, kernels in `/boot` are not snapshotted with `@`. `/etc/grub.d/41_monknux_snapshots` matches the kernel recorded in snapshot metadata if still present in `/boot`, or falls back to the newest kernel in `/boot`. Confirm `uname -r` matches a kernel under `/lib/modules/` inside the snapshot; if you rolled back across a kernel removal, pass `--force` to `monknuxctl snapshot rollback` and reinstall/update initramfs after booting.

---

## 2. Rolling Back When the System Still Boots

If SSH or console access still works after a bad package upgrade:

```bash
# 1. List snapshots (newest first)
monknuxctl snapshot list

# 2. Roll back '@' atomically (preserves current '@' as *-pre-rollback)
sudo monknuxctl snapshot rollback <SNAPSHOT_ID>

# 3. Reboot into the restored root
sudo reboot
```

To manually regenerate GRUB snapshot boot entries at any time:
```bash
sudo monknuxctl snapshot refresh-grub
```

---

## 3. Recovering from a Firewall (`fwbull`) or SSH Lockout

### Prevention (Before Changing Rules)
Always use the built-in anti-lockout watchdog when applying profiles or container modules remotely:
```bash
sudo monknuxctl fw profile bastion --confirm 60
sudo monknuxctl module enable docker --confirm 60
```
If you lose access before confirming, wait for the timer or restart the server: both restore the previous configuration.

### Recovery via Console / BMC / KVM
1. Log in on the local/serial console and validate `/etc/fwbull/fwbull.toml`:
   ```bash
   sudo /usr/sbin/fwbull dry-run
   ```
2. Reset to a safe profile (`minimal` opens TCP `22` inbound and keeps your outbound rules; if those are the problem, set `filter_outbound = false` in `/etc/fwbull/fwbull.toml` first) or restore your backup archive:
   ```bash
   sudo monknuxctl fw profile minimal
   # Or restore from an exported backup:
   sudo monknuxctl config restore /root/edge-node-01.tar.gz --reload
   ```
3. Verify SSH and firewall health:
   ```bash
   sudo sshd -t
   sudo systemctl status ssh fwbull.service
   sudo nft list table inet fwbull
   sudo monknuxctl doctor
   ```

---

## 4. Bare-Metal / Severe Recovery via Monknux Live ISO (`Rescue Shell`)

Use this procedure if GRUB itself was damaged or the system cannot reach the GRUB snapshot menu:

1. Boot the **Monknux OS Offline ISO** (`x86_64` or `aarch64`) and choose **Rescue Shell** (boots with `monknux.shell=1`, skipping the installer TUI).
2. Identify the root Btrfs partition (e.g. `/dev/vda3` or `/dev/nvme0n1p3`) and EFI System Partition:
   ```bash
   lsblk -f
   ```
3. **Manual Btrfs `@` rollback from Rescue Shell:**
   ```bash
   mkdir -p /mnt/top
   mount -t btrfs -o subvolid=5 /dev/vda3 /mnt/top
   ls -la /mnt/top/@snapshots

   # Preserve broken '@' and clone a known-good snapshot into '@'
   mv /mnt/top/@ /mnt/top/@snapshots/manual-broken-$(date -u +%Y%m%d-%H%M%S)
   btrfs subvolume snapshot /mnt/top/@snapshots/<GOOD_SNAPSHOT_ID> /mnt/top/@
   sync
   umount /mnt/top
   reboot
   ```
4. **Reinstall GRUB (UEFI `x86_64` example — use `arm64-efi` on ARM64):**
   ```bash
   mkdir -p /mnt/target
   mount -t btrfs -o subvol=@ /dev/vda3 /mnt/target
   mount /dev/vda2 /mnt/target/boot/efi
   for fs in dev dev/pts proc sys run; do mount --bind "/$fs" "/mnt/target/$fs"; done

   chroot /mnt/target grub-install --target=x86_64-efi --efi-directory=/boot/efi --bootloader-id=debian --force-extra-removable --recheck
   chroot /mnt/target update-grub

   for fs in run sys proc dev/pts dev boot/efi ""; do umount -lf "/mnt/target${fs:+/$fs}"; done
   reboot
   ```
