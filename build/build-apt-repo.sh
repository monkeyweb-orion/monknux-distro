#!/usr/bin/env bash
set -euo pipefail

# Build a stateless, GPG-signed Debian APT repository (amd64 + arm64) from built .deb packages.
#
# Usage:
#   bash build/build-apt-repo.sh [extra .deb files...]
#
# Environment variables:
#   ROOT_DIR         Repository root (default: parent of build/)
#   DEBS_ROOT        Directory containing <arch>/*.deb (default: ${ROOT_DIR}/out/debs)
#   REPO_DIR         Output APT repository directory (default: ${ROOT_DIR}/out/apt-repo)
#   SUITE            Debian suite/codename (default: trixie)
#   COMPONENT        APT component (default: main)
#   ORIGIN           APT Release Origin (default: Monknux)
#   LABEL            APT Release Label (default: Monknux OS)
#   REPO_URL         Public repository URL (default: https://apt.monknux.monkey.eng.br)
#   PUBKEY_SRC       Public GPG key file (default: ${ROOT_DIR}/site/monknux-release.asc)
#   SIGN_GPG         Set to 1 to sign Release.gpg and InRelease (default: 0)
#   GPG_KEY          Optional GPG key ID or fingerprint to sign with
#   GPG_PASSPHRASE   Optional passphrase for non-interactive signing (falls back to RELEASE_GPG_PASSPHRASE)
#   KEEP_EXISTING           Set to 1 to preserve an existing immutable pool .deb for packages listed in KEEP_EXISTING_PACKAGES (default: 0)
#   KEEP_EXISTING_PACKAGES  Space/comma-separated package allowlist (or '*' for all) when KEEP_EXISTING=1 (default: fwbull)
#   ALLOW_OVERWRITE         Set to 1 to allow replacing an existing pool .deb with different content (default: 0)

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="${ROOT_DIR:-$(cd "${SCRIPT_DIR}/.." && pwd)}"
DEBS_ROOT="${DEBS_ROOT:-${ROOT_DIR}/out/debs}"
REPO_DIR="${REPO_DIR:-${ROOT_DIR}/out/apt-repo}"
SUITE="${SUITE:-trixie}"
COMPONENT="${COMPONENT:-main}"
ORIGIN="${ORIGIN:-Monknux}"
LABEL="${LABEL:-Monknux OS}"
REPO_URL="${REPO_URL:-https://apt.monknux.monkey.eng.br}"
PUBKEY_SRC="${PUBKEY_SRC:-${ROOT_DIR}/site/monknux-release.asc}"
SIGN_GPG="${SIGN_GPG:-0}"
GPG_KEY="${GPG_KEY:-}"
KEEP_EXISTING="${KEEP_EXISTING:-0}"
KEEP_EXISTING_PACKAGES="${KEEP_EXISTING_PACKAGES:-fwbull}"
ALLOW_OVERWRITE="${ALLOW_OVERWRITE:-0}"

for cmd in apt-ftparchive dpkg-deb gzip xz sha256sum; do
    if ! command -v "$cmd" >/dev/null 2>&1; then
        echo "ERROR: Required command not found: ${cmd}" >&2
        exit 1
    fi
done

if [ ! -f "$PUBKEY_SRC" ] || ! grep -q '^-----BEGIN PGP PUBLIC KEY BLOCK-----' "$PUBKEY_SRC" || grep -qi 'PRIVATE KEY' "$PUBKEY_SRC"; then
    echo "ERROR: Invalid or missing public GPG key: ${PUBKEY_SRC}" >&2
    exit 1
fi

pool_prefix() {
    local pkg="$1"
    if [[ "$pkg" == lib* ]] && [ "${#pkg}" -ge 4 ]; then
        printf '%s\n' "${pkg:0:4}"
    else
        printf '%s\n' "${pkg:0:1}"
    fi
}

is_keep_existing_allowed() {
    local target_pkg="$1"
    local normalized="${KEEP_EXISTING_PACKAGES//,/ }"
    local entry
    for entry in $normalized; do
        if [ "$entry" = "*" ] || [ "$entry" = "$target_pkg" ]; then
            return 0
        fi
    done
    return 1
}

INPUT_DEBS=()
if [ "$#" -gt 0 ]; then
    INPUT_DEBS=("$@")
else
    shopt -s nullglob
    for arch in amd64 arm64; do
        for deb in "${DEBS_ROOT}/${arch}"/*.deb; do
            INPUT_DEBS+=("$deb")
        done
    done
    shopt -u nullglob
fi

mkdir -p "${REPO_DIR}/pool/${COMPONENT}"

INGESTED=0
for deb in "${INPUT_DEBS[@]}"; do
    if [ ! -f "$deb" ]; then
        echo "ERROR: Package file not found: ${deb}" >&2
        exit 1
    fi

    pkg="$(dpkg-deb -f "$deb" Package)"
    ver="$(dpkg-deb -f "$deb" Version)"
    arch="$(dpkg-deb -f "$deb" Architecture)"

    if [ -z "$pkg" ] || [ -z "$ver" ] || [ -z "$arch" ]; then
        echo "ERROR: Missing Package/Version/Architecture metadata in ${deb}" >&2
        exit 1
    fi

    case "$arch" in
        amd64|arm64|all) ;;
        *)
            echo "ERROR: Unsupported Debian architecture '${arch}' in ${deb}" >&2
            exit 1
            ;;
    esac

    prefix="$(pool_prefix "$pkg")"
    dest_dir="${REPO_DIR}/pool/${COMPONENT}/${prefix}/${pkg}"
    dest_file="${dest_dir}/${pkg}_${ver}_${arch}.deb"
    mkdir -p "$dest_dir"

    if [ -f "$dest_file" ]; then
        old_sha="$(sha256sum "$dest_file" | awk '{print $1}')"
        new_sha="$(sha256sum "$deb" | awk '{print $1}')"
        if [ "$old_sha" = "$new_sha" ]; then
            echo "  [keep] ${pkg}_${ver}_${arch}.deb (identical SHA256)"
        elif [ "$ALLOW_OVERWRITE" = "1" ]; then
            echo "  [overwrite] ${pkg}_${ver}_${arch}.deb (ALLOW_OVERWRITE=1)"
            install -m 0644 "$deb" "$dest_file"
        elif [ "$KEEP_EXISTING" = "1" ] && is_keep_existing_allowed "$pkg"; then
            echo "  [keep] ${pkg}_${ver}_${arch}.deb (already published in pool; preserving immutable artifact via KEEP_EXISTING_PACKAGES)"
        else
            echo "ERROR: Refusing to overwrite existing ${dest_file} with different content." >&2
            if [ "$KEEP_EXISTING" = "1" ]; then
                echo "       Package '${pkg}' is not in KEEP_EXISTING_PACKAGES ('${KEEP_EXISTING_PACKAGES}')." >&2
                echo "       Bump the package version so your fix is published, or explicitly add '${pkg}' to KEEP_EXISTING_PACKAGES if it is genuinely unchanged." >&2
            else
                echo "       Bump the package version, set KEEP_EXISTING=1 (with KEEP_EXISTING_PACKAGES) to keep an unchanged published artifact, or ALLOW_OVERWRITE=1 to replace it." >&2
            fi
            exit 1
        fi
    else
        install -m 0644 "$deb" "$dest_file"
        echo "  [add]  ${pkg}_${ver}_${arch}.deb"
    fi
    INGESTED=$((INGESTED + 1))
done

EXISTING_POOL_COUNT="$(find "${REPO_DIR}/pool/${COMPONENT}" -type f -name '*.deb' | wc -l | tr -d '[:space:]')"
if [ "$EXISTING_POOL_COUNT" -eq 0 ]; then
    echo "ERROR: No .deb packages found in input or existing ${REPO_DIR}/pool/${COMPONENT}." >&2
    exit 1
fi
echo "==> Pool contains ${EXISTING_POOL_COUNT} .deb package(s) (${INGESTED} processed in this run)"

DIST_DIR="${REPO_DIR}/dists/${SUITE}"
rm -f "${DIST_DIR}/Release" "${DIST_DIR}/Release.gpg" "${DIST_DIR}/InRelease"

for arch in amd64 arm64; do
    bin_dir="${DIST_DIR}/${COMPONENT}/binary-${arch}"
    mkdir -p "$bin_dir"
    # Added again after Release is generated, so that Release does not list these copies
    rm -rf "${bin_dir}/by-hash"
    echo "==> Indexing ${SUITE}/${COMPONENT}/binary-${arch}"
    (
        cd "$REPO_DIR"
        apt-ftparchive --arch "$arch" packages "pool/${COMPONENT}" > "${bin_dir}/Packages"
    )
    gzip -9n -c "${bin_dir}/Packages" > "${bin_dir}/Packages.gz"
    xz -9c "${bin_dir}/Packages" > "${bin_dir}/Packages.xz"
    cat > "${bin_dir}/Release" <<EOF
Archive: ${SUITE}
Component: ${COMPONENT}
Origin: ${ORIGIN}
Label: ${LABEL}
Architecture: ${arch}
EOF
done

echo "==> Generating ${DIST_DIR}/Release"
RELEASE_TMP="$(mktemp)"
trap 'rm -f "$RELEASE_TMP"' EXIT
(
    cd "$REPO_DIR"
    apt-ftparchive \
        -o "APT::FTPArchive::Release::Origin=${ORIGIN}" \
        -o "APT::FTPArchive::Release::Label=${LABEL}" \
        -o "APT::FTPArchive::Release::Suite=${SUITE}" \
        -o "APT::FTPArchive::Release::Codename=${SUITE}" \
        -o "APT::FTPArchive::Release::Architectures=amd64 arm64" \
        -o "APT::FTPArchive::Release::Components=${COMPONENT}" \
        -o "APT::FTPArchive::Release::Acquire-By-Hash=yes" \
        -o "APT::FTPArchive::Release::Description=Monknux OS official Debian 13 (Trixie) package repository" \
        release "dists/${SUITE}" > "$RELEASE_TMP"
)
install -m 0644 "$RELEASE_TMP" "${DIST_DIR}/Release"

# Copies of the indexes named after their content. A client that has just read an older Release still
# gets the indexes of that Release while a new version is being published.
for arch in amd64 arm64; do
    bin_dir="${DIST_DIR}/${COMPONENT}/binary-${arch}"
    for algo in SHA256 SHA512; do
        mkdir -p "${bin_dir}/by-hash/${algo}"
        for index in Packages Packages.gz Packages.xz; do
            sum="$("${algo,,}sum" "${bin_dir}/${index}" | cut -d' ' -f1)"
            install -m 0644 "${bin_dir}/${index}" "${bin_dir}/by-hash/${algo}/${sum}"
        done
    done
done

install -m 0644 "$PUBKEY_SRC" "${REPO_DIR}/monknux-archive-keyring.asc"

KEY_FPR="670D 26E4 92BD 24E5 24A1 36C9 0D0B BE03 AF19 F5DB"
if command -v gpg >/dev/null 2>&1; then
    GPG_TMP="$(mktemp -d)"
    EXTRACTED_FPR="$(gpg --homedir "$GPG_TMP" --batch --show-keys --with-colons "$PUBKEY_SRC" 2>/dev/null | awk -F: '/^fpr:/ {print $10; exit}' || true)"
    rm -rf "$GPG_TMP"
    if [ "${#EXTRACTED_FPR}" -eq 40 ]; then
        KEY_FPR="$(printf '%s\n' "$EXTRACTED_FPR" | sed 's/.\{4\}/& /g; s/ $//')"
    fi
fi

cat > "${REPO_DIR}/index.html" <<EOF
<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <meta name="color-scheme" content="dark" />
    <title>Monknux OS APT Repository (${SUITE})</title>
    <style>
      :root { color-scheme: dark; --bg: #080c14; --surface: #121826; --border: rgba(255,168,88,0.2); --text: #eef2f7; --muted: #9aa7ba; --orange: #ff8c1a; --cyan: #00c8ff; }
      body { margin: 0; font-family: system-ui, -apple-system, sans-serif; background: var(--bg); color: var(--text); line-height: 1.6; padding: 2.5rem 1.25rem; }
      main { max-width: 780px; margin: 0 auto; }
      h1 { margin: 0 0 0.5rem; font-size: 1.75rem; }
      p { color: var(--muted); }
      a { color: var(--orange); }
      .card { background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 1.25rem 1.4rem; margin: 1.25rem 0; }
      pre { overflow-x: auto; background: #060b14; border: 1px solid var(--border); border-radius: 8px; padding: 1rem; color: #dbe4f0; font-size: 0.88rem; }
      code { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; color: #c8eeff; }
      pre code { color: inherit; }
      .eyebrow { color: var(--cyan); font-size: 0.8rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.1em; }
    </style>
  </head>
  <body>
    <main>
      <p class="eyebrow">Monknux OS Official Package Channel</p>
      <h1>Monknux OS APT Repository (<code>${SUITE}</code>)</h1>
      <p>
        Signed Debian 13 (Trixie) repository delivering <code>monknux-*</code> and
        <code>fwbull</code> updates for <code>amd64</code> and <code>arm64</code>.
        Built and signed with GPG key fingerprint <code>${KEY_FPR}</code>.
      </p>

      <div class="card">
        <h2>Enable on an existing Monknux OS 0.2.x server</h2>
        <pre><code>sudo install -d -m 0755 /usr/share/keyrings
curl -fsSL ${REPO_URL}/monknux-archive-keyring.asc | sudo tee /usr/share/keyrings/monknux-archive-keyring.asc &gt;/dev/null
sudo tee /etc/apt/sources.list.d/monknux.sources &gt;/dev/null &lt;&lt;'EOT'
Types: deb
URIs: ${REPO_URL}
Suites: ${SUITE}
Components: ${COMPONENT}
Signed-By: /usr/share/keyrings/monknux-archive-keyring.asc
EOT
sudo apt-get update &amp;&amp; sudo apt-get upgrade</code></pre>
      </div>

      <p>
        Public key: <a href="monknux-archive-keyring.asc">monknux-archive-keyring.asc</a>
        &bull; Metadata: <a href="dists/${SUITE}/InRelease">dists/${SUITE}/InRelease</a>
        &bull; Project: <a href="https://monknux.monkey.eng.br/">monknux.monkey.eng.br</a>
      </p>
    </main>
  </body>
</html>
EOF

if [ "$SIGN_GPG" = "1" ]; then
    if ! command -v gpg >/dev/null 2>&1; then
        echo "ERROR: SIGN_GPG=1 requires gpg to be installed." >&2
        exit 1
    fi

    echo "==> Signing ${DIST_DIR}/Release -> Release.gpg & InRelease"
    PASSPHRASE="${GPG_PASSPHRASE:-${RELEASE_GPG_PASSPHRASE:-}}"
    GPG_ARGS=(--batch --yes --digest-algo SHA256)
    if [ -n "$GPG_KEY" ]; then
        GPG_ARGS+=(--local-user "$GPG_KEY")
    fi

    if [ -n "$PASSPHRASE" ]; then
        gpg "${GPG_ARGS[@]}" --pinentry-mode loopback --passphrase-fd 3 \
            --armor --detach-sign \
            --output "${DIST_DIR}/Release.gpg" "${DIST_DIR}/Release" 3<<< "$PASSPHRASE"
        gpg "${GPG_ARGS[@]}" --pinentry-mode loopback --passphrase-fd 3 \
            --clearsign \
            --output "${DIST_DIR}/InRelease" "${DIST_DIR}/Release" 3<<< "$PASSPHRASE"
    else
        gpg "${GPG_ARGS[@]}" --armor --detach-sign \
            --output "${DIST_DIR}/Release.gpg" "${DIST_DIR}/Release"
        gpg "${GPG_ARGS[@]}" --clearsign \
            --output "${DIST_DIR}/InRelease" "${DIST_DIR}/Release"
    fi

    chmod 0644 "${DIST_DIR}/Release.gpg" "${DIST_DIR}/InRelease"

    echo "==> Verifying GPG signatures against ${REPO_DIR}/monknux-archive-keyring.asc"
    VERIFY_GNUPG="$(mktemp -d)"
    chmod 700 "$VERIFY_GNUPG"
    gpg --homedir "$VERIFY_GNUPG" --batch --import "${REPO_DIR}/monknux-archive-keyring.asc" >/dev/null 2>&1
    gpg --homedir "$VERIFY_GNUPG" --batch --verify "${DIST_DIR}/Release.gpg" "${DIST_DIR}/Release"
    gpg --homedir "$VERIFY_GNUPG" --batch --verify "${DIST_DIR}/InRelease"
    rm -rf "$VERIFY_GNUPG"
fi

echo "==> APT repository ready in ${REPO_DIR}"
ls -lh "${DIST_DIR}"
