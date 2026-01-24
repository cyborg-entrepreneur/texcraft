//! LaTeX compiler module - Engine detection and compilation

pub mod cache;
pub mod engine;
pub mod runner;

#[allow(unused_imports)]
pub use cache::CompileCache;
pub use engine::{available_engines, detect_engine, Engine};
#[allow(unused_imports)]
pub use runner::{compile, compile_with_cache, export_docx, export_html, CompileResult};
