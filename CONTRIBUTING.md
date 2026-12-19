# Contributing to Monknux OS

Thank you for your interest in contributing to **Monknux OS**!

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
4. If you change build scripts, Debian packages, or installer logic, run the relevant QEMU end-to-end test (`make test-vps-base`, `make test-iso`, and/or `make test-iso-btrfs`) and mention the results in your PR description.

## Versioning

`VERSION` at the repository root is the single source of truth for OS images and Debian packages, and must match `[workspace.package].version` in `Cargo.toml`.

## Reporting Issues

- For bugs and feature requests, please use the GitHub issue templates.
- For security vulnerabilities, see [SECURITY.md](SECURITY.md) — do not file a public issue.
