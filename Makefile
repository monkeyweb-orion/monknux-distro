DISTRO_VERSION := $(shell tr -d '[:space:]' < VERSION)
ARCH ?= amd64
EMIT_RAW_ZST ?= 0

ifeq ($(ARCH),arm64)
DEB_ARCH := arm64
IMG_ARCH := aarch64
RUST_TARGET := aarch64-unknown-linux-musl
else ifeq ($(ARCH),aarch64)
DEB_ARCH := arm64
IMG_ARCH := aarch64
RUST_TARGET := aarch64-unknown-linux-musl
else
DEB_ARCH := amd64
IMG_ARCH := x86_64
RUST_TARGET := x86_64-unknown-linux-musl
endif

BUILDER_IMAGE := monknux-builder:trixie
DOCKER_RUN := docker run --rm --privileged -e ARCH=$(DEB_ARCH) -e EMIT_RAW_ZST=$(EMIT_RAW_ZST) -v "$(CURDIR):/work" -w /work $(BUILDER_IMAGE)

.PHONY: help builder fwbull fwbull-arm64 rust-bins rust-bins-arm64 rust-bins-all out-dirs debs apt-repo apt-repo-sign apt-repo-publish vps-base vps-secure vps-docker vps-podman vps-all vps-all-arm64 iso iso-arm64 sbom security-scan checksums sign-releases clean test-unit test-static test-apt-upgrade test-qemu-upgrade test-image-security lint check test-vps-base test-iso test-iso-btrfs

help:
	@echo "Monknux OS $(DISTRO_VERSION) Build Targets (ARCH=$(DEB_ARCH), IMG_ARCH=$(IMG_ARCH)):"
	@echo "  Set ARCH=arm64 (or ARCH=amd64, default) to build/test either architecture."
	@echo "  Set EMIT_RAW_ZST=1 to also emit compressed .raw.zst cloud images."
	@echo ""
	@echo "  make builder         - Build the multi-arch Debian 13 (Trixie) builder Docker image"
	@echo "  make fwbull          - Clone/build static fwbull binaries (.cache/debs/$(DEB_ARCH)/fwbull.deb)"
	@echo "  make fwbull-arm64    - Shortcut: make ARCH=arm64 fwbull"
	@echo "  make rust-bins       - Compile Rust workspace binaries ($(RUST_TARGET))"
	@echo "  make rust-bins-arm64 - Shortcut: make ARCH=arm64 rust-bins"
	@echo "  make rust-bins-all   - Compile Rust binaries for both x86_64 and aarch64"
	@echo "  make debs            - Build monknux-*.deb packages for $(DEB_ARCH)"
	@echo "  make apt-repo        - Build unsigned local APT repository in out/apt-repo/"
	@echo "  make apt-repo-sign   - Build and GPG-sign APT repository in out/apt-repo/ (set GPG_KEY=...)"
	@echo "  make apt-repo-publish - Pull pool from R2, sign APT repo, and push atomically to Cloudflare R2"
	@echo "  make vps-base        - Build monknux-os-$(DISTRO_VERSION)-vps-base-$(IMG_ARCH).qcow2"
	@echo "  make vps-secure      - Build monknux-os-$(DISTRO_VERSION)-vps-secure-$(IMG_ARCH).qcow2"
	@echo "  make vps-docker      - Build monknux-os-$(DISTRO_VERSION)-vps-docker-$(IMG_ARCH).qcow2"
	@echo "  make vps-podman      - Build monknux-os-$(DISTRO_VERSION)-vps-podman-$(IMG_ARCH).qcow2"
	@echo "  make vps-all         - Build all 4 VPS flavors for $(IMG_ARCH)"
	@echo "  make vps-all-arm64   - Shortcut: make ARCH=arm64 vps-all"
	@echo "  make iso             - Build monknux-os-$(DISTRO_VERSION)-$(IMG_ARCH).iso (100% offline)"
	@echo "  make iso-arm64       - Shortcut: make ARCH=arm64 iso"
	@echo "  make sbom            - Generate SPDX 2.3 and CycloneDX 1.5 SBOMs in out/"
	@echo "  make security-scan   - Scan generated CycloneDX SBOM for Debian 13 & Cargo CVEs via Trivy"
	@echo "  make checksums       - Generate SHA256SUMS for all built ISO, VPS, and SBOM artifacts"
	@echo "  make sign-releases   - Generate and GPG-sign out/SHA256SUMS.asc (set GPG_KEY=...)"
	@echo "  make test-unit       - Run Rust workspace unit tests"
	@echo "  make test-static     - Run host-side static, packaging, and signed APT repo checks"
	@echo "  make test-apt-upgrade - Run Debian 13 in-place apt-get upgrade test in Docker"
	@echo "  make test-qemu-upgrade - Run live QEMU apt-get upgrade E2E test verifying fwbull & SSH stay active"
	@echo "  make test-image-security - Run QEMU active security & penetration suite on vps-secure ($(IMG_ARCH))"
	@echo "  make lint            - Run rustfmt, clippy, and version consistency checks"
	@echo "  make check           - Run lint + unit tests"
	@echo "  make test-vps-base   - Run QEMU smoke test on vps-base ($(IMG_ARCH))"
	@echo "  make test-iso        - Run 100% offline ISO install + UEFI reboot test ($(IMG_ARCH))"
	@echo "  make test-iso-btrfs  - Run 100% offline ISO Btrfs + APT hook + rollback E2E test ($(IMG_ARCH))"
	@echo "  make clean           - Remove out/ and tests/tmp/"

builder:
	docker build -t $(BUILDER_IMAGE) -f build/Dockerfile.builder .

fwbull:
	ARCH=$(DEB_ARCH) bash build/build-fwbull.sh

fwbull-arm64:
	$(MAKE) ARCH=arm64 fwbull

rust-bins:
	cargo build --release --target $(RUST_TARGET)

rust-bins-arm64:
	$(MAKE) ARCH=arm64 rust-bins

rust-bins-all:
	$(MAKE) ARCH=amd64 rust-bins
	$(MAKE) ARCH=arm64 rust-bins

out-dirs:
	mkdir -p out out/debs out/rootfs out/vps out/iso out/sbom

debs: out-dirs
	$(DOCKER_RUN) bash build/build-debs.sh

apt-repo:
	bash build/build-apt-repo.sh

apt-repo-sign:
	SIGN_GPG=1 bash build/build-apt-repo.sh

apt-repo-publish:
	bash build/publish-apt-repo.sh --pull-pool
	SIGN_GPG=1 bash build/build-apt-repo.sh
	bash build/publish-apt-repo.sh --push

vps-base: out-dirs
	$(DOCKER_RUN) bash build/build-vps.sh base 3

vps-secure: out-dirs
	$(DOCKER_RUN) bash build/build-vps.sh secure 3

vps-docker: out-dirs
	$(DOCKER_RUN) bash build/build-vps.sh docker 4

vps-podman: out-dirs
	$(DOCKER_RUN) bash build/build-vps.sh podman 4

vps-all: out-dirs
	$(DOCKER_RUN) bash build/build-all-vps.sh

vps-all-arm64:
	$(MAKE) ARCH=arm64 vps-all

iso: out-dirs
	$(DOCKER_RUN) bash build/build-iso.sh

iso-arm64:
	$(MAKE) ARCH=arm64 iso

sbom: out-dirs
	bash build/generate-sbom.sh

security-scan: sbom
	bash build/scan-sbom-cves.sh

checksums:
	bash build/generate-checksums.sh

sign-releases:
	SIGN_GPG=1 bash build/generate-checksums.sh

test-unit:
	cargo test --workspace

test-static:
	bash tests/test-static-checks.sh

test-apt-upgrade:
	bash tests/test-apt-upgrade.sh

test-qemu-upgrade:
	ARCH=$(DEB_ARCH) bash tests/test-qemu-upgrade.sh out/vps/monknux-os-$(DISTRO_VERSION)-vps-secure-$(IMG_ARCH).qcow2 $(DEB_ARCH)

test-image-security:
	ARCH=$(DEB_ARCH) bash tests/test-image-security.sh out/vps/monknux-os-$(DISTRO_VERSION)-vps-secure-$(IMG_ARCH).qcow2 secure $(DEB_ARCH)

lint:
	@CARGO_VER=$$(grep -m1 '^version = ' Cargo.toml | cut -d'"' -f2); \
	if [ "$$CARGO_VER" != "$(DISTRO_VERSION)" ]; then \
		echo "ERROR: VERSION ($(DISTRO_VERSION)) != Cargo.toml ($$CARGO_VER)" >&2; \
		exit 1; \
	fi
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings

check: lint test-unit test-static

test-vps-base:
	ARCH=$(DEB_ARCH) bash tests/smoke-test.sh out/vps/monknux-os-$(DISTRO_VERSION)-vps-base-$(IMG_ARCH).qcow2 base $(DEB_ARCH)

test-iso:
	ARCH=$(DEB_ARCH) bash tests/test-iso-offline.sh out/iso/monknux-os-$(DISTRO_VERSION)-$(IMG_ARCH).iso uefi none

test-iso-btrfs:
	ARCH=$(DEB_ARCH) bash tests/test-iso-offline.sh out/iso/monknux-os-$(DISTRO_VERSION)-$(IMG_ARCH).iso uefi none btrfs

clean:
	rm -rf out tests/tmp
