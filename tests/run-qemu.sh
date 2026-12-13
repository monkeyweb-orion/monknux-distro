#!/usr/bin/env bash
set -euo pipefail

# Run a Monknux OS qcow2 or ISO image in QEMU/KVM (BIOS or UEFI).
# Usage:
#   tests/run-qemu.sh --image out/vps/monknux-os-0.1.0-vps-base-x86_64.qcow2 --mode uefi [--seed seed.iso] [--ssh-port 2222]
#   tests/run-qemu.sh --iso out/iso/monknux-os-0.1.0-x86_64.iso --mode bios --disk tests/tmp/install-disk.qcow2 [--offline]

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

QEMU_ARGS=(
    -machine q35
    -m "$MEM"
    -smp "$CPUS"
    -nographic
    -serial mon:stdio
)

if [ -r /dev/kvm ] && [ -w /dev/kvm ] && timeout 2 qemu-system-x86_64 -enable-kvm -machine none -display none -S -qmp stdio </dev/null >/dev/null 2>&1; then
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

if [ -n "$IMAGE" ]; then
    QEMU_ARGS+=(-drive "file=${IMAGE},if=virtio,format=qcow2")
fi

if [ -n "$DISK" ]; then
    QEMU_ARGS+=(-drive "file=${DISK},if=virtio,format=qcow2")
fi

if [ -n "$ISO" ]; then
    QEMU_ARGS+=(-cdrom "$ISO" -boot order=d)
fi

if [ -n "$SEED" ]; then
    QEMU_ARGS+=(-drive "file=${SEED},media=cdrom,readonly=on")
fi

if [ "$OFFLINE" -eq 1 ]; then
    QEMU_ARGS+=(-nic none)
else
    NETDEV="user,id=net0"
    if [ -n "$SSH_PORT" ]; then
        NETDEV="${NETDEV},hostfwd=tcp:127.0.0.1:${SSH_PORT}-:22"
    fi
    QEMU_ARGS+=(-netdev "$NETDEV" -device virtio-net-pci,netdev=net0)
fi

exec qemu-system-x86_64 "${QEMU_ARGS[@]}" "${EXTRA_ARGS[@]}"
