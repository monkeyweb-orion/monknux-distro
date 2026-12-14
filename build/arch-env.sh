#!/usr/bin/env bash
# Shared architecture normalization for Monknux OS build scripts.
# Usage: source "${ROOT_DIR}/build/arch-env.sh"

ARCH_INPUT="${ARCH:-amd64}"
case "$ARCH_INPUT" in
    amd64|x86_64)
        DEB_ARCH="amd64"
        IMG_ARCH="x86_64"
        RUST_TARGET="x86_64-unknown-linux-musl"
        GRUB_EFI_TARGET="x86_64-efi"
        SERIAL_CONSOLE="ttyS0,115200n8"
        ;;
    arm64|aarch64)
        DEB_ARCH="arm64"
        IMG_ARCH="aarch64"
        RUST_TARGET="aarch64-unknown-linux-musl"
        GRUB_EFI_TARGET="arm64-efi"
        SERIAL_CONSOLE="ttyAMA0,115200n8"
        ;;
    *)
        echo "ERROR: Unsupported ARCH '${ARCH_INPUT}' (expected amd64|x86_64 or arm64|aarch64)" >&2
        exit 1
        ;;
esac

export DEB_ARCH IMG_ARCH RUST_TARGET GRUB_EFI_TARGET SERIAL_CONSOLE

check_cross_emulation() {
    local host_arch
    host_arch="$(dpkg --print-architecture 2>/dev/null || uname -m)"
    if [ "$DEB_ARCH" != "$host_arch" ] && [ "$DEB_ARCH" = "arm64" ]; then
        local qemu_bin=""
        if command -v qemu-aarch64-static >/dev/null 2>&1; then
            qemu_bin="$(command -v qemu-aarch64-static)"
        elif command -v qemu-aarch64 >/dev/null 2>&1; then
            qemu_bin="$(command -v qemu-aarch64)"
        else
            echo "ERROR: Cross-building arm64 on ${host_arch} requires qemu-user-static in the builder container." >&2
            echo "       Rebuild the builder image with 'make builder'." >&2
            exit 1
        fi

        if [ -d /proc/sys/fs/binfmt_misc ] && ! mountpoint -q /proc/sys/fs/binfmt_misc 2>/dev/null; then
            mount -t binfmt_misc binfmt_misc /proc/sys/fs/binfmt_misc 2>/dev/null || true
        fi

        if command -v arch-test >/dev/null 2>&1 && ! arch-test arm64 >/dev/null 2>&1; then
            if [ -w /proc/sys/fs/binfmt_misc/register ]; then
                echo "==> Registering binfmt_misc handler for arm64 (${qemu_bin})"
                if [ -w /proc/sys/fs/binfmt_misc/qemu-aarch64 ]; then
                    echo -1 > /proc/sys/fs/binfmt_misc/qemu-aarch64 || true
                fi
                printf '%s\n' ":qemu-aarch64:M::\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x02\x00\xb7\x00:\xff\xff\xff\xff\xff\xff\xff\x00\xff\xff\xff\xff\xff\xff\xff\xff\xfe\xff\xff\xff:${qemu_bin}:F" \
                    > /proc/sys/fs/binfmt_misc/register || true
            fi
        fi

        if command -v arch-test >/dev/null 2>&1 && ! arch-test arm64; then
            echo "ERROR: arm64 binfmt_misc emulation is not active." >&2
            echo "       Debug: $(cat /proc/sys/fs/binfmt_misc/qemu-aarch64 2>/dev/null || echo 'no qemu-aarch64 binfmt entry')" >&2
            echo "       Run once on the host: docker run --privileged --rm tonistiigi/binfmt --install arm64" >&2
            exit 1
        fi
    fi
}
