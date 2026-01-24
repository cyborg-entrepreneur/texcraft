//! Validation rules for LaTeX documents

use lazy_static::lazy_static;
use regex::Regex;

use super::diagnostics::Diagnostic;
use crate::parser::analysis::DocumentInfo;

lazy_static! {
    // Unclosed braces detection
    static ref OPEN_BRACE: Regex = Regex::new(r"\{").unwrap();
    static ref CLOSE_BRACE: Regex = Regex::new(r"\}").unwrap();

    // Environment matching
    static ref BEGIN_ENV: Regex = Regex::new(r"\\begin\{([^}]+)\}").unwrap();
    static ref END_ENV: Regex = Regex::new(r"\\end\{([^}]+)\}").unwrap();

    // Common style issues
    static ref DOUBLE_QUOTES: Regex = Regex::new(r#""([^"]+)""#).unwrap();
    static ref TRIPLE_DOTS: Regex = Regex::new(r"\.\.\.").unwrap();
    static ref DOUBLE_DASH: Regex = Regex::new(r"(\s)--(\s)").unwrap();
    static ref SPACE_BEFORE_CITE: Regex = Regex::new(r"\s\\cite").unwrap();
    static ref HARDCODED_REF: Regex = Regex::new(r"(?i)(?:section|figure|table|equation|chapter)\s+\d+").unwrap();

    // Deprecated commands
    static ref DEPRECATED_COMMANDS: Vec<(&'static str, &'static str)> = vec![
        (r"\\bf\b", "\\textbf{...}"),
        (r"\\it\b", "\\textit{...}"),
        (r"\\rm\b", "\\textrm{...}"),
        (r"\\tt\b", "\\texttt{...}"),
        (r"\\sc\b", "\\textsc{...}"),
        (r"\\sf\b", "\\textsf{...}"),
        (r"\\sl\b", "\\textsl{...}"),
        (r"\\over\b", "\\frac{...}{...}"),
        (r"\\centerline\b", "\\begin{center}...\\end{center}"),
    ];

    // Package conflicts
    static ref CONFLICTING_PACKAGES: Vec<(&'static str, &'static str)> = vec![
        ("hyperref", "url"),  // hyperref includes url functionality
        ("xcolor", "color"), // xcolor supersedes color
        ("mathtools", "amsmath"), // mathtools loads amsmath
    ];
}

/// Check for syntax errors
pub fn check_syntax(content: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    // Check for unbalanced braces
    let mut brace_depth = 0;
    let mut brace_stack: Vec<(usize, usize)> = Vec::new();

    for (line_num, line) in content.lines().enumerate() {
        let line_num = line_num + 1; // 1-indexed

        // Skip comments - find first unescaped %
        // A % is escaped if preceded by an ODD number of backslashes
        let line = {
            let mut comment_start = None;
            let chars: Vec<char> = line.chars().collect();
            for (i, &ch) in chars.iter().enumerate() {
                if ch == '%' {
                    // Count preceding backslashes
                    let mut backslash_count = 0;
                    let mut j = i;
                    while j > 0 && chars[j - 1] == '\\' {
                        backslash_count += 1;
                        j -= 1;
                    }
                    // If odd number of backslashes, % is escaped (\%)
                    // If even number (including 0), % starts a comment
                    if backslash_count % 2 == 0 {
                        comment_start = Some(i);
                        break;
                    }
                }
            }
            if let Some(idx) = comment_start {
                &line[..idx]
            } else {
                line
            }
        };

        let chars: Vec<char> = line.chars().collect();
        for (col, &ch) in chars.iter().enumerate() {
            // Helper to check if character is escaped (odd number of preceding backslashes)
            let is_escaped = || {
                let mut backslash_count = 0;
                let mut j = col;
                while j > 0 && chars[j - 1] == '\\' {
                    backslash_count += 1;
                    j -= 1;
                }
                backslash_count % 2 == 1
            };

            match ch {
                '{' => {
                    // Check if this is an escaped brace \{
                    if is_escaped() {
                        continue; // Skip escaped braces
                    }
                    brace_depth += 1;
                    brace_stack.push((line_num, col + 1));
                }
                '}' => {
                    // Check if this is an escaped brace \}
                    if is_escaped() {
                        continue; // Skip escaped braces
                    }
                    if brace_depth > 0 {
                        brace_depth -= 1;
                        brace_stack.pop();
                    } else {
                        diagnostics.push(
                            Diagnostic::error("Unexpected closing brace", line_num, col + 1)
                                .with_code("E001"),
                        );
                    }
                }
                _ => {}
            }
        }
    }

    // Report unclosed braces
    for (line, col) in brace_stack {
        diagnostics.push(
            Diagnostic::error("Unclosed brace", line, col)
                .with_code("E002")
                .with_suggestion("Add a closing '}' brace"),
        );
    }

    diagnostics
}

/// Check for reference issues
pub fn check_references(content: &str, info: &DocumentInfo) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    // Find undefined references
    let ref_re = Regex::new(r"\\(?:ref|eqref|pageref|autoref|cref|Cref)\{([^}]+)\}").unwrap();

    for (line_num, line) in content.lines().enumerate() {
        let line_num = line_num + 1;

        for cap in ref_re.captures_iter(line) {
            let refs: Vec<&str> = cap[1].split(',').map(|s| s.trim()).collect();

            for ref_name in refs {
                if !info.labels.contains(&ref_name.to_string()) {
                    let col = line.find(&cap[0]).unwrap_or(0) + 1;
                    diagnostics.push(
                        Diagnostic::warning(
                            format!("Undefined reference: '{}'", ref_name),
                            line_num,
                            col,
                        )
                        .with_code("W001")
                        .with_suggestion("Define a \\label{} for this reference"),
                    );
                }
            }
        }
    }

    // Find unused labels (info only)
    for label in info.unused_labels() {
        // Find the line where this label is defined
        let label_pattern = format!(r"\\label\{{{}\}}", regex::escape(label));
        let label_re = Regex::new(&label_pattern).unwrap();

        for (line_num, line) in content.lines().enumerate() {
            if label_re.is_match(line) {
                let col = line.find(&format!("\\label{{{}}}", label)).unwrap_or(0) + 1;
                diagnostics.push(
                    Diagnostic::info(
                        format!("Label '{}' is never referenced", label),
                        line_num + 1,
                        col,
                    )
                    .with_code("I001"),
                );
                break;
            }
        }
    }

    diagnostics
}

/// Check for citation issues
pub fn check_citations(
    content: &str,
    info: &DocumentInfo,
    tex_dir: Option<&std::path::Path>,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    // Check if citations exist but no bib file
    if !info.citations.is_empty() && info.bib_files.is_empty() {
        diagnostics.push(
            Diagnostic::warning("Citations found but no bibliography file specified", 1, 1)
                .with_code("W002")
                .with_suggestion("Add \\bibliography{...} or \\addbibresource{...}"),
        );
        return diagnostics;
    }

    // Try to load and parse .bib files to validate citations
    let tex_dir = tex_dir.unwrap_or(std::path::Path::new("."));
    let mut bib_keys: std::collections::HashSet<String> = std::collections::HashSet::new();

    for bib_name in &info.bib_files {
        let bib_path = if bib_name.ends_with(".bib") {
            tex_dir.join(bib_name)
        } else {
            tex_dir.join(format!("{}.bib", bib_name))
        };

        if bib_path.exists() {
            // Use lossy UTF-8 reading to handle legacy encodings (Latin-1, etc.)
            if let Ok(bytes) = std::fs::read(&bib_path) {
                let bib_content = String::from_utf8_lossy(&bytes);
                // Parse bib file and extract keys
                let entries = crate::completion::citations::parse_bib_file(&bib_content);
                for entry in entries {
                    bib_keys.insert(entry.key);
                }
            }
        } else {
            diagnostics.push(
                Diagnostic::warning(format!("Bibliography file '{}' not found", bib_name), 1, 1)
                    .with_code("W005")
                    .with_suggestion(format!(
                        "Create '{}' or update the bibliography path",
                        bib_path.display()
                    )),
            );
        }
    }

    // Check each citation
    let cite_re =
        Regex::new(r"\\(?:cite|citep|citet|parencite|textcite|autocite)\{([^}]+)\}").unwrap();

    for (line_num, line) in content.lines().enumerate() {
        let line_num = line_num + 1;

        // Skip comments
        if line.trim_start().starts_with('%') {
            continue;
        }

        for cap in cite_re.captures_iter(line) {
            let citations: Vec<&str> = cap[1].split(',').map(|s| s.trim()).collect();
            let col = line.find(&cap[0]).unwrap_or(0) + 1;

            for cite_key in citations {
                if !cite_key.is_empty() && !bib_keys.contains(cite_key) && !bib_keys.is_empty() {
                    diagnostics.push(
                        Diagnostic::warning(
                            format!("Citation '{}' not found in bibliography", cite_key),
                            line_num,
                            col,
                        )
                        .with_code("W006")
                        .with_suggestion(
                            "Check the citation key or add the entry to your .bib file",
                        ),
                    );
                }
            }
        }
    }

    diagnostics
}

/// Check for environment issues
pub fn check_environments(content: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut env_stack: Vec<(String, usize, usize)> = Vec::new();

    for (line_num, line) in content.lines().enumerate() {
        let line_num = line_num + 1;

        // Find \begin{...}
        for cap in BEGIN_ENV.captures_iter(line) {
            let env_name = cap[1].to_string();
            let col = line.find(&cap[0]).unwrap_or(0) + 1;
            env_stack.push((env_name, line_num, col));
        }

        // Find \end{...}
        for cap in END_ENV.captures_iter(line) {
            let env_name = &cap[1];
            let col = line.find(&cap[0]).unwrap_or(0) + 1;

            match env_stack.last() {
                Some((expected, _, _)) if expected == env_name => {
                    env_stack.pop();
                }
                Some((expected, begin_line, _begin_col)) => {
                    diagnostics.push(
                        Diagnostic::error(
                            format!(
                                "Mismatched environment: expected '{}' (opened at line {}), found '{}'",
                                expected, begin_line, env_name
                            ),
                            line_num,
                            col,
                        )
                        .with_code("E003"),
                    );
                    // Try to recover by popping
                    env_stack.pop();
                }
                None => {
                    diagnostics.push(
                        Diagnostic::error(
                            format!("Unexpected \\end{{{}}}", env_name),
                            line_num,
                            col,
                        )
                        .with_code("E004"),
                    );
                }
            }
        }
    }

    // Report unclosed environments
    for (env_name, line, col) in env_stack {
        diagnostics.push(
            Diagnostic::error(format!("Unclosed environment: '{}'", env_name), line, col)
                .with_code("E005")
                .with_suggestion(format!("Add \\end{{{}}}", env_name)),
        );
    }

    diagnostics
}

/// Check for package issues
pub fn check_packages(content: &str, info: &DocumentInfo) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    // Check for conflicting packages
    for (pkg1, pkg2) in CONFLICTING_PACKAGES.iter() {
        if info.packages.contains(&pkg1.to_string()) && info.packages.contains(&pkg2.to_string()) {
            diagnostics.push(
                Diagnostic::warning(
                    format!(
                        "Potentially conflicting packages: '{}' and '{}'",
                        pkg1, pkg2
                    ),
                    1,
                    1,
                )
                .with_code("W003"),
            );
        }
    }

    // Check for deprecated packages
    let deprecated = [
        ("subfigure", "subfig or subcaption"),
        ("t1enc", "fontenc with T1 option"),
        ("times", "mathptmx or newtx"),
        ("palatino", "mathpazo or newpx"),
    ];

    for (old_pkg, new_pkg) in &deprecated {
        if info.packages.contains(&old_pkg.to_string()) {
            // Find the line
            let pattern = format!(r"\\usepackage.*\{{{}\}}", old_pkg);
            let re = Regex::new(&pattern).unwrap();

            for (line_num, line) in content.lines().enumerate() {
                if re.is_match(line) {
                    diagnostics.push(
                        Diagnostic::warning(
                            format!("Package '{}' is deprecated", old_pkg),
                            line_num + 1,
                            1,
                        )
                        .with_code("W004")
                        .with_suggestion(format!("Consider using {} instead", new_pkg)),
                    );
                    break;
                }
            }
        }
    }

    diagnostics
}

/// Check for style issues
pub fn check_style(content: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    for (line_num, line) in content.lines().enumerate() {
        let line_num = line_num + 1;

        // Skip comments
        if line.trim_start().starts_with('%') {
            continue;
        }

        // Check for straight quotes (should use `` and '')
        if DOUBLE_QUOTES.is_match(line) {
            if let Some(m) = DOUBLE_QUOTES.find(line) {
                diagnostics.push(
                    Diagnostic::info(
                        "Use LaTeX quotes (`` and '') instead of straight quotes",
                        line_num,
                        m.start() + 1,
                    )
                    .with_code("S001")
                    .with_suggestion("Replace \"...\" with ``...''"),
                );
            }
        }

        // Check for ... instead of \ldots
        if TRIPLE_DOTS.is_match(line) && !line.contains(r"\ldots") && !line.contains(r"\dots") {
            if let Some(m) = TRIPLE_DOTS.find(line) {
                diagnostics.push(
                    Diagnostic::info(
                        "Use \\ldots or \\dots instead of ...",
                        line_num,
                        m.start() + 1,
                    )
                    .with_code("S002")
                    .with_suggestion("Replace ... with \\ldots"),
                );
            }
        }

        // Check for space before \cite
        if SPACE_BEFORE_CITE.is_match(line) {
            if let Some(m) = SPACE_BEFORE_CITE.find(line) {
                diagnostics.push(
                    Diagnostic::info(
                        "Consider using ~ before \\cite for non-breaking space",
                        line_num,
                        m.start() + 1,
                    )
                    .with_code("S003")
                    .with_suggestion("Replace ' \\cite' with '~\\cite'"),
                );
            }
        }

        // Check for hardcoded references
        if HARDCODED_REF.is_match(line) {
            if let Some(m) = HARDCODED_REF.find(line) {
                diagnostics.push(
                    Diagnostic::info(
                        "Hardcoded reference number detected",
                        line_num,
                        m.start() + 1,
                    )
                    .with_code("S004")
                    .with_suggestion("Use \\ref{} instead of hardcoded numbers"),
                );
            }
        }

        // Check for deprecated commands
        for (pattern, replacement) in DEPRECATED_COMMANDS.iter() {
            let re = Regex::new(pattern).unwrap();
            if re.is_match(line) {
                if let Some(m) = re.find(line) {
                    diagnostics.push(
                        Diagnostic::warning(
                            format!("Deprecated command: {}", m.as_str()),
                            line_num,
                            m.start() + 1,
                        )
                        .with_code("D001")
                        .with_suggestion(format!("Use {} instead", replacement)),
                    );
                }
            }
        }
    }

    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unbalanced_braces() {
        let content = r"
            \section{Hello
            world
        ";
        let diagnostics = check_syntax(content);
        assert!(diagnostics
            .iter()
            .any(|d| d.code == Some("E002".to_string())));
    }

    #[test]
    fn test_environment_mismatch() {
        let content = r"
            \begin{itemize}
            \item Hello
            \end{enumerate}
        ";
        let diagnostics = check_environments(content);
        assert!(diagnostics
            .iter()
            .any(|d| d.code == Some("E003".to_string())));
    }

    #[test]
    fn test_unclosed_environment() {
        let content = r"
            \begin{document}
            Hello world
        ";
        let diagnostics = check_environments(content);
        assert!(diagnostics
            .iter()
            .any(|d| d.code == Some("E005".to_string())));
    }

    #[test]
    fn test_style_straight_quotes() {
        let content = r#"This is "quoted" text."#;
        let diagnostics = check_style(content);
        assert!(diagnostics
            .iter()
            .any(|d| d.code == Some("S001".to_string())));
    }

    #[test]
    fn test_style_triple_dots() {
        let content = "Wait for it...";
        let diagnostics = check_style(content);
        assert!(diagnostics
            .iter()
            .any(|d| d.code == Some("S002".to_string())));
    }
}
