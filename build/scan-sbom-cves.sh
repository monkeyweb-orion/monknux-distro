#!/usr/bin/env bash
set -euo pipefail

# Scan Monknux OS CycloneDX 1.5 SBOM (Debian 13 image packages + Rust Cargo crates)
# for known CVEs using Trivy, emitting table, JSON, and SARIF reports.
#
# Usage:
#   bash build/scan-sbom-cves.sh [path-to-sbom.cdx.json]
#
# Environment variables:
#   ROOT_DIR         Repository root (default: parent of build/)
#   OUT_DIR          Output directory (default: ${ROOT_DIR}/out)
#   REPORT_SEVERITY  Severities shown in reports (default: HIGH,CRITICAL)
#   FAIL_SEVERITY    Severities that fail the build when fixable (default: CRITICAL; set to "" to report-only)
#   IGNORE_UNFIXED   Set to 1 to ignore upstream CVEs with no available fix yet (default: 1)

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="${ROOT_DIR:-$(cd "${SCRIPT_DIR}/.." && pwd)}"
OUT_DIR="${OUT_DIR:-${ROOT_DIR}/out}"
DISTRO_VERSION="$(tr -d '[:space:]' < "${ROOT_DIR}/VERSION")"
SBOM_FILE="${1:-${OUT_DIR}/monknux-os-${DISTRO_VERSION}-sbom.cdx.json}"
REPORT_SEVERITY="${REPORT_SEVERITY:-HIGH,CRITICAL}"
FAIL_SEVERITY="${FAIL_SEVERITY:-CRITICAL}"
IGNORE_UNFIXED="${IGNORE_UNFIXED:-1}"

if ! command -v trivy >/dev/null 2>&1; then
    echo "ERROR: 'trivy' is not installed. Install Trivy (https://trivy.dev) or run in CI." >&2
    exit 1
fi

if [ ! -f "$SBOM_FILE" ]; then
    echo "==> SBOM not found at ${SBOM_FILE}; generating via build/generate-sbom.sh"
    SBOM_GENERATOR="${ROOT_DIR}/build/generate-sbom.sh"
    ROOT_DIR="${ROOT_DIR}" OUT_DIR="${OUT_DIR}" bash "$SBOM_GENERATOR"
fi

if [ ! -s "$SBOM_FILE" ]; then
    echo "ERROR: SBOM file is missing or empty: ${SBOM_FILE}" >&2
    exit 1
fi

REPORT_DIR="${OUT_DIR}/sbom"
mkdir -p "$REPORT_DIR"
JSON_REPORT="${REPORT_DIR}/trivy-sbom.json"
SARIF_REPORT="${REPORT_DIR}/trivy-sbom.sarif"

COMMON_ARGS=(--quiet)
if [ "$IGNORE_UNFIXED" = "1" ]; then
    COMMON_ARGS+=(--ignore-unfixed)
fi

echo "==> Scanning SBOM with Trivy (${SBOM_FILE}, report=${REPORT_SEVERITY}, ignore_unfixed=${IGNORE_UNFIXED})"
trivy sbom "${COMMON_ARGS[@]}" \
    --severity "$REPORT_SEVERITY" \
    --format table \
    "$SBOM_FILE"

trivy sbom "${COMMON_ARGS[@]}" \
    --severity "$REPORT_SEVERITY" \
    --format json \
    --output "$JSON_REPORT" \
    "$SBOM_FILE"

trivy sbom "${COMMON_ARGS[@]}" \
    --severity "$REPORT_SEVERITY" \
    --format sarif \
    --output "$SARIF_REPORT" \
    "$SBOM_FILE"

echo "==> Wrote Trivy CVE reports:"
echo "    JSON:  ${JSON_REPORT}"
echo "    SARIF: ${SARIF_REPORT}"

if [ -n "$FAIL_SEVERITY" ]; then
    echo "==> Enforcing vulnerability gate (fail on fixable ${FAIL_SEVERITY})"
    trivy sbom "${COMMON_ARGS[@]}" \
        --severity "$FAIL_SEVERITY" \
        --exit-code 1 \
        --format table \
        "$SBOM_FILE"
    echo "==> PASS: Zero fixable ${FAIL_SEVERITY} CVEs found in ${SBOM_FILE}"
fi
