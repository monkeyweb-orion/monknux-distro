#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="${ROOT_DIR:-/work}"
OUT_DIR="${OUT_DIR:-${ROOT_DIR}/out/debs}"
BIN_DIR="${BIN_DIR:-${ROOT_DIR}/out/bin}"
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

    echo "==> Building package: ${pkg_name} (${DISTRO_VERSION})"
    cp -a "$pkg_dir" "$stage"

    # Stamp centralized VERSION into control, os-release, and MOTD
    sed -i "s/@VERSION@/${DISTRO_VERSION}/g" "${stage}/DEBIAN/control"
    if [ -f "${stage}/usr/lib/os-release" ]; then
        sed -i "s/@VERSION@/${DISTRO_VERSION}/g" "${stage}/usr/lib/os-release"
    fi
    if [ -f "${stage}/etc/update-motd.d/10-monknux" ]; then
        sed -i "s/@VERSION@/${DISTRO_VERSION}/g" "${stage}/etc/update-motd.d/10-monknux"
    fi

    # Inject compiled Rust monknuxctl into monknux-base
    if [ "$pkg_name" = "monknux-base" ]; then
        local cli_bin=""
        for candidate in \
            "${BIN_DIR}/monknuxctl" \
            "${ROOT_DIR}/target/x86_64-unknown-linux-musl/release/monknuxctl" \
            "${ROOT_DIR}/target/release/monknuxctl"; do
            if [ -x "$candidate" ]; then
                cli_bin="$candidate"
                break
            fi
        done
        if [ -z "$cli_bin" ]; then
            echo "ERROR: monknuxctl binary not found. Run 'make rust-bins' first." >&2
            exit 1
        fi
        mkdir -p "${stage}/usr/bin"
        install -m 0755 "$cli_bin" "${stage}/usr/bin/monknuxctl"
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
    if [ -d "${stage}/usr/bin" ]; then
        chmod 0755 "${stage}/usr/bin"/*
    fi

    dpkg-deb --root-owner-group --build "$stage" "${OUT_DIR}/${pkg_name}.deb"
}

for pkg_dir in "${ROOT_DIR}"/packages/monknux-*; do
    [ -d "$pkg_dir" ] || continue
    build_pkg "$pkg_dir"
done

if [ -f "${ROOT_DIR}/.cache/debs/fwbull.deb" ]; then
    echo "==> Including fwbull.deb in ${OUT_DIR}"
    cp "${ROOT_DIR}/.cache/debs/fwbull.deb" "${OUT_DIR}/fwbull.deb"
fi

echo "==> Generating local Packages index in ${OUT_DIR}"
(
    cd "$OUT_DIR"
    dpkg-scanpackages --multiversion . /dev/null > Packages
    gzip -9c Packages > Packages.gz
)

echo "==> Built packages:"
ls -lh "${OUT_DIR}"/*.deb
