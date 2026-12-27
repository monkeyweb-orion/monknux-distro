#!/usr/bin/env bash
set -euo pipefail

# Build static musl binaries of monkeyweb-orion/fwbull and package .cache/debs/<arch>/fwbull.deb
# Automatically clones fwbull into .cache/fwbull pinned to FWBULL_REF if not present.

ROOT_DIR="${ROOT_DIR:-$(pwd)}"
# shellcheck source=build/arch-env.sh
source "${ROOT_DIR}/build/arch-env.sh"

SRC_DIR="${ROOT_DIR}/.cache/fwbull"
OUT_DEB_DIR="${ROOT_DIR}/.cache/debs/${DEB_ARCH}"
FWBULL_REPO="${FWBULL_REPO:-https://github.com/monkeyweb-orion/fwbull.git}"
FWBULL_REF="${FWBULL_REF:-1810694983ed08db1fed3d9e85b0b56df0ec8912}"
TARGET="${RUST_TARGET}"

prepare_arm64_musl_gcc_wrapper() {
    local musl_ver="1.2.5"
    local musl_sha256="a9a118bbe84d8764da0ea0d28b3ab3fae8477fc7e4085d90102b8596fc7c75e4"
    local musl_url="https://musl.libc.org/releases/musl-${musl_ver}.tar.gz"
    local sysroot="${ROOT_DIR}/.cache/musl-arm64"
    local musl_inc="${sysroot}/include"
    local wrapper="${sysroot}/aarch64-musl-gcc"
    local gcc_inc
    gcc_inc="$(aarch64-linux-gnu-gcc -print-file-name=include)"

    mkdir -p "$sysroot"

    if [ -f /usr/include/aarch64-linux-musl/stdlib.h ]; then
        musl_inc="/usr/include/aarch64-linux-musl"
    elif [ ! -f "${musl_inc}/stdlib.h" ]; then
        echo "==> Installing musl ${musl_ver} aarch64 headers into ${musl_inc}" >&2
        local tmp_dir
        tmp_dir=$(mktemp -d)
        # shellcheck disable=SC2064
        trap "rm -rf '$tmp_dir'" RETURN
        local tarball="${sysroot}/musl-${musl_ver}.tar.gz"
        if [ ! -f "$tarball" ]; then
            curl -fsSL --retry 5 --retry-delay 3 "$musl_url" -o "$tarball" || {
                rm -f "$tarball"
                return 1
            }
        fi
        echo "${musl_sha256}  ${tarball}" | sha256sum -c - >&2 || {
            rm -f "$tarball"
            return 1
        }
        tar -xzf "$tarball" -C "$tmp_dir" || return 1
        make -C "${tmp_dir}/musl-${musl_ver}" install-headers \
            ARCH=aarch64 SUBARCH= prefix=/ includedir=/include DESTDIR="$sysroot" >&2 || return 1
        rm -rf "$tmp_dir"
    fi

    if [ ! -f "${musl_inc}/stdlib.h" ]; then
        echo "ERROR: Failed to prepare aarch64 musl headers in ${musl_inc}" >&2
        return 1
    fi

    local uapi_inc="${sysroot}/uapi"
    mkdir -p "$uapi_inc"
    for dir in linux asm asm-generic; do
        if [ -d "/usr/aarch64-linux-gnu/include/${dir}" ]; then
            ln -sfn "/usr/aarch64-linux-gnu/include/${dir}" "${uapi_inc}/${dir}"
        fi
    done

    cat > "$wrapper" <<EOF
#!/bin/sh
exec aarch64-linux-gnu-gcc \\
    -nostdinc \\
    -isystem "${musl_inc}" \\
    -isystem "${uapi_inc}" \\
    -isystem "${gcc_inc}" \\
    -U_FORTIFY_SOURCE \\
    -D_FORTIFY_SOURCE=0 \\
    "\$@"
EOF
    chmod 0755 "$wrapper"
    printf '%s\n' "$wrapper"
}

if [ "$DEB_ARCH" = "amd64" ]; then
    if [ "$(uname -m)" = "x86_64" ] && [ -z "${CC_x86_64_unknown_linux_musl:-}" ]; then
        if command -v musl-gcc >/dev/null 2>&1; then
            export CC_x86_64_unknown_linux_musl="musl-gcc"
        fi
    fi
elif [ "$DEB_ARCH" = "arm64" ]; then
    export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER="${CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER:-rust-lld}"
    if [ "$(uname -m)" != "aarch64" ] && [ -z "${CC_aarch64_unknown_linux_musl:-}" ]; then
        if command -v aarch64-linux-musl-gcc >/dev/null 2>&1; then
            export CC_aarch64_unknown_linux_musl="aarch64-linux-musl-gcc"
        elif command -v aarch64-linux-gnu-gcc >/dev/null 2>&1; then
            ARM64_MUSL_CC="$(prepare_arm64_musl_gcc_wrapper)"
            export CC_aarch64_unknown_linux_musl="$ARM64_MUSL_CC"
            if command -v aarch64-linux-gnu-ar >/dev/null 2>&1; then
                export AR_aarch64_unknown_linux_musl="aarch64-linux-gnu-ar"
            fi
        elif command -v clang >/dev/null 2>&1; then
            export CC_aarch64_unknown_linux_musl="clang"
            export CFLAGS_aarch64_unknown_linux_musl="${CFLAGS_aarch64_unknown_linux_musl:---target=aarch64-unknown-linux-musl}"
        else
            echo "ERROR: Cross-compiling fwbull (ring/mimalloc) for arm64 on $(uname -m) requires an aarch64 C compiler." >&2
            echo "       Install one via: sudo apt-get install -y gcc-aarch64-linux-gnu" >&2
            exit 1
        fi
    fi
fi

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

BASE_VERSION=$(grep -m1 '^version = ' "${SRC_DIR}/Cargo.toml" | cut -d'"' -f2)
COMMIT_DATE=$(git -C "$SRC_DIR" show -s --format=%cd --date=format:%Y%m%d HEAD 2>/dev/null || date -u +%Y%m%d)
SHORT_SHA=$(git -C "$SRC_DIR" rev-parse --short=8 HEAD 2>/dev/null || echo "unknown")
# Append monotonic git metadata + Monknux packaging revision so future APT upgrades always sort newer
FWBULL_PKG_REV="${FWBULL_PKG_REV:-2}"
VERSION="${BASE_VERSION}+git${COMMIT_DATE}.${SHORT_SHA}-${FWBULL_PKG_REV}"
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
[ -f "${SRC_DIR}/LICENSE" ] && install -m 0644 "${SRC_DIR}/LICENSE" "${STAGE}/usr/share/doc/fwbull/copyright"

cat > "${STAGE}/DEBIAN/control" <<EOF
Package: fwbull
Version: ${VERSION}
Section: admin
Priority: optional
Architecture: ${DEB_ARCH}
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

log_err() {
    echo "fwbull(postinst): ERROR: $*" >&2
    if command -v logger >/dev/null 2>&1; then
        logger -t fwbull-postinst -p daemon.err "$*" 2>/dev/null || true
    fi
}

if [ "$1" = "configure" ]; then
    mkdir -p /var/lib/fwbull /etc/fwbull/conf.d
    if [ -d /run/systemd/system ] && command -v systemctl >/dev/null 2>&1; then
        if ! systemctl daemon-reload; then
            log_err "systemctl daemon-reload failed during fwbull configure"
        fi
        if systemctl is-active --quiet fwbull.service; then
            if [ -x /usr/sbin/fwbull ] && ! /usr/sbin/fwbull dry-run >/dev/null; then
                log_err "fwbull configuration validation failed (/usr/sbin/fwbull dry-run); keeping previous running fwbull.service intact. Fix /etc/fwbull/fwbull.toml and run 'systemctl restart fwbull.service'."
            else
                if ! systemctl try-restart fwbull.service; then
                    log_err "failed to restart fwbull.service after upgrade; inspect 'journalctl -u fwbull.service'"
                fi
            fi
        fi
    fi
fi
exit 0
EOF
chmod 0755 "${STAGE}" "${STAGE}/DEBIAN" "${STAGE}/DEBIAN/postinst"
chmod 0644 "${STAGE}/DEBIAN/control" "${STAGE}/DEBIAN/conffiles"

mkdir -p "$OUT_DEB_DIR"
dpkg-deb --root-owner-group --build "$STAGE" "${OUT_DEB_DIR}/fwbull.deb"
if [ "$DEB_ARCH" = "amd64" ]; then
    cp "${OUT_DEB_DIR}/fwbull.deb" "${ROOT_DIR}/.cache/debs/fwbull.deb"
fi
ls -lh "${OUT_DEB_DIR}/fwbull.deb"
