# Monknux OS Builder Container (Debian 13 Trixie — multi-arch amd64 & arm64)
FROM debian:trixie-slim

ENV DEBIAN_FRONTEND=noninteractive

RUN dpkg --add-architecture arm64 \
    && apt-get update && apt-get install -y --no-install-recommends \
    mmdebstrap \
    arch-test \
    debian-archive-keyring \
    ca-certificates \
    curl \
    gnupg \
    dpkg-dev \
    apt-utils \
    squashfs-tools \
    xorriso \
    isolinux \
    syslinux-common \
    grub-common \
    grub-pc-bin \
    grub-efi-amd64-bin \
    qemu-user-static \
    mtools \
    dosfstools \
    e2fsprogs \
    xfsprogs \
    btrfs-progs \
    gdisk \
    parted \
    fdisk \
    kpartx \
    dmsetup \
    udev \
    qemu-utils \
    cloud-image-utils \
    rsync \
    xz-utils \
    zstd \
    jq \
    && mkdir -p /tmp/grub-arm64 \
    && (cd /tmp/grub-arm64 && apt-get download grub-efi-arm64-bin:arm64 && dpkg-deb -x grub-efi-arm64-bin_*.deb root) \
    && cp -a /tmp/grub-arm64/root/usr/lib/grub/arm64-efi /usr/lib/grub/arm64-efi \
    && rm -rf /tmp/grub-arm64 /var/lib/apt/lists/*

WORKDIR /work
