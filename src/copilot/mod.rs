//! Claude Copilot for adaptive statistical table generation
//!
//! This module provides an AI-powered copilot that can interpret statistical
//! output from R, Stata, SPSS, Python and generate journal-compliant LaTeX
//! tables, figures, and charts.

#![allow(dead_code)]

pub mod api;
pub mod prompt;
pub mod session;

use anyhow::{Context, Result};
use std::path::Path;

use crate::journals::Journal;

pub use session::CopilotSession;

/// Configuration for the copilot
#[derive(Debug, Clone)]
pub struct CopilotConfig {
    /// Target journal for formatting
    pub journal: Option<Journal>,
    /// API key for Claude (defaults to ANTHROPIC_API_KEY env var)
    pub api_key: Option<String>,
    /// Model to use (defaults to claude-sonnet-4-20250514)
    pub model: String,
    /// Maximum tokens in response
    pub max_tokens: usize,
    /// Whether to stream responses
    pub stream: bool,
}

impl Default for CopilotConfig {
    fn default() -> Self {
        Self {
            journal: None,
            api_key: None,
            model: "claude-sonnet-4-20250514".to_string(),
            max_tokens: 4096,
            stream: true,
        }
    }
}

impl CopilotConfig {
    pub fn with_journal(mut self, journal: Journal) -> Self {
        self.journal = Some(journal);
        self
    }

    pub fn with_api_key(mut self, key: String) -> Self {
        self.api_key = Some(key);
        self
    }

    /// Get the API key, checking config first, then environment
    pub fn get_api_key(&self) -> Result<String> {
        if let Some(ref key) = self.api_key {
            return Ok(key.clone());
        }
        std::env::var("ANTHROPIC_API_KEY")
            .context("ANTHROPIC_API_KEY not set. Set it in your environment or use --api-key")
    }
}

/// Output type for generated content
#[derive(Debug, Clone)]
pub enum OutputType {
    /// LaTeX table
    Table,
    /// LaTeX figure (TikZ/pgfplots)
    Figure,
    /// Both table and figure
    Both,
    /// Let Claude decide based on the data
    Auto,
}

impl std::str::FromStr for OutputType {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "table" => Ok(OutputType::Table),
            "figure" | "chart" | "plot" => Ok(OutputType::Figure),
            "both" => Ok(OutputType::Both),
            "auto" => Ok(OutputType::Auto),
            _ => anyhow::bail!(
                "Unknown output type: {}. Use: table, figure, both, or auto",
                s
            ),
        }
    }
}

/// Request for the copilot
#[derive(Debug, Clone)]
pub struct CopilotRequest {
    /// The statistical output to interpret
    pub input: String,
    /// Source of the input (R, Stata, SPSS, Python, or auto-detect)
    pub source: Option<String>,
    /// Desired output type
    pub output_type: OutputType,
    /// Additional context or instructions
    pub context: Option<String>,
    /// Previous conversation for refinement
    pub history: Vec<(String, String)>,
}

impl CopilotRequest {
    pub fn new(input: impl Into<String>) -> Self {
        Self {
            input: input.into(),
            source: None,
            output_type: OutputType::Auto,
            context: None,
            history: Vec::new(),
        }
    }

    pub fn with_source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    pub fn with_output_type(mut self, output_type: OutputType) -> Self {
        self.output_type = output_type;
        self
    }

    pub fn with_context(mut self, context: impl Into<String>) -> Self {
        self.context = Some(context.into());
        self
    }

    pub fn with_history(mut self, history: Vec<(String, String)>) -> Self {
        self.history = history;
        self
    }
}

/// Response from the copilot
#[derive(Debug, Clone)]
pub struct CopilotResponse {
    /// The generated LaTeX code
    pub latex: String,
    /// Explanation of what was generated
    pub explanation: String,
    /// Detected statistical test type
    pub test_type: Option<String>,
    /// Suggestions for improvements
    pub suggestions: Vec<String>,
}

/// Read statistical output from a file
pub fn read_input_file(path: &Path) -> Result<String> {
    // Handle different file types
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");

    match extension.to_lowercase().as_str() {
        "json" => {
            // Pretty-print JSON for better Claude understanding
            let content = std::fs::read_to_string(path)?;
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                Ok(serde_json::to_string_pretty(&json)?)
            } else {
                Ok(content)
            }
        }
        "csv" => {
            // Read CSV and format nicely
            let content = std::fs::read_to_string(path)?;
            Ok(format!("CSV Data:\n{}", content))
        }
        "rds" | "rdata" => {
            anyhow::bail!(
                "R binary files (.rds, .RData) cannot be read directly. \
                Please export to CSV or text format first:\n\
                  write.csv(results, 'results.csv')\n\
                  sink('results.txt'); print(summary(model)); sink()"
            )
        }
        "dta" => {
            anyhow::bail!(
                "Stata .dta files cannot be read directly. \
                Please export results to text format:\n\
                  estout using results.txt, cells(b se t p)"
            )
        }
        "sav" => {
            anyhow::bail!(
                "SPSS .sav files cannot be read directly. \
                Please export output to text format from SPSS."
            )
        }
        _ => {
            // Assume text file - read with lossy UTF-8 for compatibility
            let bytes = std::fs::read(path)?;
            Ok(String::from_utf8_lossy(&bytes).into_owned())
        }
    }
}

/// Detect the statistical software from output format
pub fn detect_source(content: &str) -> Option<&'static str> {
    let content_lower = content.to_lowercase();

    // R indicators
    if content.contains("Coefficients:")
        && content.contains("Estimate")
        && content.contains("Std. Error")
    {
        return Some("R (lm/glm)");
    }
    if content.contains("lme4") || content.contains("Linear mixed model") {
        return Some("R (lme4)");
    }
    if content.contains("lavaan") || content.contains("Latent Variables:") {
        return Some("R (lavaan SEM)");
    }
    if content.contains("brms") || content.contains("Family: ") && content.contains("Draws:") {
        return Some("R (brms Bayesian)");
    }
    if content.contains("anova(")
        || (content.contains("Df") && content.contains("Sum Sq") && content.contains("F value"))
    {
        return Some("R (ANOVA)");
    }

    // Stata indicators
    if content.contains("Source |") && content.contains("SS") && content.contains("MS") {
        return Some("Stata");
    }
    if content.contains(". reg ") || content.contains(". regress ") {
        return Some("Stata (regress)");
    }
    if content.contains(". xtmixed") || content.contains(". mixed") {
        return Some("Stata (mixed)");
    }
    if content.contains(". sem ") || content.contains("Structural equation model") {
        return Some("Stata (SEM)");
    }

    // SPSS indicators
    if content_lower.contains("spss") || content.contains("IBM SPSS") {
        return Some("SPSS");
    }
    if content.contains("Coefficients^a") || content.contains("ANOVA^") {
        return Some("SPSS");
    }

    // Python indicators
    if content.contains("statsmodels") || content.contains("OLS Regression Results") {
        return Some("Python (statsmodels)");
    }
    if content.contains("sklearn") || content.contains("scikit-learn") {
        return Some("Python (scikit-learn)");
    }
    if content.contains("pymc") || content.contains("PyMC") {
        return Some("Python (PyMC Bayesian)");
    }

    // SAS indicators
    if content.contains("The SAS System") || content.contains("PROC ") {
        return Some("SAS");
    }

    // Mplus indicators
    if content.contains("Mplus VERSION") || content.contains("STDYX Standardization") {
        return Some("Mplus");
    }

    // Generic statistical output
    if content.contains("p-value")
        || content.contains("p value")
        || content.contains("coefficient")
        || content.contains("standard error")
    {
        return Some("Statistical Output");
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_r_lm() {
        let output = r#"
Coefficients:
            Estimate Std. Error t value Pr(>|t|)
(Intercept)   3.0001     0.4111   7.298 4.42e-10 ***
x1            0.5012     0.0523   9.583  < 2e-16 ***
        "#;
        assert_eq!(detect_source(output), Some("R (lm/glm)"));
    }

    #[test]
    fn test_detect_stata() {
        let output = r#"
      Source |       SS           df       MS      Number of obs   =       100
-------------+----------------------------------   F(2, 97)        =     45.23
       Model |  234.5678         2  117.28390   Prob > F        =    0.0000
    Residual |  251.4322        97  2.5921876   R-squared       =    0.4826
        "#;
        assert_eq!(detect_source(output), Some("Stata"));
    }

    #[test]
    fn test_detect_python_statsmodels() {
        let output = r#"
                            OLS Regression Results
==============================================================================
Dep. Variable:                      y   R-squared:                       0.483
Model:                            OLS   Adj. R-squared:                  0.478
        "#;
        assert_eq!(detect_source(output), Some("Python (statsmodels)"));
    }

    #[test]
    fn test_output_type_parsing() {
        assert!(matches!(
            "table".parse::<OutputType>().unwrap(),
            OutputType::Table
        ));
        assert!(matches!(
            "figure".parse::<OutputType>().unwrap(),
            OutputType::Figure
        ));
        assert!(matches!(
            "auto".parse::<OutputType>().unwrap(),
            OutputType::Auto
        ));
    }
}
