//! Fix suggestions for validation diagnostics
//!
//! This module provides suggested fixes for validation diagnostics.
//! These are reserved for future LSP integration and code actions.

#![allow(dead_code)]

use std::collections::HashMap;

/// A suggested fix for a diagnostic
#[derive(Debug, Clone)]
pub struct FixSuggestion {
    pub title: String,
    pub edits: Vec<TextEdit>,
}

/// A text edit operation
#[derive(Debug, Clone)]
pub struct TextEdit {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub new_text: String,
}

impl TextEdit {
    pub fn replace(
        start_line: usize,
        start_col: usize,
        end_line: usize,
        end_col: usize,
        new_text: impl Into<String>,
    ) -> Self {
        Self {
            start_line,
            start_col,
            end_line,
            end_col,
            new_text: new_text.into(),
        }
    }

    pub fn insert(line: usize, col: usize, text: impl Into<String>) -> Self {
        Self::replace(line, col, line, col, text)
    }
}

/// Suggest fixes for common issues
pub fn suggest_fixes(code: &str, line: usize, col: usize, content: &str) -> Vec<FixSuggestion> {
    let mut suggestions = Vec::new();

    match code {
        "E002" => {
            // Unclosed brace
            suggestions.push(FixSuggestion {
                title: "Add closing brace".to_string(),
                edits: vec![TextEdit::insert(line, content.len() + 1, "}")],
            });
        }
        "E005" => {
            // Unclosed environment - would need context to suggest the right \end
        }
        "S001" => {
            // Straight quotes
            if let Some(quote_fix) = fix_quotes(content, line, col) {
                suggestions.push(quote_fix);
            }
        }
        "S002" => {
            // Triple dots
            suggestions.push(FixSuggestion {
                title: "Replace with \\ldots".to_string(),
                edits: vec![TextEdit::replace(line, col, line, col + 3, "\\ldots")],
            });
        }
        "S003" => {
            // Space before cite
            suggestions.push(FixSuggestion {
                title: "Use non-breaking space".to_string(),
                edits: vec![TextEdit::replace(line, col, line, col + 1, "~")],
            });
        }
        "D001" => {
            // Deprecated command - would need context for specific replacement
        }
        _ => {}
    }

    suggestions
}

fn fix_quotes(line: &str, line_num: usize, col: usize) -> Option<FixSuggestion> {
    // Find the quoted text and suggest replacement
    let bytes = line.as_bytes();
    if col > 0 && col <= bytes.len() && bytes[col - 1] == b'"' {
        // Find the closing quote
        let rest = &line[col..];
        if let Some(end_pos) = rest.find('"') {
            let quoted_text = &rest[..end_pos];
            return Some(FixSuggestion {
                title: "Use LaTeX quotes".to_string(),
                edits: vec![TextEdit::replace(
                    line_num,
                    col,
                    line_num,
                    col + end_pos + 2,
                    format!("``{}''", quoted_text),
                )],
            });
        }
    }
    None
}

/// Map of common misspelled LaTeX commands to their correct versions
pub fn command_corrections() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();

    map.insert("\\begn", "\\begin");
    map.insert("\\ens", "\\end");
    map.insert("\\sectoin", "\\section");
    map.insert("\\secton", "\\section");
    map.insert("\\subsectoin", "\\subsection");
    map.insert("\\includegrahics", "\\includegraphics");
    map.insert("\\incudegraphics", "\\includegraphics");
    map.insert("\\usepackge", "\\usepackage");
    map.insert("\\documentclas", "\\documentclass");
    map.insert("\\maketilte", "\\maketitle");
    map.insert("\\tableofcontens", "\\tableofcontents");
    map.insert("\\bilbiography", "\\bibliography");
    map.insert("\\bibliographystye", "\\bibliographystyle");

    map
}

/// Suggest similar commands for typos
pub fn suggest_similar_command(typo: &str) -> Vec<String> {
    let corrections = command_corrections();

    // Check exact typo matches
    if let Some(&correct) = corrections.get(typo) {
        return vec![correct.to_string()];
    }

    // Common commands to check against
    let common_commands = [
        "\\begin",
        "\\end",
        "\\section",
        "\\subsection",
        "\\subsubsection",
        "\\chapter",
        "\\part",
        "\\paragraph",
        "\\textbf",
        "\\textit",
        "\\emph",
        "\\underline",
        "\\cite",
        "\\ref",
        "\\label",
        "\\includegraphics",
        "\\usepackage",
        "\\documentclass",
        "\\newcommand",
        "\\renewcommand",
        "\\input",
        "\\include",
        "\\bibliography",
        "\\bibliographystyle",
        "\\caption",
        "\\footnote",
        "\\item",
        "\\hspace",
        "\\vspace",
        "\\newpage",
        "\\clearpage",
        "\\maketitle",
        "\\tableofcontents",
        "\\listoffigures",
        "\\listoftables",
    ];

    // Find commands with small edit distance
    let mut suggestions: Vec<(String, usize)> = common_commands
        .iter()
        .filter_map(|&cmd| {
            let dist = levenshtein_distance(typo, cmd);
            if dist <= 3 {
                Some((cmd.to_string(), dist))
            } else {
                None
            }
        })
        .collect();

    suggestions.sort_by_key(|(_, dist)| *dist);
    suggestions
        .into_iter()
        .take(3)
        .map(|(cmd, _)| cmd)
        .collect()
}

/// Calculate Levenshtein edit distance between two strings
fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();

    let m = a_chars.len();
    let n = b_chars.len();

    if m == 0 {
        return n;
    }
    if n == 0 {
        return m;
    }

    let mut matrix = vec![vec![0usize; n + 1]; m + 1];

    for (i, row) in matrix.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, val) in matrix[0].iter_mut().enumerate() {
        *val = j;
    }

    for i in 1..=m {
        for j in 1..=n {
            let cost = if a_chars[i - 1] == b_chars[j - 1] {
                0
            } else {
                1
            };

            matrix[i][j] = (matrix[i - 1][j] + 1)
                .min(matrix[i][j - 1] + 1)
                .min(matrix[i - 1][j - 1] + cost);
        }
    }

    matrix[m][n]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_levenshtein() {
        assert_eq!(levenshtein_distance("kitten", "sitting"), 3);
        assert_eq!(levenshtein_distance("", "abc"), 3);
        assert_eq!(levenshtein_distance("abc", "abc"), 0);
    }

    #[test]
    fn test_suggest_similar() {
        let suggestions = suggest_similar_command("\\secton");
        assert!(suggestions.contains(&"\\section".to_string()));
    }

    #[test]
    fn test_command_corrections() {
        let corrections = command_corrections();
        assert_eq!(corrections.get("\\begn"), Some(&"\\begin"));
    }
}
