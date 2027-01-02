/* Monknux OS Security Page — 4-Language i18n (EN, ES, PT, FR) */
(() => {
  const SUPPORTED_LANGS = ["en", "es", "pt", "fr"];
  const STORAGE_KEY = "monknux_lang";

  const DICT = {
    en: {
      html_lang: "en",
      page_title: "Security — Monknux OS",
      skip_link: "Skip to main content",
      nav_home: "Home",
      nav_docs: "Docs",
      nav_architecture: "Architecture",
      nav_simulator: "Simulator",
      nav_security: "Security",
      eyebrow: "Security",
      title: "Security in Monknux OS",
      subtitle:
        "What is protected by default, how to check it yourself, and what we do not claim. Monknux OS is still in Alpha.",
      on_title: "On by default",
      on_scope:
        "Applies to the <code>secure</code>, <code>docker</code>, and <code>podman</code> VPS images, and to ISO installs with the firewall module enabled.",
      on_fw:
        "<strong>Firewall:</strong> <code>fwbull</code> blocks incoming connections except on allowed ports. The <code>secure</code> image opens only SSH; the container images also open 80 and 443. It also bans repeated failed logins and port scans.",
      on_ssh:
        "<strong>SSH:</strong> key-only login. The one exception is an ISO install with a password and no SSH key, which keeps password login so you are not locked out.",
      on_kernel:
        "<strong>Kernel:</strong> AppArmor is enabled, and <code>sysctl</code> settings restrict kernel logs, kernel addresses, <code>ptrace</code>, and unprivileged eBPF.",
      on_updates:
        "<strong>Updates:</strong> Debian security fixes and Monknux packages install automatically. Kernel fixes only take effect after you reboot; the login message and <code>monknuxctl doctor</code> tell you when that is needed.",
      check_title: "Check it yourself",
      check_server: "On your server:",
      check_download: "On a downloaded release:",
      check_sign:
        "<strong>Signatures:</strong> release checksums and the APT repository are signed with our GPG key.",
      check_origin:
        "<strong>Origin and contents:</strong> releases include build provenance attestations and a list of the software inside (SBOM).",
      check_boot:
        "<strong>Secure Boot:</strong> images and installed systems use boot files signed by Debian.",
      check_tests:
        "<strong>Tests:</strong> the release pipeline boots the <code>secure</code> image for <code>x86_64</code> and tests SSH, the firewall, and system settings. A critical vulnerability with a fix available stops the release.",
      ref_title: "ANSSI and STIG",
      ref_status: "Available: optional package monknux-harden 0.3",
      ref_intro: "<a href=\"docs.html#opt-harden\"><code>monknux-harden</code></a> is an optional package that reports the result rule by rule. It can also apply extra kernel, SSH, and <code>sudo</code> protections, auditing, and a daily file check, and undo them. It draws on two public guides:",
      ref_anssi:
        "<strong><a href=\"https://messervices.cyber.gouv.fr/guides/en-configuration-recommendations-gnulinux-system\" target=\"_blank\" rel=\"noopener noreferrer\">ANSSI BP-028</a>:</strong> recommendations for configuring GNU/Linux systems, published by France’s national cybersecurity agency. This is our main reference.",
      ref_stig:
        "<strong><a href=\"https://ncp.nist.gov/checklist/1274\" target=\"_blank\" rel=\"noopener noreferrer\">STIG for Ubuntu 24.04</a>:</strong> STIGs (Security Technical Implementation Guides) are secure configuration guides published by DISA, part of the U.S. Department of Defense. We reuse the rules that make sense on Monknux OS.",
      ref_report: "The report also lists the rules we chose not to adopt, with the reason for each one.",
      ref_table: "See each rule and our decision",
      not_title: "What we do not claim",
      not_cert:
        "<strong>No certification:</strong> Monknux OS is not certified, endorsed, or audited by ANSSI or DISA, and does not claim STIG compliance. The STIG we refer to was written for Ubuntu 24.04.",
      not_fips:
        "<strong>No FIPS mode or smart card login:</strong> if your organization requires them, Monknux OS is not the right choice.",
      lim_title: "Limits to know about",
      lim_base:
        "<strong>The <code>base</code> image does not include the firewall module or the protections that come with it.</strong> Use it only as a starting point on private networks, never exposed directly to the internet.",
      lim_out:
        "<strong>Outgoing traffic is not filtered by default.</strong> To restrict it, set <code>filter_outbound = true</code> in <code>/etc/fwbull/fwbull.toml</code> after reviewing the allowed ports.",
      lim_sudo:
        "<strong>On VPS images, the admin user can run <code>sudo</code> without a password,</strong> because the account has none. Anyone with that user’s SSH key controls the server.",
      rep_title: "Report a vulnerability",
      rep_body:
        "Please do not open a public issue. Use a <a href=\"https://github.com/monkeyweb-orion/monknux-distro/security/advisories/new\" target=\"_blank\" rel=\"noopener noreferrer\">private report on GitHub</a> or write to <a href=\"mailto:security@monknux.monkey.eng.br\">security@monknux.monkey.eng.br</a>. We aim to reply within 72 hours.",
      rep_more:
        "Supported versions and the signing key are in the <a href=\"https://github.com/monkeyweb-orion/monknux-distro/blob/main/SECURITY.md\" target=\"_blank\" rel=\"noopener noreferrer\">security policy</a>. Technical details are in the <a href=\"docs.html\">documentation</a>.",
      footer_brand: "Monknux OS • MIT-licensed tooling • Built on Debian 13 Stable",
      footer_privacy: "Privacy",
    },
    pt: {
      html_lang: "pt-BR",
      page_title: "Segurança — Monknux OS",
      skip_link: "Pular para o conteúdo principal",
      nav_home: "Início",
      nav_docs: "Docs",
      nav_architecture: "Arquitetura",
      nav_simulator: "Simulador",
      nav_security: "Segurança",
      eyebrow: "Segurança",
      title: "Segurança no Monknux OS",
      subtitle:
        "O que já vem protegido, como você mesmo pode conferir e o que não afirmamos. O Monknux OS ainda está em fase Alpha.",
      on_title: "O que já vem ativo",
      on_scope:
        "Vale para as imagens VPS <code>secure</code>, <code>docker</code> e <code>podman</code> e para instalações pela ISO com o módulo de firewall ativado.",
      on_fw:
        "<strong>Firewall:</strong> o <code>fwbull</code> bloqueia conexões de entrada, exceto nas portas liberadas. A imagem <code>secure</code> abre só o SSH; as de contêiner abrem também 80 e 443. Ele também bane falhas repetidas de login e varreduras de portas.",
      on_ssh:
        "<strong>SSH:</strong> login só por chave. A exceção é a instalação pela ISO com senha e sem chave SSH, que mantém o login por senha para você não ficar trancado fora.",
      on_kernel:
        "<strong>Kernel:</strong> o AppArmor vem ativo, e ajustes de <code>sysctl</code> restringem logs e endereços do kernel, <code>ptrace</code> e eBPF sem privilégio.",
      on_updates:
        "<strong>Atualizações:</strong> correções de segurança do Debian e pacotes da Monknux são instalados automaticamente. Correções do kernel só valem depois de reiniciar; a mensagem de login e o <code>monknuxctl doctor</code> avisam quando for preciso.",
      check_title: "Confira você mesmo",
      check_server: "No seu servidor:",
      check_download: "Em uma versão baixada:",
      check_sign:
        "<strong>Assinaturas:</strong> os checksums das versões e o repositório APT são assinados com a nossa chave GPG.",
      check_origin:
        "<strong>Origem e conteúdo:</strong> as versões trazem atestados de origem da compilação e a lista do software incluído (SBOM).",
      check_boot:
        "<strong>Secure Boot:</strong> imagens e sistemas instalados usam arquivos de boot assinados pelo Debian.",
      check_tests:
        "<strong>Testes:</strong> o processo de lançamento inicia a imagem <code>secure</code> para <code>x86_64</code> e testa SSH, firewall e ajustes do sistema. Uma vulnerabilidade crítica com correção disponível interrompe o lançamento.",
      ref_title: "ANSSI e STIG",
      ref_status: "Disponível: pacote opcional monknux-harden 0.3",
      ref_intro: "O <a href=\"docs.html#opt-harden\"><code>monknux-harden</code></a> é um pacote opcional que mostra o resultado regra por regra. Ele também pode aplicar proteções extras de kernel, SSH e <code>sudo</code>, auditoria e uma verificação diária de arquivos, e desfazê-las. Ele se baseia em dois guias públicos:",
      ref_anssi:
        "<strong><a href=\"https://messervices.cyber.gouv.fr/guides/en-configuration-recommendations-gnulinux-system\" target=\"_blank\" rel=\"noopener noreferrer\">ANSSI BP-028</a>:</strong> recomendações para configurar sistemas GNU/Linux, publicadas pela agência nacional de cibersegurança da França. É a nossa referência principal.",
      ref_stig:
        "<strong><a href=\"https://ncp.nist.gov/checklist/1274\" target=\"_blank\" rel=\"noopener noreferrer\">STIG do Ubuntu 24.04</a>:</strong> STIGs (Security Technical Implementation Guides) são guias de configuração segura publicados pela DISA, do Departamento de Defesa dos EUA. Aproveitamos as regras que fazem sentido no Monknux OS.",
      ref_report: "O relatório também lista as regras que decidimos não adotar, com o motivo de cada uma.",
      ref_table: "Veja cada regra e a nossa decisão",
      not_title: "O que não afirmamos",
      not_cert:
        "<strong>Sem certificação:</strong> o Monknux OS não é certificado, endossado nem auditado pela ANSSI ou pela DISA e não declara conformidade com o STIG. O STIG que usamos como referência foi escrito para o Ubuntu 24.04.",
      not_fips:
        "<strong>Sem modo FIPS nem login por cartão inteligente:</strong> se a sua organização exige isso, o Monknux OS não é a escolha certa.",
      lim_title: "Limites que você deve conhecer",
      lim_base:
        "<strong>A imagem <code>base</code> não traz o módulo de firewall nem as proteções que vêm com ele.</strong> Use-a só como ponto de partida em redes privadas, nunca exposta diretamente à internet.",
      lim_out:
        "<strong>O tráfego de saída não é filtrado por padrão.</strong> Para restringi-lo, defina <code>filter_outbound = true</code> em <code>/etc/fwbull/fwbull.toml</code> depois de revisar as portas liberadas.",
      lim_sudo:
        "<strong>Nas imagens VPS, o usuário administrador usa <code>sudo</code> sem senha,</strong> porque a conta não tem uma. Quem tiver a chave SSH desse usuário controla o servidor.",
      rep_title: "Relatar uma vulnerabilidade",
      rep_body:
        "Não abra uma issue pública. Use um <a href=\"https://github.com/monkeyweb-orion/monknux-distro/security/advisories/new\" target=\"_blank\" rel=\"noopener noreferrer\">relato privado no GitHub</a> ou escreva para <a href=\"mailto:security@monknux.monkey.eng.br\">security@monknux.monkey.eng.br</a>. Nossa meta é responder em até 72 horas.",
      rep_more:
        "As versões com suporte e a chave de assinatura estão na <a href=\"https://github.com/monkeyweb-orion/monknux-distro/blob/main/SECURITY.md\" target=\"_blank\" rel=\"noopener noreferrer\">política de segurança</a>. Os detalhes técnicos estão na <a href=\"docs.html\">documentação</a>.",
      footer_brand: "Monknux OS • Ferramentas sob MIT • Baseado no Debian 13 Stable",
      footer_privacy: "Privacidade",
    },
    es: {
      html_lang: "es",
      page_title: "Seguridad — Monknux OS",
      skip_link: "Saltar al contenido principal",
      nav_home: "Inicio",
      nav_docs: "Docs",
      nav_architecture: "Arquitectura",
      nav_simulator: "Simulador",
      nav_security: "Seguridad",
      eyebrow: "Seguridad",
      title: "Seguridad en Monknux OS",
      subtitle:
        "Qué viene protegido por defecto, cómo puedes comprobarlo y qué no afirmamos. Monknux OS todavía está en fase Alpha.",
      on_title: "Activo por defecto",
      on_scope:
        "Se aplica a las imágenes VPS <code>secure</code>, <code>docker</code> y <code>podman</code>, y a las instalaciones desde la ISO con el módulo de firewall activado.",
      on_fw:
        "<strong>Firewall:</strong> <code>fwbull</code> bloquea las conexiones entrantes salvo en los puertos permitidos. La imagen <code>secure</code> abre solo SSH; las de contenedores abren también 80 y 443. También bloquea los fallos de acceso repetidos y los escaneos de puertos.",
      on_ssh:
        "<strong>SSH:</strong> acceso solo con clave. La única excepción es una instalación desde la ISO con contraseña y sin clave SSH, que mantiene el acceso por contraseña para que no te quedes fuera.",
      on_kernel:
        "<strong>Kernel:</strong> AppArmor está activo y los ajustes de <code>sysctl</code> restringen los registros y direcciones del kernel, <code>ptrace</code> y eBPF sin privilegios.",
      on_updates:
        "<strong>Actualizaciones:</strong> las correcciones de seguridad de Debian y los paquetes de Monknux se instalan automáticamente. Las del kernel solo surten efecto al reiniciar; el mensaje de acceso y <code>monknuxctl doctor</code> avisan cuando hace falta.",
      check_title: "Compruébalo tú mismo",
      check_server: "En tu servidor:",
      check_download: "En una versión descargada:",
      check_sign:
        "<strong>Firmas:</strong> las sumas de verificación de las versiones y el repositorio APT están firmados con nuestra clave GPG.",
      check_origin:
        "<strong>Origen y contenido:</strong> las versiones incluyen atestaciones de procedencia de la compilación y la lista del software incluido (SBOM).",
      check_boot:
        "<strong>Secure Boot:</strong> las imágenes y los sistemas instalados usan archivos de arranque firmados por Debian.",
      check_tests:
        "<strong>Pruebas:</strong> el proceso de publicación arranca la imagen <code>secure</code> para <code>x86_64</code> y prueba SSH, el firewall y los ajustes del sistema. Una vulnerabilidad crítica con corrección disponible detiene la publicación.",
      ref_title: "ANSSI y STIG",
      ref_status: "Disponible: paquete opcional monknux-harden 0.3",
      ref_intro: "<a href=\"docs.html#opt-harden\"><code>monknux-harden</code></a> es un paquete opcional que informa del resultado regla por regla. También puede aplicar protecciones adicionales de kernel, SSH y <code>sudo</code>, auditoría y una comprobación diaria de archivos, y deshacerlas. Se basa en dos guías públicas:",
      ref_anssi:
        "<strong><a href=\"https://messervices.cyber.gouv.fr/guides/en-configuration-recommendations-gnulinux-system\" target=\"_blank\" rel=\"noopener noreferrer\">ANSSI BP-028</a>:</strong> recomendaciones para configurar sistemas GNU/Linux, publicadas por la agencia nacional de ciberseguridad de Francia. Es nuestra referencia principal.",
      ref_stig:
        "<strong><a href=\"https://ncp.nist.gov/checklist/1274\" target=\"_blank\" rel=\"noopener noreferrer\">STIG de Ubuntu 24.04</a>:</strong> los STIG (Security Technical Implementation Guides) son guías de configuración segura publicadas por DISA, del Departamento de Defensa de EE. UU. Aprovechamos las reglas que tienen sentido en Monknux OS.",
      ref_report: "El informe también muestra las reglas que decidimos no adoptar, con el motivo de cada una.",
      ref_table: "Consulta cada regla y nuestra decisión",
      not_title: "Lo que no afirmamos",
      not_cert:
        "<strong>Sin certificación:</strong> Monknux OS no está certificado, avalado ni auditado por ANSSI o DISA, y no declara conformidad con el STIG. El STIG que usamos como referencia se escribió para Ubuntu 24.04.",
      not_fips:
        "<strong>Sin modo FIPS ni acceso con tarjeta inteligente:</strong> si tu organización los exige, Monknux OS no es la opción adecuada.",
      lim_title: "Límites que debes conocer",
      lim_base:
        "<strong>La imagen <code>base</code> no incluye el módulo de firewall ni las protecciones que lo acompañan.</strong> Úsala solo como punto de partida en redes privadas, nunca expuesta directamente a internet.",
      lim_out:
        "<strong>El tráfico saliente no se filtra por defecto.</strong> Para restringirlo, define <code>filter_outbound = true</code> en <code>/etc/fwbull/fwbull.toml</code> después de revisar los puertos permitidos.",
      lim_sudo:
        "<strong>En las imágenes VPS, el usuario administrador usa <code>sudo</code> sin contraseña,</strong> porque la cuenta no tiene ninguna. Quien tenga la clave SSH de ese usuario controla el servidor.",
      rep_title: "Informar de una vulnerabilidad",
      rep_body:
        "No abras una issue pública. Usa un <a href=\"https://github.com/monkeyweb-orion/monknux-distro/security/advisories/new\" target=\"_blank\" rel=\"noopener noreferrer\">informe privado en GitHub</a> o escribe a <a href=\"mailto:security@monknux.monkey.eng.br\">security@monknux.monkey.eng.br</a>. Nuestro objetivo es responder en 72 horas.",
      rep_more:
        "Las versiones con soporte y la clave de firma están en la <a href=\"https://github.com/monkeyweb-orion/monknux-distro/blob/main/SECURITY.md\" target=\"_blank\" rel=\"noopener noreferrer\">política de seguridad</a>. Los detalles técnicos están en la <a href=\"docs.html\">documentación</a>.",
      footer_brand: "Monknux OS • Herramientas bajo MIT • Basado en Debian 13 Stable",
      footer_privacy: "Privacidad",
    },
    fr: {
      html_lang: "fr",
      page_title: "Sécurité — Monknux OS",
      skip_link: "Aller au contenu principal",
      nav_home: "Accueil",
      nav_docs: "Docs",
      nav_architecture: "Architecture",
      nav_simulator: "Simulateur",
      nav_security: "Sécurité",
      eyebrow: "Sécurité",
      title: "La sécurité dans Monknux OS",
      subtitle:
        "Ce qui est protégé par défaut, comment le vérifier vous-même et ce que nous n’affirmons pas. Monknux OS est encore en phase Alpha.",
      on_title: "Actif par défaut",
      on_scope:
        "S’applique aux images VPS <code>secure</code>, <code>docker</code> et <code>podman</code>, ainsi qu’aux installations ISO avec le module pare-feu activé.",
      on_fw:
        "<strong>Pare-feu :</strong> <code>fwbull</code> bloque les connexions entrantes, sauf sur les ports autorisés. L’image <code>secure</code> n’ouvre que SSH ; les images de conteneurs ouvrent aussi 80 et 443. Il bannit également les échecs de connexion répétés et les scans de ports.",
      on_ssh:
        "<strong>SSH :</strong> connexion par clé uniquement. Seule exception : une installation ISO avec mot de passe et sans clé SSH conserve la connexion par mot de passe, pour ne pas vous bloquer.",
      on_kernel:
        "<strong>Noyau :</strong> AppArmor est actif et des réglages <code>sysctl</code> restreignent les journaux et adresses du noyau, <code>ptrace</code> et l’eBPF non privilégié.",
      on_updates:
        "<strong>Mises à jour :</strong> les correctifs de sécurité Debian et les paquets Monknux s’installent automatiquement. Ceux du noyau ne prennent effet qu’après un redémarrage ; le message de connexion et <code>monknuxctl doctor</code> vous préviennent.",
      check_title: "Vérifiez par vous-même",
      check_server: "Sur votre serveur :",
      check_download: "Sur une version téléchargée :",
      check_sign:
        "<strong>Signatures :</strong> les sommes de contrôle des versions et le dépôt APT sont signés avec notre clé GPG.",
      check_origin:
        "<strong>Origine et contenu :</strong> les versions incluent des attestations de provenance de la compilation et la liste des logiciels inclus (SBOM).",
      check_boot:
        "<strong>Secure Boot :</strong> les images et les systèmes installés utilisent des fichiers de démarrage signés par Debian.",
      check_tests:
        "<strong>Tests :</strong> le processus de publication démarre l’image <code>secure</code> pour <code>x86_64</code> et teste SSH, le pare-feu et les réglages du système. Une vulnérabilité critique disposant d’un correctif bloque la publication.",
      ref_title: "ANSSI et STIG",
      ref_status: "Disponible : paquet optionnel monknux-harden 0.3",
      ref_intro: "<a href=\"docs.html#opt-harden\"><code>monknux-harden</code></a> est un paquet optionnel qui présente le résultat règle par règle. Il peut aussi appliquer des protections supplémentaires pour le noyau, SSH et <code>sudo</code>, l’audit et une vérification quotidienne des fichiers, et les annuler. Il s’appuie sur deux guides publics :",
      ref_anssi:
        "<strong><a href=\"https://messervices.cyber.gouv.fr/guides/en-configuration-recommendations-gnulinux-system\" target=\"_blank\" rel=\"noopener noreferrer\">ANSSI BP-028</a> :</strong> recommandations de configuration des systèmes GNU/Linux, publiées par l’agence nationale française de cybersécurité. C’est notre référence principale.",
      ref_stig:
        "<strong><a href=\"https://ncp.nist.gov/checklist/1274\" target=\"_blank\" rel=\"noopener noreferrer\">STIG pour Ubuntu 24.04</a> :</strong> les STIG (Security Technical Implementation Guides) sont des guides de configuration sécurisée publiés par la DISA, qui dépend du département de la Défense des États-Unis. Nous reprenons les règles pertinentes pour Monknux OS.",
      ref_report: "Le rapport indique aussi les règles que nous avons choisi de ne pas adopter, avec la raison de chaque choix.",
      ref_table: "Voir chaque règle et notre décision",
      not_title: "Ce que nous n’affirmons pas",
      not_cert:
        "<strong>Aucune certification :</strong> Monknux OS n’est ni certifié, ni approuvé, ni audité par l’ANSSI ou la DISA, et ne revendique pas la conformité STIG. Le STIG auquel nous nous référons a été rédigé pour Ubuntu 24.04.",
      not_fips:
        "<strong>Ni mode FIPS ni connexion par carte à puce :</strong> si votre organisation les exige, Monknux OS n’est pas le bon choix.",
      lim_title: "Limites à connaître",
      lim_base:
        "<strong>L’image <code>base</code> n’inclut ni le module pare-feu ni les protections qui l’accompagnent.</strong> Utilisez-la uniquement comme point de départ sur des réseaux privés, jamais exposée directement à Internet.",
      lim_out:
        "<strong>Le trafic sortant n’est pas filtré par défaut.</strong> Pour le restreindre, définissez <code>filter_outbound = true</code> dans <code>/etc/fwbull/fwbull.toml</code> après avoir vérifié les ports autorisés.",
      lim_sudo:
        "<strong>Sur les images VPS, l’administrateur utilise <code>sudo</code> sans mot de passe,</strong> car le compte n’en a pas. Quiconque possède la clé SSH de cet utilisateur contrôle le serveur.",
      rep_title: "Signaler une vulnérabilité",
      rep_body:
        "N’ouvrez pas d’issue publique. Utilisez un <a href=\"https://github.com/monkeyweb-orion/monknux-distro/security/advisories/new\" target=\"_blank\" rel=\"noopener noreferrer\">signalement privé sur GitHub</a> ou écrivez à <a href=\"mailto:security@monknux.monkey.eng.br\">security@monknux.monkey.eng.br</a>. Notre objectif est de répondre sous 72 heures.",
      rep_more:
        "Les versions prises en charge et la clé de signature figurent dans la <a href=\"https://github.com/monkeyweb-orion/monknux-distro/blob/main/SECURITY.md\" target=\"_blank\" rel=\"noopener noreferrer\">politique de sécurité</a>. Les détails techniques sont dans la <a href=\"docs.html\">documentation</a>.",
      footer_brand: "Monknux OS • Outils sous licence MIT • Basé sur Debian 13 Stable",
      footer_privacy: "Confidentialité",
    },
  };

  const langButtons = Array.from(document.querySelectorAll(".lang-btn"));

  const applyLanguage = (lang, persist) => {
    const normalized = SUPPORTED_LANGS.includes(lang) ? lang : "en";
    const dict = DICT[normalized] || DICT.en;
    document.documentElement.lang = dict.html_lang || normalized;
    document.title = dict.page_title;

    for (const btn of langButtons) {
      const active = btn.getAttribute("data-lang") === normalized;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-pressed", String(active));
    }

    for (const el of document.querySelectorAll("[data-sec-i18n]")) {
      const key = el.getAttribute("data-sec-i18n");
      if (key && typeof dict[key] === "string") {
        el.textContent = dict[key];
      }
    }

    for (const el of document.querySelectorAll("[data-sec-i18n-html]")) {
      const key = el.getAttribute("data-sec-i18n-html");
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
})();
