#!/usr/bin/env bash
set -euo pipefail

# Build a Debian 13 (Trixie) minimal rootfs tarball for Monknux OS using mmdebstrap.
# Usage: build-rootfs.sh <profile: vps-base|vps-secure|vps-docker|vps-podman|baremetal-base>

PROFILE="${1:-vps-base}"
ROOT_DIR="${ROOT_DIR:-/work}"
# shellcheck source=build/arch-env.sh
source "${ROOT_DIR}/build/arch-env.sh"
check_cross_emulation

DISTRO_VERSION="$(tr -d '[:space:]' < "${ROOT_DIR}/VERSION")"
DEBIAN_SUITE="${DEBIAN_SUITE:-trixie}"
DEBIAN_MIRROR="${DEBIAN_MIRROR:-http://deb.debian.org/debian}"
SECURITY_MIRROR="${SECURITY_MIRROR:-http://security.debian.org/debian-security}"
OUT_DIR="${OUT_DIR:-${ROOT_DIR}/out/rootfs}"
DEB_DIR="${DEB_DIR:-${ROOT_DIR}/out/debs/${DEB_ARCH}}"

mkdir -p "$OUT_DIR"

read_pkg_file() {
    local file="$1"
    [ -f "$file" ] || return 0
    grep -vE '^\s*(#|$)' "$file"
}

PKGS=()
while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/base.packages")

MONKNUX_DEBS=("monknux-base.deb")
EXTRA_DOCKER_REPO=0

case "$PROFILE" in
    vps-base)
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/vps.packages")
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/arch/${DEB_ARCH}-vps.packages")
        ;;
    vps-secure)
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/vps.packages")
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/arch/${DEB_ARCH}-vps.packages")
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/modules/firewall.packages")
        MONKNUX_DEBS+=("fwbull.deb" "monknux-firewall.deb")
        ;;
    vps-docker)
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/vps.packages")
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/arch/${DEB_ARCH}-vps.packages")
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/modules/firewall.packages")
        MONKNUX_DEBS+=("fwbull.deb" "monknux-firewall.deb" "monknux-docker.deb")
        EXTRA_DOCKER_REPO=1
        ;;
    vps-podman)
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/vps.packages")
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/arch/${DEB_ARCH}-vps.packages")
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/modules/firewall.packages")
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/modules/podman.packages")
        MONKNUX_DEBS+=("fwbull.deb" "monknux-firewall.deb" "monknux-podman.deb")
        ;;
    baremetal-base)
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/baremetal.packages")
        while IFS= read -r p; do PKGS+=("$p"); done < <(read_pkg_file "${ROOT_DIR}/profiles/arch/${DEB_ARCH}-baremetal.packages")
        ;;
    *)
        echo "ERROR: Unknown profile: ${PROFILE}" >&2
        exit 1
        ;;
esac

ARCH="${DEB_ARCH}" bash "${ROOT_DIR}/build/build-debs.sh"

INCLUDE_LIST=$(IFS=,; echo "${PKGS[*]}")
TARGET_TAR="${OUT_DIR}/rootfs-${PROFILE}-${IMG_ARCH}.tar.zst"
WORK_ROOTFS=$(mktemp -d)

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
    unmount_tree "$WORK_ROOTFS"
    rm -rf --one-file-system "$WORK_ROOTFS" 2>/dev/null || true
    exit "$rc"
}
trap cleanup EXIT

echo "==> Bootstrapping Monknux OS ${DISTRO_VERSION} rootfs (${PROFILE}, ${DEB_ARCH}) from Debian ${DEBIAN_SUITE}"

BOOTSTRAP_OK=0
for attempt in 1 2 3; do
    if unshare --mount --propagation private mmdebstrap \
        --variant=minbase \
        --arch="${DEB_ARCH}" \
        --aptopt='APT::Install-Recommends "false"' \
        --aptopt='APT::Install-Suggests "false"' \
        --aptopt='Acquire::Retries "5"' \
        --aptopt='Acquire::http::Timeout "30"' \
        --aptopt='Acquire::ForceIPv4 "true"' \
        --include="${INCLUDE_LIST}" \
        "${DEBIAN_SUITE}" \
        "${WORK_ROOTFS}" \
        "deb ${DEBIAN_MIRROR} ${DEBIAN_SUITE} main contrib non-free non-free-firmware" \
        "deb ${DEBIAN_MIRROR} ${DEBIAN_SUITE}-updates main contrib non-free non-free-firmware" \
        "deb ${SECURITY_MIRROR} ${DEBIAN_SUITE}-security main contrib non-free non-free-firmware"; then
        BOOTSTRAP_OK=1
        break
    fi
    echo "WARNING: mmdebstrap attempt ${attempt}/3 failed; cleaning workspace and retrying..." >&2
    unmount_tree "${WORK_ROOTFS}"
    rm -rf --one-file-system "${WORK_ROOTFS}"
    mkdir -p "${WORK_ROOTFS}"
    sleep 5
done
if [ "$BOOTSTRAP_OK" -ne 1 ]; then
    echo "ERROR: mmdebstrap failed after 3 attempts." >&2
    exit 1
fi
unmount_tree "${WORK_ROOTFS}"

echo "==> Configuring DEB822 Debian Stable APT sources (main contrib non-free non-free-firmware)"
rm -f "${WORK_ROOTFS}/etc/apt/sources.list"
mkdir -p "${WORK_ROOTFS}/etc/apt/sources.list.d"
cat > "${WORK_ROOTFS}/etc/apt/sources.list.d/debian.sources" <<EOF
Types: deb
URIs: ${DEBIAN_MIRROR}
Suites: ${DEBIAN_SUITE} ${DEBIAN_SUITE}-updates
Components: main contrib non-free non-free-firmware
Signed-By: /usr/share/keyrings/debian-archive-keyring.gpg

Types: deb
URIs: ${SECURITY_MIRROR}
Suites: ${DEBIAN_SUITE}-security
Components: main contrib non-free non-free-firmware
Signed-By: /usr/share/keyrings/debian-archive-keyring.gpg
EOF

echo "==> Configuring default locale (en_US.UTF-8) and hostname"
sed -i 's/^# *en_US.UTF-8 UTF-8/en_US.UTF-8 UTF-8/' "${WORK_ROOTFS}/etc/locale.gen"
chroot "${WORK_ROOTFS}" locale-gen
cat > "${WORK_ROOTFS}/etc/default/locale" <<'EOF'
LANG=en_US.UTF-8
EOF
echo "monknux" > "${WORK_ROOTFS}/etc/hostname"
cat > "${WORK_ROOTFS}/etc/hosts" <<'EOF'
127.0.0.1 localhost
127.0.1.1 monknux

::1     localhost ip6-localhost ip6-loopback
ff02::1 ip6-allnodes
ff02::2 ip6-allrouters
EOF

echo "==> Installing Monknux OS packages: ${MONKNUX_DEBS[*]}"
mkdir -p "${WORK_ROOTFS}/tmp/monknux-debs"
DEB_INSTALL_PATHS=()
for deb in "${MONKNUX_DEBS[@]}"; do
    if [ ! -f "${DEB_DIR}/${deb}" ]; then
        if [ "$deb" = "fwbull.deb" ]; then
            echo "ERROR: ${DEB_DIR}/${deb} not found. Run 'make fwbull' first." >&2
        else
            echo "ERROR: ${DEB_DIR}/${deb} not found. Run 'make debs' first." >&2
        fi
        exit 1
    fi
    cp "${DEB_DIR}/${deb}" "${WORK_ROOTFS}/tmp/monknux-debs/"
    DEB_INSTALL_PATHS+=("/tmp/monknux-debs/${deb}")
done

if [ "$EXTRA_DOCKER_REPO" -eq 1 ]; then
    echo "==> Setting up official download.docker.com repository inside rootfs"
    DOCKER_GPG_FPR="9DC858229FC7DD38854AE2D88D81803C0EBFCD88"
    rm -f "${WORK_ROOTFS}/etc/resolv.conf"
    cp /etc/resolv.conf "${WORK_ROOTFS}/etc/resolv.conf"
    mkdir -p "${WORK_ROOTFS}/etc/apt/keyrings"
    curl -fsSL --retry 5 --retry-delay 3 --retry-all-errors https://download.docker.com/linux/debian/gpg -o "${WORK_ROOTFS}/etc/apt/keyrings/docker.asc"
    GPG_TMP=$(mktemp -d)
    if ! gpg --homedir "$GPG_TMP" --batch --show-keys --with-colons "${WORK_ROOTFS}/etc/apt/keyrings/docker.asc" | awk -F: '/^fpr:/ {print $10}' | grep -Fxq "$DOCKER_GPG_FPR"; then
        rm -rf "$GPG_TMP" "${WORK_ROOTFS}/etc/apt/keyrings/docker.asc"
        echo "ERROR: Docker GPG key fingerprint mismatch (expected ${DOCKER_GPG_FPR})" >&2
        exit 1
    fi
    rm -rf "$GPG_TMP"
    chmod a+r "${WORK_ROOTFS}/etc/apt/keyrings/docker.asc"
    cat > "${WORK_ROOTFS}/etc/apt/sources.list.d/docker.sources" <<EOF
Types: deb
URIs: https://download.docker.com/linux/debian
Suites: ${DEBIAN_SUITE}
Components: stable
Signed-By: /etc/apt/keyrings/docker.asc
EOF
    chroot "${WORK_ROOTFS}" apt-get update
    chroot "${WORK_ROOTFS}" env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
fi

chroot "${WORK_ROOTFS}" env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
    "${DEB_INSTALL_PATHS[@]}"

rm -rf "${WORK_ROOTFS}/tmp/monknux-debs"

ln -sf ../run/systemd/resolve/stub-resolv.conf "${WORK_ROOTFS}/etc/resolv.conf"

if [[ "$PROFILE" == vps-* ]]; then
    mkdir -p "${WORK_ROOTFS}/etc/cloud/cloud.cfg.d"
    cat > "${WORK_ROOTFS}/etc/cloud/cloud.cfg.d/99-monknux.cfg" <<'EOF'
system_info:
  distro: debian
  default_user:
    name: monknux
    lock_passwd: true
    gecos: Monknux OS Admin
    groups: [adm, sudo, systemd-journal]
    sudo: ["ALL=(ALL) NOPASSWD:ALL"]
    shell: /bin/bash
datasource_list: [ConfigDrive, NoCloud, OpenStack, Hetzner, DigitalOcean, Ec2, None]
EOF
fi

echo "==> Cleaning caches and machine-specific state"
chroot "${WORK_ROOTFS}" apt-get clean
rm -rf "${WORK_ROOTFS}/var/lib/apt/lists/"*
rm -f "${WORK_ROOTFS}/etc/ssh/ssh_host_"*
truncate -s 0 "${WORK_ROOTFS}/etc/machine-id"
rm -f "${WORK_ROOTFS}/var/lib/dbus/machine-id"

mkdir -p "${WORK_ROOTFS}/etc/monknux"
echo "${PROFILE}" > "${WORK_ROOTFS}/etc/monknux/flavor"
echo "${DISTRO_VERSION}" > "${WORK_ROOTFS}/etc/monknux/version"
echo "${DEB_ARCH}" > "${WORK_ROOTFS}/etc/monknux/arch"

echo "==> Exporting Debian package manifest for SBOM (${PROFILE}, ${IMG_ARCH})"
mkdir -p "${ROOT_DIR}/out/sbom"
chroot "${WORK_ROOTFS}" dpkg-query -W -f='${Package}\t${Version}\t${Architecture}\t${Source}\t${Maintainer}\n' \
    | sort > "${ROOT_DIR}/out/sbom/dpkg-${PROFILE}-${IMG_ARCH}.tsv"

echo "==> Archiving rootfs to ${TARGET_TAR}"
tar --numeric-owner --xattrs --acls -C "${WORK_ROOTFS}" -cf - . | zstd -f -T0 -6 -o "${TARGET_TAR}"
ls -lh "${TARGET_TAR}"
