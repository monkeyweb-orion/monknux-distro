(() => {
  const SUPPORTED_LANGS = ["en", "es", "pt", "fr"];
  const STORAGE_KEY = "monknux_lang";
  const RELEASE_VERSION = "0.3.0";
  const RELEASE_BASE_URL = `https://github.com/monkeyweb-orion/monknux-distro/releases/download/v${RELEASE_VERSION}`;
  const dictMap = window.MONKNUX_I18N || {};

  let currentLang = "en";
  let currentArch = "x86_64";

  const statusEl = document.getElementById("copy-status");
  const langButtons = Array.from(document.querySelectorAll(".lang-btn"));
  const archButtons = Array.from(document.querySelectorAll(".arch-btn"));
  const isoBadge = document.getElementById("iso-badge");
  const isoFilename = document.getElementById("iso-filename");
  const isoDesc = document.getElementById("iso-desc");
  const isoLink = document.getElementById("iso-download-link");
  const vpsFiles = Array.from(document.querySelectorAll(".vps-file"));
  const vpsLinks = Array.from(document.querySelectorAll(".vps-download-link"));
  const vpsSecurePlat = document.querySelector('[data-flavor-plat="secure"]');

  const getDict = () => dictMap[currentLang] || dictMap.en || {};

  const renderArchDownloads = () => {
    const dict = getDict();
    const archInfo = dict.arch && dict.arch[currentArch];
    if (archInfo) {
      if (isoBadge) isoBadge.textContent = archInfo.badge;
      if (isoFilename) isoFilename.textContent = archInfo.iso;
      if (isoDesc) isoDesc.textContent = archInfo.desc;
      if (isoLink) {
        isoLink.textContent = archInfo.cta;
        isoLink.setAttribute("href", `${RELEASE_BASE_URL}/${archInfo.iso}`);
      }
      if (vpsSecurePlat && archInfo.vps_secure_plat) {
        vpsSecurePlat.textContent = archInfo.vps_secure_plat;
      }
    }
    for (const el of vpsFiles) {
      const flavor = el.getAttribute("data-flavor");
      if (flavor) {
        el.textContent = `monknux-os-${RELEASE_VERSION}-vps-${flavor}-${currentArch}.qcow2`;
      }
    }
    for (const link of vpsLinks) {
      const flavor = link.getAttribute("data-flavor");
      if (flavor) {
        const filename = `monknux-os-${RELEASE_VERSION}-vps-${flavor}-${currentArch}.qcow2`;
        link.setAttribute("href", `${RELEASE_BASE_URL}/${filename}`);
        const label = (dict.tbl_download_aria || "Download {file}").replace("{file}", filename);
        link.setAttribute("aria-label", label);
        link.setAttribute("title", label);
      }
    }
  };

  const applyLanguage = (lang, persist) => {
    const normalized = SUPPORTED_LANGS.includes(lang) ? lang : "en";
    const dict = dictMap[normalized];
    if (!dict) return;

    currentLang = normalized;
    document.documentElement.lang = dict.html_lang || normalized;
    if (dict.page_title) {
      document.title = dict.page_title;
    }

    for (const btn of langButtons) {
      const active = btn.getAttribute("data-lang") === normalized;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-pressed", String(active));
    }

    for (const el of document.querySelectorAll("[data-i18n]")) {
      const key = el.getAttribute("data-i18n");
      if (key && typeof dict[key] === "string") {
        el.textContent = dict[key];
      }
    }

    for (const el of document.querySelectorAll("[data-i18n-html]")) {
      const key = el.getAttribute("data-i18n-html");
      if (key && typeof dict[key] === "string") {
        el.innerHTML = dict[key];
      }
    }

    renderArchDownloads();

    if (persist) {
      try {
        window.localStorage.setItem(STORAGE_KEY, normalized);
      } catch {
        // Storage unavailable in private mode.
      }
    }
  };

  // Determine initial language: ?lang= param -> saved preference -> English default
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

  // Interactive terminal tabs
  const tabs = Array.from(document.querySelectorAll('[role="tab"]'));
  const activateTab = (target) => {
    for (const tab of tabs) {
      const selected = tab === target;
      tab.setAttribute("aria-selected", String(selected));
      tab.tabIndex = selected ? 0 : -1;
      tab.classList.toggle("is-active", selected);
      const panelId = tab.getAttribute("aria-controls");
      const panel = panelId ? document.getElementById(panelId) : null;
      if (panel) {
        panel.hidden = !selected;
      }
    }
  };

  tabs.forEach((tab, index) => {
    tab.addEventListener("click", () => activateTab(tab));
    tab.addEventListener("keydown", (event) => {
      if (event.key !== "ArrowRight" && event.key !== "ArrowLeft") return;
      event.preventDefault();
      const delta = event.key === "ArrowRight" ? 1 : -1;
      const next = tabs[(index + delta + tabs.length) % tabs.length];
      activateTab(next);
      next.focus();
    });
  });

  // Architecture download switcher
  for (const btn of archButtons) {
    btn.addEventListener("click", () => {
      const arch = btn.getAttribute("data-arch");
      if (!arch || (arch !== "x86_64" && arch !== "aarch64")) return;
      currentArch = arch;

      for (const other of archButtons) {
        const active = other === btn;
        other.classList.toggle("is-active", active);
        other.setAttribute("aria-pressed", String(active));
      }

      renderArchDownloads();

      const dict = getDict();
      if (statusEl && dict.arch_switched_live) {
        statusEl.textContent = dict.arch_switched_live.replace("{arch}", arch);
      }
    });
  }

  // Copy buttons
  const copyButtons = document.querySelectorAll(".copy-btn");
  for (const btn of copyButtons) {
    btn.addEventListener("click", async () => {
      const text = btn.getAttribute("data-copy") || "";
      if (!text || !navigator.clipboard) return;
      try {
        await navigator.clipboard.writeText(text);
        const dict = getDict();
        btn.classList.add("is-copied");
        btn.textContent = dict.btn_copied || "Copied";
        if (statusEl) statusEl.textContent = dict.copied_live || "Command copied to clipboard.";
        window.setTimeout(() => {
          btn.classList.remove("is-copied");
          btn.textContent = getDict().btn_copy || "Copy";
          if (statusEl) statusEl.textContent = "";
        }, 1800);
      } catch {
        // Clipboard permission denied or unavailable.
      }
    });
  }
})();
