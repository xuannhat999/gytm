use gytm_core::Song;
use gytm_core::api::ClientContext;
use gytm_core::cookies::{Account, Browser, BrowserProfile, GeckoContainer};
use gytm_core::error::{YError, YResult, log_to_file};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{fs, path::PathBuf};

pub trait Persist: Sized + Default + Serialize + DeserializeOwned {
    const FILE_NAME: &'static str;

    fn get_path() -> YResult<PathBuf> {
        dirs::state_dir()
            .map(|p| p.join("gytm").join(Self::FILE_NAME))
            .ok_or(YError::InvalidPath("STATE_DIR".to_string()))
    }

    fn load() -> YResult<Self> {
        let path = Self::get_path()?;
        if path.exists() && path.is_file() {
            let content = fs::read_to_string(&path)?;
            match serde_json::from_str(&content) {
                Ok(state) => return Ok(state),
                Err(e) => log_to_file(&e),
            }
        }
        Self::create()
    }

    fn create() -> YResult<Self> {
        let path = Self::get_path()?;
        fs::create_dir_all(
            path.parent()
                .ok_or(YError::InvalidPath("STATE_DIR".to_string()))?,
        )?;
        let def = Self::default();
        fs::write(&path, serde_json::to_string(&def)?)?;
        Ok(def)
    }

    fn save(&self) -> YResult<()> {
        let path = Self::get_path()?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }

        let tmp_path = path.with_extension("json.tmp");
        {
            let f = fs::File::create(&tmp_path)?;
            let writer = std::io::BufWriter::new(f);
            serde_json::to_writer(writer, self)?;
        }
        fs::rename(&tmp_path, &path)?;
        Ok(())
    }

    fn delete() -> YResult<()> {
        let path = Self::get_path()?;
        fs::remove_file(path)?;
        Ok(())
    }
}

#[derive(Default, PartialEq, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub enum PlayMode {
    #[default]
    DefaultMode,
    ShuffleMode,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct ClientState {
    pub browser: Option<Browser>,
    pub profile: Option<BrowserProfile>,
    pub gecko_container: Option<GeckoContainer>,
    pub account: Option<Account>,
}

impl Persist for ClientState {
    const FILE_NAME: &'static str = "client_state.json";
}

impl ClientState {
    pub fn to_context(&self) -> YResult<ClientContext> {
        let browser = self
            .browser
            .ok_or_else(|| YError::MissApiClientContext("Browser".to_string()))?;
        let profile = self
            .profile
            .clone()
            .ok_or_else(|| YError::MissApiClientContext("Profile".to_string()))?;
        Ok(ClientContext {
            browser,
            profile,
            gecko_container: self.gecko_container.clone(),
            account: self.account.clone(),
        })
    }

    pub fn from_context(context: ClientContext) -> Self {
        Self {
            browser: Some(context.browser),
            profile: Some(context.profile),
            gecko_container: context.gecko_container,
            account: context.account,
        }
    }
}

#[derive(Deserialize, Serialize, Clone)]
pub struct PlayerState {
    pub volume: u8,
    pub play_mode: PlayMode,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            volume: 100,
            play_mode: PlayMode::DefaultMode,
        }
    }
}

impl Persist for PlayerState {
    const FILE_NAME: &'static str = "player_state.json";
}

#[derive(Default, Deserialize, Serialize)]
pub struct QueueState {
    pub playing_playlist_id: Option<String>,
    pub queue: Vec<Song>,
}

impl Persist for QueueState {
    const FILE_NAME: &'static str = "queue_state.json";
}
