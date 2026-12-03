//! Small synchronous asset registry for headless and prototype backends.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Default)]
pub struct AssetManager {
    assets: HashMap<String, Asset>,
}

impl AssetManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, name: impl Into<String>, bytes: Vec<u8>) -> Option<Asset> {
        let name = normalize_name(&name.into());
        self.assets.insert(name.clone(), Asset { name, bytes })
    }

    pub fn load_file(
        &mut self,
        root: impl AsRef<Path>,
        name: impl AsRef<Path>,
    ) -> std::io::Result<&Asset> {
        let relative = normalize_path(name.as_ref())?;
        let bytes = fs::read(root.as_ref().join(&relative))?;
        let key = relative.to_string_lossy().replace('\\', "/");
        self.insert(key.clone(), bytes);
        Ok(self.assets.get(&key).expect("asset was just inserted"))
    }

    pub fn get(&self, name: &str) -> Option<&Asset> {
        self.assets.get(&normalize_name(name))
    }

    pub fn remove(&mut self, name: &str) -> Option<Asset> {
        self.assets.remove(&normalize_name(name))
    }

    pub fn len(&self) -> usize {
        self.assets.len()
    }
    pub fn is_empty(&self) -> bool {
        self.assets.is_empty()
    }
}

fn normalize_name(name: &str) -> String {
    name.replace('\\', "/")
}

fn normalize_path(path: &Path) -> std::io::Result<PathBuf> {
    if path.is_absolute()
        || path.components().any(|part| {
            matches!(
                part,
                std::path::Component::ParentDir
                    | std::path::Component::RootDir
                    | std::path::Component::Prefix(_)
            )
        })
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "asset path must stay inside its root",
        ));
    }
    Ok(path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_and_replaces_assets_by_name() {
        let mut assets = AssetManager::new();
        assert!(assets.insert("sprites\\unit.bin", vec![1]).is_none());
        assert_eq!(assets.get("sprites/unit.bin").unwrap().bytes, vec![1]);
        assert_eq!(
            assets.insert("sprites/unit.bin", vec![2]).unwrap().bytes,
            vec![1]
        );
        assert_eq!(assets.len(), 1);
    }

    #[test]
    fn rejects_asset_paths_outside_root() {
        assert!(normalize_path(Path::new("../secret")).is_err());
        assert!(normalize_path(Path::new("/etc/passwd")).is_err());
    }
}
