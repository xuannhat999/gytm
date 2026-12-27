use crate::app::{App, AppPage, FocusArea, PopupState};
use crate::event::table::handle_table_event;
use crate::notification::NotifyType;
use crossterm::event::{KeyCode, KeyEvent};
use gytm_core::api::ApiRequest;
use gytm_core::error::log_to_file;
use gytm_core::player::MpvClient;

pub(super) fn handle_songs_key(key_event: KeyEvent, app: &mut App, player: &mut MpvClient) {
    if handle_table_event(&mut app.songs_tablestate, app.songs.len(), key_event.code) {
        return;
    }
    match key_event.code {
        KeyCode::Enter => {
            if let Some(list) = &app.viewing_list {
                let is_dup =
                    app.queue_state.playing_playlist_id.as_ref() == Some(&list.playlist_id);
                if !is_dup {
                    if let Some(i) = app.songs_tablestate.selected() {
                        if let Err(e) = app.load_list(
                            player,
                            app.songs.clone(),
                            i,
                            Some(list.playlist_id.clone()),
                        ) {
                            log_to_file(&e);
                        } else {
                            app.focus_area = FocusArea::Queue;
                        }
                    }
                } else {
                    app.noti.notify(
                        NotifyType::Error,
                        String::from("Playlist/Album's already been playing, change song in Queue"),
                    );
                }
            }
        }
        KeyCode::Char('a') => {
            if let Some(song) = app
                .songs_tablestate
                .selected()
                .and_then(|i| app.songs.get(i))
                .cloned()
            {
                if let Err(e) = app.append_song_to_queue(player, song) {
                    log_to_file(&e);
                }
            }
        }
        KeyCode::Char('X') => {
            if let Some(list) = &app.viewing_list {
                if list.is_custom {
                    if let Some(i) = app.songs_tablestate.selected() {
                        if let Some(song) = app.songs.get(i) {
                            if list.playlist_id == "LM" {
                                app.tx_api_req
                                    .send(ApiRequest::UnlikeSong(song.clone()))
                                    .ok()
                            } else {
                                app.tx_api_req
                                    .send(ApiRequest::RemoveSong {
                                        song: song.clone(),
                                        playlist_id: list.playlist_id.clone(),
                                    })
                                    .ok()
                            };
                            app.songs.remove(i);
                            if app.songs.is_empty() {
                                app.songs_tablestate.select(None);
                            }
                        }
                    }
                } else {
                    app.noti.notify(
                        NotifyType::Error,
                        String::from("Unable to edit this Album/Playlist"),
                    );
                }
            }
        }
        KeyCode::Char('x') => {
            if let Some(i) = app.songs_tablestate.selected() {
                if let Some(song) = app.songs.get(i) {
                    let (custom_playlists_idx, custom_playlists_liststate) =
                        app.get_custom_playlists();
                    app.popup_state = PopupState::SaveSong {
                        selected_save_song: song.clone(),
                        custom_playlists_idx,
                        custom_playlists_liststate,
                    };
                }
            }
        }
        KeyCode::Char('h') => {
            app.songs.clear();
            app.songs_tablestate.select(None);
            app.viewing_list = None;
            match app.page {
                AppPage::Library => {
                    app.focus_area = FocusArea::Albums;
                }
                AppPage::Search => {
                    app.focus_area = FocusArea::SearchAlbums;
                }
            }
        }
        _ => {}
    }
}
