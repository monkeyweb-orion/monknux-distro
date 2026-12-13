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
    if [ "$DEB_ARCH" != "$host_arch" ]; then
        if [ "$DEB_ARCH" = "arm64" ] && ! command -v qemu-aarch64-static >/dev/null 2>&1; then
            echo "ERROR: Cross-building arm64 on ${host_arch} requires qemu-user-static in the builder container." >&2
            echo "       Rebuild the builder image with 'make builder' and ensure binfmt is registered:" >&2
            echo "       docker run --privileged --rm tonistiigi/binfmt --install arm64" >&2
            exit 1
        fi
    fi
}
