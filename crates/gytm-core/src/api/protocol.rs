use crate::api::ClientContext;
use crate::cookies::Account;
use crate::error::YResult;
use crate::{Playlist, PrivacyType, Song};

pub enum ApiRequest {
    CreatePlaylist {
        title: String,
        description: String,
        privacy: PrivacyType,
    },
    SaveSong {
        song: Song,
        playlist_id: String,
    },
    RemoveSong {
        song: Song,
        playlist_id: String,
    },
    Search(String),
    LikeSong(Song),
    UnlikeSong(Song),
    GetSongsToView(Playlist),
    GetSongsToPlay(Playlist),
    RemoveAlbum(Playlist),
    RemoveCusPlaylist(Playlist),
    SaveAlbum(Playlist),
    GetRelatedSongsToPlay(Song),
    FetchLibraryData,
    FetchAccountsList(ClientContext),
    SetClient(ClientContext),
    DiscardPendingClient,
    ReloadApiClient(ClientContext),
    ToggleGuest(),
}

pub enum ApiResponse {
    CreatePlaylist(YResult<Playlist>),
    SaveSong(YResult<(Song, String)>),
    RemoveSong((YResult<()>, String)),
    LikeSong(YResult<Song>),
    UnlikeSong((YResult<()>, String)),
    Search {
        albums: YResult<Vec<Playlist>>,
        songs: YResult<Vec<Song>>,
        videos: YResult<Vec<Song>>,
    },
    GetSongsToView {
        songs: YResult<Vec<Song>>,
    },
    GetSongsToPlay {
        songs: YResult<Vec<Song>>,
        playlist_id: String,
    },
    RemoveAlbum((YResult<()>, Playlist)),
    RemoveCusPlaylist((YResult<()>, String)),
    SaveAlbum((YResult<()>, Playlist)),
    GetRelatedSongsToPlay(YResult<Vec<Song>>),
    FetchLibraryData(YResult<(Vec<Playlist>, Vec<Playlist>)>),
    FetchAccountsList(YResult<(Vec<Account>, ClientContext)>),
    ReloadApiCLient(YResult<ClientContext>),
    SetClient(YResult<ClientContext>),
    ToggleGuest(YResult<()>),
}
