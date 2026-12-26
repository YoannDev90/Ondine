use crate::error::Diagnostic;

pub mod ast;
pub mod check;
pub mod error;
pub mod ir;
pub mod lexer;
pub mod parser;

pub use error::Diagnostic as LangDiagnostic;
pub use check::check;
pub use parser::parse;
