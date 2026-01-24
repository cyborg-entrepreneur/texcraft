//! Citation completions from BibTeX files

use anyhow::{Context, Result};
use lazy_static::lazy_static;
use regex::Regex;
use std::path::Path;

use super::CompletionItem;
use crate::parser::analysis::DocumentInfo;

/// Read a file with UTF-8 validation, replacing invalid bytes with replacement character.
/// This handles BibTeX files that might be in Latin-1 or other legacy encodings.
fn read_file_utf8_lossy(path: &Path) -> Result<String> {
    let bytes =
        std::fs::read(path).with_context(|| format!("Failed to read file: {}", path.display()))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

lazy_static! {
    static ref BIB_ENTRY: Regex = Regex::new(r"@(\w+)\s*\{\s*([^,\s]+)").unwrap();
    static ref TITLE_FIELD: Regex =
        Regex::new(r#"(?i)title\s*=\s*[\{"]((?:[^\{}]|[\{][^\}]*[\}])+)[\}"]"#).unwrap();
    static ref AUTHOR_FIELD: Regex =
        Regex::new(r#"(?i)author\s*=\s*[\{"]((?:[^\{}]|[\{][^\}]*[\}])+)[\}"]"#).unwrap();
    static ref YEAR_FIELD: Regex = Regex::new(r#"(?i)year\s*=\s*[\{"]*(\d{4})[\}"\s,]"#).unwrap();
}

/// A parsed BibTeX entry
#[derive(Debug, Clone)]
pub struct BibEntry {
    pub key: String,
    pub entry_type: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub year: Option<String>,
}

/// Get citation completions from bib files
pub fn get_citation_completions(file: &Path, info: &DocumentInfo) -> Result<Vec<CompletionItem>> {
    let mut completions = Vec::new();

    // Find bib files
    let bib_files = find_bib_files(file, info)?;

    // Parse each bib file
    for bib_file in bib_files {
        if bib_file.exists() {
            // Use lossy UTF-8 reading to handle legacy encodings (Latin-1, etc.)
            let content = read_file_utf8_lossy(&bib_file)?;
            let entries = parse_bib_file(&content);

            for entry in entries {
                let detail = format_entry_detail(&entry);
                completions.push(CompletionItem::citation(&entry.key, Some(&detail)));
            }
        }
    }

    Ok(completions)
}

/// Find bib files relative to the tex file
fn find_bib_files(tex_file: &Path, info: &DocumentInfo) -> Result<Vec<std::path::PathBuf>> {
    let tex_dir = tex_file.parent().unwrap_or(Path::new("."));
    let mut bib_files = Vec::new();

    // Add files from document analysis
    for bib_name in &info.bib_files {
        let bib_path = if bib_name.ends_with(".bib") {
            tex_dir.join(bib_name)
        } else {
            tex_dir.join(format!("{}.bib", bib_name))
        };
        bib_files.push(bib_path);
    }

    // Also check for common bib file names if none found
    if bib_files.is_empty() {
        let common_names = ["references.bib", "bibliography.bib", "refs.bib", "main.bib"];
        for name in &common_names {
            let path = tex_dir.join(name);
            if path.exists() {
                bib_files.push(path);
            }
        }
    }

    Ok(bib_files)
}

/// Parse a BibTeX file into entries
pub fn parse_bib_file(content: &str) -> Vec<BibEntry> {
    let mut entries = Vec::new();
    let mut current_pos = 0;

    while let Some(caps) = BIB_ENTRY.captures(&content[current_pos..]) {
        let entry_type = caps[1].to_lowercase();
        let key = caps[2].to_string();

        // Skip non-entry types
        if entry_type == "string" || entry_type == "preamble" || entry_type == "comment" {
            if let Some(m) = caps.get(0) {
                current_pos += m.end();
            }
            continue;
        }

        // Find the entry content (between { and matching })
        let entry_start = current_pos + caps.get(0).map(|m| m.start()).unwrap_or(0);
        let entry_content = extract_entry_content(&content[entry_start..]);

        let title = TITLE_FIELD
            .captures(&entry_content)
            .map(|c| clean_bibtex_value(&c[1]));

        let author = AUTHOR_FIELD
            .captures(&entry_content)
            .map(|c| clean_bibtex_value(&c[1]));

        let year = YEAR_FIELD
            .captures(&entry_content)
            .map(|c| c[1].to_string());

        entries.push(BibEntry {
            key,
            entry_type,
            title,
            author,
            year,
        });

        if let Some(m) = caps.get(0) {
            current_pos += m.end();
        } else {
            break;
        }
    }

    entries
}

/// Extract the content of a BibTeX entry (handling nested braces)
fn extract_entry_content(content: &str) -> String {
    let mut depth = 0;
    let mut start = None;
    let mut end = None;

    for (i, ch) in content.chars().enumerate() {
        match ch {
            '{' => {
                if depth == 0 {
                    start = Some(i + 1);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(i);
                    break;
                }
            }
            _ => {}
        }
    }

    match (start, end) {
        (Some(s), Some(e)) => content[s..e].to_string(),
        _ => String::new(),
    }
}

/// Clean up a BibTeX field value
fn clean_bibtex_value(value: &str) -> String {
    value
        .replace('\n', " ")
        .replace('\r', "")
        .replace("  ", " ")
        .replace("{", "")
        .replace("}", "")
        .replace("\\\"", "")
        .replace("\\'", "")
        .trim()
        .to_string()
}

/// Format entry detail for display
fn format_entry_detail(entry: &BibEntry) -> String {
    let mut parts = Vec::new();

    if let Some(author) = &entry.author {
        // Shorten author list
        let short_author = if author.contains(" and ") {
            let first = author.split(" and ").next().unwrap_or(author);
            format!("{} et al.", first.split(',').next().unwrap_or(first).trim())
        } else {
            author
                .split(',')
                .next()
                .unwrap_or(author)
                .trim()
                .to_string()
        };
        parts.push(short_author);
    }

    if let Some(year) = &entry.year {
        parts.push(year.clone());
    }

    if let Some(title) = &entry.title {
        // Truncate long titles
        let short_title = if title.len() > 50 {
            format!("{}...", &title[..47])
        } else {
            title.clone()
        };
        parts.push(short_title);
    }

    if parts.is_empty() {
        entry.entry_type.clone()
    } else {
        parts.join(" - ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_bib_entry() {
        let bib = r#"
@article{smith2020,
    author = {Smith, John and Doe, Jane},
    title = {A Great Paper},
    journal = {Nature},
    year = {2020},
}
        "#;

        let entries = parse_bib_file(bib);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].key, "smith2020");
        assert_eq!(
            entries[0].author,
            Some("Smith, John and Doe, Jane".to_string())
        );
        assert_eq!(entries[0].year, Some("2020".to_string()));
    }

    #[test]
    fn test_parse_multiple_entries() {
        let bib = r#"
@article{first2020,
    author = {First, A.},
    title = {First Paper},
    year = {2020},
}

@book{second2021,
    author = {Second, B.},
    title = {A Book},
    year = {2021},
}
        "#;

        let entries = parse_bib_file(bib);
        assert_eq!(entries.len(), 2);
    }

    #[test]
    fn test_clean_bibtex_value() {
        assert_eq!(clean_bibtex_value("Hello {World}"), "Hello World");
        assert_eq!(clean_bibtex_value("Line1\nLine2"), "Line1 Line2");
    }

    #[test]
    fn test_format_entry_detail() {
        let entry = BibEntry {
            key: "test".to_string(),
            entry_type: "article".to_string(),
            title: Some("A Test Paper".to_string()),
            author: Some("Smith, John".to_string()),
            year: Some("2020".to_string()),
        };

        let detail = format_entry_detail(&entry);
        assert!(detail.contains("Smith"));
        assert!(detail.contains("2020"));
    }
}
