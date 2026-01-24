//! LaTeX AST - Abstract Syntax Tree representation
//!
//! This module provides a full AST for LaTeX documents. It is designed
//! for future use by advanced features like refactoring and transformations.

#![allow(dead_code)]

use super::lexer::{Token, TokenKind};
use anyhow::Result;

/// The root AST node for a LaTeX document
#[derive(Debug, Clone)]
pub struct Ast {
    pub nodes: Vec<Node>,
    pub preamble: Option<Preamble>,
}

/// A node in the LaTeX AST
#[derive(Debug, Clone)]
pub struct Node {
    pub kind: NodeKind,
    pub line: usize,
    pub column: usize,
    pub children: Vec<Node>,
}

/// Types of nodes in the AST
#[derive(Debug, Clone, PartialEq)]
pub enum NodeKind {
    /// Document root
    Document,
    /// A LaTeX command with its name
    Command(String),
    /// An environment with its name
    Environment(String),
    /// A group enclosed in braces
    Group,
    /// Optional argument in brackets
    OptionalArg,
    /// Plain text content
    Text(String),
    /// Math mode content (inline or display)
    Math { display: bool },
    /// A comment
    Comment(String),
    /// Whitespace
    Whitespace,
    /// A paragraph break (blank line)
    ParBreak,
}

/// Document preamble information
#[derive(Debug, Clone, Default)]
pub struct Preamble {
    pub document_class: Option<String>,
    pub packages: Vec<PackageUse>,
    pub title: Option<String>,
    pub author: Option<String>,
    pub date: Option<String>,
}

/// A package use declaration
#[derive(Debug, Clone)]
pub struct PackageUse {
    pub name: String,
    pub options: Vec<String>,
}

impl Ast {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            preamble: None,
        }
    }

    /// Find all nodes of a specific kind
    pub fn find_all(&self, predicate: impl Fn(&NodeKind) -> bool) -> Vec<&Node> {
        let mut results = Vec::new();
        for node in &self.nodes {
            Self::find_in_node(node, &predicate, &mut results);
        }
        results
    }

    fn find_in_node<'a>(
        node: &'a Node,
        predicate: &impl Fn(&NodeKind) -> bool,
        results: &mut Vec<&'a Node>,
    ) {
        if predicate(&node.kind) {
            results.push(node);
        }
        for child in &node.children {
            Self::find_in_node(child, predicate, results);
        }
    }

    /// Get all environments in the document
    pub fn environments(&self) -> Vec<(&str, &Node)> {
        self.find_all(|k| matches!(k, NodeKind::Environment(_)))
            .into_iter()
            .filter_map(|n| {
                if let NodeKind::Environment(name) = &n.kind {
                    Some((name.as_str(), n))
                } else {
                    None
                }
            })
            .collect()
    }

    /// Get all commands in the document
    pub fn commands(&self) -> Vec<(&str, &Node)> {
        self.find_all(|k| matches!(k, NodeKind::Command(_)))
            .into_iter()
            .filter_map(|n| {
                if let NodeKind::Command(name) = &n.kind {
                    Some((name.as_str(), n))
                } else {
                    None
                }
            })
            .collect()
    }
}

impl Default for Ast {
    fn default() -> Self {
        Self::new()
    }
}

/// Build an AST from a sequence of tokens
/// Maximum nesting depth for groups, environments, and braces.
/// This is set conservatively to prevent stack overflow on systems with limited stack size.
const MAX_NESTING_DEPTH: usize = 200;

pub fn build_ast(tokens: &[Token]) -> Result<Ast> {
    let mut ast = Ast::new();
    let mut parser = AstBuilder::new(tokens);
    ast.nodes = parser.parse_nodes(0)?;
    ast.preamble = parser.extract_preamble(&ast.nodes);
    Ok(ast)
}

struct AstBuilder<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> AstBuilder<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        Self { tokens, pos: 0 }
    }

    fn check_depth(&self, depth: usize, token: &Token) -> Result<()> {
        if depth > MAX_NESTING_DEPTH {
            anyhow::bail!(
                "Maximum nesting depth ({}) exceeded at line {}, column {}. \
                This may indicate malformed LaTeX or a parsing issue.",
                MAX_NESTING_DEPTH,
                token.line,
                token.column
            );
        }
        Ok(())
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) -> Option<&Token> {
        let token = self.tokens.get(self.pos)?;
        self.pos += 1;
        Some(token)
    }

    fn parse_nodes(&mut self, depth: usize) -> Result<Vec<Node>> {
        let mut nodes = Vec::new();

        while let Some(token) = self.peek() {
            if token.kind == TokenKind::Eof {
                break;
            }
            if token.kind == TokenKind::EndEnv {
                // End of current environment
                break;
            }
            if token.kind == TokenKind::CloseBrace {
                // End of current group
                break;
            }
            if token.kind == TokenKind::CloseBracket {
                // End of optional argument
                break;
            }

            if let Some(node) = self.parse_node(depth)? {
                nodes.push(node);
            }
        }

        Ok(nodes)
    }

    fn parse_node(&mut self, depth: usize) -> Result<Option<Node>> {
        let token = match self.peek() {
            Some(t) => t.clone(),
            None => return Ok(None),
        };

        match token.kind {
            TokenKind::Command => {
                self.advance();
                Ok(Some(self.parse_command(&token, depth)?))
            }
            TokenKind::BeginEnv => {
                self.advance();
                Ok(Some(self.parse_environment(&token, depth)?))
            }
            TokenKind::OpenBrace => {
                self.advance();
                self.check_depth(depth + 1, &token)?;
                Ok(Some(self.parse_group(&token, depth + 1)?))
            }
            TokenKind::OpenBracket => {
                self.advance();
                self.check_depth(depth + 1, &token)?;
                Ok(Some(self.parse_optional_arg(&token, depth + 1)?))
            }
            TokenKind::MathDelim => {
                self.advance();
                Ok(Some(self.parse_math(&token, depth)?))
            }
            TokenKind::Comment => {
                self.advance();
                Ok(Some(Node {
                    kind: NodeKind::Comment(token.value.clone()),
                    line: token.line,
                    column: token.column,
                    children: Vec::new(),
                }))
            }
            TokenKind::Text => {
                self.advance();
                Ok(Some(Node {
                    kind: NodeKind::Text(token.value.clone()),
                    line: token.line,
                    column: token.column,
                    children: Vec::new(),
                }))
            }
            TokenKind::Whitespace => {
                self.advance();
                Ok(Some(Node {
                    kind: NodeKind::Whitespace,
                    line: token.line,
                    column: token.column,
                    children: Vec::new(),
                }))
            }
            TokenKind::Newline => {
                self.advance();
                // Check for paragraph break (two newlines)
                if let Some(next) = self.peek() {
                    if next.kind == TokenKind::Newline {
                        self.advance();
                        return Ok(Some(Node {
                            kind: NodeKind::ParBreak,
                            line: token.line,
                            column: token.column,
                            children: Vec::new(),
                        }));
                    }
                }
                Ok(Some(Node {
                    kind: NodeKind::Whitespace,
                    line: token.line,
                    column: token.column,
                    children: Vec::new(),
                }))
            }
            TokenKind::Special => {
                self.advance();
                Ok(Some(Node {
                    kind: NodeKind::Text(token.value.clone()),
                    line: token.line,
                    column: token.column,
                    children: Vec::new(),
                }))
            }
            _ => {
                self.advance();
                Ok(None)
            }
        }
    }

    fn parse_command(&mut self, token: &Token, depth: usize) -> Result<Node> {
        let mut node = Node {
            kind: NodeKind::Command(token.value.clone()),
            line: token.line,
            column: token.column,
            children: Vec::new(),
        };

        // Parse optional arguments and required arguments
        loop {
            let next = match self.peek() {
                Some(t) => t.clone(),
                None => break,
            };
            match next.kind {
                TokenKind::OpenBracket => {
                    self.advance();
                    self.check_depth(depth + 1, &next)?;
                    node.children
                        .push(self.parse_optional_arg(&next, depth + 1)?);
                }
                TokenKind::OpenBrace => {
                    self.advance();
                    self.check_depth(depth + 1, &next)?;
                    node.children.push(self.parse_group(&next, depth + 1)?);
                }
                TokenKind::Whitespace => {
                    // Skip whitespace between command and arguments
                    self.advance();
                }
                _ => break,
            }
        }

        Ok(node)
    }

    fn parse_environment(&mut self, token: &Token, depth: usize) -> Result<Node> {
        // Parse the environment name
        let env_name = self.parse_brace_content()?;

        let mut node = Node {
            kind: NodeKind::Environment(env_name),
            line: token.line,
            column: token.column,
            children: Vec::new(),
        };

        // Check depth for environment content
        self.check_depth(depth + 1, token)?;

        // Parse environment content until \end
        node.children = self.parse_nodes(depth + 1)?;

        // Consume \end{...}
        if let Some(end_token) = self.peek() {
            if end_token.kind == TokenKind::EndEnv {
                self.advance();
                self.parse_brace_content()?; // Consume the environment name
            }
        }

        Ok(node)
    }

    fn parse_group(&mut self, token: &Token, depth: usize) -> Result<Node> {
        let mut node = Node {
            kind: NodeKind::Group,
            line: token.line,
            column: token.column,
            children: Vec::new(),
        };

        node.children = self.parse_nodes(depth)?;

        // Consume closing brace
        if let Some(close) = self.peek() {
            if close.kind == TokenKind::CloseBrace {
                self.advance();
            }
        }

        Ok(node)
    }

    fn parse_optional_arg(&mut self, token: &Token, depth: usize) -> Result<Node> {
        let mut node = Node {
            kind: NodeKind::OptionalArg,
            line: token.line,
            column: token.column,
            children: Vec::new(),
        };

        node.children = self.parse_nodes(depth)?;

        // Consume closing bracket
        if let Some(close) = self.peek() {
            if close.kind == TokenKind::CloseBracket {
                self.advance();
            }
        }

        Ok(node)
    }

    fn parse_math(&mut self, token: &Token, depth: usize) -> Result<Node> {
        let display = token.value == "$$";

        let mut node = Node {
            kind: NodeKind::Math { display },
            line: token.line,
            column: token.column,
            children: Vec::new(),
        };

        // Parse until matching delimiter
        let delimiter = &token.value;
        let mut found_closing = false;
        while let Some(t) = self.peek() {
            if t.kind == TokenKind::Eof {
                break;
            }
            if t.kind == TokenKind::MathDelim && &t.value == delimiter {
                self.advance();
                found_closing = true;
                break;
            }
            if let Some(child) = self.parse_node(depth)? {
                node.children.push(child);
            }
        }

        // Warn about unclosed math mode
        if !found_closing {
            anyhow::bail!(
                "Unclosed math mode starting at line {}, column {} (expected closing '{}')",
                token.line,
                token.column,
                delimiter
            );
        }

        Ok(node)
    }

    fn parse_brace_content(&mut self) -> Result<String> {
        // Use same limit as the main parser for consistency
        let mut content = String::new();

        // Skip whitespace
        while let Some(t) = self.peek() {
            if t.kind == TokenKind::Whitespace {
                self.advance();
            } else {
                break;
            }
        }

        // Expect opening brace
        if let Some(t) = self.peek() {
            if t.kind == TokenKind::OpenBrace {
                self.advance();
            }
        }

        // Read until closing brace
        let mut depth = 1usize;
        while let Some(t) = self.advance() {
            match t.kind {
                TokenKind::OpenBrace => {
                    depth += 1;
                    if depth > MAX_NESTING_DEPTH {
                        anyhow::bail!(
                            "Maximum brace nesting depth ({}) exceeded at line {}, column {}. \
                            This may indicate malformed LaTeX or a parsing issue.",
                            MAX_NESTING_DEPTH,
                            t.line,
                            t.column
                        );
                    }
                }
                TokenKind::CloseBrace => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            if depth > 0 {
                content.push_str(&t.value);
            }
        }

        Ok(content)
    }

    fn extract_preamble(&self, nodes: &[Node]) -> Option<Preamble> {
        let mut preamble = Preamble::default();
        let mut found_any = false;

        for node in nodes {
            if let NodeKind::Command(name) = &node.kind {
                match name.as_str() {
                    "\\documentclass" => {
                        if let Some(arg) = node.children.first() {
                            preamble.document_class = Some(self.extract_text(arg));
                            found_any = true;
                        }
                    }
                    "\\usepackage" => {
                        let options = node
                            .children
                            .iter()
                            .find(|c| matches!(c.kind, NodeKind::OptionalArg))
                            .map(|c| self.extract_text(c))
                            .unwrap_or_default();
                        let name = node
                            .children
                            .iter()
                            .find(|c| matches!(c.kind, NodeKind::Group))
                            .map(|c| self.extract_text(c))
                            .unwrap_or_default();

                        if !name.is_empty() {
                            preamble.packages.push(PackageUse {
                                name,
                                options: options.split(',').map(|s| s.trim().to_string()).collect(),
                            });
                            found_any = true;
                        }
                    }
                    "\\title" => {
                        if let Some(arg) = node
                            .children
                            .iter()
                            .find(|c| matches!(c.kind, NodeKind::Group))
                        {
                            preamble.title = Some(self.extract_text(arg));
                            found_any = true;
                        }
                    }
                    "\\author" => {
                        if let Some(arg) = node
                            .children
                            .iter()
                            .find(|c| matches!(c.kind, NodeKind::Group))
                        {
                            preamble.author = Some(self.extract_text(arg));
                            found_any = true;
                        }
                    }
                    "\\date" => {
                        if let Some(arg) = node
                            .children
                            .iter()
                            .find(|c| matches!(c.kind, NodeKind::Group))
                        {
                            preamble.date = Some(self.extract_text(arg));
                            found_any = true;
                        }
                    }
                    _ => {}
                }
            }
        }

        if found_any {
            Some(preamble)
        } else {
            None
        }
    }

    fn extract_text(&self, node: &Node) -> String {
        let mut text = String::new();
        match &node.kind {
            NodeKind::Text(t) => text.push_str(t),
            NodeKind::Group | NodeKind::OptionalArg => {
                for child in &node.children {
                    text.push_str(&self.extract_text(child));
                }
            }
            _ => {}
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Lexer;

    fn parse_str(s: &str) -> Ast {
        let lexer = Lexer::new(s);
        let tokens: Vec<_> = lexer.collect();
        build_ast(&tokens).unwrap()
    }

    #[test]
    fn test_simple_document() {
        let ast = parse_str(r"\documentclass{article}\begin{document}Hello\end{document}");
        assert!(!ast.nodes.is_empty());
    }

    #[test]
    fn test_environments() {
        let ast = parse_str(r"\begin{itemize}\item One\item Two\end{itemize}");
        let envs = ast.environments();
        assert_eq!(envs.len(), 1);
        assert_eq!(envs[0].0, "itemize");
    }

    #[test]
    fn test_preamble_extraction() {
        let ast = parse_str(r"\documentclass{article}\usepackage{amsmath}\title{Test}");
        let preamble = ast.preamble.unwrap();
        assert_eq!(preamble.document_class, Some("article".to_string()));
        assert_eq!(preamble.packages.len(), 1);
        assert_eq!(preamble.packages[0].name, "amsmath");
    }

    #[test]
    fn test_max_brace_depth_protection() {
        // Create deeply nested braces that exceed the limit (200)
        let depth = 210;
        let mut nested = String::new();
        for _ in 0..depth {
            nested.push('{');
        }
        nested.push_str("content");
        for _ in 0..depth {
            nested.push('}');
        }

        // Wrap in a command to trigger brace parsing
        let input = format!(r"\textbf{{{}}}", nested);

        let lexer = Lexer::new(&input);
        let tokens: Vec<_> = lexer.collect();
        let result = build_ast(&tokens);

        // Should fail with an error about max depth
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("Maximum nesting depth"));
    }

    #[test]
    fn test_reasonable_nesting_works() {
        // Verify that reasonable nesting (< 500) works fine
        let depth = 50;
        let mut nested = String::new();
        for _ in 0..depth {
            nested.push('{');
        }
        nested.push_str("content");
        for _ in 0..depth {
            nested.push('}');
        }

        let input = format!(r"\textbf{{{}}}", nested);
        let lexer = Lexer::new(&input);
        let tokens: Vec<_> = lexer.collect();
        let result = build_ast(&tokens);

        // Should succeed
        assert!(result.is_ok());
    }
}
