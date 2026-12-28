(() => {
  const SUPPORTED_LANGS = ["en", "es", "pt", "fr"];
  const STORAGE_KEY = "monknux_lang";
  const dictMap = window.MONKNUX_DOCS_I18N || {};

  let currentLang = "en";
  let currentQuery = "";
  let activeGuideId = "";

  const statusEl = document.getElementById("docs-live-status");
  const langButtons = Array.from(document.querySelectorAll(".lang-btn"));
  const langNoticeEl = document.getElementById("docs-lang-notice");
  const langNoticeTextEl = document.getElementById("docs-lang-notice-text");
  const mobileCurrentEl = document.getElementById("docs-mobile-current");
  const printBtn = document.getElementById("docs-print-btn");
  const docsRefEl = document.getElementById("docs-reference");

  // Capture canonical English HTML for every [data-doc-t] element once on load
  const docNodes = Array.from(document.querySelectorAll("[data-doc-t]"));
  const canonicalEn = new Map();
  for (const el of docNodes) {
    const key = el.getAttribute("data-doc-t");
    if (key) {
      canonicalEn.set(key, el.innerHTML);
    }
  }

  const pendingBundleLoads = new Map();

  const loadContentBundle = (lang) => {
    if (lang === "en") return Promise.resolve(canonicalEn);
    if (window.MONKNUX_DOCS_CONTENT && window.MONKNUX_DOCS_CONTENT[lang]) {
      return Promise.resolve(window.MONKNUX_DOCS_CONTENT[lang]);
    }
    if (pendingBundleLoads.has(lang)) {
      return pendingBundleLoads.get(lang);
    }
    const promise = new Promise((resolve) => {
      const script = document.createElement("script");
      script.src = `docs-content-${lang}.js`;
      script.async = true;
      script.onload = () => {
        resolve((window.MONKNUX_DOCS_CONTENT && window.MONKNUX_DOCS_CONTENT[lang]) || null);
      };
      script.onerror = () => resolve(null);
      document.head.appendChild(script);
    });
    pendingBundleLoads.set(lang, promise);
    return promise;
  };

  const getDict = () => dictMap[currentLang] || dictMap.en || {};

  const announce = (message) => {
    if (!statusEl) return;
    statusEl.textContent = "";
    window.requestAnimationFrame(() => {
      statusEl.textContent = message;
    });
  };

  /* ---------------------------------------------------------------
   * 1. Mobile Navigation Drawer (native <dialog>)
   * ------------------------------------------------------------- */
  const drawer = document.getElementById("docs-drawer");
  const drawerOpenBtn = document.getElementById("docs-drawer-open");
  const drawerCloseBtn = document.getElementById("docs-drawer-close");
  const drawerSheet = drawer ? drawer.querySelector(".docs-drawer-sheet") : null;
  const drawerNavSlot = document.getElementById("docs-drawer-nav-slot");
  const desktopSidebarNav = document.getElementById("docs-sidebar-nav");

  const openDrawer = () => {
    if (!drawer || drawer.open) return;
    drawer.showModal();
    if (drawerOpenBtn) drawerOpenBtn.setAttribute("aria-expanded", "true");
  };

  const closeDrawer = () => {
    if (!drawer || !drawer.open) return;
    drawer.close();
  };

  // Clone sidebar nav into the mobile drawer so markup stays single-source
  if (drawerNavSlot && desktopSidebarNav) {
    const clonedNav = desktopSidebarNav.cloneNode(true);
    clonedNav.removeAttribute("id");
    clonedNav.setAttribute("aria-label", "Documentation contents (mobile)");
    drawerNavSlot.appendChild(clonedNav);

    clonedNav.addEventListener("click", (event) => {
      const link = event.target.closest("a");
      if (link && drawer && drawer.open) {
        closeDrawer();
      }
    });
  }

  if (drawer) {
    drawer.addEventListener("close", () => {
      if (drawerOpenBtn) drawerOpenBtn.setAttribute("aria-expanded", "false");
    });

    drawer.addEventListener("click", (event) => {
      if (drawerSheet && !drawerSheet.contains(event.target)) {
        closeDrawer();
      }
    });
  }

  if (drawerOpenBtn) drawerOpenBtn.addEventListener("click", openDrawer);
  if (drawerCloseBtn) drawerCloseBtn.addEventListener("click", closeDrawer);

  /* ---------------------------------------------------------------
   * 2. Instant Documentation Search / Filter
   * ------------------------------------------------------------- */
  const searchInputs = Array.from(document.querySelectorAll(".docs-search-input"));
  const searchClearBtns = Array.from(document.querySelectorAll(".docs-search-clear"));
  const searchKbdHints = Array.from(document.querySelectorAll(".docs-search-kbd"));
  const searchMetaEls = Array.from(document.querySelectorAll(".docs-search-meta"));
  const searchEmptyEl = document.getElementById("docs-search-empty");
  const searchResetBtn = document.getElementById("docs-search-reset");
  const indexSection = document.getElementById("overview");
  const guides = Array.from(document.querySelectorAll(".doc-guide"));
  const sections = Array.from(document.querySelectorAll(".doc-section"));

  const sectionTextMap = new Map();
  const rebuildSearchIndex = () => {
    sectionTextMap.clear();
    for (const sec of sections) {
      const guideTitle =
        sec.closest(".doc-guide")?.querySelector(".doc-guide-header h2")?.textContent || "";
      sectionTextMap.set(sec, `${guideTitle} ${sec.textContent || ""}`.toLowerCase());
    }
  };
  rebuildSearchIndex();

  let searchAnnounceTimer = null;

  const applySearch = (rawValue, shouldAnnounce = true) => {
    const query = (rawValue || "").trim();
    currentQuery = query;
    const normalized = query.toLowerCase();
    const tokens = normalized ? normalized.split(/\s+/).filter(Boolean) : [];

    for (const input of searchInputs) {
      if (input.value !== rawValue) input.value = rawValue;
    }
    for (const btn of searchClearBtns) {
      btn.hidden = !query;
    }
    for (const kbd of searchKbdHints) {
      kbd.hidden = Boolean(query);
    }

    if (tokens.length === 0) {
      if (indexSection) indexSection.hidden = false;
      for (const guide of guides) guide.removeAttribute("data-search-hidden");
      for (const sec of sections) {
        sec.removeAttribute("data-search-hidden");
        sec.classList.remove("doc-search-hit");
      }
      if (searchEmptyEl) searchEmptyEl.hidden = true;
      for (const meta of searchMetaEls) meta.textContent = "";
      return;
    }

    if (indexSection) indexSection.hidden = true;

    let matchCount = 0;
    for (const guide of guides) {
      const guideSections = Array.from(guide.querySelectorAll(".doc-section"));
      let guideHasMatch = false;

      for (const sec of guideSections) {
        const haystack = sectionTextMap.get(sec) || "";
        const matched = tokens.every((tok) => haystack.includes(tok));
        sec.setAttribute("data-search-hidden", matched ? "false" : "true");
        sec.classList.toggle("doc-search-hit", matched);
        if (matched) {
          guideHasMatch = true;
          matchCount += 1;
        }
      }

      guide.setAttribute("data-search-hidden", guideHasMatch ? "false" : "true");
    }

    if (searchEmptyEl) searchEmptyEl.hidden = matchCount > 0;

    const dict = getDict();
    const template = dict.search_results_count || '{count} section(s) matching "{query}"';
    const msg = template.replace("{count}", String(matchCount)).replace("{query}", query);

    for (const meta of searchMetaEls) {
      meta.textContent = msg;
    }

    if (shouldAnnounce) {
      window.clearTimeout(searchAnnounceTimer);
      searchAnnounceTimer = window.setTimeout(() => announce(msg), 320);
    }
  };

  for (const input of searchInputs) {
    input.addEventListener("input", () => applySearch(input.value, true));
    input.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && input.value) {
        event.preventDefault();
        applySearch("", true);
      }
    });
  }

  for (const btn of searchClearBtns) {
    btn.addEventListener("click", () => {
      applySearch("", true);
      const visibleInput = searchInputs.find((el) => el.offsetParent !== null);
      if (visibleInput) visibleInput.focus();
    });
  }

  if (searchResetBtn) {
    searchResetBtn.addEventListener("click", () => {
      applySearch("", true);
      const visibleInput = searchInputs.find((el) => el.offsetParent !== null);
      if (visibleInput) visibleInput.focus();
    });
  }

  document.addEventListener("keydown", (event) => {
    if (event.key !== "/" || event.ctrlKey || event.metaKey || event.altKey) return;
    const tag = (document.activeElement?.tagName || "").toLowerCase();
    if (tag === "input" || tag === "textarea" || document.activeElement?.isContentEditable) return;
    const visibleInput = searchInputs.find((el) => el.offsetParent !== null);
    if (visibleInput) {
      event.preventDefault();
      visibleInput.focus();
      visibleInput.select();
    }
  });

  /* ---------------------------------------------------------------
   * 3. Dynamic "On This Page" TOC + Scrollspy
   * ------------------------------------------------------------- */
  const tocListEl = document.getElementById("docs-toc-list");
  const sidebarLinks = Array.from(document.querySelectorAll(".docs-sidebar-nav a[href^='#']"));
  const trackableTargets = [
    ...(indexSection ? [indexSection] : []),
    ...guides,
    ...sections,
  ];

  const rebuildRightToc = (guideEl, force = false) => {
    if (!tocListEl || !guideEl) return;
    const guideId = guideEl.id;
    if (!force && guideId === activeGuideId) return;
    activeGuideId = guideId;

    tocListEl.textContent = "";
    const subSections = Array.from(guideEl.querySelectorAll(".doc-section[id]"));

    if (subSections.length === 0) {
      const li = document.createElement("li");
      const a = document.createElement("a");
      a.href = `#${guideId}`;
      a.textContent =
        guideEl.querySelector("h1, h2")?.textContent?.replace(/#$/, "").trim() || guideId;
      li.appendChild(a);
      tocListEl.appendChild(li);
      return;
    }

    for (const sec of subSections) {
      const heading = sec.querySelector("h3");
      if (!heading) continue;
      const clone = heading.cloneNode(true);
      clone.querySelectorAll(".doc-anchor").forEach((el) => el.remove());
      const label = clone.textContent.trim();
      const li = document.createElement("li");
      const a = document.createElement("a");
      a.href = `#${sec.id}`;
      a.textContent = label;
      li.appendChild(a);
      tocListEl.appendChild(li);
    }
  };

  if (guides[0]) {
    rebuildRightToc(guides[0]);
  }

  const updateMobileCurrentLabel = (guideEl) => {
    if (!mobileCurrentEl) return;
    if (!guideEl) {
      mobileCurrentEl.textContent = getDict().nav_overview || "Overview";
      return;
    }
    const h2 = guideEl.querySelector(".doc-guide-header h2");
    if (h2) {
      const clone = h2.cloneNode(true);
      clone.querySelectorAll(".doc-anchor").forEach((el) => el.remove());
      mobileCurrentEl.textContent = clone.textContent.trim();
    }
  };

  const setActiveHeading = (targetId) => {
    if (!targetId) return;
    const targetEl = document.getElementById(targetId);
    const parentGuide = targetEl?.closest(".doc-guide");
    if (parentGuide) {
      rebuildRightToc(parentGuide);
    }

    const activeGuideHash = parentGuide ? `#${parentGuide.id}` : `#${targetId}`;
    const targetHash = `#${targetId}`;

    for (const link of sidebarLinks) {
      const href = link.getAttribute("href");
      const isDirect = href === targetHash;
      const isGuide = href === activeGuideHash;
      const active = isDirect || isGuide;
      link.classList.toggle("target-current", active);
      if (active) {
        link.setAttribute("aria-current", "location");
      } else {
        link.removeAttribute("aria-current");
      }
    }

    if (tocListEl) {
      for (const link of tocListEl.querySelectorAll("a")) {
        const active = link.getAttribute("href") === targetHash;
        link.classList.toggle("target-current", active);
        if (active) {
          link.setAttribute("aria-current", "location");
        } else {
          link.removeAttribute("aria-current");
        }
      }
    }

    updateMobileCurrentLabel(parentGuide);
  };

  /* ---------------------------------------------------------------
   * 4. Language switcher (synced with index.html, simulator.html & privacy.html)
   * ------------------------------------------------------------- */
  const applyDocContent = (lang, bundle) => {
    if (lang === "en" || !bundle) {
      for (const el of docNodes) {
        const key = el.getAttribute("data-doc-t");
        if (key && canonicalEn.has(key)) {
          el.innerHTML = canonicalEn.get(key);
        }
      }
      if (docsRefEl) docsRefEl.lang = "en";
    } else {
      for (const el of docNodes) {
        const key = el.getAttribute("data-doc-t");
        if (!key) continue;
        if (typeof bundle[key] === "string") {
          el.innerHTML = bundle[key];
        } else if (canonicalEn.has(key)) {
          el.innerHTML = canonicalEn.get(key);
        }
      }
      if (docsRefEl) docsRefEl.lang = getDict().html_lang || lang;
    }

    rebuildSearchIndex();
    const currentGuideEl =
      (activeGuideId && document.getElementById(activeGuideId)) || guides[0];
    if (currentGuideEl) {
      rebuildRightToc(currentGuideEl, true);
      updateMobileCurrentLabel(currentGuideEl);
    }
    if (currentQuery) {
      applySearch(currentQuery, false);
    }
  };

  let langRequestSeq = 0;

  const applyLanguage = (lang, persist) => {
    const normalized = SUPPORTED_LANGS.includes(lang) ? lang : "en";
    const dict = dictMap[normalized];
    if (!dict) return;

    currentLang = normalized;
    const reqId = ++langRequestSeq;

    document.documentElement.lang = dict.html_lang || normalized;
    if (dict.page_title) {
      document.title = dict.page_title;
    }

    for (const btn of langButtons) {
      const active = btn.getAttribute("data-lang") === normalized;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-pressed", String(active));
    }

    for (const el of document.querySelectorAll("[data-docs-i18n]")) {
      const key = el.getAttribute("data-docs-i18n");
      if (key && typeof dict[key] === "string") {
        el.textContent = dict[key];
      }
    }

    for (const el of document.querySelectorAll("[data-docs-i18n-html]")) {
      const key = el.getAttribute("data-docs-i18n-html");
      if (key && typeof dict[key] === "string") {
        el.innerHTML = dict[key];
      }
    }

    for (const el of document.querySelectorAll("[data-docs-i18n-placeholder]")) {
      const key = el.getAttribute("data-docs-i18n-placeholder");
      if (key && typeof dict[key] === "string") {
        el.setAttribute("placeholder", dict[key]);
      }
    }

    for (const el of document.querySelectorAll("[data-docs-i18n-aria-label]")) {
      const key = el.getAttribute("data-docs-i18n-aria-label");
      if (key && typeof dict[key] === "string") {
        el.setAttribute("aria-label", dict[key]);
      }
    }

    if (langNoticeEl && langNoticeTextEl) {
      const hasNotice = Boolean(dict.lang_notice);
      langNoticeEl.hidden = !hasNotice;
      langNoticeTextEl.textContent = dict.lang_notice || "";
    }

    loadContentBundle(normalized).then((bundle) => {
      if (reqId !== langRequestSeq) return;
      applyDocContent(normalized, bundle);
    });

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
      const lang = btn.getAttribute("data-lang") || "en";
      applyLanguage(lang, true);
    });
  }

  const supportsScrollTargetGroup =
    typeof CSS !== "undefined" &&
    typeof CSS.supports === "function" &&
    CSS.supports("scroll-target-group: auto");

  if (supportsScrollTargetGroup) {
    const syncNativeAria = () => {
      const activeLink =
        document.querySelector(".docs-toc-nav a:target-current") ||
        document.querySelector(".docs-sidebar-nav a:target-current");
      if (activeLink) {
        const href = activeLink.getAttribute("href") || "";
        if (href.startsWith("#")) {
          setActiveHeading(href.slice(1));
        }
      }
    };
    document.addEventListener("scrollend", syncNativeAria, { passive: true });
  }

  if ("IntersectionObserver" in window && trackableTargets.length > 0) {
    const observer = new IntersectionObserver(
      (entries) => {
        const visible = entries
          .filter((entry) => entry.isIntersecting)
          .sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top);
        if (visible.length > 0) {
          setActiveHeading(visible[0].target.id);
        }
      },
      { rootMargin: "-15% 0px -70% 0px", threshold: 0 },
    );

    for (const target of trackableTargets) {
      if (target.id) observer.observe(target);
    }
  }

  for (const link of sidebarLinks) {
    link.addEventListener("click", () => {
      const targetId = (link.getAttribute("href") || "").slice(1);
      const targetEl = targetId ? document.getElementById(targetId) : null;
      if (currentQuery && targetEl && targetEl.getAttribute("data-search-hidden") === "true") {
        applySearch("", false);
      }
    });
  }

  if (window.location.hash.length > 1) {
    setActiveHeading(window.location.hash.slice(1));
  }

  /* ---------------------------------------------------------------
   * 5. Copy-to-Clipboard for all Documentation Code Blocks
   * ------------------------------------------------------------- */
  for (const btn of document.querySelectorAll(".copy-btn")) {
    btn.addEventListener("click", async () => {
      const explicitCopy = btn.getAttribute("data-copy");
      const codeEl = btn.closest(".code-box")?.querySelector("pre code");
      const text = explicitCopy || (codeEl ? codeEl.textContent.trimEnd() : "");
      if (!text || !navigator.clipboard) return;

      try {
        await navigator.clipboard.writeText(text);
        const dict = getDict();
        btn.textContent = dict.btn_copied || "Copied";
        announce(dict.copied_live || "Code snippet copied to clipboard.");
        window.setTimeout(() => {
          btn.textContent = getDict().btn_copy || "Copy";
        }, 1800);
      } catch {
        // Clipboard permission denied or unavailable.
      }
    });
  }

  /* ---------------------------------------------------------------
   * 6. Print / Save PDF Button
   * ------------------------------------------------------------- */
  if (printBtn) {
    printBtn.addEventListener("click", () => {
      window.print();
    });
  }
})();
