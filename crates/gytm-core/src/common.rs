use serde::{Deserialize, Serialize};

pub enum SearchType {
    Song,
    Album,
    Video,
}

impl SearchType {
    pub(crate) fn get_param(&self) -> &'static str {
        match self {
            SearchType::Album => "EgWKAQIYAWoSEAUQAxAEEAoQCRAVEA4QERAQ",
            SearchType::Song => "EgWKAQIIAWoQEAQQAxAKEAUQCRAQEBUQEQ%3D%3D",
            SearchType::Video => "EgWKAQIQAWoQEAQQAxAKEAUQCRAQEBUQEQ%3D%3D",
        }
    }
}

#[derive(Clone)]
pub struct Playlist {
    pub title: String,
    pub artist: String,
    pub browse_id: String,
    pub playlist_id: String,
    pub is_saved: bool,
    pub is_custom: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub set_video_id: String,
    pub video_id: String,
    pub duration: u32,
}

#[derive(Serialize, PartialEq, Copy, Clone)]
pub enum PrivacyType {
    Private,
    Public,
    Unlisted,
}
