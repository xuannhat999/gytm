use crate::api::ClientContext;
use crate::api::models::{Playlist, PrivacyType, Song};
use crate::cookies::Account;
use crate::error::YResult;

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
    UnsaveSong {
        song: Song,
        playlist_id: String,
    },
    Search(String),
    LikeSong(Song),
    UnlikeSong(Song),
    GetSongsToView(Playlist),
    GetSongsToPlay(Playlist),
    UnsaveAlbum(Playlist),
    UnsaveCusPlaylist(Playlist),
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
    UnsaveSong((YResult<()>, String)),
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
    UnsaveAlbum((YResult<()>, Playlist)),
    UnsaveCusPlaylist((YResult<()>, String)),
    SaveAlbum((YResult<()>, Playlist)),
    GetRelatedSongsToPlay(YResult<Vec<Song>>),
    FetchLibraryData(YResult<(Vec<Playlist>, Vec<Playlist>)>),
    FetchAccountsList(YResult<(Vec<Account>, ClientContext)>),
    ReloadApiCLient(YResult<ClientContext>),
    SetClient(YResult<ClientContext>),
    ToggleGuest(YResult<()>),
}

#[derive(PartialEq)]
pub enum ApiLoadingKind {
    CreatePlaylist,
    SaveToPlaylist,
    Search,
    FetchLibraryData,
    GetSongsToView,
    GetSongsToPlay,
    FetchAccountsList,
    ReloadClient,
}
