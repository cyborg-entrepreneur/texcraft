//! Auto-completion module for editor integration

pub mod citations;
pub mod commands;
pub mod references;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::parser::analysis::DocumentInfo;

/// A completion item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionItem {
    pub label: String,
    pub kind: CompletionKind,
    pub detail: Option<String>,
    pub documentation: Option<String>,
    pub insert_text: Option<String>,
    pub insert_text_format: InsertTextFormat,
}

/// Kind of completion
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum CompletionKind {
    Command,
    Environment,
    Package,
    Citation,
    Reference,
    Label,
    Snippet,
}

/// Format of insert text
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum InsertTextFormat {
    PlainText,
    Snippet,
}

/// Completion context
#[derive(Debug, Clone)]
pub struct CompletionContext {
    /// Current line content
    #[allow(dead_code)]
    pub line: String,
    /// Position in line (0-indexed)
    #[allow(dead_code)]
    pub character: usize,
    /// Trigger character if any
    #[allow(dead_code)]
    pub trigger: Option<char>,
    /// Text before cursor on current line
    pub prefix: String,
}

impl CompletionContext {
    pub fn from_position(content: &str, line: usize, col: usize) -> Self {
        let lines: Vec<&str> = content.lines().collect();
        let current_line = lines.get(line.saturating_sub(1)).unwrap_or(&"").to_string();
        // col is 1-indexed and represents cursor position after that many characters
        // So col=4 means cursor is after 4th character, prefix should be 4 chars
        let col_idx = col.min(current_line.len());
        let prefix = current_line[..col_idx].to_string();

        let trigger = if col_idx > 0 {
            current_line.chars().nth(col_idx - 1)
        } else {
            None
        };

        Self {
            line: current_line,
            character: col_idx,
            trigger,
            prefix,
        }
    }

    /// Check if we're completing a command (after \)
    pub fn is_command_context(&self) -> bool {
        self.prefix
            .rfind('\\')
            .map(|i| !self.prefix[i..].contains('{'))
            .unwrap_or(false)
    }

    /// Get the partial command being typed
    pub fn partial_command(&self) -> Option<&str> {
        if let Some(idx) = self.prefix.rfind('\\') {
            Some(&self.prefix[idx..])
        } else {
            None
        }
    }

    /// Check if we're inside a cite/ref command
    pub fn is_cite_context(&self) -> bool {
        let cite_cmds = [
            "\\cite{",
            "\\citep{",
            "\\citet{",
            "\\parencite{",
            "\\textcite{",
        ];
        cite_cmds
            .iter()
            .any(|cmd| self.prefix.contains(cmd) && !self.prefix.ends_with('}'))
    }

    /// Check if we're inside a ref command
    pub fn is_ref_context(&self) -> bool {
        let ref_cmds = [
            "\\ref{",
            "\\eqref{",
            "\\pageref{",
            "\\autoref{",
            "\\cref{",
            "\\Cref{",
        ];
        ref_cmds
            .iter()
            .any(|cmd| self.prefix.contains(cmd) && !self.prefix.ends_with('}'))
    }

    /// Check if we're inside usepackage
    pub fn is_package_context(&self) -> bool {
        self.prefix.contains("\\usepackage{") && !self.prefix.ends_with('}')
    }

    /// Check if we're inside a begin/end environment
    pub fn is_environment_context(&self) -> bool {
        (self.prefix.contains("\\begin{") || self.prefix.contains("\\end{"))
            && !self.prefix.ends_with('}')
    }
}

/// Get completions at a position
pub fn get_completions(
    content: &str,
    file: &Path,
    line: usize,
    col: usize,
) -> Result<Vec<CompletionItem>> {
    let ctx = CompletionContext::from_position(content, line, col);
    let info = DocumentInfo::analyze(content);
    let mut completions = Vec::new();

    if ctx.is_cite_context() {
        // Citation completions
        completions.extend(citations::get_citation_completions(file, &info)?);
    } else if ctx.is_ref_context() {
        // Reference completions
        completions.extend(references::get_reference_completions(&info));
    } else if ctx.is_package_context() {
        // Package completions
        completions.extend(commands::get_package_completions());
    } else if ctx.is_environment_context() {
        // Environment completions
        completions.extend(commands::get_environment_completions(&info));
    } else if ctx.is_command_context() {
        // Command completions
        let partial = ctx.partial_command().unwrap_or("");
        completions.extend(commands::get_command_completions(partial, &info));
    }

    // Filter by partial input
    if let Some(partial) = ctx.partial_command() {
        let partial_lower = partial.to_lowercase();
        completions.retain(|c| c.label.to_lowercase().starts_with(&partial_lower));
    }

    // Sort by relevance
    completions.sort_by(|a, b| a.label.cmp(&b.label));

    Ok(completions)
}

impl CompletionItem {
    pub fn command(name: &str, detail: Option<&str>) -> Self {
        Self {
            label: name.to_string(),
            kind: CompletionKind::Command,
            detail: detail.map(|s| s.to_string()),
            documentation: None,
            insert_text: None,
            insert_text_format: InsertTextFormat::PlainText,
        }
    }

    pub fn snippet(label: &str, snippet: &str, detail: Option<&str>) -> Self {
        Self {
            label: label.to_string(),
            kind: CompletionKind::Snippet,
            detail: detail.map(|s| s.to_string()),
            documentation: None,
            insert_text: Some(snippet.to_string()),
            insert_text_format: InsertTextFormat::Snippet,
        }
    }

    pub fn citation(key: &str, detail: Option<&str>) -> Self {
        Self {
            label: key.to_string(),
            kind: CompletionKind::Citation,
            detail: detail.map(|s| s.to_string()),
            documentation: None,
            insert_text: None,
            insert_text_format: InsertTextFormat::PlainText,
        }
    }

    pub fn reference(label: &str) -> Self {
        Self {
            label: label.to_string(),
            kind: CompletionKind::Reference,
            detail: None,
            documentation: None,
            insert_text: None,
            insert_text_format: InsertTextFormat::PlainText,
        }
    }

    pub fn environment(name: &str) -> Self {
        Self {
            label: name.to_string(),
            kind: CompletionKind::Environment,
            detail: None,
            documentation: None,
            insert_text: None,
            insert_text_format: InsertTextFormat::PlainText,
        }
    }

    pub fn package(name: &str, detail: Option<&str>) -> Self {
        Self {
            label: name.to_string(),
            kind: CompletionKind::Package,
            detail: detail.map(|s| s.to_string()),
            documentation: None,
            insert_text: None,
            insert_text_format: InsertTextFormat::PlainText,
        }
    }

    pub fn with_documentation(mut self, doc: &str) -> Self {
        self.documentation = Some(doc.to_string());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_context() {
        let ctx = CompletionContext::from_position(r"\sec", 1, 4);
        assert!(ctx.is_command_context());
        assert_eq!(ctx.partial_command(), Some("\\sec"));
    }

    #[test]
    fn test_cite_context() {
        let ctx = CompletionContext::from_position(r"\cite{smi", 1, 9);
        assert!(ctx.is_cite_context());
    }

    #[test]
    fn test_ref_context() {
        let ctx = CompletionContext::from_position(r"\ref{fig:", 1, 9);
        assert!(ctx.is_ref_context());
    }
}
