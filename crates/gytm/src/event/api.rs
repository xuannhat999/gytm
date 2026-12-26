use crate::app::{ApiLoadingKind, App, PopupState};
use crate::notification::NotifyType;
use crate::state::{ClientState, Persist};
use gytm_core::api::{ApiRequest, ApiResponse};
use gytm_core::error::{YError, log_to_file};
use gytm_core::player::MpvClient;
use ratatui::widgets::ListState;

pub fn handle_api_response(app: &mut App, response: ApiResponse, player: &MpvClient) {
    let mut skip_clear = false;
    match response {
        ApiResponse::CreatePlaylist(res) => match res {
            Ok(playlist) => {
                app.playlists.push(playlist);
                app.popup_state = PopupState::None;
                app.noti
                    .notify(NotifyType::Success, "Created playlist".to_string());
            }
            Err(e) => {
                log_to_file(&e);
                app.noti
                    .notify(NotifyType::Error, format!("Failed to create playlist: {e}"));
            }
        },
        ApiResponse::SaveSong(res) => match res {
            Ok((song, playlist_id)) => {
                app.noti.notify(
                    NotifyType::Success,
                    format!("Saved '{}' to playlist", song.title),
                );
                if let Some(viewing_list) = &app.viewing_list
                    && viewing_list.playlist_id.eq(&playlist_id)
                {
                    app.songs.push(song.clone());
                }
                if let Some(playing_list) = &app.queue_state.playing_playlist_id
                    && playing_list.eq(&playlist_id)
                {
                    if let Err(e) = app.append_song_to_queue(player, song) {
                        log_to_file(&e);
                    }
                }
            }
            Err(YError::ApiActionFailed(action)) => {
                app.noti
                    .notify(NotifyType::Error, format!("Failed to {}", action));
            }
            Err(e) => {
                log_to_file(&e);
                app.noti
                    .notify(NotifyType::Error, format!("Failed to save song: {e}"));
            }
        },
        ApiResponse::Search {
            albums,
            songs,
            videos,
        } => {
            match albums {
                Ok(albums) => {
                    app.search_albums = albums;
                    if !app.search_albums.is_empty() {
                        app.search_albums_tablestate.select(Some(0));
                    } else {
                        app.search_albums_tablestate.select(None);
                    }
                }
                Err(e) => {
                    log_to_file(&e);
                }
            }
            match songs {
                Ok(songs) => {
                    app.search_songs = songs;
                    if !app.search_songs.is_empty() {
                        app.search_songs_tablestate.select(Some(0));
                    } else {
                        app.search_songs_tablestate.select(None);
                    }
                }
                Err(e) => {
                    log_to_file(&e);
                }
            }
            match videos {
                Ok(videos) => {
                    app.search_videos = videos;
                    if !app.search_videos.is_empty() {
                        app.search_videos_tablestate.select(Some(0));
                    } else {
                        app.search_videos_tablestate.select(None);
                    }
                }
                Err(e) => {
                    log_to_file(&e);
                }
            }
        }
        ApiResponse::LikeSong(res) => match res {
            Ok(song) => {
                app.noti
                    .notify(NotifyType::Success, format!("Liked '{}'", song.title));
                if let Some(viewing_list) = &app.viewing_list
                    && viewing_list.playlist_id.eq("LM")
                {
                    app.songs.push(song.clone());
                }
                if let Some(playing_list) = &app.queue_state.playing_playlist_id
                    && playing_list.eq("LM")
                {
                    if let Err(e) = app.append_song_to_queue(player, song) {
                        log_to_file(&e);
                    }
                }
            }
            Err(e) => {
                log_to_file(&e);
                app.noti
                    .notify(NotifyType::Error, format!("Failed to like song: {e}"));
            }
        },
        ApiResponse::UnlikeSong((res, title)) => match res {
            Ok(_) => {
                app.noti
                    .notify(NotifyType::Success, format!("UnLiked '{}'", title));
            }
            Err(e) => {
                log_to_file(&e);
                app.noti.notify(
                    NotifyType::Error,
                    format!("Failed to unlike '{}'\nError: {}", title, e),
                );
            }
        },
        ApiResponse::RemoveSong((res, title)) => match res {
            Ok(_) => {
                app.noti
                    .notify(NotifyType::Success, format!("Removed '{}'", title));
            }
            Err(e) => {
                log_to_file(&e);
                app.noti
                    .notify(NotifyType::Error, format!("Failed to remove '{}'\n", title));
            }
        },
        ApiResponse::GetSongsToView { songs } => match songs {
            Ok(songs) => {
                app.songs = songs;
                if !app.songs.is_empty() {
                    app.songs_tablestate.select(Some(0));
                } else {
                    app.songs_tablestate.select(None);
                }
            }
            Err(e) => {
                log_to_file(&e);
                app.noti.notify(
                    NotifyType::Error,
                    format!("Failed to fetch songs\nError: {e}"),
                );
            }
        },
        ApiResponse::GetSongsToPlay { songs, playlist_id } => match songs {
            Ok(songs) => {
                app.load_list(player, songs, 0, Some(playlist_id)).ok();
            }
            Err(e) => {
                log_to_file(&e);
                app.noti.notify(
                    NotifyType::Error,
                    format!("Failed to fetch songs\nError: {e}"),
                );
            }
        },
        ApiResponse::RemoveAlbum((res, list)) => match res {
            Ok(_) => {
                app.noti.notify(
                    NotifyType::Success,
                    format!("Removed album '{}' from library", list.title),
                );
            }
            Err(e) => {
                log_to_file(&e);
                app.noti.notify(
                    NotifyType::Error,
                    format!(
                        "Failed to remove album '{}' from library\nError: {}",
                        list.title, e
                    ),
                );
            }
        },
        ApiResponse::RemoveCusPlaylist((res, title)) => match res {
            Ok(_) => {
                app.noti.notify(
                    NotifyType::Success,
                    format!("Removed playlist '{}' from library", title),
                );
            }
            Err(e) => {
                log_to_file(&e);
                app.noti.notify(
                    NotifyType::Error,
                    format!(
                        "Failed to remove playlist '{}' from library\nError: {}",
                        title, e
                    ),
                );
            }
        },
        ApiResponse::SaveAlbum((res, album)) => match res {
            Ok(_) => {
                app.noti.notify(
                    NotifyType::Success,
                    format!("Saved album '{}'", album.title),
                );
                app.albums.push(album);
            }
            Err(e) => {
                log_to_file(&e);
                app.noti.notify(
                    NotifyType::Error,
                    format!("Failed to save album '{}'\nError: {}", album.title, e),
                );
            }
        },
        ApiResponse::GetRelatedSongsToPlay(songs) => match songs {
            Ok(related_songs) => {
                app.load_list(player, related_songs, 0, None).ok();
            }
            Err(e) => {
                log_to_file(&e);
                app.noti.notify(
                    NotifyType::Error,
                    format!("Failed to fetch related songs\nError: {e}"),
                );
            }
        },
        ApiResponse::FetchLibraryData(lib_data) => match lib_data {
            Ok((albums, playlists)) => {
                app.albums = albums;
                app.playlists = playlists;
                if !app.albums.is_empty() {
                    app.albums_tablestate.select(Some(0));
                } else {
                    app.albums_tablestate.select(None);
                }
                if !app.playlists.is_empty() {
                    app.playlists_tablestate.select(Some(0));
                } else {
                    app.playlists_tablestate.select(None);
                }
            }
            Err(e) => {
                log_to_file(&e);
                app.noti.notify(
                    NotifyType::Error,
                    format!("Failed to fetch Library data: {e}"),
                );
            }
        },

        ApiResponse::FetchAccountsList(res) => {
            match res {
                Ok((accounts, context)) => {
                    let mut liststate = ListState::default();
                    if !accounts.is_empty() {
                        liststate.select(Some(0));
                    }
                    app.popup_state = PopupState::SelectAccount {
                        accounts,
                        accounts_liststate: liststate,
                        browser: context.browser,
                        profile: context.profile,
                        container: context.gecko_container,
                    }
                }
                Err(e) => {
                    app.noti.notify(
                        NotifyType::Error,
                        format!("Failed to fetch account list: {e}"),
                    );
                    log_to_file(e);
                }
            }
            app.api_loading_kind = None;
        }
        ApiResponse::ReloadApiCLient(result) | ApiResponse::SetClient(result) => match result {
            Ok(context) => {
                app.noti.notify(
                    NotifyType::Success,
                    "Reloaded YTM client successfully".to_string(),
                );
                app.client_state = ClientState::from_context(context);
                app.client_state.save().ok();
                app.tx_api_req.send(ApiRequest::FetchLibraryData).ok();
                app.api_loading_kind = Some(ApiLoadingKind::FetchLibraryData);
                skip_clear = true;
            }
            Err(e) => {
                log_to_file(&e);
                app.noti.notify(
                    NotifyType::Error,
                    format!("Failed to reload api client: {e}"),
                );
            }
        },
        ApiResponse::ToggleGuest(res) => match res {
            Ok(_) => {
                app.noti.notify(
                    NotifyType::Success,
                    "Toggled Guest mode, library feature is unavailable".to_string(),
                );
            }
            Err(e) => {
                log_to_file(e);
            }
        },
    }
    if !skip_clear {
        app.api_loading_kind = None;
    }
}
