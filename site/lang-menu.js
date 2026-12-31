(() => {
  "use strict";

  const LANG_NAMES = {
    en: "English",
    es: "Español",
    pt: "Português",
    fr: "Français",
  };

  function setupLangMenu(menu) {
    const trigger = menu.querySelector(".lang-trigger");
    const dropdown = menu.querySelector(".lang-dropdown");
    const currentEl = menu.querySelector("[data-lang-current]");
    const items = Array.from(menu.querySelectorAll(".lang-btn[data-lang]"));

    if (!trigger || !dropdown || !items.length) return;

    const isOpen = () => !dropdown.hidden;

    const positionDropdown = () => {
      dropdown.classList.remove("is-align-left");
      const rect = dropdown.getBoundingClientRect();
      if (rect.left < 8) {
        dropdown.classList.add("is-align-left");
      }
    };

    const syncFromActive = () => {
      const active =
        items.find((btn) => btn.classList.contains("is-active")) || items[0];
      const code = (active.dataset.lang || "en").toLowerCase();

      if (currentEl) {
        currentEl.textContent = code.toUpperCase();
      }
      const label = LANG_NAMES[code] || code.toUpperCase();
      trigger.title = label;
      trigger.setAttribute("aria-label", `Language: ${label}`);

      for (const btn of items) {
        const activeBtn = btn === active;
        btn.setAttribute("aria-checked", String(activeBtn));
      }
    };

    const openMenu = (focusTarget) => {
      if (isOpen()) return;
      // Close any other open language menus on the page
      for (const other of document.querySelectorAll("[data-lang-menu].is-open")) {
        if (other !== menu) {
          other.dispatchEvent(new CustomEvent("langmenu:close"));
        }
      }

      dropdown.hidden = false;
      menu.classList.add("is-open");
      trigger.setAttribute("aria-expanded", "true");
      positionDropdown();

      if (focusTarget === "active") {
        const active =
          items.find((btn) => btn.classList.contains("is-active")) || items[0];
        active.focus();
      } else if (focusTarget === "first") {
        items[0].focus();
      } else if (focusTarget === "last") {
        items[items.length - 1].focus();
      }
    };

    const closeMenu = (restoreFocus = false) => {
      if (!isOpen()) return;
      dropdown.hidden = true;
      menu.classList.remove("is-open");
      trigger.setAttribute("aria-expanded", "false");
      if (restoreFocus) {
        trigger.focus();
      }
    };

    trigger.addEventListener("click", (event) => {
      event.stopPropagation();
      if (isOpen()) {
        closeMenu(false);
      } else {
        openMenu(null);
      }
    });

    trigger.addEventListener("keydown", (event) => {
      if (event.key === "ArrowDown" || event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        openMenu("active");
      } else if (event.key === "ArrowUp") {
        event.preventDefault();
        openMenu("last");
      } else if (event.key === "Escape") {
        closeMenu(false);
      }
    });

    dropdown.addEventListener("keydown", (event) => {
      const idx = items.indexOf(document.activeElement);
      if (event.key === "Escape") {
        event.preventDefault();
        closeMenu(true);
      } else if (event.key === "ArrowDown") {
        event.preventDefault();
        const next = idx >= 0 ? (idx + 1) % items.length : 0;
        items[next].focus();
      } else if (event.key === "ArrowUp") {
        event.preventDefault();
        const prev = idx >= 0 ? (idx - 1 + items.length) % items.length : items.length - 1;
        items[prev].focus();
      } else if (event.key === "Home") {
        event.preventDefault();
        items[0].focus();
      } else if (event.key === "End") {
        event.preventDefault();
        items[items.length - 1].focus();
      } else if (event.key === "Tab") {
        closeMenu(false);
      }
    });

    for (const btn of items) {
      btn.addEventListener("click", (event) => {
        const fromKeyboard = event.detail === 0;
        window.setTimeout(() => {
          syncFromActive();
          closeMenu(fromKeyboard);
        }, 0);
      });
    }

    document.addEventListener("click", (event) => {
      if (isOpen() && !menu.contains(event.target)) {
        closeMenu(false);
      }
    });

    menu.addEventListener("focusout", (event) => {
      if (isOpen() && !menu.contains(event.relatedTarget)) {
        closeMenu(false);
      }
    });

    menu.addEventListener("langmenu:close", () => closeMenu(false));

    // Keep trigger in sync if the page script updates `.is-active` asynchronously
    const observer = new MutationObserver(() => syncFromActive());
    for (const btn of items) {
      observer.observe(btn, { attributes: true, attributeFilter: ["class"] });
    }

    syncFromActive();
  }

  const init = () => {
    for (const menu of document.querySelectorAll("[data-lang-menu]")) {
      setupLangMenu(menu);
    }
  };

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
