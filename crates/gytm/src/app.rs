use crate::config::Config;
use crate::helper::get_url_from_vid_id;
use crate::notification::{NotificationManager, NotifyType};
use crate::state::{ClientState, Persist, PlayMode, PlayerState, QueueState};
use gytm_core::api::ApiRequest;
use gytm_core::cookies::{Account, Browser, BrowserProfile, GeckoContainer};
use gytm_core::error::{YResult, log_to_file};
use gytm_core::player::{MpvClient, MpvCommand};
use gytm_core::{Playlist, PrivacyType, Song};
use ratatui::widgets::{ListState, ScrollbarState, TableState};
use tokio::sync::mpsc;

pub struct App {
    pub noti: NotificationManager,
    pub page: AppPage,
    pub is_exit: bool,
    pub focus_area: FocusArea,

    // ALBUMS (LIBRARY)
    pub albums: Vec<Playlist>,
    pub albums_tablestate: TableState,
    pub albums_scrollbar_state: ScrollbarState,

    // PLAYLISTS (LIBRARY)
    pub playlists: Vec<Playlist>,
    pub playlists_tablestate: TableState,
    pub playlists_scrollbar_state: ScrollbarState,

    // SONGS (CONTENT)
    pub songs: Vec<Song>,
    pub songs_tablestate: TableState,
    pub songs_scrollbar_state: ScrollbarState,

    // QUEUE
    pub queue_state: QueueState,
    pub queue_tablestate: TableState,
    pub queue_scrollbar_state: ScrollbarState,

    // PLAYER
    pub time_pos: Option<f64>,
    pub playing_song_idx: Option<usize>,
    pub mpv_list: Vec<String>,
    pub player_status: PlayerStatus,

    pub viewing_list: Option<Playlist>,

    // ALBUMS (SEARCH)
    pub search_albums: Vec<Playlist>,
    pub search_albums_tablestate: TableState,
    pub search_albums_scrollbar_state: ScrollbarState,

    // SONGS (SEARCH)
    pub search_songs: Vec<Song>,
    pub search_songs_tablestate: TableState,
    pub search_songs_scrollbar_state: ScrollbarState,

    // VIDEOS (SEARCH)
    pub search_videos: Vec<Song>,
    pub search_videos_tablestate: TableState,
    pub search_videos_scrollbar_state: ScrollbarState,

    pub search_songs_source: SearchSongSource,

    pub search_query: String,
    pub is_insert: bool,

    //POPUP
    pub popup_state: PopupState,

    // STATE
    pub player_state: PlayerState,
    pub client_state: ClientState,

    // API WORKER
    pub tx_api_req: mpsc::UnboundedSender<ApiRequest>,
    pub api_loading_kind: Option<ApiLoadingKind>,
}

impl App {
    pub fn new(
        player_state: PlayerState,
        client_state: ClientState,
        queue_state: QueueState,
        config: &Config,
        tx_api_req: mpsc::UnboundedSender<ApiRequest>,
    ) -> Self {
        Self {
            noti: NotificationManager::new(config),
            page: AppPage::Library,
            is_exit: false,
            focus_area: FocusArea::Albums,

            // ALBUMS (LIBRARY)
            albums: Vec::new(),
            albums_tablestate: TableState::default(),
            albums_scrollbar_state: ScrollbarState::default(),

            // PLAYLISTS (LIBRARY)
            playlists: Vec::new(),
            playlists_tablestate: TableState::default(),
            playlists_scrollbar_state: ScrollbarState::default(),

            // SONGS (CONTENT)
            songs: Vec::new(),
            songs_tablestate: TableState::default(),
            songs_scrollbar_state: ScrollbarState::default(),

            // QUEUE
            queue_state,
            queue_tablestate: TableState::default(),
            queue_scrollbar_state: ScrollbarState::default(),

            // PLAYER
            time_pos: None,
            playing_song_idx: None,
            mpv_list: Vec::new(),
            player_status: PlayerStatus::Idle,

            viewing_list: None,

            // ALBUMS (SEARCH)
            search_albums: Vec::new(),
            search_albums_tablestate: TableState::default(),
            search_albums_scrollbar_state: ScrollbarState::default(),

            // SONGS (SEARCH)
            search_songs: Vec::new(),
            search_songs_tablestate: TableState::default(),
            search_songs_scrollbar_state: ScrollbarState::default(),

            // VIDEOS (SEARCH)
            search_videos: Vec::new(),
            search_videos_tablestate: TableState::default(),
            search_videos_scrollbar_state: ScrollbarState::default(),

            search_songs_source: SearchSongSource::default(),

            search_query: String::new(),
            is_insert: false,

            //POPUP
            popup_state: PopupState::None,

            // STATE
            player_state,
            client_state,
            // API WORKER
            tx_api_req,
            api_loading_kind: None,
        }
    }

    pub fn get_search_songs_states_from_source(&mut self) -> &mut TableState {
        match self.search_songs_source {
            SearchSongSource::Song => &mut self.search_songs_tablestate,
            SearchSongSource::Video => &mut self.search_videos_tablestate,
        }
    }
    pub fn selected_search_song(&self) -> Option<&Song> {
        let (songs, state) = match self.search_songs_source {
            SearchSongSource::Song => (&self.search_songs, &self.search_songs_tablestate),
            SearchSongSource::Video => (&self.search_videos, &self.search_videos_tablestate),
        };
        state.selected().and_then(|i| songs.get(i))
    }

    pub fn toggle_search_songs_source(&mut self) {
        self.search_songs_source = match self.search_songs_source {
            SearchSongSource::Song => SearchSongSource::Video,
            SearchSongSource::Video => SearchSongSource::Song,
        }
    }

    pub fn get_mpv_idx(&self, id: &str) -> Option<usize> {
        for (pos, mpv_id) in self.mpv_list.iter().enumerate() {
            if id == mpv_id {
                return Some(pos);
            }
        }
        None
    }

    pub fn is_popup_active(&self) -> bool {
        !matches!(self.popup_state, PopupState::None)
    }

    pub fn shutdown(&self, player: &mut MpvClient) {
        QueueState::delete().ok();
        player.shutdown();
    }
}

#[derive(PartialEq)]
pub enum EditPlaylistInfoFocus {
    Title,
    Description,
    Privacy,
}

pub enum PopupState {
    None,
    SaveSong {
        selected_save_song: Song,
        custom_playlists_idx: Vec<usize>,
        custom_playlists_liststate: ListState,
    },
    EditPlaylistInfo {
        title: String,
        description: String,
        privacy: PrivacyType,
        focused_field: EditPlaylistInfoFocus,
    },
    ApiClientInfo,
    SelectBrowser {
        browsers_liststate: ListState,
    },
    SelectBrowserProfile {
        browser: Browser,
        profiles: Vec<BrowserProfile>,
        profiles_liststate: ListState,
    },
    SelectGeckoContainer {
        browser: Browser,
        profile: BrowserProfile,
        containers: Vec<GeckoContainer>,
        containers_liststate: ListState,
    },
    SelectAccount {
        browser: Browser,
        profile: BrowserProfile,
        container: Option<GeckoContainer>,
        accounts: Vec<Account>,
        accounts_liststate: ListState,
    },
}

// UI models

#[derive(PartialEq)]
pub enum PlayerStatus {
    Idle,
    Playing,
    Paused,
}

#[derive(Default, PartialEq)]
pub enum SearchSongSource {
    #[default]
    Song,
    Video,
}

#[derive(PartialEq)]
pub enum FocusArea {
    Albums,
    Playlists,
    Queue,
    SearchAlbums,
    SearchSongs,
    Songs,
}

#[derive(PartialEq, Copy, Clone)]
pub enum AppPage {
    Library = 0,
    Search = 1,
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
// App actions

impl App {
    pub(crate) fn append_song_to_queue(&mut self, player: &MpvClient, song: Song) -> YResult<()> {
        if self
            .queue_state
            .queue
            .iter()
            .any(|s| s.video_id == song.video_id)
        {
            self.noti.notify(
                NotifyType::Error,
                format!("'{}' already in queue", song.title),
            );
            return Ok(());
        }
        let url = get_url_from_vid_id(&song.video_id);
        player.send_mpv_command(MpvCommand::AppendSong(url))?;
        if self.player_state.play_mode == PlayMode::ShuffleMode && self.queue_state.queue.len() == 3
        {
            player.send_mpv_command(MpvCommand::Shuffle)?;
        }
        self.noti.notify(
            NotifyType::Success,
            format!("Appended '{}' in queue", song.title),
        );
        self.queue_state.queue.push(song);

        Ok(())
    }

    pub(crate) fn remove_song_from_queue(
        &mut self,
        player: &mut MpvClient,
        idx: usize,
        mpv_idx: usize,
    ) {
        if let Err(e) = player.send_mpv_command(MpvCommand::RemovePos(mpv_idx)) {
            log_to_file(&e);
        } else {
            if let Some(playing_idx) = self.playing_song_idx {
                if playing_idx > idx {
                    self.playing_song_idx = Some(playing_idx - 1);
                } else if playing_idx == idx {
                    self.playing_song_idx = None;
                }
            }
            self.queue_state.queue.remove(idx);
            if self.queue_state.queue.is_empty() {
                self.player_status = PlayerStatus::Idle;
                self.queue_state.playing_playlist_id = None;
                self.time_pos = None;
                self.queue_tablestate.select(None);
            }
            self.noti
                .notify(NotifyType::Success, String::from("Removed song from Queue"));
        }
    }

    pub(crate) fn clear_queue(&mut self, player: &MpvClient) -> YResult<()> {
        player.send_mpv_command(MpvCommand::Clear)?;
        self.player_status = PlayerStatus::Idle;
        self.playing_song_idx = None;
        self.time_pos = None;
        self.queue_state.queue.clear();
        self.queue_tablestate.select(None);
        self.queue_state.playing_playlist_id = None;
        Ok(())
    }

    pub(crate) fn load_list(
        &mut self,
        player: &MpvClient,
        songs: Vec<Song>,
        start_index: usize,
        playlist_id: Option<String>,
    ) -> YResult<()> {
        if !songs.is_empty() {
            player.write_playlist(&songs)?;
            player.send_mpv_command(MpvCommand::LoadList)?;
            if start_index > 0 {
                player.send_mpv_command(MpvCommand::PlayPos(start_index))?;
            }
            if self.player_state.play_mode == PlayMode::ShuffleMode {
                player.send_mpv_command(MpvCommand::Shuffle)?;
            }
            self.queue_state.queue = songs;
            self.queue_tablestate.select(Some(start_index));
            self.queue_state.playing_playlist_id = playlist_id;
            self.playing_song_idx = None;
        } else {
            self.clear_queue(player).ok();
        }
        Ok(())
    }

    pub(crate) fn get_custom_playlists(&self) -> (Vec<usize>, ListState) {
        let mut custom_playlists_idx = Vec::new();
        for (idx, playlist) in self.playlists.iter().enumerate() {
            if playlist.is_custom {
                custom_playlists_idx.push(idx);
            }
        }
        let mut custom_playlists_liststate = ListState::default();
        if !custom_playlists_idx.is_empty() {
            custom_playlists_liststate.select(Some(0));
        }
        (custom_playlists_idx, custom_playlists_liststate)
    }

    pub(crate) fn remove_album(&mut self) {
        if let Some(i) = self.albums_tablestate.selected() {
            if let Some(album) = self.albums.get(i) {
                self.tx_api_req
                    .send(ApiRequest::RemoveAlbum(album.clone()))
                    .ok();
                if let Some(pos) = self
                    .search_albums
                    .iter()
                    .position(|a| album.playlist_id == a.playlist_id)
                {
                    self.search_albums[pos].is_saved = false;
                }
                self.albums.remove(i);
                if self.albums.is_empty() {
                    self.albums_tablestate.select(None);
                }
            }
        }
    }

    pub(crate) fn remove_playlist(&mut self) {
        if let Some(i) = self.playlists_tablestate.selected() {
            if let Some(playlist) = self.playlists.get(i) {
                if playlist.playlist_id == "LM" || playlist.playlist_id == "SE" {
                    self.noti.notify(
                        NotifyType::Error,
                        String::from("Can not remove this playlist"),
                    );
                } else {
                    if playlist.is_custom {
                        self.tx_api_req
                            .send(ApiRequest::RemoveCusPlaylist(playlist.clone()))
                            .ok();
                    } else {
                        self.tx_api_req
                            .send(ApiRequest::RemoveAlbum(playlist.clone()))
                            .ok();
                    };
                    self.playlists.remove(i);
                    if self.playlists.is_empty() {
                        self.playlists_tablestate.select(None);
                    }
                }
            }
        }
    }

    pub(crate) fn view_list_content(&mut self, focus_area: FocusArea) {
        let list = match focus_area {
            FocusArea::Albums => self
                .albums_tablestate
                .selected()
                .and_then(|i| self.albums.get(i)),
            FocusArea::Playlists => self
                .playlists_tablestate
                .selected()
                .and_then(|i| self.playlists.get(i)),
            FocusArea::SearchAlbums => self
                .search_albums_tablestate
                .selected()
                .and_then(|i| self.search_albums.get(i)),
            _ => None,
        };
        if let Some(list) = list {
            self.tx_api_req
                .send(ApiRequest::GetSongsToView(list.clone()))
                .ok();
            self.viewing_list = Some(list.clone());
            self.focus_area = FocusArea::Songs;
            self.api_loading_kind = Some(ApiLoadingKind::GetSongsToView);
        }
    }

    pub(crate) fn play_list(&mut self, focus_area: FocusArea) {
        let list = match focus_area {
            FocusArea::Albums => self
                .albums_tablestate
                .selected()
                .and_then(|i| self.albums.get(i)),
            FocusArea::Playlists => self
                .playlists_tablestate
                .selected()
                .and_then(|i| self.playlists.get(i)),
            FocusArea::SearchAlbums => self
                .search_albums_tablestate
                .selected()
                .and_then(|i| self.search_albums.get(i)),
            _ => None,
        };
        if let Some(list) = list {
            self.tx_api_req
                .send(ApiRequest::GetSongsToPlay(list.clone()))
                .ok();
            self.api_loading_kind = Some(ApiLoadingKind::GetSongsToPlay);
            self.focus_area = FocusArea::Queue;
        }
    }

    pub(crate) fn toggle_save_search_album(&mut self) {
        if let Some(i) = self.search_albums_tablestate.selected() {
            if let Some(selected) = self.search_albums.get_mut(i) {
                if !selected.is_saved {
                    selected.is_saved = true;
                    self.tx_api_req
                        .send(ApiRequest::SaveAlbum(selected.clone()))
                        .ok();
                } else {
                    self.tx_api_req
                        .send(ApiRequest::RemoveAlbum(selected.clone()))
                        .ok();
                    selected.is_saved = false;
                    if let Some(idx) = self
                        .albums
                        .iter()
                        .position(|a| a.playlist_id == selected.playlist_id)
                    {
                        self.albums.remove(idx);
                        if self.albums.is_empty() {
                            self.albums_tablestate.select(None);
                        }
                    }
                }
            }
        }
    }
}
