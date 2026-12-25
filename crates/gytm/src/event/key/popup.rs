use crate::app::{ApiLoadingKind, App, EditPlaylistInfoFocus, PopupState};
use crate::event::list::handle_list_event;
use crate::notification::NotifyType;
use crate::state::{ClientState, Persist};
use crossterm::event::{KeyCode, KeyEvent};
use gytm_core::PrivacyType;
use gytm_core::api::{ApiRequest, ClientContext};
use gytm_core::cookies::{
    self, ALL_BROWSERS, BrowserEngine, get_gecko_containers_from_profile, get_profiles_from_browser,
};
use gytm_core::error::log_to_file;
use ratatui::widgets::ListState;

pub(super) fn handle_popup_key(key_event: KeyEvent, app: &mut App) {
    match &mut app.popup_state {
        PopupState::SaveSong {
            selected_save_song,
            custom_playlists_idx,
            custom_playlists_liststate,
        } => {
            let len = custom_playlists_idx.len();
            if handle_list_event(custom_playlists_liststate, len, key_event.code) {
                return;
            }
            match key_event.code {
                KeyCode::Esc => {
                    app.popup_state = PopupState::None;
                }
                KeyCode::Enter => {
                    let song = selected_save_song;
                    if let Some(i) = custom_playlists_liststate.selected() {
                        if let Some(idx) = custom_playlists_idx.get(i) {
                            if let Some(playlist) = app.playlists.get(*idx) {
                                let playlist_id = &playlist.playlist_id;
                                if playlist_id == "LM" {
                                    app.tx_api_req.send(ApiRequest::LikeSong(song.clone())).ok();
                                } else {
                                    app.tx_api_req
                                        .send(ApiRequest::SaveSong {
                                            song: song.clone(),
                                            playlist_id: playlist_id.clone(),
                                        })
                                        .ok();
                                }
                                app.api_loading_kind = Some(ApiLoadingKind::SaveToPlaylist)
                            };
                        }
                    }
                }
                _ => {}
            }
        }
        PopupState::EditPlaylistInfo {
            title,
            description,
            privacy,
            focused_field,
        } => match key_event.code {
            KeyCode::Esc => {
                app.popup_state = PopupState::None;
            }
            KeyCode::Enter => {
                if title.is_empty() {
                    app.noti
                        .notify(NotifyType::Error, String::from("Title must not be empty"));
                } else {
                    app.tx_api_req
                        .send(ApiRequest::CreatePlaylist {
                            title: title.clone(),
                            description: description.clone(),
                            privacy: *privacy,
                        })
                        .ok();
                    app.api_loading_kind = Some(ApiLoadingKind::CreatePlaylist);
                }
            }
            KeyCode::Tab => {
                *focused_field = match focused_field {
                    EditPlaylistInfoFocus::Title => EditPlaylistInfoFocus::Description,
                    EditPlaylistInfoFocus::Description => EditPlaylistInfoFocus::Privacy,
                    EditPlaylistInfoFocus::Privacy => EditPlaylistInfoFocus::Title,
                };
            }
            KeyCode::Left | KeyCode::Char('h')
                if *focused_field == EditPlaylistInfoFocus::Privacy =>
            {
                *privacy = match *privacy {
                    PrivacyType::Public => PrivacyType::Private,
                    PrivacyType::Unlisted => PrivacyType::Public,
                    PrivacyType::Private => PrivacyType::Unlisted,
                };
            }
            KeyCode::Right | KeyCode::Char('l')
                if *focused_field == EditPlaylistInfoFocus::Privacy =>
            {
                *privacy = match *privacy {
                    PrivacyType::Public => PrivacyType::Unlisted,
                    PrivacyType::Unlisted => PrivacyType::Private,
                    PrivacyType::Private => PrivacyType::Public,
                };
            }
            KeyCode::Char(c) if *focused_field != EditPlaylistInfoFocus::Privacy => {
                if *focused_field == EditPlaylistInfoFocus::Title {
                    title.push(c);
                } else {
                    description.push(c);
                }
            }
            KeyCode::Backspace if *focused_field != EditPlaylistInfoFocus::Privacy => {
                if *focused_field == EditPlaylistInfoFocus::Title {
                    title.pop();
                } else {
                    description.pop();
                }
            }

            _ => {}
        },
        PopupState::SelectBrowser { browsers_liststate } => {
            if handle_list_event(browsers_liststate, ALL_BROWSERS.len(), key_event.code) {
                return;
            }
            match key_event.code {
                KeyCode::Esc => app.popup_state = PopupState::ApiClientInfo,
                KeyCode::Char('h') | KeyCode::Left => app.popup_state = PopupState::ApiClientInfo,
                KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => {
                    if let Some(index) = browsers_liststate.selected() {
                        let browser = &ALL_BROWSERS[index];
                        match cookies::get_profiles_from_browser(browser) {
                            Ok(profiles) => {
                                let mut profiles_liststate = ListState::default();
                                if !profiles.is_empty() {
                                    profiles_liststate.select(Some(0));
                                }
                                app.popup_state = PopupState::SelectBrowserProfile {
                                    profiles,
                                    profiles_liststate,
                                    browser: *browser,
                                }
                            }
                            Err(e) => {
                                app.noti.notify(NotifyType::Error, e.to_string());
                                log_to_file(e);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        PopupState::SelectBrowserProfile {
            profiles,
            profiles_liststate,
            browser,
        } => {
            let len = profiles.len();
            if handle_list_event(profiles_liststate, len, key_event.code) {
                return;
            }
            match key_event.code {
                KeyCode::Esc => app.popup_state = PopupState::ApiClientInfo,
                KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => {
                    if let Some(index) = profiles_liststate.selected() {
                        let profile = &profiles[index];
                        match browser.engine() {
                            BrowserEngine::Gecko => {
                                if let Ok(containers) =
                                    get_gecko_containers_from_profile(&profile.path)
                                {
                                    let mut containers_liststate = ListState::default();
                                    containers_liststate.select(Some(0));
                                    app.popup_state = PopupState::SelectGeckoContainer {
                                        browser: *browser,
                                        profile: profile.clone(),
                                        containers,
                                        containers_liststate,
                                    };
                                }
                            }
                            BrowserEngine::Chromium => {
                                let context = ClientContext {
                                    browser: *browser,
                                    profile: profile.clone(),
                                    gecko_container: None,
                                    account: None,
                                };
                                app.api_loading_kind = Some(ApiLoadingKind::FetchAccountsList);
                                app.tx_api_req
                                    .send(ApiRequest::FetchAccountsList(context))
                                    .ok();
                            }
                        }
                    }
                }
                KeyCode::Char('h') | KeyCode::Left => {
                    let mut liststate = ListState::default();
                    liststate.select(Some(0));
                    app.popup_state = PopupState::SelectBrowser {
                        browsers_liststate: liststate,
                    };
                }
                _ => {}
            }
        }
        PopupState::SelectGeckoContainer {
            containers,
            containers_liststate,
            browser,
            profile,
        } => {
            let len = containers.len();
            if handle_list_event(containers_liststate, len, key_event.code) {
                return;
            }
            match key_event.code {
                KeyCode::Esc => app.popup_state = PopupState::ApiClientInfo,
                KeyCode::Char('h') | KeyCode::Left => {
                    match cookies::get_profiles_from_browser(browser) {
                        Ok(profiles) => {
                            let mut profiles_liststate = ListState::default();
                            if !profiles.is_empty() {
                                profiles_liststate.select(Some(0));
                            }
                            app.popup_state = PopupState::SelectBrowserProfile {
                                browser: *browser,
                                profiles,
                                profiles_liststate,
                            }
                        }
                        Err(e) => {
                            log_to_file(e);
                        }
                    }
                }
                KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => {
                    if let Some(index) = containers_liststate.selected() {
                        let container = &containers[index];
                        let context = ClientContext {
                            browser: *browser,
                            profile: profile.clone(),
                            gecko_container: Some(container.clone()),
                            account: None,
                        };
                        app.api_loading_kind = Some(ApiLoadingKind::FetchAccountsList);
                        app.tx_api_req
                            .send(ApiRequest::FetchAccountsList(context))
                            .ok();
                    }
                }
                _ => {}
            }
        }
        PopupState::SelectAccount {
            browser,
            profile,
            container,
            accounts,
            accounts_liststate,
        } => {
            let len = accounts.len();
            if handle_list_event(accounts_liststate, len, key_event.code) {
                return;
            }
            match key_event.code {
                KeyCode::Esc => {
                    app.tx_api_req.send(ApiRequest::DiscardPendingClient).ok();
                    app.popup_state = PopupState::ApiClientInfo;
                }
                KeyCode::Char('h') | KeyCode::Left => {
                    app.tx_api_req.send(ApiRequest::DiscardPendingClient).ok();
                    if container.is_some() {
                        match get_gecko_containers_from_profile(&profile.path) {
                            Ok(containers) => {
                                let mut liststate = ListState::default();
                                if !containers.is_empty() {
                                    liststate.select(Some(0));
                                }
                                app.popup_state = PopupState::SelectGeckoContainer {
                                    browser: *browser,
                                    profile: profile.clone(),
                                    containers,
                                    containers_liststate: liststate,
                                };
                            }
                            Err(e) => {
                                log_to_file(e);
                            }
                        }
                    } else {
                        match get_profiles_from_browser(browser) {
                            Ok(profiles) => {
                                let mut liststate = ListState::default();
                                if !profiles.is_empty() {
                                    liststate.select(Some(0));
                                }
                                app.popup_state = PopupState::SelectBrowserProfile {
                                    browser: *browser,
                                    profiles,
                                    profiles_liststate: liststate,
                                };
                            }
                            Err(e) => {
                                log_to_file(&e);
                            }
                        }
                    }
                }
                KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => {
                    if let Some(index) = accounts_liststate.selected() {
                        let selected_acc = &accounts[index];
                        let context = ClientContext {
                            browser: *browser,
                            profile: profile.clone(),
                            gecko_container: container.clone(),
                            account: Some(selected_acc.clone()),
                        };
                        app.tx_api_req.send(ApiRequest::SetClient(context)).ok();
                        app.api_loading_kind = Some(ApiLoadingKind::ReloadClient);
                        if !matches!(app.popup_state, PopupState::None) {
                            app.popup_state = PopupState::ApiClientInfo;
                        }
                    }
                }
                _ => {}
            }
        }
        PopupState::ApiClientInfo => match key_event.code {
            KeyCode::Esc => {
                app.popup_state = PopupState::None;
            }
            KeyCode::Char('b') => {
                let mut liststate = ListState::default();
                liststate.select(Some(0));
                app.popup_state = PopupState::SelectBrowser {
                    browsers_liststate: liststate,
                };
            }
            KeyCode::Char('p') => {
                if let Ok(context) = app.client_state.to_context() {
                    match get_profiles_from_browser(&context.browser) {
                        Ok(profiles) => {
                            let mut profiles_liststate = ListState::default();
                            if !profiles.is_empty() {
                                profiles_liststate.select(Some(0));
                            }
                            app.popup_state = PopupState::SelectBrowserProfile {
                                browser: context.browser,
                                profiles,
                                profiles_liststate,
                            };
                        }
                        Err(e) => log_to_file(e),
                    }
                }
            }
            KeyCode::Char('c') => {
                if let Ok(context) = app.client_state.to_context()
                    && context.browser.engine() == BrowserEngine::Gecko
                    && let Ok(containers) = get_gecko_containers_from_profile(&context.profile.path)
                {
                    let mut containers_liststate = ListState::default();
                    containers_liststate.select(Some(0));
                    app.popup_state = PopupState::SelectGeckoContainer {
                        browser: context.browser,
                        profile: context.profile,
                        containers,
                        containers_liststate,
                    };
                }
            }
            KeyCode::Char('a') => match app.client_state.to_context() {
                Ok(mut context) => {
                    context.account = None;
                    app.api_loading_kind = Some(ApiLoadingKind::FetchAccountsList);
                    app.tx_api_req
                        .send(ApiRequest::FetchAccountsList(context))
                        .ok();
                }
                Err(_) => {
                    app.popup_state = PopupState::ApiClientInfo;
                }
            },
            KeyCode::Char('r') => {
                if let Ok(context) = app.client_state.to_context() {
                    app.tx_api_req
                        .send(ApiRequest::ReloadApiClient(context))
                        .ok();
                    app.api_loading_kind = Some(ApiLoadingKind::ReloadClient);
                } else {
                    app.noti.notify(
                        NotifyType::Error,
                        String::from("YTM client not configured, press b to setup"),
                    );
                }
            }
            KeyCode::Char('g') => {
                app.tx_api_req.send(ApiRequest::ToggleGuest()).ok();
                app.client_state = ClientState::default();
                app.client_state.save().ok();
                app.albums.clear();
                app.playlists.clear();
                app.albums_tablestate.select(None);
                app.playlists_tablestate.select(None);
            }

            _ => {}
        },
        _ => {}
    }
}
