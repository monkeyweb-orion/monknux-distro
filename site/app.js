(() => {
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

  const statusEl = document.getElementById("copy-status");

  const RELEASE_VERSION = "0.1.1";
  const RELEASE_BASE_URL = `https://github.com/monkeyweb-orion/monknux-distro/releases/download/v${RELEASE_VERSION}`;

  const archButtons = Array.from(document.querySelectorAll(".arch-btn"));
  const isoBadge = document.getElementById("iso-badge");
  const isoFilename = document.getElementById("iso-filename");
  const isoDesc = document.getElementById("iso-desc");
  const isoLink = document.getElementById("iso-download-link");
  const vpsFiles = Array.from(document.querySelectorAll(".vps-file"));
  const vpsLinks = Array.from(document.querySelectorAll(".vps-download-link"));

  const archMeta = {
    x86_64: {
      badge: "100% Offline Installer ISO \u2022 x86_64 Hybrid BIOS + UEFI",
      iso: `monknux-os-${RELEASE_VERSION}-x86_64.iso`,
      desc: "Hybrid BIOS + UEFI + Serial (ttyS0) ISO with GRUB graphical boot splash, embedded offline APT repository (fwbull, Docker Engine, Podman, LVM, LUKS2, RAID 1, cloud kernel), and monknux-install.",
      cta: "Download x86_64 ISO",
    },
    aarch64: {
      badge: "100% Offline Installer ISO \u2022 ARM64 (aarch64) UEFI",
      iso: `monknux-os-${RELEASE_VERSION}-aarch64.iso`,
      desc: "UEFI ARM64 + Serial (ttyAMA0) ISO with shim-signed Secure Boot support on installed targets, embedded offline APT repository (fwbull, Docker Engine, Podman, LVM, LUKS2, RAID 1, cloud kernel), and monknux-install.",
      cta: "Download ARM64 ISO",
    },
  };

  for (const btn of archButtons) {
    btn.addEventListener("click", () => {
      const arch = btn.getAttribute("data-arch");
      const info = arch ? archMeta[arch] : null;
      if (!info) return;

      for (const other of archButtons) {
        const active = other === btn;
        other.classList.toggle("is-active", active);
        other.setAttribute("aria-pressed", String(active));
      }

      if (isoBadge) isoBadge.textContent = info.badge;
      if (isoFilename) isoFilename.textContent = info.iso;
      if (isoDesc) isoDesc.textContent = info.desc;
      if (isoLink) {
        isoLink.textContent = info.cta;
        isoLink.setAttribute("href", `${RELEASE_BASE_URL}/${info.iso}`);
      }

      for (const el of vpsFiles) {
        const flavor = el.getAttribute("data-flavor");
        if (flavor) {
          el.textContent = `monknux-os-${RELEASE_VERSION}-vps-${flavor}-${arch}.qcow2`;
        }
      }

      for (const link of vpsLinks) {
        const flavor = link.getAttribute("data-flavor");
        if (flavor) {
          link.setAttribute(
            "href",
            `${RELEASE_BASE_URL}/monknux-os-${RELEASE_VERSION}-vps-${flavor}-${arch}.qcow2`,
          );
        }
      }

      if (statusEl) {
        statusEl.textContent = `Switched downloads to ${arch}.`;
      }
    });
  }

  const copyButtons = document.querySelectorAll(".copy-btn");
  for (const btn of copyButtons) {
    btn.addEventListener("click", async () => {
      const text = btn.getAttribute("data-copy") || "";
      if (!text || !navigator.clipboard) return;
      try {
        await navigator.clipboard.writeText(text);
        const original = btn.textContent;
        btn.textContent = "Copied";
        if (statusEl) statusEl.textContent = "Command copied to clipboard.";
        window.setTimeout(() => {
          btn.textContent = original;
          if (statusEl) statusEl.textContent = "";
        }, 1800);
      } catch {
        // Clipboard permission denied or unavailable.
      }
    });
  }
})();
