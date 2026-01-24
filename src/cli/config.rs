//! Configuration file handling for texcraft projects

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Project configuration loaded from texcraft.toml
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub project: ProjectConfig,
    #[serde(default)]
    pub build: BuildConfig,
    #[serde(default)]
    pub preview: PreviewConfig,
    #[serde(default)]
    pub validation: ValidationConfig,
    #[serde(default)]
    pub bibliography: BibliographyConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    /// Project name
    #[serde(default)]
    pub name: String,
    /// Main .tex file
    #[serde(default = "default_main")]
    pub main: String,
    /// LaTeX engine (auto, pdflatex, xelatex, lualatex)
    #[serde(default = "default_engine")]
    pub engine: String,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            main: default_main(),
            engine: default_engine(),
        }
    }
}

fn default_main() -> String {
    "main.tex".to_string()
}

fn default_engine() -> String {
    "auto".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildConfig {
    /// Output directory for compiled files
    #[serde(default = "default_output_dir")]
    pub output_dir: String,
    /// Clean auxiliary files after successful build
    #[serde(default)]
    pub clean_aux: bool,
    /// Enable shell escape (for minted, etc.)
    #[serde(default)]
    pub shell_escape: bool,
    /// Additional arguments to pass to the LaTeX engine
    #[serde(default)]
    pub extra_args: Vec<String>,
    /// Compilation timeout in seconds (0 = no timeout)
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
}

impl Default for BuildConfig {
    fn default() -> Self {
        Self {
            output_dir: default_output_dir(),
            clean_aux: false,
            shell_escape: false,
            extra_args: Vec::new(),
            timeout_secs: default_timeout(),
        }
    }
}

fn default_timeout() -> u64 {
    300 // 5 minutes
}

fn default_output_dir() -> String {
    "build".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewConfig {
    /// Port for the preview server
    #[serde(default = "default_port")]
    pub port: u16,
    /// Automatically open browser on watch
    #[serde(default = "default_true")]
    pub open_browser: bool,
    /// Debounce delay in milliseconds
    #[serde(default = "default_debounce")]
    pub debounce_ms: u64,
}

impl Default for PreviewConfig {
    fn default() -> Self {
        Self {
            port: default_port(),
            open_browser: true,
            debounce_ms: default_debounce(),
        }
    }
}

fn default_port() -> u16 {
    3000
}

fn default_true() -> bool {
    true
}

fn default_debounce() -> u64 {
    300
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationConfig {
    /// Enable validation
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Validation rules to apply ("all" or specific rule names)
    #[serde(default = "default_rules")]
    pub rules: Vec<String>,
    /// Treat warnings as errors
    #[serde(default)]
    pub strict: bool,
}

impl Default for ValidationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            rules: default_rules(),
            strict: false,
        }
    }
}

fn default_rules() -> Vec<String> {
    vec!["all".to_string()]
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BibliographyConfig {
    /// Bibliography files
    #[serde(default)]
    pub files: Vec<String>,
    /// Bibliography style
    #[serde(default)]
    pub style: String,
}

impl Config {
    /// Load configuration from a file
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;
        let config: Config = toml::from_str(&content)
            .with_context(|| format!("Failed to parse config file: {}", path.display()))?;
        Ok(config)
    }

    /// Find and load configuration from the current directory or parents
    pub fn find_and_load() -> Result<Option<(Self, PathBuf)>> {
        let current_dir = std::env::current_dir()?;
        let mut dir = current_dir.as_path();

        loop {
            let config_path = dir.join("texcraft.toml");
            if config_path.exists() {
                let config = Self::load(&config_path)?;
                return Ok(Some((config, dir.to_path_buf())));
            }

            match dir.parent() {
                Some(parent) => dir = parent,
                None => break,
            }
        }

        Ok(None)
    }

    /// Save configuration to a file
    pub fn save(&self, path: &Path) -> Result<()> {
        let content = toml::to_string_pretty(self)
            .context("Failed to serialize configuration")?;
        std::fs::write(path, content)
            .with_context(|| format!("Failed to write config file: {}", path.display()))?;
        Ok(())
    }

    /// Get the main file path relative to the config file location
    pub fn main_file(&self, project_root: &Path) -> PathBuf {
        project_root.join(&self.project.main)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.project.main, "main.tex");
        assert_eq!(config.project.engine, "auto");
        assert_eq!(config.preview.port, 3000);
    }

    #[test]
    fn test_parse_config() {
        let toml = r#"
            [project]
            name = "test"
            main = "paper.tex"
            engine = "xelatex"

            [build]
            output_dir = "out"
            clean_aux = true

            [preview]
            port = 8080
        "#;

        let config: Config = toml::from_str(toml).unwrap();
        assert_eq!(config.project.name, "test");
        assert_eq!(config.project.main, "paper.tex");
        assert_eq!(config.project.engine, "xelatex");
        assert_eq!(config.build.output_dir, "out");
        assert!(config.build.clean_aux);
        assert_eq!(config.preview.port, 8080);
    }
}
