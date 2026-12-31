#!/usr/bin/env bash
set -euo pipefail

# Sync and atomically publish the signed Monknux OS APT repository to Cloudflare R2.
#
# Usage:
#   bash build/publish-apt-repo.sh --pull-pool [--dry-run]
#   bash build/publish-apt-repo.sh --push [--dry-run]
#
# Required environment variables:
#   R2_ACCOUNT_ID          Cloudflare Account ID
#   R2_BUCKET              Cloudflare R2 bucket name (e.g. monknux-apt)
#   R2_ACCESS_KEY_ID       R2 S3 API Access Key ID (or AWS_ACCESS_KEY_ID)
#   R2_SECRET_ACCESS_KEY   R2 S3 API Secret Access Key (or AWS_SECRET_ACCESS_KEY)
#
# Optional environment variables:
#   REPO_DIR               Local APT repo directory (default: <root>/out/apt-repo)
#   SUITE                  Debian suite (default: trixie)
#   COMPONENT              APT component (default: main)
#   ALLOW_UNSIGNED         Set to 1 to bypass signature check before push (default: 0)

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="${ROOT_DIR:-$(cd "${SCRIPT_DIR}/.." && pwd)}"
REPO_DIR="${REPO_DIR:-${ROOT_DIR}/out/apt-repo}"
SUITE="${SUITE:-trixie}"
COMPONENT="${COMPONENT:-main}"
ALLOW_UNSIGNED="${ALLOW_UNSIGNED:-0}"

ACTION=""
DRY_RUN=0

while [ "$#" -gt 0 ]; do
    case "$1" in
        --pull-pool)
            ACTION="pull-pool"
            ;;
        --push)
            ACTION="push"
            ;;
        --dry-run)
            DRY_RUN=1
            ;;
        -h|--help)
            sed -n '4,18p' "$0"
            exit 0
            ;;
        *)
            echo "ERROR: Unknown argument: $1" >&2
            exit 1
            ;;
    esac
    shift
done

if [ -z "$ACTION" ]; then
    echo "ERROR: Specify --pull-pool or --push." >&2
    exit 1
fi

if ! command -v aws >/dev/null 2>&1; then
    echo "ERROR: 'aws' CLI is required to sync with Cloudflare R2." >&2
    exit 1
fi

: "${R2_ACCOUNT_ID:?R2_ACCOUNT_ID is required}"
: "${R2_BUCKET:?R2_BUCKET is required}"
ACCESS_KEY="${R2_ACCESS_KEY_ID:-${AWS_ACCESS_KEY_ID:-}}"
SECRET_KEY="${R2_SECRET_ACCESS_KEY:-${AWS_SECRET_ACCESS_KEY:-}}"
if [ -z "$ACCESS_KEY" ] || [ -z "$SECRET_KEY" ]; then
    echo "ERROR: R2_ACCESS_KEY_ID and R2_SECRET_ACCESS_KEY are required." >&2
    exit 1
fi

export AWS_ACCESS_KEY_ID="$ACCESS_KEY"
export AWS_SECRET_ACCESS_KEY="$SECRET_KEY"
export AWS_DEFAULT_REGION="auto"
export AWS_EC2_METADATA_DISABLED="true"

ENDPOINT="https://${R2_ACCOUNT_ID}.r2.cloudflarestorage.com"
S3_BASE="s3://${R2_BUCKET}"
DRY_ARGS=()
if [ "$DRY_RUN" = "1" ]; then
    DRY_ARGS=(--dryrun)
fi

r2_s3() {
    aws s3 "$@" --endpoint-url "$ENDPOINT"
}

if [ "$ACTION" = "pull-pool" ]; then
    mkdir -p "${REPO_DIR}/pool/${COMPONENT}"
    echo "==> Pulling existing pool/${COMPONENT} from ${S3_BASE}/pool/${COMPONENT}/"
    r2_s3 sync "${S3_BASE}/pool/${COMPONENT}/" "${REPO_DIR}/pool/${COMPONENT}/" \
        --only-show-errors \
        "${DRY_ARGS[@]}"
    exit 0
fi

# --push
DIST_DIR="${REPO_DIR}/dists/${SUITE}"
for required in \
    "${DIST_DIR}/Release" \
    "${DIST_DIR}/${COMPONENT}/binary-amd64/Packages" \
    "${DIST_DIR}/${COMPONENT}/binary-arm64/Packages" \
    "${DIST_DIR}/${COMPONENT}/binary-amd64/by-hash" \
    "${DIST_DIR}/${COMPONENT}/binary-arm64/by-hash" \
    "${REPO_DIR}/monknux-archive-keyring.asc" \
    "${REPO_DIR}/index.html"; do
    if [ ! -e "$required" ]; then
        echo "ERROR: Missing required APT artifact: ${required}. Run build/build-apt-repo.sh first." >&2
        exit 1
    fi
done

if [ "$ALLOW_UNSIGNED" != "1" ]; then
    if [ ! -f "${DIST_DIR}/InRelease" ] || [ ! -f "${DIST_DIR}/Release.gpg" ]; then
        echo "ERROR: Refusing to publish unsigned APT repository to R2 (missing InRelease/Release.gpg)." >&2
        echo "       Run build/build-apt-repo.sh with SIGN_GPG=1 first." >&2
        exit 1
    fi
fi

echo "==> [1/4] Uploading immutable pool/${COMPONENT} packages to ${S3_BASE}"
r2_s3 sync "${REPO_DIR}/pool/${COMPONENT}/" "${S3_BASE}/pool/${COMPONENT}/" \
    --size-only \
    --cache-control "public, max-age=31536000, immutable" \
    --only-show-errors \
    "${DRY_ARGS[@]}"

echo "==> [2/4] Uploading keyring and repository landing page"
r2_s3 cp "${REPO_DIR}/monknux-archive-keyring.asc" "${S3_BASE}/monknux-archive-keyring.asc" \
    --content-type "application/pgp-keys" \
    --cache-control "public, max-age=3600" \
    "${DRY_ARGS[@]}"
r2_s3 cp "${REPO_DIR}/index.html" "${S3_BASE}/index.html" \
    --content-type "text/html; charset=utf-8" \
    --cache-control "public, max-age=3600" \
    "${DRY_ARGS[@]}"

echo "==> [3/4] Uploading package indexes (dists/${SUITE}/${COMPONENT}/)"
# by-hash goes first and older copies are never deleted: clients may still hold an older Release
r2_s3 sync "${DIST_DIR}/${COMPONENT}/" "${S3_BASE}/dists/${SUITE}/${COMPONENT}/" \
    --exclude "*" \
    --include "*/by-hash/*" \
    --size-only \
    --cache-control "public, max-age=31536000, immutable" \
    --only-show-errors \
    "${DRY_ARGS[@]}"
r2_s3 sync "${DIST_DIR}/${COMPONENT}/" "${S3_BASE}/dists/${SUITE}/${COMPONENT}/" \
    --exclude "*/by-hash/*" \
    --cache-control "public, max-age=300" \
    --only-show-errors \
    "${DRY_ARGS[@]}"

echo "==> [4/4] Publishing signed Release metadata atomically (dists/${SUITE}/)"
META_FILES=(Release)
if [ "$ALLOW_UNSIGNED" != "1" ]; then
    META_FILES+=(Release.gpg InRelease)
fi
for meta in "${META_FILES[@]}"; do
    r2_s3 cp "${DIST_DIR}/${meta}" "${S3_BASE}/dists/${SUITE}/${meta}" \
        --content-type "text/plain; charset=utf-8" \
        --cache-control "public, max-age=60, must-revalidate" \
        "${DRY_ARGS[@]}"
done

echo "==> Published signed APT repository to ${S3_BASE} (dry_run=${DRY_RUN})"
