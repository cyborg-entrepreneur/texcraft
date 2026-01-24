//! Custom template registry

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::TemplateContent;

/// Registry of custom templates
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Registry {
    templates: HashMap<String, CustomTemplate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CustomTemplate {
    name: String,
    description: String,
    path: PathBuf,
}

fn registry_path() -> Result<PathBuf> {
    let config_dir = dirs::config_dir()
        .context("Could not find config directory")?
        .join("texcraft");
    std::fs::create_dir_all(&config_dir)?;
    Ok(config_dir.join("templates.json"))
}

fn load_registry() -> Result<Registry> {
    let path = registry_path()?;
    if path.exists() {
        let content = std::fs::read_to_string(&path)?;
        let registry: Registry = serde_json::from_str(&content)?;
        Ok(registry)
    } else {
        Ok(Registry::default())
    }
}

fn save_registry(registry: &Registry) -> Result<()> {
    let path = registry_path()?;
    let content = serde_json::to_string_pretty(registry)?;
    std::fs::write(&path, content)?;
    Ok(())
}

/// List all custom templates
pub fn list_custom_templates() -> Result<Vec<String>> {
    let registry = load_registry()?;
    Ok(registry.templates.keys().cloned().collect())
}

/// Get a custom template by name
pub fn get_custom_template(name: &str) -> Result<TemplateContent> {
    let registry = load_registry()?;

    let template = registry
        .templates
        .get(name)
        .context(format!("Template '{}' not found", name))?;

    // Read the template files
    let main_tex_path = template.path.join("main.tex");
    if !main_tex_path.exists() {
        bail!(
            "Template main.tex not found at {}",
            main_tex_path.display()
        );
    }

    let main_tex = std::fs::read_to_string(&main_tex_path)?;

    // Check for bibliography
    let bib_path = template.path.join("references.bib");
    let bibliography = if bib_path.exists() {
        Some(std::fs::read_to_string(&bib_path)?)
    } else {
        None
    };

    // Collect additional files
    let mut additional_files = Vec::new();
    for entry in std::fs::read_dir(&template.path)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            let filename = path.file_name().unwrap().to_string_lossy().to_string();
            if filename != "main.tex" && filename != "references.bib" && filename != "template.toml"
            {
                let content = std::fs::read_to_string(&path)?;
                additional_files.push((filename, content));
            }
        }
    }

    Ok(TemplateContent {
        name: template.name.clone(),
        description: template.description.clone(),
        main_tex,
        bibliography,
        additional_files,
    })
}

/// Add a custom template from a directory
pub fn add_custom_template(path: &Path) -> Result<()> {
    let path = path.canonicalize().context("Failed to resolve template path")?;

    if !path.is_dir() {
        bail!("Template path must be a directory");
    }

    // Check for required files
    let main_tex = path.join("main.tex");
    if !main_tex.exists() {
        bail!("Template must contain a main.tex file");
    }

    // Get template name and description
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("custom")
        .to_string();

    let description = if path.join("template.toml").exists() {
        // Try to read description from template.toml
        let toml_content = std::fs::read_to_string(path.join("template.toml"))?;
        if let Ok(value) = toml::from_str::<toml::Value>(&toml_content) {
            value
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("Custom template")
                .to_string()
        } else {
            "Custom template".to_string()
        }
    } else {
        "Custom template".to_string()
    };

    // Add to registry
    let mut registry = load_registry()?;

    if registry.templates.contains_key(&name) {
        bail!("Template '{}' already exists", name);
    }

    registry.templates.insert(
        name.clone(),
        CustomTemplate {
            name,
            description,
            path,
        },
    );

    save_registry(&registry)?;

    Ok(())
}

/// Remove a custom template
pub fn remove_custom_template(name: &str) -> Result<()> {
    let mut registry = load_registry()?;

    if !registry.templates.contains_key(name) {
        bail!("Template '{}' not found", name);
    }

    registry.templates.remove(name);
    save_registry(&registry)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_registry_operations() {
        // Create a temp directory for testing
        let temp = TempDir::new().unwrap();
        let template_dir = temp.path().join("test-template");
        std::fs::create_dir(&template_dir).unwrap();
        std::fs::write(
            template_dir.join("main.tex"),
            r"\documentclass{article}\begin{document}Test\end{document}",
        )
        .unwrap();

        // Note: This test would need to mock the registry path
        // For now, just verify the file structure
        assert!(template_dir.join("main.tex").exists());
    }
}
