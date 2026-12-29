//! The font store as the packs [`Backend`](super::Backend): its folder, and the packs installed there
//! (craft-libs `craft-font-store`, kind `language-pack`).

use std::path::PathBuf;

use craft_font_catalog::FontEnv;
use craft_font_store::FontStore;

use super::{Cancel, Pack};

pub(super) struct FontStoreBackend {
    store: FontStore,
}

impl FontStoreBackend {
    pub(super) fn new(user: bool) -> Option<Self> {
        let env = FontEnv::from_process();
        let store = if user { FontStore::for_user(&env)? } else { FontStore::for_agent(&env)? };
        Some(Self { store })
    }

    /// A store in `dir`.
    pub(super) fn in_dir(dir: PathBuf, user: bool) -> Self {
        let caller = if user { craft_font_store::Caller::User } else { craft_font_store::Caller::Agent };
        Self { store: FontStore::new(dir, caller) }
    }
}

/// This package downloads nothing (its `ureq` has no HTTP client): installed packs are read and
/// removed, and none is offered.
const NO_DOWNLOADS: &str = "this package of WordCraft downloads nothing";

impl super::Backend for FontStoreBackend {
    fn index(&self) -> Result<Vec<Pack>, String> {
        Ok(Vec::new())
    }

    fn fetch_index(&self, _: &Cancel) -> Result<Vec<Pack>, String> {
        Err(NO_DOWNLOADS.into())
    }

    fn can_download(&self) -> bool {
        false
    }

    fn network_on(&self) -> bool {
        false
    }

    fn enable_network(&self) -> Result<(), String> {
        Err(NO_DOWNLOADS.into())
    }

    fn install(&self, _: &Pack, _: &Cancel, _: &mut dyn FnMut(u64, u64)) -> Result<(), String> {
        Err(NO_DOWNLOADS.into())
    }

    fn remove(&self, locale: &str) -> Result<(), String> {
        self.store.remove_language_pack(locale).map_err(|e| e.to_string())
    }

    fn packs_dir(&self) -> Option<PathBuf> {
        Some(self.store.language_packs_dir())
    }
}
