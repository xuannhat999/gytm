use std::path::Path;

#[cfg(target_os = "linux")]
use std::collections::HashMap;

use aes::cipher::{BlockModeDecrypt, KeyIvInit, block_padding::Pkcs7};
use pbkdf2::pbkdf2_hmac;
use reqwest::{Url, cookie::Jar};
use rusqlite::Connection;
use sha1::Sha1;
use sha2::{Digest, Sha256};

#[cfg(target_os = "linux")]
use zbus::{Connection as DbusConnection, DynamicType, Message, OwnedObjectPath, Variant};

use crate::{
    api::{YTM_DOMAIN, YTM_URL},
    cookies::{
        Browser, BrowserProfile, cleanup_temp_sqlite, copy_sqlite_with_wal,
        get_file_path_from_root_and_filename,
    },
    error::{YError, YResult, log_to_file},
};

type Aes128CbcDec = cbc::Decryptor<aes::Aes128>;

const KEYRING_SALT: &[u8; 9] = b"saltysalt";
const CBC_IV: [u8; 16] = [b' '; 16];

pub(crate) fn get_chromium_profiles_from_root(root: &Path) -> YResult<Vec<BrowserProfile>> {
    let local_state_path = get_file_path_from_root_and_filename(root, "Local State");
    if let Some(local_state) = local_state_path {
        let content = std::fs::read_to_string(&local_state)?;
        let json = gjson::get(&content, "profile.info_cache");
        if !json.exists() {
            return Err(YError::InvalidFileContent(local_state));
        }
        let mut profiles: Vec<BrowserProfile> = Vec::new();
        json.each(|key, value| {
            let name = value.get("name");
            if name.exists() {
                let path = root.join(key.to_string());
                if path.exists() && path.is_dir() {
                    profiles.push(BrowserProfile {
                        name: name.str().to_string(),
                        path,
                    });
                }
            } else {
                return false;
            }
            true
        });
        return Ok(profiles);
    }
    Ok(Vec::new())
}

pub(crate) async fn read_chromium_cookies(
    db_path: &Path,
    browser: &Browser,
) -> YResult<Vec<ChromiumCookie>> {
    let keys = get_chromium_encryption_keys(browser).await;
    read_chromium_cookies_with_keys(db_path, &keys)
}

fn read_chromium_cookies_with_keys(
    db_path: &Path,
    keys: &[[u8; 16]],
) -> YResult<Vec<ChromiumCookie>> {
    let tmp_path = copy_sqlite_with_wal(db_path, "chromium_cookies")?;

    let result = (|| -> YResult<Vec<ChromiumCookie>> {
        let conn = Connection::open(&tmp_path)?;
        let host_pattern = format!("%{}", YTM_DOMAIN);
        let mut stmt = conn.prepare(
            "SELECT host_key, name, value, CAST(encrypted_value AS BLOB), path, expires_utc, is_secure, is_httponly
             FROM cookies
             WHERE host_key LIKE ?1",
        )?;
        let rows = stmt
            .query_map(rusqlite::params![host_pattern], |row| {
                Ok(RawChromiumCookie {
                    host: row.get(0)?,
                    name: row.get(1)?,
                    value: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    encrypted_value: row.get::<_, Option<Vec<u8>>>(3)?.unwrap_or_default(),
                    path: row.get(4)?,
                    expires_utc: row.get(5)?,
                    is_secure: row.get::<_, i64>(6)? != 0,
                    is_http_only: row.get::<_, i64>(7)? != 0,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut cookies = Vec::new();
        let mut first_error = None;
        for raw in rows {
            match decrypt_cookie_value(&raw, keys) {
                Ok(value) => cookies.push(ChromiumCookie {
                    name: raw.name,
                    value,
                    host: raw.host,
                    path: raw.path,
                    expires: chromium_timestamp_to_unix(raw.expires_utc),
                    is_secure: raw.is_secure,
                    is_http_only: raw.is_http_only,
                }),
                Err(e) => {
                    log_to_file(format!(
                        "Skipping undecryptable Chromium cookie '{}' for host '{}': {e}",
                        raw.name, raw.host
                    ));
                    if first_error.is_none() {
                        first_error = Some(e);
                    }
                }
            }
        }
        if cookies.is_empty()
            && let Some(e) = first_error
        {
            return Err(e);
        }
        Ok(cookies)
    })();

    cleanup_temp_sqlite(&tmp_path);
    result
}

pub(crate) fn filter_exp_chromium_cookies(
    cookies: Vec<ChromiumCookie>,
) -> YResult<Vec<ChromiumCookie>> {
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    let valid_cookies: Vec<ChromiumCookie> = cookies
        .into_iter()
        .filter(|c| {
            let not_expired = match c.expires {
                None => true,
                Some(exp) => exp > now_secs,
            };
            not_expired && !c.name.is_empty() && !c.value.is_empty()
        })
        .collect();
    if valid_cookies.is_empty() {
        return Err(YError::CookieExpired);
    }
    Ok(valid_cookies)
}

pub(crate) fn build_jar_sapisid_from_chromium_cookies(
    cookies: Vec<ChromiumCookie>,
) -> YResult<(Jar, String)> {
    let url = YTM_URL.parse::<Url>()?;
    let jar = Jar::default();
    let mut sapisid: Option<String> = None;
    for cookie in cookies {
        if cookie.name == "SAPISID" {
            sapisid = Some(cookie.value.clone());
        }
        let cookie_str = format!(
            "{}={}; Path={}; Secure; HttpOnly",
            cookie.name, cookie.value, cookie.path
        );
        jar.add_cookie_str(&cookie_str, &url);
    }
    sapisid
        .map(|sapisid| (jar, sapisid))
        .ok_or(YError::InvalidCookie)
}

fn chromium_timestamp_to_unix(expires_utc: i64) -> Option<i64> {
    const CHROMIUM_EPOCH_DELTA_SECS: i64 = 11_644_473_600;
    if expires_utc <= 0 {
        return None;
    }
    Some(expires_utc / 1_000_000 - CHROMIUM_EPOCH_DELTA_SECS)
}

async fn get_chromium_encryption_keys(browser: &Browser) -> Vec<[u8; 16]> {
    let crypt_name = chromium_crypt_name(browser);
    let mut passwords = get_linux_keyring_passwords(crypt_name).await;
    passwords.push("peanuts".to_string());
    passwords.push(String::new());

    let mut keys = Vec::new();
    for password in passwords {
        let mut key = [0u8; 16];
        pbkdf2_hmac::<Sha1>(password.as_bytes(), KEYRING_SALT, 1, &mut key);
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

fn chromium_crypt_name(browser: &Browser) -> &'static str {
    match browser {
        Browser::Chromium => "chromium",
        Browser::GoogleChrome => "chrome",
        Browser::Brave | Browser::BraveOrigin => "brave",
        Browser::Edge => "chromium",
        Browser::Vivaldi => "chrome",
        _ => "chromium",
    }
}

fn decrypt_cookie_value(raw: &RawChromiumCookie, keys: &[[u8; 16]]) -> YResult<String> {
    if !raw.value.is_empty() {
        return Ok(raw.value.clone());
    }
    if raw.encrypted_value.is_empty() {
        return Ok(String::new());
    }
    if raw.encrypted_value.len() < 3 {
        return Err(YError::CookieDecryptError(format!(
            "cookie '{}' has truncated encrypted value",
            raw.name
        )));
    }

    let prefix = &raw.encrypted_value[..3];
    if prefix != b"v10" && prefix != b"v11" {
        return Err(YError::CookieDecryptError(format!(
            "cookie '{}' uses unsupported encryption prefix '{}'",
            raw.name,
            String::from_utf8_lossy(prefix)
        )));
    }

    let ciphertext = &raw.encrypted_value[3..];
    if ciphertext.is_empty() || ciphertext.len() & 15 != 0 {
        return Err(YError::CookieDecryptError(format!(
            "cookie '{}' has invalid encrypted value length",
            raw.name
        )));
    }

    let host_hash = Sha256::digest(raw.host.as_bytes());
    for key in keys {
        let cipher = Aes128CbcDec::new(key.into(), &CBC_IV.into());
        let mut buf = ciphertext.to_vec();
        let Ok(plaintext) = cipher.decrypt_padded::<Pkcs7>(&mut buf) else {
            continue;
        };
        let plaintext = if plaintext.len() >= 32 && plaintext[..32] == host_hash[..] {
            &plaintext[32..]
        } else {
            plaintext
        };
        if let Ok(value) = std::str::from_utf8(plaintext) {
            return Ok(value.to_string());
        }
    }

    Err(YError::CookieDecryptError(format!(
        "failed to decrypt cookie '{}' for host '{}'",
        raw.name, raw.host
    )))
}

#[cfg(target_os = "linux")]
async fn get_linux_keyring_passwords(crypt_name: &str) -> Vec<String> {
    let mut passwords = Vec::new();
    for schema in [
        "chrome_libsecret_os_crypt_password_v2",
        "chrome_libsecret_os_crypt_password_v1",
    ] {
        if let Some(password) = get_password_libsecret(schema, crypt_name).await
            && !password.is_empty()
            && !passwords.contains(&password)
        {
            passwords.push(password);
        }
    }
    if let Some(password) = get_password_kwallet(crypt_name).await
        && !password.is_empty()
        && !passwords.contains(&password)
    {
        passwords.push(password);
    }
    passwords
}

#[cfg(target_os = "linux")]
async fn libsecret_call<T>(
    connection: &DbusConnection,
    method: &str,
    args: T,
) -> zbus::Result<Message>
where
    T: serde::ser::Serialize + DynamicType,
{
    connection
        .call_method(
            Some("org.freedesktop.secrets"),
            "/org/freedesktop/secrets",
            Some("org.freedesktop.Secret.Service"),
            method,
            &args,
        )
        .await
}

#[cfg(target_os = "linux")]
async fn get_password_libsecret(schema: &str, crypt_name: &str) -> Option<String> {
    let connection = DbusConnection::session().await.ok()?;
    let mut attributes = HashMap::<&str, &str>::new();
    attributes.insert("xdg:schema", schema);
    attributes.insert("application", crypt_name);
    let message = libsecret_call(&connection, "SearchItems", &attributes)
        .await
        .ok()?;
    let (unlocked, locked): (Vec<OwnedObjectPath>, Vec<OwnedObjectPath>) =
        message.body().deserialize().ok()?;
    let item = if let Some(item) = unlocked.first() {
        item.clone()
    } else {
        let item = locked.first()?;
        let message = libsecret_call(&connection, "Unlock", vec![item.clone()])
            .await
            .ok()?;
        let (unlocked, _prompt): (Vec<OwnedObjectPath>, OwnedObjectPath) =
            message.body().deserialize().ok()?;
        unlocked.first()?.clone()
    };

    let message = libsecret_call(&connection, "OpenSession", &("plain", Variant::new("")))
        .await
        .ok()?;
    let (_output, session): (Variant, OwnedObjectPath) = message.body().deserialize().ok()?;

    let message = libsecret_call(&connection, "GetSecrets", &(vec![item.clone()], session))
        .await
        .ok()?;
    let reply: HashMap<OwnedObjectPath, (OwnedObjectPath, Vec<u8>, Vec<u8>, String)> =
        message.body().deserialize().ok()?;
    let secret = &reply.get(&item)?.2;
    String::from_utf8(secret.clone()).ok()
}

#[cfg(target_os = "linux")]
async fn kwallet_call<T>(
    connection: &DbusConnection,
    service: &str,
    object_path: &str,
    method: &str,
    args: T,
) -> zbus::Result<Message>
where
    T: serde::ser::Serialize + DynamicType,
{
    connection
        .call_method(
            Some(service),
            object_path,
            Some("org.kde.KWallet"),
            method,
            &args,
        )
        .await
}

#[cfg(target_os = "linux")]
async fn get_password_kwallet(crypt_name: &str) -> Option<String> {
    for (service, object_path) in [
        ("org.kde.kwalletd6", "/modules/kwalletd6"),
        ("org.kde.kwalletd5", "/modules/kwalletd5"),
    ] {
        if let Some(password) =
            get_password_kwallet_from_service(service, object_path, crypt_name).await
        {
            return Some(password);
        }
    }
    None
}

#[cfg(target_os = "linux")]
async fn get_password_kwallet_from_service(
    service: &str,
    object_path: &str,
    crypt_name: &str,
) -> Option<String> {
    const APP_ID: &str = "gytm";
    let connection = DbusConnection::session().await.ok()?;
    let capitalized = capitalize(crypt_name);
    let folder = format!("{} Keys", capitalized);
    let key = format!("{} Safe Storage", capitalized);

    let message = kwallet_call(&connection, service, object_path, "networkWallet", ())
        .await
        .ok()?;
    let network_wallet: String = message.body().deserialize().ok()?;
    let message = kwallet_call(
        &connection,
        service,
        object_path,
        "open",
        (network_wallet.clone(), 0_i64, APP_ID),
    )
    .await
    .ok()?;
    let handle: i32 = message.body().deserialize().ok()?;
    let message = kwallet_call(
        &connection,
        service,
        object_path,
        "readPassword",
        (handle, folder, key, APP_ID),
    )
    .await
    .ok()?;
    let password: String = message.body().deserialize().ok()?;
    let _ = kwallet_call(
        &connection,
        service,
        object_path,
        "close",
        (network_wallet, false),
    )
    .await;
    if password.is_empty() {
        None
    } else {
        Some(password)
    }
}

#[cfg(target_os = "linux")]
fn capitalize(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

struct RawChromiumCookie {
    host: String,
    name: String,
    value: String,
    encrypted_value: Vec<u8>,
    path: String,
    expires_utc: i64,
    is_secure: bool,
    is_http_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChromiumCookie {
    pub(crate) name: String,
    pub(crate) value: String,
    pub(crate) host: String,
    pub(crate) path: String,
    pub(crate) expires: Option<i64>,
    pub(crate) is_secure: bool,
    pub(crate) is_http_only: bool,
}

#[cfg(test)]
#[path = "tests/chromium.rs"]
mod tests;
