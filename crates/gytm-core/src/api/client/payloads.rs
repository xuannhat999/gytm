use crate::api::models::PrivacyType;
use serde::Serialize;

#[derive(Serialize)]
pub struct ClientPayload<'a> {
    pub client: ClientInfo<'a>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientInfo<'a> {
    pub client_name: &'static str,
    pub client_version: &'a str,
}

#[derive(Serialize)]
pub struct ContextPayload<'a> {
    pub context: ClientPayload<'a>,
}

#[derive(Serialize)]
pub struct CreatePlaylistPayload<'a> {
    pub context: ClientPayload<'a>,
    pub title: &'a str,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<&'a str>,
    pub params: &'static str,

    #[serde(skip_serializing_if = "Option::is_none", rename = "privacyStatus")]
    pub privacy_status: Option<PrivacyType>,
}

#[derive(Serialize)]
pub struct BrowseIdPayload<'a> {
    pub context: ClientPayload<'a>,
    #[serde(rename = "browseId")]
    pub browse_id: &'a str,
}

#[derive(Serialize)]
pub struct GetContinuationPayload<'a> {
    pub context: ClientPayload<'a>,
    pub continuation: &'a str,
}

#[derive(Serialize)]
pub struct QueryWithParamsPayload<'a> {
    pub context: ClientPayload<'a>,
    pub query: &'a str,
    pub params: &'a str,
}

#[derive(Serialize)]
pub struct VideoIdPayload<'a> {
    pub context: ClientPayload<'a>,
    #[serde(rename = "videoId")]
    pub video_id: &'a str,
}

#[derive(Serialize)]
pub struct PlaylistIdPayload<'a> {
    pub context: ClientPayload<'a>,
    #[serde(rename = "playlistId")]
    pub playlist_id: &'a str,
}

#[derive(Serialize)]
pub struct GetRelatedSongsPayload<'a> {
    pub context: ClientPayload<'a>,
    #[serde(rename = "playlistId")]
    pub playlist_id: &'a str,
    pub params: &'a str,
    #[serde(rename = "tunerSettingValue")]
    pub tuner_setting_value: &'static str,
}

#[derive(Serialize)]
pub struct TargetPayload<'a, T: Serialize> {
    pub context: ClientPayload<'a>,
    pub target: T,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetContent<'a> {
    #[serde(skip_serializing_if = "Option::is_none", rename = "playlistId")]
    pub playlist_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "videoId")]
    pub video_id: Option<&'a str>,
}
#[derive(Serialize)]
pub struct SaveAlbumPayload<'a, T: Serialize> {
    pub context: ClientPayload<'a>,
    pub target: T,
    pub status: &'a str,
}

#[derive(Serialize)]
pub struct SaveOrUnsaveListPayload<'a> {
    pub context: ClientPayload<'a>,
    pub actions: Vec<ActionsContent<'a>>,
    #[serde(rename = "playlistId")]
    pub playlist_id: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionsContent<'a> {
    pub action: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_video_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removed_video_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set_video_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dedupe_option: Option<&'a str>,
}
