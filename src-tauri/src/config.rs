use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PinnedApp {
    pub id: String,
    pub name: String,
    pub exe_path: String,
    #[serde(default)]
    pub args: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub hide_native_taskbar: bool,
    pub dock_autohide: bool,
    pub dock_magnification: bool,
    pub dock_icon_size: u32,
    pub pinned_apps: Vec<PinnedApp>,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut pinned = vec![
            PinnedApp {
                id: "explorer".into(),
                name: "Finder (Explorador)".into(),
                exe_path: r"C:\Windows\explorer.exe".into(),
                args: None,
            },
            PinnedApp {
                id: "edge".into(),
                name: "Microsoft Edge".into(),
                exe_path: r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe".into(),
                args: None,
            },
            PinnedApp {
                id: "notepad".into(),
                name: "Bloco de Notas".into(),
                exe_path: r"C:\Windows\System32\notepad.exe".into(),
                args: None,
            },
            PinnedApp {
                id: "powershell".into(),
                name: "Terminal".into(),
                exe_path: r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe".into(),
                args: None,
            },
            PinnedApp {
                id: "calc".into(),
                name: "Calculadora".into(),
                exe_path: r"C:\Windows\System32\calc.exe".into(),
                args: None,
            },
        ];

        // Keep only executables that actually exist on disk (fallback keeps Explorer)
        let existing: Vec<PinnedApp> = pinned
            .drain(..)
            .filter(|a| std::path::Path::new(&a.exe_path).exists())
            .collect();

        Self {
            hide_native_taskbar: true,
            dock_autohide: false,
            dock_magnification: true,
            dock_icon_size: 48,
            pinned_apps: existing,
        }
    }
}

fn config_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("hrztb").join("config.json")
}

pub fn load_config() -> AppConfig {
    let path = config_path();
    if let Ok(text) = fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<AppConfig>(&text) {
            return cfg;
        }
    }
    let cfg = AppConfig::default();
    let _ = save_config(&cfg);
    cfg
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())
}
