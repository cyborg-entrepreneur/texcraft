//! HTTP server for PDF preview

use anyhow::{Context, Result};
use axum::{
    body::Body,
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::{header, Response, StatusCode},
    response::{Html, IntoResponse},
    routing::get,
    Router,
};
use colored::Colorize;
use futures_util::{SinkExt, StreamExt};
use notify::RecursiveMode;
use notify_debouncer_mini::{new_debouncer, DebouncedEventKind};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast;
use tower_http::cors::CorsLayer;

use crate::cli::config::Config;
use crate::compiler::{self, Engine};

/// Shared state for the preview server
struct AppState {
    input_file: PathBuf,
    project_root: PathBuf,
    config: Config,
    pdf_path: PathBuf,
    reload_tx: broadcast::Sender<()>,
}

/// Start the preview server with file watching
pub async fn start_preview_server(
    input_file: PathBuf,
    project_root: PathBuf,
    config: Config,
    port: u16,
) -> Result<()> {
    // Determine PDF path
    let file_stem = input_file
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("document");
    let pdf_path = project_root
        .join(&config.build.output_dir)
        .join(format!("{}.pdf", file_stem));

    // Create broadcast channel for reload notifications
    let (reload_tx, _) = broadcast::channel::<()>(16);

    let state = Arc::new(AppState {
        input_file: input_file.clone(),
        project_root: project_root.clone(),
        config: config.clone(),
        pdf_path,
        reload_tx: reload_tx.clone(),
    });

    // Initial build
    println!("{} Running initial build...", "→".cyan());
    if let Err(e) = build_document(&state).await {
        eprintln!("{} Initial build failed: {}", "⚠".yellow(), e);
    }

    // Set up file watcher with error recovery
    let watch_state = state.clone();
    let watch_tx = reload_tx.clone();
    let watch_path = input_file.parent().unwrap_or(&project_root).to_path_buf();

    tokio::spawn(async move {
        let mut retry_count = 0;
        const MAX_RETRIES: u32 = 3;

        loop {
            match watch_files(watch_path.clone(), watch_state.clone(), watch_tx.clone()).await {
                Ok(_) => break, // Normal exit
                Err(e) => {
                    retry_count += 1;
                    eprintln!();
                    eprintln!("{}", "─".repeat(60).dimmed());
                    eprintln!(
                        "{} File watcher error: {}",
                        "✗".red().bold(),
                        e
                    );

                    if retry_count < MAX_RETRIES {
                        eprintln!(
                            "{} Retrying in 5 seconds... (attempt {}/{})",
                            "→".yellow(),
                            retry_count + 1,
                            MAX_RETRIES
                        );
                        tokio::time::sleep(Duration::from_secs(5)).await;
                    } else {
                        eprintln!(
                            "{} File watching disabled after {} failed attempts.",
                            "✗".red().bold(),
                            MAX_RETRIES
                        );
                        eprintln!(
                            "{} Auto-rebuild is no longer active. Restart texcraft to try again.",
                            "⚠".yellow()
                        );
                        eprintln!("{}", "─".repeat(60).dimmed());
                        break;
                    }
                }
            }
        }
    });

    // Create router
    let app = Router::new()
        .route("/", get(index_handler))
        .route("/pdf", get(pdf_handler))
        .route("/ws", get(ws_handler))
        .layer(CorsLayer::permissive())
        .with_state(state);

    // Try to bind to port, with fallback to nearby ports
    let (listener, actual_port) = try_bind_port(port).await?;

    if actual_port != port {
        println!(
            "{} Port {} was in use, using port {} instead",
            "⚠".yellow(),
            port,
            actual_port
        );
    }

    // Update browser URL if port changed
    let url = format!("http://localhost:{}", actual_port);

    println!(
        "{} Preview server running at {}",
        "✓".green().bold(),
        url.cyan()
    );
    println!("{}", "Press Ctrl+C to stop".dimmed());

    // Open browser if configured (with potentially new port)
    if config.preview.open_browser {
        let browser_url = url.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(500)).await;
            if let Err(e) = open_browser(&browser_url) {
                eprintln!("{} Could not open browser: {}", "⚠".yellow(), e);
            }
        });
    }

    axum::serve(listener, app).await?;

    Ok(())
}

/// Try to bind to the requested port, falling back to nearby ports if in use
async fn try_bind_port(preferred_port: u16) -> Result<(tokio::net::TcpListener, u16)> {
    // Try the preferred port first
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], preferred_port));
    if let Ok(listener) = tokio::net::TcpListener::bind(addr).await {
        return Ok((listener, preferred_port));
    }

    // Try a few nearby ports
    for offset in 1..=10 {
        let port = preferred_port.saturating_add(offset);
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
        if let Ok(listener) = tokio::net::TcpListener::bind(addr).await {
            return Ok((listener, port));
        }
    }

    // If all failed, let the OS assign a port
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .context("Failed to bind to any port")?;

    let actual_port = listener.local_addr()?.port();
    Ok((listener, actual_port))
}

/// Handle index page request
async fn index_handler() -> Html<String> {
    Html(include_str!("static/index.html").to_string())
}

/// Handle PDF file request with retry logic for file locks (Windows)
async fn pdf_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    // Retry up to 3 times with small delays to handle file locks
    const MAX_RETRIES: u32 = 3;
    const RETRY_DELAY_MS: u64 = 100;

    for attempt in 0..MAX_RETRIES {
        match tokio::fs::read(&state.pdf_path).await {
            Ok(contents) => {
                // Verify PDF has valid header (not truncated/being written)
                if contents.len() > 4 && &contents[0..4] == b"%PDF" {
                    return Response::builder()
                        .status(StatusCode::OK)
                        .header(header::CONTENT_TYPE, "application/pdf")
                        .header(header::CACHE_CONTROL, "no-cache, no-store, must-revalidate")
                        .body(Body::from(contents))
                        .unwrap();
                }
                // PDF appears incomplete, retry after delay
                if attempt < MAX_RETRIES - 1 {
                    tokio::time::sleep(Duration::from_millis(RETRY_DELAY_MS)).await;
                    continue;
                }
            }
            Err(e) => {
                // On Windows, file might be locked by PDF reader or still being written
                if attempt < MAX_RETRIES - 1 {
                    // Check if it's a permission/lock error worth retrying
                    if e.kind() == std::io::ErrorKind::PermissionDenied
                        || e.kind() == std::io::ErrorKind::WouldBlock
                    {
                        tokio::time::sleep(Duration::from_millis(RETRY_DELAY_MS)).await;
                        continue;
                    }
                }
            }
        }
    }

    // All retries failed
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .body(Body::from("PDF not found or still being generated. Build may have failed."))
        .unwrap()
}

/// Handle WebSocket connection for live reload
async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();
    let mut reload_rx = state.reload_tx.subscribe();

    // Task to send reload messages
    let send_task = tokio::spawn(async move {
        while reload_rx.recv().await.is_ok() {
            if sender.send(Message::Text("reload".to_string())).await.is_err() {
                break;
            }
        }
    });

    // Task to receive messages (just for keep-alive)
    let recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if matches!(msg, Message::Close(_)) {
                break;
            }
        }
    });

    // Wait for either task to finish
    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }
}

/// Watch files for changes
async fn watch_files(
    watch_path: PathBuf,
    state: Arc<AppState>,
    reload_tx: broadcast::Sender<()>,
) -> Result<()> {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<PathBuf>(100);

    let debounce_duration = Duration::from_millis(state.config.preview.debounce_ms);

    // Create debouncer
    let mut debouncer = new_debouncer(
        debounce_duration,
        move |res: Result<Vec<notify_debouncer_mini::DebouncedEvent>, notify::Error>| {
            if let Ok(events) = res {
                for event in events {
                    if event.kind == DebouncedEventKind::Any {
                        let _ = tx.blocking_send(event.path.clone());
                    }
                }
            }
        },
    )?;

    // Start watching
    debouncer
        .watcher()
        .watch(&watch_path, RecursiveMode::Recursive)?;

    println!(
        "{} Watching {} for changes",
        "→".cyan(),
        watch_path.display().to_string().dimmed()
    );

    // Process file change events with coalescing for rapid saves
    const BUILD_DELAY_MS: u64 = 150; // Wait for additional changes before building
    let mut pending_build = false;
    let mut last_changed_file: Option<std::path::PathBuf> = None;

    loop {
        // Use a timeout to implement build delay
        let timeout = if pending_build {
            Some(Duration::from_millis(BUILD_DELAY_MS))
        } else {
            None
        };

        let event = if let Some(duration) = timeout {
            match tokio::time::timeout(duration, rx.recv()).await {
                Ok(Some(path)) => Some(path),
                Ok(None) => break, // Channel closed
                Err(_) => None, // Timeout - time to build
            }
        } else {
            rx.recv().await
        };

        if let Some(path) = event {
            // Only process .tex and .bib files
            if let Some(ext) = path.extension() {
                let ext_str = ext.to_string_lossy().to_lowercase();
                if ext_str == "tex" || ext_str == "bib" || ext_str == "cls" || ext_str == "sty" {
                    pending_build = true;
                    last_changed_file = Some(path);
                    continue; // Wait for more changes or timeout
                }
            }
        } else if pending_build {
            // Timeout reached, perform the build
            if let Some(ref path) = last_changed_file {
                println!(
                    "{} File changed: {}",
                    "→".cyan(),
                    path.file_name()
                        .map(|s: &std::ffi::OsStr| s.to_string_lossy().to_string())
                        .unwrap_or_default()
                        .yellow()
                );
            }

            match build_document(&state).await {
                Ok(_) => {
                    println!("{} Rebuild successful", "✓".green());
                    let _ = reload_tx.send(());
                }
                Err(e) => {
                    eprintln!("{} Rebuild failed: {}", "✗".red(), e);
                }
            }

            pending_build = false;
            last_changed_file = None;
        } else {
            // Channel closed and no pending build
            break;
        }
    }

    Ok(())
}

/// Build the document
async fn build_document(state: &AppState) -> Result<()> {
    let engine = match state.config.project.engine.as_str() {
        "pdflatex" => Engine::PdfLatex,
        "xelatex" => Engine::XeLatex,
        "lualatex" => Engine::LuaLatex,
        _ => {
            let content = std::fs::read_to_string(&state.input_file)?;
            compiler::detect_engine(&content)
        }
    };

    let output_dir = state.project_root.join(&state.config.build.output_dir);

    let result = compiler::compile(
        &state.input_file,
        &output_dir,
        engine,
        &state.config.build,
    )
    .await?;

    if !result.success {
        anyhow::bail!("Compilation failed");
    }

    Ok(())
}

/// Open URL in default browser
fn open_browser(url: &str) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(url)
            .spawn()
            .context("Failed to open browser")?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .context("Failed to open browser")?;
    }

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", url])
            .spawn()
            .context("Failed to open browser")?;
    }

    Ok(())
}
