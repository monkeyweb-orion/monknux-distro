#!/usr/bin/env bash
set -euo pipefail

# Build the 100% offline installable Monknux OS hybrid ISO (BIOS + UEFI + Serial).

ROOT_DIR="${ROOT_DIR:-/work}"
# shellcheck source=build/arch-env.sh
source "${ROOT_DIR}/build/arch-env.sh"
check_cross_emulation

DISTRO_VERSION="$(tr -d '[:space:]' < "${ROOT_DIR}/VERSION")"
DEBIAN_SUITE="${DEBIAN_SUITE:-trixie}"
DEBIAN_MIRROR="${DEBIAN_MIRROR:-http://deb.debian.org/debian}"
SECURITY_MIRROR="${SECURITY_MIRROR:-http://security.debian.org/debian-security}"
OUT_DIR="${ROOT_DIR}/out/iso"
DEB_DIR="${ROOT_DIR}/out/debs/${DEB_ARCH}"
BASE_TAR="${ROOT_DIR}/out/rootfs/rootfs-baremetal-base-${IMG_ARCH}.tar.zst"

mkdir -p "$OUT_DIR"

INSTALLER_BIN=""
for candidate in \
    "${ROOT_DIR}/out/bin/${DEB_ARCH}/monknux-install" \
    "${ROOT_DIR}/target/${RUST_TARGET}/release/monknux-install"; do
    if [ -x "$candidate" ]; then
        INSTALLER_BIN="$candidate"
        break
    fi
done

if [ -z "$INSTALLER_BIN" ]; then
    echo "ERROR: monknux-install binary for ${DEB_ARCH} (${RUST_TARGET}) not found. Run 'make ARCH=${DEB_ARCH} rust-bins' first." >&2
    exit 1
fi

ARCH="${DEB_ARCH}" bash "${ROOT_DIR}/build/build-debs.sh"

if [ ! -f "$BASE_TAR" ] || [ "${REBUILD_ROOTFS:-0}" = "1" ]; then
    ARCH="${DEB_ARCH}" bash "${ROOT_DIR}/build/build-rootfs.sh" baremetal-base
fi

WORK=$(mktemp -d)

unmount_tree() {
    local root="$1"
    [ -n "$root" ] && [ -d "$root" ] || return 0
    awk -v prefix="${root%/}/" 'index($2, prefix) == 1 { print $2 }' /proc/mounts \
        | sort -r \
        | while IFS= read -r mnt; do
              umount -lf "$mnt" 2>/dev/null || true
          done
}

cleanup() {
    local rc=$?
    set +e
    unmount_tree "$WORK"
    rm -rf --one-file-system "$WORK" 2>/dev/null || true
    exit "$rc"
}
trap cleanup EXIT

ISO_ROOT="${WORK}/iso_root"
TARGET_ROOTFS="${WORK}/target_rootfs"
LIVE_ROOTFS="${WORK}/live_rootfs"
mkdir -p "${ISO_ROOT}/live" "${ISO_ROOT}/images" "${ISO_ROOT}/repo" "${ISO_ROOT}/keys" "${ISO_ROOT}/boot/grub"
mkdir -p "$TARGET_ROOTFS" "$LIVE_ROOTFS"

echo "==> Extracting baremetal-base rootfs to build squashfs & offline APT repo"
zstd -dc "$BASE_TAR" | tar --numeric-owner --xattrs --acls -C "$TARGET_ROOTFS" -xf -

echo "==> Creating target images/rootfs.squashfs (zstd)"
mksquashfs "$TARGET_ROOTFS" "${ISO_ROOT}/images/rootfs.squashfs" -comp zstd -Xcompression-level 12 -noappend -quiet

echo "==> Downloading complete offline APT dependency closure (fwbull deps, Docker, Podman, LVM/LUKS/RAID, cloud kernel)"
DOCKER_GPG_FPR="9DC858229FC7DD38854AE2D88D81803C0EBFCD88"
mkdir -p "${TARGET_ROOTFS}/etc/apt/keyrings"
curl -fsSL --retry 5 --retry-delay 3 --retry-all-errors https://download.docker.com/linux/debian/gpg -o "${ISO_ROOT}/keys/docker.asc"
GPG_TMP=$(mktemp -d)
if ! gpg --homedir "$GPG_TMP" --batch --show-keys --with-colons "${ISO_ROOT}/keys/docker.asc" | awk -F: '/^fpr:/ {print $10}' | grep -Fxq "$DOCKER_GPG_FPR"; then
    rm -rf "$GPG_TMP" "${ISO_ROOT}/keys/docker.asc"
    echo "ERROR: Docker GPG key fingerprint mismatch (expected ${DOCKER_GPG_FPR})" >&2
    exit 1
fi
rm -rf "$GPG_TMP"
cp "${ISO_ROOT}/keys/docker.asc" "${TARGET_ROOTFS}/etc/apt/keyrings/docker.asc"
chmod a+r "${TARGET_ROOTFS}/etc/apt/keyrings/docker.asc"

cat > "${TARGET_ROOTFS}/etc/apt/sources.list.d/docker.sources" <<EOF
Types: deb
URIs: https://download.docker.com/linux/debian
Suites: ${DEBIAN_SUITE}
Components: stable
Signed-By: /etc/apt/keyrings/docker.asc
EOF

rm -f "${TARGET_ROOTFS}/etc/resolv.conf"
cp /etc/resolv.conf "${TARGET_ROOTFS}/etc/resolv.conf"

chroot "$TARGET_ROOTFS" apt-get update
chroot "$TARGET_ROOTFS" env DEBIAN_FRONTEND=noninteractive apt-get install -y \
    --download-only --no-install-recommends \
    nftables apparmor apparmor-utils unattended-upgrades \
    docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin \
    podman uidmap slirp4netns passt fuse-overlayfs dbus-user-session \
    lvm2 cryptsetup cryptsetup-initramfs mdadm \
    "linux-image-cloud-${DEB_ARCH}"

if [ "$DEB_ARCH" = "amd64" ]; then
    # Download both firmware-specific GRUB trigger packages separately (they conflict at
    # install time, so --download-only keeps both available in the offline ISO repo).
    chroot "$TARGET_ROOTFS" env DEBIAN_FRONTEND=noninteractive apt-get install -y \
        --download-only --no-install-recommends grub-efi-amd64
    chroot "$TARGET_ROOTFS" env DEBIAN_FRONTEND=noninteractive apt-get install -y \
        --download-only --no-install-recommends grub-pc
fi

echo "==> Populating offline APT repo inside ISO"
cp "${TARGET_ROOTFS}"/var/cache/apt/archives/*.deb "${ISO_ROOT}/repo/"
cp "${DEB_DIR}"/*.deb "${ISO_ROOT}/repo/"

(
    cd "${ISO_ROOT}/repo"
    dpkg-scanpackages --multiversion . /dev/null > Packages
    gzip -9c Packages > Packages.gz
)
echo "    Offline repo packages: $(find "${ISO_ROOT}/repo" -maxdepth 1 -name '*.deb' | wc -l) .deb files ($(du -sh "${ISO_ROOT}/repo" | awk '{print $1}'))"

echo "==> Bootstrapping minimal Live installer environment (${DEB_ARCH})"
LIVE_PKGS=(
    "linux-image-${DEB_ARCH}"
    live-boot
    systemd
    systemd-sysv
    udev
    dbus
    util-linux
    gdisk
    parted
    fdisk
    dosfstools
    e2fsprogs
    xfsprogs
    btrfs-progs
    lvm2
    cryptsetup
    mdadm
    squashfs-tools
    kmod
    kbd
    console-data
    iproute2
    curl
    ca-certificates
    procps
    bash
    coreutils
    nano
)
LIVE_INCLUDE=$(IFS=,; echo "${LIVE_PKGS[*]}")

LIVE_OK=0
for attempt in 1 2 3; do
    if unshare --mount --propagation private mmdebstrap \
        --variant=minbase \
        --arch="${DEB_ARCH}" \
        --aptopt='APT::Install-Recommends "false"' \
        --aptopt='APT::Install-Suggests "false"' \
        --aptopt='Acquire::Retries "5"' \
        --aptopt='Acquire::http::Timeout "30"' \
        --aptopt='Acquire::ForceIPv4 "true"' \
        --include="${LIVE_INCLUDE}" \
        "${DEBIAN_SUITE}" \
        "${LIVE_ROOTFS}" \
        "deb ${DEBIAN_MIRROR} ${DEBIAN_SUITE} main non-free-firmware" \
        "deb ${SECURITY_MIRROR} ${DEBIAN_SUITE}-security main non-free-firmware"; then
        LIVE_OK=1
        break
    fi
    echo "WARNING: Live mmdebstrap attempt ${attempt}/3 failed; cleaning and retrying..." >&2
    unmount_tree "${LIVE_ROOTFS}"
    rm -rf --one-file-system "${LIVE_ROOTFS}"
    mkdir -p "${LIVE_ROOTFS}"
    sleep 5
done
if [ "$LIVE_OK" -ne 1 ]; then
    echo "ERROR: Live mmdebstrap failed after 3 attempts." >&2
    exit 1
fi
unmount_tree "${LIVE_ROOTFS}"

echo "==> Installing monknux-install binary and Live auto-launch hooks"
install -m 0755 "$INSTALLER_BIN" "${LIVE_ROOTFS}/usr/local/bin/monknux-install"
echo "monknux-installer" > "${LIVE_ROOTFS}/etc/hostname"
echo "root:monknux" | chroot "${LIVE_ROOTFS}" chpasswd

cat > "${LIVE_ROOTFS}/usr/local/sbin/monknux-auto-install.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail

if grep -qw 'monknux.shell=1' /proc/cmdline; then
    exit 0
fi

CFG_PATH=""
for tok in $(cat /proc/cmdline); do
    case "$tok" in
        monknux.config=*) CFG_PATH="${tok#monknux.config=}" ;;
    esac
done

if [ -z "$CFG_PATH" ] && [ -e /dev/disk/by-label/MONKNUXCFG ]; then
    mkdir -p /run/monknuxcfg
    if mount -o ro /dev/disk/by-label/MONKNUXCFG /run/monknuxcfg 2>/dev/null; then
        if [ -f /run/monknuxcfg/install.yaml ]; then
            CFG_PATH="/run/monknuxcfg/install.yaml"
        fi
    fi
fi

if [ -n "$CFG_PATH" ] && [ -f "$CFG_PATH" ]; then
    echo "============================================================"
    echo " Monknux OS Unattended Offline Installer starting..."
    echo " Config: ${CFG_PATH}"
    echo "============================================================"
    /usr/local/bin/monknux-install --config "$CFG_PATH"
    echo "MONKNUX_UNATTENDED_INSTALL_SUCCESS"
    if grep -qw 'monknux.poweroff=1' /proc/cmdline; then
        poweroff -f
    else
        reboot -f
    fi
fi
EOF
chmod 0755 "${LIVE_ROOTFS}/usr/local/sbin/monknux-auto-install.sh"

cat > "${LIVE_ROOTFS}/etc/systemd/system/monknux-unattended.service" <<'EOF'
[Unit]
Description=Monknux OS Unattended Offline Installer
After=local-fs.target systemd-udev-settle.service
Before=getty@tty1.service serial-getty@ttyS0.service

[Service]
Type=oneshot
ExecStart=/usr/local/sbin/monknux-auto-install.sh
StandardInput=null
StandardOutput=journal+console
StandardError=journal+console

[Install]
WantedBy=multi-user.target
EOF

for svc in "getty@tty1.service" "serial-getty@ttyS0.service" "serial-getty@ttyAMA0.service"; do
    mkdir -p "${LIVE_ROOTFS}/etc/systemd/system/${svc}.d"
    cat > "${LIVE_ROOTFS}/etc/systemd/system/${svc}.d/autologin.conf" <<'EOF'
[Service]
ExecStart=
ExecStart=-/sbin/agetty --autologin root --noclear %I 115200,38400,9600 vt220
EOF
done

cat > "${LIVE_ROOTFS}/root/.profile" <<'EOF'
if [ -t 0 ] && ! grep -qw 'monknux.shell=1' /proc/cmdline; then
    if [ ! -f /tmp/.monknux-tui-ran ]; then
        touch /tmp/.monknux-tui-ran
        /usr/local/bin/monknux-install || true
    fi
fi
EOF

chroot "${LIVE_ROOTFS}" systemctl enable monknux-unattended.service

echo "==> Copying Live kernel and initrd"
LIVE_VMLINUZ=$(find "${LIVE_ROOTFS}/boot" -maxdepth 1 -name 'vmlinuz-*' | sort -V | tail -n1)
LIVE_INITRD=$(find "${LIVE_ROOTFS}/boot" -maxdepth 1 -name 'initrd.img-*' | sort -V | tail -n1)
cp "$LIVE_VMLINUZ" "${ISO_ROOT}/live/vmlinuz"
cp "$LIVE_INITRD" "${ISO_ROOT}/live/initrd.img"

chroot "${LIVE_ROOTFS}" apt-get clean
rm -rf "${LIVE_ROOTFS}/var/lib/apt/lists/"* "${LIVE_ROOTFS}/boot/vmlinuz-"* "${LIVE_ROOTFS}/boot/initrd.img-"*

echo "==> Packing Live installer filesystem.squashfs"
mksquashfs "$LIVE_ROOTFS" "${ISO_ROOT}/live/filesystem.squashfs" -comp zstd -Xcompression-level 12 -noappend -quiet

echo "==> Installing GRUB boot splash and hybrid menu (VGA gfxterm + Serial ttyS0)"
mkdir -p "${ISO_ROOT}/boot/grub/fonts"
if [ -f "${ROOT_DIR}/assets/grub-splash.png" ]; then
    cp "${ROOT_DIR}/assets/grub-splash.png" "${ISO_ROOT}/boot/grub/splash.png"
fi
if [ -f /usr/share/grub/unicode.pf2 ]; then
    cp /usr/share/grub/unicode.pf2 "${ISO_ROOT}/boot/grub/fonts/unicode.pf2"
fi

if [ "$DEB_ARCH" = "amd64" ]; then
    cat > "${ISO_ROOT}/boot/grub/grub.cfg" <<EOF
serial --speed=115200 --unit=0 --word=8 --parity=no --stop=1
terminal_input console serial
if loadfont /boot/grub/fonts/unicode.pf2; then
    set gfxmode=1024x768,800x600,auto
    insmod all_video
    insmod gfxterm
    insmod png
    terminal_output gfxterm serial
    if background_image /boot/grub/splash.png; then
        set color_normal=light-gray/black
        set color_highlight=black/light-cyan
        set menu_color_normal=white/black
        set menu_color_highlight=black/light-cyan
    fi
else
    terminal_output console serial
fi
set timeout=3
set default=0

menuentry "Monknux OS ${DISTRO_VERSION} (${IMG_ARCH}) Offline Installer (TUI / Unattended)" {
    linux /live/vmlinuz boot=live components console=tty0 console=${SERIAL_CONSOLE} quiet
    initrd /live/initrd.img
}

menuentry "Monknux OS ${DISTRO_VERSION} (${IMG_ARCH}) Offline Installer (Poweroff after Unattended)" {
    linux /live/vmlinuz boot=live components console=tty0 console=${SERIAL_CONSOLE} monknux.poweroff=1 quiet
    initrd /live/initrd.img
}

menuentry "Monknux OS ${DISTRO_VERSION} (${IMG_ARCH}) Rescue Shell" {
    linux /live/vmlinuz boot=live components console=tty0 console=${SERIAL_CONSOLE} monknux.shell=1
    initrd /live/initrd.img
}
EOF
else
    cat > "${ISO_ROOT}/boot/grub/grub.cfg" <<EOF
terminal_input console
if loadfont /boot/grub/fonts/unicode.pf2; then
    set gfxmode=1024x768,800x600,auto
    insmod all_video
    insmod gfxterm
    insmod png
    terminal_output gfxterm console
    if background_image /boot/grub/splash.png; then
        set color_normal=light-gray/black
        set color_highlight=black/light-cyan
        set menu_color_normal=white/black
        set menu_color_highlight=black/light-cyan
    fi
else
    terminal_output console
fi
set timeout=3
set default=0

menuentry "Monknux OS ${DISTRO_VERSION} (${IMG_ARCH}) Offline Installer (TUI / Unattended)" {
    linux /live/vmlinuz boot=live components console=tty0 console=${SERIAL_CONSOLE} quiet
    initrd /live/initrd.img
}

menuentry "Monknux OS ${DISTRO_VERSION} (${IMG_ARCH}) Offline Installer (Poweroff after Unattended)" {
    linux /live/vmlinuz boot=live components console=tty0 console=${SERIAL_CONSOLE} monknux.poweroff=1 quiet
    initrd /live/initrd.img
}

menuentry "Monknux OS ${DISTRO_VERSION} (${IMG_ARCH}) Rescue Shell" {
    linux /live/vmlinuz boot=live components console=tty0 console=${SERIAL_CONSOLE} monknux.shell=1
    initrd /live/initrd.img
}
EOF
fi

ISO_OUT="${OUT_DIR}/monknux-os-${DISTRO_VERSION}-${IMG_ARCH}.iso"
if [ "$DEB_ARCH" = "amd64" ]; then
    echo "==> Generating hybrid BIOS + UEFI ISO: ${ISO_OUT}"
    grub-mkrescue -o "$ISO_OUT" "$ISO_ROOT" -- -volid MONKNUX_ISO
else
    echo "==> Generating UEFI ARM64 ISO: ${ISO_OUT}"
    grub-mkrescue -d /usr/lib/grub/arm64-efi -o "$ISO_OUT" "$ISO_ROOT" -- -volid MONKNUX_ISO
fi

echo "==> Built Monknux OS ${DISTRO_VERSION} (${IMG_ARCH}) Offline Installable ISO:"
ls -lh "$ISO_OUT"
(
    cd "$OUT_DIR"
    sha256sum "monknux-os-${DISTRO_VERSION}"-*.iso > SHA256SUMS
)
echo "==> Wrote ${OUT_DIR}/SHA256SUMS"
