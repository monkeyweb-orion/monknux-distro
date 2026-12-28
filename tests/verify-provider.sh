#!/usr/bin/env bash
set -euo pipefail

# Standardized live-node verification script for Monknux OS cloud & bare-metal compatibility checks.
# Runs on an active Monknux OS instance and emits a human summary (with Markdown table row) or JSON report.
#
# Usage:
#   sudo bash tests/verify-provider.sh [--provider "Hetzner CAX11"] [--offline] [--json]

PROVIDER="unknown"
OFFLINE=0
JSON_OUTPUT=0

while [ "$#" -gt 0 ]; do
    case "$1" in
        --provider)
            shift
            PROVIDER="${1:-unknown}"
            ;;
        --offline)
            OFFLINE=1
            ;;
        --json)
            JSON_OUTPUT=1
            ;;
        -h|--help)
            sed -n '4,10p' "$0"
            exit 0
            ;;
        *)
            echo "ERROR: Unknown argument: $1" >&2
            exit 1
            ;;
    esac
    shift
done

if [ "$(id -u)" -ne 0 ]; then
    echo "ERROR: Run verify-provider.sh as root (e.g. sudo bash tests/verify-provider.sh)." >&2
    exit 1
fi

read_trimmed() {
    local path="$1"
    if [ -r "$path" ]; then
        tr -d '\r\n' < "$path"
    fi
}

OS_VERSION="$(read_trimmed /etc/monknux/version)"
OS_VERSION="${OS_VERSION:-unknown}"
FLAVOR="$(read_trimmed /etc/monknux/flavor)"
FLAVOR="${FLAVOR:-unknown}"
ARCH="$(uname -m)"
KERNEL="$(uname -r)"
VIRT="$(systemd-detect-virt 2>/dev/null || echo none)"
DMI_VENDOR="$(read_trimmed /sys/class/dmi/id/sys_vendor)"
DMI_PRODUCT="$(read_trimmed /sys/class/dmi/id/product_name)"

FIRMWARE="bios"
SECURE_BOOT="disabled"
if [ -d /sys/firmware/efi ]; then
    FIRMWARE="uefi"
    for sb in /sys/firmware/efi/efivars/SecureBoot-*; do
        if [ -r "$sb" ] && [ "$(od -An -t u1 "$sb" | awk '{print $NF}')" = "1" ]; then
            SECURE_BOOT="enabled"
        fi
    done
fi

CLOUD_INIT_DATASOURCE="none"
CLOUD_INIT_OK=1
if command -v cloud-init >/dev/null 2>&1; then
    CLOUD_INIT_DATASOURCE="$(cloud-init query datasource 2>/dev/null || echo unknown)"
    if ! cloud-init status >/dev/null 2>&1; then
        CLOUD_INIT_OK=0
    fi
fi

PASS_COUNT=0
FAIL_COUNT=0
FAILED_CHECKS=()

record_check() {
    local name="$1"
    local ok="$2"
    if [ "$ok" -eq 1 ]; then
        PASS_COUNT=$((PASS_COUNT + 1))
    else
        FAIL_COUNT=$((FAIL_COUNT + 1))
        FAILED_CHECKS+=("$name")
    fi
}

# 1. Core services
SSH_OK=0
if systemctl is-active --quiet ssh || systemctl is-active --quiet sshd; then
    SSH_OK=1
fi
record_check "ssh.active" "$SSH_OK"

NET_OK=0
if systemctl is-active --quiet systemd-networkd && ip route show default 2>/dev/null | grep -q '^default'; then
    NET_OK=1
fi
record_check "network.default_route" "$NET_OK"

CLOUD_OK_FLAG="$CLOUD_INIT_OK"
record_check "cloud_init.status" "$CLOUD_OK_FLAG"

# 2. Firewall (required on secure/docker/podman flavors or whenever fwbull is installed)
FWBULL_STATE="not-installed"
if command -v fwbull >/dev/null 2>&1; then
    FW_OK=0
    if systemctl is-active --quiet fwbull.service && nft list table inet fwbull >/dev/null 2>&1; then
        FW_OK=1
        FWBULL_STATE="active"
    else
        FWBULL_STATE="inactive"
    fi
    record_check "fwbull.active" "$FW_OK"

    DHCP_UDP67_OK=0
    if [ -r /etc/fwbull/fwbull.toml ] && grep -Eq '^udp_out[[:space:]]*=.*\b67\b' /etc/fwbull/fwbull.toml; then
        DHCP_UDP67_OK=1
    fi
    record_check "fwbull.dhcp_udp67" "$DHCP_UDP67_OK"
fi

# 3. Signed Monknux APT channel
APT_CFG_OK=0
if [ -f /etc/apt/sources.list.d/monknux.sources ] && [ -f /usr/share/keyrings/monknux-archive-keyring.asc ]; then
    APT_CFG_OK=1
fi
record_check "apt.monknux_sources" "$APT_CFG_OK"

if [ "$OFFLINE" -eq 0 ]; then
    APT_UPD_OK=0
    if apt-get update -o Dir::Etc::sourcelist=/dev/null -o Dir::Etc::sourceparts=/etc/apt/sources.list.d >/dev/null 2>&1; then
        APT_UPD_OK=1
    fi
    record_check "apt.signed_update" "$APT_UPD_OK"
fi

# 4. monknuxctl status & doctor
STATUS_OK=0
if command -v monknuxctl >/dev/null 2>&1 && monknuxctl status --json >/dev/null 2>&1; then
    STATUS_OK=1
fi
record_check "monknuxctl.status_json" "$STATUS_OK"

DOCTOR_OK=0
DOCTOR_FAILS=-1
if command -v monknuxctl >/dev/null 2>&1; then
    DOCTOR_JSON="$(monknuxctl doctor --json 2>/dev/null || true)"
    if [ -n "$DOCTOR_JSON" ]; then
        if command -v jq >/dev/null 2>&1; then
            DOCTOR_FAILS="$(printf '%s\n' "$DOCTOR_JSON" | jq -r '.summary.fail // -1' 2>/dev/null || echo -1)"
        elif command -v python3 >/dev/null 2>&1; then
            DOCTOR_FAILS="$(printf '%s\n' "$DOCTOR_JSON" | python3 -c 'import json,sys; print(json.load(sys.stdin)["summary"]["fail"])' 2>/dev/null || echo -1)"
        fi
        if [ "$DOCTOR_FAILS" = "0" ]; then
            DOCTOR_OK=1
        fi
    fi
fi
record_check "monknuxctl.doctor_zero_fail" "$DOCTOR_OK"

# 5. Failed systemd units
SYSTEMD_OK=0
FAILED_UNITS="$(systemctl --failed --no-legend --plain 2>/dev/null | wc -l | tr -d '[:space:]')"
if [ "${FAILED_UNITS:-1}" = "0" ]; then
    SYSTEMD_OK=1
fi
record_check "systemd.zero_failed_units" "$SYSTEMD_OK"

OVERALL="pass"
if [ "$FAIL_COUNT" -gt 0 ]; then
    OVERALL="fail"
fi

TIMESTAMP="$(date -u +%Y-%m-%dT%H:%M:%SZ)"

if [ "$JSON_OUTPUT" -eq 1 ]; then
    FAILED_JSON="[]"
    if [ "${#FAILED_CHECKS[@]}" -gt 0 ] && command -v python3 >/dev/null 2>&1; then
        FAILED_JSON="$(python3 -c 'import json,sys; print(json.dumps(sys.argv[1:]))' "${FAILED_CHECKS[@]}")"
    elif [ "${#FAILED_CHECKS[@]}" -gt 0 ]; then
        FAILED_JSON="$(printf '"%s",' "${FAILED_CHECKS[@]}" | sed 's/,$//; s/^/[/; s/$/]/')"
    fi
    cat <<EOF
{
  "schema_version": 1,
  "timestamp": "${TIMESTAMP}",
  "provider": "${PROVIDER}",
  "overall": "${OVERALL}",
  "os_version": "${OS_VERSION}",
  "flavor": "${FLAVOR}",
  "arch": "${ARCH}",
  "kernel": "${KERNEL}",
  "virt": "${VIRT}",
  "dmi_vendor": "${DMI_VENDOR}",
  "dmi_product": "${DMI_PRODUCT}",
  "firmware": "${FIRMWARE}",
  "secure_boot": "${SECURE_BOOT}",
  "cloud_init_datasource": "${CLOUD_INIT_DATASOURCE}",
  "fwbull": "${FWBULL_STATE}",
  "doctor_fail_count": ${DOCTOR_FAILS},
  "checks_passed": ${PASS_COUNT},
  "checks_failed": ${FAIL_COUNT},
  "failed_checks": ${FAILED_JSON}
}
EOF
else
    echo "============================================================"
    echo " Monknux OS Provider Compatibility Verification"
    echo "============================================================"
    echo "Provider:    ${PROVIDER} (${VIRT}${DMI_VENDOR:+ / ${DMI_VENDOR} ${DMI_PRODUCT}})"
    echo "OS:          Monknux OS ${OS_VERSION} (${FLAVOR}, ${ARCH}, kernel ${KERNEL})"
    echo "Firmware:    ${FIRMWARE} (Secure Boot: ${SECURE_BOOT})"
    echo "Cloud-Init:  ${CLOUD_INIT_DATASOURCE}"
    echo "Firewall:    ${FWBULL_STATE}"
    echo "Checks:      ${PASS_COUNT} passed, ${FAIL_COUNT} failed (overall: ${OVERALL})"
    if [ "${#FAILED_CHECKS[@]}" -gt 0 ]; then
        echo "Failed:      ${FAILED_CHECKS[*]}"
    fi
    echo ""
    echo "Markdown row for docs/PROVIDER-COMPATIBILITY.md:"
    echo "| **${PROVIDER}** | \`${ARCH}\` | \`${FLAVOR}\` | ${FIRMWARE} (SB: ${SECURE_BOOT}) | \`${CLOUD_INIT_DATASOURCE}\` | ${OVERALL^^} (${TIMESTAMP}) |"
fi

if [ "$FAIL_COUNT" -gt 0 ]; then
    exit 1
fi
