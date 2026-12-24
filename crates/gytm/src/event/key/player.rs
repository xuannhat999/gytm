use crate::app::App;
use crate::config::Config;
use crate::state::{Persist, PlayMode};
use crossterm::event::{KeyCode, KeyEvent};
use gytm_core::error::log_to_file;
use gytm_core::player::{MpvClient, MpvCommand};

pub(super) fn handle_player_key(
    key_event: KeyEvent,
    app: &mut App,
    player: &mut MpvClient,
    config: &Config,
) {
    match key_event.code {
        KeyCode::Char(' ') if app.playing_song_idx.is_some() => {
            if let Err(e) = player.send_mpv_command(MpvCommand::TogglePause) {
                log_to_file(&e);
            }
        }
        KeyCode::Char('m') => {
            let res = match app.player_state.play_mode {
                PlayMode::DefaultMode => {
                    app.player_state.play_mode = PlayMode::ShuffleMode;
                    player.send_mpv_command(MpvCommand::Shuffle)
                }
                PlayMode::ShuffleMode => {
                    app.player_state.play_mode = PlayMode::DefaultMode;
                    player.send_mpv_command(MpvCommand::Unshuffle)
                }
            };
            if let Err(e) = res {
                log_to_file(&e);
            } else if let Err(e) = app.player_state.save() {
                log_to_file(&e);
            }
        }
        KeyCode::Char('n') => {
            if !app.queue_state.queue.is_empty()
                && let Err(e) = player.send_mpv_command(MpvCommand::PlayNext)
            {
                log_to_file(&e);
            }
        }
        KeyCode::Char('b') => {
            if !app.queue_state.queue.is_empty()
                && let Err(e) = player.send_mpv_command(MpvCommand::PlayPrev)
            {
                log_to_file(&e);
            }
        }
        KeyCode::Char('-') => {
            if let Err(e) = player.send_mpv_command(MpvCommand::DecreaseVol) {
                log_to_file(&e);
            }
        }
        KeyCode::Char('+') => {
            if let Err(e) = player.send_mpv_command(MpvCommand::IncreaseVol) {
                log_to_file(&e);
            }
        }
        KeyCode::Left => {
            if let Err(e) =
                player.send_mpv_command(MpvCommand::SeekBackward(config.seek_seconds as i64))
            {
                log_to_file(&e);
            }
        }
        KeyCode::Right => {
            if let Err(e) =
                player.send_mpv_command(MpvCommand::SeekForward(config.seek_seconds as i64))
            {
                log_to_file(&e);
            }
        }
        _ => {}
    }
}
