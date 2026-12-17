#!/usr/bin/env bash
set -euo pipefail

# Generate SHA256SUMS for Monknux OS release artifacts (.iso and .qcow2).
# Optional: set SIGN_GPG=1 (and optionally GPG_KEY=<key-id>) to create SHA256SUMS.asc.

ROOT_DIR="${ROOT_DIR:-$(pwd)}"
DISTRO_VERSION="$(tr -d '[:space:]' < "${ROOT_DIR}/VERSION")"
OUT_DIR="${OUT_DIR:-${ROOT_DIR}/out}"
COMBINED="${SHA256SUMS_OUT:-${OUT_DIR}/SHA256SUMS}"

TMP_SUMS=$(mktemp)
trap 'rm -f "$TMP_SUMS"' EXIT

collect_dir() {
    local dir="$1"
    local pattern="$2"
    [ -d "$dir" ] || return 0
    local found=()
    while IFS= read -r -d '' f; do
        found+=("$(basename "$f")")
    done < <(find "$dir" -maxdepth 1 -type f -name "$pattern" -print0 | sort -z)

    if [ "${#found[@]}" -eq 0 ]; then
        return 0
    fi

    local dir_sums
    dir_sums=$(
        cd "$dir"
        sha256sum "${found[@]}"
    )
    printf '%s\n' "$dir_sums" >> "$TMP_SUMS"
    if [ -w "$dir" ]; then
        printf '%s\n' "$dir_sums" > "${dir}/SHA256SUMS"
    fi
}

collect_dir "${OUT_DIR}/iso" "monknux-os-${DISTRO_VERSION}-*.iso"
collect_dir "${OUT_DIR}/vps" "monknux-os-${DISTRO_VERSION}-*.qcow2"
collect_dir "${OUT_DIR}/vps" "monknux-os-${DISTRO_VERSION}-*.raw.zst"

if [ ! -s "$TMP_SUMS" ]; then
    echo "ERROR: No Monknux OS ${DISTRO_VERSION} release artifacts found under ${OUT_DIR}/iso or ${OUT_DIR}/vps." >&2
    exit 1
fi

COMBINED_DIR="$(dirname "$COMBINED")"
if [ ! -w "$COMBINED_DIR" ] || { [ -e "$COMBINED" ] && [ ! -w "$COMBINED" ]; }; then
    echo "ERROR: Cannot write to ${COMBINED} (likely owned by root from Docker build)." >&2
    echo "Fix ownership with: sudo chown -R \$(id -un):\$(id -gn) \"${OUT_DIR}\"" >&2
    exit 1
fi

install -m 0644 "$TMP_SUMS" "$COMBINED"
echo "==> Generated ${COMBINED}:"
cat "$COMBINED"

if [ "${SIGN_GPG:-0}" = "1" ]; then
    GPG_ARGS=(--armor --detach-sign --yes)
    if [ -n "${GPG_KEY:-}" ]; then
        GPG_ARGS+=(--local-user "$GPG_KEY")
    fi
    gpg "${GPG_ARGS[@]}" --output "${COMBINED}.asc" "$COMBINED"
    chmod 0644 "${COMBINED}.asc"
    echo "==> Signed ${COMBINED}.asc"
fi
