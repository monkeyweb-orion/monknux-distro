# Emergency Release & Incident Runbook

This runbook is written so a trusted maintainer or on-call engineer can ship an urgent security fix, recover the signed APT repository, or rotate compromised credentials **without needing live contact with the lead maintainer**.

---

## 1. Infrastructure & Secret Map

| Component | Where It Lives | Required Credentials / Secrets |
| :--- | :--- | :--- |
| Source & CI/CD | `https://github.com/monkeyweb-orion/monknux-distro` | GitHub repo admin / maintainer access (optional `RELEASE_GH_TOKEN` PAT fallback for GitHub Release creation) |
| Firewall source (`fwbull`) | `https://github.com/monkeyweb-orion/fwbull` | Public repo (optional `FWBULL_TOKEN` secret) |
| Signed APT repository | Cloudflare R2 bucket (`R2_BUCKET`) → `https://apt.monknux.monkey.eng.br` | GitHub Secrets: `R2_ACCOUNT_ID`, `R2_BUCKET`, `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` |
| Release & APT GPG signing | Ed25519 key (`670D 26E4 92BD 24E5 24A1 36C9 0D0B BE03 AF19 F5DB`) | GitHub Secrets: `RELEASE_GPG_PRIVATE_KEY`, `RELEASE_GPG_PASSPHRASE` |
| Website & Schemas (`monknux.monkey.eng.br`) | GitHub Pages (`.github/workflows/pages.yml`) | Automatic on push to `main` under `site/` or `schemas/v1/` |
| Security inbox | `security@monknux.monkey.eng.br` & GitHub Security Advisories | Stored in emergency password vault |
| DNS & TLS | Cloudflare zone `monkey.eng.br` + domain registrar | Stored in emergency password vault |

---

## 2. Fast Path: Urgent Package Hotfix to APT Repo (~5–8 minutes)

Use this path when a critical bug or CVE affects `monknuxctl`, `monknux-*` configs, or `fwbull` and you need installed servers to receive the fix via `apt upgrade` immediately (without waiting ~45 minutes for full ISO/VPS builds).

1. **Apply the fix on `main`:**
   - For `monknux-*` / `monknuxctl`: bump `VERSION` and `[workspace.package].version` in `Cargo.toml` to a new patch version (e.g., `0.5.1`), update `CHANGELOG.md`, run `make check`, and push to `main`.
   - For `fwbull`: update the pinned commit `FWBULL_REF` in `build/build-fwbull.sh`, run `make check`, and push to `main`.
2. **Run the fast APT publisher workflow:**
   - Open `https://github.com/monkeyweb-orion/monknux-distro/actions/workflows/apt-repo.yml`
   - Click **Run workflow** on `main`:
     - `dry_run`: `false` *(or `true` first to verify)*
     - `keep_existing`: `true` *(preserves already-published immutable `.deb` files in R2 only for packages listed in `keep_existing_packages`)*
     - `keep_existing_packages`: `fwbull` *(default — fails loudly if a `monknux-*` package changed without a version bump; for a `fwbull`-only hotfix where `monknux-*` is unchanged, pass `"monknux-base monknux-firewall monknux-docker monknux-podman"`)*
     - `allow_overwrite`: `false` *(never overwrite a previously published version!)*
3. **Verify live propagation:**
   ```bash
   curl -fsSL https://apt.monknux.monkey.eng.br/dists/trixie/InRelease | head -n 15
   curl -fsSL https://apt.monknux.monkey.eng.br/dists/trixie/main/binary-amd64/Packages | grep -E '^(Package|Version):'
   curl -fsSL https://apt.monknux.monkey.eng.br/dists/trixie/main/binary-arm64/Packages | grep -E '^(Package|Version):'
   ```
4. **Notify users:** publish a [GitHub Security Advisory](https://github.com/monkeyweb-orion/monknux-distro/security/advisories/new) (which automatically pushes to `/security/advisories.atom`).

---

## 3. Full Release Cut (ISOs + VPS Images + GitHub Release + APT Repo)

1. Confirm `VERSION` == `[workspace.package].version` in `Cargo.toml`, and update `CHANGELOG.md` and `site/` version links (`site/app.js`, `site/simulator.js`, `site/index.html`, `site/i18n.js`, `site/docs.html`, `site/docs-i18n.js`, `site/simulator.html`, `site/simulator-i18n.js`).
2. Run local validation:
   ```bash
   make check
   ```
3. Commit, tag, and push (never force-move an already published tag):
   ```bash
   git add -A
   git commit -m "chore(release): vX.Y.Z"
   git tag vX.Y.Z
   git push monknux-distro main vX.Y.Z
   ```
4. Monitor `https://github.com/monkeyweb-orion/monknux-distro/actions/workflows/release.yml`.
   - Builds `amd64` + `arm64` VPS images & signed UEFI Secure Boot offline ISOs.
   - Runs QEMU smoke tests (BIOS + UEFI Secure Boot), active image security suite (`test-image-security.sh`), and Btrfs snapshot rollback E2E test.
   - Generates SPDX 2.3 + CycloneDX 1.5 SBOMs, runs Trivy CVE scan (`scan-sbom-cves.sh`), signs `SHA256SUMS.asc`, attaches SLSA Build Provenance + SPDX SBOM attestations, and publishes the immutable GitHub Release.
   - Automatically runs `publish-apt` with `KEEP_EXISTING=1 KEEP_EXISTING_PACKAGES="fwbull"` to update `https://apt.monknux.monkey.eng.br` (fails loudly if secrets are missing).
   - **Retrying publication without rebuilding:** If `publish` or `publish-apt` fails transiently after `build` succeeded, trigger `release.yml` via `workflow_dispatch` with `source_run_id: <failed_run_id>` to reuse the already-built artifacts.

---

## 4. Credential & Key Incident Response

### A. Suspected Cloudflare R2 Token Compromise
1. Cloudflare Dashboard → **R2 Object Storage → Manage R2 API Tokens** → **Revoke** the leaked token immediately.
2. Create a replacement token with **Object Read & Write** scoped **only** to `monknux-apt`.
3. Update GitHub Secrets `R2_ACCESS_KEY_ID` and `R2_SECRET_ACCESS_KEY`.
4. Audit the R2 bucket contents and re-run `apt-repo.yml` to verify `InRelease` and `Packages` checksums match trusted builds.

### B. Suspected GPG Signing Key Compromise
1. Retrieve the pre-generated revocation certificate (`monknux-revoke.asc`) from the emergency vault and import/publish it:
   ```bash
   gpg --import monknux-revoke.asc
   gpg --armor --export 670D26E492BD24E524A136C90D0BBE03AF19F5DB > revoked-key.asc
   ```
2. Generate a new Ed25519 release signing key (prefer an offline primary key with a dedicated CI signing subkey).
3. Update:
   - GitHub Secrets: `RELEASE_GPG_PRIVATE_KEY` and `RELEASE_GPG_PASSPHRASE`
   - Repository public key: `site/monknux-release.asc` *(embedded into `monknux-base` as `/usr/share/keyrings/monknux-archive-keyring.asc` by `build/build-debs.sh`; bump `VERSION` and republish `monknux-base` so existing servers also receive the rotated keyring via APT)*
   - Fingerprint references across docs and site (`grep -rn '670D 26E4' README.md SECURITY.md docs/ site/`): `SECURITY.md`, `docs/APT-REPOSITORY.md`, `docs/INSTALLATION.md`, `docs/VPS-DEPLOYMENT.md`, `docs/SECURITY-ARCHITECTURE.md`, `docs/EMERGENCY-RELEASE.md`, `site/index.html`, and `site/docs.html`
4. Run `apt-repo.yml` (`dry_run: false`, `keep_existing: true`, `keep_existing_packages: "*"`) to re-sign `InRelease` / `Release.gpg` and republish `monknux-archive-keyring.asc` without altering existing pool `.deb` files.
5. Publish a GitHub Security Advisory explaining the key rotation and providing the new fingerprint + `curl` command for operators to update `/usr/share/keyrings/monknux-archive-keyring.asc`.

---

## 5. Emergency Local Recovery (If GitHub Actions Is Unavailable)

```bash
make fwbull rust-bins debs
make ARCH=arm64 fwbull rust-bins debs

export R2_ACCOUNT_ID="..."
export R2_BUCKET="monknux-apt"
export R2_ACCESS_KEY_ID="..."
export R2_SECRET_ACCESS_KEY="..."
export GPG_KEY="670D26E492BD24E524A136C90D0BBE03AF19F5DB"

bash build/publish-apt-repo.sh --pull-pool
KEEP_EXISTING=1 KEEP_EXISTING_PACKAGES="fwbull" SIGN_GPG=1 bash build/build-apt-repo.sh
bash build/publish-apt-repo.sh --push
```
