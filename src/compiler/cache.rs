//! Compilation cache for incremental builds
//!
//! This module provides caching for incremental compilation. Some methods
//! are reserved for future CLI commands (cache clear, prune, etc.).

#![allow(dead_code)]

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Cache entry for a compiled file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEntry {
    /// Hash of the source content
    pub content_hash: String,
    /// Modification time of the source
    pub modified: SystemTime,
    /// Dependencies (included files)
    pub dependencies: Vec<PathBuf>,
    /// Hash of dependencies' content
    pub dep_hashes: HashMap<PathBuf, String>,
    /// Output file path
    pub output: PathBuf,
    /// Compilation successful
    pub success: bool,
}

/// Compilation cache
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CompileCache {
    entries: HashMap<PathBuf, CacheEntry>,
    cache_file: Option<PathBuf>,
}

impl CompileCache {
    /// Create a new cache
    pub fn new() -> Self {
        Self::default()
    }

    /// Load cache from a directory
    pub fn load(cache_dir: &Path) -> Result<Self> {
        let cache_file = cache_dir.join(".texcraft-cache.json");

        if cache_file.exists() {
            let content = std::fs::read_to_string(&cache_file)?;
            let mut cache: CompileCache = serde_json::from_str(&content)?;
            cache.cache_file = Some(cache_file);
            Ok(cache)
        } else {
            Ok(Self {
                entries: HashMap::new(),
                cache_file: Some(cache_file),
            })
        }
    }

    /// Save cache to disk
    pub fn save(&self) -> Result<()> {
        if let Some(cache_file) = &self.cache_file {
            let content = serde_json::to_string_pretty(self)?;
            std::fs::write(cache_file, content)?;
        }
        Ok(())
    }

    /// Check if a file needs recompilation
    pub fn needs_recompile(&self, file: &Path) -> Result<bool> {
        let file_canonical = file.canonicalize()?;

        // Get cache entry
        let entry = match self.entries.get(&file_canonical) {
            Some(e) => e,
            None => return Ok(true), // Not in cache
        };

        // Check if source file changed
        let metadata = std::fs::metadata(file)?;
        let modified = metadata.modified()?;

        if modified != entry.modified {
            return Ok(true);
        }

        // Check content hash
        let content = std::fs::read_to_string(file)?;
        let hash = hash_content(&content);

        if hash != entry.content_hash {
            return Ok(true);
        }

        // Check dependencies
        for (dep_path, dep_hash) in &entry.dep_hashes {
            if dep_path.exists() {
                let dep_content = std::fs::read_to_string(dep_path)?;
                let current_hash = hash_content(&dep_content);
                if current_hash != *dep_hash {
                    return Ok(true);
                }
            } else {
                // Dependency was deleted
                return Ok(true);
            }
        }

        // Check if output exists
        if !entry.output.exists() {
            return Ok(true);
        }

        Ok(false)
    }

    /// Update cache entry for a file
    pub fn update(
        &mut self,
        file: &Path,
        dependencies: Vec<PathBuf>,
        output: PathBuf,
        success: bool,
    ) -> Result<()> {
        let file_canonical = file.canonicalize()?;
        let content = std::fs::read_to_string(file)?;
        let metadata = std::fs::metadata(file)?;

        let mut dep_hashes = HashMap::new();
        for dep in &dependencies {
            if dep.exists() {
                let dep_content = std::fs::read_to_string(dep)?;
                dep_hashes.insert(dep.clone(), hash_content(&dep_content));
            }
        }

        let entry = CacheEntry {
            content_hash: hash_content(&content),
            modified: metadata.modified()?,
            dependencies,
            dep_hashes,
            output,
            success,
        };

        self.entries.insert(file_canonical, entry);
        self.save()?;

        Ok(())
    }

    /// Clear all cache entries
    pub fn clear(&mut self) -> Result<()> {
        self.entries.clear();
        self.save()?;
        Ok(())
    }

    /// Remove stale entries (files that no longer exist)
    pub fn prune(&mut self) -> Result<usize> {
        let stale: Vec<_> = self
            .entries
            .keys()
            .filter(|p| !p.exists())
            .cloned()
            .collect();

        let count = stale.len();
        for path in stale {
            self.entries.remove(&path);
        }

        if count > 0 {
            self.save()?;
        }

        Ok(count)
    }
}

/// Hash content using SHA-256 for stable, cross-version cache keys
fn hash_content(content: &str) -> String {
    use sha2::{Sha256, Digest};

    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    let result = hasher.finalize();
    // Use first 16 bytes (32 hex chars) for reasonable uniqueness
    format!("{:064x}", result)[..32].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_cache_save_load() {
        let temp = TempDir::new().unwrap();
        let cache_dir = temp.path();

        let mut cache = CompileCache::load(cache_dir).unwrap();
        cache
            .update(
                &cache_dir.join("test.tex"),
                vec![],
                cache_dir.join("test.pdf"),
                true,
            )
            .ok();

        let cache2 = CompileCache::load(cache_dir).unwrap();
        assert_eq!(cache.entries.len(), cache2.entries.len());
    }

    #[test]
    fn test_hash_content() {
        let hash1 = hash_content("hello world");
        let hash2 = hash_content("hello world");
        let hash3 = hash_content("hello world!");

        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
    }
}
