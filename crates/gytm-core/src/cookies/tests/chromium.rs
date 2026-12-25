use super::*;
use aes::cipher::{BlockModeEncrypt, block_padding::Pkcs7};

fn get_key(password: &str) -> [u8; 16] {
    let mut key = [0u8; 16];
    pbkdf2_hmac::<Sha1>(password.as_bytes(), KEYRING_SALT, 1, &mut key);
    key
}

fn encrypt_v10(key: &[u8; 16], plaintext: &[u8]) -> Vec<u8> {
    let mut buf = plaintext.to_vec();
    let len = buf.len();
    buf.resize(len + 16, 0);
    let encrypted = cbc::Encryptor::<aes::Aes128>::new(key.into(), &CBC_IV.into())
        .encrypt_padded::<Pkcs7>(&mut buf, len)
        .unwrap();
    let mut out = b"v10".to_vec();
    out.extend_from_slice(encrypted);
    out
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
    let raw_plain = RawChromiumCookie {
        host: host.to_string(),
        name: "SAPISID".to_string(),
        value: String::new(),
        encrypted_value: encrypt_v10(&key, b"sapisid-value"),
        path: "/".to_string(),
        expires_utc: 0,
        is_secure: true,
        is_http_only: true,
    };
    assert_eq!(
        decrypt_cookie_value(&raw_plain, &[key]).unwrap(),
        "sapisid-value"
    );

    let mut bound = Sha256::digest(host.as_bytes()).to_vec();
    bound.extend_from_slice(b"sapisid-value");
    let raw_bound = RawChromiumCookie {
        encrypted_value: encrypt_v10(&key, &bound),
        ..raw_plain
    };
    assert_eq!(
        decrypt_cookie_value(&raw_bound, &[key]).unwrap(),
        "sapisid-value"
    );
}

#[test]
fn converts_chromium_timestamp() {
    assert_eq!(chromium_timestamp_to_unix(0), None);
    let unix_secs = 1_700_000_000_i64;
    let chromium = (unix_secs + 11_644_473_600) * 1_000_000;
    assert_eq!(chromium_timestamp_to_unix(chromium), Some(unix_secs));
}

#[test]
fn reads_and_builds_jar_from_sqlite() {
    let db_path =
        std::env::temp_dir().join(format!("gytm_chromium_test_{}.sqlite", std::process::id()));
    let _ = std::fs::remove_file(&db_path);
    let conn = Connection::open(&db_path).unwrap();
    conn.execute_batch(
        "CREATE TABLE cookies (
            host_key TEXT, name TEXT, value TEXT, encrypted_value BLOB,
            path TEXT, expires_utc INTEGER, is_secure INTEGER, is_httponly INTEGER
        )",
    )
    .unwrap();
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
    let (_jar, sapisid) = build_jar_sapisid_from_chromium_cookies(cookies).unwrap();
    assert_eq!(sapisid, "sapisid-value");
    let _ = std::fs::remove_file(&db_path);
}
