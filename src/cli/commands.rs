//! CLI command implementations

use anyhow::{anyhow, bail, Context, Result};
use colored::Colorize;
use std::path::PathBuf;

use super::config::Config;
use super::{
    ChartType, CopilotAction, CopilotOutputType, EngineArg, ExportFormat, FigureType,
    JournalAction, StatsAction, TableType, TemplateAction,
};
use crate::compiler::{self, Engine};
use crate::completion;
use crate::copilot::{self, CopilotConfig, CopilotRequest, CopilotSession, OutputType};
use crate::journals::{self, Journal};
use crate::server;
use crate::stats::{self, AnalysisType};
use crate::templates;
use crate::validator;

/// Initialize a new LaTeX project
pub async fn init(template: String, name: Option<String>) -> Result<()> {
    let project_name = match name {
        Some(n) => n,
        None => std::env::current_dir()?
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "untitled".to_string()),
    };

    let current_dir = std::env::current_dir()?;

    // Check if texcraft.toml already exists
    if current_dir.join("texcraft.toml").exists() {
        bail!("texcraft.toml already exists in this directory");
    }

    // Get the template
    let template_content = templates::get_template(&template).ok_or_else(|| {
        anyhow!(
            "Template '{}' not found. Use 'texcraft templates list' to see available templates.",
            template
        )
    })?;

    // Create the project files
    println!(
        "{} Initializing project '{}' with template '{}'",
        "→".cyan(),
        project_name.green(),
        template.green()
    );

    // Write main.tex
    let main_tex_path = current_dir.join("main.tex");
    std::fs::write(&main_tex_path, template_content.main_tex)
        .context("Failed to write main.tex")?;
    println!("  {} main.tex", "created".green());

    // Write texcraft.toml
    let config = Config {
        project: super::config::ProjectConfig {
            name: project_name.clone(),
            main: "main.tex".to_string(),
            engine: "auto".to_string(),
        },
        ..Default::default()
    };
    config.save(&current_dir.join("texcraft.toml"))?;
    println!("  {} texcraft.toml", "created".green());

    // Create build directory
    std::fs::create_dir_all(current_dir.join("build"))?;
    println!("  {} build/", "created".green());

    // Write .gitignore if it doesn't exist
    let gitignore_path = current_dir.join(".gitignore");
    if !gitignore_path.exists() {
        let gitignore = include_str!("../../templates/gitignore.txt");
        std::fs::write(&gitignore_path, gitignore).ok();
        println!("  {} .gitignore", "created".green());
    }

    // Write any additional template files (like bibliography)
    if let Some(bib_content) = &template_content.bibliography {
        let bib_path = current_dir.join("references.bib");
        std::fs::write(&bib_path, bib_content)?;
        println!("  {} references.bib", "created".green());
    }

    println!();
    println!("{}", "Project initialized successfully!".green().bold());
    println!();
    println!("Next steps:");
    println!("  {} texcraft build    # Build the document", "$".dimmed());
    println!("  {} texcraft watch    # Start live preview", "$".dimmed());
    println!(
        "  {} texcraft check    # Validate the document",
        "$".dimmed()
    );

    Ok(())
}

/// Build the LaTeX document
pub async fn build(
    file: Option<PathBuf>,
    engine: Option<EngineArg>,
    output: Option<PathBuf>,
    no_cache: bool,
) -> Result<()> {
    let (config, project_root) = load_config_or_default()?;

    let input_file = resolve_input_file(file, &config, &project_root)?;
    let output_dir = output.unwrap_or_else(|| project_root.join(&config.build.output_dir));

    // Ensure output directory exists
    std::fs::create_dir_all(&output_dir)?;

    // Determine engine
    let engine = match engine {
        Some(e) => e.into(),
        None => match config.project.engine.as_str() {
            "pdflatex" => Engine::PdfLatex,
            "xelatex" => Engine::XeLatex,
            "lualatex" => Engine::LuaLatex,
            _ => Engine::Auto,
        },
    };

    // Detect engine if auto
    let actual_engine = if engine == Engine::Auto {
        let content = std::fs::read_to_string(&input_file)?;
        compiler::detect_engine(&content)
    } else {
        engine
    };

    // Verify the engine is available on the system
    if !actual_engine.is_available() {
        eprintln!(
            "{} LaTeX engine '{}' is not installed or not in PATH",
            "✗".red().bold(),
            actual_engine
        );
        eprintln!();

        // Suggest available alternatives
        let available = compiler::available_engines();
        if available.is_empty() {
            eprintln!("No LaTeX engines found. Please install a TeX distribution:");
            eprintln!("  - macOS: brew install --cask mactex");
            eprintln!("  - Ubuntu/Debian: sudo apt install texlive-full");
            eprintln!("  - Windows: Install MiKTeX or TeX Live");
        } else {
            eprintln!(
                "Available engines: {}",
                available
                    .iter()
                    .map(|e| e.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            eprintln!("Use --engine <engine> to specify an alternative.");
        }
        bail!("LaTeX engine '{}' not found", actual_engine);
    }

    println!(
        "{} Building {} with {}",
        "→".cyan(),
        input_file.display().to_string().green(),
        actual_engine.to_string().green()
    );

    // Run compilation (with or without cache)
    let result = if no_cache {
        // Skip cache, always rebuild
        compiler::compile(&input_file, &output_dir, actual_engine, &config.build).await?
    } else {
        // Use cache for incremental builds
        let mut cache = compiler::CompileCache::load(&output_dir).unwrap_or_default();

        match compiler::compile_with_cache(
            &input_file,
            &output_dir,
            actual_engine,
            &config.build,
            &mut cache,
        )
        .await?
        {
            Some(result) => result,
            None => {
                // Cache hit - no recompilation needed
                let file_stem = input_file
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("document");
                let output_file = output_dir.join(format!("{}.pdf", file_stem));

                println!(
                    "{} Already up to date: {}",
                    "✓".green().bold(),
                    output_file.display().to_string().green()
                );
                return Ok(());
            }
        }
    };

    if result.success {
        println!(
            "{} Build successful: {}",
            "✓".green().bold(),
            result.output_file.display().to_string().green()
        );

        if !result.warnings.is_empty() {
            println!();
            println!(
                "{} ({} warning{})",
                "Warnings".yellow().bold(),
                result.warnings.len(),
                if result.warnings.len() == 1 { "" } else { "s" }
            );
            for warning in &result.warnings {
                // Handle multi-line warnings properly
                let lines: Vec<&str> = warning.lines().collect();
                if lines.is_empty() {
                    continue;
                }
                println!("  {} {}", "⚠".yellow(), lines[0]);
                for line in lines.iter().skip(1) {
                    println!("    {}", line.dimmed());
                }
            }
        }
    } else {
        println!();
        println!(
            "{} Build failed with {} error{}",
            "✗".red().bold(),
            result.errors.len(),
            if result.errors.len() == 1 { "" } else { "s" }
        );
        println!();

        for (i, error) in result.errors.iter().enumerate() {
            // Handle multi-line errors with context
            let lines: Vec<&str> = error.lines().collect();
            if lines.is_empty() {
                continue;
            }

            // Print error number if multiple errors
            if result.errors.len() > 1 {
                println!("{} Error {}:", "→".red(), i + 1);
            }

            println!("  {} {}", "✗".red(), lines[0].white().bold());
            for line in lines.iter().skip(1) {
                println!("    {}", line.dimmed());
            }
            println!();
        }

        // Helpful hints based on common errors
        let all_errors = result.errors.join(" ");
        if all_errors.contains("Undefined control sequence") {
            println!(
                "{}",
                "Hint: Check for typos in command names or missing packages.".dimmed()
            );
        } else if all_errors.contains("File") && all_errors.contains("not found") {
            println!(
                "{}",
                "Hint: Check that all referenced files exist and paths are correct.".dimmed()
            );
        } else if all_errors.contains("Missing") && all_errors.contains("inserted") {
            println!(
                "{}",
                "Hint: Check for unmatched braces, brackets, or dollar signs.".dimmed()
            );
        }

        bail!("Compilation failed");
    }

    Ok(())
}

/// Watch for changes and rebuild with live preview
pub async fn watch(file: Option<PathBuf>, port: u16) -> Result<()> {
    let (config, project_root) = load_config_or_default()?;
    let input_file = resolve_input_file(file, &config, &project_root)?;

    let port = if port != 3000 {
        port
    } else {
        config.preview.port
    };

    println!(
        "{} Watching {} for changes",
        "→".cyan(),
        input_file.display().to_string().green()
    );
    println!(
        "{} Preview server starting at {}",
        "→".cyan(),
        format!("http://localhost:{}", port).green()
    );

    server::start_preview_server(input_file, project_root, config, port).await
}

/// Validate/lint the document
pub async fn check(file: Option<PathBuf>) -> Result<()> {
    let (config, project_root) = load_config_or_default()?;
    let input_file = resolve_input_file(file, &config, &project_root)?;

    println!(
        "{} Checking {}",
        "→".cyan(),
        input_file.display().to_string().green()
    );

    let content = std::fs::read_to_string(&input_file)?;
    let result = validator::validate(&content, &input_file, &config.validation)?;

    // Print diagnostics
    let mut error_count = 0;
    let mut warning_count = 0;

    for diagnostic in &result.diagnostics {
        match diagnostic.severity {
            validator::Severity::Error => {
                error_count += 1;
                print_diagnostic(&input_file, diagnostic, "error", "red");
            }
            validator::Severity::Warning => {
                warning_count += 1;
                print_diagnostic(&input_file, diagnostic, "warning", "yellow");
            }
            validator::Severity::Info => {
                print_diagnostic(&input_file, diagnostic, "info", "blue");
            }
        }
    }

    println!();
    if error_count > 0 {
        println!(
            "{} {} error(s), {} warning(s)",
            "✗".red().bold(),
            error_count.to_string().red(),
            warning_count.to_string().yellow()
        );
        if config.validation.strict || error_count > 0 {
            bail!("Validation failed");
        }
    } else if warning_count > 0 {
        println!(
            "{} {} warning(s)",
            "⚠".yellow().bold(),
            warning_count.to_string().yellow()
        );
        if config.validation.strict {
            bail!("Validation failed (strict mode)");
        }
    } else {
        println!("{} No issues found", "✓".green().bold());
    }

    Ok(())
}

fn print_diagnostic(
    file: &std::path::Path,
    diag: &validator::Diagnostic,
    level: &str,
    _color: &str,
) {
    let location = format!("{}:{}:{}", file.display(), diag.line, diag.column);

    let level_colored = match level {
        "error" => level.red().bold(),
        "warning" => level.yellow().bold(),
        _ => level.blue().bold(),
    };

    println!("{}: {}", level_colored, diag.message);
    println!("  {} {}", "-->".blue(), location.dimmed());

    if let Some(suggestion) = &diag.suggestion {
        println!("  {} {}", "help:".green(), suggestion);
    }
    println!();
}

/// Template management
pub async fn templates(action: TemplateAction) -> Result<()> {
    match action {
        TemplateAction::List => {
            println!("{}", "Available templates:".bold());
            println!();
            for template in templates::list_templates() {
                println!(
                    "  {} - {}",
                    template.name.green(),
                    template.description.dimmed()
                );
            }
            println!();
            println!(
                "{}",
                "Use 'texcraft init --template <name>' to create a new project".dimmed()
            );
        }
        TemplateAction::Add { path } => {
            templates::add_template(&path)?;
            println!(
                "{} Added template from {}",
                "✓".green(),
                path.display().to_string().green()
            );
        }
        TemplateAction::Remove { name } => {
            templates::remove_template(&name)?;
            println!("{} Removed template '{}'", "✓".green(), name.green());
        }
        TemplateAction::Show { name } => {
            let template = templates::get_template(&name)
                .ok_or_else(|| anyhow!("Template '{}' not found", name))?;
            println!("{}: {}", "Template".bold(), name.green());
            println!("{}: {}", "Description".bold(), template.description);
            println!();
            println!("{}", "main.tex preview:".bold());
            println!("{}", "─".repeat(40).dimmed());
            // Show first 20 lines
            for line in template.main_tex.lines().take(20) {
                println!("{}", line.dimmed());
            }
            if template.main_tex.lines().count() > 20 {
                println!("{}", "...".dimmed());
            }
        }
    }

    Ok(())
}

/// Get completions for editor integration
pub async fn complete(file: PathBuf, line: usize, col: usize) -> Result<()> {
    let content = std::fs::read_to_string(&file)?;
    let completions = completion::get_completions(&content, &file, line, col)?;

    // Output as JSON for editor consumption
    let json = serde_json::to_string_pretty(&completions)?;
    println!("{}", json);

    Ok(())
}

/// Export document to different formats
pub async fn export(file: Option<PathBuf>, format: ExportFormat) -> Result<()> {
    let (config, project_root) = load_config_or_default()?;
    let input_file = resolve_input_file(file, &config, &project_root)?;

    let format_str = match format {
        ExportFormat::Pdf => "PDF",
        ExportFormat::Html => "HTML",
        ExportFormat::Docx => "DOCX",
    };

    println!(
        "{} Exporting {} to {}",
        "→".cyan(),
        input_file.display().to_string().green(),
        format_str.green()
    );

    match format {
        ExportFormat::Pdf => {
            // Just build normally (with caching)
            build(Some(input_file), None, None, false).await?;
        }
        ExportFormat::Html => {
            // Use htlatex or make4ht
            compiler::export_html(&input_file, &project_root).await?;
        }
        ExportFormat::Docx => {
            // Use pandoc
            compiler::export_docx(&input_file, &project_root).await?;
        }
    }

    Ok(())
}

/// Load config from file or use defaults
fn load_config_or_default() -> Result<(Config, PathBuf)> {
    match Config::find_and_load()? {
        Some((config, root)) => Ok((config, root)),
        None => Ok((Config::default(), std::env::current_dir()?)),
    }
}

/// Resolve the input file path
fn resolve_input_file(
    file: Option<PathBuf>,
    config: &Config,
    project_root: &std::path::Path,
) -> Result<PathBuf> {
    let path = match file {
        Some(f) => {
            if f.is_absolute() {
                f
            } else {
                std::env::current_dir()?.join(f)
            }
        }
        None => config.main_file(project_root),
    };

    if !path.exists() {
        bail!("File not found: {}", path.display());
    }

    Ok(path)
}

/// Journal-specific templates
pub async fn journal(action: JournalAction) -> Result<()> {
    match action {
        JournalAction::List => {
            println!("{}", "Supported Academic Journals:".bold());
            println!();
            println!(
                "  {:6} {:45} {}",
                "Code".cyan().bold(),
                "Journal".cyan().bold(),
                "Publisher".cyan().bold()
            );
            println!("  {}", "─".repeat(70).dimmed());

            for (j, _desc) in journals::list_journals() {
                println!(
                    "  {:6} {:45} {}",
                    j.code().to_uppercase().green(),
                    j.full_name(),
                    j.publisher().dimmed()
                );
            }
            println!();
            println!(
                "{}",
                "Use 'texcraft journal info <code>' to see style details".dimmed()
            );
            println!(
                "{}",
                "Use 'texcraft journal table/figure/chart' to generate templates".dimmed()
            );
        }

        JournalAction::Info { journal: code } => {
            let j = Journal::from_code(&code).ok_or_else(|| {
                anyhow!(
                    "Unknown journal code '{}'. Use 'texcraft journal list' to see available journals.",
                    code
                )
            })?;

            let style = journals::JournalStyle::for_journal(j);

            println!("{}", j.full_name().bold().cyan());
            println!("{}", "═".repeat(50).cyan());
            println!();

            println!("{}", "General Information:".bold());
            println!("  Publisher:      {}", j.publisher());
            println!("  Citation Style: {}", j.citation_style());
            println!();

            println!("{}", "Table Formatting:".bold());
            println!("  Decimal Places: {}", style.table_style.decimal_places);
            println!("  Numbering:      {}", style.table_style.numbering);
            println!(
                "  Correlation:    {} triangle",
                style.table_style.correlation_placement
            );
            println!("  Notes Style:    {}", style.table_style.notes_style);
            println!("  Significance:   {}", style.table_style.significance_style);
            println!();

            println!("{}", "Figure Formatting:".bold());
            println!(
                "  Color Allowed:  {}",
                if style.figure_style.allow_color {
                    "Yes (online), B&W (print)"
                } else {
                    "No"
                }
            );
            println!("  Format:         {}", style.figure_style.preferred_format);
            println!(
                "  Min Resolution: {} DPI",
                style.figure_style.min_resolution
            );
            println!("  Line Weight:    {}", style.figure_style.line_weight);
            println!();

            println!("{}", "Manuscript Style:".bold());
            println!(
                "  Font:           {} {}pt",
                style.general_style.font, style.general_style.font_size
            );
            println!("  Spacing:        {}", style.general_style.line_spacing);
            println!("  Margins:        {}", style.general_style.margins);
            if style.general_style.page_limit > 0 {
                println!("  Page Limit:     {} pages", style.general_style.page_limit);
            }
        }

        JournalAction::Table {
            journal: code,
            table_type,
            output,
        } => {
            let j = Journal::from_code(&code)
                .ok_or_else(|| anyhow!("Unknown journal code '{}'", code))?;

            let template_type = match table_type {
                TableType::Descriptive => journals::templates::TemplateType::DescriptiveStats,
                TableType::Correlation => journals::templates::TemplateType::CorrelationMatrix,
                TableType::Regression => journals::templates::TemplateType::RegressionTable,
                TableType::Hypothesis => journals::templates::TemplateType::HypothesisTable,
            };

            let template = journals::templates::get_template(j, template_type);

            if let Some(output_path) = output {
                std::fs::write(&output_path, &template)?;
                println!(
                    "{} Generated {} table template for {} → {}",
                    "✓".green(),
                    format!("{:?}", table_type).to_lowercase().green(),
                    j.code().to_uppercase().cyan(),
                    output_path.display().to_string().green()
                );
            } else {
                println!("{}", template);
            }
        }

        JournalAction::Figure {
            journal: code,
            figure_type,
            output,
        } => {
            let j = Journal::from_code(&code)
                .ok_or_else(|| anyhow!("Unknown journal code '{}'", code))?;

            let template_type = match figure_type {
                FigureType::Theoretical => journals::templates::TemplateType::TheoreticalModel,
                FigureType::Empirical => journals::templates::TemplateType::EmpiricalModel,
                FigureType::Mediation => journals::templates::TemplateType::MediationModel,
                FigureType::Moderation => journals::templates::TemplateType::ModerationPlot,
            };

            let template = journals::templates::get_template(j, template_type);

            if let Some(output_path) = output {
                std::fs::write(&output_path, &template)?;
                println!(
                    "{} Generated {} figure template for {} → {}",
                    "✓".green(),
                    format!("{:?}", figure_type).to_lowercase().green(),
                    j.code().to_uppercase().cyan(),
                    output_path.display().to_string().green()
                );
            } else {
                println!("{}", template);
            }
        }

        JournalAction::Chart {
            journal: code,
            chart_type,
            output,
        } => {
            let j = Journal::from_code(&code)
                .ok_or_else(|| anyhow!("Unknown journal code '{}'", code))?;

            let template_type = match chart_type {
                ChartType::Bar => journals::templates::TemplateType::BarChart,
                ChartType::Line => journals::templates::TemplateType::LineGraph,
                ChartType::Scatter => journals::templates::TemplateType::ScatterPlot,
                ChartType::Interaction => journals::templates::TemplateType::InteractionPlot,
            };

            let template = journals::templates::get_template(j, template_type);

            if let Some(output_path) = output {
                std::fs::write(&output_path, &template)?;
                println!(
                    "{} Generated {} chart template for {} → {}",
                    "✓".green(),
                    format!("{:?}", chart_type).to_lowercase().green(),
                    j.code().to_uppercase().cyan(),
                    output_path.display().to_string().green()
                );
            } else {
                println!("{}", template);
            }
        }

        JournalAction::Example {
            journal: code,
            output,
        } => {
            let j = Journal::from_code(&code)
                .ok_or_else(|| anyhow!("Unknown journal code '{}'", code))?;

            let document = journals::templates::generate_example_document(j);
            std::fs::write(&output, &document)?;

            println!(
                "{} Generated complete example document for {} → {}",
                "✓".green(),
                j.full_name().cyan(),
                output.display().to_string().green()
            );
            println!();
            println!("{}", "The document includes:".bold());
            println!("  • Descriptive statistics table");
            println!("  • Correlation matrix");
            println!("  • Regression results table");
            println!("  • Hypothesis summary table");
            println!("  • Theoretical model figure");
            println!("  • Mediation model figure");
            println!("  • Moderation plot");
            println!("  • Bar chart");
            println!();
            println!("{}", "Compile with: texcraft build <output-file>".dimmed());
        }

        JournalAction::Preamble { journal: code } => {
            let j = Journal::from_code(&code)
                .ok_or_else(|| anyhow!("Unknown journal code '{}'", code))?;

            let preamble = journals::templates::get_preamble(j);
            println!("{}", preamble);
        }
    }

    Ok(())
}

/// AI-powered copilot for statistical output
pub async fn copilot(action: CopilotAction) -> Result<()> {
    match action {
        CopilotAction::Process {
            input,
            journal,
            output_type,
            output_file,
            context,
            no_stream,
        } => {
            // Read input from file or stdin
            let content = if let Some(input_path) = input {
                copilot::read_input_file(&input_path)?
            } else {
                // Read from stdin
                use std::io::Read;
                let mut buffer = String::new();
                std::io::stdin().read_to_string(&mut buffer)?;
                buffer
            };

            if content.trim().is_empty() {
                bail!("No input provided. Specify --input <file> or pipe content via stdin.");
            }

            // Parse journal
            let journal = journal.map(|code| {
                Journal::from_code(&code).ok_or_else(|| {
                    anyhow!("Unknown journal code '{}'. Use 'texcraft journal list' to see available journals.", code)
                })
            }).transpose()?;

            // Build config
            let config = CopilotConfig {
                journal,
                stream: !no_stream,
                ..Default::default()
            };

            // Detect source
            let detected_source = copilot::detect_source(&content);
            if let Some(source) = detected_source {
                println!("{} Detected: {}", "→".cyan(), source.green());
            }

            // Build request
            let output_type_enum = match output_type {
                CopilotOutputType::Table => OutputType::Table,
                CopilotOutputType::Figure => OutputType::Figure,
                CopilotOutputType::Both => OutputType::Both,
                CopilotOutputType::Auto => OutputType::Auto,
            };

            let mut request = CopilotRequest::new(content).with_output_type(output_type_enum);

            if let Some(source) = detected_source {
                request = request.with_source(source);
            }

            if let Some(ctx) = context {
                request = request.with_context(ctx);
            }

            // Create session and process
            let mut session = CopilotSession::new(config)?;

            println!();
            if no_stream {
                println!("{}", "Processing...".dimmed());
            }

            let response = session.process_request(&request).await?;

            // Output result
            if let Some(output_path) = output_file {
                std::fs::write(&output_path, &response.latex)?;
                println!();
                println!(
                    "{} LaTeX saved to {}",
                    "✓".green().bold(),
                    output_path.display().to_string().green()
                );
            } else if no_stream && !response.latex.is_empty() {
                println!();
                println!("{}", "─".repeat(60).dimmed());
                println!("{}", response.latex);
            }
        }

        CopilotAction::Interactive { journal, no_stream } => {
            let journal = journal.map(|code| {
                Journal::from_code(&code).ok_or_else(|| {
                    anyhow!("Unknown journal code '{}'. Use 'texcraft journal list' to see available journals.", code)
                })
            }).transpose()?;

            let config = CopilotConfig {
                journal,
                stream: !no_stream,
                ..Default::default()
            };

            let mut session = CopilotSession::new(config)?;
            session.run_interactive().await?;
        }

        CopilotAction::Explain { input, no_stream } => {
            // Read input from file or stdin
            let content = if let Some(input_path) = input {
                copilot::read_input_file(&input_path)?
            } else {
                use std::io::Read;
                let mut buffer = String::new();
                std::io::stdin().read_to_string(&mut buffer)?;
                buffer
            };

            if content.trim().is_empty() {
                bail!("No input provided. Specify --input <file> or pipe content via stdin.");
            }

            let config = CopilotConfig {
                stream: !no_stream,
                ..Default::default()
            };

            let session = CopilotSession::new(config)?;

            println!();
            if no_stream {
                println!("{}", "Analyzing...".dimmed());
            }

            let explanation = session.explain(&content).await?;

            if no_stream {
                println!();
                println!("{}", explanation);
            }
        }
    }

    Ok(())
}

/// Statistical table templates (no AI required)
pub async fn stats(action: StatsAction) -> Result<()> {
    match action {
        StatsAction::List => {
            println!("{}", "Statistical Table Templates".bold().cyan());
            println!("{}", "═".repeat(70).cyan());
            println!();
            println!("Generate publication-ready LaTeX tables for common analyses.");
            println!("No AI or API key required - just fill in your values.");
            println!();

            // Group by category
            let mut current_category = "";
            for analysis in AnalysisType::all() {
                if analysis.category() != current_category {
                    current_category = analysis.category();
                    println!();
                    println!("{}", current_category.bold().yellow());
                    println!("  {:20} {}", "Code".dimmed(), "Analysis".dimmed());
                    println!("  {}", "─".repeat(50).dimmed());
                }
                println!("  {:20} {}", analysis.code().green(), analysis.name());
            }

            println!();
            println!("{}", "═".repeat(70).cyan());
            println!("{}", "Usage:".bold());
            println!("  {} texcraft stats template regression", "$".dimmed());
            println!(
                "  {} texcraft stats template cox -j amj -o survival_table.tex",
                "$".dimmed()
            );
            println!("  {} texcraft stats template did -j smj", "$".dimmed());
        }

        StatsAction::Template {
            analysis,
            journal,
            output,
        } => {
            let analysis_type = AnalysisType::from_code(&analysis).ok_or_else(|| {
                anyhow!(
                    "Unknown analysis type '{}'. Use 'texcraft stats list' to see available types.",
                    analysis
                )
            })?;

            let journal = journal.map(|code| {
                Journal::from_code(&code).ok_or_else(|| {
                    anyhow!("Unknown journal code '{}'. Use 'texcraft journal list' to see journals.", code)
                })
            }).transpose()?;

            let template = stats::generate_template(analysis_type, journal);

            if let Some(output_path) = output {
                std::fs::write(&output_path, &template)?;
                println!(
                    "{} Generated {} template → {}",
                    "✓".green().bold(),
                    analysis_type.name().cyan(),
                    output_path.display().to_string().green()
                );
                println!();
                println!("{}", "Next steps:".bold());
                println!(
                    "  1. Open {} and fill in your values",
                    output_path.display().to_string().green()
                );
                println!("  2. Replace placeholder data with your results");
                println!("  3. Run {} to validate", "texcraft check".cyan());
                println!("  4. Run {} to compile", "texcraft build".cyan());
            } else {
                println!("{}", template);
            }
        }

        StatsAction::Format {
            input,
            analysis,
            journal,
            output,
        } => {
            // Read the input file
            let content = std::fs::read_to_string(&input)
                .with_context(|| format!("Failed to read file: {}", input.display()))?;

            if content.trim().is_empty() {
                bail!("Input file is empty: {}", input.display());
            }

            // Detect source software
            let detected_source = copilot::detect_source(&content);

            // Parse journal if provided
            let journal = journal.map(|code| {
                Journal::from_code(&code).ok_or_else(|| {
                    anyhow!("Unknown journal code '{}'. Use 'texcraft journal list' to see journals.", code)
                })
            }).transpose()?;

            // Parse analysis type if provided, otherwise try to detect
            let analysis_type = if let Some(code) = analysis {
                Some(AnalysisType::from_code(&code).ok_or_else(|| {
                    anyhow!(
                        "Unknown analysis type '{}'. Use 'texcraft stats list' to see types.",
                        code
                    )
                })?)
            } else {
                detect_analysis_type(&content)
            };

            println!("{}", "Statistical Output Analysis".bold().cyan());
            println!("{}", "═".repeat(60).cyan());
            println!();

            // Show file info
            println!(
                "{}: {}",
                "Input file".bold(),
                input.display().to_string().green()
            );

            // Show detected source
            if let Some(source) = detected_source {
                println!("{}: {}", "Software detected".bold(), source.green());
            } else {
                println!("{}: {}", "Software detected".bold(), "Unknown".yellow());
            }

            // Show analysis type
            if let Some(analysis) = analysis_type {
                println!("{}: {}", "Analysis type".bold(), analysis.name().green());
            } else {
                println!(
                    "{}: {}",
                    "Analysis type".bold(),
                    "Could not auto-detect (specify with -a)".yellow()
                );
            }

            if let Some(j) = &journal {
                println!("{}: {}", "Target journal".bold(), j.full_name().green());
            }

            println!();
            println!("{}", "─".repeat(60).dimmed());
            println!("{}", "File contents:".bold());
            println!("{}", "─".repeat(60).dimmed());

            // Show file content (truncated if very long)
            let lines: Vec<&str> = content.lines().collect();
            let max_lines = 40;
            for (i, line) in lines.iter().enumerate().take(max_lines) {
                println!("{:4} │ {}", (i + 1).to_string().dimmed(), line);
            }
            if lines.len() > max_lines {
                println!(
                    "{}",
                    format!("... ({} more lines)", lines.len() - max_lines).dimmed()
                );
            }

            println!();
            println!("{}", "─".repeat(60).dimmed());

            // Generate template if we know the analysis type
            if let Some(analysis) = analysis_type {
                let template = stats::generate_template(analysis, journal);

                if let Some(output_path) = output {
                    std::fs::write(&output_path, &template)?;
                    println!();
                    println!(
                        "{} Generated {} template → {}",
                        "✓".green().bold(),
                        analysis.name().cyan(),
                        output_path.display().to_string().green()
                    );
                    println!();
                    println!("{}", "Next steps:".bold());
                    println!("  1. Open the template file");
                    println!("  2. Copy values from the output above into the template");
                    println!("  3. Run {} to validate", "texcraft check".cyan());
                    println!("  4. Run {} to compile", "texcraft build".cyan());
                } else {
                    println!();
                    println!("{}", "Suggested template:".bold().green());
                    println!();
                    println!("{}", template);
                    println!();
                    println!(
                        "{}",
                        "Tip: Use -o <file.tex> to save the template directly".dimmed()
                    );
                }
            } else {
                println!();
                println!("{}", "Suggested templates based on output:".bold());
                println!();

                // Suggest likely templates based on content patterns
                let suggestions = suggest_analysis_types(&content);
                if suggestions.is_empty() {
                    println!("  Could not determine analysis type. Try:");
                    println!(
                        "    {} texcraft stats format {} -a regression",
                        "$".dimmed(),
                        input.display()
                    );
                    println!("    {} texcraft stats list  # see all types", "$".dimmed());
                } else {
                    for (analysis, confidence) in suggestions.iter().take(3) {
                        let conf_str = match confidence {
                            c if *c > 0.7 => "(high confidence)".green(),
                            c if *c > 0.4 => "(medium confidence)".yellow(),
                            _ => "(low confidence)".dimmed(),
                        };
                        println!(
                            "  • {} {} {}",
                            analysis.code().cyan(),
                            analysis.name(),
                            conf_str
                        );
                    }
                    println!();
                    println!(
                        "  {} texcraft stats format {} -a <type>",
                        "$".dimmed(),
                        input.display()
                    );
                }
            }
        }

        StatsAction::Form { port } => {
            crate::server::start_stats_form_server(port).await?;
        }

        StatsAction::Guide { analysis } => {
            if let Some(code) = analysis {
                let analysis_type = AnalysisType::from_code(&code)
                    .ok_or_else(|| anyhow!("Unknown analysis type '{}'", code))?;

                println!("{}: {}", "Analysis".bold(), analysis_type.name().cyan());
                println!();

                match analysis_type {
                    AnalysisType::Regression => {
                        println!("{}", "Required values:".bold());
                        println!("  • Variable names");
                        println!("  • B (unstandardized coefficients)");
                        println!("  • SE (standard errors)");
                        println!("  • β (standardized coefficients)");
                        println!("  • p-values");
                        println!("  • R², Adjusted R², F statistic");
                        println!();
                        println!("{}", "Tips:".bold());
                        println!("  • Report standardized (β) for comparing predictors");
                        println!("  • Use 2-3 decimal places for coefficients");
                        println!("  • Use 3 decimal places for p-values (or <.001)");
                    }
                    AnalysisType::Correlation => {
                        println!("{}", "Required values:".bold());
                        println!("  • Variable names (numbered 1, 2, 3...)");
                        println!("  • Correlation coefficients (lower triangle)");
                        println!("  • Means and SDs for each variable");
                        println!();
                        println!("{}", "Tips:".bold());
                        println!("  • Most journals use lower-left triangle");
                        println!("  • Add significance stars (*, **, ***)");
                        println!("  • Include N in the notes");
                    }
                    AnalysisType::Mediation => {
                        println!("{}", "Required values:".bold());
                        println!("  • Path coefficients (a, b, c, c')");
                        println!("  • Standard errors");
                        println!("  • Confidence intervals (bootstrap)");
                        println!("  • Indirect effect (a × b)");
                        println!();
                        println!("{}", "Tips:".bold());
                        println!("  • Use bootstrap CIs (5,000+ samples)");
                        println!("  • Report % mediation if meaningful");
                    }
                    _ => {
                        println!("Use 'texcraft stats template {}' to see the template", code);
                        println!("with placeholder values you can replace.");
                    }
                }
            } else {
                println!("{}", "Four Ways to Format Statistical Tables".bold().cyan());
                println!("{}", "═".repeat(60).cyan());
                println!();

                println!("{}", "Option 1: Web Form (Recommended)".bold().green());
                println!("  Interactive browser interface for creating tables.");
                println!("  Select analysis type, fill in values, copy LaTeX.");
                println!();
                println!("  {} texcraft stats form", "$".dimmed());
                println!();

                println!("{}", "Option 2: CLI Templates".bold().green());
                println!("  Generate templates from the command line.");
                println!("  Edit the .tex file with your values.");
                println!();
                println!(
                    "  {} texcraft stats template regression -j amj -o table.tex",
                    "$".dimmed()
                );
                println!("  {} texcraft stats format output.log -j amj", "$".dimmed());
                println!();

                println!("{}", "Option 3: AI Coding Assistants".bold().green());
                println!("  Works with Claude Code, Codex CLI, Copilot, Cursor, etc.");
                println!("  Point the AI to your output file for formatting help.");
                println!();
                println!(
                    "  {} # In your AI terminal, reference your file:",
                    "$".dimmed()
                );
                println!(
                    "  {} \"Format /path/to/stata_output.log as an AMJ table\"",
                    "$".dimmed()
                );
                println!();

                println!("{}", "Option 4: API Copilot".bold().green());
                println!("  Direct API integration for automated formatting.");
                println!("  Requires ANTHROPIC_API_KEY environment variable.");
                println!();
                println!(
                    "  {} texcraft copilot process -i output.txt -j amj",
                    "$".dimmed()
                );
                println!();

                println!("{}", "─".repeat(60).dimmed());
                println!(
                    "{}",
                    "Recommendation: Start with the web form (Option 1) for the".dimmed()
                );
                println!(
                    "{}",
                    "easiest experience, or CLI templates (Option 2) for scripting.".dimmed()
                );
            }
        }
    }

    Ok(())
}

/// Detect analysis type from statistical output content
fn detect_analysis_type(content: &str) -> Option<AnalysisType> {
    let lower = content.to_lowercase();

    // Check for specific analysis patterns (ordered by specificity)

    // Survival analysis
    if lower.contains("cox proportional")
        || lower.contains("stcox")
        || lower.contains("hazard ratio")
        || lower.contains("proportional hazards")
    {
        return Some(AnalysisType::CoxHazard);
    }
    if lower.contains("kaplan-meier")
        || lower.contains("kaplan meier")
        || lower.contains("survival function")
        || lower.contains("sts graph")
    {
        return Some(AnalysisType::KaplanMeier);
    }
    if lower.contains("competing risk") || lower.contains("stcrreg") {
        return Some(AnalysisType::CompetingRisks);
    }

    // Panel data
    if lower.contains("arellano-bond")
        || lower.contains("xtabond")
        || lower.contains("system gmm")
        || lower.contains("difference gmm")
    {
        return Some(AnalysisType::DynamicGmm);
    }
    if lower.contains("fixed effects")
        || lower.contains("xtreg, fe")
        || (lower.contains("within") && lower.contains("panel"))
    {
        return Some(AnalysisType::FixedEffects);
    }
    if lower.contains("random effects") || lower.contains("xtreg, re") {
        return Some(AnalysisType::RandomEffects);
    }
    if lower.contains("hausman test") || lower.contains("hausman specification") {
        return Some(AnalysisType::HausmanTest);
    }
    if lower.contains("diff-in-diff")
        || lower.contains("difference-in-difference")
        || (lower.contains("treat") && lower.contains("post") && lower.contains("interaction"))
    {
        return Some(AnalysisType::DiffInDiff);
    }

    // Causal inference
    if lower.contains("instrumental variable")
        || lower.contains("2sls")
        || lower.contains("ivreg")
        || lower.contains("first stage")
    {
        return Some(AnalysisType::InstrumentalVariables);
    }
    if lower.contains("heckman")
        || lower.contains("selection model")
        || lower.contains("mills ratio")
        || lower.contains("heckit")
    {
        return Some(AnalysisType::HeckmanSelection);
    }
    if lower.contains("propensity score")
        || lower.contains("pscore")
        || lower.contains("teffects")
        || lower.contains("matching")
    {
        return Some(AnalysisType::PropensityScore);
    }
    if lower.contains("regression discontinuity") || lower.contains("rdrobust") {
        return Some(AnalysisType::RegressionDiscontinuity);
    }

    // SEM / Multilevel
    if lower.contains("structural equation")
        || lower.contains("sem")
        || lower.contains("gsem")
        || lower.contains("lavaan")
    {
        return Some(AnalysisType::Sem);
    }
    if lower.contains("confirmatory factor") || lower.contains("cfa") {
        return Some(AnalysisType::Cfa);
    }
    if lower.contains("mediation")
        || lower.contains("indirect effect")
        || lower.contains("sobel")
        || lower.contains("bootstrap") && lower.contains("mediator")
    {
        return Some(AnalysisType::Mediation);
    }
    if lower.contains("moderation") || lower.contains("interaction") && lower.contains("plot") {
        return Some(AnalysisType::Moderation);
    }
    if lower.contains("multilevel")
        || lower.contains("mixed")
        || lower.contains("hlm")
        || lower.contains("random slope")
    {
        return Some(AnalysisType::Multilevel);
    }

    // Regression variants
    if lower.contains("ordered logit")
        || lower.contains("ologit")
        || lower.contains("ordered probit")
        || lower.contains("oprobit")
    {
        return Some(AnalysisType::OrderedLogit);
    }
    if lower.contains("multinomial") || lower.contains("mlogit") {
        return Some(AnalysisType::Multinomial);
    }
    if lower.contains("poisson") && lower.contains("regression") {
        return Some(AnalysisType::Poisson);
    }
    if lower.contains("negative binomial") || lower.contains("nbreg") {
        return Some(AnalysisType::NegativeBinomial);
    }
    if lower.contains("zero-inflated") || lower.contains("zip") || lower.contains("zinb") {
        return Some(AnalysisType::ZeroInflated);
    }
    if lower.contains("tobit") || lower.contains("censored regression") {
        return Some(AnalysisType::Tobit);
    }
    if lower.contains("quantile regression") || lower.contains("qreg") {
        return Some(AnalysisType::QuantileRegression);
    }
    if lower.contains("logistic")
        || lower.contains("logit")
        || lower.contains("odds ratio")
        || lower.contains("glm") && lower.contains("binomial")
    {
        return Some(AnalysisType::Logistic);
    }

    // Basic analyses
    if lower.contains("correlation") && (lower.contains("matrix") || lower.contains("table")) {
        return Some(AnalysisType::Correlation);
    }
    if lower.contains("t-test")
        || lower.contains("ttest")
        || (lower.contains("group") && lower.contains("mean") && lower.contains("diff"))
    {
        return Some(AnalysisType::TTest);
    }
    if lower.contains("anova")
        || lower.contains("analysis of variance")
        || lower.contains("f-test") && lower.contains("group")
    {
        return Some(AnalysisType::Anova);
    }
    if lower.contains("cronbach")
        || lower.contains("reliability")
        || lower.contains("alpha") && lower.contains("scale")
    {
        return Some(AnalysisType::Reliability);
    }
    if lower.contains("chi-square")
        || lower.contains("chi2")
        || lower.contains("contingency")
        || lower.contains("crosstab")
    {
        return Some(AnalysisType::ChiSquare);
    }
    if lower.contains("descriptive")
        || lower.contains("summarize")
        || (lower.contains("mean")
            && lower.contains("std")
            && lower.contains("min")
            && lower.contains("max"))
    {
        return Some(AnalysisType::Descriptive);
    }

    // Generic regression (catch-all for OLS)
    if lower.contains("regression")
        || lower.contains("regress")
        || lower.contains("coef")
        || lower.contains("coefficient")
        || (lower.contains("r-squared") || lower.contains("r²") || lower.contains("adj r"))
    {
        return Some(AnalysisType::Regression);
    }

    None
}

/// Suggest possible analysis types with confidence scores
fn suggest_analysis_types(content: &str) -> Vec<(AnalysisType, f32)> {
    let lower = content.to_lowercase();
    let mut suggestions: Vec<(AnalysisType, f32)> = Vec::new();

    // Score each analysis type based on keyword presence
    let patterns: &[(AnalysisType, &[&str], f32)] = &[
        // High-specificity patterns
        (
            AnalysisType::CoxHazard,
            &["hazard", "survival", "stcox", "cox"],
            0.3,
        ),
        (
            AnalysisType::DynamicGmm,
            &["gmm", "arellano", "xtabond", "dynamic panel"],
            0.35,
        ),
        (
            AnalysisType::InstrumentalVariables,
            &["2sls", "instrumental", "ivreg", "first stage"],
            0.3,
        ),
        (
            AnalysisType::HeckmanSelection,
            &["heckman", "selection", "mills"],
            0.35,
        ),
        (
            AnalysisType::DiffInDiff,
            &["diff-in-diff", "did", "treatment", "post"],
            0.25,
        ),
        (
            AnalysisType::Sem,
            &["sem", "structural equation", "path", "lavaan"],
            0.3,
        ),
        (
            AnalysisType::Mediation,
            &["mediation", "indirect", "sobel", "mediator"],
            0.3,
        ),
        (
            AnalysisType::Multilevel,
            &["multilevel", "mixed", "hlm", "random slope", "level-2"],
            0.25,
        ),
        // Medium-specificity patterns
        (
            AnalysisType::FixedEffects,
            &["fixed effect", "within", "fe", "xtreg"],
            0.2,
        ),
        (
            AnalysisType::RandomEffects,
            &["random effect", "re", "between"],
            0.2,
        ),
        (
            AnalysisType::Logistic,
            &["logistic", "logit", "odds ratio", "binary"],
            0.2,
        ),
        (
            AnalysisType::OrderedLogit,
            &["ordered", "ordinal", "ologit"],
            0.25,
        ),
        (
            AnalysisType::Poisson,
            &["poisson", "count", "incidence"],
            0.2,
        ),
        (
            AnalysisType::NegativeBinomial,
            &["negative binomial", "nbreg", "overdispersion"],
            0.25,
        ),
        // Lower-specificity patterns
        (
            AnalysisType::Correlation,
            &["correlation", "corr", "pearson", "spearman"],
            0.2,
        ),
        (
            AnalysisType::TTest,
            &["t-test", "ttest", "t test", "group mean"],
            0.2,
        ),
        (
            AnalysisType::Anova,
            &["anova", "f-test", "analysis of variance"],
            0.2,
        ),
        (
            AnalysisType::Regression,
            &[
                "regression",
                "regress",
                "coefficient",
                "r-squared",
                "r²",
                "ols",
            ],
            0.15,
        ),
        (
            AnalysisType::Descriptive,
            &["descriptive", "summary", "mean", "std dev"],
            0.1,
        ),
    ];

    for (analysis, keywords, weight) in patterns {
        let score: f32 = keywords
            .iter()
            .filter(|kw| lower.contains(*kw))
            .map(|_| *weight)
            .sum();

        if score > 0.0 {
            suggestions.push((*analysis, score.min(1.0)));
        }
    }

    // Sort by score descending
    suggestions.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    suggestions
}
