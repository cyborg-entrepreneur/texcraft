//! LaTeX validator module - Linting and validation

pub mod diagnostics;
pub mod rules;
pub mod suggestions;

pub use diagnostics::{Diagnostic, Severity, ValidationResult};

use anyhow::Result;
use std::path::Path;

use crate::cli::config::ValidationConfig;
use crate::parser::analysis::DocumentInfo;

/// Validate a LaTeX document
pub fn validate(content: &str, file: &Path, config: &ValidationConfig) -> Result<ValidationResult> {
    if !config.enabled {
        return Ok(ValidationResult::default());
    }

    let info = DocumentInfo::analyze(content);
    let mut diagnostics = Vec::new();

    // Determine which rules to run
    let all_rules = config.rules.contains(&"all".to_string());

    // Run validation rules
    if all_rules || config.rules.contains(&"syntax".to_string()) {
        diagnostics.extend(rules::check_syntax(content));
    }

    if all_rules || config.rules.contains(&"refs".to_string()) {
        diagnostics.extend(rules::check_references(content, &info));
    }

    if all_rules || config.rules.contains(&"citations".to_string()) {
        let tex_dir = file.parent();
        diagnostics.extend(rules::check_citations(content, &info, tex_dir));
    }

    if all_rules || config.rules.contains(&"environments".to_string()) {
        diagnostics.extend(rules::check_environments(content));
    }

    if all_rules || config.rules.contains(&"packages".to_string()) {
        diagnostics.extend(rules::check_packages(content, &info));
    }

    if all_rules || config.rules.contains(&"style".to_string()) {
        diagnostics.extend(rules::check_style(content));
    }

    // Sort diagnostics by line number
    diagnostics.sort_by_key(|d| (d.line, d.column));

    Ok(ValidationResult {
        file: file.to_path_buf(),
        diagnostics,
    })
}
