#!/usr/bin/env bash
set -euo pipefail

# End-to-end 100% OFFLINE installation test of monknux-os-<VERSION>-x86_64.iso in QEMU/KVM.
# Usage: tests/test-iso-offline.sh [iso-path] [uefi|bios] [none|docker|podman]

DISTRO_VERSION="$(tr -d '[:space:]' < VERSION)"
ISO="${1:-out/iso/monknux-os-${DISTRO_VERSION}-x86_64.iso}"
MODE="${2:-uefi}"
RUNTIME="${3:-none}"

if [ ! -f "$ISO" ]; then
    echo "ERROR: ISO not found: ${ISO}" >&2
    exit 1
fi

mkdir -p "${PWD}/tests/tmp"
TMP_DIR=$(mktemp -d "${PWD}/tests/tmp/iso-offline-XXXXXX")
QEMU_PID=""

cleanup() {
    set +e
    if [ -n "$QEMU_PID" ] && kill -0 "$QEMU_PID" 2>/dev/null; then
        kill "$QEMU_PID" 2>/dev/null || true
        wait "$QEMU_PID" 2>/dev/null || true
    fi
    rm -rf "$TMP_DIR"
}
trap cleanup EXIT

ssh-keygen -t ed25519 -N "" -f "${TMP_DIR}/id_ed25519" -C "monknux-iso-test" >/dev/null
PUB_KEY=$(cat "${TMP_DIR}/id_ed25519.pub")

mkdir -p "${TMP_DIR}/cfg"
cat > "${TMP_DIR}/cfg/install.yaml" <<EOF
language: fr-fr
locality: fr
keyboard: fr
debian_mirror: http://deb.debian.org/debian
enable_nonfree: true
disk: /dev/vda
filesystem: ext4
storage:
  layout: lvm
  vg_name: monknux-vg
  volumes:
    - mountpoint: /
      size_gb: 0
      filesystem: ext4
    - mountpoint: /var
      size_gb: 2
      filesystem: ext4
      extra_mount_opts: nodev,nosuid
swap: zram
kernel: standard
hostname: monknux-offline-test
timezone: Europe/Paris
network:
  mode: dhcp
user:
  username: monknux
  password: null
  ssh_authorized_keys:
    - "${PUB_KEY}"
  disable_password_ssh: true
modules:
  firewall: true
  fwbull_profile: containers
  fwbull_extra_tcp_ports:
    - 8080
  container_runtime: ${RUNTIME}
EOF

xorriso -as mkisofs \
    -quiet \
    -output "${TMP_DIR}/monknuxcfg.iso" \
    -volid MONKNUXCFG \
    -joliet -rock \
    "${TMP_DIR}/cfg"

TARGET_DISK="${TMP_DIR}/target.qcow2"
qemu-img create -f qcow2 "$TARGET_DISK" 8G >/dev/null

OVMF_CODE="/usr/share/OVMF/OVMF_CODE_4M.fd"
OVMF_VARS_SRC="/usr/share/OVMF/OVMF_VARS_4M.fd"
if [ ! -f "$OVMF_CODE" ]; then
    OVMF_CODE="/usr/share/OVMF/OVMF_CODE.fd"
    OVMF_VARS_SRC="/usr/share/OVMF/OVMF_VARS.fd"
fi

echo "============================================================"
echo "==> Phase A: 100% OFFLINE install (-nic none) mode=${MODE}, runtime=${RUNTIME}"
echo "============================================================"

INSTALL_LOG="${TMP_DIR}/install-serial.log"
QEMU_BASE=(-machine q35 -m 2048 -smp 2 -nographic -monitor none)
INSTALL_MAX_ITERS=180
BOOT_MAX_ITERS=60
if [ -r /dev/kvm ] && [ -w /dev/kvm ] && timeout 2 qemu-system-x86_64 -enable-kvm -machine none -display none -S -qmp stdio </dev/null >/dev/null 2>&1; then
    QEMU_BASE+=(-enable-kvm -cpu host)
else
    echo "--> Notice: KVM unavailable/busy, falling back to TCG software emulation"
    QEMU_BASE+=(-accel tcg -cpu max)
    INSTALL_MAX_ITERS=900
    BOOT_MAX_ITERS=120
fi

QEMU_INSTALL=("${QEMU_BASE[@]}"
    -serial "file:${INSTALL_LOG}"
    -nic none
    -no-reboot
    -drive "file=${TARGET_DISK},if=virtio,format=qcow2"
    -drive "file=${ISO},media=cdrom,readonly=on"
    -drive "file=${TMP_DIR}/monknuxcfg.iso,media=cdrom,readonly=on"
    -boot order=d
)

if [ "$MODE" = "uefi" ]; then
    cp "$OVMF_VARS_SRC" "${TMP_DIR}/ovmf-install.fd"
    QEMU_INSTALL+=(
        -drive "if=pflash,format=raw,readonly=on,file=${OVMF_CODE}"
        -drive "if=pflash,format=raw,file=${TMP_DIR}/ovmf-install.fd"
    )
fi

qemu-system-x86_64 "${QEMU_INSTALL[@]}" &
QEMU_PID=$!

echo "--> Waiting for offline installer to complete and reboot..."
INSTALLED=0
for _ in $(seq 1 "$INSTALL_MAX_ITERS"); do
    if grep -q "MONKNUX_UNATTENDED_INSTALL_SUCCESS" "$INSTALL_LOG" 2>/dev/null; then
        INSTALLED=1
        break
    fi
    if ! kill -0 "$QEMU_PID" 2>/dev/null; then
        break
    fi
    sleep 2
done

for _ in $(seq 1 15); do
    kill -0 "$QEMU_PID" 2>/dev/null || break
    sleep 1
done
if kill -0 "$QEMU_PID" 2>/dev/null; then
    kill "$QEMU_PID" 2>/dev/null || true
    wait "$QEMU_PID" 2>/dev/null || true
fi
QEMU_PID=""

if [ "$INSTALLED" -ne 1 ]; then
    echo "ERROR: Offline installation did not report success! Log tail:" >&2
    tail -n 80 "$INSTALL_LOG" >&2 || true
    exit 1
fi
echo "--> Offline installation succeeded!"

echo "============================================================"
echo "==> Phase B: Booting newly installed disk (mode=${MODE}) & verifying"
echo "============================================================"

BOOT_LOG="${TMP_DIR}/boot-serial.log"
SSH_PORT=22229
QEMU_BOOT=("${QEMU_BASE[@]}"
    -serial "file:${BOOT_LOG}"
    -drive "file=${TARGET_DISK},if=virtio,format=qcow2"
    -netdev "user,id=net0,hostfwd=tcp:127.0.0.1:${SSH_PORT}-:22"
    -device virtio-net-pci,netdev=net0
)

if [ "$MODE" = "uefi" ]; then
    cp "$OVMF_VARS_SRC" "${TMP_DIR}/ovmf-boot.fd"
    QEMU_BOOT+=(
        -drive "if=pflash,format=raw,readonly=on,file=${OVMF_CODE}"
        -drive "if=pflash,format=raw,file=${TMP_DIR}/ovmf-boot.fd"
    )
fi

qemu-system-x86_64 "${QEMU_BOOT[@]}" &
QEMU_PID=$!

SSH_OPTS=(
    -i "${TMP_DIR}/id_ed25519"
    -o StrictHostKeyChecking=no
    -o UserKnownHostsFile=/dev/null
    -o ConnectTimeout=15
    -o BatchMode=yes
    -p "$SSH_PORT"
    monknux@127.0.0.1
)

READY=0
for _ in $(seq 1 "$BOOT_MAX_ITERS"); do
    if ssh "${SSH_OPTS[@]}" "echo ok" >/dev/null 2>&1; then
        READY=1
        break
    fi
    sleep 4
done

if [ "$READY" -ne 1 ]; then
    echo "ERROR: Installed disk failed to reach SSH. Boot log tail:" >&2
    tail -n 60 "$BOOT_LOG" >&2 || true
    exit 1
fi

EXTRA_CHECKS=""
if [ "$RUNTIME" = "docker" ]; then
    EXTRA_CHECKS="
    for i in \$(seq 1 30); do
        systemctl is-active docker && break
        sleep 2
    done
    systemctl is-active docker
    sudo docker --version
    test -f /etc/apt/sources.list.d/docker.sources
    test -f /etc/apt/keyrings/docker.asc
    sudo monknuxctl fw reload
    sudo nft list table inet fwbull | grep -q 'chain input'
    "
elif [ "$RUNTIME" = "podman" ]; then
    EXTRA_CHECKS="
    podman --version
    "
fi

VERIFY_OUT=$(ssh "${SSH_OPTS[@]}" "set -ex
    cat /etc/os-release
    grep -q 'Monknux OS ${DISTRO_VERSION}' /etc/os-release
    cat /etc/default/locale
    grep -q 'fr_FR.UTF-8' /etc/default/locale
    cat /etc/monknux/locality
    grep -q 'FR' /etc/monknux/locality
    cat /etc/monknux/version
    grep -q '${DISTRO_VERSION}' /etc/monknux/version
    cat /etc/default/keyboard
    grep -q 'XKBLAYOUT=\"fr\"' /etc/default/keyboard
    cat /etc/apt/sources.list.d/debian.sources
    grep -q 'main contrib non-free non-free-firmware' /etc/apt/sources.list.d/debian.sources
    grep -q 'trixie trixie-updates' /etc/apt/sources.list.d/debian.sources
    findmnt / | grep -q 'monknux--vg-root'
    findmnt /var | grep -q 'monknux--vg-var'
    findmnt /boot
    hostname | grep -q 'monknux-offline-test'
    for i in \$(seq 1 20); do
        systemctl is-active fwbull.service && break
        sleep 2
    done
    systemctl is-active fwbull.service
    sudo grep -q '8080' /etc/fwbull/fwbull.toml
    sudo monknuxctl status
    sudo monknuxctl fw status
    sudo nft list table inet fwbull | grep -q 'chain input'
    ${EXTRA_CHECKS}
    echo 'ISO_OFFLINE_VERIFY_OK'
    sudo poweroff
" 2>&1 || true)
echo "$VERIFY_OUT"
if ! grep -q "ISO_OFFLINE_VERIFY_OK" <<< "$VERIFY_OUT"; then
    echo "ERROR: Post-install verification failed!" >&2
    exit 1
fi
wait "$QEMU_PID" 2>/dev/null || true
QEMU_PID=""

echo ""
echo "PASS: 100% OFFLINE ISO INSTALL & REBOOT VERIFIED (Monknux OS ${DISTRO_VERSION}, mode=${MODE}, runtime=${RUNTIME})"
