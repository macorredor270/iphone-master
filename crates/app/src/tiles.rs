//! OpenStreetMap tiles, kept on disk.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use tokio::sync::Semaphore;

pub type Tile = (i32, i32, i32);

const MAX_ZOOM: i32 = 19;

#[derive(Clone)]
pub struct Tiles {
    http: reqwest::Client,
    pending: Arc<Mutex<HashSet<Tile>>>,
    slots: Arc<Semaphore>,
}

impl Default for Tiles {
    fn default() -> Self {
        // The tile servers ask for an identifiable client. It carries no user or device data.
        let http = reqwest::Client::builder()
            .user_agent("linux-qt-tile-viewer/1.0")
            .timeout(std::time::Duration::from_secs(20))
            .build()
            .unwrap_or_default();
        Self {
            http,
            pending: Arc::default(),
            slots: Arc::new(Semaphore::new(4)),
        }
    }
}

fn is_valid((z, x, y): Tile) -> bool {
    (0..=MAX_ZOOM).contains(&z) && (0..1 << z).contains(&x) && (0..1 << z).contains(&y)
}

impl Tiles {
    fn path((z, x, y): Tile) -> PathBuf {
        ios_icloud::cache_dir().join(format!("tiles/{z}/{x}/{y}.png"))
    }

    // shortcut: cached tiles never expire, refetch by age if outdated maps become a problem.
    pub fn cached(&self, tile: Tile) -> Option<PathBuf> {
        Some(Self::path(tile)).filter(|path| is_valid(tile) && path.exists())
    }

    /// Downloads the tile. `Ok(false)` if it is already on its way or does not exist.
    pub async fn fetch(&self, tile: Tile) -> Result<bool, String> {
        if !is_valid(tile) || !self.pending.lock().unwrap().insert(tile) {
            return Ok(false);
        }
        let result = self.download(tile).await;
        self.pending.lock().unwrap().remove(&tile);
        result.map(|()| true)
    }

    async fn download(&self, tile: Tile) -> Result<(), String> {
        let _slot = self.slots.acquire().await.map_err(|e| e.to_string())?;
        let (z, x, y) = tile;
        let url = format!("https://tile.openstreetmap.org/{z}/{x}/{y}.png");
        let bytes = async {
            let response = self.http.get(url).send().await?.error_for_status()?;
            response.bytes().await
        }
        .await
        .map_err(|e| e.without_url().to_string())?;
        let path = Self::path(tile);
        let partial = path.with_extension("part");
        let save = async {
            tokio::fs::create_dir_all(path.parent().unwrap_or(&path)).await?;
            tokio::fs::write(&partial, &bytes).await?;
            tokio::fs::rename(&partial, &path).await
        };
        save.await.map_err(|e: std::io::Error| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_tiles_that_exist_are_requested() {
        assert!(is_valid((0, 0, 0)));
        assert!(is_valid((19, (1 << 19) - 1, 0)));
        assert!(!is_valid((2, 4, 0)));
        assert!(!is_valid((2, 0, -1)));
        assert!(!is_valid((20, 0, 0)));
    }
}
