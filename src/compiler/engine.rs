//! LaTeX engine detection and management

use lazy_static::lazy_static;
use regex::Regex;
use std::fmt;
use std::process::Command;

/// Available LaTeX engines
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    /// pdflatex - Traditional LaTeX with PDF output
    PdfLatex,
    /// xelatex - Unicode and modern font support
    XeLatex,
    /// lualatex - Lua scripting support
    LuaLatex,
    /// Auto-detect the best engine
    Auto,
}

impl fmt::Display for Engine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Engine::PdfLatex => write!(f, "pdflatex"),
            Engine::XeLatex => write!(f, "xelatex"),
            Engine::LuaLatex => write!(f, "lualatex"),
            Engine::Auto => write!(f, "auto"),
        }
    }
}

impl Engine {
    /// Get the command name for this engine
    pub fn command(&self) -> &str {
        match self {
            Engine::PdfLatex => "pdflatex",
            Engine::XeLatex => "xelatex",
            Engine::LuaLatex => "lualatex",
            Engine::Auto => "pdflatex", // Default fallback
        }
    }

    /// Check if this engine is available on the system
    pub fn is_available(&self) -> bool {
        Command::new(self.command())
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
}

lazy_static! {
    // Magic comment pattern: % !TEX program = <engine>
    static ref MAGIC_COMMENT: Regex = Regex::new(r"(?i)%\s*!TEX\s+program\s*=\s*(\w+)").unwrap();

    // Packages that require XeLaTeX or LuaLaTeX
    static ref UNICODE_PACKAGES: Regex = Regex::new(r"\\usepackage\s*(?:\[[^\]]*\])?\s*\{(?:fontspec|unicode-math|polyglossia)\}").unwrap();

    // Packages that specifically require LuaLaTeX
    static ref LUA_PACKAGES: Regex = Regex::new(r"\\usepackage\s*(?:\[[^\]]*\])?\s*\{(?:luacode|luatexbase|luaotfload)\}").unwrap();

    // Traditional inputenc usage
    static ref INPUTENC: Regex = Regex::new(r"\\usepackage\s*\[utf8\]\s*\{inputenc\}").unwrap();
}

/// Detect the best engine for a document based on its content
pub fn detect_engine(content: &str) -> Engine {
    // 1. Check for magic comment
    if let Some(captures) = MAGIC_COMMENT.captures(content) {
        let engine_str = captures[1].to_lowercase();
        match engine_str.as_str() {
            "pdflatex" => return Engine::PdfLatex,
            "xelatex" => return Engine::XeLatex,
            "lualatex" => return Engine::LuaLatex,
            _ => {} // Unknown engine, continue detection
        }
    }

    // 2. Check for packages that require specific engines
    if LUA_PACKAGES.is_match(content) {
        return Engine::LuaLatex;
    }

    if UNICODE_PACKAGES.is_match(content) {
        // Prefer XeLaTeX for fontspec/unicode-math unless LuaTeX is required
        return Engine::XeLatex;
    }

    // 3. Check for traditional inputenc with utf8 (suggests pdflatex)
    if INPUTENC.is_match(content) {
        return Engine::PdfLatex;
    }

    // 4. Default to pdflatex
    Engine::PdfLatex
}

/// Check which LaTeX engines are available on the system
pub fn available_engines() -> Vec<Engine> {
    let engines = [Engine::PdfLatex, Engine::XeLatex, Engine::LuaLatex];
    engines.into_iter().filter(|e| e.is_available()).collect()
}

/// Get the best available engine that matches the requirement
#[allow(dead_code)]
pub fn resolve_engine(preferred: Engine) -> Option<Engine> {
    if preferred == Engine::Auto {
        // Return the most capable available engine
        if Engine::LuaLatex.is_available() {
            Some(Engine::LuaLatex)
        } else if Engine::XeLatex.is_available() {
            Some(Engine::XeLatex)
        } else if Engine::PdfLatex.is_available() {
            Some(Engine::PdfLatex)
        } else {
            None
        }
    } else if preferred.is_available() {
        Some(preferred)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_magic_comment_detection() {
        let content = "% !TEX program = xelatex\n\\documentclass{article}";
        assert_eq!(detect_engine(content), Engine::XeLatex);

        let content = "% !TEX program = lualatex\n\\documentclass{article}";
        assert_eq!(detect_engine(content), Engine::LuaLatex);
    }

    #[test]
    fn test_fontspec_detection() {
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
    fn test_luacode_detection() {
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
    fn test_inputenc_detection() {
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
    fn test_default_engine() {
        let content = r"
            \documentclass{article}
            \begin{document}
            Hello
            \end{document}
        ";
        assert_eq!(detect_engine(content), Engine::PdfLatex);
    }
}
