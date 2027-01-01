# Release & Publishing Guide

This document describes the step-by-step process for cutting a **Monknux OS** release and publishing ISOs, VPS images, and checksums to **GitHub Releases** (and optionally a custom Cloudflare R2 mirror).

---

## 1. Pre-Release Checklist

1. Verify `VERSION` matches `[workspace.package].version` in `Cargo.toml`, update `CHANGELOG.md`, and sync version references across `site/` (`site/app.js`, `site/simulator.js`, `site/index.html`, `site/i18n.js`, `site/docs.html`, `site/docs-i18n.js`, `site/simulator.html`, `site/simulator-i18n.js`) for the release version (e.g. `0.5.1`).
2. Run all local code quality, lint, and unit test checks:
   ```bash
   make check
   ```
3. Build **both** architectures (`x86_64` and `ARM64` / `aarch64`) and generate unified checksums (see [BUILDING.md](BUILDING.md) for host prerequisites):
   ```bash
   make builder
   make fwbull rust-bins vps-all iso
   make ARCH=arm64 fwbull rust-bins vps-all iso
   make sbom
   make security-scan
   make sign-releases
   ```
   *(Run `make checksums` instead of `make sign-releases` if building unsigned locally. Automated GitHub Releases also generate `SHA256SUMS.asc`, Trivy SARIF reports, and GitHub SLSA Build Provenance + SPDX SBOM attestations via `actions/attest-build-provenance@v2` and `actions/attest-sbom@v2`.)*
4. Verify all **10 release images** (5 `x86_64` + 5 `aarch64`), both **SBOMs**, and `out/SHA256SUMS[.asc]` are present before publishing:
   ```text
   out/iso/monknux-os-0.5.1-x86_64.iso
   out/iso/monknux-os-0.5.1-aarch64.iso
   out/vps/monknux-os-0.5.1-vps-base-x86_64.qcow2
   out/vps/monknux-os-0.5.1-vps-secure-x86_64.qcow2
   out/vps/monknux-os-0.5.1-vps-docker-x86_64.qcow2
   out/vps/monknux-os-0.5.1-vps-podman-x86_64.qcow2
   out/vps/monknux-os-0.5.1-vps-base-aarch64.qcow2
   out/vps/monknux-os-0.5.1-vps-secure-aarch64.qcow2
   out/vps/monknux-os-0.5.1-vps-docker-aarch64.qcow2
   out/vps/monknux-os-0.5.1-vps-podman-aarch64.qcow2
   out/monknux-os-0.5.1-sbom.spdx.json
   out/monknux-os-0.5.1-sbom.cdx.json
   out/SHA256SUMS
   out/SHA256SUMS.asc
   ```
   ```bash
   cat out/SHA256SUMS
   ```
5. Run QEMU smoke, security, upgrade, and offline ISO tests on both architectures:
   ```bash
   make test-apt-upgrade
   make test-vps-base && make test-image-security && make test-qemu-upgrade
   make test-iso && make test-iso-btrfs
   make ARCH=arm64 test-vps-base && make ARCH=arm64 test-iso
   ```

---

## 2. Commit, Tag, and Push

```bash
git add -A
git commit -m "chore(release): v0.5.1"
git tag v0.5.1
git push monknux-distro main
git push monknux-distro v0.5.1
```

> Pushing a `v*` tag triggers [`.github/workflows/release.yml`](../.github/workflows/release.yml) automatically (multi-arch builds, QEMU Secure Boot/security/Btrfs tests, SBOM + Trivy CVE scan, GPG signing, SLSA/SPDX attestations, GitHub Release creation, and Cloudflare R2 APT publication). If the `publish` or `publish-apt` step ever needs to be retried without rebuilding all images, re-run `release.yml` via `workflow_dispatch` passing `source_run_id: <previous_run_id>` (uses optional `RELEASE_GH_TOKEN` PAT fallback if configured). Never force-move a tag that users have already downloaded.

---

## 3. Publish Manually to GitHub Releases

GitHub Releases allows up to **2 GB per file** with free global CDN bandwidth — all Monknux OS ISOs and `.qcow2` VPS flavors fit comfortably within this limit.

### Option A — GitHub CLI (`gh`) *(Recommended for large local uploads)*

1. Install and authenticate `gh` (one-time setup):
   ```bash
   sudo apt-get install -y gh
   gh auth login
   ```
2. Create the release and upload all `x86_64` + `ARM64` ISOs, VPS `.qcow2` images, SBOMs, `SHA256SUMS`, and `SHA256SUMS.asc` (generated via `make sign-releases`, public key published at `site/monknux-release.asc`):
   ```bash
   gh release create v0.5.1 \
     out/iso/monknux-os-0.5.1-*.iso \
     out/vps/monknux-os-0.5.1-*.qcow2 \
     out/monknux-os-0.5.1-sbom.spdx.json \
     out/monknux-os-0.5.1-sbom.cdx.json \
     out/SHA256SUMS \
     out/SHA256SUMS.asc \
     --repo monkeyweb-orion/monknux-distro \
     --title "Monknux OS 0.5.1 (Alpha)" \
     --notes-file CHANGELOG.md \
     --prerelease
   ```
   *(On `gh >= 2.22`, you may also pass `--latest=false` alongside `--prerelease`; drop `--prerelease` once releasing stable `1.0.0+`. Automated CI releases sign `out/SHA256SUMS.asc` automatically using the `RELEASE_GPG_PRIVATE_KEY` repository secret.)*

3. **Never overwrite published release tags:** Once a tag has been published, never re-upload or replace assets with `--clobber` — always cut a new patch version (e.g. `v0.4.4`) so checksums and tags remain immutable.

### Option B — GitHub Web UI

1. Push the commit and tag (`v0.5.1`) to GitHub.
2. Open `https://github.com/monkeyweb-orion/monknux-distro/releases/new`.
3. Select the tag **`v0.5.1`**, set the title (e.g. `Monknux OS 0.5.1 (Alpha)`), and paste the corresponding section from [CHANGELOG.md](../CHANGELOG.md).
4. Drag and drop the files from `out/iso/`, `out/vps/`, `out/monknux-os-0.5.1-sbom.*.json`, `out/SHA256SUMS`, and `out/SHA256SUMS.asc` into **Attach binaries by dropping them here**.
5. Check **Set as a pre-release** (for `0.x` releases) and click **Publish release**.

---

## 4. Optional: Custom Mirror on Cloudflare R2 (`dl.monknux.monkey.eng.br`)

If you also mirror downloads on a custom Cloudflare R2 bucket (zero egress fees):

```bash
VER="$(tr -d '[:space:]' < VERSION)"
aws s3 cp --endpoint-url "https://${R2_ACCOUNT_ID}.r2.cloudflarestorage.com" \
  out/SHA256SUMS "s3://monknux-releases/${VER}/SHA256SUMS"

for f in out/iso/monknux-os-${VER}-*.iso out/vps/monknux-os-${VER}-*.qcow2; do
  [ -f "$f" ] || continue
  aws s3 cp --endpoint-url "https://${R2_ACCOUNT_ID}.r2.cloudflarestorage.com" \
    "$f" "s3://monknux-releases/${VER}/$(basename "$f")"
done
```

---

## 5. Website Deployment (`monknux.monkey.eng.br`)

Pushing changes under `site/` or `schemas/v1/` to `main` automatically deploys the landing page and frozen JSON Schemas (`https://monknux.monkey.eng.br/schemas/v1/`) via [`.github/workflows/pages.yml`](../.github/workflows/pages.yml). All download links on `site/index.html` point directly to the GitHub Release tag (`v0.5.1`), so publishing the release makes every download button live immediately.
