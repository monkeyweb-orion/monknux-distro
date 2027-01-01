(() => {
  const VERSION = "0.5.1";
  const SUPPORTED_LANGS = ["en", "es", "pt", "fr"];
  const STORAGE_KEY = "monknux_lang";
  const dictMap = window.MONKNUX_SIM_I18N || {};

  let currentLang = "en";
  let currentMode = "installer";

  const statusEl = document.getElementById("sim-status");
  const langButtons = Array.from(document.querySelectorAll(".lang-btn"));
  const modeButtons = Array.from(document.querySelectorAll(".sim-mode-btn"));
  const modeNavLinks = Array.from(document.querySelectorAll(".sim-nav-mode"));
  const panelInstaller = document.getElementById("panel-installer");
  const panelOs = document.getElementById("panel-os");

  const getDict = () => dictMap[currentLang] || dictMap.en || {};

  const esc = (str) =>
    String(str ?? "")
      .replaceAll("&", "&amp;")
      .replaceAll("<", "&lt;")
      .replaceAll(">", "&gt;")
      .replaceAll('"', "&quot;")
      .replaceAll("'", "&#39;");

  // =========================================================
  // SHARED DATA (mirrors crates/monknux-core/src/config.rs)
  // =========================================================
  const LANGUAGES = [
    { id: "en-us", label: "English (United States) — en_US.UTF-8 [Default]", locale: "en_US.UTF-8", locality: "us" },
    { id: "es-es", label: "Español (España) — es_ES.UTF-8", locale: "es_ES.UTF-8", locality: "es" },
    { id: "pt-br", label: "Português (Brasil) — pt_BR.UTF-8", locale: "pt_BR.UTF-8", locality: "br" },
    { id: "fr-fr", label: "Français (France) — fr_FR.UTF-8", locale: "fr_FR.UTF-8", locality: "fr" },
  ];

  const LOCALITIES = {
    us: { label: "United States (US)", code: "US", kbd: "us", tzs: ["UTC", "America/New_York", "America/Chicago", "America/Los_Angeles"], mirrors: ["http://deb.debian.org/debian", "http://ftp.us.debian.org/debian"] },
    br: { label: "Brasil (BR)", code: "BR", kbd: "br-abnt2", tzs: ["America/Sao_Paulo", "America/Manaus", "America/Belem", "America/Fortaleza"], mirrors: ["http://deb.debian.org/debian", "http://ftp.br.debian.org/debian", "http://debian.c3sl.ufpr.br/debian"] },
    pt: { label: "Portugal (PT)", code: "PT", kbd: "pt", tzs: ["Europe/Lisbon", "Atlantic/Azores"], mirrors: ["http://deb.debian.org/debian", "http://ftp.pt.debian.org/debian"] },
    es: { label: "España (ES)", code: "ES", kbd: "es", tzs: ["Europe/Madrid", "Atlantic/Canary"], mirrors: ["http://deb.debian.org/debian", "http://ftp.es.debian.org/debian"] },
    fr: { label: "France (FR)", code: "FR", kbd: "fr", tzs: ["Europe/Paris"], mirrors: ["http://deb.debian.org/debian", "http://ftp.fr.debian.org/debian"] },
    ar: { label: "Argentina (AR)", code: "AR", kbd: "es", tzs: ["America/Argentina/Buenos_Aires"], mirrors: ["http://deb.debian.org/debian"] },
    mx: { label: "México (MX)", code: "MX", kbd: "es", tzs: ["America/Mexico_City", "America/Monterrey"], mirrors: ["http://deb.debian.org/debian"] },
    gb: { label: "United Kingdom (GB)", code: "GB", kbd: "us", tzs: ["Europe/London"], mirrors: ["http://deb.debian.org/debian"] },
    de: { label: "Deutschland (DE)", code: "DE", kbd: "de", tzs: ["Europe/Berlin"], mirrors: ["http://deb.debian.org/debian", "http://ftp.de.debian.org/debian"] },
    global: { label: "Global / UTC", code: "UTC", kbd: "us", tzs: ["UTC"], mirrors: ["http://deb.debian.org/debian"] },
  };

  const KEYBOARDS = [
    { id: "us", label: "English (US — Standard)" },
    { id: "us-intl", label: "English (US — International / Dead Keys)" },
    { id: "br-abnt2", label: "Português (Brasil — ABNT2)" },
    { id: "pt", label: "Português (Portugal)" },
    { id: "es", label: "Español (ES)" },
    { id: "fr", label: "Français (AZERTY)" },
    { id: "de", label: "Deutsch (DE)" },
  ];

  const FAKE_DISKS = [
    { path: "/dev/vda", sizeGb: 40, model: "VirtIO Block Disk 0 (Fictitious)" },
    { path: "/dev/vdb", sizeGb: 40, model: "VirtIO Block Disk 1 (RAID Mirror)" },
    { path: "/dev/nvme0n1", sizeGb: 120, model: "QEMU NVMe Ctrl (Fictitious)" },
  ];

  const FAKE_NICS = [
    { name: "ens3", state: "UP", ip: "10.20.0.42/24", mac: "52:54:00:ab:12:01" },
    { name: "ens4", state: "DOWN", ip: "no carrier", mac: "52:54:00:ab:12:02" },
  ];

  const STORAGE_LAYOUTS = [
    { id: "entire-disk", name: "Entire Disk", desc: "Single root partition + EFI/BIOS boot" },
    { id: "lvm", name: "LVM (monknux-vg)", desc: "Flexible logical volumes (/ and /var)" },
    { id: "luks-lvm", name: "Encrypted LUKS2 + LVM", desc: "Full-disk LUKS2 encryption + LVM" },
    { id: "server-multi", name: "Server Multi-Partition", desc: "Separate /, /var, /home, /tmp (noexec)" },
    { id: "raid1", name: "Software RAID 1 (mdadm)", desc: "Mirrored array across two disks" },
    { id: "manual", name: "Manual Partition Editor", desc: "Add or remove custom mountpoints" },
  ];

  const FWBULL_PROFILES = {
    minimal: { ports: [22], udp: [], maxFail: 5, tempBan: 3600, permCount: 4, scans: 5, containers: false, desc: "SSH (22) + LFD + portscan" },
    web: { ports: [22, 80, 443], udp: [443], maxFail: 5, tempBan: 3600, permCount: 4, scans: 5, containers: false, desc: "SSH + HTTP/HTTPS/QUIC + nginx LFD" },
    containers: { ports: [22, 80, 443], udp: [], maxFail: 5, tempBan: 3600, permCount: 4, scans: 5, containers: true, desc: "Docker/Podman anti-bypass (filter_forward)" },
    bastion: { ports: [22], udp: [], maxFail: 3, tempBan: 7200, permCount: 2, scans: 3, containers: false, desc: "Strict LFD + SYN flood + SSH portflood" },
  };

  const defaultPartitionsFor = (layout, fs) => {
    if (layout === "lvm" || layout === "luks-lvm") {
      return [
        { mountpoint: "/", size_gb: 0, filesystem: fs, extra_mount_opts: "" },
        { mountpoint: "/var", size_gb: 6, filesystem: fs, extra_mount_opts: "nodev,nosuid" },
      ];
    }
    if (layout === "server-multi" || layout === "manual") {
      return [
        { mountpoint: "/", size_gb: 0, filesystem: fs, extra_mount_opts: "" },
        { mountpoint: "/var", size_gb: 8, filesystem: fs, extra_mount_opts: "nodev,nosuid" },
        { mountpoint: "/home", size_gb: 4, filesystem: fs, extra_mount_opts: "nodev,nosuid" },
        { mountpoint: "/tmp", size_gb: 2, filesystem: fs, extra_mount_opts: "nodev,nosuid,noexec" },
      ];
    }
    return [];
  };

  // =========================================================
  // PART 1: INSTALLER SIMULATOR STATE & RENDERER
  // =========================================================
  const createDefaultInstallerState = () => ({
    arch: "x86_64",
    step: 0, // 0..7 wizard, 8 installing, 9 done
    maxStep: 0,
    language: "en-us",
    locality: "us",
    timezone: "UTC",
    debian_mirror: "http://deb.debian.org/debian",
    enable_nonfree: true,
    keyboard: "us",
    kbd_test: "",
    hostname: "edge-node-01",
    iface: "ens3",
    net_mode: "dhcp",
    address: "10.20.0.50/24",
    gateway: "10.20.0.1",
    dns: "1.1.1.1, 9.9.9.9",
    search_domain: "corp.local",
    disk: "/dev/vda",
    secondary_disk: "/dev/vdb",
    storage_layout: "lvm",
    vg_name: "monknux-vg",
    luks_passphrase: "",
    partitions: defaultPartitionsFor("lvm", "ext4"),
    filesystem: "ext4",
    btrfs_subvolumes_enabled: true,
    btrfs_compress: "zstd:3",
    btrfs_subvolumes_spec: "",
    swap: "zram",
    kernel: "standard",
    username: "admin",
    password: "",
    ssh_key: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIDemoKeyMonknuxSimulatorOnly admin@lab",
    disable_password_ssh: true,
    firewall: true,
    fwbull_profile: "containers",
    extra_tcp_ports: "8080",
    container_runtime: "docker",
    installPct: 0,
    installTimer: null,
  });

  let inst = createDefaultInstallerState();

  const tuiStepList = document.getElementById("tui-step-list");
  const tuiStepHeading = document.getElementById("tui-step-heading");
  const tuiStepSub = document.getElementById("tui-step-sub");
  const tuiStepBody = document.getElementById("tui-step-body");
  const tuiError = document.getElementById("tui-error");
  const tuiFooter = document.getElementById("tui-footer");
  const tuiBtnBack = document.getElementById("tui-btn-back");
  const tuiBtnNext = document.getElementById("tui-btn-next");
  const tuiBtnExport = document.getElementById("tui-btn-export");
  const tuiTopbarMeta = document.getElementById("tui-topbar-meta");
  const instHwSummary = document.getElementById("inst-hw-summary");
  const yamlDrawer = document.getElementById("yaml-drawer");
  const yamlPreviewCode = document.getElementById("yaml-preview-code");

  const parseExtraPorts = (raw) => {
    const set = new Set();
    for (const tok of String(raw || "").split(/[\s,]+/)) {
      const n = Number(tok.trim());
      if (Number.isInteger(n) && n >= 1 && n <= 65535) set.add(n);
    }
    return Array.from(set).sort((a, b) => a - b);
  };

  const parseBtrfsSubvolumesSpec = (raw) => {
    const out = [];
    for (const tok of String(raw || "").split(",")) {
      const item = tok.trim();
      if (!item || !item.includes(":")) continue;
      const idx = item.indexOf(":");
      const name = item.slice(0, idx).trim();
      const mountpoint = item.slice(idx + 1).trim();
      if (name && mountpoint.startsWith("/")) {
        out.push({ name, mountpoint });
      }
    }
    return out;
  };

  const generateInstallYaml = () => {
    const extraPorts = parseExtraPorts(inst.extra_tcp_ports);
    const lines = [
      `# Generated by Monknux OS ${VERSION} Installer Simulator`,
      `# Validate rootless in CI: monknux-install --validate install.yaml --json`,
      `language: ${inst.language}`,
      `locality: ${inst.locality}`,
      `keyboard: ${inst.keyboard}`,
      `debian_mirror: ${inst.debian_mirror}`,
      `enable_nonfree: ${inst.enable_nonfree}`,
      `disk: ${inst.disk}`,
      `filesystem: ${inst.filesystem}`,
    ];
    if (inst.filesystem === "btrfs") {
      lines.push(`btrfs:`);
      lines.push(`  subvolumes_enabled: ${inst.btrfs_subvolumes_enabled}`);
      lines.push(`  compress: ${inst.btrfs_compress || "zstd:3"}`);
      const customSv = parseBtrfsSubvolumesSpec(inst.btrfs_subvolumes_spec);
      if (inst.btrfs_subvolumes_enabled && customSv.length) {
        lines.push(`  subvolumes:`);
        for (const sv of customSv) {
          lines.push(`    - name: "${sv.name}"`);
          lines.push(`      mountpoint: "${sv.mountpoint}"`);
        }
      }
    }
    lines.push(`storage:`);
    lines.push(`  layout: ${inst.storage_layout}`);

    if (inst.storage_layout === "lvm" || inst.storage_layout === "luks-lvm") {
      if (inst.storage_layout === "luks-lvm") {
        lines.push(`  passphrase: "${inst.luks_passphrase ? "<REDACTED>" : "change-me-strong-passphrase"}"`);
      }
      lines.push(`  vg_name: ${inst.vg_name || "monknux-vg"}`);
      lines.push(`  volumes:`);
      for (const p of inst.partitions) {
        lines.push(`    - mountpoint: ${p.mountpoint}`);
        lines.push(`      size_gb: ${p.size_gb}`);
        lines.push(`      filesystem: ${p.filesystem}`);
        if (p.extra_mount_opts) lines.push(`      extra_mount_opts: ${p.extra_mount_opts}`);
      }
    } else if (inst.storage_layout === "server-multi" || inst.storage_layout === "manual") {
      lines.push(`  partitions:`);
      for (const p of inst.partitions) {
        lines.push(`    - mountpoint: ${p.mountpoint}`);
        lines.push(`      size_gb: ${p.size_gb}`);
        lines.push(`      filesystem: ${p.filesystem}`);
        if (p.extra_mount_opts) lines.push(`      extra_mount_opts: ${p.extra_mount_opts}`);
      }
    } else if (inst.storage_layout === "raid1") {
      lines.push(`  secondary_disk: ${inst.secondary_disk}`);
    }

    if (inst.swap === "swapfile") {
      lines.push(`swap:`);
      lines.push(`  swapfile:`);
      lines.push(`    size_mb: 1024`);
    } else {
      lines.push(`swap: ${inst.swap}`);
    }

    lines.push(`kernel: ${inst.kernel}`);
    lines.push(`hostname: ${inst.hostname}`);
    lines.push(`timezone: ${inst.timezone}`);
    lines.push(`network:`);
    if (inst.net_mode === "static") {
      lines.push(`  mode: static`);
      lines.push(`  interface: ${inst.iface}`);
      lines.push(`  address: ${inst.address}`);
      lines.push(`  gateway: ${inst.gateway}`);
      lines.push(`  dns:`);
      for (const d of inst.dns.split(/[\s,]+/).filter(Boolean)) {
        lines.push(`    - ${d}`);
      }
      if (inst.search_domain.trim()) {
        lines.push(`  search_domain: ${inst.search_domain.trim()}`);
      }
    } else {
      lines.push(`  mode: dhcp`);
      lines.push(`  interface: ${inst.iface}`);
    }

    lines.push(`user:`);
    lines.push(`  username: ${inst.username}`);
    if (inst.password) {
      lines.push(`  password_hash: "$y$j9T$monknuxSimDemoHash$9xK3f2LmN8pQ1rT4vW6zA0bC"`);
    }
    if (inst.ssh_key.trim()) {
      lines.push(`  ssh_authorized_keys:`);
      lines.push(`    - "${inst.ssh_key.trim().replaceAll('"', '\\"')}"`);
    } else {
      lines.push(`  ssh_authorized_keys: []`);
    }
    lines.push(`  disable_password_ssh: ${inst.disable_password_ssh}`);
    lines.push(`modules:`);
    lines.push(`  firewall: ${inst.firewall}`);
    lines.push(`  fwbull_profile: ${inst.fwbull_profile}`);
    if (extraPorts.length) {
      lines.push(`  fwbull_extra_tcp_ports: [${extraPorts.join(", ")}]`);
    } else {
      lines.push(`  fwbull_extra_tcp_ports: []`);
    }
    lines.push(`  container_runtime: ${inst.container_runtime}`);

    return lines.join("\n") + "\n";
  };

  const refreshYamlPreview = () => {
    if (yamlPreviewCode) {
      yamlPreviewCode.textContent = generateInstallYaml();
    }
  };

  const showTuiError = (msg) => {
    if (!tuiError) return;
    if (!msg) {
      tuiError.hidden = true;
      tuiError.textContent = "";
    } else {
      tuiError.hidden = false;
      tuiError.textContent = msg;
    }
  };

  const validateCurrentStep = () => {
    showTuiError("");
    if (inst.step === 3) {
      if (!/^[a-zA-Z0-9][a-zA-Z0-9-]{0,62}$/.test(inst.hostname.trim())) {
        showTuiError("Invalid hostname: use letters, digits, and hyphens (e.g. edge-node-01).");
        return false;
      }
      if (inst.net_mode === "static") {
        if (!/^[\da-fA-F:.]+\/\d{1,3}$/.test(inst.address.trim())) {
          showTuiError("Static address must use CIDR notation (e.g. 10.20.0.50/24).");
          return false;
        }
        if (!inst.gateway.trim()) {
          showTuiError("Static network mode requires a gateway IP.");
          return false;
        }
      }
    }
    if (inst.step === 4) {
      if (inst.storage_layout === "raid1" && inst.disk === inst.secondary_disk) {
        showTuiError("RAID 1 requires two different disks (e.g. /dev/vda and /dev/vdb).");
        return false;
      }
      if (inst.storage_layout === "luks-lvm" && inst.luks_passphrase.length < 4) {
        showTuiError("LUKS2 passphrase must be at least 4 characters (fictitious test passphrase is fine).");
        return false;
      }
      if (
        (inst.storage_layout === "lvm" ||
          inst.storage_layout === "luks-lvm" ||
          inst.storage_layout === "server-multi" ||
          inst.storage_layout === "manual") &&
        !inst.partitions.some((p) => p.mountpoint === "/")
      ) {
        showTuiError("Partition layout must include a root ('/') mountpoint.");
        return false;
      }
    }
    if (inst.step === 5) {
      if (!/^[a-z_][a-z0-9_-]{0,31}$/.test(inst.username.trim())) {
        showTuiError("Username must start with a lowercase letter and use [a-z0-9_-].");
        return false;
      }
      if (!inst.password.trim() && !inst.ssh_key.trim()) {
        showTuiError("Provide either a password or an SSH public key so you can log in.");
        return false;
      }
    }
    return true;
  };

  const renderInstallerSidebar = () => {
    const dict = getDict();
    const steps = dict.steps || [];
    if (!tuiStepList) return;
    tuiStepList.innerHTML = steps
      .map((s, idx) => {
        const isCurrent = inst.step === idx;
        const isDone = inst.step > idx || (inst.maxStep > idx && !isCurrent);
        const disabled = inst.step >= 8 || idx > inst.maxStep + 1;
        const cls = isCurrent ? "is-current" : isDone ? "is-done" : "";
        return `<li>
          <button type="button" class="tui-step-btn ${cls}" data-goto-step="${idx}" ${disabled ? "disabled" : ""}>
            <span class="tui-step-num">${isDone && !isCurrent ? "\u2713" : idx + 1}</span>
            <span>${esc(s.title)}</span>
          </button>
        </li>`;
      })
      .join("");

    for (const btn of tuiStepList.querySelectorAll("[data-goto-step]")) {
      btn.addEventListener("click", () => {
        const target = Number(btn.getAttribute("data-goto-step"));
        if (target < inst.step || validateCurrentStep()) {
          inst.step = target;
          if (target > inst.maxStep) inst.maxStep = target;
          renderInstaller();
        }
      });
    }
  };

  const renderInstallerStepBody = () => {
    const dict = getDict();
    const locObj = LOCALITIES[inst.locality] || LOCALITIES.us;
    const langObj = LANGUAGES.find((l) => l.id === inst.language) || LANGUAGES[0];

    if (instHwSummary) {
      const fw = inst.arch === "aarch64" ? "UEFI (AAVMF) • ttyAMA0" : "Hybrid BIOS + UEFI • ttyS0";
      instHwSummary.textContent = `KVM/QEMU VM • 4 vCPU • 4096 MiB RAM • ${inst.arch} • ${fw} • Offline ISO`;
    }
    if (tuiTopbarMeta) {
      tuiTopbarMeta.textContent = `100% OFFLINE • ${inst.arch} • ${inst.disk} • ${langObj.locale}`;
    }

    if (inst.step === 8) {
      tuiStepHeading.textContent = dict.installing_title || "Installing Monknux OS...";
      tuiStepSub.textContent = dict.installing_sub || "";
      tuiFooter.hidden = true;
      return;
    }

    if (inst.step === 9) {
      tuiStepHeading.textContent = dict.done_title || "Installation Complete!";
      tuiStepSub.textContent = dict.done_sub || "";
      tuiFooter.hidden = true;
      tuiStepBody.innerHTML = `
        <div class="install-done-banner">
          <div>
            <h3>\u2713 Monknux OS ${VERSION} (${esc(inst.arch)}) installed cleanly</h3>
            <p>Host <code>${esc(inst.hostname)}</code> (${esc(inst.storage_layout)} on <code>${esc(inst.disk)}</code>,
            firewall: <code>${inst.firewall ? esc(inst.fwbull_profile) : "disabled"}</code>,
            containers: <code>${esc(inst.container_runtime)}</code>) is ready to boot.</p>
          </div>
          <div class="tui-footer-right">
            <button type="button" class="btn btn-primary" id="btn-boot-installed">
              ${esc(dict.btn_reboot_into_os || "Reboot into Installed Monknux OS \u2192")}
            </button>
            <button type="button" class="btn btn-secondary" id="btn-rerun-installer">
              ${esc(dict.btn_restart_installer || "Run Installer Again")}
            </button>
          </div>
        </div>
        <div class="tui-box">
          <h3>Final Unattended Manifest (install.yaml)</h3>
          <pre style="margin:0; max-height:260px; overflow:auto;"><code>${esc(generateInstallYaml())}</code></pre>
        </div>
      `;
      document.getElementById("btn-boot-installed")?.addEventListener("click", () => {
        bootOsFromInstaller(inst);
        switchMode("os");
      });
      document.getElementById("btn-rerun-installer")?.addEventListener("click", () => {
        resetInstaller();
      });
      return;
    }

    tuiFooter.hidden = false;
    const stepInfo = (dict.steps && dict.steps[inst.step]) || { title: "", sub: "" };
    tuiStepHeading.textContent = `${inst.step + 1}. ${stepInfo.title}`;
    tuiStepSub.textContent = stepInfo.sub;

    tuiBtnBack.disabled = inst.step === 0;
    tuiBtnNext.textContent =
      inst.step === 7
        ? dict.btn_install_now || "Start Offline Install \u25B6"
        : dict.btn_next || "Next \u2192";

    // Step 0: Language
    if (inst.step === 0) {
      tuiStepBody.innerHTML = `
        <div class="tui-radio-grid">
          ${LANGUAGES.map(
            (l) => `
            <label class="tui-option ${inst.language === l.id ? "is-selected" : ""}">
              <input type="radio" name="inst-lang" value="${l.id}" ${inst.language === l.id ? "checked" : ""} />
              <div>
                <strong>${esc(l.label)}</strong>
                <small>Locale: ${esc(l.locale)}</small>
              </div>
            </label>`
          ).join("")}
        </div>
      `;
      for (const r of tuiStepBody.querySelectorAll('input[name="inst-lang"]')) {
        r.addEventListener("change", () => {
          inst.language = r.value;
          const chosen = LANGUAGES.find((x) => x.id === r.value);
          if (chosen) {
            inst.locality = chosen.locality;
            const loc = LOCALITIES[inst.locality];
            inst.timezone = loc.tzs[0];
            inst.debian_mirror = loc.mirrors[0];
            inst.keyboard = loc.kbd;
          }
          renderInstaller();
        });
      }
      return;
    }

    // Step 1: Locality & Mirror
    if (inst.step === 1) {
      tuiStepBody.innerHTML = `
        <div class="tui-form-grid">
          <div class="tui-field">
            <label for="f-locality">Country / Locality</label>
            <select id="f-locality" class="tui-select">
              ${Object.entries(LOCALITIES)
                .map(([k, v]) => `<option value="${k}" ${inst.locality === k ? "selected" : ""}>${esc(v.label)}</option>`)
                .join("")}
            </select>
          </div>
          <div class="tui-field">
            <label for="f-tz">Timezone</label>
            <select id="f-tz" class="tui-select">
              ${locObj.tzs
                .map((tz) => `<option value="${esc(tz)}" ${inst.timezone === tz ? "selected" : ""}>${esc(tz)}</option>`)
                .join("")}
            </select>
          </div>
          <div class="tui-field is-full">
            <label for="f-mirror">Official Debian 13 (Trixie) Mirror</label>
            <select id="f-mirror" class="tui-select">
              ${locObj.mirrors
                .map((m) => `<option value="${esc(m)}" ${inst.debian_mirror === m ? "selected" : ""}>${esc(m)}</option>`)
                .join("")}
            </select>
          </div>
        </div>
        <label class="tui-check-row">
          <input type="checkbox" id="f-nonfree" ${inst.enable_nonfree ? "checked" : ""} />
          <span>Enable <code>contrib</code> and <code>non-free</code> components alongside <code>main non-free-firmware</code></span>
        </label>
      `;
      document.getElementById("f-locality").addEventListener("change", (e) => {
        inst.locality = e.target.value;
        const nextLoc = LOCALITIES[inst.locality];
        inst.timezone = nextLoc.tzs[0];
        inst.debian_mirror = nextLoc.mirrors[0];
        inst.keyboard = nextLoc.kbd;
        renderInstaller();
      });
      document.getElementById("f-tz").addEventListener("change", (e) => {
        inst.timezone = e.target.value;
        refreshYamlPreview();
      });
      document.getElementById("f-mirror").addEventListener("change", (e) => {
        inst.debian_mirror = e.target.value;
        refreshYamlPreview();
      });
      document.getElementById("f-nonfree").addEventListener("change", (e) => {
        inst.enable_nonfree = e.target.checked;
        refreshYamlPreview();
      });
      return;
    }

    // Step 2: Keyboard
    if (inst.step === 2) {
      tuiStepBody.innerHTML = `
        <div class="tui-radio-grid">
          ${KEYBOARDS.map(
            (k) => `
            <label class="tui-option ${inst.keyboard === k.id ? "is-selected" : ""}">
              <input type="radio" name="inst-kbd" value="${k.id}" ${inst.keyboard === k.id ? "checked" : ""} />
              <div>
                <strong>${esc(k.label)}</strong>
                <small>Keymap: ${esc(k.id)}</small>
              </div>
            </label>`
          ).join("")}
        </div>
        <div class="tui-field">
          <label for="f-kbd-test">Live Keyboard Test Box</label>
          <input id="f-kbd-test" class="tui-input" type="text" value="${esc(inst.kbd_test)}" placeholder="Type here to test accents, symbols, /, \\, ~, ç, ñ..." />
        </div>
      `;
      for (const r of tuiStepBody.querySelectorAll('input[name="inst-kbd"]')) {
        r.addEventListener("change", () => {
          inst.keyboard = r.value;
          renderInstaller();
        });
      }
      document.getElementById("f-kbd-test").addEventListener("input", (e) => {
        inst.kbd_test = e.target.value;
      });
      return;
    }

    // Step 3: Network
    if (inst.step === 3) {
      tuiStepBody.innerHTML = `
        <div class="tui-form-grid">
          <div class="tui-field">
            <label for="f-hostname">Hostname</label>
            <input id="f-hostname" class="tui-input" type="text" value="${esc(inst.hostname)}" />
          </div>
          <div class="tui-field">
            <label for="f-nic">Network Interface (Simulated)</label>
            <select id="f-nic" class="tui-select">
              ${FAKE_NICS.map(
                (n) => `<option value="${n.name}" ${inst.iface === n.name ? "selected" : ""}>${n.name} (${n.state} • ${n.ip} • ${n.mac})</option>`
              ).join("")}
            </select>
          </div>
        </div>
        <div class="tui-radio-grid">
          <label class="tui-option ${inst.net_mode === "dhcp" ? "is-selected" : ""}">
            <input type="radio" name="inst-net" value="dhcp" ${inst.net_mode === "dhcp" ? "checked" : ""} />
            <div><strong>DHCP (Automatic)</strong><small>systemd-networkd DHCPv4 + IPv6 RA</small></div>
          </label>
          <label class="tui-option ${inst.net_mode === "static" ? "is-selected" : ""}">
            <input type="radio" name="inst-net" value="static" ${inst.net_mode === "static" ? "checked" : ""} />
            <div><strong>Static IPv4 / IPv6</strong><small>Manual CIDR, gateway, and DNS</small></div>
          </label>
        </div>
        ${
          inst.net_mode === "static"
            ? `<div class="tui-form-grid">
                <div class="tui-field">
                  <label for="f-addr">IP Address (CIDR)</label>
                  <input id="f-addr" class="tui-input" value="${esc(inst.address)}" />
                </div>
                <div class="tui-field">
                  <label for="f-gw">Gateway</label>
                  <input id="f-gw" class="tui-input" value="${esc(inst.gateway)}" />
                </div>
                <div class="tui-field">
                  <label for="f-dns">DNS Servers (comma-separated)</label>
                  <input id="f-dns" class="tui-input" value="${esc(inst.dns)}" />
                </div>
                <div class="tui-field">
                  <label for="f-dom">Search Domain (optional)</label>
                  <input id="f-dom" class="tui-input" value="${esc(inst.search_domain)}" />
                </div>
              </div>`
            : ""
        }
      `;
      document.getElementById("f-hostname").addEventListener("input", (e) => {
        inst.hostname = e.target.value;
        refreshYamlPreview();
      });
      document.getElementById("f-nic").addEventListener("change", (e) => {
        inst.iface = e.target.value;
        refreshYamlPreview();
      });
      for (const r of tuiStepBody.querySelectorAll('input[name="inst-net"]')) {
        r.addEventListener("change", () => {
          inst.net_mode = r.value;
          renderInstaller();
        });
      }
      if (inst.net_mode === "static") {
        document.getElementById("f-addr").addEventListener("input", (e) => { inst.address = e.target.value; refreshYamlPreview(); });
        document.getElementById("f-gw").addEventListener("input", (e) => { inst.gateway = e.target.value; refreshYamlPreview(); });
        document.getElementById("f-dns").addEventListener("input", (e) => { inst.dns = e.target.value; refreshYamlPreview(); });
        document.getElementById("f-dom").addEventListener("input", (e) => { inst.search_domain = e.target.value; refreshYamlPreview(); });
      }
      return;
    }

    // Step 4: Storage
    if (inst.step === 4) {
      const showParts = ["lvm", "luks-lvm", "server-multi", "manual"].includes(inst.storage_layout);
      tuiStepBody.innerHTML = `
        <div class="tui-form-grid">
          <div class="tui-field">
            <label for="f-disk">Target Disk (Fictitious)</label>
            <select id="f-disk" class="tui-select">
              ${FAKE_DISKS.map(
                (d) => `<option value="${d.path}" ${inst.disk === d.path ? "selected" : ""}>${d.path} — ${d.sizeGb} GB (${d.model})</option>`
              ).join("")}
            </select>
          </div>
          <div class="tui-field">
            <label for="f-fs">Filesystem</label>
            <select id="f-fs" class="tui-select">
              <option value="ext4" ${inst.filesystem === "ext4" ? "selected" : ""}>ext4 (noatime,errors=remount-ro)</option>
              <option value="xfs" ${inst.filesystem === "xfs" ? "selected" : ""}>xfs (noatime)</option>
              <option value="btrfs" ${inst.filesystem === "btrfs" ? "selected" : ""}>btrfs (noatime,compress=zstd:3)</option>
            </select>
          </div>
        </div>

        <div class="tui-radio-grid">
          ${STORAGE_LAYOUTS.map(
            (l) => `
            <label class="tui-option ${inst.storage_layout === l.id ? "is-selected" : ""}">
              <input type="radio" name="inst-layout" value="${l.id}" ${inst.storage_layout === l.id ? "checked" : ""} />
              <div><strong>${esc(l.name)}</strong><small>${esc(l.desc)}</small></div>
            </label>`
          ).join("")}
        </div>

        ${
          inst.storage_layout === "raid1"
            ? `<div class="tui-field">
                <label for="f-disk2">RAID 1 Secondary Mirror Disk</label>
                <select id="f-disk2" class="tui-select">
                  ${FAKE_DISKS.map(
                    (d) => `<option value="${d.path}" ${inst.secondary_disk === d.path ? "selected" : ""}>${d.path} — ${d.sizeGb} GB (${d.model})</option>`
                  ).join("")}
                </select>
              </div>`
            : ""
        }

        ${
          inst.storage_layout === "luks-lvm"
            ? `<div class="tui-form-grid">
                <div class="tui-field">
                  <label for="f-luks">LUKS2 Passphrase (Simulated)</label>
                  <input id="f-luks" class="tui-input" type="password" value="${esc(inst.luks_passphrase)}" placeholder="Enter test passphrase (min 4 chars)" />
                </div>
                <div class="tui-field">
                  <label for="f-vg">LVM Volume Group</label>
                  <input id="f-vg" class="tui-input" value="${esc(inst.vg_name)}" />
                </div>
              </div>`
            : ""
        }

        ${
          showParts
            ? `<div class="tui-box">
                <h3>Partition / Volume Table</h3>
                <table class="part-table">
                  <thead><tr><th>Mountpoint</th><th>Size</th><th>FS</th><th>Mount Opts</th><th></th></tr></thead>
                  <tbody>
                    ${inst.partitions
                      .map(
                        (p, i) => `<tr>
                          <td><code>${esc(p.mountpoint)}</code></td>
                          <td>${p.size_gb === 0 ? "Remaining" : `${p.size_gb} GB`}</td>
                          <td>${esc(p.filesystem)}</td>
                          <td>${esc(p.extra_mount_opts || "defaults,noatime")}</td>
                          <td>${
                            p.mountpoint !== "/"
                              ? `<button type="button" class="copy-btn" data-del-part="${i}">\u2715</button>`
                              : ""
                          }</td>
                        </tr>`
                      )
                      .join("")}
                  </tbody>
                </table>
                <div class="part-actions">
                  <button type="button" class="copy-btn" id="btn-add-srv">+ Add /srv (10 GB)</button>
                  <button type="button" class="copy-btn" id="btn-add-tmp">+ Add /tmp (2 GB, noexec)</button>
                </div>
              </div>`
            : ""
        }

        ${
          inst.filesystem === "btrfs"
            ? `<div class="tui-box">
                <h3>Btrfs Subvolumes &amp; Compression (v0.5.0)</h3>
                <label class="tui-check-row" style="margin-bottom:0.65rem;">
                  <input type="checkbox" id="f-btrfs-subvols" ${inst.btrfs_subvolumes_enabled ? "checked" : ""} />
                  <span>Provision Btrfs subvolumes (default: <code>@</code>, <code>@home</code>, <code>@var-log</code>, <code>@var-cache</code>, <code>@var-lib-docker</code>, <code>@snapshots</code>)</span>
                </label>
                <div class="tui-form-grid">
                  <div class="tui-field">
                    <label for="f-btrfs-compress">Compression</label>
                    <select id="f-btrfs-compress" class="tui-select">
                      ${["zstd:3", "zstd:1", "zstd:6", "lzo", "zlib", "none"]
                        .map(
                          (c) => `<option value="${c}" ${inst.btrfs_compress === c ? "selected" : ""}>${c}${c === "zstd:3" ? " (default)" : ""}</option>`
                        )
                        .join("")}
                    </select>
                  </div>
                  <div class="tui-field">
                    <label for="f-btrfs-spec">Custom Subvolumes (optional)</label>
                    <input id="f-btrfs-spec" class="tui-input" value="${esc(inst.btrfs_subvolumes_spec)}" placeholder="@:/, @home:/home, @var-log:/var/log, @var-cache:/var/cache, @snapshots:/.snapshots" ${inst.btrfs_subvolumes_enabled ? "" : "disabled"} />
                  </div>
                </div>
              </div>`
            : ""
        }

        <div class="tui-form-grid">
          <div class="tui-field">
            <label for="f-swap">Swap Mode</label>
            <select id="f-swap" class="tui-select">
              <option value="zram" ${inst.swap === "zram" ? "selected" : ""}>ZRAM zstd (default, min(RAM/2, 2048 MiB))</option>
              <option value="swapfile" ${inst.swap === "swapfile" ? "selected" : ""}>Swap File (1024 MiB)</option>
              <option value="none" ${inst.swap === "none" ? "selected" : ""}>None</option>
            </select>
          </div>
          <div class="tui-field">
            <label for="f-kernel">Kernel Profile</label>
            <select id="f-kernel" class="tui-select">
              <option value="standard" ${inst.kernel === "standard" ? "selected" : ""}>Standard (bare-metal + full drivers)</option>
              <option value="cloud" ${inst.kernel === "cloud" ? "selected" : ""}>Cloud (lean KVM/VM kernel)</option>
            </select>
          </div>
        </div>
      `;

      document.getElementById("f-disk").addEventListener("change", (e) => { inst.disk = e.target.value; renderInstaller(); });
      document.getElementById("f-fs").addEventListener("change", (e) => {
        inst.filesystem = e.target.value;
        inst.partitions = inst.partitions.map((p) => ({ ...p, filesystem: inst.filesystem }));
        renderInstaller();
      });
      for (const r of tuiStepBody.querySelectorAll('input[name="inst-layout"]')) {
        r.addEventListener("change", () => {
          inst.storage_layout = r.value;
          inst.partitions = defaultPartitionsFor(inst.storage_layout, inst.filesystem);
          renderInstaller();
        });
      }
      document.getElementById("f-disk2")?.addEventListener("change", (e) => { inst.secondary_disk = e.target.value; refreshYamlPreview(); });
      document.getElementById("f-luks")?.addEventListener("input", (e) => { inst.luks_passphrase = e.target.value; refreshYamlPreview(); });
      document.getElementById("f-vg")?.addEventListener("input", (e) => { inst.vg_name = e.target.value; refreshYamlPreview(); });
      document.getElementById("f-btrfs-subvols")?.addEventListener("change", (e) => { inst.btrfs_subvolumes_enabled = e.target.checked; renderInstaller(); });
      document.getElementById("f-btrfs-compress")?.addEventListener("change", (e) => { inst.btrfs_compress = e.target.value; refreshYamlPreview(); });
      document.getElementById("f-btrfs-spec")?.addEventListener("input", (e) => { inst.btrfs_subvolumes_spec = e.target.value; refreshYamlPreview(); });
      document.getElementById("f-swap").addEventListener("change", (e) => { inst.swap = e.target.value; refreshYamlPreview(); });
      document.getElementById("f-kernel").addEventListener("change", (e) => { inst.kernel = e.target.value; refreshYamlPreview(); });

      for (const delBtn of tuiStepBody.querySelectorAll("[data-del-part]")) {
        delBtn.addEventListener("click", () => {
          const idx = Number(delBtn.getAttribute("data-del-part"));
          inst.partitions.splice(idx, 1);
          renderInstaller();
        });
      }
      document.getElementById("btn-add-srv")?.addEventListener("click", () => {
        if (!inst.partitions.some((p) => p.mountpoint === "/srv")) {
          inst.partitions.push({ mountpoint: "/srv", size_gb: 10, filesystem: inst.filesystem, extra_mount_opts: "nodev,nosuid" });
          renderInstaller();
        }
      });
      document.getElementById("btn-add-tmp")?.addEventListener("click", () => {
        if (!inst.partitions.some((p) => p.mountpoint === "/tmp")) {
          inst.partitions.push({ mountpoint: "/tmp", size_gb: 2, filesystem: inst.filesystem, extra_mount_opts: "nodev,nosuid,noexec" });
          renderInstaller();
        }
      });
      return;
    }

    // Step 5: User & SSH
    if (inst.step === 5) {
      tuiStepBody.innerHTML = `
        <div class="tui-form-grid">
          <div class="tui-field">
            <label for="f-user">Admin Username</label>
            <input id="f-user" class="tui-input" value="${esc(inst.username)}" />
          </div>
          <div class="tui-field">
            <label for="f-pass">Password (optional when SSH key is set)</label>
            <input id="f-pass" class="tui-input" type="password" value="${esc(inst.password)}" placeholder="Leave empty for SSH-key-only" />
          </div>
          <div class="tui-field is-full">
            <label for="f-sshkey">SSH Authorized Public Key (or <code>gh:&lt;username&gt;</code>)</label>
            <textarea id="f-sshkey" class="tui-textarea" placeholder="ssh-ed25519 AAAA... or gh:octocat">${esc(inst.ssh_key)}</textarea>
          </div>
        </div>
        <div class="part-actions" style="margin-top:0;">
          <button type="button" class="copy-btn" id="btn-demo-key">Insert Demo Ed25519 Key</button>
          <button type="button" class="copy-btn" id="btn-gh-key">Use gh:octocat</button>
          <button type="button" class="copy-btn" id="btn-clear-key">Clear Key</button>
        </div>
        <label class="tui-check-row">
          <input type="checkbox" id="f-no-pass-ssh" ${inst.disable_password_ssh ? "checked" : ""} />
          <span>Disable SSH password authentication (<code>PasswordAuthentication no</code>)</span>
        </label>
      `;
      document.getElementById("f-user").addEventListener("input", (e) => { inst.username = e.target.value; refreshYamlPreview(); });
      document.getElementById("f-pass").addEventListener("input", (e) => { inst.password = e.target.value; refreshYamlPreview(); });
      document.getElementById("f-sshkey").addEventListener("input", (e) => { inst.ssh_key = e.target.value; refreshYamlPreview(); });
      document.getElementById("f-no-pass-ssh").addEventListener("change", (e) => { inst.disable_password_ssh = e.target.checked; refreshYamlPreview(); });
      document.getElementById("btn-demo-key").addEventListener("click", () => {
        inst.ssh_key = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIDemoKeyMonknuxSimulatorOnly admin@lab";
        renderInstaller();
      });
      document.getElementById("btn-gh-key").addEventListener("click", () => {
        inst.ssh_key = "gh:octocat";
        renderInstaller();
      });
      document.getElementById("btn-clear-key").addEventListener("click", () => {
        inst.ssh_key = "";
        renderInstaller();
      });
      return;
    }

    // Step 6: Modules (Offline)
    if (inst.step === 6) {
      tuiStepBody.innerHTML = `
        <label class="tui-check-row">
          <input type="checkbox" id="f-fw-on" ${inst.firewall ? "checked" : ""} />
          <span>Install <strong>monknux-firewall + fwbull</strong> (nftables + LFD + SSH/sysctl hardening + AppArmor + auto-upgrades)</span>
        </label>

        ${
          inst.firewall
            ? `<div class="tui-radio-grid">
                ${Object.entries(FWBULL_PROFILES)
                  .map(
                    ([k, v]) => `
                    <label class="tui-option ${inst.fwbull_profile === k ? "is-selected" : ""}">
                      <input type="radio" name="inst-fwprof" value="${k}" ${inst.fwbull_profile === k ? "checked" : ""} />
                      <div><strong>${esc(k)}</strong><small>${esc(v.desc)}</small></div>
                    </label>`
                  )
                  .join("")}
              </div>
              <div class="tui-field">
                <label for="f-extra-tcp">Extra Inbound TCP Ports (comma-separated, optional)</label>
                <input id="f-extra-tcp" class="tui-input" value="${esc(inst.extra_tcp_ports)}" placeholder="e.g. 8080, 8443" />
              </div>`
            : ""
        }

        <div class="tui-field">
          <label>Offline Container Runtime (Embedded in ISO)</label>
          <div class="tui-radio-grid">
            ${[
              { id: "none", title: "None", desc: "Minimal bare-metal server only" },
              { id: "docker", title: "Docker Engine (Official)", desc: "docker-ce + Compose + live-restore + fwbull anti-bypass" },
              { id: "podman", title: "Podman (Daemonless)", desc: "Rootless OCI + systemd Quadlets + fwbull profile" },
            ]
              .map(
                (c) => `
                <label class="tui-option ${inst.container_runtime === c.id ? "is-selected" : ""}">
                  <input type="radio" name="inst-rt" value="${c.id}" ${inst.container_runtime === c.id ? "checked" : ""} />
                  <div><strong>${esc(c.title)}</strong><small>${esc(c.desc)}</small></div>
                </label>`
              )
              .join("")}
          </div>
        </div>
      `;

      document.getElementById("f-fw-on").addEventListener("change", (e) => {
        inst.firewall = e.target.checked;
        renderInstaller();
      });
      for (const r of tuiStepBody.querySelectorAll('input[name="inst-fwprof"]')) {
        r.addEventListener("change", () => {
          inst.fwbull_profile = r.value;
          renderInstaller();
        });
      }
      document.getElementById("f-extra-tcp")?.addEventListener("input", (e) => {
        inst.extra_tcp_ports = e.target.value;
        refreshYamlPreview();
      });
      for (const r of tuiStepBody.querySelectorAll('input[name="inst-rt"]')) {
        r.addEventListener("change", () => {
          inst.container_runtime = r.value;
          if (inst.container_runtime !== "none" && inst.firewall) {
            inst.fwbull_profile = "containers";
          }
          renderInstaller();
        });
      }
      return;
    }

    // Step 7: Review
    if (inst.step === 7) {
      const extraPorts = parseExtraPorts(inst.extra_tcp_ports);
      tuiStepBody.innerHTML = `
        <dl class="review-grid">
          <div class="review-item"><dt>Architecture / Firmware</dt><dd>${esc(inst.arch)} (${inst.arch === "aarch64" ? "UEFI — installed: Secure Boot via shim-signed" : "Hybrid BIOS + UEFI — installed: Secure Boot via shim-signed"})</dd></div>
          <div class="review-item"><dt>Locale &amp; Locality</dt><dd>${esc(langObj.locale)} • ${esc(locObj.label)} (${esc(inst.timezone)})</dd></div>
          <div class="review-item"><dt>Keyboard &amp; Mirror</dt><dd>${esc(inst.keyboard)} • ${esc(inst.debian_mirror)}</dd></div>
          <div class="review-item"><dt>Hostname &amp; Network</dt><dd>${esc(inst.hostname)} • ${inst.net_mode === "static" ? `${esc(inst.address)} via ${esc(inst.gateway)}` : `DHCP (${esc(inst.iface)})`}</dd></div>
          <div class="review-item"><dt>Storage Layout</dt><dd>${esc(inst.storage_layout)} on ${esc(inst.disk)}${inst.storage_layout === "raid1" ? ` + ${esc(inst.secondary_disk)}` : ""} (${esc(inst.filesystem)}, swap: ${esc(inst.swap)})</dd></div>
          <div class="review-item"><dt>Kernel Profile</dt><dd>linux-image-${inst.kernel === "cloud" ? "cloud-" : ""}${inst.arch === "aarch64" ? "arm64" : "amd64"}</dd></div>
          <div class="review-item"><dt>Admin User &amp; SSH</dt><dd>${esc(inst.username)} • ${inst.ssh_key.trim() ? "SSH key set" : "Password only"} • Password SSH: ${inst.disable_password_ssh ? "disabled" : "enabled"}</dd></div>
          <div class="review-item"><dt>Security &amp; Modules</dt><dd>fwbull: ${inst.firewall ? `${esc(inst.fwbull_profile)}${extraPorts.length ? ` (+TCP ${extraPorts.join(",")})` : ""}` : "off"} • Runtime: ${esc(inst.container_runtime)}</dd></div>
        </dl>
      `;
    }
  };

  const startSimulatedInstall = () => {
    inst.step = 8;
    inst.installPct = 0;
    renderInstaller();

    const extraPorts = parseExtraPorts(inst.extra_tcp_ports);
    const kernelPkg = `linux-image-${inst.kernel === "cloud" ? "cloud-" : ""}${inst.arch === "aarch64" ? "arm64" : "amd64"}`;
    const grubTarget = inst.arch === "aarch64" ? "arm64-efi" : "x86_64-efi + i386-pc";
    const installLogSteps = [
      [5, `Validating InstallConfig schema (hostname=${inst.hostname}, arch=${inst.arch})... OK`],
      [14, `Wiping and creating GPT partition table on ${inst.disk} (sgdisk --zap-all)...`],
      [24, inst.storage_layout === "luks-lvm"
        ? `Formatting LUKS2 container on ${inst.disk}3 (passphrase: <REDACTED>) and creating VG ${inst.vg_name}...`
        : inst.storage_layout === "raid1"
          ? `Creating mdadm RAID 1 mirror (/dev/md0) across ${inst.disk} and ${inst.secondary_disk}...`
          : `Creating ${inst.filesystem} filesystem(s) for layout '${inst.storage_layout}'...`],
      [42, `Unpacking 100% offline base SquashFS rootfs into /target (no network required)...`],
      [58, `Installing embedded offline APT packages: ${kernelPkg}, monknux-base${inst.firewall ? ", fwbull, monknux-firewall" : ""}${inst.container_runtime === "docker" ? ", docker-ce, monknux-docker" : inst.container_runtime === "podman" ? ", podman, monknux-podman" : ""}...`],
      [72, `Generating /target/etc/fstab, systemd-networkd (${inst.net_mode}), locale (${inst.language}), and deb822 Debian 13 APT sources...`],
      [82, `Creating admin user '${inst.username}' and configuring OpenSSH drop-in (${inst.disable_password_ssh ? "key-only" : "50-monknux-password-auth.conf"})...`],
      [90, inst.firewall
        ? `Rendering /target/etc/fwbull/fwbull.toml (profile=${inst.fwbull_profile}${extraPorts.length ? `, extra_tcp=[${extraPorts.join(",")}]` : ""}) mode 0600...`
        : `Skipping fwbull profile rendering (firewall disabled).`],
      [96, `Running update-initramfs -u and installing GRUB (${grubTarget} + shim-signed UEFI Secure Boot)...`],
      [100, `Installation complete! Syncing disks and unmounting /target.`],
    ];

    tuiStepBody.innerHTML = `
      <div class="install-progress-meta">
        <span id="inst-prog-msg">Preparing offline installation...</span>
        <span id="inst-prog-pct">0%</span>
      </div>
      <div class="install-progress-bar" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="0" id="inst-prog-bar">
        <div class="install-progress-fill" id="inst-prog-fill"></div>
      </div>
      <pre class="install-log" id="inst-prog-log"></pre>
    `;

    const msgEl = document.getElementById("inst-prog-msg");
    const pctEl = document.getElementById("inst-prog-pct");
    const fillEl = document.getElementById("inst-prog-fill");
    const barEl = document.getElementById("inst-prog-bar");
    const logEl = document.getElementById("inst-prog-log");

    let idx = 0;
    const tick = () => {
      if (idx >= installLogSteps.length) {
        inst.installTimer = null;
        inst.step = 9;
        renderInstaller();
        return;
      }
      const [pct, msg] = installLogSteps[idx];
      idx += 1;
      inst.installPct = pct;
      if (msgEl) msgEl.textContent = msg;
      if (pctEl) pctEl.textContent = `${pct}%`;
      if (fillEl) fillEl.style.width = `${pct}%`;
      if (barEl) barEl.setAttribute("aria-valuenow", String(pct));
      if (logEl) {
        logEl.textContent += `[${String(pct).padStart(3, " ")}%] ${msg}\n`;
        logEl.scrollTop = logEl.scrollHeight;
      }
      inst.installTimer = window.setTimeout(tick, 420);
    };
    tick();
  };

  const renderInstaller = () => {
    renderInstallerSidebar();
    renderInstallerStepBody();
    refreshYamlPreview();
  };

  const resetInstaller = () => {
    if (inst.installTimer) window.clearTimeout(inst.installTimer);
    const keepArch = inst.arch;
    inst = createDefaultInstallerState();
    inst.arch = keepArch;
    showTuiError("");
    renderInstaller();
  };

  tuiBtnBack?.addEventListener("click", () => {
    if (inst.step > 0 && inst.step < 8) {
      showTuiError("");
      inst.step -= 1;
      renderInstaller();
    }
  });

  tuiBtnNext?.addEventListener("click", () => {
    if (!validateCurrentStep()) return;
    if (inst.step < 7) {
      inst.step += 1;
      if (inst.step > inst.maxStep) inst.maxStep = inst.step;
      renderInstaller();
    } else if (inst.step === 7) {
      startSimulatedInstall();
    }
  });

  const toggleYamlDrawer = (forceOpen) => {
    if (!yamlDrawer) return;
    refreshYamlPreview();
    yamlDrawer.hidden = forceOpen === true ? false : !yamlDrawer.hidden;
    if (!yamlDrawer.hidden) {
      yamlDrawer.scrollIntoView({ behavior: "smooth", block: "nearest" });
    }
  };

  tuiBtnExport?.addEventListener("click", () => toggleYamlDrawer(true));
  document.getElementById("btn-inst-yaml")?.addEventListener("click", () => toggleYamlDrawer());
  document.getElementById("btn-close-yaml")?.addEventListener("click", () => {
    if (yamlDrawer) yamlDrawer.hidden = true;
  });
  document.getElementById("btn-inst-reset")?.addEventListener("click", resetInstaller);

  document.getElementById("btn-copy-yaml")?.addEventListener("click", async (e) => {
    const btn = e.currentTarget;
    if (!navigator.clipboard) return;
    try {
      await navigator.clipboard.writeText(generateInstallYaml());
      btn.textContent = getDict().btn_copied || "Copied";
      window.setTimeout(() => {
        btn.textContent = getDict().btn_copy || "Copy";
      }, 1500);
    } catch {
      // Ignore clipboard denial
    }
  });

  document.getElementById("btn-download-yaml")?.addEventListener("click", () => {
    const blob = new Blob([generateInstallYaml()], { type: "text/yaml;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `monknux-${inst.hostname || "server"}-install.yaml`;
    a.click();
    URL.revokeObjectURL(url);
  });

  for (const btn of document.querySelectorAll("[data-inst-arch]")) {
    btn.addEventListener("click", () => {
      inst.arch = btn.getAttribute("data-inst-arch") || "x86_64";
      for (const b of document.querySelectorAll("[data-inst-arch]")) {
        const active = b === btn;
        b.classList.toggle("is-active", active);
        b.setAttribute("aria-pressed", String(active));
      }
      renderInstaller();
    });
  }

  // =========================================================
  // PART 2: OS TERMINAL SIMULATOR (STATEFUL LINUX + MONKNUXCTL)
  // =========================================================
  const createOsState = (flavor, arch, custom) => {
    const isDocker = flavor === "vps-docker" || custom?.container_runtime === "docker";
    const isPodman = flavor === "vps-podman" || custom?.container_runtime === "podman";
    const hasFw = custom ? custom.firewall : flavor !== "vps-base";
    const fwProfile = custom
      ? custom.fwbull_profile
      : isDocker || isPodman
        ? "containers"
        : "minimal";

    const isBtrfsPreset = flavor === "btrfs-secure";
    const fsType = custom?.filesystem || (isBtrfsPreset ? "btrfs" : "ext4");
    const btrfsSubvolsEnabled = custom ? custom.btrfs_subvolumes_enabled !== false : isBtrfsPreset;
    const kernelStr = `6.12.27-${custom?.kernel === "standard" || isBtrfsPreset ? "" : "cloud-"}${arch === "aarch64" ? "arm64" : "amd64"}`;
    const initialSnapshots =
      fsType === "btrfs" && btrfsSubvolsEnabled
        ? [
            {
              id: "20261215-160000-apt",
              created_at: "2026-12-15T16:00:00Z",
              trigger: "apt",
              description: "Pre-APT package transaction",
              kernel: kernelStr,
              readonly: true,
            },
            {
              id: "20261215-143000-initial",
              created_at: "2026-12-15T14:30:00Z",
              trigger: "manual",
              description: "Initial Monknux OS Btrfs baseline",
              kernel: kernelStr,
              readonly: true,
            },
          ]
        : [];

    return {
      origin: custom ? "installed" : "preset",
      hostname: custom?.hostname || "edge-node-01",
      username: custom?.username || "admin",
      arch: arch || "x86_64",
      flavor: custom ? (isDocker ? "baremetal-docker" : isPodman ? "baremetal-podman" : hasFw ? "baremetal-secure" : "baremetal-base") : flavor,
      locality: custom ? (LOCALITIES[custom.locality]?.code || "US") : "US",
      kernel: kernelStr,
      disk: custom?.disk || "/dev/vda",
      storageLayout: custom?.storage_layout || (isBtrfsPreset ? "entire-disk" : "gpt-cloud"),
      filesystem: fsType,
      btrfsSubvolsEnabled,
      snapshots: initialSnapshots,
      pendingFwConfirm: null,
      fwbullInstalled: hasFw,
      fwbullActive: hasFw,
      fwbullProfile: fwProfile,
      extraTcpPorts: custom ? parseExtraPorts(custom.extra_tcp_ports) : [],
      allowIps: isDocker || isPodman ? ["172.17.0.0/16"] : [],
      denyIps: ["198.51.100.77", "203.0.113.19"],
      sshPasswordAuth: custom ? !custom.disable_password_ssh : false,
      unattendedUpgrades: hasFw,
      apparmor: true,
      sysctlHardened: hasFw,
      dockerInstalled: isDocker,
      podmanInstalled: isPodman,
      rebootRequired: false,
      failedUnits: [],
      backups: {},
      cmdHistory: [],
      historyIdx: -1,
      topTimer: null,
      topPackets: 4821,
      topDrops: 139,
    };
  };

  let osState = createOsState("vps-docker", "x86_64", null);

  const osOutput = document.getElementById("os-output");
  const osScreen = document.getElementById("os-screen");
  const osPromptForm = document.getElementById("os-prompt-form");
  const osPromptLabel = document.getElementById("os-prompt-label");
  const osCmdInput = document.getElementById("os-cmd-input");
  const osTermTitle = document.getElementById("os-term-title");
  const osToolbarBadge = document.getElementById("os-toolbar-badge");
  const osOriginNote = document.getElementById("os-origin-note");
  const osFlavorSelect = document.getElementById("os-flavor-select");
  const osInspectorList = document.getElementById("os-inspector-list");
  const inspectorPorts = document.getElementById("inspector-ports");
  const inspectorBans = document.getElementById("inspector-bans");
  const fwbulltopOverlay = document.getElementById("fwbulltop-overlay");
  const fwbulltopBody = document.getElementById("fwbulltop-body");

  const getOpenPorts = () => {
    if (!osState.fwbullInstalled) return [22];
    const p = FWBULL_PROFILES[osState.fwbullProfile] || FWBULL_PROFILES.minimal;
    const set = new Set([...p.ports, ...osState.extraTcpPorts]);
    return Array.from(set).sort((a, b) => a - b);
  };

  const renderFwbullToml = (profileName, extraPorts, forceContainers) => {
    const p = FWBULL_PROFILES[profileName] || FWBULL_PROFILES.minimal;
    const containersOn = Boolean(forceContainers || p.containers);
    const ports = Array.from(new Set([22, ...p.ports, ...(extraPorts || [])])).sort((a, b) => a - b);
    const allow = Array.from(new Set([...(containersOn ? ["172.17.0.0/16"] : []), ...osState.allowIps]));
    const deny = osState.denyIps;
    return `# monknux-profile: ${profileName}
# Generated by Monknux OS ${VERSION} (powered by fwbull)

[general]
testing_mode = false
log_dropped_packets = true
log_prefix = "fwbull-drop: "

[ports]
tcp_in = [${ports.join(", ")}]
udp_in = [${p.udp.join(", ")}]
udp_out = [53, 67, 123]
icmp_in = true
icmp_out = true

[network]
table_name = "fwbull"
enable_ipv6 = true

[lists]
allow_ips = [${allow.map((x) => `"${x}"`).join(", ")}]
deny_ips = [${deny.map((x) => `"${x}"`).join(", ")}]

[lfd]
enabled = true
max_failures = ${p.maxFail}
temp_ban_secs = ${p.tempBan}
perm_block_enabled = true
perm_block_count = ${p.permCount}

[portscan]
enabled = true
max_scans = ${p.scans}
scan_window_secs = 60

[containers]
enabled = ${containersOn}
docker_support = ${containersOn}
custom_interfaces = ${containersOn ? '["podman*"]' : "[]"}
filter_forward = ${containersOn}`;
  };

  const computeDoctorChecks = (asRoot) => {
    const checks = [];
    const ok = (id, cat, msg) => checks.push({ id, category: cat, status: "ok", message: msg });
    const warn = (id, cat, msg, hint) => checks.push({ id, category: cat, status: "warn", message: msg, hint });
    const fail = (id, cat, msg, hint) => checks.push({ id, category: cat, status: "fail", message: msg, hint });

    if (!osState.fwbullInstalled) {
      warn("fw.installed", "firewall", "fwbull firewall is not installed", "Install monknux-firewall / fwbull.");
    } else {
      if (osState.fwbullActive) {
        ok("fw.service", "firewall", "fwbull.service is active");
      } else {
        fail("fw.service", "firewall", "fwbull.service is inactive", "Run `sudo monknuxctl fw reload` or `sudo systemctl start fwbull`.");
      }
      if (asRoot) {
        if (osState.fwbullActive) {
          ok("fw.nftables", "firewall", "nftables table `inet fwbull` is loaded");
        } else {
          fail("fw.nftables", "firewall", "nftables table `inet fwbull` is not active", "Run `sudo monknuxctl fw reload`.");
        }
        ok("fw.testing_mode", "firewall", "fwbull testing_mode is disabled (production mode)");
      } else {
        warn("fw.privileges", "firewall", "Skipped nftables & fwbull.toml inspection (not running as root)", "Re-run with `sudo monknuxctl doctor`.");
      }
    }

    if (asRoot) {
      ok("ssh.root_login", "ssh", "SSH root password login is disabled");
      if (osState.sshPasswordAuth) {
        warn("ssh.password_auth", "ssh", "SSH PasswordAuthentication is 'yes'", "Add an SSH public key and disable password auth.");
      } else {
        ok("ssh.password_auth", "ssh", "SSH PasswordAuthentication is disabled (key-only)");
      }
      ok("ssh.empty_passwords", "ssh", "SSH PermitEmptyPasswords is disabled");
    } else {
      warn("ssh.privileges", "ssh", "Skipped effective `sshd -T` inspection (not running as root)", "Re-run with `sudo monknuxctl doctor`.");
    }

    if (osState.unattendedUpgrades) {
      ok("updates.unattended", "updates", "Automatic security updates (unattended-upgrades) are enabled");
    } else {
      warn("updates.unattended", "updates", "unattended-upgrades is not installed", "Install monknux-firewall for automatic security patches.");
    }
    if (osState.rebootRequired) {
      warn("updates.reboot_required", "updates", "System reboot is required to finish applying updates", "Run `sudo reboot`.");
    } else {
      ok("updates.reboot_required", "updates", "No pending reboot required");
    }

    ok("kernel.apparmor", "kernel", "AppArmor LSM is enabled");
    if (osState.sysctlHardened) {
      ok("kernel.sysctl", "kernel", "Core kernel & network hardening sysctls are active");
    } else {
      warn("kernel.sysctl", "kernel", "Hardening sysctl(s) not enabled: kernel.kptr_restrict, kernel.dmesg_restrict", "Install monknux-firewall.");
    }

    if (osState.failedUnits.length === 0) {
      ok("system.systemd", "system", "No failed systemd units");
    } else {
      fail("system.systemd", "system", `Failed systemd unit(s): ${osState.failedUnits.join(", ")}`, "Inspect with `systemctl status`.");
    }
    ok("system.disk_root", "system", "Root filesystem usage is healthy (18%)");
    ok("system.swap", "system", "Swap/ZRAM is active (1 device(s))");

    if (osState.dockerInstalled) {
      ok("containers.docker_daemon", "containers", "Docker daemon.json enables log rotation and live-restore");
    }
    if (asRoot && (osState.dockerInstalled || osState.podmanInstalled) && osState.fwbullInstalled) {
      if (osState.fwbullProfile === "containers") {
        ok("containers.fwbull_antibypass", "containers", "fwbull container anti-bypass (`filter_forward`) is enabled");
      } else {
        warn("containers.fwbull_antibypass", "containers", "Container runtime detected but fwbull anti-bypass is not enabled", "Run `sudo monknuxctl fw profile containers`.");
      }
    }

    const summary = {
      ok: checks.filter((c) => c.status === "ok").length,
      warn: checks.filter((c) => c.status === "warn").length,
      fail: checks.filter((c) => c.status === "fail").length,
    };
    return { version: VERSION, hostname: osState.hostname, running_as_root: asRoot, summary, checks };
  };

  const appendLine = (text, cls = "") => {
    if (!osOutput) return;
    const div = document.createElement("div");
    div.className = `os-line ${cls}`.trim();
    div.textContent = text;
    osOutput.appendChild(div);
    if (osScreen) osScreen.scrollTop = osScreen.scrollHeight;
  };

  const appendHtmlLine = (html, cls = "") => {
    if (!osOutput) return;
    const div = document.createElement("div");
    div.className = `os-line ${cls}`.trim();
    div.innerHTML = html;
    osOutput.appendChild(div);
    if (osScreen) osScreen.scrollTop = osScreen.scrollHeight;
  };

  const renderOsTelemetry = () => {
    const doc = computeDoctorChecks(true);
    const scoreColor = doc.summary.fail > 0 ? "#f87171" : doc.summary.warn > 0 ? "#fbbf24" : "#4ade80";
    const runtime = osState.dockerInstalled && osState.podmanInstalled
      ? "Docker + Podman"
      : osState.dockerInstalled
        ? "Docker Engine"
        : osState.podmanInstalled
          ? "Podman (rootless)"
          : "None";

    if (osTermTitle) {
      osTermTitle.textContent = `ssh ${osState.username}@${osState.hostname} — Monknux OS ${VERSION} (${osState.arch})`;
    }
    if (osPromptLabel) {
      osPromptLabel.textContent = `${osState.username}@${osState.hostname}:~$`;
    }
    if (osToolbarBadge) {
      osToolbarBadge.textContent = `${osState.flavor} • ${osState.arch}`;
    }
    if (osOriginNote) {
      const dict = getDict();
      osOriginNote.textContent =
        osState.origin === "installed"
          ? dict.os_origin_installed || "Booted from your Installer Simulator configuration!"
          : dict.os_origin_preset || "Preset VPS Image (or run the Installer to boot your custom server)";
    }

    if (osInspectorList) {
      const rows = [
        ["Host", `${osState.username}@${osState.hostname}`],
        ["Arch / Kernel", `${osState.arch} (${osState.kernel})`],
        ["Flavor", osState.flavor],
        ["Firewall", osState.fwbullInstalled ? `fwbull (${osState.fwbullActive ? osState.fwbullProfile : "STOPPED"})` : "not installed"],
        ["Containers", runtime],
        ["SSH Auth", osState.sshPasswordAuth ? "Key + Password" : "Key-only (hardened)"],
        ["Doctor Score", `${doc.summary.ok} ok / ${doc.summary.warn} warn / ${doc.summary.fail} fail`],
      ];
      osInspectorList.innerHTML = rows
        .map(
          ([k, v], i) =>
            `<div class="inspector-row"><dt>${esc(k)}</dt><dd ${i === rows.length - 1 ? `style="color:${scoreColor}"` : ""}>${esc(v)}</dd></div>`
        )
        .join("");
    }

    if (inspectorPorts) {
      const ports = getOpenPorts();
      inspectorPorts.innerHTML = ports.map((p) => `<span class="port-tag">${p}/tcp</span>`).join("");
    }

    if (inspectorBans) {
      inspectorBans.innerHTML = osState.denyIps.length
        ? osState.denyIps.map((ip) => `<span class="ban-tag">${esc(ip)}</span>`).join("")
        : `<span class="os-line-muted">None</span>`;
    }
  };

  const printMotd = () => {
    const fwHtml = osState.fwbullInstalled
      ? osState.fwbullActive
        ? `<span class="os-badge-ok">fwbull (active)</span> <span class="os-tok-dim">— profile:</span> <span class="os-tok-str">${esc(osState.fwbullProfile)}</span>`
        : `<span class="os-badge-fail">fwbull (inactive)</span> <span class="os-tok-dim">— profile:</span> <span class="os-tok-str">${esc(osState.fwbullProfile)}</span>`
      : `<span class="os-tok-dim">not installed</span>`;
    const banner = [
      "  __  __             _                      ___  ____  ",
      " |  \\/  | ___  _ __ | | ___ __  _   ___  __/ _ \\/ ___| ",
      " | |\\/| |/ _ \\| '_ \\| |/ / '_ \\| | | \\ \\/ / | | \\___ \\ ",
      " | |  | | (_) | | | |   <| | | | |_| |>  <| |_| |___) |",
      " |_|  |_|\\___/|_| |_|_|\\_\\_| |_|\\__,_/_/\\_\\\\___/|____/ ",
    ].join("\n");
    appendLine("");
    appendLine(banner, "os-line-brand");
    appendLine("");
    appendHtmlLine(
      `  <span class="os-line-cmd">Monknux OS ${esc(VERSION)}</span> <span class="os-tok-dim">(Debian 13 Trixie Minimal Server — ${esc(osState.arch)})</span>`
    );
    appendLine("");
    appendHtmlLine(
      `  <span class="os-tok-key">Flavor:  </span> <span class="os-tok-str">${esc(osState.flavor)}</span>   <span class="os-tok-dim">|</span>   <span class="os-tok-key">Load:</span> 0.08 0.11 0.09`
    );
    appendHtmlLine(
      `  <span class="os-tok-key">Memory:  </span> 284/4096 MiB <span class="os-tok-dim">(7%)</span>   <span class="os-tok-dim">|</span>   <span class="os-tok-key">Disk (/):</span> 2.1G/39G <span class="os-tok-dim">(6%, ${esc(osState.filesystem)})</span>`
    );
    appendHtmlLine(`  <span class="os-tok-key">Firewall:</span> ${fwHtml}`);
    appendLine("");
    appendHtmlLine(
      `  <span class="os-tok-dim">Commands:</span> <span class="os-tok-key">'monknuxctl status'</span> <span class="os-tok-dim">|</span> <span class="os-tok-key">'sudo monknuxctl doctor'</span> <span class="os-tok-dim">|</span> <span class="os-tok-key">'sudo fwbulltop'</span> <span class="os-tok-dim">|</span> <span class="os-tok-key">'help'</span>`
    );
    appendLine("");
  };

  const renderFwbulltopFrame = () => {
    if (!fwbulltopBody) return;
    osState.topPackets += Math.floor(Math.random() * 19) + 5;
    osState.topDrops += Math.floor(Math.random() * 3);
    const now = new Date().toISOString().replace("T", " ").slice(0, 19);
    const ports = getOpenPorts().join(", ");
    fwbulltopBody.textContent = `Host: ${osState.hostname} (${osState.arch})   Profile: ${osState.fwbullProfile}   Time: ${now} UTC
Table: inet fwbull [${osState.fwbullActive ? "ACTIVE" : "INACTIVE"}]   IPv6: enabled   Anti-Bypass: ${osState.fwbullProfile === "containers" ? "ON (filter_forward)" : "OFF"}
---------------------------------------------------------------------------
COUNTERS (Simulated Live Telemetry)
  Accepted packets:  ${String(osState.topPackets).padEnd(10)}   Dropped packets: ${osState.topDrops}
  Inbound TCP open:  [${ports}]
  Allowed CIDRs:     [${osState.allowIps.join(", ") || "none"}]

RECENT LFD / PORTSCAN BLOCKS (${osState.denyIps.length} active)
  IP ADDRESS          REASON                        ACTION
${osState.denyIps.map((ip, i) => `  ${ip.padEnd(20)}${(i === 0 ? "SSH brute-force (5/300s)" : i === 1 ? "Portscan (ports 23,445,3389)" : "Manual monknuxctl deny-ip").padEnd(30)}DROP (nft set deny_v4)`).join("\n")}

Press [q] or click "Quit [q]" to return to the Monknux OS shell.`;
  };

  const openFwbulltop = () => {
    if (!fwbulltopOverlay) return;
    fwbulltopOverlay.hidden = false;
    renderFwbulltopFrame();
    if (osState.topTimer) window.clearInterval(osState.topTimer);
    osState.topTimer = window.setInterval(renderFwbulltopFrame, 1200);
  };

  const closeFwbulltop = () => {
    if (!fwbulltopOverlay) return;
    fwbulltopOverlay.hidden = true;
    if (osState.topTimer) {
      window.clearInterval(osState.topTimer);
      osState.topTimer = null;
    }
    osCmdInput?.focus();
  };

  document.getElementById("btn-fwbulltop-quit")?.addEventListener("click", closeFwbulltop);
  document.addEventListener("keydown", (e) => {
    if (!fwbulltopOverlay?.hidden && (e.key === "q" || e.key === "Q" || e.key === "Escape")) {
      e.preventDefault();
      closeFwbulltop();
    }
  });

  const isValidIpOrCidr = (raw) => /^(\d{1,3}\.){3}\d{1,3}(\/\d{1,2})?$/.test(raw) || /^[0-9a-fA-F:]+(\/\d{1,3})?$/.test(raw);

  const runShellCommand = (rawInput) => {
    const trimmed = rawInput.trim();
    if (!trimmed) return;
    osState.cmdHistory.push(trimmed);
    osState.historyIdx = osState.cmdHistory.length;

    appendLine(`${osState.username}@${osState.hostname}:~$ ${trimmed}`, "os-line-cmd");

    const tokens = trimmed.match(/(?:[^\s"]+|"[^"]*")+/g) || [];
    const cleanTokens = tokens.map((t) => t.replace(/^"(.*)"$/, "$1"));

    let asRoot = false;
    let args = cleanTokens;
    if (args[0] === "sudo") {
      asRoot = true;
      args = args.slice(1);
    }
    if (args.length === 0) return;

    const cmd = args[0];

    if (cmd === "clear") {
      if (osOutput) osOutput.innerHTML = "";
      return;
    }

    if (cmd === "motd") {
      printMotd();
      return;
    }

    if (cmd === "reboot") {
      rebootOsTerminal();
      return;
    }

    if (cmd === "help") {
      appendHtmlLine(`<span class="os-tok-brand">Available simulated commands in Monknux OS ${esc(VERSION)}</span>`);
      appendLine("");
      appendHtmlLine(`  <span class="os-tok-val">Monknux CLI:</span>`);
      const cliHelp = [
        ["monknuxctl status [--json]", "System, flavor, firewall & runtime overview"],
        ["sudo monknuxctl doctor [--json] [--strict]", "Security & health posture audit"],
        ["sudo monknuxctl fw status | audit | reload | top", "Firewall inspection & live TUI"],
        ["sudo monknuxctl fw profile <p> [--confirm 15]", "Apply profile with anti-lockout timer"],
        ["sudo monknuxctl fw confirm", "Confirm pending profile & cancel rollback"],
        ["sudo monknuxctl fw allow-ip|deny-ip <IP/CIDR>", "Manage persistent nftables allow/deny"],
        ["monknuxctl snapshot list [--json]", "List Btrfs snapshots (try btrfs-secure)"],
        ["sudo monknuxctl snapshot create|rollback|delete", "Manage & roll back Btrfs snapshots"],
        ["monknuxctl module list | enable docker|podman", "Inspect or install container runtimes"],
        ["sudo monknuxctl config export|restore", "0600 backup & restore archives"],
        ["monknuxctl harden | backup", "Optional packages (security rules, encrypted backups)"],
        ["monknux-install --validate install.yaml [--json]", "Rootless CI/GitOps schema validation"],
      ];
      for (const [c, desc] of cliHelp) {
        appendHtmlLine(`    <span class="os-tok-key">${esc(c.padEnd(50))}</span> <span class="os-tok-dim">${esc(desc)}</span>`);
      }
      appendLine("");
      appendHtmlLine(`  <span class="os-tok-val">Linux &amp; System Inspection:</span>`);
      appendHtmlLine(`    <span class="os-tok-str">uname -a, hostname, whoami, uptime, date, lsblk, df -h, free -h, ip a, ss -tulpn</span>`);
      appendHtmlLine(`    <span class="os-tok-str">systemctl status|stop|start fwbull, docker ps, podman ps, apt update, sudo apt upgrade</span>`);
      appendHtmlLine(`    <span class="os-tok-str">cat /etc/os-release | /etc/fwbull/fwbull.toml | /etc/docker/daemon.json</span>`);
      appendHtmlLine(`    <span class="os-tok-dim">motd, clear, reboot</span>`);
      return;
    }

    if (cmd === "whoami") {
      appendLine(asRoot ? "root" : osState.username);
      return;
    }

    if (cmd === "hostname") {
      appendLine(osState.hostname);
      return;
    }

    if (cmd === "date") {
      appendLine(new Date().toUTCString());
      return;
    }

    if (cmd === "uptime") {
      appendLine(" 14:22:18 up 3 days,  4:17,  1 user,  load average: 0.08, 0.11, 0.09");
      return;
    }

    if (cmd === "uname") {
      appendLine(`Linux ${osState.hostname} ${osState.kernel} #1 SMP PREEMPT_DYNAMIC Debian 13 ${osState.arch} GNU/Linux`);
      return;
    }

    if (cmd === "free") {
      appendLine(`               total        used        free      shared  buff/cache   available
Mem:           3.9Gi       284Mi       3.2Gi       8.0Mi       452Mi       3.5Gi
Swap:          2.0Gi          0B       2.0Gi   (zram0 zstd)`);
      return;
    }

    if (cmd === "df") {
      appendLine(`Filesystem      Size  Used Avail Use% Mounted on
${osState.disk}2         39G  2.1G   35G   6% /
${osState.disk}1        511M  6.4M  505M   2% /boot/efi
tmpfs           2.0G     0  2.0G   0% /dev/shm`);
      return;
    }

    if (cmd === "lsblk") {
      const diskName = osState.disk.replace("/dev/", "");
      if (osState.storageLayout === "lvm" || osState.storageLayout === "luks-lvm") {
        appendLine(`NAME                      MAJ:MIN RM  SIZE RO TYPE  MOUNTPOINTS
${diskName}                       254:0    0   40G  0 disk
├─${diskName}1                    254:1    0  512M  0 part  /boot/efi
└─${diskName}2                    254:2    0 39.5G  0 part
  ${osState.storageLayout === "luks-lvm" ? "└─cryptroot (LUKS2)     253:0    0 39.5G  0 crypt" : "├─monknux--vg-root      253:0    0 33.5G  0 lvm   /"}
  ${osState.storageLayout === "luks-lvm" ? "  ├─monknux--vg-root    253:1    0 33.5G  0 lvm   /" : "└─monknux--vg-var       253:1    0    6G  0 lvm   /var"}
zram0                     252:0    0    2G  0 disk  [SWAP]`);
      } else {
        appendLine(`NAME   MAJ:MIN RM  SIZE RO TYPE MOUNTPOINTS
${diskName}    254:0    0   40G  0 disk
├─${diskName}1 254:1    0  512M  0 part /boot/efi
└─${diskName}2 254:2    0 39.5G  0 part /
zram0  252:0    0    2G  0 disk [SWAP]`);
      }
      return;
    }

    if (cmd === "ip") {
      appendLine(`1: lo: <LOOPBACK,UP,LOWER_UP> mtu 65536
    inet 127.0.0.1/8 scope host lo
2: ens3: <BROADCAST,MULTICAST,UP,LOWER_UP> mtu 1500
    inet 10.20.0.42/24 brd 10.20.0.255 scope global ens3${osState.dockerInstalled ? "\n3: docker0: <NO-CARRIER,BROADCAST,MULTICAST,UP> mtu 1500\n    inet 172.17.0.1/16 brd 172.17.255.255 scope global docker0" : ""}`);
      return;
    }

    if (cmd === "ss") {
      appendLine(`Netid State  Local Address:Port   Process
tcp   LISTEN 0.0.0.0:22           users:(("sshd",pid=612,fd=3))
tcp   LISTEN [::]:22              users:(("sshd",pid=612,fd=4))${osState.dockerInstalled ? '\ntcp   LISTEN 0.0.0.0:443          users:(("docker-proxy",pid=1142,fd=4))' : ""}`);
      return;
    }

    if (cmd === "ls") {
      const target = args[1] || ".";
      if (target === "/root") {
        const files = Object.keys(osState.backups);
        appendLine(files.length ? files.join("  ") : "(empty — run `sudo monknuxctl config export /root/backup.tar.gz`)");
      } else {
        appendLine("README.txt  .ssh/");
      }
      return;
    }

    if (cmd === "cat") {
      const p = args[1] || "";
      if (p === "/etc/os-release") {
        appendLine(`PRETTY_NAME="Monknux OS ${VERSION} (Debian 13 Trixie Minimal Server)"
NAME="Monknux OS"
VERSION_ID="${VERSION}"
VERSION="${VERSION} (Trixie)"
ID=monknux
ID_LIKE=debian
HOME_URL="https://monknux.monkey.eng.br/"
LOGO=monknux`);
      } else if (p === "/etc/fwbull/fwbull.toml") {
        if (!osState.fwbullInstalled) {
          appendLine("cat: /etc/fwbull/fwbull.toml: No such file or directory", "os-line-fail");
        } else {
          appendLine(renderFwbullToml(osState.fwbullProfile, osState.extraTcpPorts, osState.fwbullProfile === "containers"));
        }
      } else if (p === "/etc/docker/daemon.json") {
        if (!osState.dockerInstalled) {
          appendLine("cat: /etc/docker/daemon.json: No such file or directory", "os-line-fail");
        } else {
          appendLine(`{\n  "log-driver": "json-file",\n  "log-opts": {\n    "max-size": "10m",\n    "max-file": "3"\n  },\n  "live-restore": true\n}`);
        }
      } else if (p === "/etc/ssh/sshd_config.d/99-monknux-hardening.conf") {
        appendLine(`# Monknux OS SSH hardening drop-in
PermitRootLogin prohibit-password
PubkeyAuthentication yes
PasswordAuthentication ${osState.sshPasswordAuth ? "yes" : "no"}
PermitEmptyPasswords no
KbdInteractiveAuthentication no
X11Forwarding no
LoginGraceTime 30
MaxAuthTries 4`);
      } else if (p === "/etc/sysctl.d/99-monknux-security.conf") {
        appendLine(`net.ipv4.tcp_syncookies = 1
net.ipv4.tcp_rfc1337 = 1
net.ipv4.conf.all.rp_filter = 2
kernel.kptr_restrict = 1
kernel.dmesg_restrict = 1
kernel.unprivileged_bpf_disabled = 1
fs.protected_hardlinks = 1
fs.protected_symlinks = 1`);
      } else if (p === "/etc/apt/sources.list.d/monknux.sources") {
        appendLine(`Types: deb
URIs: https://apt.monknux.monkey.eng.br
Suites: trixie
Components: main
Signed-By: /usr/share/keyrings/monknux-archive-keyring.asc`);
      } else {
        appendLine(`cat: ${p || "(missing path)"}: No such file in simulated filesystem (try /etc/os-release, /etc/fwbull/fwbull.toml, or /etc/apt/sources.list.d/monknux.sources)`, "os-line-muted");
      }
      return;
    }

    if (cmd === "apt" && args[1] === "update") {
      appendLine(`Hit:1 http://deb.debian.org/debian trixie InRelease
Hit:2 http://deb.debian.org/debian trixie-updates InRelease
Hit:3 http://security.debian.org/debian-security trixie-security InRelease
Hit:4 https://apt.monknux.monkey.eng.br trixie InRelease
Reading package lists... Done
All packages are up to date.`, "os-line-ok");
      return;
    }

    if (cmd === "apt" && args[1] === "upgrade") {
      if (!asRoot) {
        appendLine("E: Could not open lock file /var/lib/dpkg/lock-frontend (run with sudo).", "os-line-fail");
        return;
      }
      if (osState.filesystem === "btrfs" && osState.btrfsSubvolsEnabled) {
        const now = new Date();
        const pad = (n) => String(n).padStart(2, "0");
        const id = `${now.getUTCFullYear()}${pad(now.getUTCMonth() + 1)}${pad(now.getUTCDate())}-${pad(now.getUTCHours())}${pad(now.getUTCMinutes())}${pad(now.getUTCSeconds())}-apt`;
        osState.snapshots.unshift({
          id,
          created_at: now.toISOString().replace(/\.\d{3}Z$/, "Z"),
          trigger: "apt",
          description: "Pre-APT package transaction",
          kernel: osState.kernel,
          readonly: true,
        });
        appendLine(`[monknux] Created pre-APT Btrfs snapshot: ${id}`, "os-line-cyan");
      }
      appendLine(`Reading package lists... Done
Building dependency tree... Done
Calculating upgrade... Done
0 upgraded, 0 newly installed, 0 to remove and 0 not upgraded.`, "os-line-ok");
      return;
    }

    if (cmd === "monknux-install" && args.includes("--validate")) {
      const idx = args.indexOf("--validate");
      const targetFile = args[idx + 1] || "install.yaml";
      const jsonOut = args.includes("--json");
      const summary = {
        valid: true,
        file: targetFile,
        monknux_version: VERSION,
        hostname: inst.hostname,
        disk: inst.disk,
        storage_layout: inst.storage_layout,
        filesystem: inst.filesystem,
        btrfs_compress: inst.filesystem === "btrfs" ? inst.btrfs_compress : null,
        btrfs_subvolumes:
          inst.filesystem === "btrfs" && inst.btrfs_subvolumes_enabled
            ? ["@ (/)", "@home (/home)", "@var-log (/var/log)", "@var-cache (/var/cache)", "@var-lib-docker (/var/lib/docker)", "@snapshots (/.snapshots)"]
            : [],
        username: inst.username,
        firewall: inst.firewall,
        fwbull_profile: inst.fwbull_profile,
        container_runtime: inst.container_runtime,
      };
      if (jsonOut) {
        appendLine(JSON.stringify(summary, null, 2), "os-line-cyan");
      } else {
        appendLine(`OK: ${targetFile} is a valid Monknux OS ${VERSION} install manifest (rootless check).
  Hostname:   ${summary.hostname}
  Storage:    ${summary.disk} (${summary.storage_layout}, ${summary.filesystem})${summary.btrfs_subvolumes.length ? `\n  Btrfs:      ${summary.btrfs_subvolumes.join(", ")} [compress=${summary.btrfs_compress}]` : ""}
  User:       ${summary.username}
  Firewall:   ${summary.firewall ? `fwbull (${summary.fwbull_profile})` : "disabled"}
  Containers: ${summary.container_runtime}`, "os-line-ok");
      }
      return;
    }

    if (cmd === "docker") {
      if (!osState.dockerInstalled) {
        appendLine("bash: docker: command not found (install via `sudo monknuxctl module enable docker`)", "os-line-warn");
      } else {
        appendLine(`CONTAINER ID   IMAGE                  STATUS          PORTS                   NAMES
a91e4f02c81b   caddy:2-alpine         Up 3 days       0.0.0.0:443->443/tcp    edge-proxy
7c30bd19e411   postgres:17-alpine     Up 3 days       127.0.0.1:5432->5432    app-db`);
      }
      return;
    }

    if (cmd === "podman") {
      if (!osState.podmanInstalled) {
        appendLine("bash: podman: command not found (install via `sudo monknuxctl module enable podman`)", "os-line-warn");
      } else {
        appendLine(`CONTAINER ID  IMAGE                        STATUS      PORTS                 NAMES
4b81ac92e109  docker.io/library/caddy:2    Up 3 days   0.0.0.0:443->443/tcp  systemd-caddy`);
      }
      return;
    }

    if (cmd === "systemctl") {
      if (args[1] === "--failed") {
        appendLine(osState.failedUnits.length ? osState.failedUnits.join("\n") : "0 loaded units listed.", "os-line-ok");
      } else if (args[1] === "stop" && args[2]?.startsWith("fwbull")) {
        if (!asRoot) { appendLine("Permission denied: run with sudo.", "os-line-fail"); return; }
        osState.fwbullActive = false;
        renderOsTelemetry();
        appendLine("Stopped fwbull.service. (Try `sudo monknuxctl doctor` to see it detected!)", "os-line-warn");
      } else if ((args[1] === "start" || args[1] === "restart") && args[2]?.startsWith("fwbull")) {
        if (!asRoot) { appendLine("Permission denied: run with sudo.", "os-line-fail"); return; }
        if (!osState.fwbullInstalled) { appendLine("Unit fwbull.service could not be found.", "os-line-fail"); return; }
        osState.fwbullActive = true;
        renderOsTelemetry();
        appendLine("Started fwbull.service — nftables table `inet fwbull` active.", "os-line-ok");
      } else if (args[1] === "status" && args[2]?.startsWith("fwbull")) {
        appendLine(`● fwbull.service - fwbull Rust nftables Firewall & LFD
     Loaded: loaded (/lib/systemd/system/fwbull.service; enabled)
     Active: ${osState.fwbullActive ? "active (running)" : "inactive (dead)"}`);
      } else {
        appendLine("Simulated systemctl supports: status fwbull, stop fwbull, start fwbull, --failed", "os-line-muted");
      }
      return;
    }

    if (cmd === "fwbulltop") {
      if (!asRoot) {
        appendLine("fwbulltop requires root privileges — run `sudo fwbulltop`.", "os-line-fail");
        return;
      }
      if (!osState.fwbullInstalled) {
        appendLine("fwbull is not installed on this flavor.", "os-line-warn");
        return;
      }
      openFwbulltop();
      return;
    }

    if (cmd === "monknuxctl") {
      const sub = args[1];

      if (sub === "status") {
        const jsonFlag = args.includes("--json");
        const snap = {
          os: `Monknux OS ${VERSION} (Debian 13 Trixie Minimal Server)`,
          version: VERSION,
          flavor: osState.flavor,
          locality: osState.locality,
          hostname: osState.hostname,
          kernel: osState.kernel,
          fwbull_version: osState.fwbullInstalled ? "fwbull 0.5.0" : null,
          fwbull_service: osState.fwbullActive ? "active" : "inactive",
          fwbull_nft_active: osState.fwbullActive,
          docker_version: osState.dockerInstalled ? "Docker version 28.1.1" : null,
          podman_version: osState.podmanInstalled ? "podman version 5.4.2" : null,
        };
        if (jsonFlag) {
          appendLine(JSON.stringify(snap, null, 2), "os-line-cyan");
        } else {
          appendHtmlLine(`<span class="os-tok-brand">Monknux OS System Status</span>`);
          appendHtmlLine(`  <span class="os-tok-key">OS:      </span> ${esc(snap.os)}`);
          appendHtmlLine(`  <span class="os-tok-key">Version: </span> <span class="os-tok-str">${esc(snap.version)}</span>`);
          appendHtmlLine(`  <span class="os-tok-key">Flavor:  </span> <span class="os-tok-str">${esc(snap.flavor)}</span>`);
          appendHtmlLine(`  <span class="os-tok-key">Locality:</span> ${esc(snap.locality)}`);
          appendHtmlLine(`  <span class="os-tok-key">Hostname:</span> ${esc(snap.hostname)}`);
          appendHtmlLine(`  <span class="os-tok-key">Kernel:  </span> <span class="os-tok-dim">${esc(snap.kernel)}</span>`);
          appendHtmlLine(
            `  <span class="os-tok-key">Firewall:</span> ${
              snap.fwbull_version
                ? `${esc(snap.fwbull_version)} <span class="os-tok-dim">(service:</span> ${snap.fwbull_service === "active" ? `<span class="os-badge-ok">active</span>` : `<span class="os-badge-fail">${esc(snap.fwbull_service)}</span>`}<span class="os-tok-dim">, nft table:</span> ${snap.fwbull_nft_active ? `<span class="os-badge-ok">ACTIVE</span>` : `<span class="os-badge-fail">inactive</span>`}<span class="os-tok-dim">)</span>`
                : `<span class="os-tok-dim">fwbull not installed</span>`
            }`
          );
          appendHtmlLine(`  <span class="os-tok-key">Docker:  </span> ${snap.docker_version ? esc(snap.docker_version) : `<span class="os-tok-dim">not installed</span>`}`);
          appendHtmlLine(`  <span class="os-tok-key">Podman:  </span> ${snap.podman_version ? esc(snap.podman_version) : `<span class="os-tok-dim">not installed</span>`}`);
        }
        return;
      }

      if (sub === "doctor") {
        const jsonFlag = args.includes("--json");
        const strictFlag = args.includes("--strict");
        const report = computeDoctorChecks(asRoot);
        if (jsonFlag) {
          appendLine(JSON.stringify(report, null, 2), "os-line-cyan");
        } else {
          appendHtmlLine(
            `<span class="os-tok-brand">Monknux OS ${esc(report.version)} Security &amp; Health Doctor</span> <span class="os-tok-dim">(host:</span> <span class="os-tok-key">${esc(report.hostname)}</span><span class="os-tok-dim">)</span>`
          );
          appendLine("------------------------------------------------------------", "os-line-muted");
          for (const c of report.checks) {
            const tag = c.status === "ok" ? " OK " : c.status === "warn" ? "WARN" : "FAIL";
            const badgeCls = c.status === "ok" ? "os-badge-ok" : c.status === "warn" ? "os-badge-warn" : "os-badge-fail";
            appendHtmlLine(
              `<span class="${badgeCls}">[${tag}]</span> <span class="os-tok-cat">${esc(c.category.padEnd(10))}</span> ${esc(c.message)}`
            );
            if (c.hint) appendHtmlLine(`       <span class="os-tok-dim">-&gt; ${esc(c.hint)}</span>`);
          }
          appendLine("------------------------------------------------------------", "os-line-muted");
          appendHtmlLine(
            `<span class="os-tok-dim">Summary:</span> <span class="os-badge-ok">${report.summary.ok} ok</span><span class="os-tok-dim">,</span> <span class="${report.summary.warn > 0 ? "os-badge-warn" : "os-tok-dim"}">${report.summary.warn} warning(s)</span><span class="os-tok-dim">,</span> <span class="${report.summary.fail > 0 ? "os-badge-fail" : "os-tok-dim"}">${report.summary.fail} failed</span>`
          );
          if (report.summary.fail > 0 || (strictFlag && report.summary.warn > 0)) {
            appendLine(`(exit code 1${strictFlag ? " — --strict" : ""})`, "os-line-fail");
          }
        }
        return;
      }

      if (sub === "fw") {
        const action = args[2];
        if (action === "top") {
          if (!asRoot) { appendLine("Permission denied: run with sudo.", "os-line-fail"); return; }
          openFwbulltop();
          return;
        }
        if (action === "render") {
          const prof = args[3] || "minimal";
          if (!FWBULL_PROFILES[prof]) { appendLine(`Unknown profile '${prof}'. Use: minimal, web, containers, bastion.`, "os-line-fail"); return; }
          appendLine(renderFwbullToml(prof, [], args.includes("--containers")));
          return;
        }
        if (!asRoot) {
          appendLine("Error: `monknuxctl fw` requires root privileges (use `sudo`).", "os-line-fail");
          return;
        }
        if (!osState.fwbullInstalled) {
          appendLine("Error: fwbull is not installed on this image.", "os-line-fail");
          return;
        }
        if (action === "status") {
          appendLine(`fwbull.service: ${osState.fwbullActive ? "active" : "inactive"} | profile: ${osState.fwbullProfile} | open TCP: [${getOpenPorts().join(", ")}] | blocked IPs: ${osState.denyIps.length}`, "os-line-ok");
        } else if (action === "audit") {
          appendLine(`Auditing listening sockets against /etc/fwbull/fwbull.toml (${osState.fwbullProfile})...
  0.0.0.0:22   (sshd)         -> ALLOWED by tcp_in${osState.dockerInstalled ? "\n  0.0.0.0:443  (docker-proxy) -> PROTECTED by filter_forward" : ""}
Audit passed: 0 unprotected public sockets.`, "os-line-ok");
        } else if (action === "reload") {
          osState.fwbullActive = true;
          renderOsTelemetry();
          appendLine("Reloaded nftables table `inet fwbull` from /etc/fwbull/fwbull.toml.", "os-line-ok");
        } else if (action === "profile") {
          const prof = args[3];
          if (!FWBULL_PROFILES[prof]) {
            appendLine("Usage: sudo monknuxctl fw profile <minimal|web|containers|bastion> [--extra-tcp 8080,8443] [--confirm 60]", "os-line-fail");
            return;
          }
          const extraIdx = args.indexOf("--extra-tcp");
          const extra = extraIdx >= 0 && args[extraIdx + 1] ? parseExtraPorts(args[extraIdx + 1]) : [];
          const confirmIdx = args.indexOf("--confirm");
          if (confirmIdx >= 0) {
            const secs = Number(args[confirmIdx + 1]);
            if (!Number.isInteger(secs) || secs < 5 || secs > 600) {
              appendLine("Error: --confirm timeout must be between 5 and 600 seconds.", "os-line-fail");
              return;
            }
            if (osState.pendingFwConfirm) {
              appendLine(`Error: confirmation timer already pending for '${osState.pendingFwConfirm.targetProfile}'. Run \`sudo monknuxctl fw confirm\` first.`, "os-line-fail");
              return;
            }
            const prevProfile = osState.fwbullProfile;
            const prevPorts = [...osState.extraTcpPorts];
            osState.fwbullProfile = prof;
            osState.extraTcpPorts = extra;
            osState.fwbullActive = true;
            renderOsTelemetry();
            const timerId = window.setTimeout(() => {
              if (!osState.pendingFwConfirm) return;
              osState.fwbullProfile = prevProfile;
              osState.extraTcpPorts = prevPorts;
              osState.pendingFwConfirm = null;
              renderOsTelemetry();
              appendLine(`[anti-lockout] Firewall profile '${prof}' was not confirmed within ${secs}s — automatically rolled back to '${prevProfile}' and restarted fwbull.`, "os-line-warn");
            }, secs * 1000);
            osState.pendingFwConfirm = { prevProfile, prevPorts, targetProfile: prof, timerId };
            appendLine(`Applied fwbull profile '${prof}' (open TCP: [${getOpenPorts().join(", ")}]).`, "os-line-ok");
            appendLine(`ANTI-LOCKOUT TIMER ACTIVE: Rolling back to '${prevProfile}' in ${secs}s unless confirmed.\nRun \`sudo monknuxctl fw confirm\` before timeout to persist.`, "os-line-warn");
            return;
          }
          osState.fwbullProfile = prof;
          osState.extraTcpPorts = extra;
          osState.fwbullActive = true;
          renderOsTelemetry();
          appendLine(`Applied fwbull profile '${prof}' (open TCP: [${getOpenPorts().join(", ")}]) and restarted fwbull.service.`, "os-line-ok");
        } else if (action === "confirm") {
          if (!osState.pendingFwConfirm) {
            appendLine("No pending firewall confirmation timer is active.", "os-line-muted");
            return;
          }
          const targetProf = osState.pendingFwConfirm.targetProfile;
          window.clearTimeout(osState.pendingFwConfirm.timerId);
          osState.pendingFwConfirm = null;
          appendLine(`Confirmed firewall profile '${targetProf}'. Anti-lockout rollback timer cancelled.`, "os-line-ok");
        } else if (action === "allow-ip" || action === "deny-ip") {
          const ip = args[3];
          if (!ip || !isValidIpOrCidr(ip)) {
            appendLine(`Error: invalid IP or CIDR '${ip || ""}'.`, "os-line-fail");
            return;
          }
          if (action === "allow-ip") {
            if (!osState.allowIps.includes(ip)) osState.allowIps.push(ip);
            osState.denyIps = osState.denyIps.filter((x) => x !== ip);
            appendLine(`Allowed ${ip} permanently in fwbull allow_ips.`, "os-line-ok");
          } else {
            if (!osState.denyIps.includes(ip)) osState.denyIps.push(ip);
            osState.allowIps = osState.allowIps.filter((x) => x !== ip);
            appendLine(`Banned ${ip} permanently in nftables set deny_v4.`, "os-line-warn");
          }
          renderOsTelemetry();
        } else {
          appendLine("Usage: monknuxctl fw <status|top|audit|reload|profile|confirm|render|allow-ip|deny-ip>", "os-line-muted");
        }
        return;
      }

      if (sub === "snapshot") {
        const action = args[2];
        const isBtrfs = osState.filesystem === "btrfs" && osState.btrfsSubvolsEnabled;
        if (action === "list") {
          const jsonFlag = args.includes("--json");
          if (jsonFlag) {
            appendLine(
              JSON.stringify(
                {
                  btrfs_root: isBtrfs,
                  snapshots_dir: "/.snapshots",
                  snapshots: isBtrfs ? osState.snapshots : [],
                },
                null,
                2
              ),
              "os-line-cyan"
            );
            return;
          }
          if (!isBtrfs) {
            appendLine("Root filesystem is not Btrfs. Switch flavor to `btrfs-secure` (or install with Btrfs) to test snapshots & rollbacks.", "os-line-warn");
            return;
          }
          if (!osState.snapshots.length) {
            appendLine("No Btrfs snapshots found in /.snapshots.", "os-line-muted");
            return;
          }
          const header = `${"ID".padEnd(28)}  ${"CREATED (UTC)".padEnd(20)}  ${"TRIGGER".padEnd(12)}  MODE  DESCRIPTION`;
          appendLine(header, "os-line-muted");
          for (const s of osState.snapshots) {
            const trigCls = s.trigger === "apt" ? "os-tok-val" : s.trigger === "pre-rollback" ? "os-badge-warn" : "os-tok-str";
            const modeCls = s.readonly ? "os-badge-ok" : "os-badge-warn";
            appendHtmlLine(
              `<span class="os-tok-key">${esc(s.id.padEnd(28))}</span>  <span class="os-tok-dim">${esc(s.created_at.padEnd(20))}</span>  <span class="${trigCls}">${esc(s.trigger.padEnd(12))}</span>  <span class="${modeCls}">${esc((s.readonly ? "ro" : "rw").padEnd(4))}</span>  ${esc(s.description)}`
            );
          }
          return;
        }
        if (!asRoot) {
          appendLine("Error: `monknuxctl snapshot` write actions require root privileges (use `sudo`).", "os-line-fail");
          return;
        }
        if (!isBtrfs) {
          appendLine("Error: root filesystem '/' is not Btrfs (switch flavor to `btrfs-secure` or install with Btrfs).", "os-line-fail");
          return;
        }
        if (action === "create") {
          const dIdx = args.indexOf("--description");
          const desc = dIdx >= 0 && args[dIdx + 1] ? args.slice(dIdx + 1).join(" ").replace(/^["']|["']$/g, "") : "manual snapshot";
          const now = new Date();
          const pad = (n) => String(n).padStart(2, "0");
          const slug = desc.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "").slice(0, 20) || "manual";
          const id = `${now.getUTCFullYear()}${pad(now.getUTCMonth() + 1)}${pad(now.getUTCDate())}-${pad(now.getUTCHours())}${pad(now.getUTCMinutes())}${pad(now.getUTCSeconds())}-${slug}`;
          osState.snapshots.unshift({
            id,
            created_at: now.toISOString().replace(/\.\d{3}Z$/, "Z"),
            trigger: "manual",
            description: desc,
            kernel: osState.kernel,
            readonly: !args.includes("--writable"),
          });
          appendLine(`Created Btrfs snapshot '${id}' (manual, mode=${args.includes("--writable") ? "rw" : "ro"}) at /.snapshots/${id}.`, "os-line-ok");
        } else if (action === "rollback") {
          const id = args[3];
          if (!id || !osState.snapshots.some((s) => s.id === id)) {
            appendLine(`Error: snapshot '${id || ""}' not found (run \`monknuxctl snapshot list\`).`, "os-line-fail");
            return;
          }
          const now = new Date();
          const pad = (n) => String(n).padStart(2, "0");
          const backupId = `${now.getUTCFullYear()}${pad(now.getUTCMonth() + 1)}${pad(now.getUTCDate())}-${pad(now.getUTCHours())}${pad(now.getUTCMinutes())}${pad(now.getUTCSeconds())}-pre-rollback`;
          osState.snapshots.unshift({
            id: backupId,
            created_at: now.toISOString().replace(/\.\d{3}Z$/, "Z"),
            trigger: "pre-rollback",
            description: `Previous '@' saved before rollback to ${id}`,
            kernel: osState.kernel,
            readonly: false,
          });
          appendLine(`Rolled back root subvolume '@' to snapshot '${id}'.
Previous root preserved as snapshot '${backupId}'.
Reboot now (\`reboot\`) to boot into the rolled-back root filesystem.`, "os-line-ok");
        } else if (action === "delete") {
          const id = args[3];
          const before = osState.snapshots.length;
          osState.snapshots = osState.snapshots.filter((s) => s.id !== id);
          if (osState.snapshots.length === before) {
            appendLine(`Error: snapshot '${id || ""}' not found in /.snapshots.`, "os-line-fail");
            return;
          }
          appendLine(`Deleted Btrfs snapshot '${id}'.`, "os-line-ok");
        } else {
          appendLine("Usage: monknuxctl snapshot <list [--json] | create [--description ...] | rollback <id> | delete <id>>", "os-line-muted");
        }
        return;
      }

      if (sub === "module") {
        const action = args[2];
        if (action === "list") {
          appendLine(`Monknux OS Modules:
  fwbull   ${osState.fwbullInstalled ? "[installed]" : "[not installed]"}
  docker   ${osState.dockerInstalled ? "[installed]" : "[not installed]"}
  podman   ${osState.podmanInstalled ? "[installed]" : "[not installed]"}`);
        } else if (action === "enable") {
          if (!asRoot) { appendLine("Error: `monknuxctl module enable` requires root privileges (use `sudo`).", "os-line-fail"); return; }
          const mod = args[3];
          if (mod === "docker") {
            osState.dockerInstalled = true;
            if (osState.fwbullInstalled) osState.fwbullProfile = "containers";
            renderOsTelemetry();
            appendLine(`Verifying Docker GPG key fingerprint 9DC858229FC7DD38854AE2D88D81803C0EBFCD88... OK
Installing docker-ce, docker-compose-plugin, monknux-docker...
Writing /etc/docker/daemon.json (live-restore=true, log-rotation=10m x 3)...
${osState.fwbullInstalled ? "Switched fwbull to 'containers' anti-bypass profile." : ""}
Docker module enabled successfully.`, "os-line-ok");
          } else if (mod === "podman") {
            osState.podmanInstalled = true;
            if (osState.fwbullInstalled) osState.fwbullProfile = "containers";
            renderOsTelemetry();
            appendLine(`Installing podman, uidmap, slirp4netns, fuse-overlayfs, monknux-podman...
${osState.fwbullInstalled ? "Switched fwbull to 'containers' container profile." : ""}
Podman module enabled successfully.`, "os-line-ok");
          } else {
            appendLine("Usage: sudo monknuxctl module enable <docker|podman>", "os-line-fail");
          }
        } else {
          appendLine("Usage: monknuxctl module <list|enable>", "os-line-muted");
        }
        return;
      }

      if (sub === "config") {
        if (!asRoot) { appendLine("Error: `monknuxctl config` requires root privileges (use `sudo`).", "os-line-fail"); return; }
        const action = args[2];
        if (action === "export") {
          const outPath = args[3] || "/root/monknux-config-backup.tar.gz";
          const included = [
            "/etc/monknux",
            ...(osState.fwbullInstalled ? ["/etc/fwbull", "/etc/sysctl.d/99-monknux-security.conf"] : []),
            "/etc/ssh/sshd_config.d",
            "/etc/systemd/network",
            "/etc/systemd/zram-generator.conf",
            "/etc/sysctl.d/99-monknux-base.conf",
            ...(osState.dockerInstalled ? ["/etc/docker/daemon.json"] : []),
            "/etc/hostname",
          ];
          osState.backups[outPath] = included;
          appendLine(`Exported Monknux OS ${VERSION} configuration (${included.length} section(s)) to ${outPath} (mode 0600).`, "os-line-ok");
        } else if (action === "restore") {
          const archive = args[3];
          if (!archive || !osState.backups[archive]) {
            appendLine(`Error: backup archive '${archive || ""}' not found (export one first with \`sudo monknuxctl config export /root/backup.tar.gz\`).`, "os-line-fail");
            return;
          }
          const dryRun = args.includes("--dry-run");
          const reload = args.includes("--reload");
          const list = osState.backups[archive];
          appendLine(
            `${dryRun ? "[DRY-RUN] Verified archive (0 path-traversal/symlink issues). Would restore" : "Restored"} ${list.length} section(s):\n  ${list.join("\n  ")}${!dryRun && reload ? "\nReloaded systemd, sysctl, and active fwbull rules." : ""}`,
            "os-line-ok"
          );
        } else {
          appendLine("Usage: sudo monknuxctl config <export [path] | restore <archive> [--dry-run] [--reload]>", "os-line-muted");
        }
        return;
      }

      if (sub === "harden" || sub === "backup") {
        appendLine(`\`monknuxctl ${sub}\` needs the optional package monknux-${sub}, which is not installed.
To install it: sudo apt update && sudo apt install monknux-${sub}`, "os-line-warn");
        appendLine("(Optional packages are not simulated: see Docs, Optional Packages)", "os-line-muted");
        return;
      }

      appendLine("Usage: monknuxctl <status|doctor|fw|snapshot|module|config|harden|backup>", "os-line-muted");
      return;
    }

    appendLine(`bash: ${cmd}: command not found (type 'help' to list simulated commands)`, "os-line-fail");
  };

  const rebootOsTerminal = () => {
    closeFwbulltop();
    if (osState.pendingFwConfirm) {
      window.clearTimeout(osState.pendingFwConfirm.timerId);
      osState.pendingFwConfirm = null;
    }
    if (osOutput) osOutput.innerHTML = "";
    appendLine(`[    0.000000] Linux version ${osState.kernel} (Debian 13 Trixie — ${osState.arch})`, "os-line-muted");
    appendLine(`[    0.412890] systemd[1]: Detected virtualization kvm.`, "os-line-muted");
    appendLine(`[    0.841220] systemd[1]: Reached target multi-user.target — Monknux OS ${VERSION}.`, "os-line-ok");
    printMotd();
    renderOsTelemetry();
    osCmdInput?.focus();
  };

  const bootOsFromInstaller = (cfg) => {
    osState = createOsState("custom", cfg.arch, cfg);
    for (const b of document.querySelectorAll("[data-os-arch]")) {
      const active = b.getAttribute("data-os-arch") === cfg.arch;
      b.classList.toggle("is-active", active);
      b.setAttribute("aria-pressed", String(active));
    }
    rebootOsTerminal();
  };

  osPromptForm?.addEventListener("submit", (e) => {
    e.preventDefault();
    const val = osCmdInput.value;
    osCmdInput.value = "";
    runShellCommand(val);
  });

  const AUTOCOMPLETE_CMDS = [
    "monknuxctl status",
    "monknuxctl status --json",
    "sudo monknuxctl doctor",
    "sudo monknuxctl doctor --json",
    "sudo monknuxctl doctor --strict",
    "sudo monknuxctl fw status",
    "sudo monknuxctl fw audit",
    "sudo monknuxctl fw reload",
    "sudo monknuxctl fw profile minimal",
    "sudo monknuxctl fw profile web",
    "sudo monknuxctl fw profile containers",
    "sudo monknuxctl fw profile bastion",
    "sudo monknuxctl fw profile bastion --confirm 15",
    "sudo monknuxctl fw confirm",
    "sudo monknuxctl fw allow-ip ",
    "sudo monknuxctl fw deny-ip ",
    "monknuxctl fw render web",
    "monknuxctl snapshot list",
    "monknuxctl snapshot list --json",
    "sudo monknuxctl snapshot create --description \"before upgrade\"",
    "sudo monknuxctl snapshot rollback 20261215-160000-apt",
    "sudo monknuxctl snapshot delete ",
    "sudo apt upgrade",
    "monknux-install --validate install.yaml",
    "monknux-install --validate install.yaml --json",
    "monknuxctl module list",
    "sudo monknuxctl module enable docker",
    "sudo monknuxctl module enable podman",
    "sudo monknuxctl config export /root/backup.tar.gz",
    "sudo monknuxctl config restore /root/backup.tar.gz --dry-run",
    "sudo fwbulltop",
    "cat /etc/os-release",
    "cat /etc/fwbull/fwbull.toml",
    "lsblk",
    "help",
  ];

  osCmdInput?.addEventListener("keydown", (e) => {
    if (e.key === "ArrowUp") {
      e.preventDefault();
      if (osState.historyIdx > 0) {
        osState.historyIdx -= 1;
        osCmdInput.value = osState.cmdHistory[osState.historyIdx] || "";
      }
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      if (osState.historyIdx < osState.cmdHistory.length - 1) {
        osState.historyIdx += 1;
        osCmdInput.value = osState.cmdHistory[osState.historyIdx] || "";
      } else {
        osState.historyIdx = osState.cmdHistory.length;
        osCmdInput.value = "";
      }
    } else if (e.key === "Tab") {
      e.preventDefault();
      const val = osCmdInput.value;
      const match = AUTOCOMPLETE_CMDS.find((c) => c.startsWith(val));
      if (match) osCmdInput.value = match;
    } else if (e.ctrlKey && (e.key === "l" || e.key === "L")) {
      e.preventDefault();
      if (osOutput) osOutput.innerHTML = "";
    }
  });

  osScreen?.addEventListener("click", () => osCmdInput?.focus());
  document.getElementById("btn-os-clear")?.addEventListener("click", () => {
    if (osOutput) osOutput.innerHTML = "";
    osCmdInput?.focus();
  });
  document.getElementById("btn-os-reboot")?.addEventListener("click", rebootOsTerminal);

  osFlavorSelect?.addEventListener("change", (e) => {
    osState = createOsState(e.target.value, osState.arch, null);
    rebootOsTerminal();
  });

  for (const btn of document.querySelectorAll("[data-os-arch]")) {
    btn.addEventListener("click", () => {
      const nextArch = btn.getAttribute("data-os-arch") || "x86_64";
      for (const b of document.querySelectorAll("[data-os-arch]")) {
        const active = b === btn;
        b.classList.toggle("is-active", active);
        b.setAttribute("aria-pressed", String(active));
      }
      const flavor = osFlavorSelect ? osFlavorSelect.value : "vps-docker";
      osState = createOsState(flavor, nextArch, null);
      rebootOsTerminal();
    });
  }

  for (const chip of document.querySelectorAll("[data-run-cmd]")) {
    chip.addEventListener("click", () => {
      const cmd = chip.getAttribute("data-run-cmd");
      if (cmd) {
        closeFwbulltop();
        runShellCommand(cmd);
        osCmdInput?.focus();
      }
    });
  }

  // =========================================================
  // MODE & LANGUAGE SWITCHING
  // =========================================================
  const switchMode = (mode) => {
    const normalized = mode === "os" ? "os" : "installer";
    currentMode = normalized;
    for (const btn of modeButtons) {
      const active = btn.getAttribute("data-mode") === normalized;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-selected", String(active));
    }
    if (panelInstaller) panelInstaller.hidden = normalized !== "installer";
    if (panelOs) panelOs.hidden = normalized !== "os";
    if (normalized === "os") {
      renderOsTelemetry();
      osCmdInput?.focus();
    }
    if (window.location.hash !== `#${normalized}`) {
      window.history.replaceState(null, "", `#${normalized}`);
    }
  };

  for (const btn of modeButtons) {
    btn.addEventListener("click", () => switchMode(btn.getAttribute("data-mode")));
  }
  for (const link of modeNavLinks) {
    link.addEventListener("click", (e) => {
      e.preventDefault();
      switchMode(link.getAttribute("data-mode-link"));
    });
  }

  const applyLanguage = (lang, persist) => {
    const normalized = SUPPORTED_LANGS.includes(lang) ? lang : "en";
    const dict = dictMap[normalized];
    if (!dict) return;
    currentLang = normalized;
    document.documentElement.lang = dict.html_lang || normalized;
    if (dict.page_title) document.title = dict.page_title;

    for (const btn of langButtons) {
      const active = btn.getAttribute("data-lang") === normalized;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-pressed", String(active));
    }

    for (const el of document.querySelectorAll("[data-sim-i18n]")) {
      const key = el.getAttribute("data-sim-i18n");
      if (key && typeof dict[key] === "string") el.textContent = dict[key];
    }
    for (const el of document.querySelectorAll("[data-sim-i18n-html]")) {
      const key = el.getAttribute("data-sim-i18n-html");
      if (key && typeof dict[key] === "string") el.innerHTML = dict[key];
    }

    renderInstaller();
    renderOsTelemetry();

    if (persist) {
      try {
        window.localStorage.setItem(STORAGE_KEY, normalized);
      } catch {
        // Ignore storage restrictions
      }
    }
    if (statusEl) statusEl.textContent = `Language: ${normalized.toUpperCase()}`;
  };

  for (const btn of langButtons) {
    btn.addEventListener("click", () => applyLanguage(btn.getAttribute("data-lang") || "en", true));
  }

  // Initial language & mode setup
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
  rebootOsTerminal();
  switchMode(window.location.hash === "#os" ? "os" : "installer");
})();
