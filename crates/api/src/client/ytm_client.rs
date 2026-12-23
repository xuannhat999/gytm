use crate::client::payloads::{
    ActionsContent, BrowseIdPayload, ClientInfo, ClientPayload, ContextPayload,
    CreatePlaylistPayload, GetContinuationPayload, GetRelatedSongsPayload, PlaylistIdPayload,
    QueryWithParamsPayload, SaveAlbumPayload, SaveOrUnsaveListPayload, TargetContent,
    TargetPayload, VideoIdPayload,
};
use crate::{USER_AGENT, YTM_URL, cookies};
use data::{
    api_client::SearchType,
    app::{PrivacyType, Song},
};
use error::{YError, YResult};
use reqwest::{
    Client, RequestBuilder,
    cookie::Jar,
    header::{HeaderMap, HeaderValue},
};
use state::client_state::ClientState;
use std::sync::Arc;

macro_rules! ytm_endpoint {
    ($path:expr) => {
        concat!("https://music.youtube.com/youtubei/v1/", $path)
    };
}
pub struct YtmClient {
    pub http_client: Client,
    pub sapisid: Option<String>,
    pub innertube_api_key: String,
    pub client_version: String,
    pub auth_user: usize,
}

impl YtmClient {
    pub async fn default() -> YResult<Self> {
        let (http, innertube_api_key, client_version) = build_client_fields(Jar::default()).await?;
        Ok(Self {
            http_client: http,
            sapisid: None,
            innertube_api_key,
            client_version,
            auth_user: 0,
        })
    }

    pub async fn reload(&mut self, jar: Jar, sapisid: String, auth_user: usize) -> YResult<()> {
        let (http, innertube_api_key, client_version) = build_client_fields(jar).await?;
        self.http_client = http;
        self.sapisid = Some(sapisid);
        self.innertube_api_key = innertube_api_key;
        self.client_version = client_version;
        self.auth_user = auth_user;
        Ok(())
    }

    pub async fn new(client_state: &ClientState) -> YResult<Self> {
        if let Ok((browser, profile, gecko_container, account)) =
            client_state.get_validated_fields()
        {
            if let Ok((jar, sapisid)) = cookies::load_cookies(browser, profile, gecko_container) {
                let (http, innertube_api_key, client_version) = build_client_fields(jar).await?;

                return Ok(Self {
                    http_client: http,
                    sapisid: Some(sapisid),
                    innertube_api_key,
                    client_version,
                    auth_user: account.map_or(0, |a| a.auth_user),
                });
            }
        }
        Self::default().await
    }

    // This function is adapted from: https://github.com/ccgauche/ytermusic.git
    // Original source: https://github.com/ccgauche/ytermusic/blob/master/crates/ytpapi2/src/lib.rs
    fn compute_sapi_hash(&self, sapisid: &str) -> String {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let mut hasher = sha1_smol::Sha1::new();
        let message = format!("{timestamp} {sapisid} {}", YTM_URL);
        hasher.update(message.as_bytes());
        let result = hasher.digest();
        let hex_hash = result.to_string();
        format!("{}_{}", timestamp, hex_hash)
    }

    // This function is adapted from: https://github.com/ccgauche/ytermusic.git
    // Original source: https://github.com/ccgauche/ytermusic/blob/master/crates/ytpapi2/src/lib.rs
    pub fn get_api_headers(&self, auth_user: usize) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Origin", HeaderValue::from_static(YTM_URL));
        headers.insert(
            "X-Goog-AuthUser",
            HeaderValue::from_str(&auth_user.to_string()).unwrap(),
        );
        if let Some(ref sapisid) = self.sapisid {
            let auth_val = format!("SAPISIDHASH {}", self.compute_sapi_hash(sapisid));
            headers.insert("Authorization", HeaderValue::from_str(&auth_val).unwrap());
        }
        headers
    }

    fn get_context(&self) -> ClientPayload<'_> {
        ClientPayload {
            client: ClientInfo {
                client_name: "WEB_REMIX",
                client_version: &self.client_version,
            },
        }
    }

    fn post(&self, endpoint: &str) -> RequestBuilder {
        self.http_client
            .post(endpoint)
            .query(&[("key", self.innertube_api_key.as_str()), ("alt", "json")])
    }

    pub async fn get_library_playlists(&self) -> YResult<String> {
        let body = BrowseIdPayload {
            context: self.get_context(),
            browse_id: "FEmusic_library_landing",
        };
        let response = self
            .post(ytm_endpoint!("browse"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?
            .text()
            .await?;
        Ok(response)
    }

    pub async fn get_account_email_from_idx(&self, user_auth: usize) -> YResult<String> {
        let body = ContextPayload {
            context: self.get_context(),
        };
        let response = self
            .post(ytm_endpoint!("account/accounts_list"))
            .headers(self.get_api_headers(user_auth))
            .json(&body)
            .send()
            .await?
            .text()
            .await?;
        Ok(response)
    }

    pub async fn get_continuation(&self, token: &str) -> YResult<String> {
        let body = GetContinuationPayload {
            context: self.get_context(),
            continuation: token,
        };
        let response = self
            .post(ytm_endpoint!("browse"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?
            .text()
            .await?;

        Ok(response)
    }
    pub async fn get_songs_from_browse_id(&self, browse_id: &str) -> YResult<String> {
        let body = BrowseIdPayload {
            context: self.get_context(),
            browse_id,
        };
        let text = self
            .post(ytm_endpoint!("browse"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?
            .text()
            .await?;
        Ok(text)
    }

    pub async fn search_with_params(
        &self,
        query: &str,
        search_type: SearchType,
    ) -> YResult<String> {
        let params = search_type.get_param();

        let body = QueryWithParamsPayload {
            context: self.get_context(),
            query,
            params,
        };
        let response = self
            .post(ytm_endpoint!("search"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?
            .text()
            .await?;
        Ok(response)
    }

    pub async fn get_params(&self, video_id: &str) -> YResult<String> {
        let body = VideoIdPayload {
            context: self.get_context(),
            video_id,
        };
        let response = self
            .post(ytm_endpoint!("next"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?
            .text()
            .await?;
        Ok(response)
    }

    pub async fn create_playlist(
        &self,
        title: &str,
        desc: &str,
        privacy: PrivacyType,
    ) -> YResult<String> {
        let body = CreatePlaylistPayload {
            context: self.get_context(),
            title,
            params: "KAA%3D",
            description: if desc.is_empty() { None } else { Some(desc) },
            privacy_status: if privacy == PrivacyType::Private {
                None
            } else {
                Some(privacy)
            },
        };
        let response = self
            .post(ytm_endpoint!("playlist/create"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?
            .text()
            .await?;
        Ok(response)
    }

    pub async fn get_related_songs(&self, playlist_id: &str, params: &str) -> YResult<String> {
        let body = GetRelatedSongsPayload {
            context: self.get_context(),
            playlist_id,
            params,
            tuner_setting_value: "AUTOMIX_SETTING_NORMAL",
        };
        let response = self
            .post(ytm_endpoint!("next"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?
            .text()
            .await?;
        Ok(response)
    }

    pub async fn save_album(&self, playlist_id: &str) -> YResult<()> {
        let body = SaveAlbumPayload {
            context: self.get_context(),
            target: TargetContent {
                playlist_id: Some(playlist_id),
                video_id: None,
            },
            status: "LIKE",
        };

        let response = self
            .post(ytm_endpoint!("like/like"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?;

        response.error_for_status()?;
        Ok(())
    }

    pub async fn unsave_cus_playlist(&self, playlist_id: &str) -> YResult<()> {
        let body = PlaylistIdPayload {
            context: self.get_context(),
            playlist_id,
        };
        let response = self
            .post(ytm_endpoint!("playlist/delete"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?;

        response.error_for_status()?;
        Ok(())
    }

    pub async fn unsave_album(&self, playlist_id: &str) -> YResult<()> {
        let body = TargetPayload {
            context: self.get_context(),
            target: TargetContent {
                playlist_id: Some(playlist_id),
                video_id: None,
            },
        };

        let response = self
            .post(ytm_endpoint!("like/removelike"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?;

        response.error_for_status()?;
        Ok(())
    }

    pub async fn save_to_playlist(&self, song: &Song, playlist_id: &str) -> YResult<()> {
        let video_id = &song.video_id;
        let actions = vec![ActionsContent {
            action: "ACTION_ADD_VIDEO",
            added_video_id: Some(video_id),
            dedupe_option: Some("DEDUPE_OPTION_CHECK"),
            removed_video_id: None,
            set_video_id: None,
        }];
        let body = SaveOrUnsaveListPayload {
            context: self.get_context(),
            actions,
            playlist_id,
        };
        let response = self
            .post(ytm_endpoint!("browse/edit_playlist"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?
            .error_for_status()?;
        let text = response.text().await?;
        if text.contains("STATUS_SUCCEEDED") {
            Ok(())
        } else {
            Err(YError::ApiActionFailed("Save to playlist"))
        }
    }

    pub async fn unsave_to_playlist(&self, song: &Song, playlist_id: &str) -> YResult<()> {
        let video_id = &song.video_id;
        let set_video_id = &song.set_video_id;
        let actions = vec![ActionsContent {
            action: "ACTION_REMOVE_VIDEO",
            added_video_id: None,
            dedupe_option: None,
            removed_video_id: Some(video_id),
            set_video_id: Some(set_video_id),
        }];

        let body = SaveOrUnsaveListPayload {
            context: self.get_context(),
            actions,
            playlist_id,
        };
        let response = self
            .post(ytm_endpoint!("browse/edit_playlist"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?
            .error_for_status()?;
        let text = response.text().await?;

        if text.contains("STATUS_SUCCEEDED") {
            Ok(())
        } else {
            Err(YError::ApiActionFailed("Unsave to playlist"))
        }
    }

    pub async fn unlike_song(&self, song: &Song) -> YResult<()> {
        let video_id = &song.video_id;
        let body = TargetPayload {
            context: self.get_context(),
            target: TargetContent {
                video_id: Some(video_id),
                playlist_id: None,
            },
        };
        let response = self
            .post(ytm_endpoint!("like/removelike"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?;

        response.error_for_status()?;
        Ok(())
    }

    pub async fn like_song(&self, song: &Song) -> YResult<()> {
        let video_id = &song.video_id;

        let body = TargetPayload {
            context: self.get_context(),
            target: TargetContent {
                video_id: Some(video_id),
                playlist_id: None,
            },
        };
        let response = self
            .post(ytm_endpoint!("like/like"))
            .headers(self.get_api_headers(self.auth_user))
            .json(&body)
            .send()
            .await?;

        response.error_for_status()?;
        Ok(())
    }
}
async fn build_client_fields(jar: Jar) -> YResult<(Client, String, String)> {
    let http = Client::builder()
        .cookie_provider(Arc::new(jar))
        .user_agent(USER_AGENT)
        .build()?;

    let response_text = http.get(YTM_URL).send().await?.text().await?;
    let innertube_api_key = extract_between(&response_text, "INNERTUBE_API_KEY\":\"", "\"")
        .ok_or_else(|| YError::InvalidResponse("Innertube API key".to_string()))?;

    let client_version = extract_between(&response_text, "INNERTUBE_CLIENT_VERSION\":\"", "\"")
        .ok_or_else(|| YError::InvalidResponse("Innertube client version".to_string()))?;
    Ok((http, innertube_api_key, client_version))
}

fn extract_between(source: &str, start: &str, end: &str) -> Option<String> {
    source.find(start).and_then(|start_idx| {
        let start_pos = start_idx + start.len();
        source[start_pos..]
            .find(end)
            .map(|end_idx| source[start_pos..start_pos + end_idx].to_string())
    })
}
