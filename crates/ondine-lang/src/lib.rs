use crate::error::Diagnostic;

pub mod ast;
pub mod check;
pub mod codegen;
pub mod error;
pub mod ir;
pub mod lexer;
pub mod parser;

pub use error::Diagnostic as LangDiagnostic;
pub use check::check;
pub use parser::parse;

pub const COMPILER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Stable identifier for a scene source, used to name build artifacts.
pub fn scene_hash(source: &str) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(COMPILER_VERSION.as_bytes());
    hasher.update(b"\n");
    hasher.update(source.as_bytes());
    hasher.finalize().to_hex()[..16].to_string()
}
