# Building & Testing Monknux OS (`x86_64` & `ARM64`)

This guide covers everything needed to build, verify, and publish **Monknux OS** images for both **`x86_64` (`amd64`)** and **`ARM64` (`aarch64`)** from a single Linux (`x86_64`) host.

---

## 1. One-Time Host Setup

### Rust Toolchain & Static `musl` Targets
Monknux OS requires **Rust `>= 1.88`** (`edition = "2024"`). Linking for `aarch64-unknown-linux-musl` uses `rust-lld` automatically via [`.cargo/config.toml`](../.cargo/config.toml); `gcc-aarch64-linux-gnu` is only required on `x86_64` hosts to cross-compile `fwbull`'s `ring` crate for ARM64.

```bash
rustup target add x86_64-unknown-linux-musl aarch64-unknown-linux-musl
sudo apt-get install -y musl-tools gcc-aarch64-linux-gnu dpkg
```

### Docker & Cross-Architecture `binfmt_misc`
Image builds run inside a privileged Debian 13 (`trixie`) builder container (`monknux-builder:trixie`). To cross-bootstrap ARM64 rootfs/ISOs on an `x86_64` host, register QEMU `binfmt` once per host boot:

```bash
docker run --privileged --rm tonistiigi/binfmt --install arm64
```

### QEMU & UEFI Firmware (for Local VM Tests)
```bash
sudo apt-get install -y \
  qemu-system-x86 qemu-system-arm qemu-utils \
  ovmf qemu-efi-aarch64 xorriso
```

---

## 2. Build Both Architectures (`x86_64` + `ARM64`)

```bash
# Optional: start from a clean out/ directory
make clean

# 1. Run formatting, Clippy (-D warnings), version consistency, and unit tests
make check

# 2. Build the multi-arch Debian 13 (Trixie) Docker builder image
make builder

# 3. Full x86_64 (amd64) build: fwbull + Rust binaries + 4 VPS .qcow2 + Offline ISO
make fwbull rust-bins vps-all iso

# 4. Full ARM64 (aarch64) build: fwbull + Rust binaries + 4 VPS .qcow2 + Offline UEFI ISO
make ARCH=arm64 fwbull rust-bins vps-all iso

# 5. Generate unified out/SHA256SUMS across x86_64 and aarch64 artifacts
make checksums
```

### Optional Build Flags

| Variable | Default | Effect |
|---|---|---|
| `ARCH` | `amd64` | Target architecture: `amd64` (`x86_64`) or `arm64` (`aarch64`). |
| `EMIT_RAW_ZST` | `0` | Set `EMIT_RAW_ZST=1` to also output compressed `.raw.zst` cloud images alongside `.qcow2`. |
| `CARGO_OFFLINE` | `0` | Set `CARGO_OFFLINE=1` when building `fwbull` with an already-populated local Cargo cache. |
| `GPG_KEY` | *(default key)* | Key ID for `make sign-releases` (creates detached `out/SHA256SUMS.asc`). |

Example with `.raw.zst` output and GPG-signed checksums:
```bash
make EMIT_RAW_ZST=1 vps-all
make ARCH=arm64 EMIT_RAW_ZST=1 vps-all
make sign-releases
```

---

## 3. Output Artifacts

After building both architectures, release files are placed under `out/`:

```text
out/
├── SHA256SUMS
├── iso/
│   ├── monknux-os-<VERSION>-x86_64.iso
│   └── monknux-os-<VERSION>-aarch64.iso
└── vps/
    ├── monknux-os-<VERSION>-vps-base-{x86_64,aarch64}.qcow2
    ├── monknux-os-<VERSION>-vps-secure-{x86_64,aarch64}.qcow2
    ├── monknux-os-<VERSION>-vps-docker-{x86_64,aarch64}.qcow2
    └── monknux-os-<VERSION>-vps-podman-{x86_64,aarch64}.qcow2
```

---

## 4. Automated QEMU Verification

### VPS Smoke Tests (`cloud-init` + SSH + Services)
```bash
# x86_64 (tests BOTH BIOS and UEFI automatically)
make test-vps-base
bash tests/smoke-test.sh out/vps/monknux-os-0.1.1-vps-secure-x86_64.qcow2 secure
bash tests/smoke-test.sh out/vps/monknux-os-0.1.1-vps-docker-x86_64.qcow2 docker
bash tests/smoke-test.sh out/vps/monknux-os-0.1.1-vps-podman-x86_64.qcow2 podman

# ARM64 / aarch64 (tests UEFI via AAVMF)
make ARCH=arm64 test-vps-base
```

### 100% Offline ISO End-to-End Tests (`-nic none`)
```bash
# Default LVM + SSH key (UEFI)
make test-iso
make ARCH=arm64 test-iso

# Additional storage layouts and auth modes:
# Usage: tests/test-iso-offline.sh [iso] [uefi|bios] [none|docker|podman] [layout] [auth]
bash tests/test-iso-offline.sh out/iso/monknux-os-0.1.1-x86_64.iso uefi docker lvm ssh-key
bash tests/test-iso-offline.sh out/iso/monknux-os-0.1.1-x86_64.iso uefi none raid1 ssh-key
bash tests/test-iso-offline.sh out/iso/monknux-os-0.1.1-x86_64.iso uefi none luks-lvm ssh-key
bash tests/test-iso-offline.sh out/iso/monknux-os-0.1.1-x86_64.iso uefi none lvm password-hash
```

### Interactive QEMU Boot Helper
```bash
# Boot an x86_64 VPS image with serial console on stdio
tests/run-qemu.sh --image out/vps/monknux-os-0.1.1-vps-secure-x86_64.qcow2 --mode uefi --ssh-port 2222

# Boot an ARM64 VPS image (auto-detects aarch64 + AAVMF)
tests/run-qemu.sh --image out/vps/monknux-os-0.1.1-vps-secure-aarch64.qcow2 --ssh-port 2222
```

---

## 5. Publishing Releases

### Automated via GitHub Actions (Recommended)

Push a version tag matching `VERSION` (e.g. `v0.1.1`) or run **Actions → Build and Publish Release Images → Run workflow** (`.github/workflows/release.yml`).

The workflow builds `x86_64` and `ARM64` in parallel (`fwbull`, Rust binaries, all 4 VPS `.qcow2` flavors, optional `.raw.zst`, and 100% offline `.iso`), generates and verifies a unified `SHA256SUMS`, and creates/updates the corresponding GitHub Release automatically.

> If `monkeyweb-orion/fwbull` is private during early testing, add a repository secret named `FWBULL_TOKEN` with read access to `fwbull`. Once `fwbull` is public, no secret is required.

### Manual Upload via `gh` CLI

Upload locally generated `.iso`, `.qcow2`, and `SHA256SUMS` files to GitHub Releases:

```bash
gh release create v0.1.1 \
  out/iso/monknux-os-0.1.1-*.iso \
  out/vps/monknux-os-0.1.1-*.qcow2 \
  out/SHA256SUMS \
  --title "Monknux OS 0.1.1 (Alpha)" \
  --notes-file CHANGELOG.md
```
