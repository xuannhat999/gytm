use crate::app::{App, PopupState};
use crate::config::Config;
use ratatui::Frame;

mod client;
mod playlist;
mod save_song;

pub(super) fn render_popup(
    frame: &mut Frame,
    app: &mut App,
    config: &Config,
    start_time: std::time::Instant,
) {
    match &app.popup_state {
        PopupState::None => {}
        PopupState::SelectGeckoContainer { .. } => {
            client::render_select_gecko_container_popup(
                frame,
                app,
                frame.area(),
                config,
                start_time,
            );
        }
        PopupState::SelectBrowserProfile { .. } => {
            client::render_select_profile_popup(frame, app, frame.area(), config, start_time);
        }
        PopupState::SaveSong { .. } => {
            save_song::render_save_song_to_playlist_popup(
                frame,
                app,
                frame.area(),
                config,
                start_time,
            );
        }
        PopupState::EditPlaylistInfo { .. } => {
            playlist::render_create_playlist_popup(frame, app, frame.area(), config, start_time);
        }
        PopupState::SelectBrowser { .. } => {
            client::render_select_browser_popup(frame, app, frame.area(), config);
        }
        PopupState::SelectAccount { .. } => {
            client::render_select_account_popup(frame, app, frame.area(), config);
        }
        PopupState::ApiClientInfo => {
            client::render_api_client_popup(frame, frame.area(), config, app, start_time);
        }
    }
}
