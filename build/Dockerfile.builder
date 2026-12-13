# Monknux OS Builder Container (Debian 13 Trixie x86_64)
FROM debian:trixie-slim

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y --no-install-recommends \
    mmdebstrap \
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
    && rm -rf /var/lib/apt/lists/*

WORKDIR /work
