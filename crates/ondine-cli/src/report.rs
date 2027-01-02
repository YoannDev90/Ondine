//! Turning language diagnostics into something an author can read.
//!
//! A message on its own says what is wrong; a message with the source line
//! under it, a caret on the word and a help sentence says what to write
//! instead. Every command that can refuse a scene goes through here, so a
//! build, a check and a preview all fail the same way.

use ondine_lang::LangDiagnostic;
use std::path::Path;

/// Print every diagnostic, then how many there were.
///
/// The first line of each one keeps the `file:line:col: message` shape, so an
/// editor or a CI log still has something to jump to; the lines under it are
/// the snippet, the caret and the help.
pub fn print(path: &Path, source: &str, errors: &[LangDiagnostic]) {
    for error in errors {
        let rendered = error.render(source);
        let mut rendered = rendered.lines();
        if let Some(first) = rendered.next() {
            eprintln!("{}:{}", path.display(), first);
        }
        for line in rendered {
            eprintln!("{line}");
        }
    }
    let count = errors.len();
    let plural = if count == 1 { "problem" } else { "problems" };
    eprintln!("{}: {count} {plural}", path.display());
}

/// The same diagnostics as JSON, for an editor or a test that would rather not
/// parse prose.
pub fn json(path: &Path, errors: &[LangDiagnostic]) -> String {
    let file = path.display().to_string();
    let list: Vec<serde_json::Value> = errors
        .iter()
        .map(|error| {
            serde_json::json!({
                "file": file,
                "line": error.line,
                "col": error.col,
                "len": error.len,
                "message": error.message,
                "help": error.help,
            })
        })
        .collect();
    serde_json::to_string_pretty(&list).unwrap_or_else(|_| "[]".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ondine_lang::LangDiagnostic;
    use std::path::Path;

    #[test]
    fn json_carries_every_field_a_tool_needs() {
        let errors = vec![
            LangDiagnostic::span(7, 5, 9, "unknown stars parameter 'brighness'")
                .with_help("did you mean 'brightness'?"),
            LangDiagnostic::new(12, 4, "unknown name 'wat'"),
        ];
        let text = json(Path::new("broken.ond"), &errors);
        let parsed: serde_json::Value = serde_json::from_str(&text).expect("valid json");
        let list = parsed.as_array().expect("an array of diagnostics");
        assert_eq!(list.len(), 2);
        assert_eq!(list[0]["line"], 7);
        assert_eq!(list[0]["col"], 5);
        assert_eq!(list[0]["len"], 9);
        assert_eq!(list[0]["file"], "broken.ond");
        assert_eq!(list[0]["message"], "unknown stars parameter 'brighness'");
        assert_eq!(list[0]["help"], "did you mean 'brightness'?");
        // A diagnostic with no help says so rather than inventing one.
        assert_eq!(list[1]["help"], serde_json::Value::Null);
    }
}
