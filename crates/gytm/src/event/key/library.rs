use crate::app::{App, EditPlaylistInfoFocus, FocusArea, PopupState};
use crate::event::table::handle_table_event;
use crossterm::event::KeyCode;
use gytm_core::PrivacyType;

pub(super) fn handle_albums_key(app: &mut App, key_code: KeyCode) {
    if handle_table_event(&mut app.albums_tablestate, app.albums.len(), key_code) {
        return;
    }
    match key_code {
        KeyCode::Char('l') => app.view_list_content(FocusArea::Albums),
        KeyCode::Char('x') => app.remove_album(),
        KeyCode::Enter => app.play_list(FocusArea::Albums),
        _ => {}
    }
}

pub(super) fn handle_playlists_key(app: &mut App, key_code: KeyCode) {
    if handle_table_event(&mut app.playlists_tablestate, app.playlists.len(), key_code) {
        return;
    }
    match key_code {
        KeyCode::Char('l') => app.view_list_content(FocusArea::Playlists),
        KeyCode::Char('x') => app.remove_playlist(),
        KeyCode::Char('a') => {
            app.popup_state = PopupState::EditPlaylistInfo {
                title: String::new(),
                description: String::new(),
                privacy: PrivacyType::Private,
                focused_field: EditPlaylistInfoFocus::Title,
            };
        }
        KeyCode::Enter => app.play_list(FocusArea::Playlists),
        KeyCode::Char('e') => {
            // TODO: add feat edit playlist
        }
        _ => {}
    }
}
