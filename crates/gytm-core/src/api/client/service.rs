use crate::api::ClientContext;
use crate::api::client::{parser, ytm_client::YtmClient};
use crate::cookies::{Account, load_cookies};
use crate::error::{
    YError::{self},
    YResult, write_log,
};
use crate::{Playlist, PrivacyType, SearchType, Song};

pub struct YtmService {
    client: YtmClient,
    pending_client: Option<YtmClient>,
}

impl YtmService {
    pub fn new(client: YtmClient) -> Self {
        Self {
            client,
            pending_client: None,
        }
    }
    pub async fn reload_client(&mut self, context: &ClientContext) -> YResult<()> {
        self.pending_client = None;
        let (jar, sapisid) = load_cookies(
            &context.browser,
            &context.profile,
            context.gecko_container.as_ref(),
        )
        .await?;
        self.client
            .reload(
                jar,
                sapisid,
                context.account.as_ref().map_or(0, |a| a.auth_user),
            )
            .await
    }

    pub async fn toggle_guest(&mut self) -> YResult<()> {
        self.pending_client = None;
        self.client = YtmClient::default().await?;
        Ok(())
    }

    pub async fn set_client(&mut self, context: &ClientContext) -> YResult<()> {
        match self.pending_client.take() {
            Some(mut dao) => {
                if dao.sapisid.is_none() {
                    return Err(YError::InvalidCookie);
                }
                dao.auth_user = context.account.as_ref().map_or(0, |a| a.auth_user);
                self.client = dao;
                Ok(())
            }
            None => self.reload_client(context).await,
        }
    }

    pub fn discard_pending_client(&mut self) {
        self.pending_client = None;
    }

    pub async fn create_playlist(
        &self,
        title: &str,
        desc: &str,
        privacy: PrivacyType,
    ) -> YResult<Playlist> {
        self.check_auth()?;
        let res = self.client.create_playlist(title, desc, privacy).await?;
        let playlist = parser::parse_created_playlist(&res)?;
        Ok(playlist)
    }

    pub async fn get_lists(&self) -> YResult<(Vec<Playlist>, Vec<Playlist>)> {
        self.check_auth()?;
        let raw_data = self.client.get_library_playlists().await?;
        let (mut albums, mut playlists, mut token) = parser::parse_lists(&raw_data)?;
        drop(raw_data);

        while let Some(current_token) = token {
            let next_raw_data = self.client.get_continuation(&current_token).await?;
            let (mut next_albums, mut next_playlists, next_token) =
                parser::parse_lists(&next_raw_data)?;
            drop(next_raw_data);
            albums.append(&mut next_albums);
            playlists.append(&mut next_playlists);
            token = next_token;
        }
        Ok((albums, playlists))
    }

    pub async fn get_accounts_list(&mut self, context: &ClientContext) -> YResult<Vec<Account>> {
        let dao = YtmClient::new(context).await?;
        if dao.sapisid.is_none() {
            return Err(YError::InvalidCookie);
        }
        let mut emails = Vec::new();
        let mut auth_user = 0;
        while let Ok(res) = dao.get_account_email_from_idx(auth_user).await {
            match parser::parse_account(&res) {
                Ok(email) => {
                    emails.push(Account { email, auth_user });
                    auth_user += 1;
                }
                Err(_) => {
                    break;
                }
            }
        }
        self.pending_client = Some(dao);
        Ok(emails)
    }

    pub async fn get_songs(&self, browse_id: &str) -> YResult<Vec<Song>> {
        let raw = self.client.get_songs_from_browse_id(browse_id).await?;
        parser::parse_songs(&raw)
    }

    // SEARCH ALBUMS
    pub async fn get_search_albums(&self, query: &str) -> YResult<Vec<Playlist>> {
        let raw_list = self
            .client
            .search_with_params(query, SearchType::Album)
            .await?;
        parser::parse_search_albums(&raw_list)
    }

    // SEARCH SONGS
    pub async fn get_search_songs(&self, query: &str) -> YResult<Vec<Song>> {
        let raw_songs = self
            .client
            .search_with_params(query, SearchType::Song)
            .await?;
        parser::parse_search_songs(&raw_songs)
    }

    // SEARCH VIDEOS
    pub async fn get_search_videos(&self, query: &str) -> YResult<Vec<Song>> {
        let videos_raw = self
            .client
            .search_with_params(query, SearchType::Video)
            .await?;
        parser::parse_search_songs(&videos_raw)
    }

    pub async fn get_params(&self, video_id: &str) -> YResult<String> {
        let raw_data = self.client.get_params(video_id).await?;
        parser::parse_params(&raw_data)
    }

    pub async fn get_related_songs(&self, song: Song, params: &str) -> YResult<Vec<Song>> {
        let video_id = &song.video_id;
        let playlist_id = format!("RDAMVM{}", video_id);
        let raw_data = self.client.get_related_songs(&playlist_id, params).await?;
        let mut songs = match parser::parse_related_songs(&raw_data) {
            Ok(songs) => songs,
            Err(e) => {
                write_log(&e);
                Vec::new()
            }
        };
        songs.insert(0, song);
        Ok(songs)
    }

    pub async fn save_to_playlist(&self, song: &Song, playlist_id: &str) -> YResult<()> {
        self.check_auth()?;
        self.client
            .save_to_playlist(&song.video_id, playlist_id)
            .await
    }

    pub async fn remove_from_playlist(&self, song: &Song, playlist_id: &str) -> YResult<()> {
        self.check_auth()?;
        self.client
            .remove_from_playlist(&song.video_id, &song.set_video_id, playlist_id)
            .await
    }

    pub async fn like_song(&self, song: &Song) -> YResult<()> {
        self.check_auth()?;
        self.client.like_song(&song.video_id).await
    }

    pub async fn unlike_song(&self, song: &Song) -> YResult<()> {
        self.check_auth()?;
        self.client.unlike_song(&song.video_id).await
    }

    pub async fn save_album(&self, playlist_id: &str) -> YResult<()> {
        self.check_auth()?;
        self.client.save_album(playlist_id).await
    }

    pub async fn remove_album(&self, playlist_id: &str) -> YResult<()> {
        self.check_auth()?;
        self.client.remove_album(playlist_id).await
    }

    pub async fn remove_cus_playlist(&self, playlist_id: &str) -> YResult<()> {
        self.check_auth()?;
        self.client.remove_cus_playlist(playlist_id).await
    }

    fn check_auth(&self) -> YResult<()> {
        if self.client.sapisid.is_none() {
            return Err(YError::UnavailableFeature);
        }
        Ok(())
    }
}
