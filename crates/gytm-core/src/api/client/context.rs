use crate::cookies::{Account, Browser, BrowserProfile, GeckoContainer};

#[derive(Debug, Clone)]
pub struct ClientContext {
    pub browser: Browser,
    pub profile: BrowserProfile,
    pub gecko_container: Option<GeckoContainer>,
    pub account: Option<Account>,
}
