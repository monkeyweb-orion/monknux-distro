/* Site header: opens and closes the navigation panel on tablets and phones */
(() => {
  "use strict";

  const header = document.querySelector(".site-header");
  const toggle = header && header.querySelector(".nav-toggle");
  const nav = header && header.querySelector(".nav-links");
  if (!toggle || !nav) return;

  const isOpen = () => toggle.getAttribute("aria-expanded") === "true";

  const setOpen = (open) => {
    toggle.setAttribute("aria-expanded", String(open));
    nav.classList.toggle("is-open", open);
  };

  toggle.addEventListener("click", () => setOpen(!isOpen()));

  nav.addEventListener("click", (event) => {
    if (event.target.closest("a")) setOpen(false);
  });

  // Capture: the language button stops its clicks from bubbling up
  document.addEventListener(
    "click",
    (event) => {
      if (isOpen() && !nav.contains(event.target) && !toggle.contains(event.target)) setOpen(false);
    },
    true,
  );

  header.addEventListener("keydown", (event) => {
    if (event.key !== "Escape" || !isOpen()) return;
    setOpen(false);
    toggle.focus();
  });

  nav.addEventListener("focusout", (event) => {
    const next = event.relatedTarget;
    if (next && next !== toggle && !nav.contains(next)) setOpen(false);
  });

  // Same width as the header breakpoint in styles.css
  window.matchMedia("(max-width: 1100px)").addEventListener("change", () => setOpen(false));
})();
