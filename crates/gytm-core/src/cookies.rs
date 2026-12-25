use crate::error::{YError, YResult, log_to_file};
use reqwest::cookie::Jar;
use std::path::{Path, PathBuf};

use crate::cookies::{
    chromium::{
        build_jar_sapisid_from_chromium_cookies, filter_exp_chromium_cookies,
        get_chromium_profiles_from_root, read_chromium_cookies,
    },
    gecko::{
        build_jar_from_gecko_cookies, filter_exp_gecko_cookies, get_gecko_profiles_from_ini,
        get_gecko_profiles_from_sqlite, read_gecko_cookies,
    },
};
mod chromium;
mod gecko;
mod models;

pub use gecko::get_gecko_containers_from_profile;
pub use models::{ALL_BROWSERS, Account, Browser, BrowserEngine, BrowserProfile, GeckoContainer};

pub fn get_profiles_from_browser(browser: &Browser) -> YResult<Vec<BrowserProfile>> {
    match get_root_path_from_browser(browser) {
        Some(root) => {
            let engine = browser.engine();
            let profiles = match engine {
                BrowserEngine::Gecko => {
                    let profiles = get_gecko_profiles_from_sqlite(&root)?;
                    if !profiles.is_empty() {
                        return Ok(profiles);
                    }
                    get_gecko_profiles_from_ini(&root)?
                }
                BrowserEngine::Chromium => get_chromium_profiles_from_root(&root)?,
            };
            Ok(profiles)
        }
        None => Err(YError::InvalidPath(format!("{:?} root directory", browser))),
    }
}

pub async fn load_cookies(
    browser: &Browser,
    profile: &BrowserProfile,
    container: Option<&GeckoContainer>,
) -> YResult<(Jar, String)> {
    let result = load_cookies_inner(browser, profile, container).await;
    if let Err(e) = &result {
        log_to_file(format!(
            "Failed to load cookies from :\n - BROWSER: {:?}\n - PROFILE: {:?}\n - CONTAINER: {:?}\n - Error: {e}",
            browser, profile, container
        ));
    }
    result
}

async fn load_cookies_inner(
    browser: &Browser,
    profile: &BrowserProfile,
    container: Option<&GeckoContainer>,
) -> YResult<(Jar, String)> {
    let engine = browser.engine();
    let db_path = get_db_path_from_profile_path(&profile.path, &engine)
        .ok_or_else(|| YError::InvalidPath(format!("{:?}'s db file", browser)))?;
    let res = match engine {
        BrowserEngine::Gecko => {
            let cookies = read_gecko_cookies(
                &db_path,
                container
                    .ok_or(YError::MissApiClientContext("Gecko container".to_string()))?
                    .id,
            )?;
            let exp_filtered_cookies = filter_exp_gecko_cookies(cookies)?;

            build_jar_from_gecko_cookies(exp_filtered_cookies)
        }
        BrowserEngine::Chromium => {
            let cookies = read_chromium_cookies(&db_path, browser).await?;
            let exp_filtered_cookies = filter_exp_chromium_cookies(cookies)?;
            build_jar_sapisid_from_chromium_cookies(exp_filtered_cookies)
        }
    };
    log_to_file(format!(
        "Loaded cookies from:\n - BROWSER: {:?}\n - PROFILE: {:?}\n - CONTAINER: {:?}",
        browser, profile, container
    ));
    res
}

pub(super) fn get_db_path_from_profile_path(
    profile_path: &Path,
    browser_engine: &BrowserEngine,
) -> Option<PathBuf> {
    let cookie_filename = match browser_engine {
        BrowserEngine::Gecko => "cookies.sqlite",
        BrowserEngine::Chromium => "Cookies",
    };
    let cookie_filepath = profile_path.join(cookie_filename);
    if !cookie_filepath.exists() {
        return None;
    }
    Some(cookie_filepath)
}

pub(super) fn get_file_path_from_root_and_filename(
    root: &Path,
    file_name: &str,
) -> Option<PathBuf> {
    let file_path = root.join(file_name);
    if !file_path.exists() || !file_path.is_file() {
        return None;
    }
    Some(file_path)
}

pub(super) fn copy_sqlite_with_wal(db_path: &Path, prefix: &str) -> YResult<PathBuf> {
    let tmp_dir = std::env::temp_dir();
    let unique_name = format!("{}_{}.sqlite", prefix, std::process::id());
    let tmp_path = tmp_dir.join(unique_name);

    std::fs::copy(db_path, &tmp_path)?;

    for ext in ["-wal", "-shm"] {
        let src = PathBuf::from(format!("{}{}", db_path.display(), ext));
        if src.exists() {
            let dst = PathBuf::from(format!("{}{}", tmp_path.display(), ext));
            let _ = std::fs::copy(&src, &dst);
        }
    }
    Ok(tmp_path)
}

pub(super) fn cleanup_temp_sqlite(tmp_path: &Path) {
    let _ = std::fs::remove_file(tmp_path);
    let _ = std::fs::remove_file(format!("{}-wal", tmp_path.display()));
    let _ = std::fs::remove_file(format!("{}-shm", tmp_path.display()));
}

fn get_root_path_from_browser(browser: &Browser) -> Option<PathBuf> {
    let config_dir = dirs::config_dir().unwrap_or_default();
    let home_dir = dirs::home_dir().unwrap_or_default();
    let roots = match browser {
        Browser::Chromium => vec![
            "chromium",
            "snap/chromium/common/chromium",
            ".var/app/org.chromium.Chromium/config/chromium",
        ],
        Browser::GoogleChrome => vec![
            "google-chrome",
            "google-chrome-beta",
            "google-chrome-unstable",
            "snap/google-chrome/common/.config/google-chrome",
            ".var/app/com.google.Chrome/config/google-chrome",
        ],
        Browser::Brave => vec![
            "BraveSoftware/Brave-Browser",
            "BraveSoftware/Brave-Browser-Beta",
            "BraveSoftware/Brave-Browser-Dev",
            "BraveSoftware/Brave-Browser-Nightly",
            "snap/brave/common/.config/BraveSoftware/Brave-Browser",
            ".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser",
        ],
        Browser::BraveOrigin => vec![
            "BraveSoftware/Brave-Origin",
            "BraveSoftware/Brave-Origin-Beta",
            "BraveSoftware/Brave-Origin-Nightly",
            "snap/brave/common/.config/BraveSoftware/Brave-Browser-Beta",
            ".var/app/com.brave.Browser/config/BraveSoftware/Brave-Browser-Nightly",
        ],
        Browser::Edge => vec![
            "microsoft-edge",
            "microsoft-edge-beta",
            "microsoft-edge-dev",
            ".var/app/com.microsoft.Edge/config/microsoft-edge",
        ],
        Browser::Vivaldi => vec![
            "vivaldi",
            "vivaldi-beta",
            "vivaldi-snapshot",
            ".var/app/com.vivaldi.Vivaldi/config/vivaldi",
        ],
        Browser::FireFox => vec![
            "mozilla/firefox",
            ".mozilla/firefox",
            ".mozilla/firefox-trunk",
            "snap/firefox/common/.mozilla/firefox",
            ".var/app/org.mozilla.firefox/.mozilla/firefox",
        ],
        Browser::LibreWolf => vec![
            "librewolf/librewolf",
            ".var/app/io.gitlab.LibreWolf-Community/.librewolf",
        ],
        Browser::Zen => vec![
            "zen",
            ".zen",
            ".var/app/app.zen_browser.zen/data/zen",
            ".var/app/app.zen_browser.zen/.zen/",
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
