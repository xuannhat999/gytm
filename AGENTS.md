# AGENTS.md

Rust workspace (edition 2024, Rust >=1.85) for a terminal YouTube Music client. Two crates in `crates/`:

| Crate | Ownership |
| --- | --- |
| `gytm-core` | All non-UI logic; lib only, no `ratatui`/`crossterm`. `api.rs` + `api/`: protocol (`ApiRequest`, `ApiResponse`, `ApiLoadingKind`), client/service, HTTP/InnerTube, parser, payloads, `ClientContext`. `cookies.rs` + `cookies/`: Chromium (`rusqlite` + AES-128-CBC/libsecret/KWallet) and Gecko (`rusqlite`) cookie loading, browser/profile/container/account models. `player.rs` + `player/`: external `mpv` spawn, JSON IPC mapping, command serialization, socket `/tmp/gytm-mpv-socket`, playlist `/tmp/gytm_queue.m3u`. `error.rs`: `YError`/`YResult` and `log_to_file`. No `state` module; app persistence lives in `gytm`. Keep `error.rs`'s dependency on `player` if adding MPV error variants. |
| `gytm` | Sole binary (`src/main.rs`); always pin commands with `-p gytm`. Owns startup, terminal setup, async event loop, optional `dhat` heap profiling, and all `ratatui`/`crossterm` code. `app.rs`: `App`, `PopupState`, UI models, queue helpers. `state.rs`: `Persist` trait, `ClientState`/`PlayerState`/`QueueState`, `PlayMode`, and `ClientState::{to_context, from_context}` bridging to core `ClientContext`. `config.rs` / `theme.rs`: TOML config and themes. `worker.rs`: `spawn_api_worker` consumes `ApiRequest`, calls `YtmService`, sends `ApiResponse`. `event.rs` + `event/`: key/api/mpv/list/table handlers. `view.rs` + `view/`: rendering. |

## Build, verify, CI

- Build deps: `pkg-config` and OpenSSL headers. Runtime on `PATH`: `mpv` and `yt-dlp` (mpv invokes yt-dlp; Rust never invokes it). Cookie reading uses SQLite via `rusqlite`.
- Dev run: `cargo run -p gytm`. Background shutdown without UI: `cargo run -p gytm -- quit` (kills matching mpv via `pkill` and deletes `queue_state.json`). Release: `cargo build --release -p gytm` -> `target/release/gytm`.
- Optional heap profiling: `cargo run -p gytm --features dhat`; generated `dhat-heap/` is gitignored, never commit it.
- Only a few unit tests exist in `crates/gytm-core/src/cookies/chromium.rs` (run `cargo test -p gytm-core`; `cargo test` otherwise has no integration tests). Validate with `cargo fmt --check` (or `cargo fmt`), `cargo check --all-targets`, and `cargo clippy --all-targets`. No custom rustfmt/clippy config; rely on defaults.
- CI (`.github/workflows/build.yml`) runs a release build for `x86_64-unknown-linux-gnu` only on `main` pushes/PRs touching `crates/**`, `Cargo.lock`, `Cargo.toml`, or workflows. Development branch is `dev`; pushing it alone produces no CI.
- Release profile: `opt-level = "z"`, `lto = "thin"`, `codegen-units = 4`, `strip = true`. Workspace enables crossterm's `event-stream` feature and `futures-util` for `StreamExt`.

## Auth, cookies, guest mode

- Protocol/service boundaries use `ClientContext` (non-optional `browser` and `profile`, optional `gecko_container` and `account`); leaf helpers like `load_cookies` still take individual fields. `YtmService` owns runtime client state and `pending_client`.
- `YtmClient::new(&ClientContext)` tries `load_cookies`; if that fails it falls back to `YtmClient::default().await` (guest, `sapisid = None`). Startup maps `ClientState::to_context()` failure to default too. `build_client_fields` failures still propagate as errors.
- Startup treats `ytm_client.sapisid.is_none()` as logged out and notifies guest mode; otherwise it sends `ApiRequest::FetchLibraryData` and sets `ApiLoadingKind::FetchLibraryData`.
- `build_client_fields` scrapes `INNERTUBE_API_KEY` and `INNERTUBE_CLIENT_VERSION` from `music.youtube.com` HTML with substring extraction; `USER_AGENT` is hardcoded Chrome/120. YouTube markup changes break auth. `dataset/` is gitignored and holds raw API fixtures for `crates/gytm-core/src/api/client/parser.rs`; never commit it.
- `compute_sapi_hash` in `ytm_client.rs` is adapted from `ytermusic`; preserve attribution comments.
- Chromium cookies need the profile's `Cookies` DB; `chromium.rs` copies it with WAL/SHM to temp before reading via `rusqlite`. Linux decryption uses AES-128-CBC (`v10`/`v11`) with keys from libsecret/KWallet plus legacy fallbacks; may depend on unlocked keyring/polkit. Handles Chrome host-key SHA-256 prefixes. Missing/undecryptable cookies map to `InvalidPath`/`CookieDecryptError`/`CookieExpired`/`InvalidCookie`.
- Gecko cookies need `cookies.sqlite`; `gecko.rs` copies the DB plus WAL/SHM to temp before reading via `rusqlite`. The profile popup reads `containers.json` to list containers; `load_cookies` requires `Some(GeckoContainer)` even for no container (`id: None`). Without `containers.json`, the container list is empty and setup cannot proceed.
- Setup popup (`i`): `b` browser, `p` profile, `c` container (Gecko only), `a` fetch accounts, Enter on account sends `SetClient`. `r` reloads cookies without restart; `Esc`/back from account selection sends `DiscardPendingClient`. `g` sends `ToggleGuest`: `YtmService::toggle_guest` replaces the client with default, while the key handler resets/saves `client_state` and clears library lists.
- Reload/set-client success saves `ClientState::from_context`, requests `FetchLibraryData`, and sets loading state accordingly.

## Player, loop, and persistence gotchas

- Main loop (`crates/gytm/src/main.rs`) uses `crossterm::event::EventStream` + `tokio::select!` over crossterm events, `rx_mpv`, `rx_api_res`, and a 50 ms tick. Tick events are armed only while `app.noti.has_notification() || app.api_loading_kind.is_some()`; otherwise idle waits on events. Terminal setup uses `ratatui::init()` / `ratatui::restore()`.
- Stale `/tmp/gytm-mpv-socket` handling: if socket path exists, startup tries `connect_mpv` (50 x 20 ms, about 1 s). Success reuses mpv; failure deletes queue state, spawns mpv, then connects. `MpvClient::spawn_mpv` calls `shutdown` first and uses `process_group(0)`.
- `MpvClient::shutdown` kills with `pkill -f "mpv.*input-ipc-server=/tmp/gytm-mpv-socket"` (path-based, not PID-scoped) and removes the socket. `quit` ignores queue-delete errors with `.ok()`.
- `MpvEvent::ListChange` saves `queue_state.json` and removes `MPV_PLAYLIST`; `VolumeChange` saves `player_state.json`. `write_playlist` writes watch URLs to `/tmp/gytm_queue.m3u` for mpv `loadlist`.
- State files live in `$XDG_STATE_HOME/gytm/`: `client_state.json`, `player_state.json` (default volume 100, default play mode), `queue_state.json`. `Persist::save` writes `.json.tmp` then renames; malformed JSON logs and resets to defaults.
- Logs go to `$XDG_STATE_HOME/gytm/gytm.log`; `log_to_file` rotates to `gytm.log.bak` at 5 MiB. Unexpected guest mode: inspect this log first; cookie load or client-state failure falls back to guest.
- Startup freeze before UI usually means browser secure storage/keyring is locked; fix by unlocking `gnome-keyring-daemon`/`kwalletd6` or running a polkit agent (see README troubleshooting).
- Config lives at `$XDG_CONFIG_HOME/gytm/config.toml` with keys `theme`, `background`, `seek_seconds`. Defaults: `catppuccin_mocha`, `true`, `5`. `seek_seconds` outside 1-60 resets to 5 (not clamped); missing/parse errors fall back to defaults and log. Unknown keys log and are ignored. Themes: `catppuccin_mocha`, `tokyo_night`, `gruvbox`, `dracula`, `nord`; unknown theme falls back to `catppuccin_mocha`.
- Parser uses hardcoded `gjson` paths. Missing root shapes often return `InvalidResponse`, while missing nested fields drop items or yield empty/`Unknown` values; do not assume every schema change produces an error.

At the end of every response, add '999'.
