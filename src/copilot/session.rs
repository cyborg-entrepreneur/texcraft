//! Interactive copilot session management

use anyhow::{Context, Result};
use colored::Colorize;
use std::io::{self, Write};

use super::api::{ClaudeClient, Message, Role, StreamChunk};
use super::prompt::{
    build_explain_prompt, build_refinement_prompt, build_system_prompt, build_user_prompt,
};
use super::{CopilotConfig, CopilotRequest, CopilotResponse};

/// An interactive copilot session
pub struct CopilotSession {
    client: ClaudeClient,
    config: CopilotConfig,
    messages: Vec<Message>,
    last_latex: Option<String>,
}

impl CopilotSession {
    /// Create a new copilot session
    pub fn new(config: CopilotConfig) -> Result<Self> {
        let api_key = config.get_api_key()?;
        let client = ClaudeClient::new(api_key, config.model.clone(), config.max_tokens)?;

        Ok(Self {
            client,
            config,
            messages: Vec::new(),
            last_latex: None,
        })
    }

    /// Process a copilot request and return a response
    pub async fn process_request(&mut self, request: &CopilotRequest) -> Result<CopilotResponse> {
        let system = build_system_prompt(self.config.journal);
        let user_prompt = build_user_prompt(request);

        // Add conversation history
        let mut messages = request
            .history
            .iter()
            .flat_map(|(user, assistant)| {
                vec![
                    Message {
                        role: Role::User,
                        content: user.clone(),
                    },
                    Message {
                        role: Role::Assistant,
                        content: assistant.clone(),
                    },
                ]
            })
            .collect::<Vec<_>>();

        // Add the current message
        messages.push(Message {
            role: Role::User,
            content: user_prompt,
        });

        let response_text = if self.config.stream {
            self.stream_response(&system, messages.clone()).await?
        } else {
            self.client.send_message(&system, messages.clone()).await?
        };

        // Store for potential refinement
        self.messages = messages;
        self.messages.push(Message {
            role: Role::Assistant,
            content: response_text.clone(),
        });

        // Parse the response
        let response = self.parse_response(&response_text)?;
        self.last_latex = Some(response.latex.clone());

        Ok(response)
    }

    /// Refine the previous output based on feedback
    pub async fn refine(&mut self, feedback: &str) -> Result<CopilotResponse> {
        let previous_latex = self
            .last_latex
            .as_ref()
            .context("No previous output to refine")?;

        let system = build_system_prompt(self.config.journal);
        let refinement_prompt = build_refinement_prompt(feedback, previous_latex);

        self.messages.push(Message {
            role: Role::User,
            content: refinement_prompt,
        });

        let response_text = if self.config.stream {
            self.stream_response(&system, self.messages.clone()).await?
        } else {
            self.client
                .send_message(&system, self.messages.clone())
                .await?
        };

        self.messages.push(Message {
            role: Role::Assistant,
            content: response_text.clone(),
        });

        let response = self.parse_response(&response_text)?;
        self.last_latex = Some(response.latex.clone());

        Ok(response)
    }

    /// Explain statistical output without generating LaTeX
    pub async fn explain(&self, input: &str) -> Result<String> {
        let system = build_system_prompt(self.config.journal);
        let explain_prompt = build_explain_prompt(input);

        let messages = vec![Message {
            role: Role::User,
            content: explain_prompt,
        }];

        if self.config.stream {
            self.stream_response(&system, messages).await
        } else {
            self.client.send_message(&system, messages).await
        }
    }

    /// Stream response with live output to terminal
    async fn stream_response(&self, system: &str, messages: Vec<Message>) -> Result<String> {
        let mut rx = self.client.send_message_streaming(system, messages).await?;
        let mut full_response = String::new();

        while let Some(chunk) = rx.recv().await {
            match chunk {
                StreamChunk::Text(text) => {
                    print!("{}", text);
                    io::stdout().flush()?;
                    full_response.push_str(&text);
                }
                StreamChunk::Done => {
                    println!();
                    break;
                }
                StreamChunk::Error(e) => {
                    anyhow::bail!("Streaming error: {}", e);
                }
            }
        }

        Ok(full_response)
    }

    /// Parse Claude's response into structured output
    fn parse_response(&self, response: &str) -> Result<CopilotResponse> {
        // Extract LaTeX code blocks
        let latex = extract_code_block(response, "latex")
            .or_else(|| extract_code_block(response, "tex"))
            .or_else(|| extract_code_block(response, ""))
            .unwrap_or_default();

        // Extract explanation (text before/after code block)
        let explanation = extract_explanation(response);

        // Try to detect test type from response
        let test_type = detect_test_type(response);

        // Extract suggestions if present
        let suggestions = extract_suggestions(response);

        Ok(CopilotResponse {
            latex,
            explanation,
            test_type,
            suggestions,
        })
    }

    /// Run an interactive session
    pub async fn run_interactive(&mut self) -> Result<()> {
        println!("{}", "═".repeat(60).cyan());
        println!("{}", "  TexCraft Copilot - Interactive Mode".cyan().bold());
        println!("{}", "═".repeat(60).cyan());
        println!();

        if let Some(journal) = self.config.journal {
            println!("Target journal: {}", journal.full_name().yellow());
        } else {
            println!("Target journal: {} (default)", "APA 7th edition".yellow());
        }

        println!();
        println!("{}", "Commands:".dimmed());
        println!(
            "  {}  - Process statistical output",
            "/process <file or paste>".green()
        );
        println!(
            "  {}  - Refine the last output",
            "/refine <feedback>".green()
        );
        println!(
            "  {}  - Explain output without LaTeX",
            "/explain <file or paste>".green()
        );
        println!(
            "  {}  - Save last LaTeX to file",
            "/save <filename>".green()
        );
        println!("  {}  - Clear conversation history", "/clear".green());
        println!("  {}  - Show this help", "/help".green());
        println!("  {}  - Exit", "/quit".green());
        println!();
        println!("{}", "─".repeat(60).dimmed());

        let mut input_buffer = String::new();
        let mut in_multiline = false;

        loop {
            let prompt = if in_multiline {
                "... ".dimmed().to_string()
            } else {
                "copilot> ".cyan().bold().to_string()
            };

            print!("{}", prompt);
            io::stdout().flush()?;

            let mut line = String::new();
            if io::stdin().read_line(&mut line)? == 0 {
                break; // EOF
            }

            let line = line.trim_end();

            // Check for multiline input (triple backticks)
            if line.contains("```") && !in_multiline {
                in_multiline = true;
                input_buffer.push_str(line);
                input_buffer.push('\n');
                continue;
            } else if line.contains("```") && in_multiline {
                input_buffer.push_str(line);
                in_multiline = false;
                // Process the complete multiline input
                let full_input = std::mem::take(&mut input_buffer);
                self.handle_input(&full_input).await?;
                continue;
            } else if in_multiline {
                input_buffer.push_str(line);
                input_buffer.push('\n');
                continue;
            }

            if line.is_empty() {
                continue;
            }

            if self.handle_input(line).await? {
                break;
            }
        }

        println!("\n{}", "Goodbye!".cyan());
        Ok(())
    }

    /// Handle a single line of input, returns true if should exit
    async fn handle_input(&mut self, input: &str) -> Result<bool> {
        let input = input.trim();

        if input.starts_with('/') {
            let parts: Vec<&str> = input.splitn(2, ' ').collect();
            let command = parts[0];
            let args = parts.get(1).copied().unwrap_or("");

            match command {
                "/quit" | "/exit" | "/q" => return Ok(true),

                "/help" | "/h" | "/?" => {
                    println!("{}", "Commands:".cyan());
                    println!("  /process <input>  - Process statistical output");
                    println!("  /refine <feedback> - Refine the last output");
                    println!("  /explain <input>  - Explain output without LaTeX");
                    println!("  /save <filename>  - Save last LaTeX to file");
                    println!("  /clear            - Clear conversation history");
                    println!("  /quit             - Exit");
                }

                "/process" | "/p" => {
                    if args.is_empty() {
                        println!(
                            "{}",
                            "Please provide statistical output or a file path".yellow()
                        );
                    } else {
                        let content = self.resolve_input(args)?;
                        let request = CopilotRequest::new(content);
                        println!("\n{}", "Processing...".dimmed());
                        println!();

                        match self.process_request(&request).await {
                            Ok(response) => {
                                if !self.config.stream {
                                    self.display_response(&response);
                                }
                            }
                            Err(e) => {
                                eprintln!("{} {}", "Error:".red().bold(), e);
                            }
                        }
                    }
                }

                "/refine" | "/r" => {
                    if args.is_empty() {
                        println!("{}", "Please provide feedback for refinement".yellow());
                    } else if self.last_latex.is_none() {
                        println!(
                            "{}",
                            "No previous output to refine. Use /process first.".yellow()
                        );
                    } else {
                        println!("\n{}", "Refining...".dimmed());
                        println!();

                        match self.refine(args).await {
                            Ok(response) => {
                                if !self.config.stream {
                                    self.display_response(&response);
                                }
                            }
                            Err(e) => {
                                eprintln!("{} {}", "Error:".red().bold(), e);
                            }
                        }
                    }
                }

                "/explain" | "/e" => {
                    if args.is_empty() {
                        println!(
                            "{}",
                            "Please provide statistical output to explain".yellow()
                        );
                    } else {
                        let content = self.resolve_input(args)?;
                        println!("\n{}", "Analyzing...".dimmed());
                        println!();

                        match self.explain(&content).await {
                            Ok(explanation) => {
                                if !self.config.stream {
                                    println!("{}", explanation);
                                }
                            }
                            Err(e) => {
                                eprintln!("{} {}", "Error:".red().bold(), e);
                            }
                        }
                    }
                }

                "/save" | "/s" => {
                    if args.is_empty() {
                        println!("{}", "Please provide a filename".yellow());
                    } else if let Some(ref latex) = self.last_latex {
                        match std::fs::write(args, latex) {
                            Ok(_) => println!("{} Saved to {}", "✓".green(), args),
                            Err(e) => eprintln!("{} Failed to save: {}", "✗".red(), e),
                        }
                    } else {
                        println!("{}", "No LaTeX to save. Use /process first.".yellow());
                    }
                }

                "/clear" | "/c" => {
                    self.messages.clear();
                    self.last_latex = None;
                    println!("{}", "Conversation cleared.".dimmed());
                }

                _ => {
                    println!("{} Unknown command: {}", "?".yellow(), command);
                    println!("  Type {} for help", "/help".green());
                }
            }
        } else {
            // Treat as direct input to process
            let content = self.resolve_input(input)?;
            let request = CopilotRequest::new(content);
            println!("\n{}", "Processing...".dimmed());
            println!();

            match self.process_request(&request).await {
                Ok(response) => {
                    if !self.config.stream {
                        self.display_response(&response);
                    }
                }
                Err(e) => {
                    eprintln!("{} {}", "Error:".red().bold(), e);
                }
            }
        }

        Ok(false)
    }

    /// Resolve input - could be a file path or direct content
    fn resolve_input(&self, input: &str) -> Result<String> {
        let path = std::path::Path::new(input);
        if path.exists() && path.is_file() {
            super::read_input_file(path)
        } else {
            Ok(input.to_string())
        }
    }

    /// Display a formatted response
    fn display_response(&self, response: &CopilotResponse) {
        println!("{}", "─".repeat(60).dimmed());

        if let Some(ref test_type) = response.test_type {
            println!("{} {}", "Detected:".cyan(), test_type);
            println!();
        }

        if !response.explanation.is_empty() {
            println!("{}", response.explanation);
            println!();
        }

        if !response.latex.is_empty() {
            println!("{}", "LaTeX Code:".cyan().bold());
            println!("{}", "─".repeat(40).dimmed());
            println!("{}", response.latex);
            println!("{}", "─".repeat(40).dimmed());
        }

        if !response.suggestions.is_empty() {
            println!();
            println!("{}", "Suggestions:".cyan());
            for suggestion in &response.suggestions {
                println!("  • {}", suggestion);
            }
        }

        println!();
        println!("{}", "─".repeat(60).dimmed());
        println!(
            "{}",
            "Use /refine <feedback> to adjust, /save <file> to save".dimmed()
        );
    }
}

/// Extract a code block from markdown-style response
fn extract_code_block(text: &str, language: &str) -> Option<String> {
    let start_marker = if language.is_empty() {
        "```\n"
    } else {
        &format!("```{}\n", language)
    };

    let alt_start = if language.is_empty() {
        "```"
    } else {
        &format!("```{}", language)
    };

    // Find start of code block
    let start = text.find(start_marker).or_else(|| text.find(alt_start))?;

    let code_start = text[start..].find('\n')? + start + 1;

    // Find end of code block
    let end = text[code_start..].find("```")?;

    Some(text[code_start..code_start + end].trim().to_string())
}

/// Extract explanation text from response
fn extract_explanation(text: &str) -> String {
    let mut result = String::new();
    let mut in_code_block = false;

    for line in text.lines() {
        if line.starts_with("```") {
            in_code_block = !in_code_block;
            continue;
        }

        if !in_code_block {
            // Skip headers that are part of our structured response
            if line.starts_with("## LaTeX") || line.starts_with("## Suggestions") {
                continue;
            }
            result.push_str(line);
            result.push('\n');
        }
    }

    result.trim().to_string()
}

/// Detect the statistical test type from the response
fn detect_test_type(text: &str) -> Option<String> {
    let text_lower = text.to_lowercase();

    let tests = [
        ("t-test", "T-Test"),
        ("anova", "ANOVA"),
        ("regression", "Regression"),
        ("correlation", "Correlation"),
        ("chi-square", "Chi-Square Test"),
        ("logistic", "Logistic Regression"),
        ("multilevel", "Multilevel Model"),
        ("mixed model", "Mixed Effects Model"),
        ("sem", "Structural Equation Model"),
        ("factor analysis", "Factor Analysis"),
        ("survival", "Survival Analysis"),
        ("bayesian", "Bayesian Analysis"),
    ];

    for (pattern, name) in tests {
        if text_lower.contains(pattern) {
            return Some(name.to_string());
        }
    }

    None
}

/// Extract suggestions from the response
fn extract_suggestions(text: &str) -> Vec<String> {
    let mut suggestions = Vec::new();
    let mut in_suggestions = false;

    for line in text.lines() {
        if line.contains("Suggestion") || line.contains("suggestion") {
            in_suggestions = true;
            continue;
        }

        if in_suggestions {
            if line.starts_with("##") || line.starts_with("```") {
                break;
            }

            let line = line.trim();
            if line.starts_with('-') || line.starts_with('•') || line.starts_with('*') {
                let suggestion =
                    line.trim_start_matches(|c| c == '-' || c == '•' || c == '*' || c == ' ');
                if !suggestion.is_empty() {
                    suggestions.push(suggestion.to_string());
                }
            }
        }
    }

    suggestions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_code_block() {
        let text = r#"
Here is the table:

```latex
\begin{table}
\end{table}
```

And that's it.
"#;

        let code = extract_code_block(text, "latex");
        assert!(code.is_some());
        assert!(code.unwrap().contains("\\begin{table}"));
    }

    #[test]
    fn test_detect_test_type() {
        assert_eq!(
            detect_test_type("This is a regression analysis"),
            Some("Regression".to_string())
        );
        assert_eq!(
            detect_test_type("Running ANOVA on the data"),
            Some("ANOVA".to_string())
        );
        assert_eq!(detect_test_type("Random text"), None);
    }
}
