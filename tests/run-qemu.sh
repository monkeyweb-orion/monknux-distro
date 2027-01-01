#!/usr/bin/env bash
set -euo pipefail

# QEMU does not exit when its input ends, so it must be told to quit
kvm_works() {
    printf '{"execute":"qmp_capabilities"}\n{"execute":"quit"}\n' \
        | timeout 5 qemu-system-x86_64 -enable-kvm -machine none -display none -S -qmp stdio >/dev/null 2>&1
}

# Run a Monknux OS qcow2 or ISO image in QEMU/KVM (x86_64 BIOS/UEFI or arm64 UEFI).
# Usage:
#   tests/run-qemu.sh --image out/vps/monknux-os-0.5.1-vps-base-x86_64.qcow2 --mode uefi [--seed seed.iso] [--ssh-port 2222]
#   tests/run-qemu.sh --arch arm64 --image out/vps/monknux-os-0.5.1-vps-base-aarch64.qcow2 [--seed seed.iso] [--ssh-port 2222]
#   tests/run-qemu.sh --iso out/iso/monknux-os-0.5.1-x86_64.iso --mode bios --disk tests/tmp/install-disk.qcow2 [--offline]

ARCH="${ARCH:-amd64}"
MODE="uefi"
IMAGE=""
ISO=""
DISK=""
SEED=""
MEM="2048"
CPUS="2"
SSH_PORT=""
OFFLINE=0
EXTRA_ARGS=()

while [ $# -gt 0 ]; do
    case "$1" in
        --arch) ARCH="$2"; shift 2 ;;
        --mode) MODE="$2"; shift 2 ;;
        --image) IMAGE="$2"; shift 2 ;;
        --iso) ISO="$2"; shift 2 ;;
        --disk) DISK="$2"; shift 2 ;;
        --seed) SEED="$2"; shift 2 ;;
        --mem) MEM="$2"; shift 2 ;;
        --cpus) CPUS="$2"; shift 2 ;;
        --ssh-port) SSH_PORT="$2"; shift 2 ;;
        --offline) OFFLINE=1; shift ;;
        --) shift; EXTRA_ARGS+=("$@"); break ;;
        *) echo "Unknown arg: $1" >&2; exit 1 ;;
    esac
done

# Auto-detect arm64 from image or ISO filename when not explicitly overridden
if [ "$ARCH" = "amd64" ] && [[ "${IMAGE}${ISO}" == *aarch64* || "${IMAGE}${ISO}" == *arm64* ]]; then
    ARCH="arm64"
fi

case "$ARCH" in
    amd64|x86_64) ARCH="amd64" ;;
    arm64|aarch64) ARCH="arm64"; MODE="uefi" ;;
    *) echo "ERROR: Unsupported --arch '${ARCH}' (expected amd64 or arm64)" >&2; exit 1 ;;
esac

HOST_ARCH="$(uname -m)"
if [ "$ARCH" = "arm64" ]; then
    QEMU_BIN="qemu-system-aarch64"
    QEMU_ARGS=(
        -machine virt
        -m "$MEM"
        -smp "$CPUS"
        -nographic
        -serial mon:stdio
        -device "virtio-scsi-pci,id=scsi0"
    )
    if [ "$HOST_ARCH" = "aarch64" ] && [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
        QEMU_ARGS+=(-enable-kvm -cpu host)
    else
        QEMU_ARGS+=(-accel tcg -cpu cortex-a72)
    fi

    AAVMF_CODE="/usr/share/AAVMF/AAVMF_CODE.fd"
    AAVMF_VARS_SRC="/usr/share/AAVMF/AAVMF_VARS.fd"
    mkdir -p tests/tmp
    AAVMF_VARS="tests/tmp/aavmf-vars-$$.fd"
    cp "$AAVMF_VARS_SRC" "$AAVMF_VARS"
    trap 'rm -f "$AAVMF_VARS"' EXIT
    QEMU_ARGS+=(
        -drive "if=pflash,format=raw,readonly=on,file=${AAVMF_CODE}"
        -drive "if=pflash,format=raw,file=${AAVMF_VARS}"
    )
else
    QEMU_BIN="qemu-system-x86_64"
    QEMU_ARGS=(
        -machine q35
        -m "$MEM"
        -smp "$CPUS"
        -nographic
        -serial mon:stdio
    )
    if [ "$HOST_ARCH" = "x86_64" ] && [ -r /dev/kvm ] && [ -w /dev/kvm ] && kvm_works; then
        QEMU_ARGS+=(-enable-kvm -cpu host)
    else
        QEMU_ARGS+=(-accel tcg -cpu max)
    fi

    if [ "$MODE" = "uefi" ]; then
        OVMF_CODE="/usr/share/OVMF/OVMF_CODE_4M.fd"
        OVMF_VARS_SRC="/usr/share/OVMF/OVMF_VARS_4M.fd"
        if [ ! -f "$OVMF_CODE" ]; then
            OVMF_CODE="/usr/share/OVMF/OVMF_CODE.fd"
            OVMF_VARS_SRC="/usr/share/OVMF/OVMF_VARS.fd"
        fi
        mkdir -p tests/tmp
        OVMF_VARS="tests/tmp/ovmf-vars-$$.fd"
        cp "$OVMF_VARS_SRC" "$OVMF_VARS"
        trap 'rm -f "$OVMF_VARS"' EXIT
        QEMU_ARGS+=(
            -drive "if=pflash,format=raw,readonly=on,file=${OVMF_CODE}"
            -drive "if=pflash,format=raw,file=${OVMF_VARS}"
        )
    fi
fi

if [ -n "$IMAGE" ]; then
    QEMU_ARGS+=(-drive "file=${IMAGE},if=virtio,format=qcow2")
fi

if [ -n "$DISK" ]; then
    QEMU_ARGS+=(-drive "file=${DISK},if=virtio,format=qcow2")
fi

if [ -n "$ISO" ]; then
    if [ "$ARCH" = "arm64" ]; then
        QEMU_ARGS+=(
            -drive "if=none,id=cd0,file=${ISO},media=cdrom,readonly=on"
            -device "scsi-cd,drive=cd0,bus=scsi0.0,bootindex=1"
        )
    else
        QEMU_ARGS+=(-cdrom "$ISO" -boot order=d)
    fi
fi

if [ -n "$SEED" ]; then
    if [ "$ARCH" = "arm64" ]; then
        QEMU_ARGS+=(
            -drive "if=none,id=seed0,file=${SEED},media=cdrom,readonly=on"
            -device "scsi-cd,drive=seed0,bus=scsi0.0"
        )
    else
        QEMU_ARGS+=(-drive "file=${SEED},media=cdrom,readonly=on")
    fi
fi

if [ "$OFFLINE" -eq 1 ]; then
    QEMU_ARGS+=(-nic none)
else
    NETDEV="user,id=net0"
    if [ -n "$SSH_PORT" ]; then
        NETDEV="${NETDEV},hostfwd=tcp:127.0.0.1:${SSH_PORT}-:22"
    fi
    QEMU_ARGS+=(-netdev "$NETDEV" -device "virtio-net-pci,netdev=net0,romfile=")
fi

exec "$QEMU_BIN" "${QEMU_ARGS[@]}" "${EXTRA_ARGS[@]}"
