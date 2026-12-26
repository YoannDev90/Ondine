use crate::error::Diagnostic;

pub mod ast;
pub mod error;
pub mod lexer;
pub mod parser;

pub use error::Diagnostic as LangDiagnostic;
pub use parser::parse;
