/* Monknux OS Hardening Rules: 4-language UI over hardening-rules.json */
(() => {
  const SUPPORTED_LANGS = ["en", "es", "pt", "fr"];
  const STORAGE_KEY = "monknux_lang";

  const DICT = {
    en: {
      html_lang: "en",
      skip_link: "Skip to main content",
      nav_home: "Home",
      nav_docs: "Docs",
      nav_architecture: "Architecture",
      nav_simulator: "Simulator",
      nav_security: "Security",
      footer_brand: "Monknux OS • MIT-licensed tooling • Built on Debian 13 Stable",
      footer_privacy: "Privacy",
      page_title: "Hardening rules — Monknux OS",
      eyebrow: "ANSSI and STIG",
      title: "Hardening rules, one by one",
      subtitle: "What we decided for each rule in the ANSSI BP-028 v2.0 guide and the Ubuntu 24.04 STIG (V1R7), and what is ready.",
      notice: "<strong>This is not a compliance result.</strong> “Implemented” means that <a href=\"docs.html#opt-harden\"><code>monknux-harden</code></a> <code>0.3</code> checks the rule, not that your server meets it: run the report to find out. Twelve more rules of the Reinforced level are only partly covered, and appear as planned. Decisions may change after testing.",
      st_total: "Rules reviewed",
      st_follow: "We follow or plan to",
      st_implemented: "Implemented",
      "st_not-adopted": "Not adopted",
      dec_title: "What each decision means",
      lv_note: "Basic, Reinforced, and Maximum are Monknux OS levels. They do not match the ANSSI levels or the STIG categories.",
      d_basic: "Basic",
      x_basic: "Checked without changing anything.",
      d_reinforced: "Reinforced",
      x_reinforced: "Applied from this level up; recommended for most servers.",
      d_maximum: "Maximum",
      x_maximum: "Applied only at this level; may break compatibility.",
      d_report: "Report only",
      x_report: "Shown in the report; you decide what to do.",
      d_alternative: "Alternative",
      x_alternative: "Handled in a different way.",
      "d_not-applicable": "Not applicable",
      "x_not-applicable": "Concerns something Monknux OS does not have or use.",
      "d_not-adopted": "Not adopted",
      "x_not-adopted": "Left out on purpose, for the reason shown.",
      col_decision: "Decision",
      col_meaning: "Meaning",
      col_total: "Total",
      list_title: "Rules",
      f_search: "Search",
      f_source: "Guide",
      f_level: "Guide level",
      o_all: "All",
      o_all_m: "All",
      o_all_g: "Both",
      o_follow: "Rules we follow or plan to",
      count: "Showing {n} of {t} rules",
      empty: "No rule matches these filters.",
      error: "The rules could not be loaded. Reload the page to try again.",
      col_rule: "Rule",
      col_reason: "How or why",
      col_status: "Status",
      s_planned: "Planned",
      s_implemented: "Implemented",
      s_verified: "Verified",
      l_minimal: "Minimal",
      l_intermediary: "Intermediary",
      l_enhanced: "Enhanced",
      l_high: "High",
      src_title: "Sources",
      src_body: "Rule titles are kept in English. ANSSI titles come from <a href=\"https://github.com/ComplianceAsCode/content\" target=\"_blank\" rel=\"noopener noreferrer\">ComplianceAsCode</a> (<a href=\"https://github.com/monkeyweb-orion/monknux-distro/blob/main/THIRD-PARTY-LICENSES.md\" target=\"_blank\" rel=\"noopener noreferrer\">license</a>); STIG titles are DISA’s. For the full text, see <a href=\"https://messervices.cyber.gouv.fr/guides/en-configuration-recommendations-gnulinux-system\" target=\"_blank\" rel=\"noopener noreferrer\">ANSSI BP-028</a> and the Ubuntu 24.04 <a href=\"https://ncp.nist.gov/checklist/1274\" target=\"_blank\" rel=\"noopener noreferrer\">STIG</a>. Neither ANSSI nor DISA endorses Monknux OS.",
      src_data: "<a href=\"hardening-rules.json\">Download the data (JSON)</a>",
    },
    pt: {
      html_lang: "pt-BR",
      skip_link: "Pular para o conteúdo principal",
      nav_home: "Início",
      nav_docs: "Docs",
      nav_architecture: "Arquitetura",
      nav_simulator: "Simulador",
      nav_security: "Segurança",
      footer_brand: "Monknux OS • Ferramentas sob MIT • Baseado no Debian 13 Stable",
      footer_privacy: "Privacidade",
      page_title: "Regras de endurecimento — Monknux OS",
      eyebrow: "ANSSI e STIG",
      title: "Regras de endurecimento, uma a uma",
      subtitle: "O que decidimos sobre cada regra do guia ANSSI BP-028 v2.0 e do STIG do Ubuntu 24.04 (V1R7), e o que já está pronto.",
      notice: "<strong>Isto não é um resultado de conformidade.</strong> “Implementada” quer dizer que o <a href=\"docs.html#opt-harden\"><code>monknux-harden</code></a> <code>0.3</code> verifica a regra, não que o seu servidor a cumpre: rode o relatório para saber. Outras doze regras do nível Reforçado são cobertas só em parte e aparecem como planejadas. As decisões podem mudar depois dos testes.",
      st_total: "Regras avaliadas",
      st_follow: "Seguimos ou pretendemos seguir",
      st_implemented: "Implementadas",
      "st_not-adopted": "Não adotadas",
      dec_title: "O que cada decisão significa",
      lv_note: "Básico, Reforçado e Máximo são níveis do Monknux OS. Eles não equivalem aos níveis do ANSSI nem às categorias do STIG.",
      d_basic: "Básico",
      x_basic: "Verificada sem mudar nada.",
      d_reinforced: "Reforçado",
      x_reinforced: "Aplicada a partir deste nível; recomendado para a maioria dos servidores.",
      d_maximum: "Máximo",
      x_maximum: "Aplicada só neste nível; pode quebrar compatibilidade.",
      d_report: "Só relatar",
      x_report: "Aparece no relatório; você decide o que fazer.",
      d_alternative: "Alternativa",
      x_alternative: "Resolvida de outra forma.",
      "d_not-applicable": "Não se aplica",
      "x_not-applicable": "Trata de algo que o Monknux OS não tem ou não usa.",
      "d_not-adopted": "Não adotada",
      "x_not-adopted": "Fica de fora de propósito, pelo motivo indicado.",
      col_decision: "Decisão",
      col_meaning: "Significado",
      col_total: "Total",
      list_title: "Regras",
      f_search: "Buscar",
      f_source: "Guia",
      f_level: "Nível no guia",
      o_all: "Todas",
      o_all_m: "Todos",
      o_all_g: "Os dois",
      o_follow: "Que seguimos ou pretendemos seguir",
      count: "Mostrando {n} de {t} regras",
      empty: "Nenhuma regra corresponde a esses filtros.",
      error: "Não foi possível carregar as regras. Recarregue a página para tentar de novo.",
      col_rule: "Regra",
      col_reason: "Como ou por quê",
      col_status: "Situação",
      s_planned: "Planejada",
      s_implemented: "Implementada",
      s_verified: "Verificada",
      l_minimal: "Mínimo",
      l_intermediary: "Intermediário",
      l_enhanced: "Avançado",
      l_high: "Alto",
      src_title: "Fontes",
      src_body: "Os títulos das regras ficam em inglês. Os do ANSSI vêm do <a href=\"https://github.com/ComplianceAsCode/content\" target=\"_blank\" rel=\"noopener noreferrer\">ComplianceAsCode</a> (<a href=\"https://github.com/monkeyweb-orion/monknux-distro/blob/main/THIRD-PARTY-LICENSES.md\" target=\"_blank\" rel=\"noopener noreferrer\">licença</a>); os do STIG são da DISA. Para o texto completo, consulte o <a href=\"https://messervices.cyber.gouv.fr/guides/en-configuration-recommendations-gnulinux-system\" target=\"_blank\" rel=\"noopener noreferrer\">ANSSI BP-028</a> e o <a href=\"https://ncp.nist.gov/checklist/1274\" target=\"_blank\" rel=\"noopener noreferrer\">STIG</a> do Ubuntu 24.04. Nem a ANSSI nem a DISA endossam o Monknux OS.",
      src_data: "<a href=\"hardening-rules.json\">Baixar os dados (JSON)</a>",
    },
    es: {
      html_lang: "es",
      skip_link: "Saltar al contenido principal",
      nav_home: "Inicio",
      nav_docs: "Docs",
      nav_architecture: "Arquitectura",
      nav_simulator: "Simulador",
      nav_security: "Seguridad",
      footer_brand: "Monknux OS • Herramientas bajo MIT • Basado en Debian 13 Stable",
      footer_privacy: "Privacidad",
      page_title: "Reglas de endurecimiento — Monknux OS",
      eyebrow: "ANSSI y STIG",
      title: "Reglas de endurecimiento, una por una",
      subtitle: "Qué decidimos sobre cada regla de la guía ANSSI BP-028 v2.0 y del STIG de Ubuntu 24.04 (V1R7), y qué está listo.",
      notice: "<strong>Esto no es un resultado de conformidad.</strong> “Implementada” significa que <a href=\"docs.html#opt-harden\"><code>monknux-harden</code></a> <code>0.3</code> comprueba la regla, no que tu servidor la cumpla: ejecuta el informe para saberlo. Otras doce reglas del nivel Reforzado solo se cubren en parte y aparecen como planificadas. Las decisiones pueden cambiar tras las pruebas.",
      st_total: "Reglas evaluadas",
      st_follow: "Seguimos o queremos seguir",
      st_implemented: "Implementadas",
      "st_not-adopted": "No adoptadas",
      dec_title: "Qué significa cada decisión",
      lv_note: "Básico, Reforzado y Máximo son niveles de Monknux OS. No equivalen a los niveles de ANSSI ni a las categorías del STIG.",
      d_basic: "Básico",
      x_basic: "Se comprueba sin cambiar nada.",
      d_reinforced: "Reforzado",
      x_reinforced: "Se aplica desde este nivel; recomendado para la mayoría de los servidores.",
      d_maximum: "Máximo",
      x_maximum: "Se aplica solo en este nivel; puede romper la compatibilidad.",
      d_report: "Solo informar",
      x_report: "Aparece en el informe; tú decides qué hacer.",
      d_alternative: "Alternativa",
      x_alternative: "Se resuelve de otra manera.",
      "d_not-applicable": "No aplicable",
      "x_not-applicable": "Trata de algo que Monknux OS no tiene o no usa.",
      "d_not-adopted": "No adoptada",
      "x_not-adopted": "Se excluye a propósito, por el motivo indicado.",
      col_decision: "Decisión",
      col_meaning: "Significado",
      col_total: "Total",
      list_title: "Reglas",
      f_search: "Buscar",
      f_source: "Guía",
      f_level: "Nivel en la guía",
      o_all: "Todas",
      o_all_m: "Todos",
      o_all_g: "Ambas",
      o_follow: "Que seguimos o queremos seguir",
      count: "Mostrando {n} de {t} reglas",
      empty: "Ninguna regla coincide con estos filtros.",
      error: "No se pudieron cargar las reglas. Recarga la página para intentarlo de nuevo.",
      col_rule: "Regla",
      col_reason: "Cómo o por qué",
      col_status: "Estado",
      s_planned: "Planificada",
      s_implemented: "Implementada",
      s_verified: "Verificada",
      l_minimal: "Mínimo",
      l_intermediary: "Intermedio",
      l_enhanced: "Avanzado",
      l_high: "Alto",
      src_title: "Fuentes",
      src_body: "Los títulos de las reglas se mantienen en inglés. Los de ANSSI provienen de <a href=\"https://github.com/ComplianceAsCode/content\" target=\"_blank\" rel=\"noopener noreferrer\">ComplianceAsCode</a> (<a href=\"https://github.com/monkeyweb-orion/monknux-distro/blob/main/THIRD-PARTY-LICENSES.md\" target=\"_blank\" rel=\"noopener noreferrer\">licencia</a>); los del STIG son de DISA. Para el texto completo, consulta <a href=\"https://messervices.cyber.gouv.fr/guides/en-configuration-recommendations-gnulinux-system\" target=\"_blank\" rel=\"noopener noreferrer\">ANSSI BP-028</a> y el <a href=\"https://ncp.nist.gov/checklist/1274\" target=\"_blank\" rel=\"noopener noreferrer\">STIG</a> de Ubuntu 24.04. Ni ANSSI ni DISA avalan Monknux OS.",
      src_data: "<a href=\"hardening-rules.json\">Descargar los datos (JSON)</a>",
    },
    fr: {
      html_lang: "fr",
      skip_link: "Aller au contenu principal",
      nav_home: "Accueil",
      nav_docs: "Docs",
      nav_architecture: "Architecture",
      nav_simulator: "Simulateur",
      nav_security: "Sécurité",
      footer_brand: "Monknux OS • Outils sous licence MIT • Basé sur Debian 13 Stable",
      footer_privacy: "Confidentialité",
      page_title: "Règles de durcissement — Monknux OS",
      eyebrow: "ANSSI et STIG",
      title: "Règles de durcissement, une par une",
      subtitle: "Ce que nous avons décidé pour chaque règle du guide ANSSI BP-028 v2.0 et du STIG pour Ubuntu 24.04 (V1R7), et ce qui est prêt.",
      notice: "<strong>Ceci n’est pas un résultat de conformité.</strong> « Mise en œuvre » signifie que <a href=\"docs.html#opt-harden\"><code>monknux-harden</code></a> <code>0.3</code> vérifie la règle, pas que votre serveur la respecte : lancez le rapport pour le savoir. Douze autres règles du niveau Renforcé ne sont couvertes qu’en partie et apparaissent comme prévues. Les décisions peuvent changer après les tests.",
      st_total: "Règles évaluées",
      st_follow: "Suivies ou prévues",
      st_implemented: "Mises en œuvre",
      "st_not-adopted": "Non adoptées",
      dec_title: "Ce que signifie chaque décision",
      lv_note: "Basique, Renforcé et Maximal sont des niveaux de Monknux OS. Ils ne correspondent ni aux niveaux de l’ANSSI ni aux catégories du STIG.",
      d_basic: "Basique",
      x_basic: "Vérifiée sans rien modifier.",
      d_reinforced: "Renforcé",
      x_reinforced: "Appliquée à partir de ce niveau ; recommandé pour la plupart des serveurs.",
      d_maximum: "Maximal",
      x_maximum: "Appliquée seulement à ce niveau ; peut nuire à la compatibilité.",
      d_report: "Signaler seulement",
      x_report: "Indiquée dans le rapport ; à vous de décider.",
      d_alternative: "Alternative",
      x_alternative: "Traitée d’une autre manière.",
      "d_not-applicable": "Sans objet",
      "x_not-applicable": "Concerne un élément que Monknux OS n’a pas ou n’utilise pas.",
      "d_not-adopted": "Non adoptée",
      "x_not-adopted": "Écartée volontairement, pour la raison indiquée.",
      col_decision: "Décision",
      col_meaning: "Signification",
      col_total: "Total",
      list_title: "Règles",
      f_search: "Rechercher",
      f_source: "Guide",
      f_level: "Niveau du guide",
      o_all: "Toutes",
      o_all_m: "Tous",
      o_all_g: "Les deux",
      o_follow: "Que nous suivons ou prévoyons de suivre",
      count: "{n} règles affichées sur {t}",
      empty: "Aucune règle ne correspond à ces filtres.",
      error: "Impossible de charger les règles. Rechargez la page pour réessayer.",
      col_rule: "Règle",
      col_reason: "Comment ou pourquoi",
      col_status: "État",
      s_planned: "Prévue",
      s_implemented: "Mise en œuvre",
      s_verified: "Vérifiée",
      l_minimal: "Minimal",
      l_intermediary: "Intermédiaire",
      l_enhanced: "Renforcé",
      l_high: "Élevé",
      src_title: "Sources",
      src_body: "Les titres des règles restent en anglais. Ceux de l’ANSSI proviennent de <a href=\"https://github.com/ComplianceAsCode/content\" target=\"_blank\" rel=\"noopener noreferrer\">ComplianceAsCode</a> (<a href=\"https://github.com/monkeyweb-orion/monknux-distro/blob/main/THIRD-PARTY-LICENSES.md\" target=\"_blank\" rel=\"noopener noreferrer\">licence</a>) ; ceux du STIG sont de la DISA. Pour le texte complet, consultez <a href=\"https://messervices.cyber.gouv.fr/guides/en-configuration-recommendations-gnulinux-system\" target=\"_blank\" rel=\"noopener noreferrer\">ANSSI BP-028</a> et le <a href=\"https://ncp.nist.gov/checklist/1274\" target=\"_blank\" rel=\"noopener noreferrer\">STIG</a> pour Ubuntu 24.04. Ni l’ANSSI ni la DISA n’approuvent Monknux OS.",
      src_data: "<a href=\"hardening-rules.json\">Télécharger les données (JSON)</a>",
    },
  };

  const FOLLOW = ["basic", "reinforced", "maximum"];
  const DECISION_ICONS = {
    basic: "file-check",
    reinforced: "shield-check",
    maximum: "lock",
    report: "activity",
    alternative: "refresh",
    "not-applicable": "circle-minus",
    "not-adopted": "circle-x",
  };
  const STATUS_ICONS = { planned: "history", implemented: "check-circle", verified: "shield-check" };
  const $ = (id) => document.getElementById(id);
  const langButtons = Array.from(document.querySelectorAll(".lang-btn"));
  const params = new URLSearchParams(window.location.search);
  const filters = { q: $("rules-q"), decision: $("rules-decision"), source: $("rules-source"), level: $("rules-level") };
  let lang = "en";
  let data = null;
  let failed = false;

  const levelLabel = (rule) =>
    rule.source === "anssi" ? `ANSSI · ${DICT[lang][`l_${rule.level}`]}` : `STIG · ${rule.level}`;

  const cell = (tag, label, ...children) => {
    const el = document.createElement(tag);
    if (label) el.dataset.label = label;
    el.append(...children);
    return el;
  };

  const render = () => {
    const t = DICT[lang];
    if (failed) $("rules-count").textContent = t.error;
    if (!data) return;

    const words = filters.q.value.trim().toLowerCase().split(/\s+/).filter(Boolean);
    const rows = data.rules.filter((rule) => {
      const decision = filters.decision.value;
      if (decision === "follow" ? !FOLLOW.includes(rule.decision) : decision && rule.decision !== decision) return false;
      if (filters.source.value && rule.source !== filters.source.value) return false;
      if (filters.level.value && rule.level !== filters.level.value) return false;
      const text = `${rule.id} ${rule.title} ${data.reasons[rule.reason][lang]}`.toLowerCase();
      return words.every((word) => text.includes(word));
    });

    $("rules-body").replaceChildren(
      ...rows.map((rule) => {
        const id = document.createElement("code");
        id.textContent = rule.id;
        const title = document.createElement("span");
        title.lang = "en";
        title.textContent = rule.title;
        const badge = document.createElement("span");
        badge.className = `rule-badge rule-badge--${rule.decision} icon-start i-${DECISION_ICONS[rule.decision]}`;
        badge.textContent = t[`d_${rule.decision}`];
        const status = document.createElement("span");
        if (rule.status) status.className = `rule-status rule-status--${rule.status} icon-start i-${STATUS_ICONS[rule.status]}`;
        status.textContent = rule.status ? t[`s_${rule.status}`] : "–";
        const head = cell("th", "", id, title);
        head.scope = "row";
        const tr = document.createElement("tr");
        tr.append(
          head,
          cell("td", t.f_level, levelLabel(rule)),
          cell("td", t.col_decision, badge),
          cell("td", t.col_reason, data.reasons[rule.reason][lang]),
          cell("td", t.col_status, status),
        );
        return tr;
      }),
    );
    $("rules-wrap").hidden = rows.length === 0;
    $("rules-count").textContent = rows.length
      ? t.count.replace("{n}", rows.length).replace("{t}", data.rules.length)
      : t.empty;
  };

  const applyLanguage = (next, persist) => {
    lang = SUPPORTED_LANGS.includes(next) ? next : "en";
    const t = DICT[lang];
    document.documentElement.lang = t.html_lang;
    document.title = t.page_title;
    for (const btn of langButtons) {
      const active = btn.dataset.lang === lang;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-pressed", String(active));
    }
    for (const el of document.querySelectorAll("[data-sec-i18n]")) el.textContent = t[el.dataset.secI18n];
    for (const el of document.querySelectorAll("[data-sec-i18n-html]")) el.innerHTML = t[el.dataset.secI18nHtml];
    render();
    if (persist) {
      try {
        window.localStorage.setItem(STORAGE_KEY, lang);
      } catch {
        // Storage unavailable in private mode.
      }
    }
  };

  // Filters can be linked to, e.g. ?decision=not-adopted&source=stig
  for (const [name, el] of Object.entries(filters)) {
    const value = params.get(name);
    if (value !== null && (name === "q" || Array.from(el.options).some((o) => o.value === value))) el.value = value;
    el.addEventListener("input", render);
  }
  $("rules-filters").addEventListener("submit", (event) => event.preventDefault());

  let saved = "";
  try {
    saved = window.localStorage.getItem(STORAGE_KEY) || "";
  } catch {
    saved = "";
  }
  const requested = (params.get("lang") || "").toLowerCase();
  applyLanguage(SUPPORTED_LANGS.includes(requested) ? requested : saved.toLowerCase(), false);
  for (const btn of langButtons) btn.addEventListener("click", () => applyLanguage(btn.dataset.lang, true));

  fetch("hardening-rules.json")
    .then((res) => (res.ok ? res.json() : Promise.reject(new Error(`HTTP ${res.status}`))))
    .then((json) => {
      data = json;
      const total = (test) => data.rules.filter(test).length;
      $("stat-total").textContent = data.rules.length;
      $("stat-follow").textContent = total((rule) => FOLLOW.includes(rule.decision));
      $("stat-implemented").textContent = total((rule) => rule.status === "implemented");
      $("stat-not-adopted").textContent = total((rule) => rule.decision === "not-adopted");
      render();
    })
    .catch(() => {
      failed = true;
      render();
    });
})();
