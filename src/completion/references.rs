//! Reference/label completions

use super::CompletionItem;
use crate::parser::analysis::DocumentInfo;

/// Get reference completions from document labels
pub fn get_reference_completions(info: &DocumentInfo) -> Vec<CompletionItem> {
    info.labels
        .iter()
        .map(|label| {
            let kind = detect_label_kind(label);
            CompletionItem::reference(label).with_documentation(&format!("{} label", kind))
        })
        .collect()
}

/// Detect the kind of label from its prefix
fn detect_label_kind(label: &str) -> &'static str {
    if label.starts_with("sec:") {
        "Section"
    } else if label.starts_with("fig:") {
        "Figure"
    } else if label.starts_with("tab:") {
        "Table"
    } else if label.starts_with("eq:") {
        "Equation"
    } else if label.starts_with("ch:") || label.starts_with("chap:") {
        "Chapter"
    } else if label.starts_with("app:") {
        "Appendix"
    } else if label.starts_with("lst:") {
        "Listing"
    } else if label.starts_with("alg:") {
        "Algorithm"
    } else if label.starts_with("thm:") {
        "Theorem"
    } else if label.starts_with("lem:") {
        "Lemma"
    } else if label.starts_with("def:") {
        "Definition"
    } else if label.starts_with("prop:") {
        "Proposition"
    } else if label.starts_with("cor:") {
        "Corollary"
    } else {
        "Label"
    }
}

/// Common label prefixes for auto-completion
#[allow(dead_code)]
pub fn common_label_prefixes() -> Vec<(&'static str, &'static str)> {
    vec![
        ("sec:", "Section label"),
        ("fig:", "Figure label"),
        ("tab:", "Table label"),
        ("eq:", "Equation label"),
        ("ch:", "Chapter label"),
        ("app:", "Appendix label"),
        ("lst:", "Listing label"),
        ("alg:", "Algorithm label"),
        ("thm:", "Theorem label"),
        ("lem:", "Lemma label"),
        ("def:", "Definition label"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_label_kind() {
        assert_eq!(detect_label_kind("sec:intro"), "Section");
        assert_eq!(detect_label_kind("fig:diagram"), "Figure");
        assert_eq!(detect_label_kind("eq:formula"), "Equation");
        assert_eq!(detect_label_kind("something"), "Label");
    }

    #[test]
    fn test_reference_completions() {
        let mut info = DocumentInfo::default();
        info.labels = vec![
            "sec:intro".to_string(),
            "fig:example".to_string(),
        ];

        let completions = get_reference_completions(&info);
        assert_eq!(completions.len(), 2);
        assert!(completions.iter().any(|c| c.label == "sec:intro"));
        assert!(completions.iter().any(|c| c.label == "fig:example"));
    }
}
