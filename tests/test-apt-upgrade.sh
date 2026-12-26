#!/usr/bin/env bash
set -euo pipefail

# Real Debian 13 (Trixie) in-place `apt upgrade` integration test.
# Runs inside a debian:trixie-slim container (no QEMU required) and verifies:
#   1. Installing previous Monknux packages (live from apt.monknux.monkey.eng.br or local build)
#   2. Preserving operator edits in /etc/fwbull/fwbull.toml and conffiles during non-interactive upgrade
#   3. Clean preinst/postinst/dpkg-divert execution and empty `dpkg --audit`
#   4. Valid signed APT metadata (`apt-get update`), `apt-config dump`, and working `monknuxctl`
#
# Usage:
#   bash tests/test-apt-upgrade.sh
#
# Optional env vars:
#   UPGRADE_FROM_LIVE=1   Install current published packages from https://apt.monknux.monkey.eng.br first (default: 1)
#   MONKNUXCTL_BIN        Path to compiled amd64 monknuxctl binary

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
DISTRO_VERSION="$(tr -d '[:space:]' < "${ROOT_DIR}/VERSION")"
UPGRADE_FROM_LIVE="${UPGRADE_FROM_LIVE:-1}"

MONKNUXCTL_BIN="${MONKNUXCTL_BIN:-}"
if [ -z "$MONKNUXCTL_BIN" ]; then
    for candidate in \
        "${ROOT_DIR}/target/x86_64-unknown-linux-musl/release/monknuxctl" \
        "${ROOT_DIR}/target/release/monknuxctl" \
        "${ROOT_DIR}/out/bin/amd64/monknuxctl"; do
        if [ -x "$candidate" ]; then
            MONKNUXCTL_BIN="$candidate"
            break
        fi
    done
fi

if [ -z "$MONKNUXCTL_BIN" ] || [ ! -x "$MONKNUXCTL_BIN" ]; then
    echo "ERROR: Compiled amd64 monknuxctl binary not found. Run 'make rust-bins' first." >&2
    exit 1
fi

if ! command -v docker >/dev/null 2>&1; then
    echo "ERROR: docker is required for tests/test-apt-upgrade.sh." >&2
    exit 1
fi

TMP_WORK="$(mktemp -d)"
trap 'rm -rf "$TMP_WORK"' EXIT

# Build current workspace packages stamped with a monotonic upgrade version so APT always upgrades
# cleanly over both 0.2.2 and the currently published version in apt.monknux.monkey.eng.br.
NEXT_VERSION="${DISTRO_VERSION}+ci.upgrade"
mkdir -p "${TMP_WORK}/bin" "${TMP_WORK}/src"
cp "$MONKNUXCTL_BIN" "${TMP_WORK}/bin/monknuxctl"
chmod 0755 "${TMP_WORK}/bin/monknuxctl"

# Stage minimal workspace copy so build-debs.sh can stamp versions without touching the repo
cp -a "${ROOT_DIR}/build" "${ROOT_DIR}/packages" "${ROOT_DIR}/site" "${ROOT_DIR}/LICENSE" "${TMP_WORK}/src/"
[ -f "${ROOT_DIR}/THIRD-PARTY-LICENSES.md" ] && cp -a "${ROOT_DIR}/THIRD-PARTY-LICENSES.md" "${TMP_WORK}/src/"

echo "==> Running in-place Debian 13 apt-get upgrade test (target version: ${NEXT_VERSION})"

# Mount host staging directory read-only so the container never leaves root-owned files in TMP_WORK.
# shellcheck disable=SC2016
docker run --rm \
    -e DEBIAN_FRONTEND=noninteractive \
    -e DISTRO_VERSION="$DISTRO_VERSION" \
    -e NEXT_VERSION="$NEXT_VERSION" \
    -e UPGRADE_FROM_LIVE="$UPGRADE_FROM_LIVE" \
    -v "${TMP_WORK}:/testwork:ro" \
    debian:trixie-slim \
    bash -euo pipefail -c '
        apt-get update >/dev/null
        apt-get install -y --no-install-recommends \
            ca-certificates curl gnupg dpkg-dev apt-utils xz-utils nftables openssh-server \
            unattended-upgrades apparmor zstd >/dev/null

        cp -a /testwork/src /tmp/src
        mkdir -p /tmp/debs-v1/amd64 /tmp/debs-v2/amd64

        # 1. Build candidate upgrade .debs from the current workspace
        printf "%s\n" "${NEXT_VERSION}" > /tmp/src/VERSION
        ARCH=amd64 ROOT_DIR=/tmp/src BIN_DIR=/testwork/bin OUT_DIR=/tmp/debs-v2/amd64 \
            bash /tmp/src/build/build-debs.sh >/dev/null

        # Install baseline packages from live R2 repo (or local build when UPGRADE_FROM_LIVE=0)
        if [ "$UPGRADE_FROM_LIVE" = "1" ]; then
            echo "--> Installing live published baseline from https://apt.monknux.monkey.eng.br"
            install -d -m 0755 /usr/share/keyrings
            cp /tmp/src/site/monknux-release.asc /usr/share/keyrings/monknux-archive-keyring.asc
            cat > /etc/apt/sources.list.d/monknux-live-test.sources <<EOF
Types: deb
URIs: https://apt.monknux.monkey.eng.br
Suites: trixie
Components: main
Signed-By: /usr/share/keyrings/monknux-archive-keyring.asc
EOF
            apt-get update >/dev/null
            apt-get install -y --no-install-recommends monknux-base monknux-firewall fwbull >/dev/null
            rm -f /etc/apt/sources.list.d/monknux-live-test.sources
        else
            echo "--> Installing local baseline packages (${DISTRO_VERSION})"
            printf "%s\n" "${DISTRO_VERSION}" > /tmp/src/VERSION
            ARCH=amd64 ROOT_DIR=/tmp/src BIN_DIR=/testwork/bin OUT_DIR=/tmp/debs-v1/amd64 \
                bash /tmp/src/build/build-debs.sh >/dev/null
            apt-get install -y --no-install-recommends \
                /tmp/debs-v1/amd64/monknux-base.deb \
                /tmp/debs-v1/amd64/monknux-firewall.deb >/dev/null
        fi

        BEFORE_VER="$(dpkg-query -W -f="\${Version}" monknux-base)"
        echo "--> Baseline installed: monknux-base=${BEFORE_VER}"

        # 2. Simulate real operator customizations that MUST survive apt upgrade
        mkdir -p /etc/fwbull
        cat > /etc/fwbull/fwbull.toml <<EOF
# Operator customized fwbull config (must survive upgrade)
[general]
testing_mode = false
[ports]
tcp_in = [2222, 443]
EOF
        chmod 0600 /etc/fwbull/fwbull.toml
        ORIG_FW_SHA="$(sha256sum /etc/fwbull/fwbull.toml | awk "{print \$1}")"

        # 3. Publish candidate .debs into an ephemeral GPG-signed local APT repo
        export GNUPGHOME=/tmp/ci-apt-gnupg
        mkdir -p "$GNUPGHOME"
        chmod 700 "$GNUPGHOME"
        gpg --batch --passphrase "" --quick-generate-key "Monknux CI Upgrade <ci@monknux.invalid>" ed25519 sign never >/dev/null 2>&1
        gpg --batch --armor --export > /tmp/ci-upgrade-pub.asc

        DEBS_ROOT=/tmp/debs-v2 \
        REPO_DIR=/tmp/ci-apt-repo \
        PUBKEY_SRC=/tmp/ci-upgrade-pub.asc \
        SIGN_GPG=1 \
            bash /tmp/src/build/build-apt-repo.sh >/dev/null

        cat > /etc/apt/sources.list.d/monknux-ci-upgrade.sources <<EOF
Types: deb
URIs: file:///tmp/ci-apt-repo
Suites: trixie
Components: main
Signed-By: /tmp/ci-apt-repo/monknux-archive-keyring.asc
EOF

        # 4. Run non-interactive in-place apt-get upgrade
        echo "--> Upgrading via signed APT repository to ${NEXT_VERSION}"
        apt-get update >/dev/null
        apt-get upgrade -y -o Dpkg::Options::="--force-confold" >/dev/null

        # 5. Assert upgrade correctness and zero operator regressions
        AFTER_BASE="$(dpkg-query -W -f="\${Version}" monknux-base)"
        AFTER_FW="$(dpkg-query -W -f="\${Version}" monknux-firewall)"
        test "$AFTER_BASE" = "$NEXT_VERSION"
        test "$AFTER_FW" = "$NEXT_VERSION"
        echo "  [ok] monknux-base & monknux-firewall upgraded cleanly: ${BEFORE_VER} -> ${AFTER_BASE}"

        AUDIT_OUT="$(dpkg --audit)"
        if [ -n "$AUDIT_OUT" ]; then
            echo "ERROR: dpkg --audit reported issues: ${AUDIT_OUT}" >&2
            exit 1
        fi
        echo "  [ok] dpkg --audit is clean"

        NEW_FW_SHA="$(sha256sum /etc/fwbull/fwbull.toml | awk "{print \$1}")"
        if [ "$ORIG_FW_SHA" != "$NEW_FW_SHA" ]; then
            echo "ERROR: apt upgrade overwrote operator-customized /etc/fwbull/fwbull.toml!" >&2
            exit 1
        fi
        echo "  [ok] operator-customized /etc/fwbull/fwbull.toml preserved untouched"

        grep -Fq "${NEXT_VERSION}" /etc/os-release
        dpkg-divert --list /usr/lib/os-release | grep -Fq "monknux-base"
        echo "  [ok] /etc/os-release updated and dpkg-divert preserved"

        test -f /etc/apt/sources.list.d/monknux.sources
        test -f /usr/share/keyrings/monknux-archive-keyring.asc
        apt-config dump >/dev/null
        mkdir -p /run/sshd
        sshd -t
        echo "  [ok] APT sources, keyring, apt-config dump, and sshd -t verified"

        monknuxctl --version
        echo "==> IN-PLACE APT UPGRADE TEST PASSED"
    '
