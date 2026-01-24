//! LaTeX compilation runner

use anyhow::{bail, Context, Result};
use lazy_static::lazy_static;
use regex::Regex;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use tokio::process::Command as TokioCommand;
use tokio::time::timeout;

use super::cache::CompileCache;
use super::Engine;
use crate::cli::config::BuildConfig;
use crate::parser::analysis::DocumentInfo;

/// Default compilation timeout (5 minutes)
const DEFAULT_TIMEOUT_SECS: u64 = 300;

/// Result of a compilation
#[derive(Debug, Clone)]
pub struct CompileResult {
    pub success: bool,
    pub output_file: PathBuf,
    #[allow(dead_code)]
    pub log_file: PathBuf,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    #[allow(dead_code)]
    pub runs: usize,
}

lazy_static! {
    // Error patterns
    static ref ERROR_RE: Regex = Regex::new(r"^! (.+)$").unwrap();
    static ref LINE_ERROR_RE: Regex = Regex::new(r"l\.(\d+) (.*)").unwrap();
    static ref FILE_LINE_RE: Regex = Regex::new(r"\./([^:]+):(\d+):").unwrap();

    // Warning patterns
    static ref WARNING_RE: Regex = Regex::new(r"(?i)(?:LaTeX|Package|Class) (\w+) Warning: (.+)").unwrap();
    static ref UNDEFINED_REF_RE: Regex = Regex::new(r"LaTeX Warning: Reference `([^']+)' on page \d+ undefined").unwrap();
    static ref UNDEFINED_CITE_RE: Regex = Regex::new(r"LaTeX Warning: Citation `([^']+)' on page \d+ undefined").unwrap();
    static ref OVERFULL_RE: Regex = Regex::new(r"Overfull \\[hv]box .+ in paragraph at lines (\d+)--(\d+)").unwrap();
    static ref UNDERFULL_RE: Regex = Regex::new(r"Underfull \\[hv]box .+ in paragraph at lines (\d+)--(\d+)").unwrap();

    // Rerun detection
    static ref RERUN_RE: Regex = Regex::new(r"(?i)(?:Rerun to get|run again|rerun LaTeX)").unwrap();

    // Missing file patterns
    static ref MISSING_FILE_RE: Regex = Regex::new(r"! LaTeX Error: File `([^']+)' not found").unwrap();
    static ref MISSING_PACKAGE_RE: Regex = Regex::new(r"! LaTeX Error: .+ `([^']+)' .+package").unwrap();
}

/// Compile a LaTeX document
pub async fn compile(
    input: &Path,
    output_dir: &Path,
    engine: Engine,
    config: &BuildConfig,
) -> Result<CompileResult> {
    // Ensure output directory exists
    std::fs::create_dir_all(output_dir)?;

    let input_abs = input
        .canonicalize()
        .context("Failed to resolve input path")?;
    let output_abs = output_dir
        .canonicalize()
        .context("Failed to resolve output path")?;

    let file_stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("document");

    let output_file = output_abs.join(format!("{}.pdf", file_stem));
    let log_file = output_abs.join(format!("{}.log", file_stem));

    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut runs = 0;
    const MAX_RUNS: usize = 5;

    // Determine timeout duration
    let timeout_duration = if config.timeout_secs > 0 {
        Duration::from_secs(config.timeout_secs)
    } else {
        Duration::from_secs(DEFAULT_TIMEOUT_SECS)
    };

    // Run LaTeX until no more reruns needed or max runs reached
    loop {
        runs += 1;
        if runs > MAX_RUNS {
            warnings.push(format!("Maximum compilation runs ({}) reached", MAX_RUNS));
            break;
        }

        let mut cmd = TokioCommand::new(engine.command());

        // Common arguments
        cmd.arg("-interaction=nonstopmode")
            .arg("-halt-on-error")
            .arg(format!("-output-directory={}", output_abs.display()));

        // Shell escape if needed
        if config.shell_escape {
            cmd.arg("-shell-escape");
        }

        // Add any extra arguments
        for arg in &config.extra_args {
            cmd.arg(arg);
        }

        // Input file
        cmd.arg(&input_abs);

        // Set working directory to input file's directory
        if let Some(parent) = input_abs.parent() {
            cmd.current_dir(parent);
        }

        // Capture output
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        // Run with timeout
        let output = match timeout(timeout_duration, cmd.output()).await {
            Ok(result) => result.context("Failed to execute LaTeX engine")?,
            Err(_) => {
                errors.push(format!(
                    "Compilation timed out after {} seconds. \
                    Your document may have an infinite loop or be very complex. \
                    Increase timeout with [build] timeout_secs in texcraft.toml",
                    timeout_duration.as_secs()
                ));
                break;
            }
        };

        // Parse log file for errors and warnings
        if log_file.exists() {
            let log_content = std::fs::read_to_string(&log_file).unwrap_or_default();
            let (new_errors, new_warnings) = parse_log(&log_content);
            errors = new_errors;
            warnings = new_warnings;

            // Check if rerun is needed
            if !RERUN_RE.is_match(&log_content) {
                break;
            }
        }

        if !output.status.success() && runs == 1 {
            // First run failed, don't retry
            break;
        }
    }

    // Run BibTeX/Biber if needed
    if should_run_bibtex(input)? {
        if let Err(e) = run_bibtex(&input_abs, &output_abs).await {
            warnings.push(format!("Bibliography processing warning: {}", e));
        }
        // Run LaTeX again after bibliography
        let mut cmd = Command::new(engine.command());
        cmd.arg("-interaction=nonstopmode")
            .arg(format!("-output-directory={}", output_abs.display()))
            .arg(&input_abs);

        if let Some(parent) = input_abs.parent() {
            cmd.current_dir(parent);
        }

        match cmd.output() {
            Ok(output) => {
                if !output.status.success() {
                    warnings.push("Post-bibliography LaTeX run had warnings".to_string());
                }
            }
            Err(e) => {
                warnings.push(format!("Failed to run LaTeX after bibliography: {}", e));
            }
        }
        runs += 1;
    }

    // Check if output was created
    let success = output_file.exists() && errors.is_empty();

    // Clean auxiliary files if requested
    if config.clean_aux && success {
        clean_aux_files(&output_abs, file_stem);
    }

    Ok(CompileResult {
        success,
        output_file,
        log_file,
        errors,
        warnings,
        runs,
    })
}

/// Compile a LaTeX document with caching support
///
/// Returns `Ok(None)` if the document doesn't need recompilation (cache hit).
/// Returns `Ok(Some(result))` after compilation.
pub async fn compile_with_cache(
    input: &Path,
    output_dir: &Path,
    engine: Engine,
    config: &BuildConfig,
    cache: &mut CompileCache,
) -> Result<Option<CompileResult>> {
    // Check if we can skip compilation
    match cache.needs_recompile(input) {
        Ok(false) => {
            // Cache hit - no recompilation needed
            return Ok(None);
        }
        Ok(true) => {
            // Cache miss - need to compile
        }
        Err(_) => {
            // Error checking cache - proceed with compilation
        }
    }

    // Perform compilation
    let result = compile(input, output_dir, engine, config).await?;

    // Extract dependencies for caching
    let content = std::fs::read_to_string(input).unwrap_or_default();
    let info = DocumentInfo::analyze(&content);
    let input_dir = input.parent().unwrap_or(Path::new("."));

    let mut dependencies = Vec::new();

    // Add input/include files as dependencies
    for file in &info.input_files {
        let path = if file.ends_with(".tex") {
            input_dir.join(file)
        } else {
            input_dir.join(format!("{}.tex", file))
        };
        if path.exists() {
            dependencies.push(path);
        }
    }

    // Add bib files as dependencies
    for file in &info.bib_files {
        let path = if file.ends_with(".bib") {
            input_dir.join(file)
        } else {
            input_dir.join(format!("{}.bib", file))
        };
        if path.exists() {
            dependencies.push(path);
        }
    }

    // Update cache
    if let Err(e) = cache.update(
        input,
        dependencies,
        result.output_file.clone(),
        result.success,
    ) {
        // Cache update failure is not fatal, just log it
        eprintln!("Warning: Failed to update compilation cache: {}", e);
    }

    Ok(Some(result))
}

/// Parse LaTeX log file for errors and warnings
fn parse_log(content: &str) -> (Vec<String>, Vec<String>) {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut current_error: Option<String> = None;
    let mut current_error_context: Vec<String> = Vec::new();
    let mut in_error_context = false;

    let lines: Vec<&str> = content.lines().collect();

    for (i, line) in lines.iter().enumerate() {
        // Check for missing file errors (higher priority)
        if let Some(caps) = MISSING_FILE_RE.captures(line) {
            errors.push(format!(
                "File not found: '{}' - check the filename and path",
                &caps[1]
            ));
            continue;
        }

        // Check for missing package errors
        if let Some(caps) = MISSING_PACKAGE_RE.captures(line) {
            errors.push(format!(
                "Package '{}' not found - install it or check the name",
                &caps[1]
            ));
            continue;
        }

        // Check for error start
        if let Some(caps) = ERROR_RE.captures(line) {
            // Flush previous error
            if let Some(err) = current_error.take() {
                let context = if current_error_context.is_empty() {
                    String::new()
                } else {
                    format!("\n    → {}", current_error_context.join("\n    → "))
                };
                errors.push(format!("{}{}", err, context));
            }
            current_error = Some(caps[1].to_string());
            current_error_context.clear();
            in_error_context = true;
            continue;
        }

        // Check for line number in error
        if in_error_context {
            if let Some(caps) = LINE_ERROR_RE.captures(line) {
                if let Some(mut err) = current_error.take() {
                    let line_num = &caps[1];
                    let context_text = caps.get(2).map(|m| m.as_str().trim()).unwrap_or("");

                    err = format!("{} at line {}", err, line_num);
                    if !context_text.is_empty() {
                        current_error_context.push(context_text.to_string());
                    }
                    current_error = Some(err);
                }
                in_error_context = false;
                continue;
            }

            // Collect context lines (up to 3 lines after error)
            if current_error_context.len() < 3 && !line.is_empty() && !line.starts_with('!') {
                let trimmed = line.trim();
                if !trimmed.is_empty() && !trimmed.starts_with('<') {
                    current_error_context.push(trimmed.to_string());
                }
            }
        }

        // Check for warnings
        if let Some(caps) = WARNING_RE.captures(line) {
            let pkg = &caps[1];
            let msg = &caps[2];
            // Try to get line number from following lines
            let line_info = if i + 1 < lines.len() {
                static INPUT_LINE_RE: std::sync::LazyLock<Regex> =
                    std::sync::LazyLock::new(|| Regex::new(r"on input line (\d+)").unwrap());
                if let Some(line_caps) = INPUT_LINE_RE.captures(lines[i + 1]) {
                    format!(" (line {})", &line_caps[1])
                } else {
                    String::new()
                }
            } else {
                String::new()
            };
            warnings.push(format!("{}: {}{}", pkg, msg.trim(), line_info));
            continue;
        }

        // Check for undefined references
        if let Some(caps) = UNDEFINED_REF_RE.captures(line) {
            warnings.push(format!(
                "Undefined reference: '{}' - add \\label{{{}}} where needed",
                &caps[1], &caps[1]
            ));
            continue;
        }

        // Check for undefined citations
        if let Some(caps) = UNDEFINED_CITE_RE.captures(line) {
            warnings.push(format!(
                "Undefined citation: '{}' - check your .bib file",
                &caps[1]
            ));
            continue;
        }

        // Check for overfull/underfull boxes (as info, not warnings)
        if OVERFULL_RE.is_match(line) || UNDERFULL_RE.is_match(line) {
            // Skip these by default - they're usually not critical
            continue;
        }
    }

    // Flush any remaining error
    if let Some(err) = current_error {
        let context = if current_error_context.is_empty() {
            String::new()
        } else {
            format!("\n    → {}", current_error_context.join("\n    → "))
        };
        errors.push(format!("{}{}", err, context));
    }

    // Deduplicate while preserving order
    let mut seen_errors = std::collections::HashSet::new();
    errors.retain(|e| seen_errors.insert(e.clone()));

    let mut seen_warnings = std::collections::HashSet::new();
    warnings.retain(|w| seen_warnings.insert(w.clone()));

    (errors, warnings)
}

/// Check if bibtex/biber should be run
fn should_run_bibtex(input: &Path) -> Result<bool> {
    let content = std::fs::read_to_string(input)?;

    // Check for bibliography commands
    let has_bib = content.contains(r"\bibliography{")
        || content.contains(r"\addbibresource{")
        || content.contains(r"\printbibliography");

    // Check for citations
    let has_cite = content.contains(r"\cite")
        || content.contains(r"\parencite")
        || content.contains(r"\textcite");

    Ok(has_bib && has_cite)
}

/// Run BibTeX or Biber
async fn run_bibtex(input: &Path, output_dir: &Path) -> Result<()> {
    let file_stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("document");

    let aux_file = output_dir.join(format!("{}.aux", file_stem));

    // Try biber first (for biblatex)
    let content = std::fs::read_to_string(input).unwrap_or_default();
    let use_biber = content.contains(r"\usepackage") && content.contains("biblatex");

    let (cmd_name, arg) = if use_biber {
        ("biber", file_stem.to_string())
    } else {
        ("bibtex", aux_file.display().to_string())
    };

    let mut cmd = Command::new(cmd_name);
    cmd.arg(&arg).current_dir(output_dir);

    match cmd.output() {
        Ok(output) => {
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                let stdout = String::from_utf8_lossy(&output.stdout);
                // Check for actual errors vs warnings
                if stderr.contains("error") || stdout.contains("error") {
                    bail!(
                        "{} failed: {}{}",
                        cmd_name,
                        stderr,
                        if stderr.is_empty() {
                            stdout.as_ref()
                        } else {
                            ""
                        }
                    );
                }
            }
            Ok(())
        }
        Err(e) => {
            // Command not found is not fatal - bibtex/biber might not be installed
            if e.kind() == std::io::ErrorKind::NotFound {
                bail!(
                    "{} not found. Install {} to process bibliography.",
                    cmd_name,
                    cmd_name
                );
            } else {
                bail!("Failed to run {}: {}", cmd_name, e);
            }
        }
    }
}

/// Clean auxiliary files
fn clean_aux_files(output_dir: &Path, file_stem: &str) {
    let extensions = [
        "aux",
        "log",
        "out",
        "toc",
        "lof",
        "lot",
        "bbl",
        "blg",
        "bcf",
        "run.xml",
        "fls",
        "fdb_latexmk",
        "synctex.gz",
        "nav",
        "snm",
        "vrb",
    ];

    for ext in &extensions {
        let file = output_dir.join(format!("{}.{}", file_stem, ext));
        std::fs::remove_file(file).ok();
    }
}

/// Export to HTML using htlatex/make4ht
pub async fn export_html(input: &Path, output_dir: &Path) -> Result<()> {
    let output_abs = output_dir
        .canonicalize()
        .unwrap_or_else(|_| output_dir.to_path_buf());

    // Check for make4ht first (preferred)
    let make4ht_available = Command::new("make4ht")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if make4ht_available {
        let mut cmd = Command::new("make4ht");
        cmd.arg("-d").arg(&output_abs).arg(input);

        if let Some(parent) = input.parent() {
            cmd.current_dir(parent);
        }

        let output = cmd.output().context("Failed to run make4ht")?;
        if !output.status.success() {
            bail!(
                "make4ht failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    } else {
        // Fall back to htlatex
        let mut cmd = Command::new("htlatex");
        cmd.arg(input);

        if let Some(parent) = input.parent() {
            cmd.current_dir(parent);
        }

        let output = cmd.output().context("Failed to run htlatex")?;
        if !output.status.success() {
            bail!(
                "htlatex failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    Ok(())
}

/// Export to DOCX using pandoc
pub async fn export_docx(input: &Path, output_dir: &Path) -> Result<()> {
    let file_stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("document");

    let output_file = output_dir.join(format!("{}.docx", file_stem));

    let mut cmd = Command::new("pandoc");
    cmd.arg(input)
        .arg("-o")
        .arg(&output_file)
        .arg("--from=latex")
        .arg("--to=docx");

    if let Some(parent) = input.parent() {
        cmd.current_dir(parent);
    }

    let output = cmd.output().context("Failed to run pandoc")?;
    if !output.status.success() {
        bail!("pandoc failed: {}", String::from_utf8_lossy(&output.stderr));
    }

    println!("Exported to {}", output_file.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_log_errors() {
        let log = r"
! Undefined control sequence.
l.10 \unknowncommand
        ";
        let (errors, _warnings) = parse_log(log);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("Undefined control sequence"));
    }

    #[test]
    fn test_parse_log_warnings() {
        let log = r"
LaTeX Warning: Reference `sec:missing' on page 1 undefined on input line 10.
Package hyperref Warning: Token not allowed in a PDF string
        ";
        let (_, warnings) = parse_log(log);
        assert!(warnings.iter().any(|w| w.contains("Undefined reference")));
    }
}
