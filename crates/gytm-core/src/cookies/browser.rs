use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserEngine {
    Gecko,
    Chromium,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum Browser {
    // Chromium
    #[serde(alias = "Chrome")]
    Chromium,
    GoogleChrome,
    Brave,
    BraveOrigin,
    Edge,
    Vivaldi,
    // Gecko
    FireFox,
    LibreWolf,
    Zen,
}

impl Browser {
    pub const fn engine(&self) -> BrowserEngine {
        match self {
            Browser::LibreWolf | Browser::FireFox | Browser::Zen => BrowserEngine::Gecko,
            _ => BrowserEngine::Chromium,
        }
    }
    pub fn get_root_path(&self) -> Option<PathBuf> {
        let config_dir = dirs::config_dir().unwrap_or_default();
        let home_dir = dirs::home_dir().unwrap_or_default();
        let roots: &[&str] = match self {
            Browser::Chromium => &[
                "chromium",
                "snap/chromium/common/chromium",
                ".var/app/org.chromium.Chromium/config/chromium",
            ],
            Browser::GoogleChrome => &[
                "google-chrome",
                "google-chrome-beta",
                "google-chrome-unstable",
                "snap/google-chrome/common/.config/google-chrome",
                ".var/app/com.google.Chrome/config/google-chrome",
            ],
            Browser::Brave => &[
                "BraveSoftware/Brave-Browser",
                "BraveSoftware/Brave-Browser-Beta",
                "BraveSoftware/Brave-Browser-Dev",
                "BraveSoftware/Brave-Browser-Nightly",
                "snap/brave/common/.config/BraveSoftware/Brave-Browser",
                ".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser",
            ],
            Browser::BraveOrigin => &[
                "BraveSoftware/Brave-Origin",
                "BraveSoftware/Brave-Origin-Beta",
                "BraveSoftware/Brave-Origin-Nightly",
                "snap/brave/common/.config/BraveSoftware/Brave-Browser-Beta",
                ".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser-Nightly",
            ],
            Browser::Edge => &[
                "microsoft-edge",
                "microsoft-edge-beta",
                "microsoft-edge-dev",
                ".var/app/com.microsoft.Edge/config/microsoft-edge",
            ],
            Browser::Vivaldi => &[
                "vivaldi",
                "vivaldi-beta",
                "vivaldi-snapshot",
                ".var/app/com.vivaldi.Vivaldi/config/vivaldi",
            ],
            Browser::FireFox => &[
                "mozilla/firefox",
                ".mozilla/firefox",
                ".mozilla/firefox-trunk",
                "snap/firefox/common/.mozilla/firefox",
                ".var/app/org.mozilla.firefox/.mozilla/firefox",
            ],
            Browser::LibreWolf => &[
                "librewolf/librewolf",
                ".var/app/io.gitlab.LibreWolf-Community/.librewolf",
            ],
            Browser::Zen => &[
                "zen",
                ".zen",
                ".var/app/app.zen_browser.zen/data/zen",
                ".var/app/ap&n_browser.zen/.zen/",
            ],
        };
        for p in roots {
            let temp_path = config_dir.join(p);
            if temp_path.exists() {
                return Some(temp_path);
            }
            let temp_path = home_dir.join(p);
            if temp_path.exists() {
                return Some(temp_path);
            }
        }
        None
    }
}

pub static ALL_BROWSERS: &[Browser] = &[
    Browser::Chromium,
    Browser::GoogleChrome,
    Browser::Brave,
    Browser::BraveOrigin,
    Browser::Edge,
    Browser::Vivaldi,
    Browser::FireFox,
    Browser::LibreWolf,
    Browser::Zen,
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserProfile {
    pub name: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeckoContainer {
    pub name: String,
    pub id: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Account {
    pub email: String,
    pub auth_user: usize,
}
