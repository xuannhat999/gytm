mod library;
mod player;
mod popup;
mod queue;
mod search;
mod songs;

use crate::app::{App, AppPage, FocusArea, PopupState};
use crate::config::Config;
use crate::notification::NotifyType;
use crossterm::event::{KeyCode, KeyEvent};
use gytm_core::api::{ApiLoadingKind, ApiRequest};
use gytm_core::error::log_to_file;
use gytm_core::player::MpvClient;

pub(crate) fn handle_key_events(
    key_event: KeyEvent,
    app: &mut App,
    player: &mut MpvClient,
    config: &Config,
) {
    if app.is_popup_active() {
        popup::handle_popup_key(key_event, app);
    } else {
        if key_event.code == KeyCode::Tab {
            handle_page_event(app);
        }
        if !app.is_insert {
            match key_event.code {
                KeyCode::Char('q') => {
                    if app.queue_state.queue.is_empty() {
                        App::shutdown(app, player);
                    }
                    app.is_exit = true;
                }
                KeyCode::Char('Q') => {
                    App::shutdown(app, player);
                    app.is_exit = true;
                }
                KeyCode::Char('3') => {
                    app.focus_area = FocusArea::Queue;
                    if !app.queue_state.queue.is_empty()
                        && app.queue_tablestate.selected().is_none()
                    {
                        app.queue_tablestate.select(Some(0));
                    }
                }
                KeyCode::Char('4') => {
                    if app.viewing_list.is_some() {
                        app.focus_area = FocusArea::Songs;
                    }
                }
                KeyCode::Char('c') => {
                    if let Err(e) = app.clear_queue(player) {
                        log_to_file(&e);
                    } else {
                        app.noti
                            .notify(NotifyType::Success, String::from("Cleared Queue"));
                    }
                }
                KeyCode::Char('i') => {
                    app.popup_state = PopupState::ApiClientInfo;
                }
                _ => {}
            }
            match app.focus_area {
                FocusArea::Queue => {
                    queue::handle_queue_event(key_event, app, player);
                }
                FocusArea::Songs => {
                    songs::handle_songs_key(key_event, app, player);
                }
                _ => {}
            }
            player::handle_player_key(key_event, app, player, config);
        }

        match app.page {
            AppPage::Library => match key_event.code {
                KeyCode::Char('1') => {
                    app.focus_area = FocusArea::Albums;
                }
                KeyCode::Char('2') => {
                    app.focus_area = FocusArea::Playlists;
                }
                _ => match app.focus_area {
                    FocusArea::Albums => library::handle_albums_key(app, key_event.code),
                    FocusArea::Playlists => library::handle_playlists_key(app, key_event.code),
                    _ => {}
                },
            },
            AppPage::Search => {
                if app.is_insert {
                    match key_event.code {
                        KeyCode::Char(c) => {
                            app.search_query.push(c);
                        }
                        KeyCode::Backspace => {
                            app.search_query.pop();
                        }
                        KeyCode::Enter => {
                            app.is_insert = false;
                            app.tx_api_req
                                .send(ApiRequest::Search(app.search_query.clone()))
                                .ok();
                            app.api_loading_kind = Some(ApiLoadingKind::Search);
                            app.focus_area = FocusArea::SearchSongs;
                        }
                        KeyCode::Esc => {
                            app.is_insert = false;
                        }
                        _ => {}
                    }
                } else {
                    match key_event.code {
                        KeyCode::Char('1') => app.focus_area = FocusArea::SearchSongs,
                        KeyCode::Char('2') => app.focus_area = FocusArea::SearchAlbums,
                        KeyCode::Char('s') => {
                            app.is_insert = true;
                        }
                        _ => match app.focus_area {
                            FocusArea::SearchAlbums => {
                                search::handle_search_albums_key(app, key_event.code)
                            }
                            FocusArea::SearchSongs => {
                                search::handle_search_songs_key(app, player, key_event.code)
                            }
                            _ => {}
                        },
                    }
                }
            }
        }
    }
}

fn handle_page_event(app: &mut App) {
    match app.page {
        AppPage::Library => {
            app.page = AppPage::Search;
            if app.queue_state.queue.is_empty() && app.search_songs.is_empty() {
                app.is_insert = true;
            } else if app.focus_area != FocusArea::Queue {
                app.focus_area = FocusArea::SearchSongs;
            }
        }
        AppPage::Search => {
            app.is_insert = false;
            app.page = AppPage::Library;
            if app.focus_area != FocusArea::Queue {
                app.focus_area = FocusArea::Albums;
            }
        }
    }
}
