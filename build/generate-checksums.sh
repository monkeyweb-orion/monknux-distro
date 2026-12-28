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

write_sums_file() {
    local target="$1"
    local content="$2"
    local dir
    dir="$(dirname "$target")"
    [ -w "$dir" ] || return 1

    local tmp
    tmp=$(mktemp "${dir}/.SHA256SUMS.XXXXXX")
    printf '%s\n' "$content" > "$tmp"
    chmod 0644 "$tmp"
    # Atomic rename replaces root-owned files created by Docker builds as long as $dir is writable.
    if ! mv -f "$tmp" "$target" 2>/dev/null; then
        rm -f "$tmp"
        return 1
    fi
}

collect_dir() {
    local dir="$1"
    shift
    [ -d "$dir" ] || return 0
    local found=()
    local pattern f
    for pattern in "$@"; do
        while IFS= read -r -d '' f; do
            found+=("$(basename "$f")")
        done < <(find "$dir" -maxdepth 1 -type f -name "$pattern" -print0 | sort -z)
    done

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
        write_sums_file "${dir}/SHA256SUMS" "$dir_sums" || true
    fi
}

collect_dir "${OUT_DIR}/iso" "monknux-os-${DISTRO_VERSION}-*.iso"
collect_dir "${OUT_DIR}/vps" "monknux-os-${DISTRO_VERSION}-*.qcow2" "monknux-os-${DISTRO_VERSION}-*.raw.zst"

# Include generated SPDX/CycloneDX SBOMs in the combined SHA256SUMS when present
SBOM_FOUND=()
while IFS= read -r -d '' f; do
    SBOM_FOUND+=("$(basename "$f")")
done < <(find "${OUT_DIR}" -maxdepth 1 -type f -name "monknux-os-${DISTRO_VERSION}-sbom.*.json" -print0 2>/dev/null | sort -z)
if [ "${#SBOM_FOUND[@]}" -gt 0 ]; then
    (
        cd "${OUT_DIR}"
        sha256sum "${SBOM_FOUND[@]}"
    ) >> "$TMP_SUMS"
fi

if [ ! -s "$TMP_SUMS" ]; then
    echo "ERROR: No Monknux OS ${DISTRO_VERSION} release artifacts found under ${OUT_DIR}/iso or ${OUT_DIR}/vps." >&2
    exit 1
fi

COMBINED_DIR="$(dirname "$COMBINED")"
if [ ! -w "$COMBINED_DIR" ] || ! write_sums_file "$COMBINED" "$(cat "$TMP_SUMS")"; then
    echo "ERROR: Cannot write to ${COMBINED} (likely owned by root from Docker build)." >&2
    echo "Fix ownership with: sudo chown -R \$(id -un):\$(id -gn) \"${OUT_DIR}\"" >&2
    exit 1
fi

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
