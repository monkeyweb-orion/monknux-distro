# Contributing to Monknux OS

Thank you for your interest in contributing to **Monknux OS**!

All participants are expected to follow our [Code of Conduct](CODE_OF_CONDUCT.md).

## Quick Contributions (No Docker or QEMU Required)

You do **not** need privileged Docker or QEMU to contribute effectively. Great starting points include:

- **Rust unit tests & CLI ergonomics (`crates/`):** only requires a standard Rust toolchain (`cargo test --workspace`).
- **Translations (`EN` / `ES` / `PT` / `FR`):** installer TUI strings in `crates/monknux-install/src/i18n.rs` and website/docs/simulator strings in `site/*i18n.js`.
- **Documentation & cloud guides (`docs/`):** provider deployment recipes (Hetzner, Proxmox, OpenStack, AWS/OCI ARM64), troubleshooting tips, and `cloud-init` examples.
- **Website & interactive simulator (`site/`):** UI, accessibility, and simulator improvements testable with any local static HTTP server.

Look for issues tagged `good first issue` or `help wanted` to get started.

## Development Prerequisites

To build and test the Rust workspace locally:

- **Rust** `>= 1.88` (edition `2024`) with `rustfmt` and `clippy`
- Static musl target for distribution binaries:
  ```bash
  rustup target add x86_64-unknown-linux-musl
  ```
- **musl linker** (e.g., `musl-tools` on Debian/Ubuntu)

To build Debian packages, VPS images, and the offline ISO, and run QEMU E2E tests:

- **Docker** (with `--privileged` support for loop devices and chroot builds)
- **QEMU + OVMF + xorriso** (for `make test-vps-base` and `make test-iso`):
  ```bash
  sudo apt-get install -y qemu-system-x86 qemu-utils ovmf xorriso
  ```
- **ShellCheck** (optional locally; enforced in CI)

## Workflow

1. Fork the repository and create a topic branch from `main`.
2. Make focused, well-scoped changes.
3. Run the local quality checks before opening a PR:
   ```bash
   make check
   ```
   This verifies:
   - `VERSION` matches `Cargo.toml`
   - `cargo fmt --all -- --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace`
   - Static, packaging, site, checksums, and signed APT repository checks (`tests/test-static-checks.sh`)
4. If you change build scripts, Debian packages, or installer logic, run the relevant QEMU end-to-end test (`make test-vps-base`, `make test-iso`, and/or `make test-iso-btrfs`) and mention the results in your PR description.
5. Pull Requests are automatically routed to the appropriate maintainers via [`.github/CODEOWNERS`](.github/CODEOWNERS). Security-critical paths (`build/`, `packages/`, `.github/`, and release signing) always require maintainer approval.

## Proposing Optional Packages for the APT Repository

If you maintain an optional tool or module that fits the Monknux OS server ecosystem:

- Open a Feature Request / Discussion first with the package purpose, license, upstream repository, and dependencies.
- Packages must target Debian 13 (`trixie`), support `amd64` and `arm64` (or `all`), declare `DEBIAN/conffiles` for files under `/etc`, and use monotonic Debian versioning.
- All packages published to `https://apt.monknux.monkey.eng.br` are reviewed and signed centrally by the project release key.

## Versioning

`VERSION` at the repository root is the single source of truth for OS images and Debian packages, and must match `[workspace.package].version` in `Cargo.toml`.

## Reporting Issues

- For bugs and feature requests, please use the GitHub issue templates.
- For security vulnerabilities, see [SECURITY.md](SECURITY.md) — do not file a public issue.
