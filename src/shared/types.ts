export interface PinnedAppView {
  id: string;
  name: string;
  exe_path: string;
  args: string | null;
  icon: string | null;
  running_hwnds: number[];
  is_focused: boolean;
}

export interface RunningApp {
  hwnd: number;
  pid: number;
  title: string;
  exe_path: string;
  app_name: string;
  is_focused: boolean;
  is_minimized: boolean;
  icon: string | null;
}

export interface DockStatePayload {
  pinned: PinnedAppView[];
  unpinned_running: RunningApp[];
  active_app_name: string;
  recycle_bin_items: number;
  hide_native_taskbar: boolean;
  dock_autohide: boolean;
  dock_magnification: boolean;
  should_autohide_now: boolean;
}

export interface SystemStatus {
  battery_percent: number;
  battery_charging: boolean;
  has_battery: boolean;
  volume: number;
  muted: boolean;
  recycle_bin_items: number;
  cpu_percent: number;
  ram_percent: number;
  ram_used_gb: number;
  ram_total_gb: number;
  keyboard_layout: string;
}
