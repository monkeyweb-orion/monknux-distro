window.MONKNUX_I18N = {
  en: {
    html_lang: "en",
    page_title: "Monknux OS — Minimalist Debian 13 Server Linux, Hardened in Rust",
    skip_link: "Skip to main content",
    nav_features: "Features",
    nav_downloads: "Downloads",
    nav_simulator: "Simulator",
    nav_docs: "Docs",
    nav_architecture: "Architecture",
    nav_security: "Security",
    hero_pill: "v0.5.1 Alpha \u2022 Debian 13 Stable (Trixie) \u2022 x86_64 & ARM64",
    hero_title:
      'Minimalist Linux for <span class="text-gradient">Servers &amp; VPS</span>. Hardened in Rust.',
    hero_lead:
      'Built on official <strong>Debian 13 Stable</strong> APT repositories for both <strong><code>x86_64</code></strong> and <strong><code>ARM64 (aarch64)</code></strong>, featuring the native Rust firewall <a href="https://github.com/monkeyweb-orion/fwbull" target="_blank" rel="noopener noreferrer">fwbull</a> (<code>nftables</code> + LFD + container anti-bypass), a <strong>100% offline Rust installer</strong>, and four ready-to-boot cloud flavors.',
    hero_cta_download: "Download v0.5.1",
    hero_cta_simulator: "Try Live Simulator",
    hero_cta_github: "Explore Source on GitHub",
    trust_1: "<code>x86_64</code> &amp; <code>ARM64</code> (<code>aarch64</code>)",
    trust_2: "Official Debian 13 + Signed Monknux APT",
    trust_3: "UEFI Secure Boot (ISO, installed &amp; VPS)",
    trust_4: "MIT Source & Tooling",
    cli_eyebrow: "Operations & Security",
    cli_title: "First-class Rust CLI built for real server ops",
    cli_desc:
      "Audit security posture in one command, inspect firewall state in JSON, export <code>0600</code> configuration backups, or provision bare-metal servers offline with YAML.",
    tab_rollbacks: "snapshots & --confirm",
    tab_unattended: "install.yaml (Offline)",
    feat_eyebrow: "Why Monknux OS",
    feat_title: "Opinionated security defaults without sacrificing Debian freedom",
    feat1_title: "Native <code>fwbull</code> Firewall &amp; LFD",
    feat1_desc:
      "High-performance Rust firewall using atomic <code>nftables</code>, journald Login Failure Daemon, portscan detection, live <code>fwbulltop</code> TUI, and container anti-bypass rules out of the box.",
    feat2_title: "Official Debian 13 + Signed Monknux APT",
    feat2_desc:
      'Zero forked Debian mirrors: base OS packages come straight from official <code>trixie</code>, <code>trixie-updates</code>, and <code>trixie-security</code> (<code>main contrib non-free non-free-firmware</code>), while <code>monknux-*</code> and <code>fwbull</code> updates are delivered via the GPG-signed channel at <a href="https://apt.monknux.monkey.eng.br/index.html" target="_blank" rel="noopener noreferrer"><code>apt.monknux.monkey.eng.br</code></a> (<a href="docs.html#apt-repository">setup guide</a>).',
    feat3_title: "100% Offline Rust Installer",
    feat3_desc:
      "Custom Ratatui TUI and unattended installer (<code>monknux-install</code>) in 4 languages with GRUB splash, embedded offline APT closure, rollback-safe Btrfs subvolumes (<code>@</code>/<code>@home</code>/<code>@var-log</code>/<code>@var-cache</code>/<code>@var-lib-docker</code>/<code>@snapshots</code>), LVM, LUKS2+LVM, RAID 1, rootless <code>--validate</code>, and optional <code>gh:&lt;username&gt;</code> SSH key import.",
    feat4_title: "Hardened by Default",
    feat4_desc:
      "Key-only SSH hardening, AppArmor LSM, kernel/network <code>sysctl</code> tuning, automatic security patches (<code>99-monknux-auto-upgrades</code>), ZRAM swap, and Debian-signed UEFI Secure Boot (<code>shim-signed</code>) on the installer ISO, installed systems, and VPS images (<code>x86_64</code> &amp; <code>ARM64</code>).",
    feat5_title: "Production Server Ergonomics",
    feat5_desc:
      "Unified <code>monknuxctl</code> CLI (<code>doctor --json --strict</code>, <code>snapshot list|create|rollback</code> with pre-<code>apt</code> Btrfs hook, <code>fw profile --confirm 60</code> anti-lockout timer, <code>module</code>, <code>config export/restore</code>) plus a dynamic SSH MOTD.",
    feat6_title: "Multi-Arch & Automated Builds",
    feat6_desc:
      "Cross-built for <code>x86_64</code> and <code>ARM64 (aarch64)</code> with <code>mmdebstrap</code>, Docker, and <code>rust-lld</code> \u2014 with pinned <code>fwbull</code> commits, Docker GPG fingerprint verification, <code>SHA256SUMS</code>, and QEMU OVMF/AAVMF E2E tests.",
    arch_prev_eyebrow: "Visual Architecture",
    arch_prev_title: "See how every layer of Monknux OS fits together",
    arch_prev_desc:
      "Explore interactive diagrams covering the 5-layer system stack, <code>fwbull</code> network &amp; kernel defense-in-depth, Btrfs atomic rollback layout, and the multi-arch signed build pipeline.",
    arch_prev1_title: "System Stack &amp; Modular Packages",
    arch_prev1_desc:
      "Verified boot chain, Debian 13 base, modular <code>.deb</code> flavors, optional hardening packages, and static Rust <code>musl</code> tooling.",
    arch_prev2_title: "Defense-in-Depth &amp; Network Flow",
    arch_prev2_desc:
      "<code>fwbull</code> <code>nftables</code> ingress/forward policy, container anti-bypass, key-only SSH, kernel sysctl, and zero-telemetry design.",
    arch_prev_cta: "Explore all 4 architecture diagrams \u2192",
    dl_eyebrow: "Downloads \u2014 v0.5.1 (Alpha)",
    dl_title: "Ready-to-boot ISO & VPS cloud images",
    dl_desc:
      "Choose your target architecture below. Every image ships with <code>SHA256SUMS</code> and supports optional <code>.raw.zst</code> cloud output (<code>EMIT_RAW_ZST=1</code>).",
    dl_min: "Smallest hardware tested: a virtual machine with 512 MB of RAM and an 8 GB disk. <a href=\"docs.html#install-requirements\">See the requirements</a>.",
    dl_all_assets: "All Assets & SHA256SUMS",
    tbl_image: "VPS Image (<code>.qcow2</code>)",
    tbl_stack: "Included Stack",
    tbl_platforms: "Target Platforms",
    tbl_download: "Download",
    tbl_download_aria: "Download {file}",
    tbl_release_link: "Release \u2192",
    vps_base_stack:
      "Debian 13 minimal, <code>cloud-init</code>, <code>growpart</code>, ZRAM, <code>monknuxctl</code> <em>(no firewall, SSH hardening, or auto-upgrades)</em>",
    vps_base_plat: "Private subnets & custom Packer/Ansible images (use Secure for public VPS)",
    vps_secure_stack:
      "Base + <strong><code>fwbull</code></strong> + SSH/<code>sysctl</code> hardening + AppArmor + auto-upgrades",
    vps_secure_plat: "Internet-facing VPS (Hetzner, DigitalOcean, Proxmox, KVM, OpenStack), edge nodes & bastions",
    vps_docker_stack:
      "Secure + official <strong>Docker Engine</strong> (<code>live-restore</code>, log rotation) + <code>fwbull</code> anti-bypass",
    vps_docker_plat: "Docker Compose & container production hosts",
    vps_podman_stack:
      "Secure + <strong>Podman</strong> (rootless + systemd Quadlets) + <code>fwbull</code> container profile",
    vps_podman_plat: "Daemonless / rootless OCI workloads",
    verify_checksum_label: "Verify download integrity",
    btn_copy: "Copy",
    btn_copied: "Copied",
    copied_live: "Command copied to clipboard.",
    arch_switched_live: "Switched downloads to {arch}.",
    build_eyebrow: "Build from Source",
    build_title: "Automated local multi-arch build",
    build_desc:
      "Clone the repository and build every Debian package, VPS image, and offline ISO locally with Rust and Docker.",
    build_code_label: "Multi-arch build pipeline (x86_64 & ARM64)",
    road_eyebrow: "v0.5.1 Current • Next: v1.0.0",
    road_title: "Public Roadmap",
    road1_title: "v0.3.0 \u2014 Signed APT Repository for Monknux &amp; <code>fwbull</code>",
    road1_desc:
      "GPG-signed Debian 13 APT channel at <code>apt.monknux.monkey.eng.br</code> (Cloudflare R2) delivering <code>monknux-*</code> and <code>fwbull</code> updates for <code>amd64</code> &amp; <code>arm64</code> via <code>apt upgrade</code> and <code>unattended-upgrades</code>.",
    road3_title: "v0.4.0 \u2014 Signed Live ISO, GRUB Recovery, SBOM & Frozen v1 Schemas",
    road3_desc:
      "Signed UEFI Secure Boot Live ISO, GRUB Btrfs snapshot recovery, SPDX/CycloneDX SBOM + Trivy CVE scans + SLSA attestations, and frozen <code>v1</code> JSON schemas.",
    road4_title: "v0.4.1 & v0.4.2 — Firewall Safety Fixes",
    road4_desc:
      "Unconfirmed firewall changes are also undone if the server restarts, and switching profiles no longer turns off outbound filtering. Inbound rules are now loaded before the network starts.",
    road8_title: "v0.4.3 — Virtual Machine Networking",
    road8_desc:
      "The installer no longer leaves VirtualBox and VMware machines without a network, <code>ping</code> works without root, and the boot menu and login show the Monknux name.",
    road5_title: "v0.5.0 — Optional Packages",
    road5_desc: "<code>monknuxctl harden</code> and <code>monknuxctl backup</code> run the <a href=\"docs.html#optional-packages\">optional packages</a> you install, and <code>doctor</code> shows their checks.",
    road9_title: "v0.5.1 — Private Access and Visible Boot",
    road9_desc: "<code>monknuxctl tunnel</code> runs the optional package for private access with WireGuard, and systems installed from the ISO show their services on the screen while they start.",
    road6_title: "Optional: <code>monknux-harden</code>, <code>monknux-backup</code>, and <code>monknux-tunnel</code>",
    road6_desc: "Available: <a href=\"hardening-rules.html\">ANSSI and STIG rules</a> with changes you can undo, and encrypted backups outside the server (beta), and private access with WireGuard. Next: auditing and file integrity. None of them blocks v1.0.0.",
    road7_title: "v1.0.0 — Ready for Production",
    road7_desc:
      "24-hour tests on real cloud providers, real servers in daily use, stronger APT and signing key protection, a dated support lifecycle, and complete Portuguese documentation.",
    road_link: "Read full ROADMAP.md \u2192",
    footer_brand: "Monknux OS \u2022 MIT-licensed tooling \u2022 Built on Debian 13 Stable",
    footer_docs: "Docs",
    footer_security: "Security",
    footer_contributing: "Contributing",
    footer_licenses: "Licenses",
    footer_privacy: "Privacy",
    footer_license_scope:
      'Monknux OS source code, CLI, installer, and build scripts are licensed under the <a href="https://github.com/monkeyweb-orion/monknux-distro/blob/main/LICENSE" target="_blank" rel="noopener noreferrer">MIT License</a>. Distributed ISO and VPS images aggregate third-party packages (Debian, Linux kernel, GRUB, Docker Engine, Podman, <code>fwbull</code>) that remain under their respective licenses (GPL, LGPL, Apache-2.0, BSD, etc.). See <a href="https://github.com/monkeyweb-orion/monknux-distro/blob/main/THIRD-PARTY-LICENSES.md" target="_blank" rel="noopener noreferrer">THIRD-PARTY-LICENSES.md</a>.',
    footer_trademarks:
      "Debian\u00ae is a registered trademark of Software in the Public Interest, Inc. Linux\u00ae is the registered trademark of Linus Torvalds. Docker\u00ae is a registered trademark of Docker, Inc. Monknux OS is an independent project and is not affiliated with or endorsed by these entities.",
    arch: {
      x86_64: {
        badge: "100% Offline Installer ISO \u2022 x86_64 Hybrid BIOS + UEFI",
        iso: "monknux-os-0.5.1-x86_64.iso",
        desc: "Hybrid BIOS + UEFI + Serial (ttyS0) ISO with GRUB graphical boot splash, embedded offline APT repository (fwbull, Docker Engine, Podman, LVM, LUKS2, RAID 1, cloud kernel), and monknux-install. Both Live ISO and installed targets boot natively with UEFI Secure Boot (shim-signed).",
        cta: "Download x86_64 ISO",
        vps_secure_plat: "Internet-facing VPS (Hetzner, DigitalOcean, Proxmox, KVM, OpenStack), edge nodes & bastions",
      },
      aarch64: {
        badge: "100% Offline Installer ISO \u2022 ARM64 (aarch64) UEFI",
        iso: "monknux-os-0.5.1-aarch64.iso",
        desc: "UEFI ARM64 + Serial (ttyAMA0) ISO with embedded offline APT repository (fwbull, Docker Engine, Podman, LVM, LUKS2, RAID 1, cloud kernel) and monknux-install. Both Live ISO and installed targets boot natively with UEFI Secure Boot (shim-signed).",
        cta: "Download ARM64 ISO",
        vps_secure_plat: "ARM64 cloud & KVM hosts (Hetzner CAX, AWS Graviton, Oracle Ampere, Scaleway, ARM KVM)",
      },
    },
  },

  es: {
    html_lang: "es",
    page_title: "Monknux OS — Linux minimalista para servidores Debian 13, endurecido en Rust",
    skip_link: "Saltar al contenido principal",
    nav_features: "Caracter\u00edsticas",
    nav_downloads: "Descargas",
    nav_simulator: "Simulador",
    nav_docs: "Docs",
    nav_architecture: "Arquitectura",
    nav_security: "Seguridad",
    hero_pill: "v0.5.1 Alpha \u2022 Debian 13 Stable (Trixie) \u2022 x86_64 y ARM64",
    hero_title:
      'Linux minimalista para <span class="text-gradient">Servidores y VPS</span>. Endurecido en Rust.',
    hero_lead:
      'Basado en repositorios oficiales de <strong>Debian 13 Stable</strong> para <strong><code>x86_64</code></strong> y <strong><code>ARM64 (aarch64)</code></strong>, con el firewall nativo en Rust <a href="https://github.com/monkeyweb-orion/fwbull" target="_blank" rel="noopener noreferrer">fwbull</a> (<code>nftables</code> + LFD + anti-bypass para contenedores), un <strong>instalador 100% offline en Rust</strong> y cuatro im\u00e1genes VPS listas para arrancar.',
    hero_cta_download: "Descargar v0.5.1",
    hero_cta_simulator: "Probar Simulador",
    hero_cta_github: "Ver c\u00f3digo en GitHub",
    trust_1: "<code>x86_64</code> y <code>ARM64</code> (<code>aarch64</code>)",
    trust_2: "Debian 13 oficial + APT Monknux firmado",
    trust_3: "UEFI Secure Boot (ISO, instalado y VPS)",
    trust_4: "C\u00f3digo y herramientas MIT",
    cli_eyebrow: "Operaci\u00f3n y Seguridad",
    cli_title: "CLI en Rust dise\u00f1ada para operaciones reales de servidor",
    cli_desc:
      "Audita la postura de seguridad en un solo comando, consulta el estado en JSON, exporta respaldos de configuraci\u00f3n <code>0600</code> o aprovisiona servidores bare-metal sin conexi\u00f3n con YAML.",
    tab_rollbacks: "snapshots y --confirm",
    tab_unattended: "install.yaml (Sin conexi\u00f3n)",
    feat_eyebrow: "Por qu\u00e9 Monknux OS",
    feat_title: "Seguridad opinativa por defecto sin perder la libertad de Debian",
    feat1_title: "Firewall nativo <code>fwbull</code> y LFD",
    feat1_desc:
      "Firewall de alto rendimiento en Rust con <code>nftables</code> at\u00f3mico, LFD sobre journald, detecci\u00f3n de escaneo de puertos, TUI en vivo <code>fwbulltop</code> y reglas anti-bypass para contenedores.",
    feat2_title: "Debian 13 oficial + APT Monknux firmado",
    feat2_desc:
      'Sin espejos Debian bifurcados: los paquetes base provienen directamente de los repositorios oficiales <code>trixie</code>, <code>trixie-updates</code> y <code>trixie-security</code> (<code>main contrib non-free non-free-firmware</code>), mientras <code>monknux-*</code> y <code>fwbull</code> reciben actualizaciones firmadas con GPG en <a href="https://apt.monknux.monkey.eng.br/index.html" target="_blank" rel="noopener noreferrer"><code>apt.monknux.monkey.eng.br</code></a> (<a href="docs.html#apt-repository">gu\u00eda</a>).',
    feat3_title: "Instalador Rust 100% offline",
    feat3_desc:
      "Instalador TUI en Ratatui y modo desatendido (<code>monknux-install</code>) en 4 idiomas con splash GRUB, repositorio APT offline integrado, subvol\u00famenes Btrfs seguros para rollback (<code>@</code>/<code>@home</code>/<code>@var-log</code>/<code>@var-cache</code>/<code>@var-lib-docker</code>/<code>@snapshots</code>), LVM, LUKS2+LVM, RAID 1, <code>--validate</code> sin root e importaci\u00f3n opcional <code>gh:&lt;usuario&gt;</code>.",
    feat4_title: "Endurecido de f\u00e1brica",
    feat4_desc:
      "SSH solo por clave, AppArmor LSM, ajuste <code>sysctl</code> de kernel y red, parches autom\u00e1ticos de seguridad (<code>99-monknux-auto-upgrades</code>), ZRAM y UEFI Secure Boot firmado por Debian (<code>shim-signed</code>) en la ISO de instalaci\u00f3n, los sistemas instalados y las im\u00e1genes VPS (<code>x86_64</code> y <code>ARM64</code>).",
    feat5_title: "Ergonom\u00eda de servidor en producci\u00f3n",
    feat5_desc:
      "CLI unificada <code>monknuxctl</code> (<code>doctor --json --strict</code>, <code>snapshot list|create|rollback</code> con hook Btrfs pre-<code>apt</code>, temporizador anti-bloqueo <code>fw profile --confirm 60</code>, <code>module</code>, <code>config export/restore</code>) y MOTD din\u00e1mico por SSH.",
    feat6_title: "Multi-arquitectura y automatizado",
    feat6_desc:
      "Compilaci\u00f3n cruzada para <code>x86_64</code> y <code>ARM64 (aarch64)</code> con <code>mmdebstrap</code>, Docker y <code>rust-lld</code>, commit fijado de <code>fwbull</code>, verificaci\u00f3n GPG de Docker, <code>SHA256SUMS</code> y pruebas QEMU OVMF/AAVMF.",
    arch_prev_eyebrow: "Arquitectura Visual",
    arch_prev_title: "Ve c\u00f3mo encaja cada capa de Monknux OS",
    arch_prev_desc:
      "Explora diagramas interactivos que cubren el stack de 5 capas, la defensa en profundidad de red y kernel con <code>fwbull</code>, el esquema de rollback at\u00f3mico Btrfs y el pipeline multi-arquitectura firmado.",
    arch_prev1_title: "Stack del Sistema y Paquetes Modulares",
    arch_prev1_desc:
      "Cadena de arranque verificada, base Debian 13, flavors <code>.deb</code> modulares, paquetes opcionales de endurecimiento y binarios est\u00e1ticos Rust <code>musl</code>.",
    arch_prev2_title: "Defensa en Profundidad y Flujo de Red",
    arch_prev2_desc:
      "Pol\u00edtica ingress/forward de <code>fwbull</code> en <code>nftables</code>, anti-bypass para contenedores, SSH solo por clave, sysctl del kernel y cero telemetr\u00eda.",
    arch_prev_cta: "Explorar los 4 diagramas de arquitectura \u2192",
    dl_eyebrow: "Descargas \u2014 v0.5.1 (Alpha)",
    dl_title: "ISO e im\u00e1genes VPS listas para arrancar",
    dl_desc:
      "Elige tu arquitectura abajo. Cada imagen incluye <code>SHA256SUMS</code> y soporte opcional para formato cloud <code>.raw.zst</code> (<code>EMIT_RAW_ZST=1</code>).",
    dl_min: "Hardware mínimo probado: una máquina virtual con 512 MB de RAM y un disco de 8 GB. <a href=\"docs.html#install-requirements\">Consulta los requisitos</a>.",
    dl_all_assets: "Todos los archivos y SHA256SUMS",
    tbl_image: "Imagen VPS (<code>.qcow2</code>)",
    tbl_stack: "Stack incluido",
    tbl_platforms: "Plataformas objetivo",
    tbl_download: "Descarga",
    tbl_download_aria: "Descargar {file}",
    tbl_release_link: "Release \u2192",
    vps_base_stack:
      "Debian 13 m\u00ednimo, <code>cloud-init</code>, <code>growpart</code>, ZRAM, <code>monknuxctl</code> <em>(sin firewall, hardening SSH ni auto-upgrades)</em>",
    vps_base_plat: "Subredes privadas e im\u00e1genes Packer/Ansible (usa Secure para VPS p\u00fablicos)",
    vps_secure_stack:
      "Base + <strong><code>fwbull</code></strong> + endurecimiento SSH/<code>sysctl</code> + AppArmor + actualizaciones autom\u00e1ticas",
    vps_secure_plat: "VPS p\u00fablicos (Hetzner, DigitalOcean, Proxmox, KVM, OpenStack), nodos edge y bastiones",
    vps_docker_stack:
      "Secure + <strong>Docker Engine</strong> oficial (<code>live-restore</code>, rotaci\u00f3n de logs) + anti-bypass <code>fwbull</code>",
    vps_docker_plat: "Hosts de producci\u00f3n Docker Compose y contenedores",
    vps_podman_stack:
      "Secure + <strong>Podman</strong> (rootless + systemd Quadlets) + perfil de contenedores <code>fwbull</code>",
    vps_podman_plat: "Cargas OCI sin daemon / rootless",
    verify_checksum_label: "Verificar integridad de la descarga",
    btn_copy: "Copiar",
    btn_copied: "Copiado",
    copied_live: "Comando copiado al portapapeles.",
    arch_switched_live: "Descargas cambiadas a {arch}.",
    build_eyebrow: "Compilar desde el c\u00f3digo fuente",
    build_title: "Build local multi-arquitectura automatizado",
    build_desc:
      "Clona el repositorio y genera cada paquete Debian, imagen VPS e ISO sin conexi\u00f3n localmente con Rust y Docker.",
    build_code_label: "Pipeline multi-arquitectura (x86_64 y ARM64)",
    road_eyebrow: "v0.5.1 actual • Próxima: v1.0.0",
    road_title: "Hoja de ruta p\u00fablica",
    road1_title: "v0.3.0 \u2014 Repositorio APT firmado para Monknux y <code>fwbull</code>",
    road1_desc:
      "Canal APT Debian 13 firmado con GPG en <code>apt.monknux.monkey.eng.br</code> (Cloudflare R2) con actualizaciones de <code>monknux-*</code> y <code>fwbull</code> para <code>amd64</code> y <code>arm64</code> v\u00eda <code>apt upgrade</code> y <code>unattended-upgrades</code>.",
    road3_title: "v0.4.0 \u2014 Live ISO firmada, recuperaci\u00f3n GRUB, SBOM y esquemas v1",
    road3_desc:
      "Live ISO UEFI Secure Boot firmada, recuperación de snapshots Btrfs en GRUB, SBOM SPDX/CycloneDX + escaneo CVE Trivy + attestations SLSA y esquemas <code>v1</code> congelados.",
    road4_title: "v0.4.1 & v0.4.2 — Correcciones de seguridad del firewall",
    road4_desc:
      "Los cambios de firewall sin confirmar también se deshacen si el servidor se reinicia, y cambiar de perfil ya no desactiva el filtro de salida. Las reglas de entrada ahora se cargan antes de que se inicie la red.",
    road8_title: "v0.4.3 — Red en máquinas virtuales",
    road8_desc:
      "El instalador ya no deja sin red a las máquinas de VirtualBox y VMware, <code>ping</code> funciona sin root, y el menú de arranque y el inicio de sesión muestran el nombre Monknux.",
    road5_title: "v0.5.0 — Paquetes opcionales",
    road5_desc: "<code>monknuxctl harden</code> y <code>monknuxctl backup</code> usan los <a href=\"docs.html#optional-packages\">paquetes opcionales</a> que instales, y <code>doctor</code> muestra sus comprobaciones.",
    road9_title: "v0.5.1 — Acceso privado y arranque visible",
    road9_desc: "<code>monknuxctl tunnel</code> usa el paquete opcional de acceso privado con WireGuard, y los sistemas instalados con la ISO muestran sus servicios en la pantalla durante el arranque.",
    road6_title: "Opcionales: <code>monknux-harden</code>, <code>monknux-backup</code> y <code>monknux-tunnel</code>",
    road6_desc: "Disponibles: <a href=\"hardening-rules.html\">reglas de ANSSI y del STIG</a>, con cambios que se pueden deshacer, copias cifradas fuera del servidor (beta) y acceso privado con WireGuard. A continuación: auditoría e integridad de archivos. Ninguno bloquea la v1.0.0.",
    road7_title: "v1.0.0 — Lista para producción",
    road7_desc:
      "Pruebas de 24 horas en proveedores reales, servidores reales en uso diario, mayor protección de APT y de las claves de firma, ciclo de soporte con fechas y documentación completa en portugués.",
    road_link: "Leer ROADMAP.md completo \u2192",
    footer_brand: "Monknux OS \u2022 Herramientas bajo MIT \u2022 Basado en Debian 13 Stable",
    footer_docs: "Documentaci\u00f3n",
    footer_security: "Seguridad",
    footer_contributing: "Contribuir",
    footer_licenses: "Licencias",
    footer_privacy: "Privacidad",
    footer_license_scope:
      'El c\u00f3digo fuente, CLI, instalador y scripts de construcci\u00f3n de Monknux OS est\u00e1n bajo la <a href="https://github.com/monkeyweb-orion/monknux-distro/blob/main/LICENSE" target="_blank" rel="noopener noreferrer">Licencia MIT</a>. Las im\u00e1genes ISO y VPS distribuidas agregan paquetes de terceros (Debian, kernel Linux, GRUB, Docker Engine, Podman, <code>fwbull</code>) que conservan sus respectivas licencias (GPL, LGPL, Apache-2.0, BSD, etc.). Consulta <a href="https://github.com/monkeyweb-orion/monknux-distro/blob/main/THIRD-PARTY-LICENSES.md" target="_blank" rel="noopener noreferrer">THIRD-PARTY-LICENSES.md</a>.',
    footer_trademarks:
      "Debian\u00ae es una marca registrada de Software in the Public Interest, Inc. Linux\u00ae es una marca registrada de Linus Torvalds. Docker\u00ae es una marca registrada de Docker, Inc. Monknux OS es un proyecto independiente y no est\u00e1 afiliado ni respaldado por estas entidades.",
    arch: {
      x86_64: {
        badge: "ISO Instalador 100% Offline \u2022 x86_64 H\u00edbrida BIOS + UEFI",
        iso: "monknux-os-0.5.1-x86_64.iso",
        desc: "ISO h\u00edbrida BIOS + UEFI + Serial (ttyS0) con splash gr\u00e1fico en GRUB, repositorio APT offline integrado (fwbull, Docker Engine, Podman, LVM, LUKS2, RAID 1, kernel cloud) y monknux-install. Tanto la Live ISO como los sistemas instalados soportan UEFI Secure Boot de forma nativa (shim-signed).",
        cta: "Descargar ISO x86_64",
        vps_secure_plat: "VPS p\u00fablicos (Hetzner, DigitalOcean, Proxmox, KVM, OpenStack), nodos edge y bastiones",
      },
      aarch64: {
        badge: "ISO Instalador 100% Offline \u2022 ARM64 (aarch64) UEFI",
        iso: "monknux-os-0.5.1-aarch64.iso",
        desc: "ISO UEFI ARM64 + Serial (ttyAMA0) con repositorio APT offline integrado (fwbull, Docker Engine, Podman, LVM, LUKS2, RAID 1, kernel cloud) y monknux-install. Tanto la Live ISO como los sistemas instalados soportan UEFI Secure Boot de forma nativa (shim-signed).",
        cta: "Descargar ISO ARM64",
        vps_secure_plat: "Hosts cloud y KVM ARM64 (Hetzner CAX, AWS Graviton, Oracle Ampere, Scaleway, ARM KVM)",
      },
    },
  },

  pt: {
    html_lang: "pt-BR",
    page_title: "Monknux OS — Linux minimalista para servidores Debian 13, endurecido em Rust",
    skip_link: "Pular para o conte\u00fado principal",
    nav_features: "Recursos",
    nav_downloads: "Downloads",
    nav_simulator: "Simulador",
    nav_docs: "Docs",
    nav_architecture: "Arquitetura",
    nav_security: "Segurança",
    hero_pill: "v0.5.1 Alpha \u2022 Debian 13 Stable (Trixie) \u2022 x86_64 e ARM64",
    hero_title:
      'Linux minimalista para <span class="text-gradient">Servidores e VPS</span>. Endurecido em Rust.',
    hero_lead:
      'Constru\u00eddo sobre os reposit\u00f3rios oficiais do <strong>Debian 13 Stable</strong> para <strong><code>x86_64</code></strong> e <strong><code>ARM64 (aarch64)</code></strong>, com o firewall nativo em Rust <a href="https://github.com/monkeyweb-orion/fwbull" target="_blank" rel="noopener noreferrer">fwbull</a> (<code>nftables</code> + LFD + anti-bypass para containers), um <strong>instalador 100% offline em Rust</strong> e quatro flavors VPS prontos para boot.',
    hero_cta_download: "Baixar v0.5.1",
    hero_cta_simulator: "Testar Simulador",
    hero_cta_github: "Ver c\u00f3digo no GitHub",
    trust_1: "<code>x86_64</code> e <code>ARM64</code> (<code>aarch64</code>)",
    trust_2: "Debian 13 oficial + APT Monknux assinado",
    trust_3: "UEFI Secure Boot (ISO, instalado e VPS)",
    trust_4: "C\u00f3digo e ferramentas MIT",
    cli_eyebrow: "Opera\u00e7\u00e3o e Seguran\u00e7a",
    cli_title: "CLI em Rust feita para opera\u00e7\u00e3o real de servidores",
    cli_desc:
      "Audite a postura de seguran\u00e7a em um comando, consulte o firewall em JSON, exporte backups de configura\u00e7\u00e3o com permiss\u00e3o <code>0600</code> ou provisione servidores bare-metal offline via YAML.",
    tab_rollbacks: "snapshots e --confirm",
    tab_unattended: "install.yaml (Offline)",
    feat_eyebrow: "Por que Monknux OS",
    feat_title: "Seguran\u00e7a opinativa de f\u00e1brica sem abrir m\u00e3o da liberdade do Debian",
    feat1_title: "Firewall nativo <code>fwbull</code> e LFD",
    feat1_desc:
      "Firewall de alta performance em Rust usando <code>nftables</code> at\u00f4mico, LFD via journald, detec\u00e7\u00e3o de portscan, TUI ao vivo <code>fwbulltop</code> e regras anti-bypass de containers prontas para uso.",
    feat2_title: "Debian 13 oficial + APT Monknux assinado",
    feat2_desc:
      'Sem espelhos Debian bifurcados: os pacotes base v\u00eam direto dos reposit\u00f3rios oficiais <code>trixie</code>, <code>trixie-updates</code> e <code>trixie-security</code> (<code>main contrib non-free non-free-firmware</code>), enquanto <code>monknux-*</code> e <code>fwbull</code> recebem atualiza\u00e7\u00f5es assinadas com GPG via <a href="https://apt.monknux.monkey.eng.br/index.html" target="_blank" rel="noopener noreferrer"><code>apt.monknux.monkey.eng.br</code></a> (<a href="docs.html#apt-repository">guia</a>).',
    feat3_title: "Instalador Rust 100% offline",
    feat3_desc:
      "Instalador TUI em Ratatui e modo unattended (<code>monknux-install</code>) em 4 idiomas com splash no GRUB, reposit\u00f3rio APT offline embutido, subvolumes Btrfs seguros para rollback (<code>@</code>/<code>@home</code>/<code>@var-log</code>/<code>@var-cache</code>/<code>@var-lib-docker</code>/<code>@snapshots</code>), LVM, LUKS2+LVM, RAID 1, <code>--validate</code> sem root e importa\u00e7\u00e3o opcional <code>gh:&lt;usu\u00e1rio&gt;</code>.",
    feat4_title: "Endurecido por padr\u00e3o",
    feat4_desc:
      "SSH apenas por chave, AppArmor LSM, tuning <code>sysctl</code> de kernel e rede, atualiza\u00e7\u00f5es autom\u00e1ticas de seguran\u00e7a (<code>99-monknux-auto-upgrades</code>), ZRAM e UEFI Secure Boot assinado pelo Debian (<code>shim-signed</code>) na ISO de instala\u00e7\u00e3o, nos sistemas instalados e nas imagens VPS (<code>x86_64</code> e <code>ARM64</code>).",
    feat5_title: "Ergonomia de servidor em produ\u00e7\u00e3o",
    feat5_desc:
      "CLI unificada <code>monknuxctl</code> (<code>doctor --json --strict</code>, <code>snapshot list|create|rollback</code> com hook Btrfs pr\u00e9-<code>apt</code>, timer anti-lockout <code>fw profile --confirm 60</code>, <code>module</code>, <code>config export/restore</code>) e MOTD din\u00e2mico no SSH.",
    feat6_title: "Multi-arquitetura e automatizado",
    feat6_desc:
      "Compila\u00e7\u00e3o cruzada para <code>x86_64</code> e <code>ARM64 (aarch64)</code> com <code>mmdebstrap</code>, Docker e <code>rust-lld</code> \u2014 com commit fixado do <code>fwbull</code>, valida\u00e7\u00e3o de fingerprint GPG do Docker, <code>SHA256SUMS</code> e testes QEMU OVMF/AAVMF.",
    arch_prev_eyebrow: "Arquitetura Visual",
    arch_prev_title: "Veja como cada camada do Monknux OS se encaixa",
    arch_prev_desc:
      "Explore diagramas interativos cobrindo a pilha de 5 camadas, defesa em profundidade de rede e kernel com <code>fwbull</code>, layout de rollback at\u00f4mico Btrfs e o pipeline de build multi-arquitetura assinado.",
    arch_prev1_title: "Pilha do Sistema e Pacotes Modulares",
    arch_prev1_desc:
      "Cadeia de boot verificada, base Debian 13, flavors <code>.deb</code> modulares, pacotes opcionais de hardening e ferramentas est\u00e1ticas em Rust <code>musl</code>.",
    arch_prev2_title: "Defesa em Profundidade e Fluxo de Rede",
    arch_prev2_desc:
      "Pol\u00edtica ingress/forward do <code>fwbull</code> em <code>nftables</code>, anti-bypass de containers, SSH apenas por chave, sysctl do kernel e zero telemetria.",
    arch_prev_cta: "Explorar os 4 diagramas de arquitetura \u2192",
    dl_eyebrow: "Downloads \u2014 v0.5.1 (Alpha)",
    dl_title: "ISO e imagens VPS prontas para boot",
    dl_desc:
      "Escolha sua arquitetura abaixo. Todas as imagens incluem <code>SHA256SUMS</code> e suportam sa\u00edda cloud <code>.raw.zst</code> opcional (<code>EMIT_RAW_ZST=1</code>).",
    dl_min: "Menor hardware testado: uma máquina virtual com 512 MB de RAM e disco de 8 GB. <a href=\"docs.html#install-requirements\">Veja os requisitos</a>.",
    dl_all_assets: "Todos os arquivos e SHA256SUMS",
    tbl_image: "Imagem VPS (<code>.qcow2</code>)",
    tbl_stack: "Stack inclu\u00edda",
    tbl_platforms: "Plataformas alvo",
    tbl_download: "Download",
    tbl_download_aria: "Baixar {file}",
    tbl_release_link: "Release \u2192",
    vps_base_stack:
      "Debian 13 m\u00ednimo, <code>cloud-init</code>, <code>growpart</code>, ZRAM, <code>monknuxctl</code> <em>(sem firewall, hardening SSH ou auto-upgrades)</em>",
    vps_base_plat: "Sub-redes privadas e imagens Packer/Ansible (use Secure em VPS p\u00fablicos)",
    vps_secure_stack:
      "Base + <strong><code>fwbull</code></strong> + hardening SSH/<code>sysctl</code> + AppArmor + auto-upgrades",
    vps_secure_plat: "VPS expostos \u00e0 internet (Hetzner, DigitalOcean, Proxmox, KVM, OpenStack), n\u00f3s edge e bastions",
    vps_docker_stack:
      "Secure + <strong>Docker Engine</strong> oficial (<code>live-restore</code>, rota\u00e7\u00e3o de logs) + anti-bypass <code>fwbull</code>",
    vps_docker_plat: "Hosts de produ\u00e7\u00e3o Docker Compose e containers",
    vps_podman_stack:
      "Secure + <strong>Podman</strong> (rootless + systemd Quadlets) + perfil de containers <code>fwbull</code>",
    vps_podman_plat: "Workloads OCI sem daemon / rootless",
    verify_checksum_label: "Verificar integridade do download",
    btn_copy: "Copiar",
    btn_copied: "Copiado",
    copied_live: "Comando copiado para a \u00e1rea de transfer\u00eancia.",
    arch_switched_live: "Downloads alternados para {arch}.",
    build_eyebrow: "Compilar do c\u00f3digo-fonte",
    build_title: "Build local multi-arquitetura automatizado",
    build_desc:
      "Clone o reposit\u00f3rio e gere cada pacote Debian, imagem VPS e ISO offline localmente com Rust e Docker.",
    build_code_label: "Pipeline multi-arquitetura (x86_64 e ARM64)",
    road_eyebrow: "v0.5.1 atual • Próxima: v1.0.0",
    road_title: "Roadmap P\u00fablico",
    road1_title: "v0.3.0 \u2014 Reposit\u00f3rio APT assinado para Monknux e <code>fwbull</code>",
    road1_desc:
      "Canal APT Debian 13 assinado com GPG em <code>apt.monknux.monkey.eng.br</code> (Cloudflare R2) entregando atualiza\u00e7\u00f5es de <code>monknux-*</code> e <code>fwbull</code> para <code>amd64</code> e <code>arm64</code> via <code>apt upgrade</code> e <code>unattended-upgrades</code>.",
    road3_title: "v0.4.0 \u2014 Live ISO assinada, recupera\u00e7\u00e3o GRUB, SBOM e schemas v1",
    road3_desc:
      "Live ISO com UEFI Secure Boot assinado, boot de snapshots Btrfs no GRUB, SBOM SPDX/CycloneDX + scan CVE Trivy + attestations SLSA e schemas <code>v1</code> congelados.",
    road4_title: "v0.4.1 & v0.4.2 — Correções de segurança do firewall",
    road4_desc:
      "Mudanças de firewall não confirmadas também são desfeitas se o servidor reiniciar, e trocar de perfil não desliga mais o filtro de saída. As regras de entrada agora são carregadas antes de a rede iniciar.",
    road8_title: "v0.4.3 — Rede em máquinas virtuais",
    road8_desc:
      "O instalador não deixa mais máquinas do VirtualBox e do VMware sem rede, o <code>ping</code> funciona sem root, e o menu de boot e o login mostram o nome Monknux.",
    road5_title: "v0.5.0 — Pacotes opcionais",
    road5_desc: "<code>monknuxctl harden</code> e <code>monknuxctl backup</code> usam os <a href=\"docs.html#optional-packages\">pacotes opcionais</a> que você instalar, e o <code>doctor</code> mostra as verificações deles.",
    road9_title: "v0.5.1 — Acesso privado e inicialização visível",
    road9_desc: "<code>monknuxctl tunnel</code> usa o pacote opcional de acesso privado com WireGuard, e os sistemas instalados pela ISO mostram os serviços na tela durante a inicialização.",
    road6_title: "Opcionais: <code>monknux-harden</code>, <code>monknux-backup</code> e <code>monknux-tunnel</code>",
    road6_desc: "Disponíveis: <a href=\"hardening-rules.html\">regras do ANSSI e do STIG</a>, com mudanças que podem ser desfeitas, backup criptografado fora do servidor (beta) e acesso privado com WireGuard. A seguir: auditoria e integridade de arquivos. Nenhum deles bloqueia a v1.0.0.",
    road7_title: "v1.0.0 — Pronta para produção",
    road7_desc:
      "Testes de 24 horas em provedores reais, servidores reais em uso diário, mais proteção para o APT e as chaves de assinatura, ciclo de suporte com datas e documentação completa em português.",
    road_link: "Ler ROADMAP.md completo \u2192",
    footer_brand: "Monknux OS \u2022 Ferramentas sob MIT \u2022 Baseado no Debian 13 Stable",
    footer_docs: "Documenta\u00e7\u00e3o",
    footer_security: "Seguran\u00e7a",
    footer_contributing: "Contribuir",
    footer_licenses: "Licen\u00e7as",
    footer_privacy: "Privacidade",
    footer_license_scope:
      'O c\u00f3digo-fonte, CLI, instalador e scripts de build do Monknux OS s\u00e3o licenciados sob a <a href="https://github.com/monkeyweb-orion/monknux-distro/blob/main/LICENSE" target="_blank" rel="noopener noreferrer">Licen\u00e7a MIT</a>. As imagens ISO e VPS distribu\u00eddas agregam pacotes de terceiros (Debian, kernel Linux, GRUB, Docker Engine, Podman, <code>fwbull</code>) que permanecem sob suas respectivas licen\u00e7as (GPL, LGPL, Apache-2.0, BSD, etc.). Veja <a href="https://github.com/monkeyweb-orion/monknux-distro/blob/main/THIRD-PARTY-LICENSES.md" target="_blank" rel="noopener noreferrer">THIRD-PARTY-LICENSES.md</a>.',
    footer_trademarks:
      "Debian\u00ae \u00e9 marca registrada da Software in the Public Interest, Inc. Linux\u00ae \u00e9 marca registrada de Linus Torvalds. Docker\u00ae \u00e9 marca registrada da Docker, Inc. O Monknux OS \u00e9 um projeto independente e n\u00e3o possui afilia\u00e7\u00e3o ou endosso dessas entidades.",
    arch: {
      x86_64: {
        badge: "ISO Instalador 100% Offline \u2022 x86_64 H\u00edbrida BIOS + UEFI",
        iso: "monknux-os-0.5.1-x86_64.iso",
        desc: "ISO h\u00edbrida BIOS + UEFI + Serial (ttyS0) com splash gr\u00e1fico no GRUB, reposit\u00f3rio APT offline embutido (fwbull, Docker Engine, Podman, LVM, LUKS2, RAID 1, kernel cloud) e monknux-install. Tanto a Live ISO quanto os sistemas instalados suportam UEFI Secure Boot nativamente (shim-signed).",
        cta: "Baixar ISO x86_64",
        vps_secure_plat: "VPS expostos \u00e0 internet (Hetzner, DigitalOcean, Proxmox, KVM, OpenStack), n\u00f3s edge e bastions",
      },
      aarch64: {
        badge: "ISO Instalador 100% Offline \u2022 ARM64 (aarch64) UEFI",
        iso: "monknux-os-0.5.1-aarch64.iso",
        desc: "ISO UEFI ARM64 + Serial (ttyAMA0) com reposit\u00f3rio APT offline embutido (fwbull, Docker Engine, Podman, LVM, LUKS2, RAID 1, kernel cloud) e monknux-install. Tanto a Live ISO quanto os sistemas instalados suportam UEFI Secure Boot nativamente (shim-signed).",
        cta: "Baixar ISO ARM64",
        vps_secure_plat: "Hosts cloud e KVM ARM64 (Hetzner CAX, AWS Graviton, Oracle Ampere, Scaleway, ARM KVM)",
      },
    },
  },

  fr: {
    html_lang: "fr",
    page_title: "Monknux OS — Linux serveur minimaliste Debian 13, durci en Rust",
    skip_link: "Aller au contenu principal",
    nav_features: "Fonctionnalit\u00e9s",
    nav_downloads: "T\u00e9l\u00e9chargements",
    nav_simulator: "Simulateur",
    nav_docs: "Docs",
    nav_architecture: "Architecture",
    nav_security: "Sécurité",
    hero_pill: "v0.5.1 Alpha \u2022 Debian 13 Stable (Trixie) \u2022 x86_64 & ARM64",
    hero_title:
      'Linux minimaliste pour <span class="text-gradient">Serveurs &amp; VPS</span>. Durci en Rust.',
    hero_lead:
      'Bas\u00e9 sur les d\u00e9p\u00f4ts officiels <strong>Debian 13 Stable</strong> pour <strong><code>x86_64</code></strong> et <strong><code>ARM64 (aarch64)</code></strong>, avec le pare-feu natif en Rust <a href="https://github.com/monkeyweb-orion/fwbull" target="_blank" rel="noopener noreferrer">fwbull</a> (<code>nftables</code> + LFD + anti-contournement conteneurs), un <strong>installateur 100% hors-ligne en Rust</strong> et quatre images VPS pr\u00eates \u00e0 d\u00e9marrer.',
    hero_cta_download: "T\u00e9l\u00e9charger v0.5.1",
    hero_cta_simulator: "Essayer le Simulateur",
    hero_cta_github: "Voir le code sur GitHub",
    trust_1: "<code>x86_64</code> &amp; <code>ARM64</code> (<code>aarch64</code>)",
    trust_2: "Debian 13 officiel + APT Monknux sign\u00e9",
    trust_3: "UEFI Secure Boot (ISO, install\u00e9 &amp; VPS)",
    trust_4: "Code & outils sous MIT",
    cli_eyebrow: "Exploitation & S\u00e9curit\u00e9",
    cli_title: "CLI Rust con\u00e7ue pour l\u2019exploitation serveur r\u00e9elle",
    cli_desc:
      "Auditez votre posture de s\u00e9curit\u00e9 en une commande, consultez l\u2019\u00e9tat du pare-feu en JSON, exportez des sauvegardes <code>0600</code> ou provisionnez des serveurs bare-metal hors-ligne via YAML.",
    tab_rollbacks: "snapshots & --confirm",
    tab_unattended: "install.yaml (Hors-ligne)",
    feat_eyebrow: "Pourquoi Monknux OS",
    feat_title: "Des r\u00e9glages de s\u00e9curit\u00e9 stricts sans sacrifier la libert\u00e9 Debian",
    feat1_title: "Pare-feu natif <code>fwbull</code> &amp; LFD",
    feat1_desc:
      "Pare-feu Rust haute performance sur <code>nftables</code> atomique, LFD via journald, d\u00e9tection de scans de ports, TUI en direct <code>fwbulltop</code> et r\u00e8gles anti-contournement pour conteneurs.",
    feat2_title: "Debian 13 officiel + APT Monknux sign\u00e9",
    feat2_desc:
      'Aucun miroir Debian fork\u00e9 : les paquets de base proviennent directement de <code>trixie</code>, <code>trixie-updates</code> et <code>trixie-security</code> (<code>main contrib non-free non-free-firmware</code>), tandis que <code>monknux-*</code> et <code>fwbull</code> re\u00e7oivent leurs mises \u00e0 jour sign\u00e9es GPG via <a href="https://apt.monknux.monkey.eng.br/index.html" target="_blank" rel="noopener noreferrer"><code>apt.monknux.monkey.eng.br</code></a> (<a href="docs.html#apt-repository">guide</a>).',
    feat3_title: "Installateur Rust 100% hors-ligne",
    feat3_desc:
      "Installateur TUI Ratatui et mode automatis\u00e9 (<code>monknux-install</code>) en 4 langues avec \u00e9cran GRUB, d\u00e9p\u00f4t APT hors-ligne, sous-volumes Btrfs s\u00fbrs pour rollback (<code>@</code>/<code>@home</code>/<code>@var-log</code>/<code>@var-cache</code>/<code>@var-lib-docker</code>/<code>@snapshots</code>), LVM, LUKS2+LVM, RAID 1, <code>--validate</code> sans root et import SSH <code>gh:&lt;utilisateur&gt;</code>.",
    feat4_title: "Durci par d\u00e9faut",
    feat4_desc:
      "SSH par cl\u00e9 uniquement, AppArmor LSM, r\u00e9glages <code>sysctl</code> noyau/r\u00e9seau, mises \u00e0 jour de s\u00e9curit\u00e9 automatiques (<code>99-monknux-auto-upgrades</code>), swap ZRAM et UEFI Secure Boot sign\u00e9 Debian (<code>shim-signed</code>) sur l\u2019ISO d\u2019installation, les syst\u00e8mes install\u00e9s et les images VPS (<code>x86_64</code> &amp; <code>ARM64</code>).",
    feat5_title: "Ergonomie serveur en production",
    feat5_desc:
      "CLI unifi\u00e9e <code>monknuxctl</code> (<code>doctor --json --strict</code>, <code>snapshot list|create|rollback</code> avec hook Btrfs pr\u00e9-<code>apt</code>, minuterie anti-verrouillage <code>fw profile --confirm 60</code>, <code>module</code>, <code>config export/restore</code>) et MOTD SSH dynamique.",
    feat6_title: "Multi-architecture & automatis\u00e9",
    feat6_desc:
      "Compilation crois\u00e9e <code>x86_64</code> et <code>ARM64 (aarch64)</code> avec <code>mmdebstrap</code>, Docker et <code>rust-lld</code> \u2014 commit <code>fwbull</code> \u00e9pingl\u00e9, v\u00e9rification d\u2019empreinte GPG Docker, <code>SHA256SUMS</code> et tests QEMU OVMF/AAVMF.",
    arch_prev_eyebrow: "Architecture Visuelle",
    arch_prev_title: "D\u00e9couvrez comment s\u2019assemblent les couches de Monknux OS",
    arch_prev_desc:
      "Explorez des sch\u00e9mas interactifs couvrant la pile en 5 couches, la d\u00e9fense en profondeur r\u00e9seau et noyau avec <code>fwbull</code>, le sch\u00e9ma de rollback atomique Btrfs et le pipeline de build multi-architecture sign\u00e9.",
    arch_prev1_title: "Pile Syst\u00e8me et Paquets Modulaires",
    arch_prev1_desc:
      "Cha\u00eene de d\u00e9marrage v\u00e9rifi\u00e9e, base Debian 13, profils <code>.deb</code> modulaires, paquets de durcissement optionnels et outils statiques Rust <code>musl</code>.",
    arch_prev2_title: "D\u00e9fense en Profondeur et Flux R\u00e9seau",
    arch_prev2_desc:
      "Politique ingress/forward <code>fwbull</code> sur <code>nftables</code>, anti-contournement conteneurs, SSH par cl\u00e9 uniquement, sysctl noyau et z\u00e9ro t\u00e9l\u00e9m\u00e9trie.",
    arch_prev_cta: "Explorer les 4 sch\u00e9mas d\u2019architecture \u2192",
    dl_eyebrow: "T\u00e9l\u00e9chargements \u2014 v0.5.1 (Alpha)",
    dl_title: "ISO et images VPS pr\u00eates \u00e0 d\u00e9marrer",
    dl_desc:
      "Choisissez votre architecture ci-dessous. Chaque image inclut <code>SHA256SUMS</code> et prend en charge le format cloud <code>.raw.zst</code> en option (<code>EMIT_RAW_ZST=1</code>).",
    dl_min: "Plus petite configuration testée : une machine virtuelle avec 512 Mo de RAM et un disque de 8 Go. <a href=\"docs.html#install-requirements\">Voir la configuration requise</a>.",
    dl_all_assets: "Tous les fichiers & SHA256SUMS",
    tbl_image: "Image VPS (<code>.qcow2</code>)",
    tbl_stack: "Stack incluse",
    tbl_platforms: "Plateformes cibles",
    tbl_download: "T\u00e9l\u00e9charger",
    tbl_download_aria: "T\u00e9l\u00e9charger {file}",
    tbl_release_link: "Release \u2192",
    vps_base_stack:
      "Debian 13 minimal, <code>cloud-init</code>, <code>growpart</code>, ZRAM, <code>monknuxctl</code> <em>(sans pare-feu, durcissement SSH ni auto-upgrades)</em>",
    vps_base_plat: "R\u00e9seaux priv\u00e9s & images Packer/Ansible (utilisez Secure sur VPS public)",
    vps_secure_stack:
      "Base + <strong><code>fwbull</code></strong> + durcissement SSH/<code>sysctl</code> + AppArmor + mises \u00e0 jour auto",
    vps_secure_plat: "VPS expos\u00e9s sur Internet (Hetzner, DigitalOcean, Proxmox, KVM, OpenStack), n\u0153uds edge et bastions",
    vps_docker_stack:
      "Secure + <strong>Docker Engine</strong> officiel (<code>live-restore</code>, rotation logs) + anti-bypass <code>fwbull</code>",
    vps_docker_plat: "H\u00f4tes de production Docker Compose et conteneurs",
    vps_podman_stack:
      "Secure + <strong>Podman</strong> (rootless + systemd Quadlets) + profil conteneurs <code>fwbull</code>",
    vps_podman_plat: "Charges OCI sans d\u00e9mon / rootless",
    verify_checksum_label: "V\u00e9rifier l\u2019int\u00e9grit\u00e9 du t\u00e9l\u00e9chargement",
    btn_copy: "Copier",
    btn_copied: "Copi\u00e9",
    copied_live: "Commande copi\u00e9e dans le presse-papiers.",
    arch_switched_live: "T\u00e9l\u00e9chargements bascul\u00e9s vers {arch}.",
    build_eyebrow: "Compiler depuis les sources",
    build_title: "Build local multi-architecture automatis\u00e9",
    build_desc:
      "Clonez le d\u00e9p\u00f4t et construisez chaque paquet Debian, image VPS et ISO hors-ligne localement avec Rust et Docker.",
    build_code_label: "Pipeline multi-architecture (x86_64 & ARM64)",
    road_eyebrow: "v0.5.1 actuelle • Suivante : v1.0.0",
    road_title: "Feuille de route publique",
    road1_title: "v0.3.0 \u2014 D\u00e9p\u00f4t APT sign\u00e9 pour Monknux &amp; <code>fwbull</code>",
    road1_desc:
      "Canal APT Debian 13 sign\u00e9 GPG sur <code>apt.monknux.monkey.eng.br</code> (Cloudflare R2) livrant les mises \u00e0 jour <code>monknux-*</code> et <code>fwbull</code> pour <code>amd64</code> et <code>arm64</code> via <code>apt upgrade</code> et <code>unattended-upgrades</code>.",
    road3_title: "v0.4.0 \u2014 Live ISO sign\u00e9e, r\u00e9cup\u00e9ration GRUB, SBOM & sch\u00e9mas v1",
    road3_desc:
      "Live ISO UEFI Secure Boot signée, démarrage des snapshots Btrfs depuis GRUB, SBOM SPDX/CycloneDX + scan CVE Trivy + attestations SLSA et schémas <code>v1</code> gelés.",
    road4_title: "v0.4.1 & v0.4.2 — Correctifs de sécurité du pare-feu",
    road4_desc:
      "Les changements de pare-feu non confirmés sont aussi annulés si le serveur redémarre, et changer de profil ne désactive plus le filtrage sortant. Les règles entrantes sont désormais chargées avant le démarrage du réseau.",
    road8_title: "v0.4.3 — Réseau des machines virtuelles",
    road8_desc:
      "L’installateur ne laisse plus les machines VirtualBox et VMware sans réseau, <code>ping</code> fonctionne sans root, et le menu de démarrage et la connexion affichent le nom Monknux.",
    road5_title: "v0.5.0 — Paquets optionnels",
    road5_desc: "<code>monknuxctl harden</code> et <code>monknuxctl backup</code> utilisent les <a href=\"docs.html#optional-packages\">paquets optionnels</a> que vous installez, et <code>doctor</code> affiche leurs vérifications.",
    road9_title: "v0.5.1 — Accès privé et démarrage visible",
    road9_desc: "<code>monknuxctl tunnel</code> utilise le paquet optionnel d’accès privé avec WireGuard, et les systèmes installés avec l’ISO affichent leurs services à l’écran au démarrage.",
    road6_title: "Optionnels : <code>monknux-harden</code>, <code>monknux-backup</code> et <code>monknux-tunnel</code>",
    road6_desc: "Disponibles : <a href=\"hardening-rules.html\">règles de l’ANSSI et du STIG</a>, avec des changements réversibles, sauvegardes chiffrées hors du serveur (bêta) et accès privé avec WireGuard. Ensuite : audit et intégrité des fichiers. Aucun d’eux ne bloque la v1.0.0.",
    road7_title: "v1.0.0 — Prête pour la production",
    road7_desc:
      "Tests de 24 heures chez de vrais fournisseurs, serveurs réels en usage quotidien, meilleure protection d’APT et des clés de signature, cycle de support daté et documentation complète en portugais.",
    road_link: "Lire le ROADMAP.md complet \u2192",
    footer_brand: "Monknux OS \u2022 Outils sous licence MIT \u2022 Bas\u00e9 sur Debian 13 Stable",
    footer_docs: "Documentation",
    footer_security: "S\u00e9curit\u00e9",
    footer_contributing: "Contribuer",
    footer_licenses: "Licences",
    footer_privacy: "Confidentialit\u00e9",
    footer_license_scope:
      'Le code source, la CLI, l\u2019installateur et les scripts de build de Monknux OS sont publi\u00e9s sous <a href="https://github.com/monkeyweb-orion/monknux-distro/blob/main/LICENSE" target="_blank" rel="noopener noreferrer">Licence MIT</a>. Les images ISO et VPS distribu\u00e9es agr\u00e8gent des paquets tiers (Debian, noyau Linux, GRUB, Docker Engine, Podman, <code>fwbull</code>) soumis \u00e0 leurs licences respectives (GPL, LGPL, Apache-2.0, BSD, etc.). Voir <a href="https://github.com/monkeyweb-orion/monknux-distro/blob/main/THIRD-PARTY-LICENSES.md" target="_blank" rel="noopener noreferrer">THIRD-PARTY-LICENSES.md</a>.',
    footer_trademarks:
      "Debian\u00ae est une marque d\u00e9pos\u00e9e de Software in the Public Interest, Inc. Linux\u00ae est une marque d\u00e9pos\u00e9e de Linus Torvalds. Docker\u00ae est une marque d\u00e9pos\u00e9e de Docker, Inc. Monknux OS est un projet ind\u00e9pendant qui n\u2019est ni affili\u00e9 ni approuv\u00e9 par ces entit\u00e9s.",
    arch: {
      x86_64: {
        badge: "ISO Installateur 100% Hors-ligne \u2022 x86_64 Hybride BIOS + UEFI",
        iso: "monknux-os-0.5.1-x86_64.iso",
        desc: "ISO hybride BIOS + UEFI + S\u00e9rie (ttyS0) avec \u00e9cran graphique GRUB, d\u00e9p\u00f4t APT hors-ligne int\u00e9gr\u00e9 (fwbull, Docker Engine, Podman, LVM, LUKS2, RAID 1, noyau cloud) et monknux-install. La Live ISO et les syst\u00e8mes install\u00e9s prennent en charge UEFI Secure Boot nativement (shim-signed).",
        cta: "T\u00e9l\u00e9charger l\u2019ISO x86_64",
        vps_secure_plat: "VPS expos\u00e9s sur Internet (Hetzner, DigitalOcean, Proxmox, KVM, OpenStack), n\u0153uds edge et bastions",
      },
      aarch64: {
        badge: "ISO Installateur 100% Hors-ligne \u2022 ARM64 (aarch64) UEFI",
        iso: "monknux-os-0.5.1-aarch64.iso",
        desc: "ISO UEFI ARM64 + S\u00e9rie (ttyAMA0) avec d\u00e9p\u00f4t APT hors-ligne int\u00e9gr\u00e9 (fwbull, Docker Engine, Podman, LVM, LUKS2, RAID 1, noyau cloud) et monknux-install. La Live ISO et les syst\u00e8mes install\u00e9s prennent en charge UEFI Secure Boot nativement (shim-signed).",
        cta: "T\u00e9l\u00e9charger l\u2019ISO ARM64",
        vps_secure_plat: "H\u00f4tes cloud et KVM ARM64 (Hetzner CAX, AWS Graviton, Oracle Ampere, Scaleway, ARM KVM)",
      },
    },
  },
};
