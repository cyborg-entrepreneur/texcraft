//! LaTeX document analysis - Extract references, citations, labels, etc.

use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref LABEL_RE: Regex = Regex::new(r"\\label\{([^}]+)\}").unwrap();
    static ref REF_RE: Regex = Regex::new(r"\\(?:ref|eqref|pageref|autoref|cref|Cref)\{([^}]+)\}").unwrap();
    static ref CITE_RE: Regex = Regex::new(r"\\(?:cite|citep|citet|citealp|citealt|citeauthor|citeyear|parencite|textcite)\s*(?:\[[^\]]*\])?\s*\{([^}]+)\}").unwrap();
    static ref PACKAGE_RE: Regex = Regex::new(r"\\usepackage\s*(?:\[[^\]]*\])?\s*\{([^}]+)\}").unwrap();
    static ref INPUT_RE: Regex = Regex::new(r"\\(?:input|include)\{([^}]+)\}").unwrap();
    static ref BIBRESOURCE_RE: Regex = Regex::new(r"\\(?:bibliography|addbibresource)\{([^}]+)\}").unwrap();
    static ref DOCUMENTCLASS_RE: Regex = Regex::new(r"\\documentclass\s*(?:\[[^\]]*\])?\s*\{([^}]+)\}").unwrap();
    static ref NEWCOMMAND_RE: Regex = Regex::new(r"\\(?:newcommand|renewcommand|providecommand)\{?\\([a-zA-Z@]+)\}?").unwrap();
    static ref NEWENV_RE: Regex = Regex::new(r"\\(?:newenvironment|renewenvironment)\{([^}]+)\}").unwrap();

    // Verbatim environment patterns (separate for each type since regex doesn't support backrefs)
    static ref VERBATIM_RE: Regex = Regex::new(
        r"(?s)\\begin\{verbatim\}.*?\\end\{verbatim\}"
    ).unwrap();
    static ref LSTLISTING_RE: Regex = Regex::new(
        r"(?s)\\begin\{lstlisting\}.*?\\end\{lstlisting\}"
    ).unwrap();
    static ref MINTED_RE: Regex = Regex::new(
        r"(?s)\\begin\{minted\}.*?\\end\{minted\}"
    ).unwrap();
    static ref FANCYVRB_RE: Regex = Regex::new(
        r"(?s)\\begin\{Verbatim\}.*?\\end\{Verbatim\}"
    ).unwrap();
    static ref CODE_RE: Regex = Regex::new(
        r"(?s)\\begin\{code\}.*?\\end\{code\}"
    ).unwrap();
    static ref ALLTT_RE: Regex = Regex::new(
        r"(?s)\\begin\{alltt\}.*?\\end\{alltt\}"
    ).unwrap();

    // \lstinline{...}
    static ref LSTINLINE_BRACE_RE: Regex = Regex::new(
        r"\\lstinline\{[^}]*\}"
    ).unwrap();

    // \mintinline{lang}{...}
    static ref MINTINLINE_RE: Regex = Regex::new(
        r"\\mintinline\{[^}]*\}\{[^}]*\}"
    ).unwrap();
}

/// Strip verbatim content from a document to prevent false extraction
/// This removes content inside verbatim environments and inline verbatim commands
pub fn strip_verbatim_content(content: &str) -> String {
    let mut result = content.to_string();

    // Remove verbatim environments
    result = VERBATIM_RE.replace_all(&result, "").to_string();
    result = LSTLISTING_RE.replace_all(&result, "").to_string();
    result = MINTED_RE.replace_all(&result, "").to_string();
    result = FANCYVRB_RE.replace_all(&result, "").to_string();
    result = CODE_RE.replace_all(&result, "").to_string();
    result = ALLTT_RE.replace_all(&result, "").to_string();

    // Remove inline verbatim commands
    result = strip_verb_inline(&result);
    result = strip_lstinline(&result);
    result = LSTINLINE_BRACE_RE.replace_all(&result, "").to_string();
    result = MINTINLINE_RE.replace_all(&result, "").to_string();

    result
}

/// Strip \verb|...| style inline verbatim (handles arbitrary delimiters)
fn strip_verb_inline(content: &str) -> String {
    let mut result = String::with_capacity(content.len());
    let chars: Vec<char> = content.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        // Look for \verb
        if i + 5 < chars.len()
            && chars[i] == '\\'
            && chars[i + 1] == 'v'
            && chars[i + 2] == 'e'
            && chars[i + 3] == 'r'
            && chars[i + 4] == 'b'
        {
            // Check if followed by a delimiter (not alphanumeric or whitespace)
            if i + 5 < chars.len()
                && !chars[i + 5].is_alphanumeric()
                && !chars[i + 5].is_whitespace()
            {
                let delimiter = chars[i + 5];
                // Find the closing delimiter
                let mut j = i + 6;
                while j < chars.len() && chars[j] != delimiter {
                    j += 1;
                }
                if j < chars.len() {
                    // Skip the entire \verb|...|
                    i = j + 1;
                    continue;
                }
            }
        }
        result.push(chars[i]);
        i += 1;
    }
    result
}

/// Strip \lstinline|...| style inline code (handles arbitrary delimiters)
fn strip_lstinline(content: &str) -> String {
    let mut result = String::with_capacity(content.len());
    let chars: Vec<char> = content.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        // Look for \lstinline
        if i + 10 < chars.len()
            && chars[i] == '\\'
            && chars[i + 1] == 'l'
            && chars[i + 2] == 's'
            && chars[i + 3] == 't'
            && chars[i + 4] == 'i'
            && chars[i + 5] == 'n'
            && chars[i + 6] == 'l'
            && chars[i + 7] == 'i'
            && chars[i + 8] == 'n'
            && chars[i + 9] == 'e'
        {
            // Check if followed by a delimiter (not alphanumeric, whitespace, or brace)
            if i + 10 < chars.len()
                && !chars[i + 10].is_alphanumeric()
                && !chars[i + 10].is_whitespace()
                && chars[i + 10] != '{'
            {
                let delimiter = chars[i + 10];
                // Find the closing delimiter
                let mut j = i + 11;
                while j < chars.len() && chars[j] != delimiter {
                    j += 1;
                }
                if j < chars.len() {
                    // Skip the entire \lstinline|...|
                    i = j + 1;
                    continue;
                }
            }
        }
        result.push(chars[i]);
        i += 1;
    }
    result
}

/// Extract all \label{...} definitions
pub fn extract_labels(content: &str) -> Vec<String> {
    LABEL_RE
        .captures_iter(content)
        .map(|cap| cap[1].to_string())
        .collect()
}

/// Extract all \ref{...}, \eqref{...}, etc. references
pub fn extract_refs(content: &str) -> Vec<String> {
    REF_RE
        .captures_iter(content)
        .flat_map(|cap| {
            cap[1]
                .split(',')
                .map(|s| s.trim().to_string())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Extract all \cite{...} citations
pub fn extract_citations(content: &str) -> Vec<String> {
    CITE_RE
        .captures_iter(content)
        .flat_map(|cap| {
            cap[1]
                .split(',')
                .map(|s| s.trim().to_string())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Extract all \usepackage{...} packages
pub fn extract_packages(content: &str) -> Vec<String> {
    PACKAGE_RE
        .captures_iter(content)
        .flat_map(|cap| {
            cap[1]
                .split(',')
                .map(|s| s.trim().to_string())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Extract all \input{...} and \include{...} files
pub fn extract_inputs(content: &str) -> Vec<String> {
    INPUT_RE
        .captures_iter(content)
        .map(|cap| cap[1].to_string())
        .collect()
}

/// Extract bibliography files
pub fn extract_bib_files(content: &str) -> Vec<String> {
    BIBRESOURCE_RE
        .captures_iter(content)
        .flat_map(|cap| {
            cap[1]
                .split(',')
                .map(|s| s.trim().to_string())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Extract document class
pub fn extract_document_class(content: &str) -> Option<String> {
    DOCUMENTCLASS_RE
        .captures(content)
        .map(|cap| cap[1].to_string())
}

/// Extract custom command definitions
pub fn extract_custom_commands(content: &str) -> Vec<String> {
    NEWCOMMAND_RE
        .captures_iter(content)
        .map(|cap| format!("\\{}", &cap[1]))
        .collect()
}

/// Extract custom environment definitions
pub fn extract_custom_environments(content: &str) -> Vec<String> {
    NEWENV_RE
        .captures_iter(content)
        .map(|cap| cap[1].to_string())
        .collect()
}

/// Information about a LaTeX document
#[derive(Debug, Clone, Default)]
pub struct DocumentInfo {
    #[allow(dead_code)]
    pub document_class: Option<String>,
    pub packages: Vec<String>,
    pub labels: Vec<String>,
    pub refs: Vec<String>,
    pub citations: Vec<String>,
    pub bib_files: Vec<String>,
    pub input_files: Vec<String>,
    pub custom_commands: Vec<String>,
    pub custom_environments: Vec<String>,
}

impl DocumentInfo {
    /// Analyze a document and extract all information
    pub fn analyze(content: &str) -> Self {
        // Strip verbatim content to avoid false positives
        let stripped = strip_verbatim_content(content);

        Self {
            // Document class and packages are unlikely to be in verbatim, but use stripped anyway
            document_class: extract_document_class(&stripped),
            packages: extract_packages(&stripped),
            // These should definitely use stripped content
            labels: extract_labels(&stripped),
            refs: extract_refs(&stripped),
            citations: extract_citations(&stripped),
            bib_files: extract_bib_files(&stripped),
            input_files: extract_inputs(&stripped),
            custom_commands: extract_custom_commands(&stripped),
            custom_environments: extract_custom_environments(&stripped),
        }
    }

    /// Find undefined references (refs without corresponding labels)
    #[allow(dead_code)]
    pub fn undefined_refs(&self) -> Vec<&str> {
        self.refs
            .iter()
            .filter(|r| !self.labels.contains(r))
            .map(|s| s.as_str())
            .collect()
    }

    /// Find unused labels (labels that are never referenced)
    pub fn unused_labels(&self) -> Vec<&str> {
        self.labels
            .iter()
            .filter(|l| !self.refs.contains(l))
            .map(|s| s.as_str())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_labels() {
        let content = r"
            \label{sec:intro}
            \label{fig:diagram}
            \label{eq:formula}
        ";
        let labels = extract_labels(content);
        assert_eq!(labels, vec!["sec:intro", "fig:diagram", "eq:formula"]);
    }

    #[test]
    fn test_extract_refs() {
        let content = r"
            See Section~\ref{sec:intro} and Figure~\ref{fig:diagram}.
            Equation~\eqref{eq:formula} shows...
        ";
        let refs = extract_refs(content);
        assert!(refs.contains(&"sec:intro".to_string()));
        assert!(refs.contains(&"fig:diagram".to_string()));
        assert!(refs.contains(&"eq:formula".to_string()));
    }

    #[test]
    fn test_extract_citations() {
        let content = r"
            According to \cite{smith2020}, \citep{jones2021,doe2022}
        ";
        let citations = extract_citations(content);
        assert!(citations.contains(&"smith2020".to_string()));
        assert!(citations.contains(&"jones2021".to_string()));
        assert!(citations.contains(&"doe2022".to_string()));
    }

    #[test]
    fn test_extract_packages() {
        let content = r"
            \usepackage{amsmath}
            \usepackage[utf8]{inputenc}
            \usepackage{graphicx,xcolor}
        ";
        let packages = extract_packages(content);
        assert!(packages.contains(&"amsmath".to_string()));
        assert!(packages.contains(&"inputenc".to_string()));
        assert!(packages.contains(&"graphicx".to_string()));
        assert!(packages.contains(&"xcolor".to_string()));
    }

    #[test]
    fn test_document_info() {
        let content = r"
            \documentclass{article}
            \usepackage{amsmath}
            \label{test}
            \ref{test}
            \ref{undefined}
        ";
        let info = DocumentInfo::analyze(content);
        assert_eq!(info.document_class, Some("article".to_string()));
        assert_eq!(info.labels, vec!["test"]);
        assert_eq!(info.undefined_refs(), vec!["undefined"]);
    }

    #[test]
    fn test_strip_verbatim_env() {
        let content = r"
            \label{real}
            \begin{verbatim}
            \label{fake}
            \end{verbatim}
            \label{also_real}
        ";
        let stripped = strip_verbatim_content(content);
        assert!(stripped.contains(r"\label{real}"));
        assert!(stripped.contains(r"\label{also_real}"));
        assert!(!stripped.contains(r"\label{fake}"));
    }

    #[test]
    fn test_strip_lstlisting() {
        let content = r"
            \ref{real}
            \begin{lstlisting}
            \ref{fake_in_code}
            \end{lstlisting}
        ";
        let stripped = strip_verbatim_content(content);
        assert!(stripped.contains(r"\ref{real}"));
        assert!(!stripped.contains(r"\ref{fake_in_code}"));
    }

    #[test]
    fn test_strip_verb_inline() {
        let content = r"Use \verb|\label{fake}| to create labels. Real: \label{real}";
        let stripped = strip_verbatim_content(content);
        assert!(stripped.contains(r"\label{real}"));
        assert!(!stripped.contains(r"\label{fake}"));
    }

    #[test]
    fn test_strip_lstinline() {
        let content = r"Use \lstinline|\ref{fake}| or \lstinline{another}. Real: \ref{real}";
        let stripped = strip_verbatim_content(content);
        assert!(stripped.contains(r"\ref{real}"));
        assert!(!stripped.contains(r"\ref{fake}"));
    }

    #[test]
    fn test_verbatim_in_document_info() {
        let content = r"
            \documentclass{article}
            \label{real_label}
            \begin{verbatim}
            \label{verbatim_label}
            \cite{verbatim_cite}
            \end{verbatim}
            \cite{real_cite}
        ";
        let info = DocumentInfo::analyze(content);
        assert_eq!(info.labels, vec!["real_label"]);
        assert_eq!(info.citations, vec!["real_cite"]);
    }
}
