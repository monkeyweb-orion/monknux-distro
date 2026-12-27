#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="${ROOT_DIR:-/work}"
# shellcheck source=build/arch-env.sh
source "${ROOT_DIR}/build/arch-env.sh"

OUT_DIR="${OUT_DIR:-${ROOT_DIR}/out/debs/${DEB_ARCH}}"
BIN_DIR="${BIN_DIR:-${ROOT_DIR}/out/bin/${DEB_ARCH}}"
DISTRO_VERSION="$(tr -d '[:space:]' < "${ROOT_DIR}/VERSION")"

mkdir -p "$OUT_DIR"
rm -f "${OUT_DIR}"/monknux-*.deb
STAGE_ROOT=$(mktemp -d)
trap 'rm -rf "$STAGE_ROOT"' EXIT

build_pkg() {
    local pkg_dir="$1"
    local pkg_name
    pkg_name=$(basename "$pkg_dir")
    local stage="${STAGE_ROOT}/${pkg_name}"

    echo "==> Building package: ${pkg_name} (${DISTRO_VERSION}, ${DEB_ARCH})"
    cp -a "$pkg_dir" "$stage"

    # Stamp centralized VERSION and ARCH into control, os-release, MOTD, and GRUB defaults
    sed -i -e "s/@VERSION@/${DISTRO_VERSION}/g" -e "s/@ARCH@/${DEB_ARCH}/g" "${stage}/DEBIAN/control"
    if [ -f "${stage}/usr/lib/os-release" ]; then
        sed -i "s/@VERSION@/${DISTRO_VERSION}/g" "${stage}/usr/lib/os-release"
    fi
    if [ -f "${stage}/etc/update-motd.d/10-monknux" ]; then
        sed -i "s/@VERSION@/${DISTRO_VERSION}/g" "${stage}/etc/update-motd.d/10-monknux"
    fi
    if [ "$DEB_ARCH" = "arm64" ] && [ -f "${stage}/etc/default/grub.d/99-monknux.cfg" ]; then
        cat > "${stage}/etc/default/grub.d/99-monknux.cfg" <<'EOF'
# Keep GRUB_DISTRIBUTOR="Debian" so Debian's signed grub-efi-*-signed (hardcoded /EFI/debian prefix)
# and shim-signed/grub-* postinst hooks always agree on /boot/efi/EFI/debian.
GRUB_DISTRIBUTOR="Debian"
GRUB_TIMEOUT=2
GRUB_CMDLINE_LINUX_DEFAULT="quiet"
GRUB_CMDLINE_LINUX="console=tty0 console=ttyAMA0,115200n8"
GRUB_TERMINAL="console"
EOF
    fi

    # Inject compiled Rust monknuxctl into monknux-base
    if [ "$pkg_name" = "monknux-base" ]; then
        local cli_bin=""
        for candidate in \
            "${BIN_DIR}/monknuxctl" \
            "${ROOT_DIR}/target/${RUST_TARGET}/release/monknuxctl"; do
            if [ -x "$candidate" ]; then
                cli_bin="$candidate"
                break
            fi
        done
        if [ -z "$cli_bin" ]; then
            echo "ERROR: monknuxctl binary for ${DEB_ARCH} (${RUST_TARGET}) not found. Run 'make ARCH=${DEB_ARCH} rust-bins' first." >&2
            exit 1
        fi
        mkdir -p "${stage}/usr/bin"
        install -m 0755 "$cli_bin" "${stage}/usr/bin/monknuxctl"

        # Embed official Monknux OS public GPG keyring for apt.monknux.monkey.eng.br
        local keyring_src="${ROOT_DIR}/site/monknux-release.asc"
        if [ ! -f "$keyring_src" ] || ! grep -q '^-----BEGIN PGP PUBLIC KEY BLOCK-----' "$keyring_src" || grep -qi 'PRIVATE KEY' "$keyring_src"; then
            echo "ERROR: Invalid or missing public release keyring: ${keyring_src}" >&2
            exit 1
        fi
        mkdir -p "${stage}/usr/share/keyrings"
        install -m 0644 "$keyring_src" "${stage}/usr/share/keyrings/monknux-archive-keyring.asc"
    fi

    # Install MIT copyright notice (and third-party notices for monknux-base)
    mkdir -p "${stage}/usr/share/doc/${pkg_name}"
    install -m 0644 "${ROOT_DIR}/LICENSE" "${stage}/usr/share/doc/${pkg_name}/copyright"
    if [ "$pkg_name" = "monknux-base" ] && [ -f "${ROOT_DIR}/THIRD-PARTY-LICENSES.md" ]; then
        install -m 0644 "${ROOT_DIR}/THIRD-PARTY-LICENSES.md" "${stage}/usr/share/doc/${pkg_name}/THIRD-PARTY-LICENSES.md"
    fi

    chmod 0755 "${stage}" "${stage}/DEBIAN"
    chmod 0644 "${stage}/DEBIAN/control"
    if [ -f "${stage}/DEBIAN/conffiles" ]; then
        chmod 0644 "${stage}/DEBIAN/conffiles"
    fi
    for script in preinst postinst prerm postrm; do
        if [ -f "${stage}/DEBIAN/${script}" ]; then
            chmod 0755 "${stage}/DEBIAN/${script}"
        fi
    done

    if [ -d "${stage}/etc/update-motd.d" ]; then
        chmod 0755 "${stage}/etc/update-motd.d"/*
    fi
    if [ -d "${stage}/etc/grub.d" ]; then
        chmod 0755 "${stage}/etc/grub.d"/*
    fi
    if [ -d "${stage}/usr/bin" ]; then
        chmod 0755 "${stage}/usr/bin"/*
    fi

    dpkg-deb --root-owner-group --build "$stage" "${OUT_DIR}/${pkg_name}.deb"
}

for pkg_dir in "${ROOT_DIR}"/packages/monknux-*; do
    [ -d "$pkg_dir" ] || continue
    build_pkg "$pkg_dir"
done

FWBULL_DEB=""
if [ -f "${ROOT_DIR}/.cache/debs/${DEB_ARCH}/fwbull.deb" ]; then
    FWBULL_DEB="${ROOT_DIR}/.cache/debs/${DEB_ARCH}/fwbull.deb"
elif [ "$DEB_ARCH" = "amd64" ] && [ -f "${ROOT_DIR}/.cache/debs/fwbull.deb" ]; then
    FWBULL_DEB="${ROOT_DIR}/.cache/debs/fwbull.deb"
fi

if [ -n "$FWBULL_DEB" ]; then
    echo "==> Including fwbull.deb (${DEB_ARCH}) in ${OUT_DIR}"
    cp "$FWBULL_DEB" "${OUT_DIR}/fwbull.deb"
fi

echo "==> Generating local Packages index in ${OUT_DIR}"
(
    cd "$OUT_DIR"
    dpkg-scanpackages --multiversion . /dev/null > Packages
    gzip -9c Packages > Packages.gz
)

echo "==> Built packages:"
ls -lh "${OUT_DIR}"/*.deb
