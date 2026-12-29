# Licensing Scope, Third-Party Notices & Trademarks

## 1. Monknux OS License Scope (MIT)

The [MIT License](LICENSE) at the root of this repository applies to the original source code, build tooling, packaging definitions, documentation, artwork, and website authored for **Monknux OS**, including:

- Rust crates in `crates/` (`monknux-core`, `monknuxctl`, `monknux-install`)
- Build and test scripts in `build/`, `tests/`, and `Makefile`
- Debian packaging metadata and configuration files in `packages/` and `profiles/`
- Documentation in `docs/` and static website assets in `site/` and `assets/`

## 2. Third-Party Components in Distributed Images

Pre-built Monknux OS releases (`.iso`, `.qcow2`, and `.raw.zst` images) are **aggregations** of Monknux OS tooling together with upstream operating system and container packages. **The MIT License does not re-license third-party packages.** Every included component remains governed by its original license:

| Component | Typical License(s) | Notes |
|---|---|---|
| **Debian 13 (`trixie`) base & kernel packages** | GPL-2.0 (Linux kernel, `e2fsprogs`), GPL-3.0+ (`grub2`, `bash`, `coreutils`), LGPL-2.1+ (`glibc`), BSD/ISC (`openssh-server`), MIT, Apache-2.0, etc. | Full license texts and copyright notices are preserved inside every image at `/usr/share/doc/<package>/copyright`. |
| **[`fwbull`](https://github.com/monkeyweb-orion/fwbull)** | `GPL-3.0-or-later OR MIT` | Built from pinned upstream commit (`FWBULL_REF` in [`build/build-fwbull.sh`](build/build-fwbull.sh)); license notice installed at `/usr/share/doc/fwbull/copyright`. |
| **UEFI Secure Boot (`shim-signed` & signed GRUB)** | BSD-2-Clause (`shim`), GPL-3.0+ (`grub2`) | Official Debian-signed `shim-signed`, `grub-efi-{amd64,arm64}-signed`, and `gcd{x64,aa64}.efi.signed` binaries (signed via Debian's UEFI Secure Boot chain). |
| **Docker Engine** (`vps-docker` flavor & offline ISO repo) | Apache-2.0 (and component licenses) | Official packages from `download.docker.com` (`docker-ce`, `docker-ce-cli`, `containerd.io`, `docker-buildx-plugin`, `docker-compose-plugin`), GPG fingerprint pinned. |
| **Podman** (`vps-podman` flavor & offline ISO repo) | Apache-2.0 (and component licenses) | Official Debian 13 packages (`podman`, `uidmap`, `slirp4netns`, `passt`, `fuse-overlayfs`). |
| **Rust crate dependencies & `musl` libc** | Permissive (`MIT`, `Apache-2.0`, `BSL-1.0`, `Zlib`, `Unlicense`, `Unicode-3.0`, `ISC`, `BSD-3-Clause`) | Statically linked into `monknuxctl`, `monknux-install`, and `fwbull`. ARM64 cross-builds verify `musl` `1.2.5` headers via pinned SHA-256 in [`build/build-fwbull.sh`](build/build-fwbull.sh). |

### Machine-Readable Package & License Inventory (SBOM)

Every release (`0.4.0+`) publishes deterministic **SPDX 2.3** (`monknux-os-<VERSION>-sbom.spdx.json`) and **CycloneDX 1.5** (`monknux-os-<VERSION>-sbom.cdx.json`) Software Bills of Materials listing every included Debian 13 package, Monknux package, Rust Cargo crate, and release artifact SHA-256 digest, verifiable via GitHub SPDX SBOM attestations (`gh attestation verify`).

### Debian APT Components (`non-free` / `non-free-firmware`)

Installed Monknux OS systems configure official Debian 13 (`trixie`) APT sources (`main contrib non-free non-free-firmware`) so operators can install hardware firmware or optional packages directly from Debian without private mirrors. Official Monknux OS image profiles ship `firmware-linux-free` by default.

### Website: Hardening Rule Titles

The ANSSI BP-028 rule titles in `site/hardening-rules.json` come from [ComplianceAsCode/content](https://github.com/ComplianceAsCode/content) (commit `d03edcc`), under the BSD-3-Clause license:

```text
Copyright (c) 2012-2017, Red Hat, Inc.
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:
    * Redistributions of source code must retain the above copyright
      notice, this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above copyright
      notice, this list of conditions and the following disclaimer in the
      documentation and/or other materials provided with the distribution.
    * Neither the name of the Red Hat nor the
      names of its contributors may be used to endorse or promote products
      derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE FOR ANY
DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## 3. GPL Source Compliance (Corresponding Source)

Distributed Monknux OS binary images include packages licensed under the GNU General Public License (GPLv2, GPLv3) and LGPL.

- **Inspect exact installed package versions** inside any Monknux OS image or installed system:
  ```bash
  dpkg-query -W -f='${Package}\t${Version}\t${Source}\n'
  ```
- **Obtain upstream Debian source packages** directly from official Debian archives or [snapshot.debian.org](https://snapshot.debian.org/) (after enabling `deb-src` in `/etc/apt/sources.list.d/debian.sources`):
  ```bash
  apt-get source <package-name>
  ```
- **Corresponding Source Offer:** If you received a Monknux OS binary image (`.iso`, `.qcow2`, or `.raw.zst`) from an official release and are unable to obtain the exact corresponding source code for any GPL/LGPL component included in that release from Debian's official archives or `snapshot.debian.org`, you may request it by emailing **fernando@monkey.eng.br** or **security@monknux.monkey.eng.br** (or opening an issue on [GitHub](https://github.com/monkeyweb-orion/monknux-distro/issues)) specifying the release version and package name(s).

## 4. Trademark Notices

- **Debian** is a registered trademark of Software in the Public Interest, Inc.
- **Linux** is the registered trademark of Linus Torvalds in the U.S. and other countries.
- **Docker** and the Docker logo are trademarks or registered trademarks of Docker, Inc. in the United States and/or other countries.
- **Rust** and **Cargo** are trademarks of the Rust Foundation.

**Monknux OS** is an independent open-source project and is not affiliated with, sponsored by, or endorsed by Debian (SPI), Docker, Inc., the Linux Foundation, or the Rust Foundation.
