use api::{
    client::service::YtmService,
    protocol::{ApiRequest, ApiResponse},
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

pub fn spawn_api_worker(
    mut api_cmd_rx: UnboundedReceiver<ApiRequest>,
    api_res_tx: UnboundedSender<ApiResponse>,
    ytm_service: YtmService,
) {
    tokio::spawn(async move {
        let mut ytm_service = ytm_service;
        while let Some(req) = api_cmd_rx.recv().await {
            let res = match req {
                ApiRequest::CreatePlaylist {
                    title,
                    description,
                    privacy,
                } => ApiResponse::CreatePlaylist(
                    ytm_service
                        .create_playlist(&title, &description, privacy)
                        .await,
                ),
                ApiRequest::SaveSong { song, playlist_id } => ApiResponse::SaveSong(
                    match ytm_service.save_to_playlist(&song, &playlist_id).await {
                        Ok(_) => Ok((song, playlist_id)),
                        Err(e) => Err(e),
                    },
                ),
                ApiRequest::Search(query) => {
                    let (albums, songs, videos) = tokio::join!(
                        ytm_service.get_search_albums(&query),
                        ytm_service.get_search_songs(&query),
                        ytm_service.get_search_videos(&query)
                    );
                    ApiResponse::Search {
                        albums,
                        songs,
                        videos,
                    }
                }
                ApiRequest::LikeSong(song) => {
                    ApiResponse::LikeSong(match ytm_service.like_song(&song).await {
                        Ok(_) => Ok(song),
                        Err(e) => Err(e),
                    })
                }
                ApiRequest::UnlikeSong(song) => {
                    let res = match ytm_service.unlike_song(&song).await {
                        Ok(_) => Ok(()),
                        Err(e) => Err(e),
                    };
                    ApiResponse::UnlikeSong((res, song.title))
                }
                ApiRequest::UnsaveSong { song, playlist_id } => {
                    let res = match ytm_service.unsave_to_playlist(&song, &playlist_id).await {
                        Ok(_) => Ok(()),
                        Err(e) => Err(e),
                    };
                    ApiResponse::UnsaveSong((res, song.title))
                }
                ApiRequest::GetSongsToView(playlist) => {
                    let songs = ytm_service.get_songs(&playlist.browse_id).await;
                    ApiResponse::GetSongsToView { songs }
                }
                ApiRequest::GetSongsToPlay(playlist) => {
                    let songs = ytm_service.get_songs(&playlist.browse_id).await;
                    ApiResponse::GetSongsToPlay {
                        songs,
                        playlist_id: playlist.playlist_id,
                    }
                }
                ApiRequest::UnsaveAlbum(playlist) => {
                    let res = match ytm_service.unsave_album(&playlist.playlist_id).await {
                        Ok(_) => Ok(()),
                        Err(e) => Err(e),
                    };
                    ApiResponse::UnsaveAlbum((res, playlist))
                }
                ApiRequest::UnsaveCusPlaylist(playlist) => {
                    let res = match ytm_service.unsave_cus_playlist(&playlist.playlist_id).await {
                        Ok(_) => Ok(()),
                        Err(e) => Err(e),
                    };
                    ApiResponse::UnsaveCusPlaylist((res, playlist.title))
                }
                ApiRequest::SaveAlbum(album) => {
                    let res = match ytm_service.save_album(&album.playlist_id).await {
                        Ok(_) => Ok(()),
                        Err(e) => Err(e),
                    };
                    ApiResponse::SaveAlbum((res, album))
                }
                ApiRequest::GetRelatedSongsToPlay(song) => {
                    match ytm_service.get_params(&song.video_id).await {
                        Ok(params) => {
                            let related_songs = ytm_service.get_related_songs(song, &params).await;
                            ApiResponse::GetRelatedSongsToPlay(related_songs)
                        }
                        Err(e) => ApiResponse::GetRelatedSongsToPlay(Err(e)),
                    }
                }
                ApiRequest::FetchLibraryData => {
                    ApiResponse::FetchLibraryData(ytm_service.get_lists().await)
                }
                ApiRequest::FetchAccountsList(client_state) => {
                    match ytm_service.get_accounts_list(&client_state).await {
                        Ok(accounts) => ApiResponse::FetchAccountsList(Ok((
                            accounts,
                            client_state.browser.unwrap(),
                            client_state.profile.unwrap(),
                            client_state.gecko_container,
                        ))),
                        Err(e) => ApiResponse::FetchAccountsList(Err(e)),
                    }
                }
                ApiRequest::ReloadApiClient(client) => {
                    match ytm_service.reload_client(&client).await {
                        Ok(_) => ApiResponse::ReloadApiCLient(Ok(client)),
                        Err(e) => ApiResponse::ReloadApiCLient(Err(e)),
                    }
                }
                ApiRequest::SetClient(client) => match ytm_service.set_client(&client).await {
                    Ok(_) => ApiResponse::SetClient(Ok(client)),
                    Err(e) => ApiResponse::SetClient(Err(e)),
                },
                ApiRequest::DiscardPendingClient => {
                    ytm_service.discard_pending_client();
                    continue;
                }
                ApiRequest::ToggleGuest() => {
                    ApiResponse::ToggleGuest(ytm_service.toggle_guest().await)
                }
            };
            if api_res_tx.send(res).is_err() {
                break;
            }
        }
    });
}
