#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="${ROOT_DIR:-/work}"
# shellcheck source=build/arch-env.sh
source "${ROOT_DIR}/build/arch-env.sh"
DISTRO_VERSION="$(tr -d '[:space:]' < "${ROOT_DIR}/VERSION")"

echo "============================================================"
echo "==> Building all 4 Monknux OS ${DISTRO_VERSION} VPS flavors (${IMG_ARCH})"
echo "============================================================"

for spec in "base:3" "secure:3" "docker:4" "podman:4"; do
    flavor="${spec%%:*}"
    size="${spec##*:}"
    target="${ROOT_DIR}/out/vps/monknux-os-${DISTRO_VERSION}-vps-${flavor}-${IMG_ARCH}.qcow2"
    if [ "${FORCE:-0}" != "1" ] && [ -f "$target" ]; then
        echo "==> Skipping existing ${target} (set FORCE=1 to rebuild)"
        continue
    fi
    ARCH="${DEB_ARCH}" REBUILD_ROOTFS=1 bash "${ROOT_DIR}/build/build-vps.sh" "$flavor" "$size"
done

echo ""
echo "==> All Monknux OS ${DISTRO_VERSION} (${IMG_ARCH}) VPS flavors built:"
ls -lh "${ROOT_DIR}/out/vps/monknux-os-${DISTRO_VERSION}"*-"${IMG_ARCH}".qcow2
(
    cd "${ROOT_DIR}/out/vps"
    sha256sum "monknux-os-${DISTRO_VERSION}"-*.qcow2 > SHA256SUMS
)
echo "==> Wrote ${ROOT_DIR}/out/vps/SHA256SUMS"
