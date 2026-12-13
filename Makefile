DISTRO_VERSION := $(shell tr -d '[:space:]' < VERSION)
BUILDER_IMAGE := monknux-builder:trixie
DOCKER_RUN := docker run --rm --privileged -v "$(CURDIR):/work" -w /work $(BUILDER_IMAGE)

.PHONY: help builder fwbull rust-bins debs vps-base vps-secure vps-docker vps-podman vps-all iso checksums sign-releases clean test-unit lint check test-vps-base test-iso

help:
	@echo "Monknux OS $(DISTRO_VERSION) Build Targets:"
	@echo "  make builder        - Build the Debian 13 (Trixie) builder Docker image"
	@echo "  make fwbull         - Clone/build static fwbull binaries and package .cache/debs/fwbull.deb"
	@echo "  make rust-bins      - Compile Rust workspace binaries (monknuxctl, monknux-install)"
	@echo "  make debs           - Build monknux-*.deb packages (+ include fwbull.deb)"
	@echo "  make vps-base       - Build monknux-os-$(DISTRO_VERSION)-vps-base-x86_64.qcow2"
	@echo "  make vps-secure     - Build monknux-os-$(DISTRO_VERSION)-vps-secure-x86_64.qcow2 (with fwbull)"
	@echo "  make vps-docker     - Build monknux-os-$(DISTRO_VERSION)-vps-docker-x86_64.qcow2 (with fwbull + Docker)"
	@echo "  make vps-podman     - Build monknux-os-$(DISTRO_VERSION)-vps-podman-x86_64.qcow2 (with fwbull + Podman)"
	@echo "  make vps-all        - Build all 4 VPS flavors"
	@echo "  make iso            - Build monknux-os-$(DISTRO_VERSION)-x86_64.iso (100% offline)"
	@echo "  make checksums      - Generate SHA256SUMS for built ISO and VPS release images"
	@echo "  make sign-releases  - Generate and GPG-sign out/SHA256SUMS.asc (set GPG_KEY=...)"
	@echo "  make test-unit      - Run Rust workspace unit tests"
	@echo "  make lint           - Run rustfmt, clippy, and version consistency checks"
	@echo "  make check          - Run lint + unit tests"
	@echo "  make test-vps-base  - Run BIOS + UEFI QEMU smoke test on vps-base"
	@echo "  make test-iso       - Run 100% offline ISO install + UEFI reboot test"
	@echo "  make clean          - Remove out/ and tests/tmp/"

builder:
	docker build -t $(BUILDER_IMAGE) -f build/Dockerfile.builder .

fwbull:
	bash build/build-fwbull.sh

rust-bins:
	cargo build --release --target x86_64-unknown-linux-musl

debs:
	$(DOCKER_RUN) bash build/build-debs.sh

vps-base:
	$(DOCKER_RUN) bash build/build-vps.sh base 3

vps-secure:
	$(DOCKER_RUN) bash build/build-vps.sh secure 3

vps-docker:
	$(DOCKER_RUN) bash build/build-vps.sh docker 4

vps-podman:
	$(DOCKER_RUN) bash build/build-vps.sh podman 4

vps-all:
	$(DOCKER_RUN) bash build/build-all-vps.sh

iso:
	$(DOCKER_RUN) bash build/build-iso.sh

checksums:
	bash build/generate-checksums.sh

sign-releases:
	SIGN_GPG=1 bash build/generate-checksums.sh

test-unit:
	cargo test --workspace

lint:
	@CARGO_VER=$$(grep -m1 '^version = ' Cargo.toml | cut -d'"' -f2); \
	if [ "$$CARGO_VER" != "$(DISTRO_VERSION)" ]; then \
		echo "ERROR: VERSION ($(DISTRO_VERSION)) != Cargo.toml ($$CARGO_VER)" >&2; \
		exit 1; \
	fi
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings

check: lint test-unit

test-vps-base:
	bash tests/smoke-test.sh out/vps/monknux-os-$(DISTRO_VERSION)-vps-base-x86_64.qcow2 base

test-iso:
	bash tests/test-iso-offline.sh out/iso/monknux-os-$(DISTRO_VERSION)-x86_64.iso uefi none

clean:
	rm -rf out tests/tmp
