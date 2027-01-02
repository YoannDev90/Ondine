use crate::ast::Rgba;
use crate::error::Diagnostic;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Ident(String),
    Number(f64),
    Color(Rgba),
    Duration(f64),
    Str(String),
    Punct(char),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Spanned {
    pub token: Token,
    pub line: u32,
    pub col: u32,
    /// How many characters the token covers, so a message can underline it.
    pub len: u32,
}

const PUNCT: &str = "{}()[]:,.><+-*/=";

pub fn tokenize(src: &str) -> Result<Vec<Spanned>, Diagnostic> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut line = 1u32;
    let mut col = 1u32;

    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            i += 1;
            line += 1;
            col = 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            col += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
                col += 1;
            }
            continue;
        }

        let (start_line, start_col) = (line, col);

        if c == '#' {
            let mut hex = String::new();
            i += 1;
            col += 1;
            while i < chars.len() && chars[i].is_ascii_hexdigit() {
                hex.push(chars[i]);
                i += 1;
                col += 1;
            }
            let color = Rgba::from_hex(&format!("#{hex}")).ok_or_else(|| {
                Diagnostic::new(start_line, start_col, format!("invalid colour '#{hex}'"))
            })?;
            out.push(Spanned {
                token: Token::Color(color),
                line: start_line,
                col: start_col,
                len: col - start_col,
            });
            continue;
        }

        if c.is_ascii_digit() {
            let mut text = String::new();
            while i < chars.len() && chars[i].is_ascii_digit() {
                text.push(chars[i]);
                i += 1;
                col += 1;
            }
            if chars.get(i) == Some(&'.') && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit()) {
                text.push('.');
                i += 1;
                col += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    text.push(chars[i]);
                    i += 1;
                    col += 1;
                }
            }
            let value: f64 = text.parse().map_err(|_| {
                Diagnostic::new(start_line, start_col, format!("invalid number '{text}'"))
            })?;

            if chars.get(i).is_some_and(|d| d.is_alphabetic()) {
                let mut unit = String::new();
                while i < chars.len() && chars[i].is_alphanumeric() {
                    unit.push(chars[i]);
                    i += 1;
                    col += 1;
                }
                let seconds = match unit.as_str() {
                    "s" => value,
                    "ms" => value / 1000.0,
                    "m" => value * 60.0,
                    "h" => value * 3600.0,
                    other => {
                        return Err(Diagnostic::new(
                            start_line,
                            start_col,
                            format!("unknown duration unit '{other}'"),
                        ))
                    }
                };
                out.push(Spanned {
                    token: Token::Duration(seconds),
                    line: start_line,
                    col: start_col,
                    len: col - start_col,
                });
            } else {
                out.push(Spanned {
                    token: Token::Number(value),
                    line: start_line,
                    col: start_col,
                    len: col - start_col,
                });
            }
            continue;
        }

        if c.is_alphabetic() || c == '_' {
            let mut ident = String::new();
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                ident.push(chars[i]);
                i += 1;
                col += 1;
            }
            out.push(Spanned {
                token: Token::Ident(ident),
                line: start_line,
                col: start_col,
                len: col - start_col,
            });
            continue;
        }

        if c == '"' {
            i += 1;
            col += 1;
            let mut text = String::new();
            let mut closed = false;
            while i < chars.len() {
                match chars[i] {
                    '\\' => {
                        i += 1;
                        col += 1;
                        match chars.get(i) {
                            Some('n') => text.push('\n'),
                            Some('t') => text.push('\t'),
                            Some('"') => text.push('"'),
                            Some('\\') => text.push('\\'),
                            Some(other) => text.push(*other),
                            None => break,
                        }
                        i += 1;
                        col += 1;
                    }
                    '"' => {
                        i += 1;
                        col += 1;
                        closed = true;
                        break;
                    }
                    '\n' => break,
                    other => {
                        text.push(other);
                        i += 1;
                        col += 1;
                    }
                }
            }
            if !closed {
                return Err(Diagnostic::new(
                    start_line,
                    start_col,
                    "unterminated string literal",
                ));
            }
            out.push(Spanned {
                token: Token::Str(text),
                line: start_line,
                col: start_col,
                len: col - start_col,
            });
            continue;
        }

        if PUNCT.contains(c) {
            out.push(Spanned {
                token: Token::Punct(c),
                line: start_line,
                col: start_col,
                len: col - start_col,
            });
            i += 1;
            col += 1;
            continue;
        }

        return Err(Diagnostic::new(
            line,
            col,
            format!("unexpected character '{c}'"),
        ));
    }

    Ok(out)
}
