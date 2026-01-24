//! Integration tests for texcraft

use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// Helper to create a test directory
fn create_test_dir() -> TempDir {
    TempDir::new().expect("Failed to create temp dir")
}

/// Helper to write a test file
fn write_test_file(dir: &TempDir, name: &str, content: &str) -> PathBuf {
    let path = dir.path().join(name);
    fs::write(&path, content).expect("Failed to write test file");
    path
}

#[cfg(test)]
mod parser_tests {
    use super::*;
    use texcraft::parser::{self, Lexer, TokenKind};

    #[test]
    fn test_lexer_basic() {
        let content = r"\section{Hello World}";
        let lexer = Lexer::new(content);
        let tokens: Vec<_> = lexer.collect();

        assert!(tokens.iter().any(|t| t.kind == TokenKind::Command));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::OpenBrace));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::CloseBrace));
    }

    #[test]
    fn test_extract_labels() {
        let content = r"
            \label{sec:intro}
            \label{fig:diagram}
        ";
        let labels = parser::extract_labels(content);
        assert_eq!(labels.len(), 2);
        assert!(labels.contains(&"sec:intro".to_string()));
        assert!(labels.contains(&"fig:diagram".to_string()));
    }

    #[test]
    fn test_extract_citations() {
        let content = r"
            According to \cite{smith2020}.
            See also \citep{jones2021,doe2022}.
        ";
        let citations = parser::extract_citations(content);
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
        let packages = parser::extract_packages(content);
        assert!(packages.contains(&"amsmath".to_string()));
        assert!(packages.contains(&"inputenc".to_string()));
        assert!(packages.contains(&"graphicx".to_string()));
        assert!(packages.contains(&"xcolor".to_string()));
    }
}

#[cfg(test)]
mod compiler_tests {
    use texcraft::compiler::{detect_engine, Engine};

    #[test]
    fn test_detect_pdflatex() {
        let content = r"
            \documentclass{article}
            \usepackage[utf8]{inputenc}
            \begin{document}
            Hello
            \end{document}
        ";
        assert_eq!(detect_engine(content), Engine::PdfLatex);
    }

    #[test]
    fn test_detect_xelatex() {
        let content = r"
            \documentclass{article}
            \usepackage{fontspec}
            \begin{document}
            Hello
            \end{document}
        ";
        assert_eq!(detect_engine(content), Engine::XeLatex);
    }

    #[test]
    fn test_detect_lualatex() {
        let content = r"
            \documentclass{article}
            \usepackage{luacode}
            \begin{document}
            Hello
            \end{document}
        ";
        assert_eq!(detect_engine(content), Engine::LuaLatex);
    }

    #[test]
    fn test_magic_comment() {
        let content = r"
            % !TEX program = xelatex
            \documentclass{article}
            \begin{document}
            Hello
            \end{document}
        ";
        assert_eq!(detect_engine(content), Engine::XeLatex);
    }
}

#[cfg(test)]
mod validator_tests {
    use texcraft::validator::{Diagnostic, Severity, ValidationResult};
    use texcraft::cli::config::ValidationConfig;
    use std::path::PathBuf;

    #[test]
    fn test_diagnostic_creation() {
        let diag = Diagnostic::error("Test error", 10, 5);
        assert_eq!(diag.severity, Severity::Error);
        assert_eq!(diag.line, 10);
        assert_eq!(diag.column, 5);
    }

    #[test]
    fn test_diagnostic_with_suggestion() {
        let diag = Diagnostic::warning("Test warning", 1, 1)
            .with_suggestion("Fix this");
        assert_eq!(diag.suggestion, Some("Fix this".to_string()));
    }

    #[test]
    fn test_validation_result() {
        let result = ValidationResult {
            file: PathBuf::from("test.tex"),
            diagnostics: vec![
                Diagnostic::error("Error 1", 1, 1),
                Diagnostic::warning("Warning 1", 2, 1),
                Diagnostic::error("Error 2", 3, 1),
            ],
        };

        assert_eq!(result.error_count(), 2);
        assert_eq!(result.warning_count(), 1);
        assert!(result.has_errors());
    }
}

#[cfg(test)]
mod template_tests {
    use texcraft::templates;

    #[test]
    fn test_list_templates() {
        let templates = templates::list_templates();
        assert!(!templates.is_empty());

        // Check for built-in templates
        let names: Vec<_> = templates.iter().map(|t| t.name.as_str()).collect();
        assert!(names.contains(&"article"));
        assert!(names.contains(&"ieee"));
        assert!(names.contains(&"beamer"));
    }

    #[test]
    fn test_get_article_template() {
        let template = templates::get_template("article");
        assert!(template.is_some());

        let template = template.unwrap();
        assert!(template.main_tex.contains(r"\documentclass"));
        assert!(template.main_tex.contains(r"\begin{document}"));
        assert!(template.main_tex.contains(r"\end{document}"));
    }

    #[test]
    fn test_get_beamer_template() {
        let template = templates::get_template("beamer");
        assert!(template.is_some());

        let template = template.unwrap();
        assert!(template.main_tex.contains(r"\documentclass{beamer}"));
        assert!(template.main_tex.contains(r"\begin{frame}"));
    }

    #[test]
    fn test_nonexistent_template() {
        let template = templates::get_template("nonexistent");
        assert!(template.is_none());
    }
}

#[cfg(test)]
mod completion_tests {
    use texcraft::completion::{CompletionContext, CompletionKind};
    use texcraft::parser::analysis::DocumentInfo;

    #[test]
    fn test_command_context() {
        let ctx = CompletionContext::from_position(r"\sec", 1, 4);
        assert!(ctx.is_command_context());
        assert_eq!(ctx.partial_command(), Some("\\sec"));
    }

    #[test]
    fn test_cite_context() {
        let ctx = CompletionContext::from_position(r"See \cite{smi", 1, 13);
        assert!(ctx.is_cite_context());
    }

    #[test]
    fn test_ref_context() {
        let ctx = CompletionContext::from_position(r"See Figure~\ref{fig:", 1, 20);
        assert!(ctx.is_ref_context());
    }

    #[test]
    fn test_package_context() {
        let ctx = CompletionContext::from_position(r"\usepackage{ams", 1, 15);
        assert!(ctx.is_package_context());
    }

    #[test]
    fn test_environment_context() {
        let ctx = CompletionContext::from_position(r"\begin{eq", 1, 9);
        assert!(ctx.is_environment_context());
    }
}

#[cfg(test)]
mod config_tests {
    use super::*;
    use texcraft::cli::config::Config;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.project.main, "main.tex");
        assert_eq!(config.project.engine, "auto");
        assert_eq!(config.preview.port, 3000);
        assert!(config.preview.open_browser);
    }

    #[test]
    fn test_config_save_load() {
        let temp = create_test_dir();
        let config_path = temp.path().join("texcraft.toml");

        let mut config = Config::default();
        config.project.name = "test-project".to_string();
        config.project.main = "paper.tex".to_string();
        config.preview.port = 8080;

        config.save(&config_path).expect("Failed to save config");

        let loaded = Config::load(&config_path).expect("Failed to load config");
        assert_eq!(loaded.project.name, "test-project");
        assert_eq!(loaded.project.main, "paper.tex");
        assert_eq!(loaded.preview.port, 8080);
    }
}
