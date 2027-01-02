use std::fmt;

/// One thing wrong with a scene, and where to look.
///
/// `line` and `col` are one-based, `len` is how many characters of that line
/// the message is about, so a renderer can underline the word instead of
/// pointing at it. `help` is the sentence an author needs after the fact: what
/// to write instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub line: u32,
    pub col: u32,
    pub len: u32,
    pub message: String,
    pub help: Option<String>,
}

impl Diagnostic {
    pub fn new(line: u32, col: u32, message: impl Into<String>) -> Self {
        Self {
            line,
            col,
            len: 1,
            message: message.into(),
            help: None,
        }
    }

    /// A diagnostic about the `len` characters starting at `col`: the word the
    /// author has to change.
    pub fn span(line: u32, col: u32, len: u32, message: impl Into<String>) -> Self {
        Self {
            len: len.max(1),
            ..Self::new(line, col, message)
        }
    }

    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// The one-line form, `line:col: message`, which is what editors read. It
    /// needs no source, so it stays usable from a log.
    pub fn one_line(&self) -> String {
        format!("{}:{}: {}", self.line, self.col, self.message)
    }

    /// The same line, then the source under it with a caret and the help:
    ///
    /// ```text
    /// 3:41: expected a value after 'follows'
    /// 3 |   palette: [ #04121a, #2a6f8f ] follows
    ///   |                                   ^^^^^^^
    ///   = help: write a value, e.g. `follows cpu.load`
    /// ```
    ///
    /// The first line keeps the `line:col: message` shape, so a caller that
    /// prefixes the file name still gives an editor something to jump to.
    pub fn render(&self, source: &str) -> String {
        let mut out = self.one_line();
        let Some(text) = source.lines().nth(self.line.saturating_sub(1) as usize) else {
            return match &self.help {
                Some(help) => out + &format!("\n   = help: {help}"),
                None => out,
            };
        };
        let number = self.line.to_string();
        let gutter = " ".repeat(number.len());
        // Tabs count as the four spaces the snippet shows them as, so the caret
        // still lands under the word on an indented scene.
        let mut offset = 0usize;
        for c in text.chars().take(self.col.saturating_sub(1) as usize) {
            offset += if c == '\t' { 4 } else { 1 };
        }
        let shown = text.replace('\t', "    ");
        let room = shown.chars().count().saturating_sub(offset);
        let carets = (self.len as usize).clamp(1, room.max(1));
        out.push_str(&format!("\n{number} | {shown}"));
        out.push_str(&format!(
            "\n{gutter} | {}{}",
            " ".repeat(offset),
            "^".repeat(carets)
        ));
        if let Some(help) = &self.help {
            out.push_str(&format!("\n{gutter} = help: {help}"));
        }
        out
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.one_line())
    }
}

impl std::error::Error for Diagnostic {}

/// The candidate closest to `word`, when one is close enough to be a typo
/// rather than a different word entirely.
pub fn nearest<'a>(word: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let budget = match word.chars().count() {
        0..=4 => 1,
        5..=8 => 2,
        _ => 3,
    };
    let mut best: Option<(usize, &str)> = None;
    for candidate in candidates {
        // A word identical to a candidate is not a typo of it.
        if candidate == word {
            continue;
        }
        let distance = distance(word, candidate);
        if distance > budget {
            continue;
        }
        if best.map_or(true, |(closest, _)| distance < closest) {
            best = Some((distance, candidate));
        }
    }
    best.map(|(_, candidate)| candidate)
}

/// Levenshtein distance over characters, case folded: `Cpu.Load` is a typo of
/// `cpu.load`, not a different word.
fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().flat_map(char::to_lowercase).collect();
    let b: Vec<char> = b.chars().flat_map(char::to_lowercase).collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0usize; b.len() + 1];
    for (i, left) in a.iter().enumerate() {
        current[0] = i + 1;
        for (j, right) in b.iter().enumerate() {
            let substitution = previous[j] + usize::from(left != right);
            current[j + 1] = substitution.min(previous[j + 1] + 1).min(current[j] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_near_miss_is_offered_and_a_stranger_is_not() {
        let signals = ["cpu.load", "ram.used", "time.day"];
        assert_eq!(nearest("cpu.laod", signals), Some("cpu.load"));
        assert_eq!(nearest("Cpu.Load", signals), Some("cpu.load"));
        assert_eq!(nearest("weather.rain", signals), None);
        // The word itself is never offered back.
        assert_eq!(nearest("stars", ["stars", "strands"]), None);
    }

    #[test]
    fn the_caret_underlines_the_word_and_the_help_follows() {
        let source = "scene \"x\" {\n  palette: [ #04121a ] follows\n}\n";
        let diagnostic = Diagnostic::span(2, 24, 7, "expected a value after 'follows'")
            .with_help("write a value, e.g. `follows cpu.load`");
        let rendered = diagnostic.render(source);
        let lines: Vec<&str> = rendered.lines().collect();
        assert_eq!(lines[0], "2:24: expected a value after 'follows'");
        assert_eq!(lines[1], "2 |   palette: [ #04121a ] follows");
        assert_eq!(lines[2], "  |                        ^^^^^^^");
        assert_eq!(lines[3], "  = help: write a value, e.g. `follows cpu.load`");
    }

    #[test]
    fn a_caret_on_a_tabbed_line_still_lands_under_the_word() {
        let source = "\t\tcenter: (0.5, 0.5)\n";
        let rendered = Diagnostic::span(1, 3, 6, "unexpected 'center'").render(source);
        assert_eq!(
            rendered.lines().nth(1),
            Some("1 |         center: (0.5, 0.5)")
        );
        assert_eq!(rendered.lines().nth(2), Some("  |         ^^^^^^"));
    }

    #[test]
    fn a_span_running_past_the_line_stops_at_its_end() {
        // One caret is always drawn, even when the span starts on the newline.
        let rendered = Diagnostic::span(1, 8, 40, "long").render("abc def\n");
        assert_eq!(rendered.lines().nth(2), Some("  |        ^"));
    }
}
