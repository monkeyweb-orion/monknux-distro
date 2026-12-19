# Release & Publishing Guide

This document describes the step-by-step process for cutting a **Monknux OS** release and publishing ISOs, VPS images, and checksums to **GitHub Releases** (and optionally a custom Cloudflare R2 mirror).

---

## 1. Pre-Release Checklist

1. Verify `VERSION` matches `[workspace.package].version` in `Cargo.toml` and update `CHANGELOG.md` and `site/index.html` links for the release version (e.g. `0.2.2`).
2. Run all local code quality, lint, and unit test checks:
   ```bash
   make check
   ```
3. Build **both** architectures (`x86_64` and `ARM64` / `aarch64`) and generate unified checksums (see [BUILDING.md](BUILDING.md) for host prerequisites):
   ```bash
   make builder
   make fwbull rust-bins vps-all iso
   make ARCH=arm64 fwbull rust-bins vps-all iso
   make checksums
   ```
   *(Optional: run `make sign-releases` instead of `make checksums` to also generate a GPG-signed `out/SHA256SUMS.asc`.)*
4. Verify all **10 release images** (5 `x86_64` + 5 `aarch64`) plus `out/SHA256SUMS` are present before publishing:
   ```text
   out/iso/monknux-os-0.2.2-x86_64.iso
   out/iso/monknux-os-0.2.2-aarch64.iso
   out/vps/monknux-os-0.2.2-vps-base-x86_64.qcow2
   out/vps/monknux-os-0.2.2-vps-secure-x86_64.qcow2
   out/vps/monknux-os-0.2.2-vps-docker-x86_64.qcow2
   out/vps/monknux-os-0.2.2-vps-podman-x86_64.qcow2
   out/vps/monknux-os-0.2.2-vps-base-aarch64.qcow2
   out/vps/monknux-os-0.2.2-vps-secure-aarch64.qcow2
   out/vps/monknux-os-0.2.2-vps-docker-aarch64.qcow2
   out/vps/monknux-os-0.2.2-vps-podman-aarch64.qcow2
   out/SHA256SUMS
   ```
   ```bash
   cat out/SHA256SUMS
   ```
5. Run QEMU smoke & offline ISO tests on both architectures:
   ```bash
   make test-vps-base && make test-iso
   make ARCH=arm64 test-vps-base && make ARCH=arm64 test-iso
   ```

---

## 2. Commit, Tag, and Push

```bash
git add -A
git commit -m "Release v0.2.2"
git tag v0.2.2
git push monknux-distro main
git push monknux-distro v0.2.2
```

> If you need to move a tag **before** it has been announced publicly, use `git tag -f v0.2.2` and `git push monknux-distro v0.2.2 --force`. Never force-move a tag that users have already downloaded.

---

## 3. Publish to GitHub Releases

GitHub Releases allows up to **2 GB per file** with free global CDN bandwidth — all Monknux OS ISOs and `.qcow2` VPS flavors fit comfortably within this limit.

### Option A — GitHub CLI (`gh`) *(Recommended for large uploads)*

1. Install and authenticate `gh` (one-time setup):
   ```bash
   sudo apt-get install -y gh
   gh auth login
   ```
2. Create the release and upload all `x86_64` + `ARM64` ISOs, VPS `.qcow2` images, `SHA256SUMS`, and `SHA256SUMS.asc` (generated via `make sign-releases`, public key published at `site/monknux-release.asc`):
   ```bash
   gh release create v0.2.2 \
     out/iso/monknux-os-0.2.2-*.iso \
     out/vps/monknux-os-0.2.2-*.qcow2 \
     out/SHA256SUMS \
     out/SHA256SUMS.asc \
     --repo monkeyweb-orion/monknux-distro \
     --title "Monknux OS 0.2.2 (Alpha)" \
     --notes-file CHANGELOG.md \
     --prerelease
   ```
   *(On `gh >= 2.22`, you may also pass `--latest=false` alongside `--prerelease`; drop `--prerelease` once releasing stable `1.0.0+`. Automated CI releases sign `out/SHA256SUMS.asc` automatically using the `RELEASE_GPG_PRIVATE_KEY` repository secret.)*

3. **Never overwrite published release tags:** Once a tag has been published, never re-upload or replace assets with `--clobber` — always cut a new patch version (e.g. `v0.2.2`) so checksums and tags remain immutable.

### Option B — GitHub Web UI

1. Push the commit and tag (`v0.2.2`) to GitHub.
2. Open `https://github.com/monkeyweb-orion/monknux-distro/releases/new`.
3. Select the tag **`v0.2.2`**, set the title (e.g. `Monknux OS 0.2.2 (Alpha)`), and paste the corresponding section from [CHANGELOG.md](../CHANGELOG.md).
4. Drag and drop the files from `out/iso/`, `out/vps/`, and `out/SHA256SUMS` into **Attach binaries by dropping them here**.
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

Pushing changes under `site/` to `main` automatically deploys the landing page via [`.github/workflows/pages.yml`](../.github/workflows/pages.yml). All download links on `site/index.html` point directly to the GitHub Release tag (`v0.2.2`), so publishing the release makes every download button live immediately.
