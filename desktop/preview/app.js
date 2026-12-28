/* VEYARA OS Desktop UI Preview — Wired live to compiled Rust veyara-bridge CLI */
(() => {
  "use strict";

  const ICON_SVG = {
    bridge: '<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M4 16V9a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v7"/><path d="M2 16h20"/><path d="M8 16v-4a4 4 0 0 1 8 0v4"/></svg>',
    store: '<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M6 7h12l1 12H5L6 7Z"/><path d="M9 7V5a3 3 0 0 1 6 0v2"/></svg>',
    files: '<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z"/></svg>',
    monitor: '<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><polyline points="22 12 18 12 15 20 9 4 6 12 2 12"/></svg>',
    settings: '<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.09a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.09a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z"/></svg>',
  };

  const APPS = [
    { id: "bridge", title: "VEYARA Bridge", desc: "Inspect binaries & run compatibility plans", eco: "system", w: 860, h: 520, x: 70, y: 42 },
    { id: "store", title: "VEYARA Store", desc: "Unified catalog preview (Linux, Windows, Android, macOS)", eco: "system", w: 840, h: 510, x: 120, y: 66 },
    { id: "files", title: "VEYARA Files", desc: "Browse local repository files & send to Bridge", eco: "system", w: 780, h: 480, x: 160, y: 82 },
    { id: "monitor", title: "System Monitor", desc: "Live host resources, runtimes & OS targets", eco: "system", w: 800, h: 500, x: 140, y: 60 },
    { id: "settings", title: "Settings", desc: "Theme, OS identity, security & packages", eco: "system", w: 780, h: 490, x: 190, y: 74 },
  ];

  const STORE_PREVIEW_CATALOG = [
    { name: "Firefox", category: "Internet", eco: "linux", runtime: "Flatpak", status: "Preferred", desc: "Sandboxed desktop browser via Flathub remote.", samplePath: null },
    { name: "VS Code", category: "Development", eco: "linux", runtime: "Flatpak", status: "Preferred", desc: "Extensible code editor with Wayland support.", samplePath: null },
    { name: "Windows Installer (.exe/.msi)", category: "Compatibility", eco: "windows", runtime: "Wine / Proton", status: "Phase 4", desc: "Per-app isolated Wine prefix with DXVK/VKD3D-Proton on Linux.", samplePath: null },
    { name: "Android Package (.apk)", category: "Compatibility", eco: "android", runtime: "Waydroid", status: "Phase 5", desc: "Isolated Android container runtime without bundled GMS.", samplePath: null },
    { name: "Calculator.app", category: "Local Bundle", eco: "macos", runtime: "MacBridge", status: "Inspect Live", desc: "Real macOS bundle on this Mac — inspect via Rust Bridge.", samplePath: "/System/Applications/Calculator.app" },
    { name: "TextEdit.app", category: "Local Bundle", eco: "macos", runtime: "MacBridge", status: "Inspect Live", desc: "Real macOS bundle on this Mac — inspect via Rust Bridge.", samplePath: "/System/Applications/TextEdit.app" },
  ];

  const state = {
    zCounter: 10,
    workspace: 1,
    activeApp: "bridge",
    windows: new Map(), // id -> { el, ws, minimized, maximized }
    system: null,
    bridgeStatus: null,
    samples: [],
    notifications: [
      { title: "Local UI Preview Active", body: "Connected to your real compiled Rust veyara-bridge binary." },
    ],
    settingsTab: "appearance",
    storeEco: "all",
    currentDir: "",
    lastBridgeTarget: "/System/Applications/Calculator.app",
  };

  function el(tag, attrs = {}, ...children) {
    const node = document.createElement(tag);
    for (const [k, v] of Object.entries(attrs)) {
      if (v === null || v === undefined || v === false) continue;
      if (k === "class") node.className = v;
      else if (k === "text") node.textContent = v;
      else if (k.startsWith("on") && typeof v === "function") node.addEventListener(k.slice(2), v);
      else node.setAttribute(k, String(v));
    }
    for (const c of children) {
      if (c === null || c === undefined || c === false) continue;
      node.appendChild(typeof c === "string" ? document.createTextNode(c) : c);
    }
    return node;
  }

  function formatBytes(bytes) {
    if (bytes === null || bytes === undefined || Number.isNaN(bytes)) return "N/A";
    const units = ["B", "KiB", "MiB", "GiB", "TiB"];
    let val = Number(bytes);
    let idx = 0;
    while (val >= 1024 && idx < units.length - 1) {
      val /= 1024;
      idx += 1;
    }
    return `${val.toFixed(idx === 0 ? 0 : 1)} ${units[idx]}`;
  }

  function notify(title, body, showToast = true) {
    state.notifications.unshift({ title, body });
    state.notifications = state.notifications.slice(0, 12);
    renderNotifications();
    if (showToast) {
      const region = document.getElementById("toast-region");
      const toast = el("div", { class: "toast" }, `${title}: ${body}`);
      region.appendChild(toast);
      setTimeout(() => toast.remove(), 3200);
    }
  }

  function renderNotifications() {
    const list = document.getElementById("notif-list");
    const badge = document.getElementById("notif-count");
    list.replaceChildren();
    if (state.notifications.length === 0) {
      badge.classList.add("is-empty");
      list.appendChild(el("p", { class: "muted", text: "No new notifications." }));
      return;
    }
    badge.classList.remove("is-empty");
    badge.textContent = String(state.notifications.length);
    for (const n of state.notifications) {
      list.appendChild(el("div", { class: "notif-item" }, el("strong", { text: n.title }), el("small", { text: n.body })));
    }
  }

  async function apiGet(url) {
    const res = await fetch(url);
    const data = await res.json();
    if (!res.ok || data.error) throw new Error(data.error || `HTTP ${res.status}`);
    return data;
  }

  function getStoredThemeChoice() {
    try {
      return localStorage.getItem("veyara-color-scheme") || "dark";
    } catch {
      return "dark";
    }
  }

  function applyThemeChoice(choice) {
    const meta = document.querySelector('meta[name="color-scheme"]');
    if (choice === "system") {
      meta.content = "light dark";
      try { localStorage.removeItem("veyara-color-scheme"); } catch {}
    } else {
      meta.content = choice;
      try { localStorage.setItem("veyara-color-scheme", choice); } catch {}
    }
    document.querySelectorAll("[data-theme-choice]").forEach((btn) => {
      btn.classList.toggle("is-active", btn.getAttribute("data-theme-choice") === choice);
    });
  }

  function renderDock() {
    const dock = document.getElementById("dock");
    dock.replaceChildren();
    for (const app of APPS) {
      const win = state.windows.get(app.id);
      const cls = ["dock-item"];
      if (win) cls.push("is-open");
      if (state.activeApp === app.id && win && !win.minimized) cls.push("is-active");
      const btn = el("button", {
        type: "button",
        class: cls.join(" "),
        title: app.title,
        "aria-label": app.title,
        onclick: () => openApp(app.id),
      });
      btn.insertAdjacentHTML("beforeend", ICON_SVG[app.id]);
      dock.appendChild(btn);
    }
  }

  function renderLauncher() {
    const grid = document.getElementById("launcher-grid");
    const q = (document.getElementById("launcher-search").value || "").trim().toLowerCase();
    const activeEco = document.querySelector("#launcher-eco-tabs .is-active")?.dataset.eco || "all";
    grid.replaceChildren();

    const entries = [
      ...APPS.map((a) => ({ title: a.title, sub: a.desc, eco: a.eco, badge: "Native", action: () => openApp(a.id) })),
      ...STORE_PREVIEW_CATALOG.filter((s) => s.eco !== "system").map((s) => ({
        title: s.name,
        sub: `${s.runtime} · ${s.status}`,
        eco: s.eco,
        badge: s.eco,
        action: () => {
          if (s.samplePath) openBridgeWithPath(s.samplePath);
          else openApp("store");
        },
      })),
    ].filter((item) => {
      const ecoOk = activeEco === "all" || item.eco === activeEco;
      const qOk = !q || item.title.toLowerCase().includes(q) || item.sub.toLowerCase().includes(q);
      return ecoOk && qOk;
    });

    if (entries.length === 0) {
      grid.appendChild(el("p", { class: "muted", text: "No matching apps." }));
      return;
    }

    for (const item of entries) {
      grid.appendChild(
        el(
          "button",
          {
            type: "button",
            class: "launcher-app",
            onclick: () => {
              document.getElementById("launcher-popover").hidePopover?.();
              item.action();
            },
          },
          el("strong", { text: item.title }),
          el("span", { text: item.sub })
        )
      );
    }
  }

  function focusWindow(appId) {
    const win = state.windows.get(appId);
    if (!win) return;
    state.zCounter += 1;
    win.el.style.zIndex = String(state.zCounter);
    win.minimized = false;
    win.el.classList.remove("is-minimized");
    state.activeApp = appId;
    const appDef = APPS.find((a) => a.id === appId);
    document.getElementById("active-app-label").textContent = appDef ? appDef.title : "VEYARA";
    for (const [id, w] of state.windows.entries()) {
      w.el.classList.toggle("is-focused", id === appId);
    }
    renderDock();
  }

  function syncWorkspaceVisibility() {
    for (const win of state.windows.values()) {
      win.el.style.visibility = win.ws === state.workspace ? "visible" : "hidden";
    }
  }

  function openApp(appId) {
    const app = APPS.find((a) => a.id === appId);
    if (!app) return;
    const existing = state.windows.get(appId);
    if (existing) {
      existing.ws = state.workspace;
      syncWorkspaceVisibility();
      focusWindow(appId);
      return;
    }

    const winEl = el("section", {
      class: "os-window is-focused",
      role: "dialog",
      "aria-label": app.title,
    });
    winEl.style.width = `min(${app.w}px, calc(100% - 28px))`;
    winEl.style.height = `min(${app.h}px, calc(100% - 92px))`;
    winEl.style.left = `${Math.max(12, Math.min(app.x, window.innerWidth - 460))}px`;
    winEl.style.top = `${Math.max(12, app.y)}px`;

    const titleLeft = el("div", { class: "win-title-left" });
    titleLeft.insertAdjacentHTML("beforeend", ICON_SVG[app.id]);
    titleLeft.appendChild(el("span", { text: app.title }));

    const controls = el(
      "div",
      { class: "win-controls" },
      el("button", {
        type: "button",
        class: "win-ctrl",
        "aria-label": `Minimize ${app.title}`,
        onclick: (e) => {
          e.stopPropagation();
          const w = state.windows.get(appId);
          if (w) {
            w.minimized = true;
            w.el.classList.add("is-minimized");
            renderDock();
          }
        },
      }, "—"),
      el("button", {
        type: "button",
        class: "win-ctrl",
        "aria-label": `Maximize ${app.title}`,
        onclick: (e) => {
          e.stopPropagation();
          const w = state.windows.get(appId);
          if (w) {
            w.maximized = !w.maximized;
            w.el.classList.toggle("is-maximized", w.maximized);
          }
        },
      }, "□"),
      el("button", {
        type: "button",
        class: "win-ctrl is-close",
        "aria-label": `Close ${app.title}`,
        onclick: (e) => {
          e.stopPropagation();
          winEl.remove();
          state.windows.delete(appId);
          renderDock();
        },
      }, "×")
    );

    const titlebar = el("div", { class: "win-titlebar" }, titleLeft, controls);
    makeDraggable(winEl, titlebar, appId);

    const body = el("div", { class: "win-body" });
    winEl.append(titlebar, body);
    winEl.addEventListener("mousedown", () => focusWindow(appId));

    document.getElementById("windows-layer").appendChild(winEl);
    state.windows.set(appId, { el: winEl, body, ws: state.workspace, minimized: false, maximized: false });
    focusWindow(appId);
    renderAppContent(appId, body);
  }

  function makeDraggable(winEl, handle, appId) {
    let dragging = false;
    let startX = 0;
    let startY = 0;
    let origLeft = 0;
    let origTop = 0;

    handle.addEventListener("mousedown", (e) => {
      if (e.target.closest("button")) return;
      const win = state.windows.get(appId);
      if (win?.maximized) return;
      dragging = true;
      startX = e.clientX;
      startY = e.clientY;
      origLeft = parseFloat(winEl.style.left) || 0;
      origTop = parseFloat(winEl.style.top) || 0;
      focusWindow(appId);
    });

    window.addEventListener("mousemove", (e) => {
      if (!dragging) return;
      const nx = Math.max(0, Math.min(origLeft + (e.clientX - startX), window.innerWidth - 160));
      const ny = Math.max(0, Math.min(origTop + (e.clientY - startY), window.innerHeight - 110));
      winEl.style.left = `${nx}px`;
      winEl.style.top = `${ny}px`;
    });

    window.addEventListener("mouseup", () => { dragging = false; });
  }

  function openBridgeWithPath(path) {
    state.lastBridgeTarget = path;
    openApp("bridge");
    const win = state.windows.get("bridge");
    if (win) renderBridgeApp(win.body, path);
  }

  function renderAppContent(appId, body) {
    if (appId === "bridge") renderBridgeApp(body, state.lastBridgeTarget);
    else if (appId === "store") renderStoreApp(body);
    else if (appId === "files") renderFilesApp(body, state.currentDir);
    else if (appId === "monitor") renderMonitorApp(body);
    else if (appId === "settings") renderSettingsApp(body);
  }

  /* 1. VEYARA BRIDGE (Real live Rust CLI integration) */
  function renderBridgeApp(body, initialPath) {
    const sidebar = el("aside", { class: "split-sidebar" }, el("div", { class: "sidebar-heading", text: "Real Host Targets" }));
    const main = el("div", { class: "split-main" });

    const input = el("input", {
      type: "text",
      class: "text-input",
      value: initialPath || "",
      placeholder: "/path/to/app.exe, .apk, .AppImage, or .app",
      "aria-label": "Application path to inspect",
    });
    const inspectBtn = el("button", { type: "button", class: "btn is-primary", text: "Inspect & Plan" });
    const resultHost = el("div");

    async function runInspect(targetPath) {
      const cleaned = targetPath.trim();
      if (!cleaned) return;
      state.lastBridgeTarget = cleaned;
      input.value = cleaned;
      resultHost.replaceChildren(el("p", { class: "muted", text: `Running veyara-bridge plan on ${cleaned}…` }));
      try {
        const plan = await apiGet(`/api/bridge/plan?path=${encodeURIComponent(cleaned)}`);
        const insp = plan.inspection;
        const badgeCls =
          plan.status === "supported" ? "badge is-ok" :
          plan.status === "experimental" ? "badge is-warn" :
          plan.status === "requires-runtime-install" ? "badge is-accent" : "badge is-err";

        resultHost.replaceChildren(
          el("div", { style: "display:flex;align-items:center;gap:10px;flex-wrap:wrap;margin-bottom:6px" },
            el("h3", { class: "section-title", style: "margin:0", text: insp.metadata.display_name || cleaned.split("/").pop() || cleaned }),
            el("span", { class: badgeCls, text: plan.status })
          ),
          el("p", { class: "section-sub mono", text: `live output from target/debug/veyara-bridge plan --json` }),
          el("table", { class: "spec-table" },
            el("tr", {}, el("th", { text: "Path" }), el("td", { class: "mono", text: insp.path })),
            el("tr", {}, el("th", { text: "Format" }), el("td", { class: "mono", text: insp.format })),
            el("tr", {}, el("th", { text: "Ecosystem" }), el("td", { text: insp.ecosystem })),
            el("tr", {}, el("th", { text: "Architecture" }), el("td", { class: "mono", text: insp.architectures.join(", ") })),
            el("tr", {}, el("th", { text: "Selected Runtime" }), el("td", { class: "mono", text: plan.selected_runtime || "none" })),
            el("tr", {}, el("th", { text: "Binary Size" }), el("td", { class: "mono", text: formatBytes(insp.size_bytes) })),
            insp.metadata.bundle_id ? el("tr", {}, el("th", { text: "Bundle ID" }), el("td", { class: "mono", text: insp.metadata.bundle_id })) : null,
            insp.metadata.min_os_version ? el("tr", {}, el("th", { text: "Min OS Version" }), el("td", { class: "mono", text: insp.metadata.min_os_version })) : null
          ),
          el("h4", { style: "margin:16px 0 4px;font-size:12px;text-transform:uppercase;letter-spacing:0.08em;color:var(--text-secondary)", text: "Execution Plan Steps" }),
          el("ol", { class: "step-list" }, ...plan.steps.map((s) => el("li", { text: s }))),
          plan.warnings.length > 0
            ? el("div", { class: "callout" },
                el("strong", { text: "Compatibility & Licensing Notes" }),
                el("ul", {}, ...plan.warnings.map((w) => el("li", { text: w }))))
            : null
        );
        notify("Bridge Plan Ready", `${insp.format} (${insp.architectures.join(", ")})`, false);
      } catch (err) {
        resultHost.replaceChildren(
          el("div", { class: "callout", style: "border-left-color:var(--danger);background:var(--danger-soft)" },
            el("strong", { text: "Inspection Failed" }),
            el("p", { style: "margin:4px 0 0", text: err.message }))
        );
      }
    }

    inspectBtn.addEventListener("click", () => runInspect(input.value));
    input.addEventListener("keydown", (e) => { if (e.key === "Enter") runInspect(input.value); });

    for (const sample of state.samples) {
      sidebar.appendChild(
        el("button", {
          type: "button",
          class: "side-btn" + (sample.path === initialPath ? " is-active" : ""),
          onclick: () => runInspect(sample.path),
        },
          el("span", { text: sample.label }),
          el("small", { class: "mono", text: sample.path })
        )
      );
    }

    main.append(
      el("h2", { class: "section-title", text: "Universal Compatibility Inspector" }),
      el("p", { class: "section-sub", text: "Inspects real binary headers & bundles without executing them. Powered live by Rust veyara-bridge." }),
      el("div", { class: "input-row" }, input, inspectBtn),
      resultHost
    );

    body.replaceChildren(el("div", { class: "split-view" }, sidebar, main));
    if (initialPath) runInspect(initialPath);
  }

  /* 2. VEYARA STORE */
  function renderStoreApp(body) {
    const sidebar = el("aside", { class: "split-sidebar" }, el("div", { class: "sidebar-heading", text: "Ecosystems" }));
    const main = el("div", { class: "split-main" });

    const cats = [
      ["all", "All Ecosystems"],
      ["linux", "Linux (Flatpak)"],
      ["windows", "Windows (Wine/Proton)"],
      ["android", "Android (Waydroid)"],
      ["macos", "macOS (MacBridge)"],
    ];
    for (const [id, label] of cats) {
      sidebar.appendChild(
        el("button", {
          type: "button",
          class: "side-btn" + (state.storeEco === id ? " is-active" : ""),
          onclick: () => { state.storeEco = id; renderStoreApp(body); },
        }, el("span", { text: label }))
      );
    }

    const filtered = STORE_PREVIEW_CATALOG.filter((item) => state.storeEco === "all" || item.eco === state.storeEco);
    const grid = el("div", { class: "store-list" });

    for (const item of filtered) {
      const badgeCls = item.eco === "linux" ? "badge is-ok" : item.eco === "macos" ? "badge is-warn" : "badge is-accent";
      grid.appendChild(
        el("article", { class: "store-item" },
          el("div", { class: "store-item-head" },
            el("h4", { text: item.name }),
            el("span", { class: badgeCls, text: item.runtime })
          ),
          el("p", { text: item.desc }),
          el("div", { class: "store-item-foot" },
            el("span", { class: "muted mono", style: "font-size:10.5px", text: item.status }),
            el("button", {
              type: "button",
              class: item.samplePath ? "btn is-primary" : "btn",
              text: item.samplePath ? "Inspect via Bridge" : "Open Bridge",
              onclick: () => openBridgeWithPath(item.samplePath || state.lastBridgeTarget),
            })
          )
        )
      );
    }

    main.append(
      el("div", { class: "store-hero" },
        el("div", {},
          el("h2", { text: "VEYARA Store (Preview Shell)" }),
          el("p", { text: "The Store never implements platform compatibility directly — every install and inspection routes through VEYARA Bridge. Backend catalog API arrives in Phase 3." })
        ),
        el("button", { type: "button", class: "btn is-primary", text: "Open Bridge", onclick: () => openApp("bridge") })
      ),
      grid
    );
    body.replaceChildren(el("div", { class: "split-view" }, sidebar, main));
  }

  /* 3. VEYARA FILES (Real local repo browser) */
  async function renderFilesApp(body, relDir) {
    state.currentDir = relDir;
    const main = el("div", { class: "split-main", style: "flex:1" });
    main.appendChild(el("p", { class: "muted", text: "Loading repository files…" }));
    body.replaceChildren(main);

    try {
      const data = await apiGet(`/api/files?dir=${encodeURIComponent(relDir)}`);
      const parentRel = data.rel_path ? data.rel_path.split("/").slice(0, -1).join("/") : null;

      const table = el("table", { class: "spec-table is-multi" },
        el("thead", {}, el("tr", {},
          el("th", { text: "Name" }),
          el("th", { text: "Type" }),
          el("th", { text: "Size" }),
          el("th", { text: "Action" })
        )),
        el("tbody", {}, ...data.entries.map((entry) =>
          el("tr", { class: "is-row-btn" },
            el("td", {
              class: "mono",
              text: entry.is_dir ? `${entry.name}/` : entry.name,
              onclick: () => {
                if (entry.is_dir) renderFilesApp(body, entry.rel_path);
                else openBridgeWithPath(entry.abs_path);
              },
            }),
            el("td", { class: "muted", text: entry.is_dir ? "Folder" : "File" }),
            el("td", { class: "mono muted", text: entry.is_dir ? "—" : formatBytes(entry.size_bytes) }),
            el("td", {},
              entry.is_dir
                ? el("button", { type: "button", class: "btn", text: "Open", onclick: () => renderFilesApp(body, entry.rel_path) })
                : el("button", { type: "button", class: "btn", text: "Send to Bridge", onclick: () => openBridgeWithPath(entry.abs_path) })
            )
          )
        ))
      );

      main.replaceChildren(
        el("div", { class: "files-toolbar" },
          el("button", {
            type: "button",
            class: "btn",
            disabled: parentRel === null ? "disabled" : null,
            text: "↑ Up",
            onclick: () => { if (parentRel !== null) renderFilesApp(body, parentRel); },
          }),
          el("span", { class: "breadcrumb", text: `/${data.rel_path || "universal_os"}` })
        ),
        table
      );
    } catch (err) {
      main.replaceChildren(el("div", { class: "callout" }, el("strong", { text: err.message })));
    }
  }

  /* 4. SYSTEM MONITOR (Real host metrics + live runtime matrix) */
  function renderMonitorApp(body) {
    const main = el("div", { class: "split-main", style: "flex:1" });
    const sys = state.system;
    const bs = state.bridgeStatus;
    if (!sys || !bs) {
      main.appendChild(el("p", { class: "muted", text: "Loading system snapshot…" }));
      body.replaceChildren(main);
      return;
    }

    const usedPct = Math.round((sys.host.disk_used_bytes / Math.max(1, sys.host.disk_total_bytes)) * 100);
    main.append(
      el("h2", { class: "section-title", text: "System Monitor & Runtime Matrix" }),
      el("p", { class: "section-sub", text: `Live metrics from ${sys.host.system} (${sys.host.machine}) dev host + VEYARA Bridge runtime probe.` }),
      el("div", { class: "metric-strip" },
        el("div", { class: "metric-box" }, el("span", { text: "Host CPU Cores" }), el("strong", { text: String(sys.host.cpu_count) })),
        el("div", { class: "metric-box" }, el("span", { text: "Host Memory" }), el("strong", { text: formatBytes(sys.host.memory_bytes) })),
        el("div", { class: "metric-box" }, el("span", { text: "Free Disk" }), el("strong", { text: formatBytes(sys.host.disk_free_bytes) }),
          el("div", { class: "bar-track" }, el("div", { class: "bar-fill", style: `width:${usedPct}%;background:${usedPct > 90 ? "var(--danger)" : "var(--accent)"}` }))),
        el("div", { class: "metric-box" }, el("span", { text: "Runtimes Active" }),
          el("strong", { text: `${bs.runtimes.filter((r) => r.available).length}/${bs.runtimes.length}` }))
      ),
      el("h3", { class: "section-title", text: "Registered Compatibility Runtimes" }),
      el("table", { class: "spec-table is-multi" },
        el("thead", {}, el("tr", {},
          el("th", { text: "Adapter" }),
          el("th", { text: "Ecosystem" }),
          el("th", { text: "Host Status" }),
          el("th", { text: "Details" })
        )),
        el("tbody", {}, ...bs.runtimes.map((rt) =>
          el("tr", {},
            el("td", { class: "mono", text: rt.id }),
            el("td", { text: rt.ecosystem }),
            el("td", {}, el("span", { class: rt.available ? "badge is-ok" : "badge", text: rt.available ? "available" : "not installed" })),
            el("td", { class: "muted", text: rt.details })
          )
        ))
      ),
      el("h3", { class: "section-title", style: "margin-top:18px", text: "Phase 1 OS Performance Targets (image.toml)" }),
      el("table", { class: "spec-table" },
        el("tr", {}, el("th", { text: "Boot Ready" }), el("td", { class: "mono", text: `<= ${sys.targets.boot_time_seconds_max}s (reference x86_64 hardware)` })),
        el("tr", {}, el("th", { text: "Idle RAM" }), el("td", { class: "mono", text: `< ${sys.targets.idle_memory_mb_max} MiB (lean config)` })),
        el("tr", {}, el("th", { text: "Launcher Response" }), el("td", { class: "mono", text: `< ${sys.targets.launcher_response_ms_max} ms` })),
        el("tr", {}, el("th", { text: "Desktop Frame Rate" }), el("td", { class: "mono", text: `${sys.targets.desktop_fps_target} FPS` }))
      )
    );
    body.replaceChildren(main);
  }

  /* 5. VEYARA SETTINGS (Theme, Identity, Security, Packages) */
  function renderSettingsApp(body) {
    const sidebar = el("aside", { class: "split-sidebar" }, el("div", { class: "sidebar-heading", text: "System Settings" }));
    const main = el("div", { class: "split-main" });

    const tabs = [
      ["appearance", "Appearance & Theme"],
      ["identity", "OS Identity"],
      ["security", "Security & Updates"],
      ["packages", "Base Image Packages"],
    ];
    for (const [id, label] of tabs) {
      sidebar.appendChild(
        el("button", {
          type: "button",
          class: "side-btn" + (state.settingsTab === id ? " is-active" : ""),
          onclick: () => { state.settingsTab = id; renderSettingsApp(body); },
        }, el("span", { text: label }))
      );
    }

    const sys = state.system;
    if (state.settingsTab === "appearance") {
      const current = getStoredThemeChoice();
      const seg = el("div", { class: "segment-control", style: "max-width:340px" },
        ...["system", "dark", "light"].map((mode) =>
          el("button", {
            type: "button",
            class: mode === current ? "is-active" : "",
            "data-theme-choice": mode,
            text: mode[0].toUpperCase() + mode.slice(1),
            onclick: () => {
              applyThemeChoice(mode);
              notify("Theme Updated", `Applied VEYARA ${mode} color scheme.`);
            },
          })
        )
      );
      main.append(
        el("h2", { class: "section-title", text: "Appearance & Visual Identity" }),
        el("p", { class: "section-sub", text: "Live colors & wallpapers loaded directly from desktop/themes/design-tokens.json and VeyaraHorizon SVGs." }),
        el("label", { class: "cc-field-label", text: "Color Scheme" }),
        seg,
        el("table", { class: "spec-table", style: "margin-top:18px" },
          el("tr", {}, el("th", { text: "Dark Canvas" }), el("td", { class: "mono", text: "#0E1116" })),
          el("tr", {}, el("th", { text: "Light Canvas" }), el("td", { class: "mono", text: "#F4F6F9" })),
          el("tr", {}, el("th", { text: "Signature Accent" }), el("td", { class: "mono", text: "#2EC4B6 (dark) / #0D9488 (light)" })),
          el("tr", {}, el("th", { text: "Typography" }), el("td", { text: "Noto Sans (UI) · JetBrains Mono (Code/Specs)" }))
        )
      );
    } else if (state.settingsTab === "identity" && sys) {
      main.append(
        el("h2", { class: "section-title", text: "OS Identity (os/base-image/usr/lib/os-release)" }),
        el("table", { class: "spec-table" },
          ...Object.entries(sys.os_release).map(([k, v]) => el("tr", {}, el("th", { text: k }), el("td", { class: "mono", text: v })))
        )
      );
    } else if (state.settingsTab === "security" && sys) {
      main.append(
        el("h2", { class: "section-title", text: "Security & Atomic Updates" }),
        el("p", { class: "section-sub", text: "Read live from os/bootloader/50-veyara.toml and os/base-image/etc/containers/policy.json." }),
        el("table", { class: "spec-table" },
          el("tr", {}, el("th", { text: "Default Policy" }), el("td", {}, el("span", { class: "badge is-ok", text: sys.security.default_container_policy }))),
          el("tr", {}, el("th", { text: "Kernel Args" }), el("td", { class: "mono", text: sys.security.kargs.join(" ") })),
          el("tr", {}, el("th", { text: "Allowed Registries" }), el("td", { class: "mono", text: sys.security.trusted_registries.join("\n") }))
        )
      );
    } else if (state.settingsTab === "packages" && sys) {
      main.append(
        el("h2", { class: "section-title", text: "Layered RPM Package Manifests" }),
        el("p", { class: "section-sub", text: "Parsed live from os/packages/*.txt." }),
        ...Object.entries(sys.packages).flatMap(([name, pkgs]) => [
          el("h4", { style: "margin:14px 0 4px;font-size:12px;text-transform:uppercase;letter-spacing:0.08em;color:var(--text-secondary)", text: `${name} (${pkgs.length})` }),
          el("div", { class: "pkg-grid" }, ...pkgs.map((p) => el("span", { class: "badge mono", text: p }))),
        ])
      );
    }

    body.replaceChildren(el("div", { class: "split-view" }, sidebar, main));
  }

  function updateClock() {
    const now = new Date();
    document.getElementById("shell-clock").textContent = now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  }

  async function init() {
    updateClock();
    setInterval(updateClock, 15000);
    applyThemeChoice(getStoredThemeChoice());
    renderNotifications();
    renderDock();
    renderLauncher();

    document.querySelectorAll("[data-theme-choice]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const choice = btn.getAttribute("data-theme-choice");
        applyThemeChoice(choice);
        notify("Theme Updated", `Switched to ${choice}.`);
      });
    });

    document.getElementById("cc-brightness").addEventListener("input", (e) => {
      document.documentElement.style.setProperty("--brightness", String(Number(e.target.value) / 100));
    });

    document.getElementById("clear-notifs-btn").addEventListener("click", () => {
      state.notifications = [];
      renderNotifications();
    });

    document.getElementById("launcher-search").addEventListener("input", renderLauncher);
    document.querySelectorAll("#launcher-eco-tabs .eco-tab").forEach((tab) => {
      tab.addEventListener("click", () => {
        document.querySelectorAll("#launcher-eco-tabs .eco-tab").forEach((t) => {
          t.classList.remove("is-active");
          t.setAttribute("aria-selected", "false");
        });
        tab.classList.add("is-active");
        tab.setAttribute("aria-selected", "true");
        renderLauncher();
      });
    });

    document.querySelectorAll(".ws-pill").forEach((pill) => {
      pill.addEventListener("click", () => {
        state.workspace = Number(pill.dataset.ws);
        document.querySelectorAll(".ws-pill").forEach((p) => p.classList.toggle("is-active", Number(p.dataset.ws) === state.workspace));
        syncWorkspaceVisibility();
      });
    });

    try {
      const [sys, bs, samp] = await Promise.all([
        apiGet("/api/system"),
        apiGet("/api/bridge/status"),
        apiGet("/api/samples"),
      ]);
      state.system = sys;
      state.bridgeStatus = bs;
      state.samples = samp.samples || [];
      if (state.samples.length > 0) state.lastBridgeTarget = state.samples[0].path;

      const avail = bs.runtimes.filter((r) => r.available).length;
      document.getElementById("cc-host-label").textContent = `${sys.host.system} · ${sys.host.machine}`;
      document.getElementById("cc-bridge-sub").textContent = `${avail}/${bs.runtimes.length} runtimes on host`;
      document.getElementById("cc-bridge-tile").classList.add("is-on");
      document.getElementById("bridge-health-text").textContent = `Local Preview · Bridge v${bs.bridge_version} (${avail}/${bs.runtimes.length} host)`;
    } catch (err) {
      document.getElementById("bridge-health-dot").classList.add("is-warn");
      document.getElementById("bridge-health-text").textContent = "Bridge Unavailable";
      notify("Bridge Warning", err.message);
    }

    openApp("bridge");
    openApp("store");
    focusWindow("bridge");
  }

  init();
})();
