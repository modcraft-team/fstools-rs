use std::{fs, path::PathBuf};

use fstools_formats::bhd::BhdKey;

pub trait ArchiveKeyProvider {
    fn get_key(&self, name: &str) -> Result<BhdKey, std::io::Error>;
}

pub struct FileKeyProvider {
    key_dir: PathBuf,
}

impl FileKeyProvider {
    pub fn new<P: Into<PathBuf>>(path: P) -> Self {
        Self {
            key_dir: path.into(),
        }
    }
}

impl ArchiveKeyProvider for FileKeyProvider {
    fn get_key(&self, name: &str) -> Result<BhdKey, std::io::Error> {
        let path = self.key_dir.join(name).with_extension("pem");

        fs::read_to_string(&path)
            .and_then(|pem| BhdKey::from_pem(&pem).map_err(std::io::Error::other))
            .map_err(|e| std::io::Error::new(e.kind(), format!("{}: {e}", path.display())))
    }
}
