/* Monknux OS Privacy & LGPD Page — 4-Language i18n (EN, ES, PT, FR) */
(() => {
  const SUPPORTED_LANGS = ["en", "es", "pt", "fr"];
  const STORAGE_KEY = "monknux_lang";

  const DICT = {
    en: {
      html_lang: "en",
      page_title: "Privacy Policy & LGPD — Monknux OS",
      skip_link: "Skip to main content",
      nav_home: "Home",
      nav_docs: "Docs",
      nav_architecture: "Architecture",
      nav_security: "Security",
      nav_simulator: "Simulator",
      eyebrow: "Privacy & LGPD",
      title: "Privacy Policy & Cookie Notice",
      subtitle:
        "Last updated: 2026-12-28 &bull; Applies to <code>monknux.monkey.eng.br</code> and <code>apt.monknux.monkey.eng.br</code> (LGPD — Brazilian Law No. 13,709/2018).",
      pref_heading: "Your Analytics Preference",
      pref_status_default: "Optional analytics: Disabled by default",
      pref_note:
        "Optional Google Tag Manager analytics are <strong>never loaded</strong> unless you explicitly click <em>Accept analytics</em>. Browsers sending Global Privacy Control (GPC) default to disabled automatically.",
      btn_reject: "Decline / Disable analytics",
      btn_accept: "Accept analytics",
      s1_title: "1. Zero Telemetry in Monknux OS",
      s1_body:
        "Monknux OS images (ISO and VPS <code>.qcow2</code>), <code>monknux-install</code>, <code>monknuxctl</code>, and <code>fwbull</code> collect <strong>zero telemetry</strong>, phone-home metrics, or usage identifiers. Package downloads from <code>apt.monknux.monkey.eng.br</code> (Cloudflare R2) and official Debian mirrors generate only standard transient HTTP edge logs required for CDN delivery and DDoS protection.",
      s2_title: "2. Data Processed on This Website",
      s2_li1:
        "<strong>Strictly local preferences (<code>localStorage</code>):</strong> <code>monknux_lang</code> (selected interface language) and <code>monknux_cookie_consent</code> (your <code>accepted</code> or <code>rejected</code> choice). These values stay in your browser and contain no personal data.",
      s2_li2:
        "<strong>Optional analytics (opt-in only):</strong> If you explicitly accept, this website loads <strong>Google Tag Manager</strong> (<code>GTM-5C3JCLFH</code>) to measure aggregate page visits and documentation usage. You can revoke consent at any time using the buttons above.",
      s2_li3:
        "<strong>Hosting infrastructure:</strong> Static site pages are served via GitHub Pages and DNS/TLS edge routing via Cloudflare, which process standard network metadata (IP address, request timestamp, HTTP status) for transport security and abuse prevention.",
      s3_title: "3. Data Controller & LGPD Rights",
      s3_controller:
        '<strong>Data Controller / DPO:</strong> Fernando Rodrigues &mdash; <a href="mailto:fernando@monkey.eng.br">fernando@monkey.eng.br</a> (security reports: <a href="mailto:security@monknux.monkey.eng.br">security@monknux.monkey.eng.br</a>).',
      s3_body:
        'In compliance with Brazil&rsquo;s <strong>LGPD (Law No. 13,709/2018)</strong>, this website follows privacy by default: no third-party tracking script or cookie (<code>GTM-5C3JCLFH</code>) is loaded before your explicit opt-in consent. You may revoke consent at any time using the buttons above or exercise your rights under Art. 18 of the LGPD (confirmation, access, deletion, and revocation) by emailing <a href="mailto:fernando@monkey.eng.br">fernando@monkey.eng.br</a>.',
      footer_brand: "Monknux OS • MIT-licensed tooling • Built on Debian 13 Stable",
      footer_privacy: "Privacy",
      footer_security: "Security",
    },

    pt: {
      html_lang: "pt-BR",
      page_title: "Política de Privacidade e LGPD — Monknux OS",
      skip_link: "Pular para o conteúdo principal",
      nav_home: "Início",
      nav_docs: "Docs",
      nav_architecture: "Arquitetura",
      nav_security: "Segurança",
      nav_simulator: "Simulador",
      eyebrow: "Privacidade e LGPD",
      title: "Política de Privacidade e Aviso de Cookies",
      subtitle:
        "Última atualização: 2026-12-28 &bull; Aplica-se a <code>monknux.monkey.eng.br</code> e <code>apt.monknux.monkey.eng.br</code> (LGPD — Lei nº 13.709/2018).",
      pref_heading: "Sua Preferência de Analytics",
      pref_status_default: "Analytics opcionais: Desativados por padrão",
      pref_note:
        "Os analytics opcionais do Google Tag Manager <strong>nunca são carregados</strong> a menos que você clique explicitamente em <em>Aceitar analytics</em>. Navegadores com Global Privacy Control (GPC) ficam desativados automaticamente.",
      btn_reject: "Recusar / Desativar analytics",
      btn_accept: "Aceitar analytics",
      s1_title: "1. Zero Telemetria no Monknux OS",
      s1_body:
        "As imagens do Monknux OS (ISO e VPS <code>.qcow2</code>), <code>monknux-install</code>, <code>monknuxctl</code> e <code>fwbull</code> coletam <strong>zero telemetria</strong>, métricas de envio automático ou identificadores de uso. Downloads de pacotes em <code>apt.monknux.monkey.eng.br</code> (Cloudflare R2) e mirrors oficiais do Debian geram apenas logs HTTP transitórios padrão de borda necessários para entrega CDN e proteção contra DDoS.",
      s2_title: "2. Dados Tratados Neste Site",
      s2_li1:
        "<strong>Preferências estritamente locais (<code>localStorage</code>):</strong> <code>monknux_lang</code> (idioma escolhido) e <code>monknux_cookie_consent</code> (sua escolha <code>accepted</code> ou <code>rejected</code>). Esses valores permanecem no seu navegador e não contêm dados pessoais.",
      s2_li2:
        "<strong>Analytics opcionais (somente mediante opt-in):</strong> Caso você aceite explicitamente, este site carrega o <strong>Google Tag Manager</strong> (<code>GTM-5C3JCLFH</code>) para medir visitas agregadas e uso da documentação. Você pode revogar o consentimento a qualquer momento nos botões acima.",
      s2_li3:
        "<strong>Infraestrutura de hospedagem:</strong> As páginas estáticas são servidas pelo GitHub Pages e o roteamento DNS/TLS de borda pela Cloudflare, que processam metadados de rede padrão (endereço IP, horário da requisição, status HTTP) para segurança de transporte e prevenção de abusos.",
      s3_title: "3. Controlador de Dados e Direitos LGPD",
      s3_controller:
        '<strong>Controlador / Encarregado (DPO):</strong> Fernando Rodrigues &mdash; <a href="mailto:fernando@monkey.eng.br">fernando@monkey.eng.br</a> (relatos de segurança: <a href="mailto:security@monknux.monkey.eng.br">security@monknux.monkey.eng.br</a>).',
      s3_body:
        'Em conformidade com a <strong>LGPD (Lei nº 13.709/2018)</strong>, este site adota privacidade por padrão: nenhum cookie ou script de rastreamento de terceiros (<code>GTM-5C3JCLFH</code>) é carregado antes do seu consentimento explícito. Você pode revogar o consentimento a qualquer momento nos botões acima ou exercer seus direitos previstos no Art. 18 da LGPD (confirmação, acesso, eliminação e revogação) pelo e-mail <a href="mailto:fernando@monkey.eng.br">fernando@monkey.eng.br</a>.',
      footer_brand: "Monknux OS • Ferramentas sob MIT • Baseado no Debian 13 Stable",
      footer_privacy: "Privacidade",
      footer_security: "Segurança",
    },

    es: {
      html_lang: "es",
      page_title: "Política de Privacidad y LGPD — Monknux OS",
      skip_link: "Saltar al contenido principal",
      nav_home: "Inicio",
      nav_docs: "Docs",
      nav_architecture: "Arquitectura",
      nav_security: "Seguridad",
      nav_simulator: "Simulador",
      eyebrow: "Privacidad y LGPD",
      title: "Política de Privacidad y Aviso de Cookies",
      subtitle:
        "Última actualización: 2026-12-28 &bull; Aplicable a <code>monknux.monkey.eng.br</code> y <code>apt.monknux.monkey.eng.br</code> (LGPD — Ley brasileña n.º 13.709/2018).",
      pref_heading: "Tu Preferencia de Analítica",
      pref_status_default: "Analítica opcional: Desactivada por defecto",
      pref_note:
        "La analítica opcional de Google Tag Manager <strong>nunca se carga</strong> a menos que hagas clic explícitamente en <em>Aceptar analítica</em>. Los navegadores con Global Privacy Control (GPC) permanecen desactivados automáticamente.",
      btn_reject: "Rechazar / Desactivar analítica",
      btn_accept: "Aceptar analítica",
      s1_title: "1. Cero Telemetría en Monknux OS",
      s1_body:
        "Las imágenes de Monknux OS (ISO y VPS <code>.qcow2</code>), <code>monknux-install</code>, <code>monknuxctl</code> y <code>fwbull</code> recopilan <strong>cero telemetría</strong>, métricas automáticas o identificadores de uso. Las descargas de paquetes desde <code>apt.monknux.monkey.eng.br</code> (Cloudflare R2) y los espejos oficiales de Debian solo generan registros HTTP transitorios estándar necesarios para la entrega CDN y protección contra DDoS.",
      s2_title: "2. Datos Procesados en Este Sitio Web",
      s2_li1:
        "<strong>Preferencias estrictamente locales (<code>localStorage</code>):</strong> <code>monknux_lang</code> (idioma seleccionado) y <code>monknux_cookie_consent</code> (tu elección <code>accepted</code> o <code>rejected</code>). Estos valores permanecen en tu navegador y no contienen datos personales.",
      s2_li2:
        "<strong>Analítica opcional (solo bajo consentimiento explícito):</strong> Si aceptas expresamente, este sitio carga <strong>Google Tag Manager</strong> (<code>GTM-5C3JCLFH</code>) para medir visitas agregadas y uso de la documentación. Puedes revocar tu consentimiento en cualquier momento usando los botones superiores.",
      s2_li3:
        "<strong>Infraestructura de alojamiento:</strong> Las páginas estáticas se sirven mediante GitHub Pages y el enrutamiento DNS/TLS perimetral mediante Cloudflare, que procesan metadatos de red estándar (dirección IP, marca de tiempo, código HTTP) para seguridad del transporte y prevención de abusos.",
      s3_title: "3. Responsable del Tratamiento y Derechos LGPD",
      s3_controller:
        '<strong>Responsable / DPO:</strong> Fernando Rodrigues &mdash; <a href="mailto:fernando@monkey.eng.br">fernando@monkey.eng.br</a> (reportes de seguridad: <a href="mailto:security@monknux.monkey.eng.br">security@monknux.monkey.eng.br</a>).',
      s3_body:
        'En cumplimiento con la <strong>LGPD (Ley n.º 13.709/2018)</strong> de Brasil, este sitio aplica privacidad por defecto: no se carga ninguna cookie ni script de seguimiento de terceros (<code>GTM-5C3JCLFH</code>) sin tu consentimiento explícito previo. Puedes revocarlo en cualquier momento con los botones superiores o ejercer tus derechos del Art. 18 de la LGPD (confirmación, acceso, eliminación y revocación) escribiendo a <a href="mailto:fernando@monkey.eng.br">fernando@monkey.eng.br</a>.',
      footer_brand: "Monknux OS • Herramientas bajo MIT • Basado en Debian 13 Stable",
      footer_privacy: "Privacidad",
      footer_security: "Seguridad",
    },

    fr: {
      html_lang: "fr",
      page_title: "Politique de Confidentialité & LGPD — Monknux OS",
      skip_link: "Aller au contenu principal",
      nav_home: "Accueil",
      nav_docs: "Docs",
      nav_architecture: "Architecture",
      nav_security: "Sécurité",
      nav_simulator: "Simulateur",
      eyebrow: "Confidentialité & LGPD",
      title: "Politique de Confidentialité & Cookies",
      subtitle:
        "Dernière mise à jour : 2026-12-28 &bull; S’applique à <code>monknux.monkey.eng.br</code> et <code>apt.monknux.monkey.eng.br</code> (LGPD — Loi brésilienne n° 13.709/2018).",
      pref_heading: "Votre Préférence Analytique",
      pref_status_default: "Analytique optionnelle : Désactivée par défaut",
      pref_note:
        "L’analytique optionnelle Google Tag Manager n’est <strong>jamais chargée</strong> sauf si vous cliquez explicitement sur <em>Accepter l’analytique</em>. Les navigateurs envoyant Global Privacy Control (GPC) restent désactivés automatiquement.",
      btn_reject: "Refuser / Désactiver l’analytique",
      btn_accept: "Accepter l’analytique",
      s1_title: "1. Zéro Télémétrie dans Monknux OS",
      s1_body:
        "Les images Monknux OS (ISO et VPS <code>.qcow2</code>), <code>monknux-install</code>, <code>monknuxctl</code> et <code>fwbull</code> collectent <strong>zéro télémétrie</strong>, aucune métrique automatique ni identifiant d’usage. Les téléchargements de paquets depuis <code>apt.monknux.monkey.eng.br</code> (Cloudflare R2) et les miroirs Debian officiels ne génèrent que les journaux HTTP transitoires standards requis par le CDN et la protection anti-DDoS.",
      s2_title: "2. Données Traitées sur Ce Site",
      s2_li1:
        "<strong>Préférences strictement locales (<code>localStorage</code>) :</strong> <code>monknux_lang</code> (langue choisie) et <code>monknux_cookie_consent</code> (votre choix <code>accepted</code> ou <code>rejected</code>). Ces valeurs restent dans votre navigateur sans aucune donnée personnelle.",
      s2_li2:
        "<strong>Analytique optionnelle (opt-in uniquement) :</strong> Si vous acceptez explicitement, ce site charge <strong>Google Tag Manager</strong> (<code>GTM-5C3JCLFH</code>) afin de mesurer la fréquentation agrégée et l’usage de la documentation. Vous pouvez révoquer votre consentement à tout moment via les boutons ci-dessus.",
      s2_li3:
        "<strong>Infrastructure d’hébergement :</strong> Les pages statiques sont servies par GitHub Pages et le routage DNS/TLS par Cloudflare, qui traitent les métadonnées réseau standards (adresse IP, horodatage, statut HTTP) pour la sécurité du transport et la prévention des abus.",
      s3_title: "3. Responsable du Traitement & Droits LGPD",
      s3_controller:
        '<strong>Responsable / DPO :</strong> Fernando Rodrigues &mdash; <a href="mailto:fernando@monkey.eng.br">fernando@monkey.eng.br</a> (signalements sécurité : <a href="mailto:security@monknux.monkey.eng.br">security@monknux.monkey.eng.br</a>).',
      s3_body:
        'Conformément à la loi brésilienne <strong>LGPD (Loi n° 13.709/2018)</strong>, ce site applique la confidentialité par défaut : aucun cookie ni script de suivi tiers (<code>GTM-5C3JCLFH</code>) n’est chargé avant votre consentement explicite. Vous pouvez révoquer votre choix à tout moment avec les boutons ci-dessus ou exercer vos droits prévus à l’Art. 18 de la LGPD (confirmation, accès, suppression et révocation) en écrivant à <a href="mailto:fernando@monkey.eng.br">fernando@monkey.eng.br</a>.',
      footer_brand: "Monknux OS • Outils sous licence MIT • Basé sur Debian 13 Stable",
      footer_privacy: "Confidentialité",
      footer_security: "Sécurité",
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

    for (const el of document.querySelectorAll("[data-priv-i18n]")) {
      const key = el.getAttribute("data-priv-i18n");
      if (key && typeof dict[key] === "string") {
        el.textContent = dict[key];
      }
    }

    for (const el of document.querySelectorAll("[data-priv-i18n-html]")) {
      const key = el.getAttribute("data-priv-i18n-html");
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
