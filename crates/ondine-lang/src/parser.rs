use crate::ast::{
    Action, CmpOp, Expr, ExprKind, Family, Finish, Layer, Let, Modifier, Op, Param, Rgba, Rule,
    Scene, Span,
};
use crate::error::{nearest, Diagnostic};
use crate::lexer::{tokenize, Spanned, Token};

const FINISH_TERMS: [&str; 5] = ["bloom", "vignette", "grain", "aberration", "dither"];

/// Every key the scene body takes, in the order the manual lists them. A
/// misspelt one is offered the closest of these.
const SCENE_KEYS: [&str; 25] = [
    "background",
    "palette",
    "center",
    "strands",
    "filaments",
    "stars",
    "ripple",
    "caustic",
    "smoke",
    "crystal",
    "ocean",
    "aurora",
    "moon",
    "precip",
    "ridge",
    "bolt",
    "frond",
    "surface",
    "finish",
    "let",
    "mirror",
    "tile",
    "kaleidoscope",
    "polar",
    "text",
];

pub fn parse(src: &str) -> Result<Scene, Diagnostic> {
    let tokens = tokenize(src)?;
    Parser {
        toks: tokens,
        pos: 0,
    }
    .parse_file()
}

struct Parser {
    toks: Vec<Spanned>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Spanned> {
        self.toks.get(self.pos)
    }

    fn peek_ident(&self) -> Option<&str> {
        match self.peek().map(|s| &s.token) {
            Some(Token::Ident(name)) => Some(name.as_str()),
            _ => None,
        }
    }

    /// Take a bare word, the way `mirror: x` names its axes.
    /// The finish block: four named amounts, each optional.
    fn parse_finish(&mut self) -> Result<Finish, Diagnostic> {
        self.pos += 1;
        self.expect_punct('{')?;
        let mut finish = Finish::default();
        loop {
            if self.eat_punct('}') {
                break;
            }
            let name_span = self.span_at(self.pos);
            let name = match self.peek_ident().map(|s| s.to_string()) {
                Some(name) => name,
                None => return Err(self.error("expected a finish term")),
            };
            if !FINISH_TERMS.contains(&name.as_str()) {
                let mut diagnostic = name_span.diag(format!("unknown finish term '{name}'"));
                diagnostic = match nearest(&name, FINISH_TERMS) {
                    Some(close) => diagnostic.with_help(format!("did you mean '{close}'?")),
                    None => {
                        diagnostic.with_help(format!("finish takes {}", FINISH_TERMS.join(", ")))
                    }
                };
                return Err(diagnostic);
            }
            self.pos += 1;
            self.expect_punct(':')?;
            let value = self.take_number()?;
            // A finish term is a dose between none and all of it, so the range
            // is checked where the number is, not in a later pass.
            if !(0.0..=1.0).contains(&value) {
                return Err(self
                    .prev_span()
                    .diag(format!("finish {name} must be between 0 and 1")));
            }
            match name.as_str() {
                "bloom" => finish.bloom = value,
                "vignette" => finish.vignette = value,
                "grain" => finish.grain = value,
                "aberration" => finish.aberration = value,
                "dither" => finish.dither = value,
                _ => unreachable!("checked above"),
            }
            self.eat_punct(',');
        }
        Ok(finish)
    }

    /// A fold may be written once: a second one changes nothing the author can
    /// see, so it is refused where it is written.
    fn note_fold(
        &self,
        folds: &mut Vec<(&'static str, Span)>,
        name: &'static str,
        span: Span,
    ) -> Result<(), Diagnostic> {
        if let Some((_, first)) = folds.iter().find(|(seen, _)| *seen == name) {
            return Err(span
                .diag(format!("the {name} fold is applied twice"))
                .with_help(format!("the first one is on line {}", first.line)));
        }
        folds.push((name, span));
        Ok(())
    }

    fn take_value_ident(&mut self) -> Result<String, Diagnostic> {
        match self.peek_ident().map(|s| s.to_string()) {
            Some(name) => {
                self.pos += 1;
                Ok(name)
            }
            None => Err(self.error("expected a word here")),
        }
    }

    fn here(&self) -> (u32, u32) {
        self.peek()
            .map(|s| (s.line, s.col))
            .unwrap_or_else(|| self.toks.last().map(|s| (s.line, s.col)).unwrap_or((1, 1)))
    }

    /// The token at `index`, as a span; the last token when it is out of reach.
    fn span_at(&self, index: usize) -> Span {
        match self.toks.get(index) {
            Some(token) => Span::new(token.line, token.col, token.len),
            None => self.prev_span(),
        }
    }

    /// The token just consumed.
    fn prev_span(&self) -> Span {
        self.span_at(self.pos.saturating_sub(1))
    }

    /// A message about the token the parser is looking at, underlined.
    fn error(&self, message: impl Into<String>) -> Diagnostic {
        let span = match self.peek() {
            Some(token) => Span::new(token.line, token.col, token.len),
            None => self.prev_span(),
        };
        span.diag(message)
    }

    fn bump(&mut self) -> Option<Spanned> {
        let token = self.toks.get(self.pos).cloned();
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    fn eat_punct(&mut self, c: char) -> bool {
        if matches!(self.peek().map(|s| &s.token), Some(Token::Punct(p)) if *p == c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect_punct(&mut self, c: char) -> Result<(), Diagnostic> {
        if self.eat_punct(c) {
            Ok(())
        } else {
            Err(self.error(format!("expected '{c}'")))
        }
    }

    fn expect_ident(&mut self, expected: &str) -> Result<(), Diagnostic> {
        match self.peek() {
            Some(Spanned {
                token: Token::Ident(name),
                ..
            }) if name == expected => {
                self.pos += 1;
                Ok(())
            }
            _ => Err(self.error(format!("expected '{expected}'"))),
        }
    }

    fn take_ident(&mut self) -> Result<String, Diagnostic> {
        match self.bump() {
            Some(Spanned {
                token: Token::Ident(name),
                ..
            }) => Ok(name),
            _ => Err(self.error("expected an identifier")),
        }
    }

    fn take_number(&mut self) -> Result<f64, Diagnostic> {
        match self.bump() {
            Some(Spanned {
                token: Token::Number(value),
                ..
            }) => Ok(value),
            _ => Err(self.error("expected a number")),
        }
    }

    fn take_string(&mut self) -> Result<String, Diagnostic> {
        match self.bump() {
            Some(Spanned {
                token: Token::Str(text),
                ..
            }) => Ok(text),
            _ => Err(self.error("expected a string")),
        }
    }

    fn take_color(&mut self) -> Result<Rgba, Diagnostic> {
        match self.bump() {
            Some(Spanned {
                token: Token::Color(color),
                ..
            }) => Ok(color),
            _ => Err(self.error("expected a colour like #0a0d12")),
        }
    }

    fn parse_file(&mut self) -> Result<Scene, Diagnostic> {
        let scene_span = self.span_at(self.pos);
        self.expect_ident("scene")?;
        let name = self.take_string()?;
        self.expect_punct('{')?;

        let mut background = None;
        let mut palette = Vec::new();
        let mut palette_follow = None;
        let mut center = None;
        let mut families = Vec::new();
        let mut filaments = None;
        let mut stars = None;
        let mut ripple = None;
        let mut caustic = None;
        let mut smoke = None;
        let mut crystal = None;
        let mut ocean = None;
        let mut aurora = None;
        let mut moon = None;
        let mut precip = None;
        let mut ridge = None;
        let mut bolt = None;
        let mut frond = None;
        let mut surface = None;
        let mut modifiers: Vec<Modifier> = Vec::new();
        let mut folds: Vec<(&'static str, Span)> = Vec::new();
        let mut lets: Vec<Let> = Vec::new();
        let mut finish = None;

        loop {
            if self.eat_punct('}') {
                break;
            }
            match self.peek_ident().map(|s| s.to_string()) {
                None => return Err(self.error("unexpected end of file inside the scene block")),
                Some(name) => match name.as_str() {
                    "background" => {
                        self.pos += 1;
                        self.expect_punct(':')?;
                        background = Some(self.take_color()?);
                    }
                    "palette" => {
                        self.pos += 1;
                        self.expect_punct(':')?;
                        self.expect_punct('[')?;
                        loop {
                            if self.eat_punct(']') {
                                break;
                            }
                            palette.push(self.take_color()?);
                            if !self.eat_punct(',')
                                && !matches!(self.peek().map(|s| &s.token), Some(Token::Punct(']')))
                            {
                                return Err(self.error("expected ',' or ']' in palette"));
                            }
                        }
                        if self.peek_ident() == Some("follows") {
                            // Both errors below are about the keyword itself, so
                            // they point at it rather than at whatever the parser
                            // had reached by the time it gave up.
                            let keyword = self.span_at(self.pos);
                            if palette_follow.is_some() {
                                return Err(keyword
                                    .diag("the palette already follows a value")
                                    .with_help(
                                        "a palette follows one value: drop the second `follows`",
                                    ));
                            }
                            self.pos += 1;
                            let value = self.parse_expr().map_err(|_| {
                                keyword
                                    .diag("expected a value after 'follows'")
                                    .with_help("write a value, e.g. `follows cpu.load`")
                            })?;
                            // A key name parses as a bare name, so `follows`
                            // at the end of a line swallows the key below it
                            // and fails much later, on a word that looks
                            // innocent. Only another key or the end of the
                            // block may follow a value, so anything else is
                            // that swallow.
                            match self.peek().map(|s| &s.token) {
                                Some(Token::Ident(word)) if word == "follows" => return Err(
                                    keyword
                                        .diag("the palette already follows a value")
                                        .with_help(
                                        "a palette follows one value: drop the second `follows`",
                                    ),
                                ),
                                Some(Token::Punct(':'))
                                | Some(Token::Punct('{'))
                                | Some(Token::Number(_))
                                | Some(Token::Color(_))
                                | Some(Token::Duration(_)) => {
                                    return Err(keyword
                                        .diag("expected a value after 'follows'")
                                        .with_help("write a value, e.g. `follows cpu.load`"))
                                }
                                Some(Token::Ident(word)) if word == "as" => {
                                    return Err(keyword
                                        .diag("expected a value after 'follows'")
                                        .with_help("write a value, e.g. `follows cpu.load`"))
                                }
                                _ => {}
                            }
                            palette_follow = Some(value);
                        }
                    }
                    "center" => {
                        self.pos += 1;
                        self.expect_punct(':')?;
                        self.expect_punct('(')?;
                        let x = self.take_number()?;
                        self.expect_punct(',')?;
                        let y = self.take_number()?;
                        self.expect_punct(')')?;
                        center = Some((x, y));
                    }
                    "strands" => {
                        families.push(self.parse_family()?);
                    }
                    "filaments" => {
                        if filaments.is_some() {
                            return Err(self.error("only one filaments layer per scene"));
                        }
                        filaments = Some(self.parse_layer("filaments")?);
                    }
                    "stars" => {
                        if stars.is_some() {
                            return Err(self.error("only one stars layer per scene"));
                        }
                        stars = Some(self.parse_layer("stars")?);
                    }
                    "ripple" => {
                        if ripple.is_some() {
                            return Err(self.error("only one ripple layer per scene"));
                        }
                        ripple = Some(self.parse_layer("ripple")?);
                    }
                    "caustic" => {
                        if caustic.is_some() {
                            return Err(self.error("only one caustic layer per scene"));
                        }
                        caustic = Some(self.parse_layer("caustic")?);
                    }
                    "smoke" => {
                        if smoke.is_some() {
                            return Err(self.error("only one smoke layer per scene"));
                        }
                        smoke = Some(self.parse_layer("smoke")?);
                    }
                    "crystal" => {
                        if crystal.is_some() {
                            return Err(self.error("only one crystal layer per scene"));
                        }
                        crystal = Some(self.parse_layer("crystal")?);
                    }
                    "ocean" => {
                        if ocean.is_some() {
                            return Err(self.error("only one ocean layer per scene"));
                        }
                        ocean = Some(self.parse_layer("ocean")?);
                    }
                    "finish" => {
                        if finish.is_some() {
                            return Err(self.error("only one finish block per scene"));
                        }
                        finish = Some(self.parse_finish()?);
                    }
                    "precip" => {
                        if precip.is_some() {
                            return Err(self.error("only one precip layer per scene"));
                        }
                        precip = Some(self.parse_layer("precip")?);
                    }
                    "ridge" => {
                        if ridge.is_some() {
                            return Err(self.error("only one ridge layer per scene"));
                        }
                        ridge = Some(self.parse_layer("ridge")?);
                    }
                    "bolt" => {
                        if bolt.is_some() {
                            return Err(self.error("only one bolt layer per scene"));
                        }
                        bolt = Some(self.parse_layer("bolt")?);
                    }
                    "moon" => {
                        if moon.is_some() {
                            return Err(self.error("only one moon layer per scene"));
                        }
                        moon = Some(self.parse_layer("moon")?);
                    }
                    "frond" => {
                        if frond.is_some() {
                            return Err(self.error("only one frond layer per scene"));
                        }
                        frond = Some(self.parse_layer("frond")?);
                    }
                    "surface" => {
                        if surface.is_some() {
                            return Err(self.error("only one surface layer per scene"));
                        }
                        surface = Some(self.parse_layer("surface")?);
                    }
                    "aurora" => {
                        if aurora.is_some() {
                            return Err(self.error("only one aurora layer per scene"));
                        }
                        aurora = Some(self.parse_layer("aurora")?);
                    }
                    "let" => lets.push(self.parse_let()?),
                    "mirror" => {
                        let span = self.span_at(self.pos);
                        self.pos += 1;
                        self.expect_punct(':')?;
                        let axes_span = self.span_at(self.pos);
                        let axes = self.take_value_ident()?;
                        let (x, y) = match axes.as_str() {
                            "x" => (true, false),
                            "y" => (false, true),
                            "xy" | "both" => (true, true),
                            other => {
                                let mut diagnostic = axes_span
                                    .diag(format!("mirror takes x, y or xy, not '{other}'"));
                                if let Some(close) = nearest(other, ["x", "y", "xy", "both"]) {
                                    diagnostic =
                                        diagnostic.with_help(format!("did you mean '{close}'?"));
                                }
                                return Err(diagnostic);
                            }
                        };
                        self.note_fold(&mut folds, "mirror", span)?;
                        modifiers.push(Modifier::Mirror { x, y });
                    }
                    "tile" => {
                        let span = self.span_at(self.pos);
                        self.pos += 1;
                        self.expect_punct(':')?;
                        let count = self.take_number()?;
                        if !(1.0..=8.0).contains(&count) {
                            return Err(self
                                .prev_span()
                                .diag("tile must be between 1 and 8 repeats"));
                        }
                        self.note_fold(&mut folds, "tile", span)?;
                        modifiers.push(Modifier::Tile(count));
                    }
                    "kaleidoscope" => {
                        let span = self.span_at(self.pos);
                        self.pos += 1;
                        self.expect_punct(':')?;
                        let count = self.take_number()?;
                        if !(2.0..=24.0).contains(&count) {
                            return Err(self
                                .prev_span()
                                .diag("kaleidoscope takes between 2 and 24 wedges"));
                        }
                        self.note_fold(&mut folds, "kaleidoscope", span)?;
                        modifiers.push(Modifier::Kaleidoscope(count));
                    }
                    "polar" => {
                        let span = self.span_at(self.pos);
                        self.pos += 1;
                        self.note_fold(&mut folds, "polar", span)?;
                        modifiers.push(Modifier::Polar);
                    }
                    "text" => return Err(self.error("text layers are not supported yet")),
                    "on" | "every" => {
                        return Err(self
                            .error("a rule goes after the scene block, not inside it")
                            .with_help("close the scene with `}`, then write the rule below it"))
                    }
                    other => {
                        let mut diagnostic =
                            self.error(format!("unexpected '{other}' in the scene body"));
                        if let Some(close) = nearest(other, SCENE_KEYS) {
                            diagnostic = diagnostic.with_help(format!("did you mean '{close}'?"));
                        }
                        return Err(diagnostic);
                    }
                },
            }
        }

        let mut rules = Vec::new();
        loop {
            match self.peek_ident().map(|s| s.to_string()) {
                None => break,
                Some(name) if name == "on" => rules.push(self.parse_rule()?),
                Some(name) if name == "every" => rules.push(self.parse_every()?),
                // `let` reads best above the rules it feeds, which is outside
                // the scene block as often as inside it.
                Some(name) if name == "let" => lets.push(self.parse_let()?),
                Some(name) if name == "text" => {
                    return Err(self.error("text layers are not supported yet"))
                }
                Some(name) if name == "scene" => {
                    return Err(self.error("only one scene per file is supported"))
                }
                Some(other) => {
                    let mut diagnostic =
                        self.error(format!("unexpected '{other}' after the scene block"));
                    if let Some(close) = nearest(&other, ["on", "every", "let"]) {
                        diagnostic = diagnostic.with_help(format!("did you mean '{close}'?"));
                    }
                    return Err(diagnostic);
                }
            }
        }

        // A missing `background`, `palette` or `center` is not a parse error:
        // the checker reports it with the rest, so one run lists them all.
        Ok(Scene {
            name,
            span: scene_span,
            background,
            palette,
            palette_follow,
            center,
            families,
            filaments,
            stars,
            ripple,
            caustic,
            smoke,
            crystal,
            ocean,
            aurora,
            moon,
            precip,
            ridge,
            bolt,
            frond,
            surface,
            lets,
            modifiers,
            finish,
            rules,
        })
    }

    fn parse_layer(&mut self, keyword: &str) -> Result<Layer, Diagnostic> {
        let (line, col) = self.here();
        self.expect_ident(keyword)?;
        self.expect_ident("as")?;
        let alias = self.take_ident()?;
        self.expect_punct('{')?;

        let mut params = Vec::new();
        loop {
            if self.eat_punct('}') {
                break;
            }
            match self.peek_ident().map(|s| s.to_string()) {
                None => {
                    return Err(
                        self.error(format!("unexpected end of file inside the {keyword} block"))
                    )
                }
                Some(name) => {
                    let span = self.span_at(self.pos);
                    self.pos += 1;
                    self.expect_punct(':')?;
                    let value = self.parse_expr()?;
                    self.eat_punct(',');
                    params.push(Param { name, value, span });
                }
            }
        }

        Ok(Layer {
            alias,
            params,
            line,
            col,
            keyword_len: keyword.len() as u32,
        })
    }

    fn parse_family(&mut self) -> Result<Family, Diagnostic> {
        let (line, col) = self.here();
        self.expect_ident("strands")?;
        let count_value = self.take_number()?;
        if count_value.fract() != 0.0 || count_value <= 0.0 || count_value > 4096.0 {
            return Err(self.error("strand count must be a whole number between 1 and 4096"));
        }
        self.expect_ident("as")?;
        let alias = self.take_ident()?;
        self.expect_punct('{')?;

        let mut params = Vec::new();
        loop {
            if self.eat_punct('}') {
                break;
            }
            match self.peek_ident().map(|s| s.to_string()) {
                None => return Err(self.error("unexpected end of file inside the family block")),
                Some(name) => {
                    let span = self.span_at(self.pos);
                    self.pos += 1;
                    self.expect_punct(':')?;
                    let value = self.parse_expr()?;
                    self.eat_punct(',');
                    params.push(Param { name, value, span });
                }
            }
        }

        Ok(Family {
            count: count_value as u32,
            alias,
            params,
            line,
            col,
            keyword_len: "strands".len() as u32,
        })
    }

    /// `let name = <expr>`: a value a rule may name instead of a literal.
    fn parse_let(&mut self) -> Result<Let, Diagnostic> {
        self.expect_ident("let")?;
        let start = self.span_at(self.pos);
        let mut name = self.take_ident()?;
        // A dotted name parses so the checker can refuse it by name.
        while self.eat_punct('.') {
            name.push('.');
            name.push_str(&self.take_ident()?);
        }
        let span = start.to(self.prev_span());
        self.expect_punct('=')?;
        let value = self.parse_expr()?;
        if self.eat_punct(',') {
            // A trailing comma is welcome, a second binding on the same line is not.
        }
        Ok(Let { name, span, value })
    }

    /// `every 30s { ... }`: the same actions as `on`, on a clock instead of a
    /// signal.
    fn parse_every(&mut self) -> Result<Rule, Diagnostic> {
        let (line, col) = self.here();
        self.expect_ident("every")?;
        let every = match self.peek().map(|s| s.token.clone()) {
            Some(Token::Duration(seconds)) => {
                self.pos += 1;
                seconds
            }
            _ => self.take_number()?,
        };
        // A threshold is not an error at parse time: the checker says why in
        // words instead of "expected '{'".
        let condition = match self.peek().map(|s| &s.token) {
            Some(Token::Punct('>')) => {
                self.pos += 1;
                Some((CmpOp::Gt, self.take_number()?))
            }
            Some(Token::Punct('<')) => {
                self.pos += 1;
                Some((CmpOp::Lt, self.take_number()?))
            }
            _ => None,
        };
        let actions = self.parse_action_block()?;
        Ok(Rule {
            source: None,
            source_span: None,
            every: Some(every),
            condition,
            actions,
            line,
            col,
        })
    }

    fn parse_rule(&mut self) -> Result<Rule, Diagnostic> {
        let (line, col) = self.here();
        self.expect_ident("on")?;
        let start = self.span_at(self.pos);
        let mut source = self.take_ident()?;
        while self.eat_punct('.') {
            source.push('.');
            source.push_str(&self.take_ident()?);
        }
        let source_span = start.to(self.prev_span());

        let condition = match self.peek().map(|s| &s.token) {
            Some(Token::Punct('>')) => {
                self.pos += 1;
                Some((CmpOp::Gt, self.take_number()?))
            }
            Some(Token::Punct('<')) => {
                self.pos += 1;
                Some((CmpOp::Lt, self.take_number()?))
            }
            _ => None,
        };

        let actions = self.parse_action_block()?;
        Ok(Rule {
            source: Some(source),
            source_span: Some(source_span),
            every: None,
            condition,
            actions,
            line,
            col,
        })
    }

    fn parse_action_block(&mut self) -> Result<Vec<Action>, Diagnostic> {
        self.expect_punct('{')?;
        let mut actions = Vec::new();
        loop {
            if self.eat_punct('}') {
                break;
            }
            if self.peek().is_none() {
                return Err(self.error("unexpected end of file inside the rule block"));
            }
            actions.push(self.parse_action()?);
            self.eat_punct(',');
        }
        Ok(actions)
    }

    fn parse_action(&mut self) -> Result<Action, Diagnostic> {
        let span = self.span_at(self.pos);
        let target = self.take_ident()?;
        self.expect_punct('.')?;
        let name = self.take_ident()?;
        self.expect_punct('(')?;

        let mut args = Vec::new();
        loop {
            if self.eat_punct(')') {
                break;
            }
            let named = match (
                self.peek_ident().map(|s| s.to_string()),
                self.toks.get(self.pos + 1).map(|s| &s.token),
            ) {
                (Some(label), Some(Token::Punct(':'))) => Some(label),
                _ => None,
            };
            match named {
                Some(label) => {
                    self.pos += 2;
                    args.push((Some(label), self.parse_expr()?));
                }
                None => args.push((None, self.parse_expr()?)),
            }
            if !self.eat_punct(',')
                && !matches!(self.peek().map(|s| &s.token), Some(Token::Punct(')')))
            {
                return Err(self.error("expected ',' or ')' in the argument list"));
            }
        }

        Ok(Action {
            target,
            span,
            name,
            args,
        })
    }

    fn parse_expr(&mut self) -> Result<Expr, Diagnostic> {
        self.parse_sum()
    }

    fn parse_sum(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_product()?;
        loop {
            let op = match self.peek().map(|s| &s.token) {
                Some(Token::Punct('+')) => Op::Add,
                Some(Token::Punct('-')) => Op::Sub,
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_product()?;
            let span = left.span.to(right.span);
            left = Expr::new(ExprKind::Binary(op, Box::new(left), Box::new(right)), span);
        }
        Ok(left)
    }

    fn parse_product(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek().map(|s| &s.token) {
                Some(Token::Punct('*')) => Op::Mul,
                Some(Token::Punct('/')) => Op::Div,
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_unary()?;
            let span = left.span.to(right.span);
            left = Expr::new(ExprKind::Binary(op, Box::new(left), Box::new(right)), span);
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, Diagnostic> {
        let minus = match self.peek() {
            Some(token) if matches!(&token.token, Token::Punct('-')) => {
                Some(Span::new(token.line, token.col, token.len))
            }
            _ => None,
        };
        if let Some(minus) = minus {
            self.pos += 1;
            let inner = self.parse_unary()?;
            let span = minus.to(inner.span);
            return Ok(Expr::new(ExprKind::Neg(Box::new(inner)), span));
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_primary()?;
        while self.eat_punct('[') {
            let index = self.parse_expr()?;
            self.expect_punct(']')?;
            let start = expr.span;
            let span = start.to(self.prev_span());
            let kind = match expr.kind {
                ExprKind::Name(name) if name == "palette" => {
                    ExprKind::PaletteIndex(Box::new(index))
                }
                other => {
                    ExprKind::Binary(Op::Add, Box::new(Expr::new(other, start)), Box::new(index))
                }
            };
            expr = Expr::new(kind, span);
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, Diagnostic> {
        let Some(token) = self.bump() else {
            return Err(self.error("expected an expression"));
        };
        let span = Span::new(token.line, token.col, token.len);
        match token.token {
            Token::Number(value) | Token::Duration(value) => {
                Ok(Expr::new(ExprKind::Number(value), span))
            }
            Token::Punct('(') => {
                let first = self.parse_expr()?;
                if self.eat_punct(',') {
                    let second = self.parse_expr()?;
                    self.expect_punct(')')?;
                    let span = span.to(self.prev_span());
                    return Ok(Expr::new(
                        ExprKind::Call("vec2".to_string(), vec![first, second]),
                        span,
                    ));
                }
                self.expect_punct(')')?;
                Ok(first)
            }
            Token::Ident(name) => {
                if self.eat_punct('(') {
                    let mut args = Vec::new();
                    loop {
                        if self.eat_punct(')') {
                            break;
                        }
                        args.push(self.parse_expr()?);
                        if !self.eat_punct(',')
                            && !matches!(self.peek().map(|s| &s.token), Some(Token::Punct(')')))
                        {
                            return Err(self.error("expected ',' or ')' in the call arguments"));
                        }
                    }
                    let span = span.to(self.prev_span());
                    return Ok(Expr::new(ExprKind::Call(name, args), span));
                }
                if name == "i" {
                    return Ok(Expr::new(ExprKind::Index, span));
                }
                // A signal is written `weather.wind`, so a dotted name has to
                // survive the expression parser as one name.
                let mut name = name;
                while self.eat_punct('.') {
                    name.push('.');
                    name.push_str(&self.take_ident()?);
                }
                let span = span.to(self.prev_span());
                Ok(Expr::new(ExprKind::Name(name), span))
            }
            _ => Err(span.diag("expected an expression")),
        }
    }
}
