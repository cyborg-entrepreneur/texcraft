//! Journal-specific formatting module
//!
//! This module provides templates and formatting guidelines for tables, figures,
//! charts, and graphs that match the style guides of major management journals.

#![allow(clippy::upper_case_acronyms)]

pub mod styles;
pub mod templates;

use serde::{Deserialize, Serialize};

/// Supported academic journals
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Journal {
    /// Academy of Management Review
    AMR,
    /// Academy of Management Journal
    AMJ,
    /// Academy of Management Discoveries
    AMD,
    /// Journal of Management
    JOM,
    /// Journal of Management Studies
    JMS,
    /// Strategic Management Journal
    SMJ,
    /// Strategic Entrepreneurship Journal
    SEJ,
    /// Journal of Business Venturing
    JBV,
    /// Entrepreneurship Theory & Practice
    ETP,
    /// Small Business Economics
    SBE,
    /// Management Science
    MS,
    /// Organization Science
    OS,
    /// Administrative Science Quarterly
    ASQ,
    /// Journal of International Business Studies
    JIBS,
}

impl Journal {
    /// Get the full name of the journal
    pub fn full_name(&self) -> &'static str {
        match self {
            Journal::AMR => "Academy of Management Review",
            Journal::AMJ => "Academy of Management Journal",
            Journal::AMD => "Academy of Management Discoveries",
            Journal::JOM => "Journal of Management",
            Journal::JMS => "Journal of Management Studies",
            Journal::SMJ => "Strategic Management Journal",
            Journal::SEJ => "Strategic Entrepreneurship Journal",
            Journal::JBV => "Journal of Business Venturing",
            Journal::ETP => "Entrepreneurship Theory & Practice",
            Journal::SBE => "Small Business Economics",
            Journal::MS => "Management Science",
            Journal::OS => "Organization Science",
            Journal::ASQ => "Administrative Science Quarterly",
            Journal::JIBS => "Journal of International Business Studies",
        }
    }

    /// Get the short code for the journal
    pub fn code(&self) -> &'static str {
        match self {
            Journal::AMR => "amr",
            Journal::AMJ => "amj",
            Journal::AMD => "amd",
            Journal::JOM => "jom",
            Journal::JMS => "jms",
            Journal::SMJ => "smj",
            Journal::SEJ => "sej",
            Journal::JBV => "jbv",
            Journal::ETP => "etp",
            Journal::SBE => "sbe",
            Journal::MS => "ms",
            Journal::OS => "os",
            Journal::ASQ => "asq",
            Journal::JIBS => "jibs",
        }
    }

    /// Parse a journal from its code
    pub fn from_code(code: &str) -> Option<Self> {
        match code.to_lowercase().as_str() {
            "amr" => Some(Journal::AMR),
            "amj" => Some(Journal::AMJ),
            "amd" => Some(Journal::AMD),
            "jom" => Some(Journal::JOM),
            "jms" => Some(Journal::JMS),
            "smj" => Some(Journal::SMJ),
            "sej" => Some(Journal::SEJ),
            "jbv" => Some(Journal::JBV),
            "etp" => Some(Journal::ETP),
            "sbe" => Some(Journal::SBE),
            "ms" | "mansci" => Some(Journal::MS),
            "os" | "orgsci" => Some(Journal::OS),
            "asq" => Some(Journal::ASQ),
            "jibs" => Some(Journal::JIBS),
            _ => None,
        }
    }

    /// Get all available journals
    #[allow(dead_code)]
    pub fn all() -> Vec<Self> {
        vec![
            Journal::AMR,
            Journal::AMJ,
            Journal::AMD,
            Journal::JOM,
            Journal::JMS,
            Journal::SMJ,
            Journal::SEJ,
            Journal::JBV,
            Journal::ETP,
            Journal::SBE,
            Journal::MS,
            Journal::OS,
            Journal::ASQ,
            Journal::JIBS,
        ]
    }

    /// Get the citation style for this journal
    pub fn citation_style(&self) -> &'static str {
        match self {
            Journal::AMR | Journal::AMJ | Journal::AMD => "AOM",
            Journal::JOM => "APA",
            Journal::JMS => "Harvard",
            Journal::SMJ | Journal::SEJ => "APA 7th",
            Journal::JBV => "APA",
            Journal::ETP => "APA",
            Journal::SBE => "APA",
            Journal::MS | Journal::OS => "INFORMS",
            Journal::ASQ => "APA",
            Journal::JIBS => "APA",
        }
    }

    /// Get the publisher
    pub fn publisher(&self) -> &'static str {
        match self {
            Journal::AMR | Journal::AMJ | Journal::AMD => "Academy of Management",
            Journal::JOM | Journal::ETP | Journal::ASQ => "SAGE",
            Journal::JMS | Journal::SMJ | Journal::SEJ => "Wiley",
            Journal::JBV => "Elsevier",
            Journal::SBE | Journal::JIBS => "Springer",
            Journal::MS | Journal::OS => "INFORMS",
        }
    }
}

impl std::fmt::Display for Journal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.full_name(), self.code().to_uppercase())
    }
}

/// Journal style configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalStyle {
    pub journal: Journal,
    pub table_style: TableStyle,
    pub figure_style: FigureStyle,
    pub general_style: GeneralStyle,
}

/// Table formatting style
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableStyle {
    /// Use booktabs for professional tables
    pub use_booktabs: bool,
    /// Number format (e.g., "2" for 2 decimal places)
    pub decimal_places: u8,
    /// Correlation placement ("lower-left" or "full")
    pub correlation_placement: String,
    /// Font size for tables
    pub font_size: String,
    /// Use single or double spacing
    pub spacing: String,
    /// Table numbering style (Arabic or Roman)
    pub numbering: String,
    /// Notes style (superscript letters, asterisks, etc.)
    pub notes_style: String,
    /// Significance notation
    pub significance_style: String,
}

/// Figure formatting style
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FigureStyle {
    /// Allow color in figures
    pub allow_color: bool,
    /// Preferred format (TIF, JPEG, EPS, PDF)
    pub preferred_format: String,
    /// Minimum resolution in DPI
    pub min_resolution: u32,
    /// Caption position ("below" or "above")
    pub caption_position: String,
    /// Numbering style (Arabic or Roman)
    pub numbering: String,
    /// Line weight recommendation
    pub line_weight: String,
}

/// General manuscript style
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralStyle {
    /// Font family
    pub font: String,
    /// Font size
    pub font_size: u8,
    /// Line spacing
    pub line_spacing: String,
    /// Margin size
    pub margins: String,
    /// Page limit (0 = no limit)
    pub page_limit: u32,
    /// Number format style (American/European)
    pub number_style: String,
}

impl JournalStyle {
    /// Get the style configuration for a journal
    pub fn for_journal(journal: Journal) -> Self {
        styles::get_journal_style(journal)
    }
}

/// List all journals with their descriptions
pub fn list_journals() -> Vec<(Journal, &'static str)> {
    vec![
        (Journal::AMR, "Theory development in management"),
        (Journal::AMJ, "Empirical research in management"),
        (Journal::AMD, "Phenomenon-driven research"),
        (Journal::JOM, "Comprehensive management research"),
        (Journal::JMS, "International management research"),
        (Journal::SMJ, "Strategic management research"),
        (Journal::SEJ, "Strategic entrepreneurship research"),
        (Journal::JBV, "Entrepreneurship and new ventures"),
        (Journal::ETP, "Entrepreneurship theory and practice"),
        (Journal::SBE, "Small business and economics"),
        (Journal::MS, "Management science and operations"),
        (Journal::OS, "Organization theory and behavior"),
        (Journal::ASQ, "Organization studies (top-tier)"),
        (Journal::JIBS, "International business research"),
    ]
}
