//! texcraft library - LaTeX editing and compilation tools
//!
//! This library provides the core functionality for the texcraft CLI tool,
//! including LaTeX parsing, compilation, validation, and live preview.

pub mod cli;
pub mod compiler;
pub mod completion;
pub mod copilot;
pub mod journals;
pub mod parser;
pub mod server;
pub mod stats;
pub mod synctex;
pub mod templates;
pub mod validator;

pub use compiler::Engine;
pub use journals::Journal;
pub use parser::{Ast, Lexer, Token};
pub use templates::Template;
pub use validator::{Diagnostic, ValidationResult};
