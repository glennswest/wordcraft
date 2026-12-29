//! Installed language data as a packs [`Backend`](super::Backend).

use std::path::PathBuf;

use super::{Cancel, Pack};

/// Language data installed by the distribution, shared by all users.
const SYSTEM_PACKS: &str = "/usr/share/wordcraft/language-packs";

pub(super) struct FontStoreBackend {
    packs_dir: PathBuf,
}

impl FontStoreBackend {
    pub(super) fn new(_user: bool) -> Option<Self> {
        Some(Self { packs_dir: PathBuf::from(SYSTEM_PACKS) })
    }

    /// A store in `dir`.
    pub(super) fn in_dir(dir: PathBuf, _user: bool) -> Self {
        Self { packs_dir: dir.join("language-packs") }
    }
}

/// This package downloads nothing: installed packs are read and none is offered.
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
        Err(format!("the {locale} language pack is managed by the package manager"))
    }

    fn packs_dir(&self) -> Option<PathBuf> {
        Some(self.packs_dir.clone())
    }
}
