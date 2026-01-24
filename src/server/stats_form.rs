//! Web-based form interface for statistical table generation

use anyhow::{Context, Result};
use axum::{
    extract::{Multipart, Query},
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use colored::Colorize;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tower_http::cors::CorsLayer;

use crate::copilot;
use crate::journals::Journal;
use crate::stats::{self, AnalysisType};

/// Start the stats form server
pub async fn start_stats_form_server(port: u16) -> Result<()> {
    let app = Router::new()
        .route("/", get(index_handler))
        .route("/api/analyses", get(list_analyses))
        .route("/api/journals", get(list_journals))
        .route("/api/template", get(get_template))
        .route("/api/analyze", post(analyze_file))
        .layer(CorsLayer::permissive());

    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .context(format!("Failed to bind to port {}", port))?;

    let url = format!("http://localhost:{}", port);
    println!(
        "{} Stats form server running at {}",
        "✓".green().bold(),
        url.cyan()
    );
    println!("{}", "Press Ctrl+C to stop".dimmed());

    // Open browser
    let browser_url = url.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let _ = open_browser(&browser_url);
    });

    axum::serve(listener, app).await?;
    Ok(())
}

/// Serve the main form page
async fn index_handler() -> Html<String> {
    Html(STATS_FORM_HTML.to_string())
}

#[derive(Serialize)]
struct AnalysisInfo {
    code: String,
    name: String,
    category: String,
}

/// List available analysis types
async fn list_analyses() -> Json<Vec<AnalysisInfo>> {
    let analyses: Vec<AnalysisInfo> = AnalysisType::all()
        .into_iter()
        .map(|a| AnalysisInfo {
            code: a.code().to_string(),
            name: a.name().to_string(),
            category: a.category().to_string(),
        })
        .collect();
    Json(analyses)
}

#[derive(Serialize)]
struct JournalInfo {
    code: String,
    name: String,
}

/// List available journals
async fn list_journals() -> Json<Vec<JournalInfo>> {
    let journals: Vec<JournalInfo> = crate::journals::list_journals()
        .into_iter()
        .map(|(j, _)| JournalInfo {
            code: j.code().to_string(),
            name: j.full_name().to_string(),
        })
        .collect();
    Json(journals)
}

#[derive(Deserialize)]
struct TemplateQuery {
    analysis: String,
    journal: Option<String>,
}

/// Get a template for the specified analysis type
async fn get_template(Query(params): Query<TemplateQuery>) -> impl IntoResponse {
    let analysis = match AnalysisType::from_code(&params.analysis) {
        Some(a) => a,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                format!("Unknown analysis type: {}", params.analysis),
            )
                .into_response()
        }
    };

    let journal = params
        .journal
        .as_ref()
        .and_then(|code| Journal::from_code(code));

    let template = stats::generate_template(analysis, journal);
    template.into_response()
}

#[derive(Serialize)]
struct AnalyzeResponse {
    success: bool,
    content: String,
    software: Option<String>,
    analysis_type: Option<String>,
    analysis_name: Option<String>,
    suggested_types: Vec<SuggestedType>,
    error: Option<String>,
}

#[derive(Serialize)]
struct SuggestedType {
    code: String,
    name: String,
    confidence: String,
}

/// Analyze uploaded file content
async fn analyze_file(mut multipart: Multipart) -> Json<AnalyzeResponse> {
    let mut content = String::new();

    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("file") {
            if let Ok(bytes) = field.bytes().await {
                content = String::from_utf8_lossy(&bytes).to_string();
            }
        }
    }

    if content.is_empty() {
        return Json(AnalyzeResponse {
            success: false,
            content: String::new(),
            software: None,
            analysis_type: None,
            analysis_name: None,
            suggested_types: vec![],
            error: Some("No file content received".to_string()),
        });
    }

    // Detect software
    let software = copilot::detect_source(&content);

    // Detect analysis type
    let analysis_type = detect_analysis_type(&content);
    let analysis_name = analysis_type.map(|a| a.name().to_string());
    let analysis_code = analysis_type.map(|a| a.code().to_string());

    // Get suggestions
    let suggested_types: Vec<SuggestedType> = suggest_analysis_types(&content)
        .into_iter()
        .take(5)
        .map(|(a, conf)| SuggestedType {
            code: a.code().to_string(),
            name: a.name().to_string(),
            confidence: if conf > 0.6 {
                "high".to_string()
            } else if conf > 0.3 {
                "medium".to_string()
            } else {
                "low".to_string()
            },
        })
        .collect();

    Json(AnalyzeResponse {
        success: true,
        content,
        software: software.map(|s| s.to_string()),
        analysis_type: analysis_code,
        analysis_name,
        suggested_types,
        error: None,
    })
}

/// Detect analysis type from content (same logic as CLI)
fn detect_analysis_type(content: &str) -> Option<AnalysisType> {
    let lower = content.to_lowercase();

    // Survival analysis
    if lower.contains("cox proportional")
        || lower.contains("stcox")
        || lower.contains("hazard ratio")
        || lower.contains("proportional hazards")
    {
        return Some(AnalysisType::CoxHazard);
    }
    if lower.contains("kaplan-meier") || lower.contains("kaplan meier") {
        return Some(AnalysisType::KaplanMeier);
    }

    // Panel data
    if lower.contains("arellano-bond")
        || lower.contains("xtabond")
        || lower.contains("system gmm")
        || lower.contains("difference gmm")
    {
        return Some(AnalysisType::DynamicGmm);
    }
    if lower.contains("fixed effects") || lower.contains("xtreg, fe") {
        return Some(AnalysisType::FixedEffects);
    }
    if lower.contains("random effects") || lower.contains("xtreg, re") {
        return Some(AnalysisType::RandomEffects);
    }
    if lower.contains("diff-in-diff") || lower.contains("difference-in-difference") {
        return Some(AnalysisType::DiffInDiff);
    }

    // Causal inference
    if lower.contains("instrumental variable") || lower.contains("2sls") || lower.contains("ivreg")
    {
        return Some(AnalysisType::InstrumentalVariables);
    }
    if lower.contains("heckman") || lower.contains("selection model") {
        return Some(AnalysisType::HeckmanSelection);
    }
    if lower.contains("propensity score") || lower.contains("pscore") {
        return Some(AnalysisType::PropensityScore);
    }

    // SEM / Multilevel
    if lower.contains("structural equation") || lower.contains("lavaan") {
        return Some(AnalysisType::Sem);
    }
    if lower.contains("mediation") || lower.contains("indirect effect") {
        return Some(AnalysisType::Mediation);
    }
    if lower.contains("multilevel") || lower.contains("mixed") || lower.contains("hlm") {
        return Some(AnalysisType::Multilevel);
    }

    // Regression variants
    if lower.contains("ordered logit") || lower.contains("ologit") {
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
    if lower.contains("logistic") || lower.contains("logit") || lower.contains("odds ratio") {
        return Some(AnalysisType::Logistic);
    }

    // Basic analyses
    if lower.contains("correlation") && (lower.contains("matrix") || lower.contains("table")) {
        return Some(AnalysisType::Correlation);
    }
    if lower.contains("t-test") || lower.contains("ttest") {
        return Some(AnalysisType::TTest);
    }
    if lower.contains("anova") || lower.contains("analysis of variance") {
        return Some(AnalysisType::Anova);
    }
    if lower.contains("cronbach") || lower.contains("reliability") {
        return Some(AnalysisType::Reliability);
    }
    if lower.contains("chi-square") || lower.contains("chi2") {
        return Some(AnalysisType::ChiSquare);
    }
    if lower.contains("descriptive") || lower.contains("summarize") {
        return Some(AnalysisType::Descriptive);
    }

    // Generic regression
    if lower.contains("regression")
        || lower.contains("regress")
        || lower.contains("coef")
        || lower.contains("r-squared")
        || lower.contains("r²")
    {
        return Some(AnalysisType::Regression);
    }

    None
}

/// Suggest analysis types with confidence
fn suggest_analysis_types(content: &str) -> Vec<(AnalysisType, f32)> {
    let lower = content.to_lowercase();
    let mut suggestions: Vec<(AnalysisType, f32)> = Vec::new();

    let patterns: &[(AnalysisType, &[&str], f32)] = &[
        (
            AnalysisType::CoxHazard,
            &["hazard", "survival", "stcox", "cox"],
            0.3,
        ),
        (
            AnalysisType::DynamicGmm,
            &["gmm", "arellano", "xtabond"],
            0.35,
        ),
        (
            AnalysisType::InstrumentalVariables,
            &["2sls", "instrumental", "ivreg"],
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
            &["mediation", "indirect", "sobel"],
            0.3,
        ),
        (
            AnalysisType::Multilevel,
            &["multilevel", "mixed", "hlm", "random slope"],
            0.25,
        ),
        (
            AnalysisType::FixedEffects,
            &["fixed effect", "within", "xtreg"],
            0.2,
        ),
        (
            AnalysisType::RandomEffects,
            &["random effect", "between"],
            0.2,
        ),
        (
            AnalysisType::Logistic,
            &["logistic", "logit", "odds ratio"],
            0.2,
        ),
        (
            AnalysisType::Correlation,
            &["correlation", "corr", "pearson"],
            0.2,
        ),
        (
            AnalysisType::Regression,
            &["regression", "regress", "coefficient", "r-squared"],
            0.15,
        ),
        (
            AnalysisType::Descriptive,
            &["descriptive", "summary", "mean", "std"],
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

    suggestions.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    suggestions
}

/// Open URL in default browser
fn open_browser(url: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(url).spawn()?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open").arg(url).spawn()?;
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", url])
            .spawn()?;
    }
    Ok(())
}

const STATS_FORM_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>TexCraft - Statistical Table Generator</title>
    <style>
        :root {
            --bg-primary: #1a1b26;
            --bg-secondary: #24283b;
            --bg-tertiary: #414868;
            --text-primary: #c0caf5;
            --text-secondary: #a9b1d6;
            --text-muted: #565f89;
            --accent: #7aa2f7;
            --accent-hover: #89b4fa;
            --success: #9ece6a;
            --warning: #e0af68;
            --error: #f7768e;
            --border: #414868;
        }
        * { box-sizing: border-box; margin: 0; padding: 0; }
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: var(--bg-primary);
            color: var(--text-primary);
            line-height: 1.6;
            min-height: 100vh;
        }
        .container { max-width: 1200px; margin: 0 auto; padding: 2rem; }
        header {
            text-align: center;
            margin-bottom: 2rem;
            padding-bottom: 1rem;
            border-bottom: 1px solid var(--border);
        }
        h1 { font-size: 1.75rem; color: var(--accent); margin-bottom: 0.25rem; }
        .subtitle { color: var(--text-muted); font-size: 0.95rem; }

        /* Steps */
        .steps { display: flex; gap: 0.5rem; margin-bottom: 2rem; justify-content: center; }
        .step {
            display: flex; align-items: center; gap: 0.5rem;
            padding: 0.5rem 1rem; border-radius: 20px;
            background: var(--bg-secondary); color: var(--text-muted);
            font-size: 0.875rem;
        }
        .step.active { background: var(--accent); color: var(--bg-primary); }
        .step.done { background: var(--success); color: var(--bg-primary); }
        .step-num {
            width: 22px; height: 22px; border-radius: 50%;
            background: var(--bg-tertiary); display: flex;
            align-items: center; justify-content: center;
            font-weight: 600; font-size: 0.75rem;
        }
        .step.active .step-num, .step.done .step-num { background: rgba(0,0,0,0.2); }

        /* Panels */
        .panel {
            background: var(--bg-secondary);
            border-radius: 8px; padding: 1.5rem;
            border: 1px solid var(--border);
            margin-bottom: 1.5rem;
        }
        .panel-title {
            font-size: 1rem; font-weight: 600;
            margin-bottom: 1rem; color: var(--text-primary);
            display: flex; align-items: center; gap: 0.5rem;
        }
        .hidden { display: none !important; }

        /* Upload area */
        .upload-area {
            border: 2px dashed var(--border);
            border-radius: 8px; padding: 3rem 2rem;
            text-align: center; cursor: pointer;
            transition: all 0.2s;
        }
        .upload-area:hover, .upload-area.dragover {
            border-color: var(--accent);
            background: rgba(122, 162, 247, 0.05);
        }
        .upload-icon { font-size: 3rem; margin-bottom: 1rem; opacity: 0.5; }
        .upload-text { color: var(--text-secondary); margin-bottom: 0.5rem; }
        .upload-hint { color: var(--text-muted); font-size: 0.85rem; }
        #file-input { display: none; }

        /* Detection results */
        .detection-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 1rem; margin-bottom: 1rem; }
        .detection-item {
            background: var(--bg-primary); padding: 1rem;
            border-radius: 6px; border: 1px solid var(--border);
        }
        .detection-label { font-size: 0.75rem; color: var(--text-muted); margin-bottom: 0.25rem; text-transform: uppercase; }
        .detection-value { font-weight: 600; color: var(--accent); }
        .detection-value.unknown { color: var(--warning); }

        /* File preview */
        .file-preview {
            background: var(--bg-primary); border-radius: 6px;
            padding: 1rem; max-height: 200px; overflow-y: auto;
            font-family: 'SF Mono', 'Consolas', monospace;
            font-size: 0.8rem; color: var(--text-secondary);
            white-space: pre-wrap; word-break: break-all;
            border: 1px solid var(--border);
        }

        /* Form controls */
        .form-row { display: grid; grid-template-columns: 1fr 1fr; gap: 1rem; margin-bottom: 1rem; }
        @media (max-width: 600px) { .form-row { grid-template-columns: 1fr; } }
        .form-group { margin-bottom: 1rem; }
        label { display: block; font-size: 0.85rem; color: var(--text-secondary); margin-bottom: 0.5rem; }
        select, input, textarea {
            width: 100%; padding: 0.75rem;
            border: 1px solid var(--border); border-radius: 6px;
            background: var(--bg-primary); color: var(--text-primary);
            font-size: 0.95rem;
        }
        select:focus, input:focus, textarea:focus { outline: none; border-color: var(--accent); }

        /* Buttons */
        .btn {
            display: inline-flex; align-items: center; justify-content: center;
            gap: 0.5rem; padding: 0.75rem 1.5rem;
            border: none; border-radius: 6px;
            font-size: 0.95rem; font-weight: 500;
            cursor: pointer; transition: all 0.2s;
        }
        .btn-primary { background: var(--accent); color: var(--bg-primary); }
        .btn-primary:hover { background: var(--accent-hover); }
        .btn-secondary { background: var(--bg-tertiary); color: var(--text-primary); }
        .btn-secondary:hover { background: var(--border); }
        .btn-success { background: var(--success); color: var(--bg-primary); }
        .btn-group { display: flex; gap: 0.75rem; flex-wrap: wrap; }
        .btn:disabled { opacity: 0.5; cursor: not-allowed; }

        /* LaTeX output */
        .latex-output {
            width: 100%; min-height: 400px; padding: 1rem;
            border: 1px solid var(--border); border-radius: 6px;
            background: var(--bg-primary); color: var(--text-primary);
            font-family: 'SF Mono', 'Consolas', monospace;
            font-size: 0.85rem; line-height: 1.5;
            resize: vertical;
        }

        /* Suggestions */
        .suggestions { display: flex; flex-wrap: wrap; gap: 0.5rem; margin-top: 0.5rem; }
        .suggestion {
            padding: 0.375rem 0.75rem; border-radius: 4px;
            background: var(--bg-tertiary); color: var(--text-secondary);
            font-size: 0.8rem; cursor: pointer; transition: all 0.2s;
        }
        .suggestion:hover { background: var(--accent); color: var(--bg-primary); }
        .suggestion.high { border-left: 3px solid var(--success); }
        .suggestion.medium { border-left: 3px solid var(--warning); }
        .suggestion.low { border-left: 3px solid var(--text-muted); }

        /* Toast */
        .toast {
            position: fixed; bottom: 2rem; right: 2rem;
            background: var(--success); color: var(--bg-primary);
            padding: 0.75rem 1.5rem; border-radius: 6px;
            font-weight: 500; opacity: 0; transform: translateY(10px);
            transition: all 0.3s; pointer-events: none;
        }
        .toast.show { opacity: 1; transform: translateY(0); }

        /* Instructions */
        .instructions {
            background: var(--bg-tertiary); border-radius: 6px;
            padding: 1rem; margin-top: 1rem;
            font-size: 0.85rem; color: var(--text-secondary);
        }
        .instructions strong { color: var(--text-primary); }
        .instructions code {
            background: var(--bg-primary); padding: 0.125rem 0.375rem;
            border-radius: 4px; font-family: monospace; color: var(--accent);
        }
    </style>
</head>
<body>
    <div class="container">
        <header>
            <h1>TexCraft Statistical Tables</h1>
            <p class="subtitle">Upload your statistical output → Get publication-ready LaTeX</p>
        </header>

        <div class="steps">
            <div class="step active" id="step1-indicator">
                <span class="step-num">1</span> Upload Output
            </div>
            <div class="step" id="step2-indicator">
                <span class="step-num">2</span> Configure
            </div>
            <div class="step" id="step3-indicator">
                <span class="step-num">3</span> Edit & Export
            </div>
        </div>

        <!-- Step 1: Upload -->
        <div id="step1" class="panel">
            <h2 class="panel-title">📁 Upload Statistical Output</h2>
            <div class="upload-area" id="upload-area">
                <div class="upload-icon">📄</div>
                <div class="upload-text">Drop your file here or click to browse</div>
                <div class="upload-hint">Supports Stata (.log, .smcl), R (.txt, .Rout), SPSS, SAS, Python output</div>
                <input type="file" id="file-input" accept=".log,.txt,.smcl,.lst,.Rout,.out">
            </div>
            <div class="instructions">
                <strong>Tip:</strong> Export your regression/analysis output to a text file from your stats software, then upload it here.
            </div>
        </div>

        <!-- Step 2: Configure (hidden initially) -->
        <div id="step2" class="panel hidden">
            <h2 class="panel-title">⚙️ Configure Table</h2>

            <div class="detection-grid">
                <div class="detection-item">
                    <div class="detection-label">Software Detected</div>
                    <div class="detection-value" id="detected-software">—</div>
                </div>
                <div class="detection-item">
                    <div class="detection-label">Analysis Type</div>
                    <div class="detection-value" id="detected-analysis">—</div>
                </div>
            </div>

            <div id="suggestions-area" class="hidden">
                <label>Other possible analysis types:</label>
                <div class="suggestions" id="suggestions"></div>
            </div>

            <details style="margin: 1rem 0;">
                <summary style="cursor: pointer; color: var(--text-muted); font-size: 0.85rem;">Show uploaded content</summary>
                <div class="file-preview" id="file-preview"></div>
            </details>

            <div class="form-row">
                <div class="form-group">
                    <label for="analysis-select">Analysis Type</label>
                    <select id="analysis-select"></select>
                </div>
                <div class="form-group">
                    <label for="journal-select">Target Journal (optional)</label>
                    <select id="journal-select">
                        <option value="">Generic format</option>
                    </select>
                </div>
            </div>

            <div class="form-row">
                <div class="form-group">
                    <label for="table-title">Table Title</label>
                    <input type="text" id="table-title" placeholder="e.g., Regression Results Predicting Performance">
                </div>
                <div class="form-group">
                    <label for="table-notes">Additional Notes</label>
                    <input type="text" id="table-notes" placeholder="e.g., Robust standard errors in parentheses">
                </div>
            </div>

            <div class="btn-group">
                <button class="btn btn-secondary" onclick="resetUpload()">← Upload Different File</button>
                <button class="btn btn-primary" onclick="generateTable()">Generate Table →</button>
            </div>
        </div>

        <!-- Step 3: Edit & Export (hidden initially) -->
        <div id="step3" class="panel hidden">
            <h2 class="panel-title">✏️ Edit & Export</h2>

            <p style="color: var(--text-secondary); margin-bottom: 1rem; font-size: 0.9rem;">
                Edit the LaTeX below to replace placeholder values with your actual data, then copy or download.
            </p>

            <textarea class="latex-output" id="latex-output" spellcheck="false"></textarea>

            <div class="btn-group" style="margin-top: 1rem;">
                <button class="btn btn-secondary" onclick="goToStep(2)">← Back to Configure</button>
                <button class="btn btn-primary" onclick="copyLatex()">📋 Copy to Clipboard</button>
                <button class="btn btn-success" onclick="downloadLatex()">💾 Download .tex</button>
            </div>

            <div class="instructions">
                <strong>Next steps:</strong><br>
                1. Replace the placeholder values (0.45, 0.23, etc.) with your actual coefficients<br>
                2. Update variable names to match your study<br>
                3. Paste into your LaTeX document or compile with <code>texcraft build</code>
            </div>
        </div>
    </div>

    <div class="toast" id="toast">Copied to clipboard!</div>

    <script>
        let currentStep = 1;
        let uploadedContent = '';
        let analyses = [];
        let journals = [];

        // Initialize
        document.addEventListener('DOMContentLoaded', async () => {
            await loadAnalyses();
            await loadJournals();
            setupUpload();
        });

        async function loadAnalyses() {
            const response = await fetch('/api/analyses');
            analyses = await response.json();

            const select = document.getElementById('analysis-select');
            let currentCategory = '';
            let optgroup = null;

            for (const a of analyses) {
                if (a.category !== currentCategory) {
                    currentCategory = a.category;
                    optgroup = document.createElement('optgroup');
                    optgroup.label = currentCategory;
                    select.appendChild(optgroup);
                }
                const option = document.createElement('option');
                option.value = a.code;
                option.textContent = a.name;
                optgroup.appendChild(option);
            }
        }

        async function loadJournals() {
            const response = await fetch('/api/journals');
            journals = await response.json();

            const select = document.getElementById('journal-select');
            for (const j of journals) {
                const option = document.createElement('option');
                option.value = j.code;
                option.textContent = j.name;
                select.appendChild(option);
            }
        }

        function setupUpload() {
            const area = document.getElementById('upload-area');
            const input = document.getElementById('file-input');

            area.addEventListener('click', () => input.click());

            area.addEventListener('dragover', (e) => {
                e.preventDefault();
                area.classList.add('dragover');
            });

            area.addEventListener('dragleave', () => {
                area.classList.remove('dragover');
            });

            area.addEventListener('drop', (e) => {
                e.preventDefault();
                area.classList.remove('dragover');
                if (e.dataTransfer.files.length) {
                    handleFile(e.dataTransfer.files[0]);
                }
            });

            input.addEventListener('change', (e) => {
                if (e.target.files.length) {
                    handleFile(e.target.files[0]);
                }
            });
        }

        async function handleFile(file) {
            const formData = new FormData();
            formData.append('file', file);

            try {
                const response = await fetch('/api/analyze', {
                    method: 'POST',
                    body: formData
                });
                const result = await response.json();

                if (result.success) {
                    uploadedContent = result.content;

                    // Update detection display
                    const softwareEl = document.getElementById('detected-software');
                    softwareEl.textContent = result.software || 'Unknown';
                    softwareEl.classList.toggle('unknown', !result.software);

                    const analysisEl = document.getElementById('detected-analysis');
                    analysisEl.textContent = result.analysis_name || 'Not detected';
                    analysisEl.classList.toggle('unknown', !result.analysis_name);

                    // Set detected analysis in dropdown
                    if (result.analysis_type) {
                        document.getElementById('analysis-select').value = result.analysis_type;
                    }

                    // Show suggestions
                    const suggestionsArea = document.getElementById('suggestions-area');
                    const suggestionsEl = document.getElementById('suggestions');
                    suggestionsEl.innerHTML = '';

                    if (result.suggested_types.length > 0) {
                        suggestionsArea.classList.remove('hidden');
                        for (const s of result.suggested_types) {
                            const btn = document.createElement('button');
                            btn.className = `suggestion ${s.confidence}`;
                            btn.textContent = s.name;
                            btn.onclick = () => {
                                document.getElementById('analysis-select').value = s.code;
                            };
                            suggestionsEl.appendChild(btn);
                        }
                    } else {
                        suggestionsArea.classList.add('hidden');
                    }

                    // Show file preview
                    document.getElementById('file-preview').textContent =
                        result.content.substring(0, 2000) + (result.content.length > 2000 ? '\n...' : '');

                    goToStep(2);
                } else {
                    alert('Error: ' + (result.error || 'Failed to analyze file'));
                }
            } catch (err) {
                alert('Error uploading file: ' + err.message);
            }
        }

        async function generateTable() {
            const analysis = document.getElementById('analysis-select').value;
            const journal = document.getElementById('journal-select').value;
            const title = document.getElementById('table-title').value;
            const notes = document.getElementById('table-notes').value;

            let url = `/api/template?analysis=${encodeURIComponent(analysis)}`;
            if (journal) url += `&journal=${encodeURIComponent(journal)}`;

            const response = await fetch(url);
            let latex = await response.text();

            // Replace placeholders
            if (title) latex = latex.replace('{TITLE}', title);
            latex = latex.replace('{NOTES}', notes);

            document.getElementById('latex-output').value = latex;
            goToStep(3);
        }

        function goToStep(step) {
            currentStep = step;

            // Update step indicators
            for (let i = 1; i <= 3; i++) {
                const indicator = document.getElementById(`step${i}-indicator`);
                indicator.classList.remove('active', 'done');
                if (i < step) indicator.classList.add('done');
                if (i === step) indicator.classList.add('active');
            }

            // Show/hide panels
            document.getElementById('step1').classList.toggle('hidden', step !== 1);
            document.getElementById('step2').classList.toggle('hidden', step !== 2);
            document.getElementById('step3').classList.toggle('hidden', step !== 3);
        }

        function resetUpload() {
            uploadedContent = '';
            document.getElementById('file-input').value = '';
            goToStep(1);
        }

        function copyLatex() {
            const textarea = document.getElementById('latex-output');
            textarea.select();
            document.execCommand('copy');

            const toast = document.getElementById('toast');
            toast.classList.add('show');
            setTimeout(() => toast.classList.remove('show'), 2000);
        }

        function downloadLatex() {
            const latex = document.getElementById('latex-output').value;
            const analysis = document.getElementById('analysis-select').value;

            const blob = new Blob([latex], { type: 'text/plain' });
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = `${analysis}_table.tex`;
            a.click();
            URL.revokeObjectURL(url);
        }
    </script>
</body>
</html>
"##;
