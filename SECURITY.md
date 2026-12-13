# Security Policy

## Supported Versions

Monknux OS is currently in **Alpha (`0.1.x`)**. Security fixes are applied to the `main` branch and the latest release tag.

| Version | Supported |
| ------- | --------- |
| `0.1.x` | Yes       |

## Reporting a Vulnerability

Please **do not** open public GitHub issues for security vulnerabilities.

Instead, report vulnerabilities via one of the following private channels:

1. **GitHub Security Advisories** (preferred): use the *"Report a vulnerability"* button under the **Security** tab of `monkeyweb-orion/monknux-distro`.
2. **Email**: send details to `fernando@monkey.eng.br` with `[SECURITY] monknux-distro` in the subject line.

Please include:
- A clear description of the vulnerability and its potential impact.
- Steps to reproduce (flavor/ISO version, storage or firewall configuration, logs).
- Any suggested fix or mitigation, if available.

We aim to acknowledge reports within **72 hours** and coordinate disclosure once a fix is ready.

## Security Model & Default Assumptions

To keep expectations transparent for operators:

- **Firewall (`fwbull`):** The `secure`, `docker`, and `podman` flavors (and ISO installs with the firewall module enabled) enforce a default-deny `nftables` policy via [`fwbull`](https://github.com/monkeyweb-orion/fwbull) with LFD and port-scan protection enabled. Note that the `containers` profile allowlists the default Docker bridge subnet (`172.17.0.0/16`) for container-to-host networking; bind host-only services to `127.0.0.1` or tighten `allow_ips` in `/etc/fwbull/fwbull.toml` when running untrusted containers.
- **UEFI Secure Boot:** VPS images and installed bare-metal systems ship Debian-signed `shim-signed` + `grub-efi-amd64-signed` for UEFI Secure Boot. Booting the Live installer ISO (`grub-mkrescue`) currently still requires Secure Boot disabled during installation.
- **SSH Hardening:** `monknux-firewall` ships `/etc/ssh/sshd_config.d/99-monknux-hardening.conf` (`PermitRootLogin prohibit-password`, `PasswordAuthentication no`). When installing from ISO with a password and **no** SSH keys (and without disabling SSH password auth), the installer writes `/etc/ssh/sshd_config.d/50-monknux-password-auth.conf` so you are not locked out.
- **Admin `sudo` Policy:** Both `cloud-init` VPS images and ISO installs grant the initial admin user `NOPASSWD:ALL` in `/etc/sudoers.d/` for headless automation ergonomics. Tighten this in `/etc/sudoers.d/` if your compliance policy requires password-prompted `sudo`.
- **Live ISO Environment:** The offline installer ISO uses root autologin on `tty1`/`ttyS0` and sets the temporary Live environment password to `root:monknux` (not copied to the installed target system). Do not expose the booted installer ISO directly to untrusted networks.
- **Unattended Configs:** Exporting `install.yaml` from the TUI writes with `0600` permissions, as the file may contain user passwords or LUKS2 passphrases. Delete temporary config files after use.
