//! LaTeX lexer - Tokenizes LaTeX source code
//!
//! This module provides a lexer for tokenizing LaTeX documents. It is designed
//! for future use by the AST builder and advanced parsing features.

#![allow(dead_code)]

use std::iter::Peekable;
use std::str::Chars;

/// A token in a LaTeX document
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub value: String,
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

/// Types of tokens in LaTeX
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    /// A command like \section or \textbf
    Command,
    /// Opening brace {
    OpenBrace,
    /// Closing brace }
    CloseBrace,
    /// Opening bracket [
    OpenBracket,
    /// Closing bracket ]
    CloseBracket,
    /// Begin environment \begin{...}
    BeginEnv,
    /// End environment \end{...}
    EndEnv,
    /// Math mode delimiter $ or $$
    MathDelim,
    /// Comment starting with %
    Comment,
    /// Regular text
    Text,
    /// Whitespace (preserved for formatting)
    Whitespace,
    /// Newline
    Newline,
    /// Special character like & or ~
    Special,
    /// End of file
    Eof,
}

/// LaTeX lexer/tokenizer
pub struct Lexer<'a> {
    input: &'a str,
    chars: Peekable<Chars<'a>>,
    offset: usize,
    line: usize,
    column: usize,
    finished: bool,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input,
            chars: input.chars().peekable(),
            offset: 0,
            line: 1,
            column: 1,
            finished: false,
        }
    }

    fn peek(&mut self) -> Option<&char> {
        self.chars.peek()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.chars.next()?;
        self.offset += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }

    fn make_token(
        &self,
        kind: TokenKind,
        value: String,
        start_line: usize,
        start_col: usize,
        start_offset: usize,
    ) -> Token {
        Token {
            kind,
            value,
            line: start_line,
            column: start_col,
            offset: start_offset,
        }
    }

    fn scan_command(&mut self) -> Token {
        let start_line = self.line;
        let start_col = self.column;
        let start_offset = self.offset;

        self.advance(); // consume '\'

        let mut name = String::from("\\");

        // Check for special single-character commands
        if let Some(&ch) = self.peek() {
            if !ch.is_ascii_alphabetic() && ch != '@' {
                name.push(self.advance().unwrap());
                return self.make_token(
                    TokenKind::Command,
                    name,
                    start_line,
                    start_col,
                    start_offset,
                );
            }
        }

        // Read alphabetic command name
        while let Some(&ch) = self.peek() {
            if ch.is_ascii_alphabetic() || ch == '@' {
                name.push(self.advance().unwrap());
            } else {
                break;
            }
        }

        // Check for \begin or \end
        let kind = match name.as_str() {
            "\\begin" => TokenKind::BeginEnv,
            "\\end" => TokenKind::EndEnv,
            _ => TokenKind::Command,
        };

        self.make_token(kind, name, start_line, start_col, start_offset)
    }

    fn scan_comment(&mut self) -> Token {
        let start_line = self.line;
        let start_col = self.column;
        let start_offset = self.offset;

        let mut value = String::new();
        while let Some(&ch) = self.peek() {
            if ch == '\n' {
                break;
            }
            value.push(self.advance().unwrap());
        }

        self.make_token(
            TokenKind::Comment,
            value,
            start_line,
            start_col,
            start_offset,
        )
    }

    fn scan_text(&mut self) -> Token {
        let start_line = self.line;
        let start_col = self.column;
        let start_offset = self.offset;

        let mut value = String::new();

        while let Some(&ch) = self.peek() {
            match ch {
                '\\' | '{' | '}' | '[' | ']' | '$' | '%' | '&' | '#' | '_' | '^' | '~' | '\n' => {
                    break
                }
                ' ' | '\t' => {
                    if value.is_empty() {
                        // Start of whitespace
                        return self.scan_whitespace();
                    }
                    break;
                }
                _ => {
                    value.push(self.advance().unwrap());
                }
            }
        }

        self.make_token(TokenKind::Text, value, start_line, start_col, start_offset)
    }

    fn scan_whitespace(&mut self) -> Token {
        let start_line = self.line;
        let start_col = self.column;
        let start_offset = self.offset;

        let mut value = String::new();

        while let Some(&ch) = self.peek() {
            if ch == ' ' || ch == '\t' {
                value.push(self.advance().unwrap());
            } else {
                break;
            }
        }

        self.make_token(
            TokenKind::Whitespace,
            value,
            start_line,
            start_col,
            start_offset,
        )
    }

    fn next_token(&mut self) -> Token {
        if self.finished {
            return self.make_token(
                TokenKind::Eof,
                String::new(),
                self.line,
                self.column,
                self.offset,
            );
        }

        let start_line = self.line;
        let start_col = self.column;
        let start_offset = self.offset;

        match self.peek() {
            None => {
                self.finished = true;
                self.make_token(
                    TokenKind::Eof,
                    String::new(),
                    start_line,
                    start_col,
                    start_offset,
                )
            }
            Some(&ch) => match ch {
                '\\' => self.scan_command(),
                '{' => {
                    self.advance();
                    self.make_token(
                        TokenKind::OpenBrace,
                        "{".to_string(),
                        start_line,
                        start_col,
                        start_offset,
                    )
                }
                '}' => {
                    self.advance();
                    self.make_token(
                        TokenKind::CloseBrace,
                        "}".to_string(),
                        start_line,
                        start_col,
                        start_offset,
                    )
                }
                '[' => {
                    self.advance();
                    self.make_token(
                        TokenKind::OpenBracket,
                        "[".to_string(),
                        start_line,
                        start_col,
                        start_offset,
                    )
                }
                ']' => {
                    self.advance();
                    self.make_token(
                        TokenKind::CloseBracket,
                        "]".to_string(),
                        start_line,
                        start_col,
                        start_offset,
                    )
                }
                '$' => {
                    self.advance();
                    let mut value = "$".to_string();
                    if self.peek() == Some(&'$') {
                        self.advance();
                        value.push('$');
                    }
                    self.make_token(
                        TokenKind::MathDelim,
                        value,
                        start_line,
                        start_col,
                        start_offset,
                    )
                }
                '%' => self.scan_comment(),
                '\n' => {
                    self.advance();
                    self.make_token(
                        TokenKind::Newline,
                        "\n".to_string(),
                        start_line,
                        start_col,
                        start_offset,
                    )
                }
                '&' | '#' | '_' | '^' | '~' => {
                    let ch = self.advance().unwrap();
                    self.make_token(
                        TokenKind::Special,
                        ch.to_string(),
                        start_line,
                        start_col,
                        start_offset,
                    )
                }
                ' ' | '\t' => self.scan_whitespace(),
                _ => self.scan_text(),
            },
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        // Check if we've already returned EOF
        if self.finished {
            return None;
        }

        let token = self.next_token();
        if token.kind == TokenKind::Eof {
            self.finished = true;
        }
        Some(token)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_command() {
        let mut lexer = Lexer::new("\\section{Hello}");
        let tokens: Vec<Token> = lexer.collect();

        assert_eq!(tokens.len(), 5); // \section, {, Hello, }, EOF
        assert_eq!(tokens[0].kind, TokenKind::Command);
        assert_eq!(tokens[0].value, "\\section");
    }

    #[test]
    fn test_begin_end() {
        let mut lexer = Lexer::new("\\begin{document}\\end{document}");
        let tokens: Vec<Token> = lexer.collect();

        assert!(tokens.iter().any(|t| t.kind == TokenKind::BeginEnv));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::EndEnv));
    }

    #[test]
    fn test_math_mode() {
        let mut lexer = Lexer::new("$x^2$ and $$y^2$$");
        let tokens: Vec<Token> = lexer.collect();

        let math_tokens: Vec<_> = tokens
            .iter()
            .filter(|t| t.kind == TokenKind::MathDelim)
            .collect();
        assert_eq!(math_tokens.len(), 4);
        assert_eq!(math_tokens[0].value, "$");
        assert_eq!(math_tokens[2].value, "$$");
    }

    #[test]
    fn test_comments() {
        let mut lexer = Lexer::new("text % comment\nmore text");
        let tokens: Vec<Token> = lexer.collect();

        assert!(tokens.iter().any(|t| t.kind == TokenKind::Comment));
    }

    #[test]
    fn test_line_tracking() {
        let mut lexer = Lexer::new("line1\nline2\nline3");
        let tokens: Vec<Token> = lexer.collect();

        let line2_token = tokens.iter().find(|t| t.value == "line2").unwrap();
        assert_eq!(line2_token.line, 2);
    }
}
