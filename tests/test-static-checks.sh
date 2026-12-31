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
# Menu titles say Monknux (grub-mkconfig), while grub-install/postinst scripts still read Debian
GRUB_CFG_SRC="${ROOT_DIR}/packages/monknux-base/etc/default/grub.d/99-monknux.cfg"
# shellcheck disable=SC2016
GRUB_READ='set -e; . "$1"; echo "$GRUB_DISTRIBUTOR"'
if [ "$(env -u grub_mkconfig_dir sh -c "$GRUB_READ" sh "$GRUB_CFG_SRC")" != "Debian" ] ||
    [ "$(grub_mkconfig_dir=/etc/grub.d sh -c "$GRUB_READ" sh "$GRUB_CFG_SRC")" != "Monknux" ]; then
    echo "ERROR: 99-monknux.cfg must give 'Monknux' to grub-mkconfig and 'Debian' to everything else" >&2
    exit 1
fi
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
for marker in shimx64.efi.signed gcdx64.efi.signed mmx64.efi.signed shimaa64.efi.signed gcdaa64.efi.signed mmaa64.efi.signed '.disk/info' 'MONKNUX_LIVE_SECURE_BOOT=' 'xorriso -as mkisofs'; do
    grep -Fq "$marker" "${ROOT_DIR}/build/build-iso.sh" || {
        echo "ERROR: build/build-iso.sh missing Signed UEFI Secure Boot Live ISO invariant '${marker}'" >&2
        exit 1
    }
done
if grep -Eq 'resolve_target_file /usr/lib/shim/(fb|mm)(x64|aa64)\.efi[^.]' "${ROOT_DIR}/build/build-iso.sh"; then
    echo "ERROR: build/build-iso.sh must never stage unsigned fb*.efi or mm*.efi in the Live ISO ESP" >&2
    exit 1
fi
grep -Fq 'MONKNUX_LIVE_SECURE_BOOT=1' "${ROOT_DIR}/tests/test-iso-offline.sh" || {
    echo "ERROR: tests/test-iso-offline.sh must verify MONKNUX_LIVE_SECURE_BOOT=1 when Secure Boot is active" >&2
    exit 1
}
echo "  [ok] GRUB Secure Boot (/EFI/debian), Signed UEFI Secure Boot Live ISO, and grub-cloud-amd64 invariants"

# 4b. Verify DigitalOcean cloud-init datasource ordering (ConfigDrive before NoCloud) and DHCP UDP 67 in fwbull profiles
if ! grep -Eq 'datasource_list:[[:space:]]*\[ConfigDrive,[[:space:]]*NoCloud' "${ROOT_DIR}/build/build-rootfs.sh"; then
    echo "ERROR: build/build-rootfs.sh must list ConfigDrive before NoCloud in datasource_list (DigitalOcean requirement)" >&2
    exit 1
fi
for prof in "${ROOT_DIR}"/packages/monknux-firewall/usr/share/monknux/fwbull-profiles/*.toml; do
    if ! grep -Eq '^udp_out[[:space:]]*=[[:space:]]*\[[^]]*\b67\b' "$prof"; then
        echo "ERROR: ${prof} must allow outbound UDP port 67 in udp_out for DHCP lease renewals" >&2
        exit 1
    fi
done
echo "  [ok] cloud-init ConfigDrive-before-NoCloud ordering and fwbull DHCP UDP 67 outbound rules"

# 4c. Verify fwbull/monknux-firewall postinst validate config, restart service, and log failures;
#     and verify release.yml publish-apt never silently skips publishing with exit 0.
for f in "${ROOT_DIR}/build/build-fwbull.sh" "${ROOT_DIR}/packages/monknux-firewall/DEBIAN/postinst"; do
    grep -Fq '/usr/sbin/fwbull dry-run' "$f" || {
        echo "ERROR: ${f} must validate fwbull config with '/usr/sbin/fwbull dry-run' before restarting" >&2
        exit 1
    }
    grep -Fq 'systemctl try-restart fwbull.service' "$f" || {
        echo "ERROR: ${f} must restart active fwbull.service on upgrade via 'systemctl try-restart fwbull.service'" >&2
        exit 1
    }
    grep -Fq 'logger -t' "$f" || {
        echo "ERROR: ${f} must log failures to syslog/journald via logger" >&2
        exit 1
    }
done
bash -n "${ROOT_DIR}/build/build-fwbull.sh"
if grep -Fq 'skipping APT repository update' "${ROOT_DIR}/.github/workflows/release.yml"; then
    echo "ERROR: .github/workflows/release.yml publish-apt must fail loudly instead of silently skipping APT publication" >&2
    exit 1
fi
echo "  [ok] fwbull upgrade validation/restart/logging and fail-loud publish-apt invariants"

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
    for script in "${pkg}"/DEBIAN/postinst "${pkg}"/DEBIAN/postrm "${pkg}"/DEBIAN/preinst "${pkg}"/DEBIAN/prerm "${pkg}"/etc/update-motd.d/* "${pkg}"/etc/grub.d/*; do
        [ -f "$script" ] || continue
        sh -n "$script"
    done
done
test -x "${ROOT_DIR}/packages/monknux-base/etc/grub.d/41_monknux_snapshots"
test -x "${ROOT_DIR}/packages/monknux-base/etc/grub.d/06_monknux_theme"
grep -Fxq '/etc/grub.d/06_monknux_theme' "${ROOT_DIR}/packages/monknux-base/DEBIAN/conffiles"
grep -Fxq 'set menu_color_highlight=black/cyan' <<< "$(sh "${ROOT_DIR}/packages/monknux-base/etc/grub.d/06_monknux_theme")"
grep -Fq '/etc/grub.d/41_monknux_snapshots' "${ROOT_DIR}/packages/monknux-base/DEBIAN/conffiles"
grep -Fq "Monknux OS Snapshots (Recovery)" "${ROOT_DIR}/packages/monknux-base/etc/grub.d/41_monknux_snapshots"
# An unconfirmed `fw --confirm` change is undone at boot by a unit that fwbull.service pulls in
FW_ROLLBACK_DIR="${ROOT_DIR}/packages/monknux-base/usr/lib/systemd/system"
test -f "${FW_ROLLBACK_DIR}/monknux-fw-rollback.service"
test "$(readlink "${FW_ROLLBACK_DIR}/fwbull.service.wants/monknux-fw-rollback.service")" = "../monknux-fw-rollback.service"
# Inbound rules are loaded before the network, then handed over to fwbull
for unit in monknux-fw-early monknux-fw-early-release; do
    test -f "${FW_ROLLBACK_DIR}/${unit}.service"
    test "$(readlink "${FW_ROLLBACK_DIR}/fwbull.service.wants/${unit}.service")" = "../${unit}.service"
done
grep -q '^Before=network-pre.target ' "${FW_ROLLBACK_DIR}/monknux-fw-early.service"
for scope in all default '*'; do
    grep -Fxq "net.ipv4.conf.${scope}.send_redirects = 0" "${ROOT_DIR}/packages/monknux-firewall/etc/sysctl.d/99-monknux-security.conf"
done
test -s "${ROOT_DIR}/packages/monknux-base/usr/share/monknux/motd"
test -f "${ROOT_DIR}/docs/RECOVERY.md"
test -f "${ROOT_DIR}/docs/PROVIDER-COMPATIBILITY.md"
bash -n "${ROOT_DIR}/tests/test-qemu-upgrade.sh"
bash -n "${ROOT_DIR}/tests/test-image-security.sh"
bash -n "${ROOT_DIR}/tests/verify-provider.sh"
bash -n "${ROOT_DIR}/build/generate-sbom.sh"
bash -n "${ROOT_DIR}/build/scan-sbom-cves.sh"

# Functional test for 41_monknux_snapshots GRUB generator (mocked Btrfs root + pretty metadata)
GRUB_SNAP_TMP="$(mktemp -d)"
mkdir -p "${GRUB_SNAP_TMP}/bin" "${GRUB_SNAP_TMP}/snaps/20261226-120000-apt/boot" "${GRUB_SNAP_TMP}/snaps/.meta"
touch "${GRUB_SNAP_TMP}/snaps/20261226-120000-apt/boot/vmlinuz-6.12.27-amd64" \
      "${GRUB_SNAP_TMP}/snaps/20261226-120000-apt/boot/initrd.img-6.12.27-amd64"
cat > "${GRUB_SNAP_TMP}/snaps/.meta/20261226-120000-apt.json" <<'EOF'
{
  "id": "20261226-120000-apt",
  "created_at": "2026-12-26T12:00:00Z",
  "trigger": "apt",
  "kernel": "6.12.27-amd64"
}
EOF
cat > "${GRUB_SNAP_TMP}/bin/findmnt" <<'EOF'
#!/bin/sh
case "$*" in
  *FSTYPE*) echo btrfs ;;
  *UUID*) echo 11111111-2222-3333-4444-555555555555 ;;
esac
EOF
cat > "${GRUB_SNAP_TMP}/bin/mountpoint" <<'EOF'
#!/bin/sh
exit 1
EOF
chmod 0755 "${GRUB_SNAP_TMP}/bin/findmnt" "${GRUB_SNAP_TMP}/bin/mountpoint"
GRUB_SNAP_OUT="$(PATH="${GRUB_SNAP_TMP}/bin:${PATH}" \
    MONKNUX_SNAPSHOT_DIR="${GRUB_SNAP_TMP}/snaps" \
    GRUB_CMDLINE_LINUX="console=tty0 console=ttyS0,115200n8" \
    GRUB_CMDLINE_LINUX_DEFAULT="quiet" \
    sh "${ROOT_DIR}/packages/monknux-base/etc/grub.d/41_monknux_snapshots")"
rm -rf "${GRUB_SNAP_TMP}"
grep -Fq "submenu 'Monknux OS Snapshots (Recovery)'" <<< "$GRUB_SNAP_OUT"
grep -Fq "(apt, 2026-12-26T12:00:00Z)" <<< "$GRUB_SNAP_OUT"
grep -Fq "rootflags=subvol=@snapshots/20261226-120000-apt" <<< "$GRUB_SNAP_OUT"
echo "  [ok] Debian package conffiles, GRUB snapshot boot generator, recovery guide, and QEMU upgrade script syntax"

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

# 6b. Verify SPDX 2.3 & CycloneDX 1.5 SBOM generation, SLSA release attestations, and frozen v1 JSON schemas
mkdir -p "${TMP_DIR}/out/sbom"
printf 'monknux-base\t%s\tamd64\tmonknux-base\tMonknux OS\n' "${DISTRO_VERSION}" \
    > "${TMP_DIR}/out/sbom/dpkg-vps-secure-x86_64.tsv"
printf 'libc6\t2.41-12\tamd64\tglibc (2.41-12)\tGNU Libc Maintainers\n' \
    >> "${TMP_DIR}/out/sbom/dpkg-vps-secure-x86_64.tsv"
env ROOT_DIR="${ROOT_DIR}" OUT_DIR="${TMP_DIR}/out" bash "${ROOT_DIR}/build/generate-sbom.sh" >/dev/null
SPDX_FILE="${TMP_DIR}/out/monknux-os-${DISTRO_VERSION}-sbom.spdx.json"
CDX_FILE="${TMP_DIR}/out/monknux-os-${DISTRO_VERSION}-sbom.cdx.json"
test -s "$SPDX_FILE"
test -s "$CDX_FILE"
python3 - "$SPDX_FILE" "$CDX_FILE" "${ROOT_DIR}/schemas/v1" <<'PYEOF'
import glob, json, os, sys

spdx_path, cdx_path, schema_dir = sys.argv[1:4]
spdx = json.load(open(spdx_path, encoding="utf-8"))
assert spdx["spdxVersion"] == "SPDX-2.3", spdx["spdxVersion"]
assert spdx["dataLicense"] == "CC0-1.0"
assert any(p["name"].endswith(".iso") and p.get("checksums") for p in spdx["packages"])
assert any(
    any(r["referenceLocator"].startswith("pkg:cargo/") for r in p.get("externalRefs", []))
    for p in spdx["packages"]
)
assert any(
    any(r["referenceLocator"].startswith("pkg:deb/monknux/monknux-base@") for r in p.get("externalRefs", []))
    for p in spdx["packages"]
)
assert any(
    any("distro=debian-13" in r["referenceLocator"] for r in p.get("externalRefs", []))
    for p in spdx["packages"]
)

cdx = json.load(open(cdx_path, encoding="utf-8"))
assert cdx["bomFormat"] == "CycloneDX"
assert cdx["specVersion"] == "1.5"
assert any(c.get("type") == "operating-system" and c.get("name") == "debian" and c.get("version") == "13" for c in cdx["components"])
assert any(c.get("type") == "file" and c.get("hashes") for c in cdx["components"])
assert any(c.get("purl", "").startswith("pkg:cargo/") for c in cdx["components"])
assert any(c.get("purl", "").startswith("pkg:deb/monknux/monknux-base@") for c in cdx["components"])
libc = next(c for c in cdx["components"] if c.get("name") == "libc6")
assert "distro=debian-13" in libc.get("purl", ""), libc
props = {p["name"]: p["value"] for p in libc.get("properties", [])}
assert props.get("aquasecurity:trivy:SrcName") == "glibc", props
assert props.get("aquasecurity:trivy:SrcVersion") == "2.41-12", props

expected_schemas = {
    "install-config.schema.json",
    "monknux-install-validate.schema.json",
    "monknuxctl-status.schema.json",
    "monknuxctl-doctor.schema.json",
    "monknuxctl-doctor-checks.schema.json",
    "monknuxctl-snapshot-list.schema.json",
}
found = {os.path.basename(p) for p in glob.glob(os.path.join(schema_dir, "*.schema.json"))}
assert expected_schemas.issubset(found), f"Missing schemas: {expected_schemas - found}"
for name in sorted(expected_schemas):
    doc = json.load(open(os.path.join(schema_dir, name), encoding="utf-8"))
    assert doc.get("$schema") == "https://json-schema.org/draft/2020-12/schema", name
    assert doc.get("$id", "").startswith("https://monknux.monkey.eng.br/schemas/v1/"), name
PYEOF
env ROOT_DIR="${ROOT_DIR}" OUT_DIR="${TMP_DIR}/out" bash "${ROOT_DIR}/build/generate-checksums.sh" >/dev/null
grep -Fq "monknux-os-${DISTRO_VERSION}-sbom.spdx.json" "${TMP_DIR}/out/SHA256SUMS"
grep -Fq "monknux-os-${DISTRO_VERSION}-sbom.cdx.json" "${TMP_DIR}/out/SHA256SUMS"
for marker in 'actions/attest-build-provenance@v2' 'actions/attest-sbom@v2' 'id-token: write' 'attestations: write' 'scan-sbom-cves.sh' 'test-image-security.sh'; do
    grep -Fq "$marker" "${ROOT_DIR}/.github/workflows/release.yml" || {
        echo "ERROR: .github/workflows/release.yml missing security/attestation setting '${marker}'" >&2
        exit 1
    }
done
for wf in "${ROOT_DIR}/.github/workflows/ci.yml" "${ROOT_DIR}/.github/workflows/qemu-e2e.yml"; do
    grep -Fq 'scan-sbom-cves.sh' "$wf" || {
        echo "ERROR: ${wf} missing Trivy SBOM CVE scan (scan-sbom-cves.sh)" >&2
        exit 1
    }
done
for qtest in "${ROOT_DIR}/tests/smoke-test.sh" "${ROOT_DIR}/tests/test-iso-offline.sh" "${ROOT_DIR}/tests/test-qemu-upgrade.sh"; do
    grep -Eq 'fail\\?": 0' "$qtest" || {
        echo "ERROR: ${qtest} must enforce monknuxctl doctor fail == 0" >&2
        exit 1
    }
done
echo "  [ok] SPDX 2.3 / CycloneDX 1.5 SBOMs, Trivy CVE scans, SLSA attestations, image security suite, and frozen v1 JSON schemas"

# 7. Verify Monknux signed APT repository client config and auto-upgrades
MONKNUX_SOURCES="${ROOT_DIR}/packages/monknux-base/etc/apt/sources.list.d/monknux.sources"
test -f "$MONKNUX_SOURCES"
grep -Fq 'URIs: https://apt.monknux.monkey.eng.br' "$MONKNUX_SOURCES"
grep -Fq 'Suites: trixie' "$MONKNUX_SOURCES"
grep -Fq 'Signed-By: /usr/share/keyrings/monknux-archive-keyring.asc' "$MONKNUX_SOURCES"
grep -Fq '/etc/apt/sources.list.d/monknux.sources' "${ROOT_DIR}/packages/monknux-base/DEBIAN/conffiles"
grep -Fq "\"origin=Monknux,codename=\${distro_codename}\"" "${ROOT_DIR}/packages/monknux-firewall/etc/apt/apt.conf.d/99-monknux-auto-upgrades"
if command -v apt-config >/dev/null 2>&1; then
    apt-config -c "${ROOT_DIR}/packages/monknux-firewall/etc/apt/apt.conf.d/99-monknux-auto-upgrades" dump >/dev/null
fi
bash -n "${ROOT_DIR}/build/build-apt-repo.sh"
bash -n "${ROOT_DIR}/build/publish-apt-repo.sh"
bash -n "${ROOT_DIR}/tests/test-apt-upgrade.sh"
# The deploy stamps every script, stylesheet, and data file so no cached copy outlives a release
SITE_TMP="$(mktemp -d)"
cp -a "${ROOT_DIR}/site/." "${SITE_TMP}/"
bash "${ROOT_DIR}/build/stamp-site-assets.sh" "$SITE_TMP" test123
grep -Fq '<script src="app.js?v=test123" defer>' "${SITE_TMP}/index.html"
grep -Fq '<link rel="stylesheet" href="/styles.css?v=test123" />' "${SITE_TMP}/404.html"
if command -v node >/dev/null 2>&1; then
    node --check "${SITE_TMP}/docs.js"
    node --check "${SITE_TMP}/hardening-rules.js"
fi
rm -rf "$SITE_TMP"
echo "  [ok] site assets are stamped at deploy"
test -f "${ROOT_DIR}/site/privacy.html"
test -f "${ROOT_DIR}/site/security.html"
test -f "${ROOT_DIR}/site/security.js"
if command -v node >/dev/null 2>&1; then
    node - "${ROOT_DIR}/site/hardening-rules.json" "${ROOT_DIR}/site/hardening-rules.html" <<'JSEOF'
const fs = require("fs");
const assert = require("assert");
const { rules, reasons } = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const html = fs.readFileSync(process.argv[3], "utf8");
const count = (source, decision) =>
  rules.filter((r) => (!source || r.source === source) && (!decision || r.decision === decision)).length;
assert.strictEqual(new Set(rules.map((r) => r.id)).size, rules.length, "duplicate rule id");
const decisions = ["basic", "reinforced", "maximum", "report", "alternative", "not-applicable", "not-adopted"];
for (const r of rules) {
  assert(decisions.includes(r.decision), `${r.id}: unknown decision`);
  assert([null, "planned", "implemented", "verified"].includes(r.status), `${r.id}: unknown status`);
  for (const l of ["en", "pt", "es", "fr"]) assert(reasons[r.reason]?.[l], `${r.id}: missing ${l} reason`);
}
for (const d of [...decisions, ""]) {
  const row = html.split("<tr>").find((t) => t.includes(d ? `data-sec-i18n="d_${d}"` : 'colspan="2"'));
  const shown = [...row.matchAll(/<td class="num">(\d+)</g)].map((m) => Number(m[1]));
  assert.deepStrictEqual(shown, [count("anssi", d), count("stig", d), count("", d)], `summary row ${d || "total"}`);
}
const tiles = {
  total: rules.length,
  follow: count("", "basic") + count("", "reinforced") + count("", "maximum"),
  implemented: rules.filter((r) => r.status === "implemented").length,
  "not-adopted": count("", "not-adopted"),
};
for (const [id, expected] of Object.entries(tiles)) {
  assert(html.includes(`<strong id="stat-${id}">${expected}</strong>`), `summary tile ${id} should be ${expected}`);
}
JSEOF
    echo "  [ok] site/hardening-rules.json (unique IDs, translations, and summary counts)"
fi
test -f "${ROOT_DIR}/site/consent.js"
if grep -rn 'googletagmanager\.com' "${ROOT_DIR}/site"/*.html >/dev/null 2>&1; then
    echo "ERROR: site/*.html must not load Google Tag Manager unconditionally (use consent.js opt-in)" >&2
    exit 1
fi
echo "  [ok] Monknux signed APT client config, auto-upgrades origin, LGPD consent gate, and script syntax"

# 8. End-to-end signed APT repository integration test (build-apt-repo.sh + GPG + real apt-get update)
if command -v apt-ftparchive >/dev/null 2>&1 && command -v dpkg-deb >/dev/null 2>&1 && command -v gpg >/dev/null 2>&1; then
    APT_TEST_DIR="${TMP_DIR}/apt-e2e"
    mkdir -p "${APT_TEST_DIR}/debs/amd64" "${APT_TEST_DIR}/debs/arm64" "${APT_TEST_DIR}/gnupg"
    chmod 700 "${APT_TEST_DIR}/gnupg"

    # Create ephemeral Ed25519 signing key for isolated E2E test
    gpg --homedir "${APT_TEST_DIR}/gnupg" --batch --passphrase '' \
        --quick-generate-key "Monknux APT Test <test@monknux.invalid>" ed25519 sign never >/dev/null 2>&1
    gpg --homedir "${APT_TEST_DIR}/gnupg" --batch --armor --export \
        > "${APT_TEST_DIR}/test-pub.asc"

    make_dummy_deb() {
        local pkg="$1" ver="$2" arch="$3" out_deb="$4" body="$5"
        local stage="${APT_TEST_DIR}/stage-${pkg}-${arch}-${body}"
        mkdir -p "${stage}/DEBIAN" "${stage}/usr/share/${pkg}"
        printf '%s\n' "$body" > "${stage}/usr/share/${pkg}/marker"
        cat > "${stage}/DEBIAN/control" <<EOF
Package: ${pkg}
Version: ${ver}
Section: admin
Priority: optional
Architecture: ${arch}
Maintainer: Test <test@monknux.invalid>
Description: Test package ${pkg}
EOF
        chmod 0755 "$stage" "${stage}/DEBIAN"
        chmod 0644 "${stage}/DEBIAN/control"
        dpkg-deb --root-owner-group --build "$stage" "$out_deb" >/dev/null
    }

    for arch in amd64 arm64; do
        make_dummy_deb monknux-base "${DISTRO_VERSION}" "$arch" "${APT_TEST_DIR}/debs/${arch}/monknux-base.deb" "v1"
        make_dummy_deb fwbull "0.5.0+git20261223.deadbeef" "$arch" "${APT_TEST_DIR}/debs/${arch}/fwbull.deb" "v1"
    done

    env \
        GNUPGHOME="${APT_TEST_DIR}/gnupg" \
        DEBS_ROOT="${APT_TEST_DIR}/debs" \
        REPO_DIR="${APT_TEST_DIR}/repo" \
        PUBKEY_SRC="${APT_TEST_DIR}/test-pub.asc" \
        SIGN_GPG=1 \
        bash "${ROOT_DIR}/build/build-apt-repo.sh" >/dev/null

    test -f "${APT_TEST_DIR}/repo/pool/main/m/monknux-base/monknux-base_${DISTRO_VERSION}_amd64.deb"
    test -f "${APT_TEST_DIR}/repo/pool/main/m/monknux-base/monknux-base_${DISTRO_VERSION}_arm64.deb"
    test -f "${APT_TEST_DIR}/repo/pool/main/f/fwbull/fwbull_0.5.0+git20261223.deadbeef_amd64.deb"
    test -f "${APT_TEST_DIR}/repo/dists/trixie/InRelease"
    test -f "${APT_TEST_DIR}/repo/dists/trixie/Release.gpg"
    test -f "${APT_TEST_DIR}/repo/monknux-archive-keyring.asc"
    test -f "${APT_TEST_DIR}/repo/index.html"
    grep -Fq 'Origin: Monknux' "${APT_TEST_DIR}/repo/dists/trixie/Release"
    grep -Fq 'Codename: trixie' "${APT_TEST_DIR}/repo/dists/trixie/Release"
    grep -Fxq 'Acquire-By-Hash: yes' "${APT_TEST_DIR}/repo/dists/trixie/Release"

    # Immutability guard: modifying a .deb with the same version must fail by default
    ORIG_BASE_SHA="$(sha256sum "${APT_TEST_DIR}/repo/pool/main/m/monknux-base/monknux-base_${DISTRO_VERSION}_amd64.deb" | awk '{print $1}')"
    ORIG_FWBULL_SHA="$(sha256sum "${APT_TEST_DIR}/repo/pool/main/f/fwbull/fwbull_0.5.0+git20261223.deadbeef_amd64.deb" | awk '{print $1}')"
    make_dummy_deb monknux-base "${DISTRO_VERSION}" amd64 "${APT_TEST_DIR}/debs/amd64/monknux-base.deb" "tampered"
    if env GNUPGHOME="${APT_TEST_DIR}/gnupg" DEBS_ROOT="${APT_TEST_DIR}/debs" REPO_DIR="${APT_TEST_DIR}/repo" PUBKEY_SRC="${APT_TEST_DIR}/test-pub.asc" SIGN_GPG=1 \
        bash "${ROOT_DIR}/build/build-apt-repo.sh" >/dev/null 2>&1; then
        echo "ERROR: build-apt-repo.sh allowed silent overwrite of an existing pool .deb!" >&2
        exit 1
    fi

    # Scoped KEEP_EXISTING=1 (default KEEP_EXISTING_PACKAGES=fwbull) MUST still fail on unbumped monknux-base!
    if env GNUPGHOME="${APT_TEST_DIR}/gnupg" DEBS_ROOT="${APT_TEST_DIR}/debs" REPO_DIR="${APT_TEST_DIR}/repo" PUBKEY_SRC="${APT_TEST_DIR}/test-pub.asc" KEEP_EXISTING=1 SIGN_GPG=1 \
        bash "${ROOT_DIR}/build/build-apt-repo.sh" >/dev/null 2>&1; then
        echo "ERROR: KEEP_EXISTING=1 silently ignored an unbumped monknux-base change (should only allow KEEP_EXISTING_PACKAGES=fwbull by default)!" >&2
        exit 1
    fi

    # Explicit KEEP_EXISTING_PACKAGES opt-in preserves immutable pool bytes for listed packages
    env GNUPGHOME="${APT_TEST_DIR}/gnupg" DEBS_ROOT="${APT_TEST_DIR}/debs" REPO_DIR="${APT_TEST_DIR}/repo" PUBKEY_SRC="${APT_TEST_DIR}/test-pub.asc" KEEP_EXISTING=1 KEEP_EXISTING_PACKAGES="monknux-base fwbull" SIGN_GPG=1 \
        bash "${ROOT_DIR}/build/build-apt-repo.sh" >/dev/null
    KEPT_BASE_SHA="$(sha256sum "${APT_TEST_DIR}/repo/pool/main/m/monknux-base/monknux-base_${DISTRO_VERSION}_amd64.deb" | awk '{print $1}')"
    if [ "$ORIG_BASE_SHA" != "$KEPT_BASE_SHA" ]; then
        echo "ERROR: KEEP_EXISTING=1 modified an existing immutable pool .deb!" >&2
        exit 1
    fi

    # Default KEEP_EXISTING=1 (KEEP_EXISTING_PACKAGES=fwbull) succeeds when only fwbull is rebuilt at the same version
    cp "${APT_TEST_DIR}/repo/pool/main/m/monknux-base/monknux-base_${DISTRO_VERSION}_amd64.deb" "${APT_TEST_DIR}/debs/amd64/monknux-base.deb"
    make_dummy_deb fwbull "0.5.0+git20261223.deadbeef" amd64 "${APT_TEST_DIR}/debs/amd64/fwbull.deb" "rebuilt"
    env GNUPGHOME="${APT_TEST_DIR}/gnupg" DEBS_ROOT="${APT_TEST_DIR}/debs" REPO_DIR="${APT_TEST_DIR}/repo" PUBKEY_SRC="${APT_TEST_DIR}/test-pub.asc" KEEP_EXISTING=1 SIGN_GPG=1 \
        bash "${ROOT_DIR}/build/build-apt-repo.sh" >/dev/null
    KEPT_FWBULL_SHA="$(sha256sum "${APT_TEST_DIR}/repo/pool/main/f/fwbull/fwbull_0.5.0+git20261223.deadbeef_amd64.deb" | awk '{print $1}')"
    if [ "$ORIG_FWBULL_SHA" != "$KEPT_FWBULL_SHA" ]; then
        echo "ERROR: KEEP_EXISTING=1 modified an existing immutable fwbull .deb!" >&2
        exit 1
    fi

    # by-hash: every index is there under its own hash, and Release does not list the copies
    for arch in amd64 arm64; do
        BIN_DIR="${APT_TEST_DIR}/repo/dists/trixie/main/binary-${arch}"
        for algo in SHA256 SHA512; do
            test "$(find "${BIN_DIR}/by-hash/${algo}" -type f | wc -l)" -eq 3
            for index in Packages Packages.gz Packages.xz; do
                cmp "${BIN_DIR}/${index}" "${BIN_DIR}/by-hash/${algo}/$("${algo,,}sum" "${BIN_DIR}/${index}" | cut -d' ' -f1)"
            done
        done
    done
    if grep -Fq 'by-hash/' "${APT_TEST_DIR}/repo/dists/trixie/Release"; then
        echo "ERROR: Release must not list the by-hash copies" >&2
        exit 1
    fi

    # Real apt-get update & apt-cache policy against the signed file:// repo (amd64 + arm64)
    if command -v apt-get >/dev/null 2>&1 && command -v apt-cache >/dev/null 2>&1; then
        for arch in amd64 arm64; do
            APT_CLIENT="${APT_TEST_DIR}/client-${arch}"
            mkdir -p "${APT_CLIENT}/etc/apt/sources.list.d" \
                     "${APT_CLIENT}/etc/apt/apt.conf.d" \
                     "${APT_CLIENT}/etc/apt/preferences.d" \
                     "${APT_CLIENT}/var/lib/apt/lists/partial" \
                     "${APT_CLIENT}/var/cache/apt/archives/partial" \
                     "${APT_CLIENT}/var/lib/dpkg"
            : > "${APT_CLIENT}/var/lib/dpkg/status"
            cat > "${APT_CLIENT}/etc/apt/sources.list.d/monknux.sources" <<EOF
Types: deb
URIs: file://${APT_TEST_DIR}/repo
Suites: trixie
Components: main
Signed-By: ${APT_TEST_DIR}/repo/monknux-archive-keyring.asc
EOF
            apt-get \
                -o "APT::Architecture=${arch}" \
                -o "APT::Architectures::=${arch}" \
                -o "Dir=${APT_CLIENT}" \
                -o "Dir::State::status=${APT_CLIENT}/var/lib/dpkg/status" \
                -o "Dir::Etc::sourcelist=/dev/null" \
                -o "Dir::Etc::sourceparts=${APT_CLIENT}/etc/apt/sources.list.d" \
                update >/dev/null
            POLICY_OUT="$(apt-cache \
                -o "APT::Architecture=${arch}" \
                -o "Dir=${APT_CLIENT}" \
                -o "Dir::State::status=${APT_CLIENT}/var/lib/dpkg/status" \
                -o "Dir::Etc::sourcelist=/dev/null" \
                -o "Dir::Etc::sourceparts=${APT_CLIENT}/etc/apt/sources.list.d" \
                policy monknux-base fwbull)"
            grep -Fq "Candidate: ${DISTRO_VERSION}" <<< "$POLICY_OUT"
            grep -Fq "Candidate: 0.5.0+git20261223.deadbeef" <<< "$POLICY_OUT"
        done
    fi
    echo "  [ok] build/build-apt-repo.sh signed APT E2E (pool, GPG, immutability, apt-get update amd64+arm64)"
else
    echo "  [ok] build/build-apt-repo.sh E2E skipped (apt-ftparchive/dpkg-deb/gpg not installed)"
fi

echo "==> ALL STATIC & INTEGRATION CHECKS PASSED"
