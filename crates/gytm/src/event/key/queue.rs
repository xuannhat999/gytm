use crate::app::App;
use crate::event::table::handle_table_event;
use crate::state::PlayMode;
use crossterm::event::{KeyCode, KeyEvent};
use gytm_core::error::log_to_file;
use gytm_core::player::{MpvClient, MpvCommand};

pub(super) fn handle_queue_event(key_event: KeyEvent, app: &mut App, player: &mut MpvClient) {
    if handle_table_event(
        &mut app.queue_tablestate,
        app.queue_state.queue.len(),
        key_event.code,
    ) {
        return;
    }
    match key_event.code {
        KeyCode::Char('d') => {
            if let Some(i) = app.queue_tablestate.selected() {
                if app.player_state.play_mode == PlayMode::DefaultMode {
                    app.remove_song_from_queue(player, i, i);
                } else {
                    if let Some(song) = app.queue_state.queue.get(i) {
                        if let Some(idx_mpv) = app.get_mpv_idx(&song.video_id) {
                            app.remove_song_from_queue(player, i, idx_mpv);
                        }
                    }
                }
            }
        }
        KeyCode::Enter => {
            if let Some(i) = app.queue_tablestate.selected() {
                if app.player_state.play_mode == PlayMode::DefaultMode {
                    if let Err(e) = player.send_mpv_command(MpvCommand::PlayPos(i)) {
                        log_to_file(&e);
                    }
                } else {
                    if let Some(song) = app.queue_state.queue.get(i) {
                        if let Some(pos) = app.get_mpv_idx(&song.video_id)
                            && let Err(e) = player.send_mpv_command(MpvCommand::PlayPos(pos))
                        {
                            log_to_file(&e);
                        }
                    }
                }
            }
        }
        _ => {}
    }
}
