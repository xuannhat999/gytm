use super::*;
use aes::cipher::{BlockModeEncrypt, block_padding::Pkcs7};
use reqwest::cookie::CookieStore;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn get_key(password: &str) -> [u8; 16] {
    let mut key = [0u8; 16];
    pbkdf2_hmac::<Sha1>(password.as_bytes(), KEYRING_SALT, 1, &mut key);
    key
}

fn encrypt_cookie(prefix: &[u8], key: &[u8; 16], plaintext: &[u8]) -> Vec<u8> {
    let mut buf = plaintext.to_vec();
    let len = buf.len();
    buf.resize(len + 16, 0);
    let encrypted = cbc::Encryptor::<aes::Aes128>::new(key.into(), &CBC_IV.into())
        .encrypt_padded::<Pkcs7>(&mut buf, len)
        .unwrap();
    let mut out = prefix.to_vec();
    out.extend_from_slice(encrypted);
    out
}

fn encrypt_v10(key: &[u8; 16], plaintext: &[u8]) -> Vec<u8> {
    encrypt_cookie(b"v10", key, plaintext)
}

fn raw_cookie(encrypted_value: Vec<u8>) -> RawChromiumCookie {
    RawChromiumCookie {
        host: ".youtube.com".to_string(),
        name: "SAPISID".to_string(),
        value: String::new(),
        encrypted_value,
        path: "/".to_string(),
        expires_utc: None,
        is_secure: true,
        is_http_only: true,
    }
}

fn test_db_path(tag: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    std::env::temp_dir().join(format!(
        "gytm_chromium_test_{tag}_{}_{}.sqlite",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ))
}

fn create_cookie_db(path: &Path) -> Connection {
    let _ = std::fs::remove_file(path);
    let conn = Connection::open(path).unwrap();
    conn.execute_batch(
        "CREATE TABLE cookies (
            host_key TEXT, name TEXT, value TEXT, encrypted_value BLOB,
            path TEXT, expires_utc INTEGER, is_secure INTEGER, is_httponly INTEGER
        )",
    )
    .unwrap();
    conn
}

#[test]
fn derives_linux_fallback_key() {
    assert_eq!(
        get_key("peanuts"),
        [
            0xfd, 0x62, 0x1f, 0xe5, 0xa2, 0xb4, 0x02, 0x53, 0x9d, 0xfa, 0x14, 0x7c, 0xa9, 0x27,
            0x27, 0x78
        ]
    );
}

#[test]
fn decrypts_cookie_with_and_without_host_hash() {
    let key = get_key("peanuts");
    let host = ".youtube.com";
    let raw_plain = raw_cookie(encrypt_v10(&key, b"sapisid-value"));
    assert_eq!(
        decrypt_cookie_value(&raw_plain, &[key]).unwrap(),
        "sapisid-value"
    );

    let mut bound = Sha256::digest(host.as_bytes()).to_vec();
    bound.extend_from_slice(b"sapisid-value");
    let raw_bound = raw_cookie(encrypt_v10(&key, &bound));
    assert_eq!(
        decrypt_cookie_value(&raw_bound, &[key]).unwrap(),
        "sapisid-value"
    );
}

#[test]
fn decrypts_v11_and_rejects_corrupt_or_wrong_host_hash() {
    let key = get_key("peanuts");
    let raw_v11 = raw_cookie(encrypt_cookie(b"v11", &key, b"v11-value"));
    assert_eq!(decrypt_cookie_value(&raw_v11, &[key]).unwrap(), "v11-value");

    let mut corrupt = raw_cookie(b"v10bad".to_vec());
    assert!(matches!(
        decrypt_cookie_value(&corrupt, &[key]),
        Err(YError::CookieDecryptError(_))
    ));
    corrupt.encrypted_value = b"v12".to_vec();
    assert!(matches!(
        decrypt_cookie_value(&corrupt, &[key]),
        Err(YError::CookieDecryptError(_))
    ));

    let mut wrong_bound = vec![0xff; 32];
    wrong_bound.extend_from_slice(b"secret");
    let raw_wrong_bound = raw_cookie(encrypt_v10(&key, &wrong_bound));
    assert!(matches!(
        decrypt_cookie_value(&raw_wrong_bound, &[key]),
        Err(YError::CookieDecryptError(_))
    ));
}

#[test]
fn converts_chromium_timestamp() {
    assert_eq!(chromium_timestamp_to_unix(None), None);
    assert_eq!(chromium_timestamp_to_unix(Some(0)), None);
    let unix_secs = 1_700_000_000_i64;
    let chromium = (unix_secs + 11_644_473_600) * 1_000_000;
    assert_eq!(chromium_timestamp_to_unix(Some(chromium)), Some(unix_secs));
}

#[test]
fn reads_and_builds_jar_from_sqlite() {
    let db_path = test_db_path("read");
    let conn = create_cookie_db(&db_path);
    let key = get_key("peanuts");
    let encrypted_value = encrypt_v10(&key, b"sapisid-value");
    conn.execute(
        "INSERT INTO cookies VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        rusqlite::params![
            ".youtube.com",
            "SAPISID",
            "",
            encrypted_value,
            "/",
            0i64,
            1i64,
            1i64
        ],
    )
    .unwrap();
    drop(conn);

    let cookies = read_chromium_cookies_with_keys(&db_path, &[key]).unwrap();
    let cookies = filter_exp_chromium_cookies(cookies).unwrap();
    let (_jar, sapisid) = build_jar_from_chromium_cookies(cookies).unwrap();
    assert_eq!(sapisid, "sapisid-value");
    let _ = std::fs::remove_file(&db_path);
}

#[test]
fn handles_null_expiry_and_rejects_bad_types() {
    let db_path = test_db_path("nulls");
    let conn = create_cookie_db(&db_path);
    conn.execute(
        "INSERT INTO cookies VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        rusqlite::params![
            ".youtube.com",
            "SAPISID",
            "plain-value",
            None::<Vec<u8>>,
            "/",
            None::<i64>,
            None::<i64>,
            None::<i64>
        ],
    )
    .unwrap();
    drop(conn);

    let cookies = read_chromium_cookies_with_keys(&db_path, &[]).unwrap();
    assert_eq!(cookies.len(), 1);
    assert_eq!(cookies[0].expires, None);
    assert!(!cookies[0].is_secure);
    assert!(!cookies[0].is_http_only);
    let _ = std::fs::remove_file(&db_path);

    let bad_db_path = test_db_path("badtype");
    let conn = create_cookie_db(&bad_db_path);
    conn.execute(
        "INSERT INTO cookies VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        rusqlite::params![
            ".youtube.com",
            "SAPISID",
            "plain-value",
            None::<Vec<u8>>,
            "/",
            "not-an-integer",
            1i64,
            1i64
        ],
    )
    .unwrap();
    drop(conn);
    assert!(matches!(
        read_chromium_cookies_with_keys(&bad_db_path, &[]),
        Err(YError::SqliteError(_))
    ));
    let _ = std::fs::remove_file(&bad_db_path);
}

#[test]
fn fails_when_required_sapisid_cannot_be_decrypted() {
    let db_path = test_db_path("sapisid_fail");
    let conn = create_cookie_db(&db_path);
    let key = get_key("peanuts");
    conn.execute(
        "INSERT INTO cookies VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        rusqlite::params![
            ".youtube.com",
            "SAPISID",
            "",
            b"v10bad".to_vec(),
            "/",
            0i64,
            1i64,
            1i64
        ],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO cookies VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        rusqlite::params![
            ".youtube.com",
            "OTHER",
            "",
            encrypt_v10(&key, b"other-value"),
            "/",
            0i64,
            1i64,
            1i64
        ],
    )
    .unwrap();
    drop(conn);

    let err = read_chromium_cookies_with_keys(&db_path, &[key]).unwrap_err();
    assert!(
        matches!(err, YError::CookieDecryptError(ref msg) if msg.contains("SAPISID")),
        "unexpected error: {err}"
    );
    let _ = std::fs::remove_file(&db_path);
}

#[test]
fn filters_expired_and_requires_sapisid_cookie() {
    let expired = ChromiumCookie {
        name: "SAPISID".to_string(),
        value: "value".to_string(),
        host: ".youtube.com".to_string(),
        path: "/".to_string(),
        expires: Some(1),
        is_secure: true,
        is_http_only: true,
    };
    assert!(matches!(
        filter_exp_chromium_cookies(vec![expired]),
        Err(YError::CookieExpired)
    ));

    let other = ChromiumCookie {
        name: "OTHER".to_string(),
        value: "value".to_string(),
        host: ".youtube.com".to_string(),
        path: "/".to_string(),
        expires: None,
        is_secure: true,
        is_http_only: true,
    };
    assert!(matches!(
        build_jar_from_chromium_cookies(vec![other]),
        Err(YError::InvalidCookie)
    ));
}

#[test]
fn builds_jar_with_cookie_attributes_and_domains() {
    let cookies = vec![
        ChromiumCookie {
            name: "SAPISID".to_string(),
            value: "value".to_string(),
            host: ".youtube.com".to_string(),
            path: "/".to_string(),
            expires: None,
            is_secure: true,
            is_http_only: true,
        },
        ChromiumCookie {
            name: "PREF".to_string(),
            value: "pref".to_string(),
            host: "music.youtube.com".to_string(),
            path: "/".to_string(),
            expires: None,
            is_secure: false,
            is_http_only: false,
        },
    ];
    let (jar, sapisid) = build_jar_from_chromium_cookies(cookies).unwrap();
    assert_eq!(sapisid, "value");
    let url = YTM_URL.parse::<Url>().unwrap();
    let header = jar.cookies(&url).unwrap();
    let header = header.to_str().unwrap();
    assert!(header.contains("SAPISID=value"));
    assert!(header.contains("PREF=pref"));

    let insecure = format_cookie_string("PREF", "pref", "music.youtube.com", "/", false, false);
    assert!(!insecure.contains("Secure"));
    assert!(!insecure.contains("HttpOnly"));
    assert!(insecure.contains("Domain=music.youtube.com"));
}

#[test]
fn deserializes_legacy_chrome_browser_name() {
    let browser: Browser = serde_json::from_str("\"Chrome\"").unwrap();
    assert_eq!(browser, Browser::Chromium);
    assert_eq!(
        serde_json::to_string(&Browser::Chromium).unwrap(),
        "\"Chromium\""
    );
}

#[test]
fn temp_sqlite_is_unique_private_and_cleaned_up() {
    let src = test_db_path("temp_src");
    std::fs::write(&src, b"sqlite").unwrap();
    let wal_src = PathBuf::from(format!("{}-wal", src.display()));
    std::fs::write(&wal_src, b"wal").unwrap();

    let a = copy_sqlite_with_wal(&src, "gytm_test_copy").unwrap();
    let b = copy_sqlite_with_wal(&src, "gytm_test_copy").unwrap();
    assert_ne!(a.path(), b.path());
    assert_eq!(std::fs::read(a.path()).unwrap(), b"sqlite");
    let a_wal = PathBuf::from(format!("{}-wal", a.path().display()));
    assert_eq!(std::fs::read(&a_wal).unwrap(), b"wal");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(a.path()).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    let a_path = a.path().to_path_buf();
    let b_path = b.path().to_path_buf();
    drop(a);
    drop(b);
    assert!(!a_path.exists());
    assert!(!a_wal.exists());
    assert!(!b_path.exists());
    let _ = std::fs::remove_file(&src);
    let _ = std::fs::remove_file(&wal_src);
}

#[cfg(test)]
fn decrypt_cookie_value(raw: &RawChromiumCookie, keys: &[[u8; 16]]) -> YResult<String> {
    let host_hash: [u8; 32] = Sha256::digest(raw.host.as_bytes()).into();
    decrypt_cookie_value_with_host_hash(raw, keys, &host_hash)
}
