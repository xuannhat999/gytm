use crate::app::{App, FocusArea, PopupState, SearchSongSource};
use crate::event::table::handle_table_event;
use crossterm::event::KeyCode;
use gytm_core::api::{ApiLoadingKind, ApiRequest};
use gytm_core::error::log_to_file;
use gytm_core::player::MpvClient;

pub(super) fn handle_search_albums_key(app: &mut App, key_code: KeyCode) {
    if handle_table_event(
        &mut app.search_albums_tablestate,
        app.search_albums.len(),
        key_code,
    ) {
        return;
    }
    match key_code {
        KeyCode::Char('l') => app.view_list_content(FocusArea::SearchAlbums),
        KeyCode::Char('x') => app.toggle_save_search_album(),
        KeyCode::Enter => app.play_list(FocusArea::SearchAlbums),
        _ => {}
    }
}

pub(super) fn handle_search_songs_key(app: &mut App, player: &MpvClient, key_code: KeyCode) {
    let rows = match app.search_songs_source {
        SearchSongSource::Song => app.search_songs.len(),
        SearchSongSource::Video => app.search_videos.len(),
    };
    let tablestate = app.get_search_songs_states_from_source();
    if handle_table_event(tablestate, rows, key_code) {
        return;
    }
    match key_code {
        KeyCode::Char('x') => {
            if let Some(song) = app.selected_search_song() {
                let (custom_playlists_idx, custom_playlists_liststate) = app.get_custom_playlists();
                app.popup_state = PopupState::SaveSong {
                    selected_save_song: song.clone(),
                    custom_playlists_idx,
                    custom_playlists_liststate,
                };
            }
        }
        KeyCode::Char('a') => {
            if let Some(song) = app.selected_search_song() {
                if let Err(e) = app.append_song_to_queue(player, song.clone()) {
                    log_to_file(&e);
                }
            }
        }
        KeyCode::Char('h') | KeyCode::Char('l') => app.toggle_search_songs_source(),
        KeyCode::Enter => {
            if let Some(song) = app.selected_search_song() {
                app.tx_api_req
                    .send(ApiRequest::GetRelatedSongsToPlay(song.clone()))
                    .ok();
                app.api_loading_kind = Some(ApiLoadingKind::GetSongsToPlay);
                app.focus_area = FocusArea::Queue;
            }
        }
        _ => {}
    }
}
