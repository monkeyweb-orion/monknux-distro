# Signed APT Repository on Cloudflare R2 (`apt.monknux.monkey.eng.br`)

Monknux OS publishes its own packages (`monknux-base`, `monknux-firewall`, `monknux-docker`, `monknux-podman`, `monknuxctl`, and `fwbull`) through a GPG-signed Debian 13 (`trixie`) APT repository hosted on **Cloudflare R2** for both `amd64` and `arm64`.

All Debian base packages continue coming directly from the official Debian 13 repositories — `apt.monknux.monkey.eng.br` delivers only Monknux-specific tooling and `fwbull`.

---

## 1. One-Time Cloudflare R2 Setup

1. **Create an R2 Bucket**:
   - In the Cloudflare dashboard → **R2 Object Storage** → **Create bucket**.
   - Suggested bucket name: `monknux-apt` (Location hint: Automatic or nearest region).

2. **Connect Custom Domain (`apt.monknux.monkey.eng.br`)**:
   - Open the bucket → **Settings** → **Public access** → **Custom Domains** → **Connect Domain**.
   - Enter `apt.monknux.monkey.eng.br` (Cloudflare automatically creates the DNS record and TLS certificate on your `monkey.eng.br` zone).
   - Keep the default `.r2.dev` public URL **disabled** once the custom domain is active.

3. **Create a Scoped R2 API Token**:
   - Go to **R2 Object Storage** → **Manage R2 API Tokens** → **Create API Token**.
   - **Permissions:** `Object Read & Write`.
   - **Specify bucket(s):** select **only** `monknux-apt` (least privilege).
   - Copy the generated:
     - **Account ID** (`R2_ACCOUNT_ID`)
     - **Access Key ID** (`R2_ACCESS_KEY_ID`)
     - **Secret Access Key** (`R2_SECRET_ACCESS_KEY`)

---

## 2. Configure GitHub Actions Secrets

In `monkeyweb-orion/monknux-distro` → **Settings** → **Secrets and variables** → **Actions**, add:

| Secret | Value |
| :--- | :--- |
| `R2_ACCOUNT_ID` | Cloudflare Account ID |
| `R2_BUCKET` | Bucket name (e.g. `monknux-apt`) |
| `R2_ACCESS_KEY_ID` | Scoped R2 Access Key ID |
| `R2_SECRET_ACCESS_KEY` | Scoped R2 Secret Access Key |
| `RELEASE_GPG_PRIVATE_KEY` | Official Monknux Ed25519 private signing key *(already used by `release.yml`)* |
| `RELEASE_GPG_PASSPHRASE` | Key passphrase, if protected *(already used by `release.yml`)* |

---

## 3. Publishing Updates to R2

### Option A — Automated via GitHub Actions *(Recommended)*

1. **Standalone package update** (fast ~5–8 min, no full ISO/VPS rebuild):
   - Open **Actions** → **Build and Publish Signed APT Repository (R2)** (`.github/workflows/apt-repo.yml`) → **Run workflow**.
   - Use `dry_run: true` for your first test run to verify GPG signing, `apt-get update` validation, and the S3 sync plan without writing to R2.
   - Run again with `dry_run: false` to publish live to `https://apt.monknux.monkey.eng.br`.

2. **Automatic on full release tags (`v*`)**:
   - `.github/workflows/release.yml` automatically uploads the built `amd64` and `arm64` `.deb` packages and updates the signed R2 APT repository after the GitHub Release is published.

3. **Optional packages with their own releases** (`monknux-file-explorer`, `monknux-harden`, `monknux-backup`, and `monknux-tunnel`):
   - Publish the GitHub release in the package's repository, then run **Publish an Optional Package to the APT Repository (R2)** (`.github/workflows/apt-publish-package.yml`) with its version, first with `dry_run: true`, then `false`.
   - It adds the released `.deb` files to the pool and re-signs the index. It never rebuilds or publishes `monknux-*` or `fwbull` packages from this repository, and stops if any other package would change.

### Option B — Publish Locally

```bash
make fwbull rust-bins debs
make ARCH=arm64 fwbull rust-bins debs

export R2_ACCOUNT_ID="..."
export R2_BUCKET="monknux-apt"
export R2_ACCESS_KEY_ID="..."
export R2_SECRET_ACCESS_KEY="..."
export GPG_KEY="670D26E492BD24E524A136C90D0BBE03AF19F5DB"

# Optional dry run first:
bash build/publish-apt-repo.sh --pull-pool
SIGN_GPG=1 bash build/build-apt-repo.sh
bash build/publish-apt-repo.sh --push --dry-run

# Live publish:
make apt-repo-publish
```

---

## 4. How Atomic Publishing & Safety Work

- **Stateless & deterministic (`build/build-apt-repo.sh`)**: pulls existing `pool/main/` from R2 first so older package versions remain available for rollbacks/downgrades, adds new `.deb` files, and regenerates `Packages` / `Packages.gz` / `Packages.xz` / `Release` / `Release.gpg` / `InRelease` with `apt-ftparchive`.
- **Immutability guard**: refuses to silently overwrite an existing `pkg_version_arch.deb` with different bytes (forces a version bump). Even with `KEEP_EXISTING=1`, preservation is restricted to `KEEP_EXISTING_PACKAGES` (default: `fwbull`) so an accidental unbumped `monknux-*` fix fails loudly instead of being silently discarded.
- **Atomic upload order (`build/publish-apt-repo.sh`)**:
  1. Uploads new immutable `pool/main/*.deb` files first (`Cache-Control: public, max-age=31536000, immutable`).
  2. Uploads `monknux-archive-keyring.asc` and `index.html`.
  3. Uploads `dists/trixie/main/binary-*/by-hash/` first, then `Packages*` (`max-age=300`).
  4. Uploads `dists/trixie/Release`, `Release.gpg`, and `InRelease` **last** (`max-age=60, must-revalidate`) so servers never fetch a `Release` referencing missing packages.
- **`Acquire-By-Hash`**: each index is also published under its own hash, and older copies are never deleted. A server that has just read the previous `InRelease` still finds the matching index while a new version is being published.
- **Zero-trust client config**: `monknux-base` embeds `/usr/share/keyrings/monknux-archive-keyring.asc` (Ed25519 fingerprint `670D 26E4 92BD 24E5 24A1 36C9 0D0B BE03 AF19 F5DB`) and `/etc/apt/sources.list.d/monknux.sources`. `monknux-firewall` adds `origin=Monknux,codename=${distro_codename}` to `unattended-upgrades`.

---

## 5. Enabling on Existing Monknux OS `0.2.x` Servers

New builds include the repository out of the box. To enable it on an already-installed `0.2.0`–`0.2.2` server:

```bash
sudo install -d -m 0755 /usr/share/keyrings
curl -fsSL https://apt.monknux.monkey.eng.br/monknux-archive-keyring.asc \
  | sudo tee /usr/share/keyrings/monknux-archive-keyring.asc >/dev/null

sudo tee /etc/apt/sources.list.d/monknux.sources >/dev/null <<'EOF'
Types: deb
URIs: https://apt.monknux.monkey.eng.br
Suites: trixie
Components: main
Signed-By: /usr/share/keyrings/monknux-archive-keyring.asc
EOF

sudo apt-get update
apt-cache policy monknux-base monknux-firewall fwbull
sudo apt-get upgrade
```
