//! CLI module - Command line interface definitions and handlers

pub mod commands;
pub mod config;

use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "texcraft")]
#[command(
    author,
    version,
    about = "A CLI-first LaTeX editing tool with live browser preview"
)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize a new LaTeX project
    Init {
        /// Template to use (e.g., article, ieee, acm, thesis, beamer)
        #[arg(short, long, default_value = "article")]
        template: String,

        /// Project name (defaults to current directory name)
        #[arg(short, long)]
        name: Option<String>,
    },

    /// Build the LaTeX document to PDF
    Build {
        /// Input .tex file (defaults to main.tex or configured main file)
        #[arg()]
        file: Option<PathBuf>,

        /// LaTeX engine to use
        #[arg(short, long, value_enum)]
        engine: Option<EngineArg>,

        /// Output directory
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Disable caching (force full rebuild)
        #[arg(long)]
        no_cache: bool,
    },

    /// Watch for changes and rebuild automatically with live preview
    Watch {
        /// Input .tex file (defaults to main.tex or configured main file)
        #[arg()]
        file: Option<PathBuf>,

        /// Port for the preview server
        #[arg(short, long, default_value = "3000")]
        port: u16,
    },

    /// Validate/lint the LaTeX document
    Check {
        /// Input .tex file (defaults to main.tex or configured main file)
        #[arg()]
        file: Option<PathBuf>,
    },

    /// Manage templates
    Templates {
        #[command(subcommand)]
        action: TemplateAction,
    },

    /// Get completions for editor integration
    Complete {
        /// Input .tex file
        #[arg(short, long)]
        file: PathBuf,

        /// Line number (1-indexed)
        #[arg(short, long)]
        line: usize,

        /// Column number (1-indexed)
        #[arg(short, long)]
        col: usize,
    },

    /// Export document to different formats
    Export {
        /// Input .tex file
        #[arg()]
        file: Option<PathBuf>,

        /// Output format
        #[arg(short, long, value_enum, default_value = "pdf")]
        format: ExportFormat,
    },

    /// Generate journal-specific tables, figures, and charts
    Journal {
        #[command(subcommand)]
        action: JournalAction,
    },

    /// AI-powered copilot for converting statistical output to LaTeX
    Copilot {
        #[command(subcommand)]
        action: CopilotAction,
    },

    /// Generate statistical table templates (no AI required)
    Stats {
        #[command(subcommand)]
        action: StatsAction,
    },
}

#[derive(Subcommand)]
pub enum TemplateAction {
    /// List available templates
    List,
    /// Add a custom template
    Add {
        /// Path to template directory
        path: PathBuf,
    },
    /// Remove a custom template
    Remove {
        /// Template name
        name: String,
    },
    /// Show template details
    Show {
        /// Template name
        name: String,
    },
}

#[derive(Subcommand)]
pub enum JournalAction {
    /// List supported journals
    List,
    /// Show style guide for a journal
    Info {
        /// Journal code (e.g., amj, smj, asq)
        journal: String,
    },
    /// Generate a table template for a journal
    Table {
        /// Journal code (e.g., amj, smj, asq)
        #[arg(short, long)]
        journal: String,
        /// Table type (descriptive, correlation, regression, hypothesis)
        #[arg(short, long, value_enum)]
        table_type: TableType,
        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Generate a figure template for a journal
    Figure {
        /// Journal code (e.g., amj, smj, asq)
        #[arg(short, long)]
        journal: String,
        /// Figure type (theoretical, empirical, mediation, moderation)
        #[arg(short, long, value_enum)]
        figure_type: FigureType,
        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Generate a chart/graph template for a journal
    Chart {
        /// Journal code (e.g., amj, smj, asq)
        #[arg(short, long)]
        journal: String,
        /// Chart type (bar, line, scatter, interaction)
        #[arg(short, long, value_enum)]
        chart_type: ChartType,
        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Generate a complete example document with all templates
    Example {
        /// Journal code (e.g., amj, smj, asq)
        #[arg(short, long)]
        journal: String,
        /// Output file
        #[arg(short, long)]
        output: PathBuf,
    },
    /// Generate the required preamble packages for a journal
    Preamble {
        /// Journal code (e.g., amj, smj, asq)
        journal: String,
    },
}

#[derive(Subcommand)]
pub enum CopilotAction {
    /// Process statistical output and generate LaTeX (one-shot)
    Process {
        /// Input file containing statistical output (or use stdin)
        #[arg(short, long)]
        input: Option<PathBuf>,

        /// Target journal for formatting (e.g., amj, smj, asr)
        #[arg(short, long)]
        journal: Option<String>,

        /// Output type: table, figure, both, or auto
        #[arg(short, long, value_enum, default_value = "auto")]
        output_type: CopilotOutputType,

        /// Output file (defaults to stdout)
        #[arg(short = 'f', long)]
        output_file: Option<PathBuf>,

        /// Additional context or instructions
        #[arg(short, long)]
        context: Option<String>,

        /// Disable streaming output
        #[arg(long)]
        no_stream: bool,
    },

    /// Start an interactive copilot session
    Interactive {
        /// Target journal for formatting (e.g., amj, smj, asr)
        #[arg(short, long)]
        journal: Option<String>,

        /// Disable streaming output
        #[arg(long)]
        no_stream: bool,
    },

    /// Explain statistical output without generating LaTeX
    Explain {
        /// Input file containing statistical output (or use stdin)
        #[arg(short, long)]
        input: Option<PathBuf>,

        /// Disable streaming output
        #[arg(long)]
        no_stream: bool,
    },
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum CopilotOutputType {
    /// Generate a LaTeX table
    Table,
    /// Generate a LaTeX figure (TikZ/pgfplots)
    Figure,
    /// Generate both table and figure
    Both,
    /// Let the copilot decide based on the data
    Auto,
}

#[derive(Subcommand)]
pub enum StatsAction {
    /// List all available statistical table templates
    List,

    /// Generate a template for a specific analysis type
    Template {
        /// Analysis type (e.g., regression, correlation, anova, ttest)
        #[arg()]
        analysis: String,

        /// Target journal for formatting
        #[arg(short, long)]
        journal: Option<String>,

        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Read statistical output from a file and prepare for formatting
    Format {
        /// Path to file containing statistical output (e.g., Stata .log, R output, etc.)
        #[arg()]
        input: PathBuf,

        /// Analysis type (auto-detected if not specified)
        #[arg(short, long)]
        analysis: Option<String>,

        /// Target journal for formatting
        #[arg(short, long)]
        journal: Option<String>,

        /// Output file for generated LaTeX (defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Open web-based form for creating statistical tables
    Form {
        /// Port for the form server
        #[arg(short, long, default_value = "3001")]
        port: u16,
    },

    /// Show guidance on formatting options
    Guide {
        /// Analysis type to get help for
        #[arg()]
        analysis: Option<String>,
    },
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum TableType {
    /// Descriptive statistics table
    Descriptive,
    /// Correlation matrix
    Correlation,
    /// Regression results
    Regression,
    /// Hypothesis summary
    Hypothesis,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum FigureType {
    /// Theoretical model
    Theoretical,
    /// Empirical/SEM model
    Empirical,
    /// Mediation model
    Mediation,
    /// Moderation plot
    Moderation,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum ChartType {
    /// Bar chart
    Bar,
    /// Line graph
    Line,
    /// Scatter plot
    Scatter,
    /// Interaction plot
    Interaction,
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum EngineArg {
    Pdflatex,
    Xelatex,
    Lualatex,
    Auto,
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum)]
pub enum ExportFormat {
    Pdf,
    Html,
    Docx,
}

impl From<EngineArg> for crate::compiler::Engine {
    fn from(arg: EngineArg) -> Self {
        match arg {
            EngineArg::Pdflatex => crate::compiler::Engine::PdfLatex,
            EngineArg::Xelatex => crate::compiler::Engine::XeLatex,
            EngineArg::Lualatex => crate::compiler::Engine::LuaLatex,
            EngineArg::Auto => crate::compiler::Engine::Auto,
        }
    }
}
