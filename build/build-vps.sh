#!/usr/bin/env bash
set -euo pipefail

# Build a bootable Monknux OS VPS disk image (.qcow2 and optional .raw)
# with hybrid GPT BIOS (SeaBIOS) + UEFI (OVMF) GRUB boot.
# Usage: build-vps.sh <flavor: base|secure|docker|podman> [disk_size_gb]

FLAVOR="${1:-base}"
DISK_SIZE_GB="${2:-3}"
PROFILE="vps-${FLAVOR}"
ROOT_DIR="${ROOT_DIR:-/work}"
# shellcheck source=build/arch-env.sh
source "${ROOT_DIR}/build/arch-env.sh"
check_cross_emulation

DISTRO_VERSION="$(tr -d '[:space:]' < "${ROOT_DIR}/VERSION")"
ROOTFS_TAR="${ROOT_DIR}/out/rootfs/rootfs-${PROFILE}-${IMG_ARCH}.tar.zst"
OUT_DIR="${ROOT_DIR}/out/vps"
KEEP_RAW="${KEEP_RAW:-0}"
EMIT_RAW_ZST="${EMIT_RAW_ZST:-0}"

mkdir -p "$OUT_DIR"

if [ ! -f "$ROOTFS_TAR" ] || [ "${REBUILD_ROOTFS:-0}" = "1" ]; then
    ARCH="${DEB_ARCH}" bash "${ROOT_DIR}/build/build-rootfs.sh" "$PROFILE"
fi

RAW_IMG="${OUT_DIR}/monknux-os-${DISTRO_VERSION}-vps-${FLAVOR}-${IMG_ARCH}.raw"
QCOW2_IMG="${OUT_DIR}/monknux-os-${DISTRO_VERSION}-vps-${FLAVOR}-${IMG_ARCH}.qcow2"
MNT_DIR=$(mktemp -d)
LOOP_DEV=""
CREATED_NODES=()

cleanup() {
    set +e
    for sub in dev/pts dev proc sys run boot/efi ""; do
        local target="${MNT_DIR}${sub:+/$sub}"
        if mountpoint -q "$target"; then
            umount -lf "$target"
        fi
    done
    if [ -n "$LOOP_DEV" ]; then
        losetup -d "$LOOP_DEV" 2>/dev/null || true
    fi
    for node in "${CREATED_NODES[@]}"; do
        rm -f "$node" 2>/dev/null || true
    done
    rm -rf "$MNT_DIR"
}
trap cleanup EXIT

echo "==> Creating ${DISK_SIZE_GB}G sparse raw image: ${RAW_IMG}"
rm -f "$RAW_IMG" "$QCOW2_IMG"
truncate -s "${DISK_SIZE_GB}G" "$RAW_IMG"

if [ "$DEB_ARCH" = "amd64" ]; then
    echo "==> Partitioning GPT amd64 (p1: BIOS boot 1M, p2: EFI 256M, p3: root ext4)"
    sgdisk --zap-all "$RAW_IMG" >/dev/null
    sgdisk \
        -n 1:2048:+1M    -t 1:ef02 -c 1:"BIOS boot" \
        -n 2:0:+256M     -t 2:ef00 -c 2:"EFI System" \
        -n 3:0:0         -t 3:8300 -c 3:"Monknux Root" \
        "$RAW_IMG" >/dev/null
    EFI_PART_NUM=2
    ROOT_PART_NUM=3
else
    echo "==> Partitioning GPT arm64 (p1: EFI 256M, p2: root ext4)"
    sgdisk --zap-all "$RAW_IMG" >/dev/null
    sgdisk \
        -n 1:2048:+256M  -t 1:ef00 -c 1:"EFI System" \
        -n 2:0:0         -t 2:8300 -c 2:"Monknux Root" \
        "$RAW_IMG" >/dev/null
    EFI_PART_NUM=1
    ROOT_PART_NUM=2
fi

[ -c /dev/loop-control ] || mknod -m 0660 /dev/loop-control c 10 237
LOOP_DEV=""
for _ in 1 2 3 4 5; do
    CANDIDATE=$(losetup --find)
    LOOP_MINOR="${CANDIDATE#/dev/loop}"
    if [ ! -b "$CANDIDATE" ]; then
        mknod -m 0660 "$CANDIDATE" b 7 "$LOOP_MINOR"
        CREATED_NODES+=("$CANDIDATE")
    fi
    if losetup --partscan "$CANDIDATE" "$RAW_IMG"; then
        LOOP_DEV="$CANDIDATE"
        break
    fi
done
if [ -z "$LOOP_DEV" ]; then
    echo "ERROR: Failed to attach loop device for ${RAW_IMG}" >&2
    exit 1
fi
LOOP_NAME=$(basename "$LOOP_DEV")
partprobe "$LOOP_DEV" 2>/dev/null || partx -u "$LOOP_DEV" 2>/dev/null || true

for part in /sys/block/"${LOOP_NAME}"/"${LOOP_NAME}"p*; do
    [ -e "${part}/dev" ] || continue
    PNAME=$(basename "$part")
    IFS=: read -r MAJ MIN < "${part}/dev"
    if [ ! -b "/dev/${PNAME}" ]; then
        mknod "/dev/${PNAME}" b "$MAJ" "$MIN"
        CREATED_NODES+=("/dev/${PNAME}")
    fi
done

EFI_PART="${LOOP_DEV}p${EFI_PART_NUM}"
ROOT_PART="${LOOP_DEV}p${ROOT_PART_NUM}"

echo "==> Formatting filesystems (${EFI_PART} FAT32, ${ROOT_PART} ext4)"
mkfs.vfat -F 32 -n MONKNUXEFI "$EFI_PART" >/dev/null
mkfs.ext4 -F -L MONKNUXROOT "$ROOT_PART" >/dev/null

EFI_UUID=$(blkid -s UUID -o value "$EFI_PART")
ROOT_UUID=$(blkid -s UUID -o value "$ROOT_PART")

echo "==> Mounting and extracting rootfs (${ROOTFS_TAR})"
mount "$ROOT_PART" "$MNT_DIR"
mkdir -p "${MNT_DIR}/boot/efi"
mount "$EFI_PART" "${MNT_DIR}/boot/efi"

zstd -dc "$ROOTFS_TAR" | tar --numeric-owner --xattrs --acls -C "$MNT_DIR" -xf -

echo "==> Writing /etc/fstab"
cat > "${MNT_DIR}/etc/fstab" <<EOF
UUID=${ROOT_UUID}  /          ext4  defaults,noatime,errors=remount-ro  0 1
UUID=${EFI_UUID}   /boot/efi  vfat  umask=0077                          0 2
EOF

echo "==> Mounting virtual filesystems for GRUB and initramfs"
mount --bind /dev "${MNT_DIR}/dev"
mount --bind /dev/pts "${MNT_DIR}/dev/pts"
mount -t proc proc "${MNT_DIR}/proc"
mount -t sysfs sysfs "${MNT_DIR}/sys"
mount -t tmpfs tmpfs "${MNT_DIR}/run"

if [ "$DEB_ARCH" = "amd64" ]; then
    echo "==> Enabling grub-cloud-amd64 & installing GRUB (BIOS i386-pc + UEFI ${GRUB_EFI_TARGET} removable)"
    # Debian's grub-cloud-amd64 postinst/triggers skip GRUB installation unless /etc/grub.d/enable_cloud exists
    # (it hardcodes --no-nvram --uefi-secure-boot --force-extra-removable and does not read debconf).
    touch "${MNT_DIR}/etc/grub.d/enable_cloud"
    chroot "$MNT_DIR" grub-install \
        --target=i386-pc \
        --recheck \
        --force \
        "$LOOP_DEV"
else
    echo "==> Pre-seeding GRUB debconf & installing GRUB (UEFI ${GRUB_EFI_TARGET} removable)"
    cat <<'EOF' | chroot "$MNT_DIR" debconf-set-selections
grub-efi-arm64 grub2/force_efi_extra_removable boolean true
grub-efi-arm64 grub2/update_nvram boolean false
EOF
fi

chroot "$MNT_DIR" grub-install \
    --target="${GRUB_EFI_TARGET}" \
    --efi-directory=/boot/efi \
    --bootloader-id=debian \
    --force-extra-removable \
    --no-nvram \
    --recheck

echo "==> Regenerating initramfs and GRUB config"
mkdir -p "${MNT_DIR}/dev/disk/by-uuid"
ln -sf "${ROOT_PART}" "${MNT_DIR}/dev/disk/by-uuid/${ROOT_UUID}"
chroot "$MNT_DIR" update-initramfs -u -k all
chroot "$MNT_DIR" update-grub
sed -i "s|root=${ROOT_PART}|root=UUID=${ROOT_UUID}|g" "${MNT_DIR}/boot/grub/grub.cfg"
grep -q "root=UUID=${ROOT_UUID}" "${MNT_DIR}/boot/grub/grub.cfg" || {
    echo "ERROR: grub.cfg does not reference root=UUID=${ROOT_UUID}" >&2
    exit 1
}

echo "==> Zero-filling free space before conversion"
dd if=/dev/zero of="${MNT_DIR}/.zerofill" bs=4M status=none 2>/dev/null || true
rm -f "${MNT_DIR}/.zerofill"
sync

echo "==> Unmounting and converting to compressed qcow2"
cleanup
trap - EXIT

qemu-img convert -f raw -O qcow2 -c "$RAW_IMG" "$QCOW2_IMG"
if [ "$EMIT_RAW_ZST" = "1" ]; then
    zstd -f -T0 -9 "$RAW_IMG" -o "${RAW_IMG}.zst"
    ls -lh "${RAW_IMG}.zst"
fi
if [ "$KEEP_RAW" != "1" ]; then
    rm -f "$RAW_IMG"
fi

echo "==> Built VPS image:"
ls -lh "$QCOW2_IMG"
