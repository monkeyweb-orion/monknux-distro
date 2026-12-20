#!/usr/bin/env bash
set -euo pipefail

# Fast host-side integration & consistency checks (no Docker/QEMU/root required).
# Covers generate-checksums.sh, GPG public key safety, site version sync,
# GRUB/Secure Boot invariants, and Debian packaging scripts.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DISTRO_VERSION="$(tr -d '[:space:]' < "${ROOT_DIR}/VERSION")"

echo "==> Running Monknux OS static & integration checks (v${DISTRO_VERSION})"

# 1. Verify Cargo.toml matches VERSION
CARGO_VER="$(grep -m1 '^version = ' "${ROOT_DIR}/Cargo.toml" | cut -d'"' -f2)"
if [ "$CARGO_VER" != "$DISTRO_VERSION" ]; then
    echo "ERROR: VERSION (${DISTRO_VERSION}) != Cargo.toml (${CARGO_VER})" >&2
    exit 1
fi
echo "  [ok] VERSION == Cargo.toml (${DISTRO_VERSION})"

# 2. Verify site JS versions & syntax
for pair in \
    "site/app.js:RELEASE_VERSION = \"${DISTRO_VERSION}\"" \
    "site/simulator.js:VERSION = \"${DISTRO_VERSION}\""; do
    rel="${pair%%:*}"
    needle="${pair#*:}"
    if ! grep -Fq "$needle" "${ROOT_DIR}/${rel}"; then
        echo "ERROR: ${rel} does not contain expected '${needle}'" >&2
        exit 1
    fi
done
if command -v node >/dev/null 2>&1; then
    for js in "${ROOT_DIR}"/site/*.js; do
        [ -f "$js" ] || continue
        node --check "$js"
    done
    echo "  [ok] site/*.js syntax (node --check) and version consistency"
else
    echo "  [ok] site JS version consistency (node not installed; skipped syntax check)"
fi

# 3. Verify site/monknux-release.asc is a PGP PUBLIC key (never private!)
PUBKEY="${ROOT_DIR}/site/monknux-release.asc"
if [ ! -f "$PUBKEY" ]; then
    echo "ERROR: Missing public release signing key: ${PUBKEY}" >&2
    exit 1
fi
if ! grep -q '^-----BEGIN PGP PUBLIC KEY BLOCK-----' "$PUBKEY"; then
    echo "ERROR: ${PUBKEY} does not start with a PGP PUBLIC KEY BLOCK" >&2
    exit 1
fi
if grep -qi 'PRIVATE KEY' "$PUBKEY"; then
    echo "ERROR: ${PUBKEY} appears to contain PRIVATE KEY material!" >&2
    exit 1
fi
echo "  [ok] site/monknux-release.asc is a valid PGP public key block"

# 4. Verify UEFI Secure Boot & grub-cloud-amd64 invariants
grep -Fq 'GRUB_DISTRIBUTOR="Debian"' "${ROOT_DIR}/packages/monknux-base/etc/default/grub.d/99-monknux.cfg" || {
    echo "ERROR: 99-monknux.cfg must keep GRUB_DISTRIBUTOR=\"Debian\" for signed Debian EFI GRUB" >&2
    exit 1
}
grep -Fq '/etc/grub.d/enable_cloud' "${ROOT_DIR}/build/build-vps.sh" || {
    echo "ERROR: build/build-vps.sh must create /etc/grub.d/enable_cloud for grub-cloud-amd64" >&2
    exit 1
}
grep -Fq -- '--bootloader-id=debian' "${ROOT_DIR}/build/build-vps.sh" || {
    echo "ERROR: build/build-vps.sh must use --bootloader-id=debian for signed Debian EFI GRUB" >&2
    exit 1
}
grep -Fq '"--bootloader-id=debian"' "${ROOT_DIR}/crates/monknux-core/src/install_engine.rs" || {
    echo "ERROR: install_engine.rs must use --bootloader-id=debian for signed Debian EFI GRUB" >&2
    exit 1
}
echo "  [ok] GRUB Secure Boot (/EFI/debian) and grub-cloud-amd64 invariants"

# 5. Verify Debian package conffiles and maintainer/MOTD shell scripts
for pkg in "${ROOT_DIR}"/packages/monknux-*; do
    test -f "${pkg}/DEBIAN/control"
    if [ -f "${pkg}/DEBIAN/conffiles" ]; then
        while IFS= read -r cf; do
            [ -z "$cf" ] && continue
            if [ ! -f "${pkg}${cf}" ]; then
                echo "ERROR: ${pkg}/DEBIAN/conffiles lists missing file ${cf}" >&2
                exit 1
            fi
        done < "${pkg}/DEBIAN/conffiles"
    fi
    for script in "${pkg}"/DEBIAN/postinst "${pkg}"/DEBIAN/postrm "${pkg}"/DEBIAN/preinst "${pkg}"/DEBIAN/prerm "${pkg}"/etc/update-motd.d/*; do
        [ -f "$script" ] || continue
        sh -n "$script"
    done
done
echo "  [ok] Debian package conffiles and maintainer/MOTD script syntax"

# 6. Integration test for build/generate-checksums.sh (atomic replace + multi-pattern .qcow2/.raw.zst)
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT
mkdir -p "${TMP_DIR}/out/iso" "${TMP_DIR}/out/vps"
printf 'iso-x86\n' > "${TMP_DIR}/out/iso/monknux-os-${DISTRO_VERSION}-x86_64.iso"
printf 'iso-arm\n' > "${TMP_DIR}/out/iso/monknux-os-${DISTRO_VERSION}-aarch64.iso"
printf 'vps-qcow2\n' > "${TMP_DIR}/out/vps/monknux-os-${DISTRO_VERSION}-vps-base-x86_64.qcow2"
printf 'vps-rawzst\n' > "${TMP_DIR}/out/vps/monknux-os-${DISTRO_VERSION}-vps-base-x86_64.raw.zst"
# Pre-create read-only SHA256SUMS files (simulating root-owned 0644 files left by Docker builds)
printf 'stale\n' > "${TMP_DIR}/out/iso/SHA256SUMS"
printf 'stale\n' > "${TMP_DIR}/out/vps/SHA256SUMS"
printf 'stale\n' > "${TMP_DIR}/out/SHA256SUMS"
chmod 0444 "${TMP_DIR}/out/iso/SHA256SUMS" "${TMP_DIR}/out/vps/SHA256SUMS" "${TMP_DIR}/out/SHA256SUMS"

env ROOT_DIR="${ROOT_DIR}" OUT_DIR="${TMP_DIR}/out" bash "${ROOT_DIR}/build/generate-checksums.sh" >/dev/null

(cd "${TMP_DIR}/out/iso" && sha256sum -c SHA256SUMS >/dev/null)
(cd "${TMP_DIR}/out/vps" && sha256sum -c SHA256SUMS >/dev/null)
grep -Fq "monknux-os-${DISTRO_VERSION}-vps-base-x86_64.qcow2" "${TMP_DIR}/out/vps/SHA256SUMS"
grep -Fq "monknux-os-${DISTRO_VERSION}-vps-base-x86_64.raw.zst" "${TMP_DIR}/out/vps/SHA256SUMS"
COUNT="$(wc -l < "${TMP_DIR}/out/SHA256SUMS")"
if [ "$COUNT" -ne 4 ]; then
    echo "ERROR: Expected 4 entries in combined SHA256SUMS, got ${COUNT}" >&2
    exit 1
fi
echo "  [ok] build/generate-checksums.sh atomic replacement & multi-format verification"

echo "==> ALL STATIC & INTEGRATION CHECKS PASSED"
