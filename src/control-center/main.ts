import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { DockStatePayload, SystemStatus } from "../shared/types";

const root = document.getElementById("cc-root")!;

let sys: SystemStatus = {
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

let hideNativeTaskbar = true;
let dockAutohide = false;

function render() {
  root.innerHTML = `
    <div class="cc-panel">
      <div class="cc-grid-2">
        <div class="cc-card">
          <div class="cc-toggle-row" id="cc-wifi">
            <div class="cc-circle-btn active">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round">
                <path d="M5 12.55a11 11 0 0 1 14.08 0"/>
                <path d="M8.53 16.11a6 6 0 0 1 6.95 0"/>
                <circle cx="12" cy="20" r="1" fill="#fff"/>
              </svg>
            </div>
            <div class="cc-label">
              <span class="cc-title">Wi-Fi</span>
              <span class="cc-sub">Abrir rede</span>
            </div>
          </div>

          <div class="cc-toggle-row" id="cc-bt">
            <div class="cc-circle-btn active">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <polyline points="6.5 6.5 17.5 17.5 12 23 12 1 17.5 6.5 6.5 17.5"/>
              </svg>
            </div>
            <div class="cc-label">
              <span class="cc-title">Bluetooth</span>
              <span class="cc-sub">Dispositivos</span>
            </div>
          </div>
        </div>

        <div class="cc-card">
          <div class="cc-toggle-row" id="cc-native-tb">
            <div class="cc-circle-btn ${hideNativeTaskbar ? "active-green" : ""}">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round">
                <rect x="3" y="4" width="18" height="16" rx="3"/>
                <line x1="3" y1="16" x2="21" y2="16"/>
              </svg>
            </div>
            <div class="cc-label">
              <span class="cc-title">Barra Nativa</span>
              <span class="cc-sub">${hideNativeTaskbar ? "Oculta" : "Visível"}</span>
            </div>
          </div>

          <div class="cc-toggle-row" id="cc-autohide">
            <div class="cc-circle-btn ${dockAutohide ? "active" : ""}">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round">
                <path d="M12 5v14"/>
                <path d="m19 12-7 7-7-7"/>
              </svg>
            </div>
            <div class="cc-label">
              <span class="cc-title">Auto-Ocultar</span>
              <span class="cc-sub">${dockAutohide ? "Ativado" : "Desativado"}</span>
            </div>
          </div>
        </div>
      </div>

      <div class="cc-card">
        <div class="cc-slider-title">
          <span>Sistema</span>
          <span style="color:var(--text-secondary);font-weight:500;">CPU ${sys.cpu_percent}% • RAM ${sys.ram_percent}%${sys.has_battery ? ` • Bat ${sys.battery_percent}%` : ""}</span>
        </div>
        <div class="cc-toggle-row" id="cc-trash">
          <div class="cc-circle-btn">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round">
              <polyline points="3 6 5 6 21 6"/>
              <path d="M19 6l-1 14H6L5 6"/>
            </svg>
          </div>
          <div class="cc-label">
            <span class="cc-title">Lixeira</span>
            <span class="cc-sub">${sys.recycle_bin_items > 0 ? `${sys.recycle_bin_items} itens (clique para abrir)` : "Vazia"}</span>
          </div>
        </div>
      </div>

      <div class="cc-card">
        <div class="cc-slider-title">
          <span>Som</span>
          <span id="cc-vol-val">${sys.muted ? "Mudo" : sys.volume + "%"}</span>
        </div>
        <div class="cc-slider-wrap">
          <div class="cc-circle-btn ${sys.muted ? "" : "active"}" id="cc-mute-btn" style="width:26px;height:26px;cursor:pointer;" title="Silenciar">
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round">
              <polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/>
              ${
                sys.muted
                  ? '<line x1="22" y1="9" x2="16" y2="15"/><line x1="16" y1="9" x2="22" y2="15"/>'
                  : '<path d="M15.54 8.46a5 5 0 0 1 0 7.07"/>'
              }
            </svg>
          </div>
          <input type="range" min="0" max="100" value="${sys.volume}" class="cc-slider" id="cc-vol-slider" />
        </div>
      </div>

      <div class="cc-footer">
        <button class="cc-action-btn" id="cc-settings">Ajustes</button>
        <button class="cc-action-btn" id="cc-lock">Bloquear</button>
        <button class="cc-action-btn danger" id="cc-quit">Sair</button>
      </div>
    </div>
  `;

  document.getElementById("cc-wifi")?.addEventListener("click", () => {
    invoke("cmd_system_action", { action: "wifi_settings" });
    invoke("cmd_hide_control_center");
  });

  document.getElementById("cc-bt")?.addEventListener("click", () => {
    invoke("cmd_system_action", { action: "bluetooth_settings" });
    invoke("cmd_hide_control_center");
  });

  document.getElementById("cc-native-tb")?.addEventListener("click", async () => {
    hideNativeTaskbar = await invoke<boolean>("cmd_toggle_native_taskbar", {
      hide: !hideNativeTaskbar,
    });
    render();
  });

  document.getElementById("cc-autohide")?.addEventListener("click", async () => {
    dockAutohide = await invoke<boolean>("cmd_toggle_dock_autohide", {
      enabled: !dockAutohide,
    });
    render();
  });

  document.getElementById("cc-trash")?.addEventListener("click", () => {
    invoke("cmd_open_recycle_bin");
    invoke("cmd_hide_control_center");
  });

  document.getElementById("cc-mute-btn")?.addEventListener("click", async () => {
    const nextMuted = !sys.muted;
    await invoke("cmd_set_muted", { muted: nextMuted });
    sys.muted = nextMuted;
    render();
  });

  const slider = document.getElementById("cc-vol-slider") as HTMLInputElement | null;
  slider?.addEventListener("input", () => {
    const val = Number(slider.value);
    sys.volume = val;
    sys.muted = val === 0;
    const valEl = document.getElementById("cc-vol-val");
    if (valEl) valEl.textContent = val === 0 ? "Mudo" : `${val}%`;
    invoke("cmd_set_volume", { percent: val });
  });

  document.getElementById("cc-settings")?.addEventListener("click", () => {
    invoke("cmd_system_action", { action: "settings" });
    invoke("cmd_hide_control_center");
  });

  document.getElementById("cc-lock")?.addEventListener("click", () => {
    invoke("cmd_hide_control_center");
    invoke("cmd_system_action", { action: "lock" });
  });

  document.getElementById("cc-quit")?.addEventListener("click", () => {
    invoke("cmd_quit_app");
  });
}

window.addEventListener("blur", () => {
  invoke("cmd_hide_control_center");
});

window.addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    invoke("cmd_hide_control_center");
  }
});

async function init() {
  try {
    const [dockState, sysInfo] = await Promise.all([
      invoke<DockStatePayload>("get_dock_state"),
      invoke<SystemStatus>("get_system_info"),
    ]);
    hideNativeTaskbar = dockState.hide_native_taskbar;
    dockAutohide = dockState.dock_autohide;
    sys = sysInfo;
  } catch {
    // ignore
  }
  render();

  await listen<SystemStatus>("system-status-updated", (event) => {
    sys = event.payload;
    render();
  });

  await listen<DockStatePayload>("dock-state-updated", (event) => {
    hideNativeTaskbar = event.payload.hide_native_taskbar;
    dockAutohide = event.payload.dock_autohide;
  });
}

init();
