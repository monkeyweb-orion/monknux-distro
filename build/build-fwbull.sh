#!/usr/bin/env bash
set -euo pipefail

# Build static musl binaries of monkeyweb-orion/fwbull and package .cache/debs/fwbull.deb
# Automatically clones fwbull into .cache/fwbull pinned to FWBULL_REF if not present.

ROOT_DIR="${ROOT_DIR:-$(pwd)}"
SRC_DIR="${ROOT_DIR}/.cache/fwbull"
OUT_DEB_DIR="${ROOT_DIR}/.cache/debs"
FWBULL_REPO="${FWBULL_REPO:-https://github.com/monkeyweb-orion/fwbull.git}"
FWBULL_REF="${FWBULL_REF:-1810694983ed08db1fed3d9e85b0b56df0ec8912}"
TARGET="x86_64-unknown-linux-musl"

if [ ! -d "$SRC_DIR/.git" ]; then
    echo "==> Cloning fwbull from ${FWBULL_REPO} (ref: ${FWBULL_REF})"
    mkdir -p "$(dirname "$SRC_DIR")"
    git clone "$FWBULL_REPO" "$SRC_DIR"
    git -C "$SRC_DIR" checkout --detach "$FWBULL_REF"
else
    CURRENT_REF="$(git -C "$SRC_DIR" rev-parse HEAD 2>/dev/null || echo unknown)"
    if [ "$CURRENT_REF" != "$FWBULL_REF" ]; then
        echo "WARNING: ${SRC_DIR} is at ${CURRENT_REF} (pinned FWBULL_REF is ${FWBULL_REF})." >&2
    fi
fi

CARGO_ARGS=(build --release --target "$TARGET" --features tui)
if [ "${CARGO_OFFLINE:-0}" = "1" ]; then
    CARGO_ARGS+=(--offline)
fi

echo "==> Compiling fwbull static musl binaries (fwbull, fwbulltop, fwbull-api, fwbull-report)"
(
    cd "$SRC_DIR"
    cargo "${CARGO_ARGS[@]}"
)

VERSION=$(grep -m1 '^version = ' "${SRC_DIR}/Cargo.toml" | cut -d'"' -f2)
STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT

mkdir -p \
    "${STAGE}/DEBIAN" \
    "${STAGE}/usr/sbin" \
    "${STAGE}/etc/fwbull/conf.d" \
    "${STAGE}/usr/lib/systemd/system" \
    "${STAGE}/usr/share/doc/fwbull/examples/profiles" \
    "${STAGE}/usr/share/man/man5" \
    "${STAGE}/usr/share/man/man8" \
    "${STAGE}/var/lib/fwbull"

BIN_SRC="${SRC_DIR}/target/${TARGET}/release"
for bin in fwbull fwbulltop fwbull-api fwbull-report; do
    if [ -x "${BIN_SRC}/${bin}" ]; then
        install -m 0755 "${BIN_SRC}/${bin}" "${STAGE}/usr/sbin/${bin}"
    fi
done

install -m 0600 "${SRC_DIR}/fwbull.toml" "${STAGE}/etc/fwbull/fwbull.toml"
for unit in "${SRC_DIR}"/systemd/*.service "${SRC_DIR}"/systemd/*.timer; do
    [ -f "$unit" ] && install -m 0644 "$unit" "${STAGE}/usr/lib/systemd/system/"
done
for prof in "${SRC_DIR}"/examples/profiles/*.toml; do
    [ -f "$prof" ] && install -m 0644 "$prof" "${STAGE}/usr/share/doc/fwbull/examples/profiles/"
done
[ -f "${SRC_DIR}/man/fwbull.8" ] && install -m 0644 "${SRC_DIR}/man/fwbull.8" "${STAGE}/usr/share/man/man8/"
[ -f "${SRC_DIR}/man/fwbull-report.8" ] && install -m 0644 "${SRC_DIR}/man/fwbull-report.8" "${STAGE}/usr/share/man/man8/"
[ -f "${SRC_DIR}/man/fwbull.toml.5" ] && install -m 0644 "${SRC_DIR}/man/fwbull.toml.5" "${STAGE}/usr/share/man/man5/"
[ -f "${SRC_DIR}/README.md" ] && install -m 0644 "${SRC_DIR}/README.md" "${STAGE}/usr/share/doc/fwbull/"

cat > "${STAGE}/DEBIAN/control" <<EOF
Package: fwbull
Version: ${VERSION}
Section: admin
Priority: optional
Architecture: amd64
Maintainer: Fernando Rodrigues <fernando@monkey.eng.br>
Depends: nftables
Recommends: systemd
Description: High-performance host firewall and LFD daemon using nftables
 fwbull is a Rust host-based Linux firewall and Login Failure Daemon (LFD)
 using native nftables, O(1) sets, real-time process monitoring, port auditing,
 and an interactive TUI dashboard (fwbulltop).
EOF

cat > "${STAGE}/DEBIAN/conffiles" <<'EOF'
/etc/fwbull/fwbull.toml
EOF

cat > "${STAGE}/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = "configure" ]; then
    mkdir -p /var/lib/fwbull /etc/fwbull/conf.d
    if [ -d /run/systemd/system ] && command -v systemctl >/dev/null 2>&1; then
        systemctl daemon-reload >/dev/null 2>&1 || true
    fi
fi
exit 0
EOF
chmod 0755 "${STAGE}" "${STAGE}/DEBIAN" "${STAGE}/DEBIAN/postinst"
chmod 0644 "${STAGE}/DEBIAN/control" "${STAGE}/DEBIAN/conffiles"

mkdir -p "$OUT_DEB_DIR"
dpkg-deb --root-owner-group --build "$STAGE" "${OUT_DEB_DIR}/fwbull.deb"
ls -lh "${OUT_DEB_DIR}/fwbull.deb"
