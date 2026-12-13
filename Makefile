DISTRO_VERSION := $(shell tr -d '[:space:]' < VERSION)
BUILDER_IMAGE := monkeyos-builder:trixie
DOCKER_RUN := docker run --rm --privileged -v "$(CURDIR):/work" -w /work $(BUILDER_IMAGE)

.PHONY: help builder fwbull rust-bins debs vps-base vps-secure vps-docker vps-podman vps-all iso clean test-vps-base test-iso

help:
	@echo "Monknux OS $(DISTRO_VERSION) Build Targets:"
	@echo "  make builder        - Build the Debian 13 (Trixie) builder Docker image"
	@echo "  make fwbull         - Build static fwbull binaries and package .cache/debs/fwbull.deb"
	@echo "  make rust-bins      - Compile Rust workspace binaries (monknuxctl, monknux-install)"
	@echo "  make debs           - Build monknux-*.deb packages (+ include fwbull.deb)"
	@echo "  make vps-base       - Build monknux-os-$(DISTRO_VERSION)-vps-base-x86_64.qcow2"
	@echo "  make vps-secure     - Build monknux-os-$(DISTRO_VERSION)-vps-secure-x86_64.qcow2 (with fwbull)"
	@echo "  make vps-docker     - Build monknux-os-$(DISTRO_VERSION)-vps-docker-x86_64.qcow2 (with fwbull + Docker)"
	@echo "  make vps-podman     - Build monknux-os-$(DISTRO_VERSION)-vps-podman-x86_64.qcow2 (with fwbull + Podman)"
	@echo "  make vps-all        - Build all 4 VPS flavors"
	@echo "  make iso            - Build monknux-os-$(DISTRO_VERSION)-x86_64.iso (100% offline)"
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

test-vps-base:
	bash tests/smoke-test.sh out/vps/monknux-os-$(DISTRO_VERSION)-vps-base-x86_64.qcow2 base

test-iso:
	bash tests/test-iso-offline.sh out/iso/monknux-os-$(DISTRO_VERSION)-x86_64.iso uefi none

clean:
	rm -rf out tests/tmp
