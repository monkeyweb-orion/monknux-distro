/* Monknux OS Visual Architecture Page — 4-Language i18n (EN, ES, PT, FR) + Native Lightbox */
(() => {
  const SUPPORTED_LANGS = ["en", "es", "pt", "fr"];
  const STORAGE_KEY = "monknux_lang";

  const DICT = {
    en: {
      html_lang: "en",
      page_title: "Architecture — Monknux OS",
      skip_link: "Skip to main content",
      nav_home: "Home",
      nav_architecture: "Architecture",
      nav_docs: "Docs",
      nav_simulator: "Simulator",
      nav_security: "Security",
      footer_privacy: "Privacy",
      footer_brand: "Monknux OS • MIT-licensed tooling • Built on Debian 13 Stable",
      eyebrow: "Visual Architecture",
      title: "How Monknux OS Works",
      subtitle:
        "Four visual diagrams showing how Monknux OS combines Debian 13 Stable, static Rust security tooling, rollback-safe Btrfs storage, and verifiable multi-arch builds. Click any diagram to zoom.",
      jump_stack: "1. System Stack",
      jump_security: "2. Network & Firewall",
      jump_btrfs: "3. Btrfs & GRUB Recovery",
      jump_pipeline: "4. Build & Supply Chain",
      btn_zoom: "Zoom Diagram",
      btn_open_svg: "Open SVG ↗",
      btn_close: "Close",
      d1_badge: "Diagram 01 • System Layers",
      d1_title: "Layered System & Modular Packaging",
      d1_lead:
        "Monknux OS never forks Debian. Every base package and kernel comes from official Debian 13 (<code>trixie</code>) mirrors, while Monknux customizations live in small modular <code>.deb</code> packages and static Rust (<code>musl</code>) binaries.",
      d1_li1:
        "<strong>Verified boot chain (L2):</strong> Debian-signed <code>shim-signed</code> + <code>grub-efi-*-signed</code> boot both the offline Live ISO and installed servers natively under UEFI Secure Boot.",
      d1_li2:
        "<strong>Clean modular packages (L4):</strong> <code>monknux-base</code>, <code>monknux-firewall</code>, <code>monknux-docker</code>, and <code>monknux-podman</code> track all config files in <code>DEBIAN/conffiles</code>, plus optional packages like <code>monknux-harden</code>, <code>monknux-backup</code>, <code>monknux-tunnel</code>, and <code>monknux-file-explorer</code>.",
      d1_li3:
        "<strong>Static Rust binaries (L5):</strong> <code>fwbull</code>, <code>monknuxctl</code>, and <code>monknux-install</code> compile statically against <code>musl</code> for <code>x86_64</code> and <code>ARM64</code> with zero runtime library conflicts.",
      d1_link: "Read full System & Build Architecture in Docs →",
      d2_badge: "Diagram 02 • Defense-in-Depth",
      d2_title: "Network Traffic, fwbull & Host Hardening",
      d2_lead:
        "Hardened flavors (<code>secure</code>, <code>docker</code>, <code>podman</code>) replace <code>ufw</code> + <code>fail2ban</code> with a single native Rust daemon (<code>fwbull</code>) controlling atomic <code>nftables</code> rules, LFD bans, and container forward-chain filtering.",
      d2_li1:
        "<strong>Container anti-bypass:</strong> <code>filter_forward = true</code> prevents Docker/Podman NAT rules from exposing published ports (<code>-p 8080:8080</code>) when denied by the host firewall.",
      d2_li2:
        "<strong>Minimal attack surface:</strong> key-only OpenSSH, 14 hardened <code>sysctl</code> controls, AppArmor LSM, and <code>systemd-resolved</code> with LLMNR &amp; mDNS disabled (no stray port <code>5355</code>).",
      d2_li3:
        "<strong>Transparent optional controls:</strong> outbound traffic is open by default (opt-in via <code>filter_outbound = true</code>), and <code>monknux-harden</code> adds reversible ANSSI BP-028 / STIG checks directly in <code>monknuxctl doctor</code>.",
      d2_link: "Explore Security & Hardening overview →",
      d3_badge: "Diagram 03 • Storage & Recovery",
      d3_title: "Rollback-Safe Btrfs Layout & GRUB Snapshot Boot",
      d3_lead:
        "Unlike generic layouts that isolate all of <code>/var</code>, Monknux OS keeps <code>/var/lib/dpkg</code> inside <code>@</code> so rolling back restores binaries and package metadata atomically without leaving <code>dpkg</code> out of sync.",
      d3_li1:
        "<strong>Automatic pre-APT safety net:</strong> <code>80-monknux-btrfs-snapshot</code> creates a read-only snapshot before package transactions and prunes old snapshots automatically.",
      d3_li2:
        "<strong>Bootable from GRUB:</strong> <code>41_monknux_snapshots</code> exposes recovery entries directly in the boot menu if a bad kernel or upgrade prevents normal startup.",
      d3_li3:
        "<strong>Atomic promotion:</strong> <code>sudo monknuxctl snapshot rollback &lt;ID&gt;</code> validates separate <code>/boot</code>/<code>/var</code> mounts first, preserves the broken <code>@</code> as <code>*-pre-rollback</code>, and clones the working snapshot into <code>@</code>.",
      d3_link: "Read the full Recovery & Rollback Guide →",
      d4_badge: "Diagram 04 • Build & Supply Chain",
      d4_title: "Multi-Arch Build Pipeline & Cryptographic Verification",
      d4_lead:
        "Every release builds <code>x86_64</code> and <code>ARM64</code> in parallel, boots real QEMU VMs to verify security and Btrfs rollbacks, scans full SPDX/CycloneDX SBOMs with Trivy, and publishes immutable signed artifacts and an atomic Cloudflare R2 APT channel.",
      d4_li1:
        "<strong>Real VM gates:</strong> CI boots images under BIOS &amp; UEFI Secure Boot, actively probes closed port <code>18888</code> against <code>fwbull</code>, and runs a 100% offline (<code>-nic none</code>) Btrfs ISO install + rollback test.",
      d4_li2:
        "<strong>Auditable supply chain:</strong> every release ships SPDX 2.3 &amp; CycloneDX 1.5 SBOMs, Trivy SARIF scans (failing on fixable <code>CRITICAL</code> CVEs), detached GPG <code>SHA256SUMS.asc</code>, and GitHub SLSA Build Provenance attestations.",
      d4_li3:
        "<strong>Atomic APT updates:</strong> <code>apt.monknux.monkey.eng.br</code> uploads immutable <code>pool/*.deb</code> files and <code>Acquire-By-Hash</code> indexes before signing <code>InRelease</code> last.",
      d4_link: "Build locally or inspect the Release Pipeline →",
    },

    pt: {
      html_lang: "pt-BR",
      page_title: "Arquitetura — Monknux OS",
      skip_link: "Pular para o conteúdo principal",
      nav_home: "Início",
      nav_architecture: "Arquitetura",
      nav_docs: "Docs",
      nav_simulator: "Simulador",
      nav_security: "Segurança",
      footer_privacy: "Privacidade",
      footer_brand: "Monknux OS • Ferramentas sob MIT • Baseado no Debian 13 Stable",
      eyebrow: "Arquitetura Visual",
      title: "Como o Monknux OS Funciona",
      subtitle:
        "Quatro diagramas visuais explicando como o Monknux OS combina Debian 13 Stable, ferramentas de segurança estáticas em Rust, Btrfs seguro para rollback e builds multi-arquitetura verificáveis. Clique em qualquer diagrama para ampliar.",
      jump_stack: "1. Camadas do Sistema",
      jump_security: "2. Rede e Firewall",
      jump_btrfs: "3. Btrfs e Recuperação GRUB",
      jump_pipeline: "4. Build e Supply Chain",
      btn_zoom: "Ampliar Diagrama",
      btn_open_svg: "Abrir SVG ↗",
      btn_close: "Fechar",
      d1_badge: "Diagrama 01 • Camadas do Sistema",
      d1_title: "Arquitetura em Camadas e Pacotes Modulares",
      d1_lead:
        "O Monknux OS nunca faz fork do Debian. Todos os pacotes base e o kernel vêm dos espelhos oficiais do Debian 13 (<code>trixie</code>), enquanto as customizações do Monknux ficam em pacotes <code>.deb</code> modulares e binários estáticos em Rust (<code>musl</code>).",
      d1_li1:
        "<strong>Cadeia de boot verificada (L2):</strong> <code>shim-signed</code> + <code>grub-efi-*-signed</code> assinados pelo Debian iniciam tanto a Live ISO offline quanto os servidores instalados com UEFI Secure Boot nativo.",
      d1_li2:
        "<strong>Pacotes modulares limpos (L4):</strong> <code>monknux-base</code>, <code>monknux-firewall</code>, <code>monknux-docker</code> e <code>monknux-podman</code> registram todas as configurações em <code>DEBIAN/conffiles</code>, além de pacotes opcionais como <code>monknux-harden</code>, <code>monknux-backup</code>, <code>monknux-tunnel</code> e <code>monknux-file-explorer</code>.",
      d1_li3:
        "<strong>Binários estáticos em Rust (L5):</strong> <code>fwbull</code>, <code>monknuxctl</code> e <code>monknux-install</code> compilam estaticamente com <code>musl</code> para <code>x86_64</code> e <code>ARM64</code> sem conflitos de bibliotecas.",
      d1_link: "Ler a Arquitetura do Sistema completa na Documentação →",
      d2_badge: "Diagrama 02 • Defesa em Profundidade",
      d2_title: "Tráfego de Rede, fwbull e Hardening do Host",
      d2_lead:
        "Os flavors endurecidos (<code>secure</code>, <code>docker</code>, <code>podman</code>) substituem <code>ufw</code> + <code>fail2ban</code> por um único daemon nativo em Rust (<code>fwbull</code>) controlando regras atômicas <code>nftables</code>, bloqueios LFD e filtragem anti-bypass de contêineres.",
      d2_li1:
        "<strong>Anti-bypass de contêineres:</strong> <code>filter_forward = true</code> impede que regras NAT do Docker/Podman exponham portas publicadas (<code>-p 8080:8080</code>) bloqueadas pelo firewall do host.",
      d2_li2:
        "<strong>Superfície mínima de ataque:</strong> OpenSSH somente por chave, 14 controles <code>sysctl</code>, AppArmor LSM e <code>systemd-resolved</code> com LLMNR e mDNS desativados (sem porta <code>5355</code> aberta).",
      d2_li3:
        "<strong>Controles opcionais transparentes:</strong> o tráfego de saída fica aberto por padrão (opt-in via <code>filter_outbound = true</code>), e o <code>monknux-harden</code> adiciona regras reversíveis ANSSI BP-028 / STIG integradas ao <code>monknuxctl doctor</code>.",
      d2_link: "Explorar visão geral de Segurança e Hardening →",
      d3_badge: "Diagrama 03 • Armazenamento e Recuperação",
      d3_title: "Layout Btrfs Seguro para Rollback e Boot via GRUB",
      d3_lead:
        "Diferente de layouts genéricos que isolam todo o <code>/var</code>, o Monknux OS mantém <code>/var/lib/dpkg</code> dentro de <code>@</code> para que o rollback restaure binários e banco de pacotes atomicamente, sem dessincronizar o <code>dpkg</code>.",
      d3_li1:
        "<strong>Rede de segurança pré-APT automática:</strong> o hook <code>80-monknux-btrfs-snapshot</code> cria um snapshot somente leitura antes de transações de pacotes e remove snapshots antigos automaticamente.",
      d3_li2:
        "<strong>Inicializável direto do GRUB:</strong> <code>41_monknux_snapshots</code> adiciona entradas de recuperação no menu de boot caso um kernel ou atualização impeça a inicialização normal.",
      d3_li3:
        "<strong>Promoção atômica:</strong> <code>sudo monknuxctl snapshot rollback &lt;ID&gt;</code> valida montagens separadas de <code>/boot</code>/<code>/var</code> antes de agir, preserva o <code>@</code> anterior como <code>*-pre-rollback</code> e clona o snapshot válido em <code>@</code>.",
      d3_link: "Ler o Guia completo de Recuperação e Rollback →",
      d4_badge: "Diagrama 04 • Build e Supply Chain",
      d4_title: "Pipeline Multi-Arch e Verificação Criptográfica",
      d4_lead:
        "Cada release compila <code>x86_64</code> e <code>ARM64</code> em paralelo, inicia VMs QEMU reais para testar segurança e rollbacks Btrfs, analisa SBOMs SPDX/CycloneDX com Trivy e publica artefatos imutáveis assinados + canal APT atômico na Cloudflare R2.",
      d4_li1:
        "<strong>Portões reais em VM:</strong> o CI inicia imagens em BIOS e UEFI Secure Boot, testa ativamente o bloqueio da porta fechada <code>18888</code> pelo <code>fwbull</code> e executa instalação ISO Btrfs 100% offline (<code>-nic none</code>) + rollback.",
      d4_li2:
        "<strong>Cadeia de suprimentos auditável:</strong> cada release traz SBOMs SPDX 2.3 e CycloneDX 1.5, scans Trivy SARIF (bloqueando CVEs <code>CRITICAL</code> corrigíveis), assinatura GPG <code>SHA256SUMS.asc</code> e attestations GitHub SLSA.",
      d4_li3:
        "<strong>Atualizações APT atômicas:</strong> <code>apt.monknux.monkey.eng.br</code> envia arquivos <code>pool/*.deb</code> imutáveis e índices <code>Acquire-By-Hash</code> antes de assinar o <code>InRelease</code> por último.",
      d4_link: "Compilar localmente ou ver o Pipeline de Release →",
    },

    es: {
      html_lang: "es",
      page_title: "Arquitectura — Monknux OS",
      skip_link: "Saltar al contenido principal",
      nav_home: "Inicio",
      nav_architecture: "Arquitectura",
      nav_docs: "Docs",
      nav_simulator: "Simulador",
      nav_security: "Seguridad",
      footer_privacy: "Privacidad",
      footer_brand: "Monknux OS • Herramientas bajo MIT • Basado en Debian 13 Stable",
      eyebrow: "Arquitectura Visual",
      title: "Cómo Funciona Monknux OS",
      subtitle:
        "Cuatro diagramas visuales que explican cómo Monknux OS combina Debian 13 Stable, herramientas estáticas de seguridad en Rust, Btrfs seguro para rollback y compilaciones multi-arquitectura verificables. Haz clic en cualquier diagrama para ampliarlo.",
      jump_stack: "1. Capas del Sistema",
      jump_security: "2. Red y Firewall",
      jump_btrfs: "3. Btrfs y Recuperación GRUB",
      jump_pipeline: "4. Build y Supply Chain",
      btn_zoom: "Ampliar Diagrama",
      btn_open_svg: "Abrir SVG ↗",
      btn_close: "Cerrar",
      d1_badge: "Diagrama 01 • Capas del Sistema",
      d1_title: "Arquitectura por Capas y Empaquetado Modular",
      d1_lead:
        "Monknux OS nunca bifurca Debian. Todos los paquetes base y el kernel provienen de espejos oficiales de Debian 13 (<code>trixie</code>), mientras que las personalizaciones viven en paquetes <code>.deb</code> modulares y binarios estáticos en Rust (<code>musl</code>).",
      d1_li1:
        "<strong>Cadena de arranque verificada (L2):</strong> <code>shim-signed</code> + <code>grub-efi-*-signed</code> firmados por Debian arrancan tanto la Live ISO offline como los servidores instalados con UEFI Secure Boot nativo.",
      d1_li2:
        "<strong>Paquetes modulares limpios (L4):</strong> <code>monknux-base</code>, <code>monknux-firewall</code>, <code>monknux-docker</code> y <code>monknux-podman</code> registran sus configuraciones en <code>DEBIAN/conffiles</code>, junto con paquetes opcionales como <code>monknux-harden</code>, <code>monknux-backup</code>, <code>monknux-tunnel</code> y <code>monknux-file-explorer</code>.",
      d1_li3:
        "<strong>Binarios estáticos en Rust (L5):</strong> <code>fwbull</code>, <code>monknuxctl</code> y <code>monknux-install</code> se compilan estáticamente con <code>musl</code> para <code>x86_64</code> y <code>ARM64</code> sin conflictos de librerías.",
      d1_link: "Leer la Arquitectura completa en la Documentación →",
      d2_badge: "Diagrama 02 • Defensa en Profundidad",
      d2_title: "Tráfico de Red, fwbull y Endurecimiento del Host",
      d2_lead:
        "Los flavors endurecidos (<code>secure</code>, <code>docker</code>, <code>podman</code>) reemplazan <code>ufw</code> + <code>fail2ban</code> por un único demonio nativo en Rust (<code>fwbull</code>) que gestiona reglas atómicas <code>nftables</code>, bloqueos LFD y filtrado anti-bypass para contenedores.",
      d2_li1:
        "<strong>Anti-bypass para contenedores:</strong> <code>filter_forward = true</code> evita que las reglas NAT de Docker/Podman expongan puertos publicados (<code>-p 8080:8080</code>) bloqueados por el firewall del host.",
      d2_li2:
        "<strong>Superficie mínima de ataque:</strong> OpenSSH solo con claves, 14 controles <code>sysctl</code>, AppArmor LSM y <code>systemd-resolved</code> con LLMNR y mDNS deshabilitados (sin puerto <code>5355</code>).",
      d2_li3:
        "<strong>Controles opcionales transparentes:</strong> el tráfico saliente está abierto por defecto (activable con <code>filter_outbound = true</code>), y <code>monknux-harden</code> añade reglas reversibles ANSSI BP-028 / STIG en <code>monknuxctl doctor</code>.",
      d2_link: "Explorar el resumen de Seguridad y Endurecimiento →",
      d3_badge: "Diagrama 03 • Almacenamiento y Recuperación",
      d3_title: "Esquema Btrfs Seguro para Rollback y Arranque GRUB",
      d3_lead:
        "A diferencia de esquemas genéricos que aíslan todo <code>/var</code>, Monknux OS mantiene <code>/var/lib/dpkg</code> dentro de <code>@</code> para que el rollback restaure binarios y metadatos de paquetes de forma atómica sin desincronizar <code>dpkg</code>.",
      d3_li1:
        "<strong>Protección automática pre-APT:</strong> <code>80-monknux-btrfs-snapshot</code> crea un snapshot de solo lectura antes de instalar o actualizar paquetes y limpia los más antiguos automáticamente.",
      d3_li2:
        "<strong>Arrancable desde GRUB:</strong> <code>41_monknux_snapshots</code> muestra entradas de recuperación directamente en el menú de arranque si un kernel o actualización impide iniciar normalmente.",
      d3_li3:
        "<strong>Promoción atómica:</strong> <code>sudo monknuxctl snapshot rollback &lt;ID&gt;</code> valida montajes separados de <code>/boot</code>/<code>/var</code>, conserva el <code>@</code> dañado como <code>*-pre-rollback</code> y clona el snapshot bueno en <code>@</code>.",
      d3_link: "Leer la Guía completa de Recuperación y Rollback →",
      d4_badge: "Diagrama 04 • Build y Cadena de Suministro",
      d4_title: "Pipeline Multi-Arch y Verificación Criptográfica",
      d4_lead:
        "Cada lanzamiento compila <code>x86_64</code> y <code>ARM64</code> en paralelo, arranca VMs QEMU reales para verificar seguridad y rollbacks Btrfs, analiza SBOMs SPDX/CycloneDX con Trivy y publica artefactos inmutables firmados + canal APT atómico en Cloudflare R2.",
      d4_li1:
        "<strong>Pruebas reales en VM:</strong> CI arranca imágenes en BIOS y UEFI Secure Boot, prueba activamente el bloqueo del puerto cerrado <code>18888</code> con <code>fwbull</code> y ejecuta instalación ISO Btrfs 100% offline (<code>-nic none</code>) + rollback.",
      d4_li2:
        "<strong>Cadena de suministro auditable:</strong> cada versión incluye SBOMs SPDX 2.3 y CycloneDX 1.5, escaneos Trivy SARIF (bloquea CVEs <code>CRITICAL</code> corregibles), firma GPG <code>SHA256SUMS.asc</code> y attestations GitHub SLSA.",
      d4_li3:
        "<strong>Actualizaciones APT atómicas:</strong> <code>apt.monknux.monkey.eng.br</code> sube paquetes <code>pool/*.deb</code> inmutables e índices <code>Acquire-By-Hash</code> antes de firmar <code>InRelease</code> al final.",
      d4_link: "Compilar localmente o ver el Pipeline de Releases →",
    },

    fr: {
      html_lang: "fr",
      page_title: "Architecture — Monknux OS",
      skip_link: "Aller au contenu principal",
      nav_home: "Accueil",
      nav_architecture: "Architecture",
      nav_docs: "Docs",
      nav_simulator: "Simulateur",
      nav_security: "Sécurité",
      footer_privacy: "Confidentialité",
      footer_brand: "Monknux OS • Outils sous licence MIT • Basé sur Debian 13 Stable",
      eyebrow: "Architecture Visuelle",
      title: "Fonctionnement de Monknux OS",
      subtitle:
        "Quatre schémas visuels expliquant comment Monknux OS associe Debian 13 Stable, des outils de sécurité statiques en Rust, un stockage Btrfs sûr pour le rollback et des builds multi-architecture vérifiables. Cliquez sur un schéma pour l’agrandir.",
      jump_stack: "1. Couches Système",
      jump_security: "2. Réseau & Pare-feu",
      jump_btrfs: "3. Btrfs & Récupération GRUB",
      jump_pipeline: "4. Build & Supply Chain",
      btn_zoom: "Agrandir",
      btn_open_svg: "Ouvrir SVG ↗",
      btn_close: "Fermer",
      d1_badge: "Schéma 01 • Couches Système",
      d1_title: "Architecture en Couches & Paquets Modulaires",
      d1_lead:
        "Monknux OS ne forke jamais Debian. Tous les paquets de base et le noyau proviennent des miroirs officiels Debian 13 (<code>trixie</code>), tandis que les ajouts Monknux résident dans des paquets <code>.deb</code> modulaires et des binaires Rust statiques (<code>musl</code>).",
      d1_li1:
        "<strong>Chaîne de démarrage vérifiée (L2) :</strong> <code>shim-signed</code> + <code>grub-efi-*-signed</code> signés par Debian démarrent nativement la Live ISO hors-ligne et les serveurs installés sous UEFI Secure Boot.",
      d1_li2:
        "<strong>Paquets modulaires propres (L4) :</strong> <code>monknux-base</code>, <code>monknux-firewall</code>, <code>monknux-docker</code> et <code>monknux-podman</code> suivent leurs fichiers dans <code>DEBIAN/conffiles</code>, complétés par <code>monknux-harden</code>, <code>monknux-backup</code>, <code>monknux-tunnel</code> et <code>monknux-file-explorer</code>.",
      d1_li3:
        "<strong>Binaires Rust statiques (L5) :</strong> <code>fwbull</code>, <code>monknuxctl</code> et <code>monknux-install</code> sont compilés statiquement avec <code>musl</code> pour <code>x86_64</code> et <code>ARM64</code> sans conflit de bibliothèques.",
      d1_link: "Lire l’Architecture complète dans la Documentation →",
      d2_badge: "Schéma 02 • Défense en Profondeur",
      d2_title: "Trafic Réseau, fwbull & Durcissement Hôte",
      d2_lead:
        "Les versions durcies (<code>secure</code>, <code>docker</code>, <code>podman</code>) remplacent <code>ufw</code> + <code>fail2ban</code> par un unique démon natif Rust (<code>fwbull</code>) gérant des règles atomiques <code>nftables</code>, les bannissements LFD et le filtrage anti-bypass des conteneurs.",
      d2_li1:
        "<strong>Anti-bypass conteneurs :</strong> <code>filter_forward = true</code> empêche les règles NAT Docker/Podman d’exposer des ports publiés (<code>-p 8080:8080</code>) refusés par le pare-feu hôte.",
      d2_li2:
        "<strong>Surface d’attaque minimale :</strong> OpenSSH par clé uniquement, 14 paramètres <code>sysctl</code>, AppArmor LSM et <code>systemd-resolved</code> sans LLMNR ni mDNS (aucun port <code>5355</code> ouvert).",
      d2_li3:
        "<strong>Contrôles optionnels transparents :</strong> le trafic sortant est ouvert par défaut (activable via <code>filter_outbound = true</code>), et <code>monknux-harden</code> ajoute des vérifications réversibles ANSSI BP-028 / STIG dans <code>monknuxctl doctor</code>.",
      d2_link: "Explorer l’aperçu Sécurité & Durcissement →",
      d3_badge: "Schéma 03 • Stockage & Récupération",
      d3_title: "Schéma Btrfs Sûr pour Rollback & Démarrage GRUB",
      d3_lead:
        "Contrairement aux schémas génériques qui isolent tout <code>/var</code>, Monknux OS conserve <code>/var/lib/dpkg</code> dans <code>@</code> afin que chaque rollback restaure atomiquement binaires et métadonnées de paquets sans désynchroniser <code>dpkg</code>.",
      d3_li1:
        "<strong>Filet de sécurité pré-APT automatique :</strong> <code>80-monknux-btrfs-snapshot</code> crée un snapshot en lecture seule avant toute transaction APT et nettoie les plus anciens.",
      d3_li2:
        "<strong>Démarrable depuis GRUB :</strong> <code>41_monknux_snapshots</code> affiche des entrées de récupération directement dans GRUB si un noyau ou une mise à jour bloque le démarrage.",
      d3_li3:
        "<strong>Promotion atomique :</strong> <code>sudo monknuxctl snapshot rollback &lt;ID&gt;</code> vérifie les montages <code>/boot</code>/<code>/var</code>, conserve l’ancien <code>@</code> en <code>*-pre-rollback</code> et clone le snapshot sain dans <code>@</code>.",
      d3_link: "Lire le Guide complet de Récupération & Rollback →",
      d4_badge: "Schéma 04 • Build & Supply Chain",
      d4_title: "Pipeline Multi-Arch & Vérification Cryptographique",
      d4_lead:
        "Chaque version compile <code>x86_64</code> et <code>ARM64</code> en parallèle, démarre de vraies VM QEMU pour valider sécurité et rollbacks Btrfs, scanne les SBOM SPDX/CycloneDX avec Trivy et publie des artefacts immuables signés + dépôt APT atomique sur Cloudflare R2.",
      d4_li1:
        "<strong>Portes de validation VM réelles :</strong> la CI démarre sous BIOS et UEFI Secure Boot, teste activement le blocage du port fermé <code>18888</code> par <code>fwbull</code> et exécute une installation ISO Btrfs 100% hors-ligne (<code>-nic none</code>) + rollback.",
      d4_li2:
        "<strong>Chaîne logistique auditable :</strong> chaque release inclut les SBOM SPDX 2.3 et CycloneDX 1.5, un scan Trivy SARIF (bloquant sur CVE <code>CRITICAL</code> corrigeables), <code>SHA256SUMS.asc</code> signé GPG et les attestations GitHub SLSA.",
      d4_li3:
        "<strong>Mises à jour APT atomiques :</strong> <code>apt.monknux.monkey.eng.br</code> publie les <code>pool/*.deb</code> immuables et index <code>Acquire-By-Hash</code> avant de signer <code>InRelease</code> en dernier.",
      d4_link: "Compiler en local ou inspecter le Pipeline de Release →",
    },
  };

  let currentLang = "en";
  const langButtons = Array.from(document.querySelectorAll(".lang-btn"));

  const getDict = () => DICT[currentLang] || DICT.en;

  const applyLanguage = (lang, persist) => {
    const normalized = SUPPORTED_LANGS.includes(lang) ? lang : "en";
    const dict = DICT[normalized] || DICT.en;
    currentLang = normalized;

    document.documentElement.lang = dict.html_lang || normalized;
    document.title = dict.page_title;

    for (const btn of langButtons) {
      const active = btn.getAttribute("data-lang") === normalized;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-pressed", String(active));
    }

    for (const el of document.querySelectorAll("[data-arch-i18n]")) {
      const key = el.getAttribute("data-arch-i18n");
      if (key && typeof dict[key] === "string") {
        el.textContent = dict[key];
      }
    }

    for (const el of document.querySelectorAll("[data-arch-i18n-html]")) {
      const key = el.getAttribute("data-arch-i18n-html");
      if (key && typeof dict[key] === "string") {
        el.innerHTML = dict[key];
      }
    }

    if (persist) {
      try {
        window.localStorage.setItem(STORAGE_KEY, normalized);
      } catch {
        // Storage unavailable in private mode.
      }
    }
  };

  const params = new URLSearchParams(window.location.search);
  const urlLang = (params.get("lang") || "").toLowerCase();
  let savedLang = "";
  try {
    savedLang = (window.localStorage.getItem(STORAGE_KEY) || "").toLowerCase();
  } catch {
    savedLang = "";
  }
  const initialLang = SUPPORTED_LANGS.includes(urlLang)
    ? urlLang
    : SUPPORTED_LANGS.includes(savedLang)
      ? savedLang
      : "en";

  applyLanguage(initialLang, false);

  for (const btn of langButtons) {
    btn.addEventListener("click", () => {
      applyLanguage(btn.getAttribute("data-lang") || "en", true);
    });
  }

  /* Native <dialog> Lightbox */
  const lightbox = document.getElementById("arch-lightbox");
  const lightboxSheet = lightbox ? lightbox.querySelector(".arch-lightbox-sheet") : null;
  const lightboxImg = document.getElementById("arch-lightbox-img");
  const lightboxTitle = document.getElementById("arch-lightbox-title");
  const lightboxOpen = document.getElementById("arch-lightbox-open");
  const lightboxClose = document.getElementById("arch-lightbox-close");

  const openLightbox = (src, captionKey) => {
    if (!lightbox || !lightboxImg) return;
    const dict = getDict();
    const caption = (captionKey && dict[captionKey]) || "Monknux OS Architecture";
    lightboxImg.src = src;
    lightboxImg.alt = caption;
    if (lightboxTitle) lightboxTitle.textContent = caption;
    if (lightboxOpen) lightboxOpen.href = src;
    if (!lightbox.open) {
      lightbox.showModal();
    }
  };

  for (const trigger of document.querySelectorAll(".arch-zoom-trigger")) {
    trigger.addEventListener("click", () => {
      const src = trigger.getAttribute("data-src");
      const captionKey = trigger.getAttribute("data-caption-key");
      if (src) openLightbox(src, captionKey);
    });
  }

  if (lightboxClose && lightbox) {
    lightboxClose.addEventListener("click", () => lightbox.close());
  }

  if (lightbox) {
    lightbox.addEventListener("click", (event) => {
      if (lightboxSheet && !lightboxSheet.contains(event.target)) {
        lightbox.close();
      }
    });
  }
})();
