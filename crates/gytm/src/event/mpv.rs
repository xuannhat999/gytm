use crate::app::{App, PlayerStatus};
use crate::helper;
use crate::state::Persist;
use gytm_core::error::log_to_file;
use gytm_core::player::MpvEvent;
use std::fs;

pub fn handle_mpv_event(app: &mut App, event: MpvEvent) {
    match event {
        MpvEvent::ListChange(list) => {
            let ids = helper::list_vid_id_from_list_url(&list);
            app.mpv_list = ids;
            app.queue_state.save().ok();
            fs::remove_file(gytm_core::player::MPV_PLAYLIST).ok();
        }
        MpvEvent::StartPlaying(url) => {
            let video_id = helper::get_vid_id_from_url(&url);
            let idx = app
                .queue_state
                .queue
                .iter()
                .position(|song| song.video_id == video_id);
            if idx != app.playing_song_idx {
                app.player_status = PlayerStatus::Playing;
                app.time_pos = Some(0.0);
            }
            app.playing_song_idx = idx;
        }
        MpvEvent::VolumeChange(vol) => {
            app.player_state.volume = vol;
            if let Err(e) = app.player_state.save() {
                log_to_file(&e);
            }
        }
        MpvEvent::TimePos(pos) => {
            app.time_pos = Some(pos);
        }
        MpvEvent::PauseChange(is_pause) => {
            if app.playing_song_idx.is_some() {
                if is_pause {
                    app.player_status = PlayerStatus::Paused
                } else {
                    app.player_status = PlayerStatus::Playing
                }
            }
        }
    }
}
