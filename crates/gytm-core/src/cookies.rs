use crate::error::{YError, YResult, log_to_file};
use reqwest::cookie::Jar;
use std::{
    fs::{File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

use crate::cookies::{
    chromium::{
        build_jar_from_chromium_cookies, filter_exp_chromium_cookies,
        get_chromium_profiles_from_root, read_chromium_cookies,
    },
    gecko::{
        build_jar_from_gecko_cookies, filter_exp_gecko_cookies, get_gecko_profiles_from_ini,
        get_gecko_profiles_from_sqlite, read_gecko_cookies,
    },
};
mod browser;
mod chromium;
mod gecko;

pub use browser::{ALL_BROWSERS, Account, Browser, BrowserEngine, BrowserProfile, GeckoContainer};
pub use gecko::get_gecko_containers_from_profile;

pub fn get_profiles_from_browser(browser: &Browser) -> YResult<Vec<BrowserProfile>> {
    match browser.get_root_path() {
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
            let container_id = container
                .ok_or(YError::MissApiClientContext("Gecko container".to_string()))?
                .id;
            let cookies = read_gecko_cookies(db_path, container_id).await?;
            let exp_filtered_cookies = filter_exp_gecko_cookies(cookies)?;
            build_jar_from_gecko_cookies(exp_filtered_cookies)
        }
        BrowserEngine::Chromium => {
            let cookies = read_chromium_cookies(db_path, browser).await?;
            let exp_filtered_cookies = filter_exp_chromium_cookies(cookies)?;
            build_jar_from_chromium_cookies(exp_filtered_cookies)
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

static TEMP_SQLITE_COUNTER: AtomicU64 = AtomicU64::new(0);

pub(super) struct TempSqlite {
    path: PathBuf,
}

impl TempSqlite {
    pub(super) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempSqlite {
    fn drop(&mut self) {
        cleanup_temp_sqlite(&self.path);
    }
}

fn cleanup_temp_sqlite(tmp_path: &Path) {
    let _ = std::fs::remove_file(tmp_path);
    let _ = std::fs::remove_file(format!("{}-wal", tmp_path.display()));
    let _ = std::fs::remove_file(format!("{}-shm", tmp_path.display()));
}

fn copy_to_new_file(src: &Path, dst: &Path) -> io::Result<()> {
    let mut src_file = File::open(src)?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut dst_file = options.open(dst)?;
    io::copy(&mut src_file, &mut dst_file)?;
    dst_file.flush()
}

pub(super) fn copy_sqlite_with_wal(db_path: &Path, prefix: &str) -> YResult<TempSqlite> {
    let tmp_dir = std::env::temp_dir();
    let mut last_err = None;

    for _ in 0..8 {
        let counter = TEMP_SQLITE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp_path = tmp_dir.join(format!(
            "{}_{}_{}_{}.sqlite",
            prefix,
            std::process::id(),
            nanos,
            counter
        ));

        match copy_to_new_file(db_path, &tmp_path) {
            Ok(()) => {
                let guard = TempSqlite { path: tmp_path };
                for ext in ["-wal", "-shm"] {
                    let src = PathBuf::from(format!("{}{}", db_path.display(), ext));
                    if !src.exists() {
                        continue;
                    }
                    let dst = PathBuf::from(format!("{}{}", guard.path().display(), ext));
                    match copy_to_new_file(&src, &dst) {
                        Ok(()) => {}
                        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                        Err(e) => return Err(e.into()),
                    }
                }
                return Ok(guard);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                last_err = Some(e);
            }
            Err(e) => {
                cleanup_temp_sqlite(&tmp_path);
                return Err(e.into());
            }
        }
    }

    Err(last_err
        .unwrap_or_else(|| io::Error::other("failed to create unique temp sqlite file"))
        .into())
}

pub(super) fn format_cookie_string(
    name: &str,
    value: &str,
    host: &str,
    path: &str,
    is_secure: bool,
    is_http_only: bool,
) -> String {
    let mut cookie = format!("{name}={value}");
    if !path.is_empty() {
        cookie.push_str(&format!("; Path={path}"));
    }
    if !host.is_empty() {
        cookie.push_str(&format!("; Domain={host}"));
    }
    if is_secure {
        cookie.push_str("; Secure");
    }
    if is_http_only {
        cookie.push_str("; HttpOnly");
    }
    cookie
}
