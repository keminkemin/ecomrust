use std::{
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("format gambar tidak didukung")]
    InvalidType,
    #[error("ukuran gambar melebihi batas")]
    TooLarge,
    #[error("penyimpanan gagal")]
    Io(#[from] std::io::Error),
}

#[derive(Clone)]
pub struct LocalImageStorage {
    root: PathBuf,
    max_bytes: usize,
}
impl LocalImageStorage {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            max_bytes: 5 * 1024 * 1024,
        }
    }
    pub async fn store(&self, content_type: &str, bytes: &[u8]) -> Result<String, StorageError> {
        if bytes.len() > self.max_bytes {
            return Err(StorageError::TooLarge);
        }
        let extension = match (content_type, bytes) {
            ("image/jpeg", [0xff, 0xd8, 0xff, ..]) => "jpg",
            ("image/png", [0x89, b'P', b'N', b'G', ..]) => "png",
            ("image/webp", data)
                if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" =>
            {
                "webp"
            }
            _ => return Err(StorageError::InvalidType),
        };
        let id = format!(
            "{}-{}.{extension}",
            Uuid::new_v4(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        );
        tokio::fs::create_dir_all(&self.root).await?;
        let path = self.root.join(&id);
        if !path.starts_with(Path::new(&self.root)) {
            return Err(StorageError::InvalidType);
        }
        tokio::fs::write(path, bytes).await?;
        Ok(id)
    }
    pub async fn delete(&self, object_key: &str) -> Result<(), StorageError> {
        if object_key.contains('/') || object_key.contains('\\') || object_key.contains("..") {
            return Err(StorageError::InvalidType);
        }
        tokio::fs::remove_file(self.root.join(object_key))
            .await
            .map_err(StorageError::Io)
    }
}
