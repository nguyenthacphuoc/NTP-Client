use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

const DEFAULT_CATALOG: &str = include_str!("../../../config/shop_catalog.json");
pub const EQUIPPED_FILE: &str = "shop_equipped.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ShopCategory {
    Cape,
    Wings,
    Hat,
    Badge,
    Theme,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ShopItem {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: ShopCategory,
    pub price: u32,
    pub free: bool,
    pub unlocked: bool,
    pub asset: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ShopCatalog {
    pub items: Vec<ShopItem>,
}

impl ShopCatalog {
    pub fn load(path: &Path) -> Result<Self> {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                DEFAULT_CATALOG.as_bytes().to_vec()
            }
            Err(err) => {
                return Err(err).with_context(|| format!("Could not read {}", path.display()));
            }
        };
        let catalog: Self = serde_json::from_slice(&bytes)
            .with_context(|| format!("Invalid shop catalog at {}", path.display()))?;
        catalog.validate()?;
        Ok(catalog)
    }

    fn validate(&self) -> Result<()> {
        let mut ids = std::collections::HashSet::new();
        for item in &self.items {
            if item.id.trim().is_empty() || !ids.insert(&item.id) {
                bail!("shop item IDs must be non-empty and unique");
            }
            if item.price != 0 || !item.free || !item.unlocked {
                bail!("shop items must be free and unlocked (price: 0)");
            }
            if !valid_asset_reference(&item.asset) {
                bail!("shop item assets must be placeholders or safe local file paths");
            }
        }
        Ok(())
    }
}

fn valid_asset_reference(asset: &str) -> bool {
    if let Some(reference) = asset.strip_prefix("placeholder:") {
        return !reference.trim().is_empty();
    }
    if asset.trim().is_empty()
        || asset.contains("://")
        || Path::new(asset).is_absolute()
        || Path::new(asset).components().any(|part| {
            matches!(
                part,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return false;
    }
    true
}

pub fn load_equipped(path: &Path) -> Result<BTreeMap<ShopCategory, String>> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .with_context(|| format!("Invalid equipped shop items at {}", path.display())),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(err) => Err(err).with_context(|| format!("Could not read {}", path.display())),
    }
}

pub fn save_equipped(path: &Path, equipped: &BTreeMap<ShopCategory, String>) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Could not create {}", parent.display()))?;
    }
    let bytes = serde_json::to_vec_pretty(equipped)?;
    fs::write(path, bytes).with_context(|| format!("Could not write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_dir() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "ntp-shop-catalog-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4()
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn loads_catalog_json_and_rejects_paid_items() {
        let directory = test_dir();
        let path = directory.join("shop_catalog.json");
        fs::write(
            &path,
            r#"{"items":[{"id":"cape","name":"Cape","description":"A vector","category":"cape","price":0,"free":true,"unlocked":true,"asset":"placeholder:vector/cape"}]}"#,
        )
        .unwrap();
        let catalog = ShopCatalog::load(&path).unwrap();
        assert_eq!(catalog.items.len(), 1);
        assert_eq!(catalog.items[0].category, ShopCategory::Cape);

        fs::write(
            &path,
            r#"{"items":[{"id":"paid","name":"Paid","description":"","category":"cape","price":1,"free":false,"unlocked":false,"asset":"placeholder:vector/cape"}]}"#,
        )
        .unwrap();
        assert!(ShopCatalog::load(&path).is_err());

        fs::write(
            &path,
            r#"{"items":[{"id":"local","name":"Local cape","description":"","category":"cape","price":0,"free":true,"unlocked":true,"asset":"shop_assets/cape.png"}]}"#,
        )
        .unwrap();
        assert!(ShopCatalog::load(&path).is_ok());

        fs::write(
            &path,
            r#"{"items":[{"id":"remote","name":"Remote cape","description":"","category":"cape","price":0,"free":true,"unlocked":true,"asset":"https://example.com/cape.png"}]}"#,
        )
        .unwrap();
        assert!(ShopCatalog::load(&path).is_err());

        fs::write(
            &path,
            r#"{"items":[{"id":"traversal","name":"External cape","description":"","category":"cape","price":0,"free":true,"unlocked":true,"asset":"../cape.png"}]}"#,
        )
        .unwrap();
        assert!(ShopCatalog::load(&path).is_err());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn falls_back_to_embedded_catalog_when_file_is_missing() {
        let directory = test_dir();
        let catalog = ShopCatalog::load(&directory.join("missing.json")).unwrap();
        assert!(!catalog.items.is_empty());
        assert!(
            catalog
                .items
                .iter()
                .all(|item| item.price == 0 && item.free && item.unlocked)
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn saves_and_reads_equipped_items() {
        let directory = test_dir();
        let path = directory.join(EQUIPPED_FILE);
        let equipped = BTreeMap::from([(ShopCategory::Cape, "ntp-cape-wave".to_string())]);

        save_equipped(&path, &equipped).unwrap();

        assert_eq!(load_equipped(&path).unwrap(), equipped);
        fs::remove_dir_all(directory).unwrap();
    }
}
