import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { DockStatePayload, SystemStatus } from "../shared/types";

const root = document.getElementById("dock-root")!;

interface AppTileData {
  name: string;
  exePath: string;
  args: string | null;
  icon: string | null;
  hwnds: number[];
  isFocused: boolean;
  isPinned: boolean;
}

let dockState: DockStatePayload | null = null;
let sysState: SystemStatus = {
  battery_percent: 100,
  battery_charging: true,
  has_battery: false,
  volume: 100,
  muted: false,
  recycle_bin_items: 0,
  cpu_percent: 0,
  ram_percent: 0,
  ram_used_gb: 0,
  ram_total_gb: 0,
  keyboard_layout: "POR",
};

let lastAppsSignature = "";
let contextMenuEl: HTMLDivElement | null = null;

function closeContextMenu() {
  if (contextMenuEl) {
    contextMenuEl.remove();
    contextMenuEl = null;
  }
}

function showContextMenu(x: number, y: number, item: AppTileData) {
  closeContextMenu();
  const menu = document.createElement("div");
  menu.className = "context-menu";

  const addOption = (label: string, onClick: () => void, danger = false) => {
    const el = document.createElement("div");
    el.className = `context-menu-item${danger ? " danger" : ""}`;
    el.textContent = label;
    el.addEventListener("click", (e) => {
      e.stopPropagation();
      closeContextMenu();
      onClick();
    });
    menu.appendChild(el);
  };

  addOption("Abrir nova janela", () =>
    invoke("cmd_launch_app", { exePath: item.exePath, args: item.args })
  );
  if (item.isPinned) {
    addOption("Desafixar da barra", () =>
      invoke("cmd_unpin_app", { exePath: item.exePath })
    );
  } else {
    addOption("Fixar na barra", () =>
      invoke("cmd_pin_app", { name: item.name, exePath: item.exePath })
    );
  }
  if (item.hwnds.length > 0) {
    addOption(
      "Fechar janela",
      () => invoke("cmd_close_window", { hwnd: item.hwnds[0] }),
      true
    );
  }

  document.body.appendChild(menu);
  const rect = menu.getBoundingClientRect();
  menu.style.left = `${Math.max(8, Math.min(x, window.innerWidth - rect.width - 8))}px`;
  menu.style.top = `${Math.max(4, y - rect.height - 6)}px`;
  contextMenuEl = menu;
}

function formatCalendarInfo(now: Date) {
  const shortDays = ["DOM", "SEG", "TER", "QUA", "QUI", "SEX", "SÁB"];
  const lowerDays = ["dom.", "seg.", "ter.", "qua.", "qui.", "sex.", "sáb."];
  const months = [
    "jan.", "fev.", "mar.", "abr.", "mai.", "jun.",
    "jul.", "ago.", "set.", "out.", "nov.", "dez.",
  ];
  const dow = now.getDay();
  return {
    badgeDay: shortDays[dow],
    dayNum: String(now.getDate()),
    subtitle: `${lowerDays[dow]} ${now.getDate()} ${months[now.getMonth()]}`,
    time: `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`,
    date: `${String(now.getDate()).padStart(2, "0")}/${String(now.getMonth() + 1).padStart(2, "0")}/${now.getFullYear()}`,
  };
}

function mountShell() {
  const cal = formatCalendarInfo(new Date());

  root.innerHTML = `
    <div class="lucent-shell" id="lucent-shell">
      <div class="lucent-bar">
        <!-- Left: Start + Pinned & Open Apps -->
        <div class="lucent-apps-zone">
          <button class="start-btn" id="start-btn" title="Iniciar">
            <svg width="16" height="16" viewBox="0 0 16 16" fill="currentColor">
              <rect x="1.5" y="1.5" width="5.5" height="5.5" rx="1.2"/>
              <rect x="9" y="1.5" width="5.5" height="5.5" rx="1.2"/>
              <rect x="1.5" y="9" width="5.5" height="5.5" rx="1.2"/>
              <rect x="9" y="9" width="5.5" height="5.5" rx="1.2"/>
            </svg>
          </button>
          <div class="apps-strip" id="apps-strip"></div>
        </div>

        <!-- Right: Modular Lucent Widgets -->
        <div class="lucent-widgets">
          <!-- Search -->
          <div class="widget-pill search-pill" id="search-pill">
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round">
              <circle cx="11" cy="11" r="7"/>
              <line x1="21" y1="21" x2="16.65" y2="16.65"/>
            </svg>
            <input type="text" class="search-input" id="search-input" placeholder="Pesquisar ou abrir" autocomplete="off" />
          </div>

          <!-- Media -->
          <div class="widget-pill media-pill" id="media-pill" title="Controles de mídia (passe o mouse ou clique)">
            <div class="media-icon-box">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="M9 18V5l12-2v13"/>
                <circle cx="6" cy="18" r="3"/>
                <circle cx="18" cy="16" r="3"/>
              </svg>
            </div>
            <div class="widget-two-line">
              <span class="w-title" id="media-title">Mídia</span>
              <span class="w-sub" id="media-sub">Reproduzir / Pausar</span>
            </div>
            <div class="media-controls">
              <button class="media-btn" id="media-prev" title="Anterior">
                <svg width="10" height="10" viewBox="0 0 24 24" fill="currentColor"><polygon points="19 20 9 12 19 4 19 20"/><rect x="5" y="4" width="2" height="16"/></svg>
              </button>
              <button class="media-btn" id="media-play" title="Play/Pause">
                <svg width="10" height="10" viewBox="0 0 24 24" fill="currentColor"><polygon points="6 4 20 12 6 20 6 4"/></svg>
              </button>
              <button class="media-btn" id="media-next" title="Próxima">
                <svg width="10" height="10" viewBox="0 0 24 24" fill="currentColor"><polygon points="5 4 15 12 5 20 5 4"/><rect x="17" y="4" width="2" height="16"/></svg>
              </button>
            </div>
          </div>

          <!-- Calendar -->
          <div class="widget-pill calendar-pill" id="calendar-pill" title="Abrir Calendário">
            <div class="cal-badge">
              <span class="cal-day-name" id="cal-day-name">${cal.badgeDay}</span>
              <span class="cal-day-num" id="cal-day-num">${cal.dayNum}</span>
            </div>
            <div class="widget-two-line">
              <span class="w-title">Hoje</span>
              <span class="w-sub" id="cal-sub">${cal.subtitle}</span>
            </div>
          </div>

          <!-- RAM / Memory Amber Pill -->
          <div class="widget-pill ram-pill" id="ram-pill" title="Uso de Memória RAM (clique para abrir Gerenciador de Tarefas)">
            <div class="amber-badge">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round">
                <path d="M12 2v4M12 18v4M4.93 4.93l2.83 2.83M16.24 16.24l2.83 2.83M2 12h4M18 12h4M4.93 19.07l2.83-2.83M16.24 7.76l2.83-2.83"/>
              </svg>
            </div>
            <div class="widget-two-line">
              <span class="w-title-amber" id="ram-val">--%</span>
              <span class="w-sub">RAM</span>
            </div>
          </div>

          <!-- CPU Pill -->
          <div class="widget-pill cpu-pill" id="cpu-pill" title="Uso de CPU (clique para abrir Gerenciador de Tarefas)">
            <div class="cpu-icon">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <rect x="4" y="4" width="16" height="16" rx="2"/>
                <rect x="9" y="9" width="6" height="6"/>
                <line x1="9" y1="1" x2="9" y2="4"/>
                <line x1="15" y1="1" x2="15" y2="4"/>
                <line x1="9" y1="20" x2="9" y2="23"/>
                <line x1="15" y1="20" x2="15" y2="23"/>
                <line x1="20" y1="9" x2="23" y2="9"/>
                <line x1="20" y1="14" x2="23" y2="14"/>
                <line x1="1" y1="9" x2="4" y2="9"/>
                <line x1="1" y1="14" x2="4" y2="14"/>
              </svg>
            </div>
            <div class="widget-two-line">
              <span class="w-stat-num" id="cpu-val">--%</span>
              <span class="w-sub">CPU</span>
            </div>
          </div>

          <!-- Volume Pill (click = mute, scroll = volume) -->
          <div class="widget-pill vol-pill" id="vol-pill" title="Role para ajustar volume • Clique para silenciar">
            <span id="vol-icon"></span>
            <span id="vol-val">100%</span>
          </div>

          <!-- Tray / Control Center Chevron -->
          <div class="widget-pill chevron-pill" id="cc-chevron" title="Central de Controle e Ajustes">
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
              <polyline points="18 15 12 9 6 15"/>
            </svg>
          </div>

          <!-- Keyboard Layout -->
          <div class="widget-pill lang-pill" id="lang-pill" title="Idioma do Teclado">
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">
              <rect x="2" y="5" width="20" height="14" rx="2"/>
              <line x1="6" y1="9" x2="6.01" y2="9"/>
              <line x1="10" y1="9" x2="10.01" y2="9"/>
              <line x1="14" y1="9" x2="14.01" y2="9"/>
              <line x1="18" y1="9" x2="18.01" y2="9"/>
              <line x1="7" y1="15" x2="17" y2="15"/>
            </svg>
            <span id="lang-val">POR</span>
          </div>

          <!-- Clock & Date -->
          <div class="widget-pill clock-pill" id="clock-pill" title="Abrir Central de Controle">
            <span class="clock-time" id="clock-time">${cal.time}</span>
            <span class="clock-date" id="clock-date">${cal.date}</span>
          </div>
        </div>
      </div>
    </div>
  `;

  // Wire widget events
  document.getElementById("start-btn")?.addEventListener("click", () => {
    invoke("cmd_open_start_menu");
  });

  const searchInput = document.getElementById("search-input") as HTMLInputElement | null;
  document.getElementById("search-pill")?.addEventListener("click", () => {
    searchInput?.focus();
  });
  searchInput?.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && searchInput.value.trim()) {
      invoke("cmd_search_launch", { query: searchInput.value.trim() });
      searchInput.value = "";
      searchInput.blur();
    } else if (e.key === "Escape") {
      searchInput.value = "";
      searchInput.blur();
    }
  });

  document.getElementById("media-pill")?.addEventListener("click", (e) => {
    if ((e.target as HTMLElement).closest(".media-btn")) return;
    invoke("cmd_media_control", { action: "play_pause" });
  });
  document.getElementById("media-prev")?.addEventListener("click", () => {
    invoke("cmd_media_control", { action: "prev" });
  });
  document.getElementById("media-play")?.addEventListener("click", () => {
    invoke("cmd_media_control", { action: "play_pause" });
  });
  document.getElementById("media-next")?.addEventListener("click", () => {
    invoke("cmd_media_control", { action: "next" });
  });

  document.getElementById("calendar-pill")?.addEventListener("click", () => {
    invoke("cmd_system_action", { action: "calendar" });
  });
  document.getElementById("ram-pill")?.addEventListener("click", () => {
    invoke("cmd_system_action", { action: "task_manager" });
  });
  document.getElementById("cpu-pill")?.addEventListener("click", () => {
    invoke("cmd_system_action", { action: "task_manager" });
  });

  const volPill = document.getElementById("vol-pill");
  volPill?.addEventListener("click", () => {
    const nextMuted = !sysState.muted;
    sysState.muted = nextMuted;
    invoke("cmd_set_muted", { muted: nextMuted });
    updateSystemWidgets();
  });
  volPill?.addEventListener("wheel", (e) => {
    e.preventDefault();
    const delta = e.deltaY < 0 ? 5 : -5;
    const nextVol = Math.max(0, Math.min(100, sysState.volume + delta));
    sysState.volume = nextVol;
    sysState.muted = nextVol === 0;
    invoke("cmd_set_volume", { percent: nextVol });
    updateSystemWidgets();
  });

  document.getElementById("cc-chevron")?.addEventListener("click", () => {
    invoke("cmd_toggle_control_center");
  });
  document.getElementById("lang-pill")?.addEventListener("click", () => {
    invoke("cmd_system_action", { action: "language_settings" });
  });
  document.getElementById("clock-pill")?.addEventListener("click", () => {
    invoke("cmd_toggle_control_center");
  });
}

function volumeIconSvg(vol: number, muted: boolean): string {
  if (muted || vol === 0) {
    return `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><line x1="22" y1="9" x2="16" y2="15"/><line x1="16" y1="9" x2="22" y2="15"/></svg>`;
  }
  return `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/>${vol > 50 ? '<path d="M19.07 4.93a10 10 0 0 1 0 14.14"/>' : ""}</svg>`;
}

function updateSystemWidgets() {
  const ramVal = document.getElementById("ram-val");
  const ramPill = document.getElementById("ram-pill");
  if (ramVal) ramVal.textContent = `${sysState.ram_percent}%`;
  if (ramPill && sysState.ram_total_gb > 0) {
    ramPill.title = `RAM: ${sysState.ram_used_gb} GB / ${sysState.ram_total_gb} GB (${sysState.ram_percent}%)`;
  }

  const cpuVal = document.getElementById("cpu-val");
  if (cpuVal) cpuVal.textContent = `${sysState.cpu_percent}%`;

  const volIcon = document.getElementById("vol-icon");
  const volVal = document.getElementById("vol-val");
  if (volIcon) volIcon.innerHTML = volumeIconSvg(sysState.volume, sysState.muted);
  if (volVal) volVal.textContent = sysState.muted ? "Mudo" : `${sysState.volume}%`;

  const langVal = document.getElementById("lang-val");
  if (langVal) langVal.textContent = sysState.keyboard_layout || "POR";
}

function updateClockAndCalendar() {
  const cal = formatCalendarInfo(new Date());
  const timeEl = document.getElementById("clock-time");
  const dateEl = document.getElementById("clock-date");
  const calDay = document.getElementById("cal-day-name");
  const calNum = document.getElementById("cal-day-num");
  const calSub = document.getElementById("cal-sub");

  if (timeEl) timeEl.textContent = cal.time;
  if (dateEl) dateEl.textContent = cal.date;
  if (calDay) calDay.textContent = cal.badgeDay;
  if (calNum) calNum.textContent = cal.dayNum;
  if (calSub) calSub.textContent = cal.subtitle;
}

function createAppTile(item: AppTileData): HTMLDivElement {
  const el = document.createElement("div");
  el.className = "app-tile";
  el.title = item.name;
  if (item.hwnds.length > 0) el.classList.add("running");
  if (item.isFocused) el.classList.add("focused");

  if (item.icon) {
    const img = document.createElement("img");
    img.src = item.icon;
    img.alt = item.name;
    img.draggable = false;
    el.appendChild(img);
  } else {
    const fb = document.createElement("div");
    fb.className = "app-fallback";
    fb.textContent = (item.name[0] || "A").toUpperCase();
    el.appendChild(fb);
  }

  const ind = document.createElement("div");
  ind.className = "app-indicator";
  el.appendChild(ind);

  el.addEventListener("click", () => {
    closeContextMenu();
    if (item.hwnds.length > 0) {
      invoke("cmd_focus_window", { hwnd: item.hwnds[0] });
    } else {
      invoke("cmd_launch_app", { exePath: item.exePath, args: item.args });
    }
  });

  el.addEventListener("contextmenu", (e) => {
    e.preventDefault();
    showContextMenu(e.clientX, e.clientY, item);
  });

  return el;
}

function updateApps(payload: DockStatePayload) {
  dockState = payload;

  const shell = document.getElementById("lucent-shell");
  if (shell) {
    shell.classList.toggle("autohidden", payload.should_autohide_now);
  }

  const sig = JSON.stringify({
    p: payload.pinned.map((x) => [x.exe_path, x.running_hwnds.length, x.is_focused]),
    u: payload.unpinned_running.map((x) => [x.hwnd, x.is_focused]),
  });

  if (sig === lastAppsSignature) return;
  lastAppsSignature = sig;

  const strip = document.getElementById("apps-strip");
  if (!strip) return;
  strip.innerHTML = "";

  payload.pinned.forEach((p) => {
    strip.appendChild(
      createAppTile({
        name: p.name,
        exePath: p.exe_path,
        args: p.args,
        icon: p.icon,
        hwnds: p.running_hwnds,
        isFocused: p.is_focused,
        isPinned: true,
      })
    );
  });

  if (payload.unpinned_running.length > 0) {
    const sep = document.createElement("div");
    sep.className = "apps-sep";
    strip.appendChild(sep);

    payload.unpinned_running.forEach((u) => {
      strip.appendChild(
        createAppTile({
          name: u.app_name || u.title,
          exePath: u.exe_path,
          args: null,
          icon: u.icon,
          hwnds: [u.hwnd],
          isFocused: u.is_focused,
          isPinned: false,
        })
      );
    });
  }
}

document.addEventListener("click", closeContextMenu);

async function init() {
  mountShell();
  updateSystemWidgets();

  try {
    const [initialDock, initialSys] = await Promise.all([
      invoke<DockStatePayload>("get_dock_state"),
      invoke<SystemStatus>("get_system_info"),
    ]);
    sysState = initialSys;
    updateApps(initialDock);
    updateSystemWidgets();
  } catch {
    // wait for events
  }

  setInterval(updateClockAndCalendar, 1000);

  await listen<DockStatePayload>("dock-state-updated", (event) => {
    updateApps(event.payload);
  });

  await listen<SystemStatus>("system-status-updated", (event) => {
    sysState = event.payload;
    updateSystemWidgets();
  });
}

init();
