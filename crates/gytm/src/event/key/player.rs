use crate::app::App;
use crate::config::Config;
use crate::state::{Persist, PlayMode};
use crossterm::event::{KeyCode, KeyEvent};
use gytm_core::error::write_log;
use gytm_core::player::{MpvClient, MpvCommand};

pub(super) fn handle_player_key(
    key_event: KeyEvent,
    app: &mut App,
    player: &mut MpvClient,
    config: &Config,
) {
    match key_event.code {
        KeyCode::Char(' ') if app.playing_song_idx.is_some() => {
            if let Err(e) = player.send_cmd(MpvCommand::TogglePause) {
                write_log(&e);
            }
        }
        KeyCode::Char('m') => {
            let res = match app.player_state.play_mode {
                PlayMode::DefaultMode => {
                    app.player_state.play_mode = PlayMode::ShuffleMode;
                    player.send_cmd(MpvCommand::Shuffle)
                }
                PlayMode::ShuffleMode => {
                    app.player_state.play_mode = PlayMode::DefaultMode;
                    player.send_cmd(MpvCommand::Unshuffle)
                }
            };
            if let Err(e) = res {
                write_log(&e);
            } else if let Err(e) = app.player_state.save() {
                write_log(&e);
            }
        }
        KeyCode::Char('n') => {
            if !app.queue_state.queue.is_empty()
                && let Err(e) = player.send_cmd(MpvCommand::PlayNext)
            {
                write_log(&e);
            }
        }
        KeyCode::Char('b') => {
            if !app.queue_state.queue.is_empty()
                && let Err(e) = player.send_cmd(MpvCommand::PlayPrev)
            {
                write_log(&e);
            }
        }
        KeyCode::Char('-') => {
            if let Err(e) = player.send_cmd(MpvCommand::DecreaseVol) {
                write_log(&e);
            }
        }
        KeyCode::Char('+') => {
            if let Err(e) = player.send_cmd(MpvCommand::IncreaseVol) {
                write_log(&e);
            }
        }
        KeyCode::Left => {
            if let Err(e) = player.send_cmd(MpvCommand::SeekBackward(config.seek_seconds as i64)) {
                write_log(&e);
            }
        }
        KeyCode::Right => {
            if let Err(e) = player.send_cmd(MpvCommand::SeekForward(config.seek_seconds as i64)) {
                write_log(&e);
            }
        }
        _ => {}
    }
}
