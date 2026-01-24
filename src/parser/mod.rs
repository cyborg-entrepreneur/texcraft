//! LaTeX parser module - Tokenization and AST construction
//!
//! This module provides public API for parsing LaTeX documents.
//! Some items are exported for external consumers but not used internally.

pub mod analysis;
pub mod ast;
pub mod lexer;

#[allow(unused_imports)]
pub use ast::{Ast, Node, NodeKind};
#[allow(unused_imports)]
pub use lexer::{Lexer, Token, TokenKind};

use anyhow::Result;

/// Parse a LaTeX document into an AST
#[allow(dead_code)]
pub fn parse(content: &str) -> Result<Ast> {
    let lexer = Lexer::new(content);
    let tokens: Vec<Token> = lexer.collect();
    ast::build_ast(&tokens)
}

/// Extract all labels from a document
#[allow(dead_code)]
pub fn extract_labels(content: &str) -> Vec<String> {
    analysis::extract_labels(content)
}

/// Extract all citations from a document
#[allow(dead_code)]
pub fn extract_citations(content: &str) -> Vec<String> {
    analysis::extract_citations(content)
}

/// Extract all references from a document
#[allow(dead_code)]
pub fn extract_refs(content: &str) -> Vec<String> {
    analysis::extract_refs(content)
}

/// Extract all packages used in a document
#[allow(dead_code)]
pub fn extract_packages(content: &str) -> Vec<String> {
    analysis::extract_packages(content)
}
