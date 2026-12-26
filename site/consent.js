(() => {
  const GTM_ID = "GTM-5C3JCLFH";
  const CONSENT_KEY = "monknux_cookie_consent";
  const LANG_KEY = "monknux_lang";

  const COPY = {
    en: {
      aria: "Cookie and privacy preferences",
      title: "Privacy & Optional Analytics",
      body: "Monknux OS contains zero OS telemetry. This website uses local storage for your language choice and only loads optional Google Tag Manager analytics if you accept.",
      privacy_link: "Privacy Policy",
      accept: "Accept analytics",
      decline: "Decline",
      status_accepted: "Optional analytics: Enabled (Google Tag Manager)",
      status_rejected: "Optional analytics: Disabled (no tracking scripts loaded)",
      status_unset: "Optional analytics: Not set (disabled by default)",
      status_gpc: "Optional analytics: Disabled (Global Privacy Control detected)",
      revoked_note: "Preference saved. Reloading clears any previously loaded third-party analytics.",
    },
    pt: {
      aria: "Preferências de cookies e privacidade",
      title: "Privacidade e Analytics Opcional (LGPD)",
      body: "O Monknux OS não possui telemetria no sistema. Este site usa armazenamento local apenas para o idioma e só carrega o Google Tag Manager se você aceitar.",
      privacy_link: "Política de Privacidade",
      accept: "Aceitar analytics",
      decline: "Recusar",
      status_accepted: "Analytics opcional: Ativado (Google Tag Manager)",
      status_rejected: "Analytics opcional: Desativado (nenhum script de rastreamento carregado)",
      status_unset: "Analytics opcional: Não definido (desativado por padrão)",
      status_gpc: "Analytics opcional: Desativado (Global Privacy Control detectado)",
      revoked_note: "Preferência salva. Recarregar a página remove qualquer script de terceiros carregado anteriormente.",
    },
    es: {
      aria: "Preferencias de cookies y privacidad",
      title: "Privacidad y Analítica Opcional",
      body: "Monknux OS no incluye telemetría en el sistema. Este sitio usa almacenamiento local para el idioma y solo carga Google Tag Manager si aceptas.",
      privacy_link: "Política de Privacidad",
      accept: "Aceptar analítica",
      decline: "Rechazar",
      status_accepted: "Analítica opcional: Activada (Google Tag Manager)",
      status_rejected: "Analítica opcional: Desactivada (sin scripts de rastreo)",
      status_unset: "Analítica opcional: Sin definir (desactivada por defecto)",
      status_gpc: "Analítica opcional: Desactivada (Global Privacy Control detectado)",
      revoked_note: "Preferencia guardada. Recargar la página limpia cualquier script de terceros previo.",
    },
    fr: {
      aria: "Préférences de cookies et confidentialité",
      title: "Confidentialité & Statistiques Optionnelles",
      body: "Monknux OS ne contient aucune télémétrie système. Ce site mémorise votre langue localement et ne charge Google Tag Manager qu’avec votre accord.",
      privacy_link: "Politique de confidentialité",
      accept: "Accepter",
      decline: "Refuser",
      status_accepted: "Statistiques optionnelles : Activées (Google Tag Manager)",
      status_rejected: "Statistiques optionnelles : Désactivées (aucun traceur chargé)",
      status_unset: "Statistiques optionnelles : Non défini (désactivées par défaut)",
      status_gpc: "Statistiques optionnelles : Désactivées (Global Privacy Control détecté)",
      revoked_note: "Préférence enregistrée. Le rechargement efface tout script tiers chargé précédemment.",
    },
  };

  let gtmLoaded = false;

  const getLang = () => {
    const htmlLang = (document.documentElement.lang || "").slice(0, 2).toLowerCase();
    if (COPY[htmlLang]) return htmlLang;
    try {
      const saved = (window.localStorage.getItem(LANG_KEY) || "").slice(0, 2).toLowerCase();
      if (COPY[saved]) return saved;
    } catch {
      // Storage unavailable.
    }
    return "en";
  };

  const getStrings = () => COPY[getLang()] || COPY.en;

  const isGpcActive = () => navigator.globalPrivacyControl === true;

  const getStoredConsent = () => {
    try {
      const val = window.localStorage.getItem(CONSENT_KEY);
      if (val === "accepted" || val === "rejected") return val;
    } catch {
      // Storage unavailable.
    }
    return null;
  };

  const storeConsent = (value) => {
    try {
      window.localStorage.setItem(CONSENT_KEY, value);
    } catch {
      // Storage unavailable.
    }
  };

  const clearAnalyticsCookies = () => {
    const names = document.cookie
      .split(";")
      .map((part) => part.trim().split("=")[0])
      .filter((name) => /^(_ga|_gid|_gat|__utm)/.test(name));
    const hostParts = window.location.hostname.split(".");
    const domains = [window.location.hostname];
    if (hostParts.length >= 2) {
      domains.push(`.${hostParts.slice(-2).join(".")}`);
    }
    for (const name of names) {
      document.cookie = `${name}=; Max-Age=0; path=/; SameSite=Lax`;
      for (const domain of domains) {
        document.cookie = `${name}=; Max-Age=0; path=/; domain=${domain}; SameSite=Lax`;
      }
    }
  };

  const loadGtm = () => {
    if (gtmLoaded) return;
    gtmLoaded = true;
    window.dataLayer = window.dataLayer || [];
    window.dataLayer.push({ "gtm.start": Date.now(), event: "gtm.js" });
    const script = document.createElement("script");
    script.async = true;
    script.src = `https://www.googletagmanager.com/gtm.js?id=${encodeURIComponent(GTM_ID)}`;
    document.head.appendChild(script);
  };

  const removeBanner = () => {
    const existing = document.getElementById("monknux-consent-banner");
    if (existing) existing.remove();
  };

  const syncStatusWidgets = () => {
    const el = document.getElementById("privacy-consent-status");
    if (!el) return;
    const t = getStrings();
    const stored = getStoredConsent();
    if (stored === "accepted") {
      el.textContent = t.status_accepted;
      el.dataset.state = "accepted";
    } else if (stored === "rejected") {
      el.textContent = t.status_rejected;
      el.dataset.state = "rejected";
    } else if (isGpcActive()) {
      el.textContent = t.status_gpc;
      el.dataset.state = "rejected";
    } else {
      el.textContent = t.status_unset;
      el.dataset.state = "unset";
    }
  };

  const renderBanner = () => {
    removeBanner();
    const t = getStrings();
    const isRootRelative = window.location.pathname === "/404.html";
    const privacyHref = isRootRelative ? "/privacy.html" : "privacy.html";

    const banner = document.createElement("aside");
    banner.id = "monknux-consent-banner";
    banner.className = "consent-banner";
    banner.setAttribute("role", "region");
    banner.setAttribute("aria-label", t.aria);

    const copy = document.createElement("div");
    copy.className = "consent-copy";

    const title = document.createElement("strong");
    title.textContent = t.title;

    const text = document.createElement("p");
    text.textContent = `${t.body} `;

    const link = document.createElement("a");
    link.href = privacyHref;
    link.textContent = t.privacy_link;
    text.appendChild(link);

    copy.append(title, text);

    const actions = document.createElement("div");
    actions.className = "consent-actions";

    const declineBtn = document.createElement("button");
    declineBtn.type = "button";
    declineBtn.className = "btn btn-sm btn-secondary";
    declineBtn.textContent = t.decline;
    declineBtn.addEventListener("click", () => {
      reject();
    });

    const acceptBtn = document.createElement("button");
    acceptBtn.type = "button";
    acceptBtn.className = "btn btn-sm btn-secondary consent-accept";
    acceptBtn.textContent = t.accept;
    acceptBtn.addEventListener("click", () => {
      accept();
    });

    actions.append(declineBtn, acceptBtn);
    banner.append(copy, actions);
    document.body.appendChild(banner);
  };

  const accept = () => {
    storeConsent("accepted");
    removeBanner();
    loadGtm();
    syncStatusWidgets();
  };

  const reject = () => {
    const wasLoaded = gtmLoaded;
    storeConsent("rejected");
    clearAnalyticsCookies();
    removeBanner();
    syncStatusWidgets();
    const note = document.getElementById("privacy-consent-note");
    if (note && wasLoaded) {
      note.textContent = getStrings().revoked_note;
    }
  };

  const open = () => {
    renderBanner();
  };

  window.MONKNUX_CONSENT = {
    open,
    accept,
    reject,
    getStatus: () => getStoredConsent() || (isGpcActive() ? "rejected" : "unset"),
  };

  const init = () => {
    const stored = getStoredConsent();
    if (stored === "accepted") {
      loadGtm();
    } else if (stored === null && !isGpcActive() && !window.location.pathname.endsWith("privacy.html")) {
      renderBanner();
    }

    syncStatusWidgets();

    for (const trigger of document.querySelectorAll("[data-consent-open]")) {
      trigger.addEventListener("click", (event) => {
        event.preventDefault();
        open();
      });
    }
    const acceptPageBtn = document.getElementById("privacy-btn-accept");
    if (acceptPageBtn) acceptPageBtn.addEventListener("click", accept);
    const rejectPageBtn = document.getElementById("privacy-btn-reject");
    if (rejectPageBtn) rejectPageBtn.addEventListener("click", reject);

    for (const langBtn of document.querySelectorAll(".lang-btn")) {
      langBtn.addEventListener("click", () => {
        window.setTimeout(() => {
          if (document.getElementById("monknux-consent-banner")) {
            renderBanner();
          }
          syncStatusWidgets();
        }, 0);
      });
    }
  };

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
