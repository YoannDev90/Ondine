use crate::ast::{self, CmpOp, Expr, Op, Rgba};
use crate::error::Diagnostic;
use crate::ir::{
    ActionKind, Channel, CheckedScene, CompiledAction, CompiledRule, Ease, FamilyTable, Program,
    SignalId,
};

const FAMILY_PARAMS: [&str; 7] = ["radius", "sweep", "reach", "width", "color", "dot", "cap"];
const FILAMENT_PARAMS: [&str; 8] = [
    "count", "scale", "warp", "drift", "width", "opacity", "color", "dust",
];

pub fn check(scene: &ast::Scene) -> Result<CheckedScene, Vec<Diagnostic>> {
    let mut errors = Vec::new();

    if scene.families.len() != 1 {
        errors.push(Diagnostic::new(
            1,
            1,
            format!(
                "a scene needs exactly one strands family, found {}",
                scene.families.len()
            ),
        ));
        return Err(errors);
    }

    let family = &scene.families[0];
    let ctx = EvalCtx {
        palette: &scene.palette,
        index: None,
    };

    for (name, _) in &family.params {
        if !FAMILY_PARAMS.contains(&name.as_str()) {
            errors.push(Diagnostic::new(
                family.line,
                family.col,
                format!(
                    "unknown family parameter '{name}' (expected one of {})",
                    FAMILY_PARAMS.join(", ")
                ),
            ));
        }
    }

    for required in ["radius", "sweep", "reach", "width", "color"] {
        if family.param(required).is_none() {
            errors.push(Diagnostic::new(
                family.line,
                family.col,
                format!("family '{}' is missing '{required}'", family.alias),
            ));
        }
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }

    if let Some(expr) = family.param("cap") {
        match expr {
            Expr::Name(name) if name == "round" => {}
            _ => errors.push(Diagnostic::new(
                family.line,
                family.col,
                "only round caps are supported in Phase 1",
            )),
        }
    }

    let count = family.count;
    let mut table = FamilyTable {
        count,
        alias: family.alias.clone(),
        radius_a: 0.0,
        radius_b: 0.0,
        sweep: Vec::with_capacity(count as usize),
        reach: Vec::with_capacity(count as usize),
        width: 0.0,
        dot: 1.0,
        colors: Vec::with_capacity(count as usize),
    };

    let radius = family.param("radius").unwrap();
    match affine_series(radius, count, &ctx) {
        Ok((a, b)) => {
            table.radius_a = a;
            table.radius_b = b;
        }
        Err(message) => errors.push(Diagnostic::new(family.line, family.col, message)),
    }

    let sweep = family.param("sweep").unwrap();
    match series(sweep, count, &ctx) {
        Ok(values) => table.sweep = values,
        Err(message) => errors.push(Diagnostic::new(family.line, family.col, message)),
    }

    let reach = family.param("reach").unwrap();
    match series(reach, count, &ctx) {
        Ok(values) => table.reach = values,
        Err(message) => errors.push(Diagnostic::new(family.line, family.col, message)),
    }

    let width = family.param("width").unwrap();
    match constant(width, &ctx) {
        Ok(value) => table.width = value,
        Err(message) => errors.push(Diagnostic::new(family.line, family.col, message)),
    }

    if let Some(dot) = family.param("dot") {
        match constant(dot, &ctx) {
            Ok(value) => table.dot = value,
            Err(message) => errors.push(Diagnostic::new(family.line, family.col, message)),
        }
    }

    let color = family.param("color").unwrap();
    match color_series(color, count, &ctx) {
        Ok(values) => table.colors = values,
        Err(message) => errors.push(Diagnostic::new(family.line, family.col, message)),
    }

    let filaments = match &scene.filaments {
        Some(layer) => match check_filaments(layer, &ctx) {
            Ok(table) => Some(table),
            Err(mut layer_errors) => {
                errors.append(&mut layer_errors);
                None
            }
        },
        None => None,
    };

    let mut program = Program::default();
    for rule in &scene.rules {
        match compile_rule(rule, family, &ctx) {
            Ok(compiled) => program.rules.push(compiled),
            Err(mut rule_errors) => errors.append(&mut rule_errors),
        }
    }

    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }

    Ok(CheckedScene {
        name: scene.name.clone(),
        background: scene.background,
        palette: scene.palette.clone(),
        center: scene.center,
        family: table,
        filaments,
        program,
    })
}

fn check_filaments(
    layer: &ast::Filaments,
    ctx: &EvalCtx,
) -> Result<crate::ir::FilamentTable, Vec<Diagnostic>> {
    let mut errors = Vec::new();

    for (name, _) in &layer.params {
        if !FILAMENT_PARAMS.contains(&name.as_str()) {
            errors.push(Diagnostic::new(
                layer.line,
                layer.col,
                format!(
                    "unknown filaments parameter '{name}' (expected one of {})",
                    FILAMENT_PARAMS.join(", ")
                ),
            ));
        }
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }

    let mut table = crate::ir::FilamentTable::default();
    for (name, expr) in &layer.params {
        let line = layer.line;
        let col = layer.col;
        match name.as_str() {
            "color" => match ctx.at(0.0).color(expr) {
                Ok(color) => table.color = color,
                Err(message) => errors.push(Diagnostic::new(line, col, message)),
            },
            field => match constant(expr, ctx) {
                Ok(value) if value < 0.0 => errors.push(Diagnostic::new(
                    line,
                    col,
                    format!("filaments '{field}' cannot be negative"),
                )),
                Ok(value) => match field {
                    "count" => table.count = value,
                    "scale" => table.scale = value,
                    "warp" => table.warp = value,
                    "drift" => table.drift = value,
                    "width" => table.width = value,
                    "opacity" => table.opacity = value,
                    "dust" => table.dust = value,
                    _ => unreachable!("validated above"),
                },
                Err(message) => errors.push(Diagnostic::new(line, col, message)),
            },
        }
    }

    if table.count < 1.0 {
        errors.push(Diagnostic::new(layer.line, layer.col, "filaments count must be at least 1"));
    }
    if table.scale <= 0.0 {
        errors.push(Diagnostic::new(layer.line, layer.col, "filaments scale must be positive"));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn compile_rule(
    rule: &ast::Rule,
    family: &ast::Family,
    ctx: &EvalCtx,
) -> Result<CompiledRule, Vec<Diagnostic>> {
    let mut errors = Vec::new();

    let source = match SignalId::from_name(&rule.source) {
        Some(id) => Some(id),
        None => {
            let known: Vec<&str> = SignalId::ALL.iter().map(|s| s.name()).collect();
            errors.push(Diagnostic::new(
                rule.line,
                rule.col,
                format!(
                    "unknown signal '{}' (known: {})",
                    rule.source,
                    known.join(", ")
                ),
            ));
            None
        }
    };

    let mut actions = Vec::new();
    for action in &rule.actions {
        if action.target != family.alias {
            errors.push(Diagnostic::new(
                action.line,
                action.col,
                format!("unknown family '{}'", action.target),
            ));
            continue;
        }
        match compile_action(action, ctx) {
            Ok(compiled) => actions.push(compiled),
            Err(diagnostic) => errors.push(diagnostic),
        }
    }

    match source {
        Some(source) if errors.is_empty() => Ok(CompiledRule {
            source,
            condition: rule.condition,
            actions,
        }),
        _ => Err(errors),
    }
}

fn compile_action(action: &ast::Action, ctx: &EvalCtx) -> Result<CompiledAction, Diagnostic> {
    let fail = |message: String| Diagnostic::new(action.line, action.col, message);
    let positional = action.positional();

    let first_value = || -> Result<f64, Diagnostic> {
        let expr = positional
            .first()
            .ok_or_else(|| fail(format!("{} needs a value", action.name)))?;
        ctx.number(expr).map_err(fail)
    };

    match action.name.as_str() {
        "pulse" => {
            if positional.is_empty() || positional.len() > 1 || action.args.len() > 3 {
                return Err(fail(format!(
                    "pulse expects 1 to 3 arguments, got {}",
                    action.args.len()
                )));
            }
            let value = first_value()?;
            let decay_s = match action.named("over") {
                Some(expr) => ctx.number(expr).map_err(fail)?,
                None => 0.5,
            };
            let ease = match action.named("ease") {
                Some(Expr::Name(name)) => Ease::from_name(name)
                    .ok_or_else(|| fail(format!("unknown easing '{name}'")))?,
                Some(_) => return Err(fail("ease takes an easing name".to_string())),
                None => Ease::Linear,
            };
            Ok(CompiledAction {
                channel: Channel::Energy,
                kind: ActionKind::Push {
                    value,
                    decay_s,
                    ease,
                },
            })
        }
        "tighten" => {
            if positional.len() != 1 {
                return Err(fail(format!(
                    "tighten expects 1 to 2 arguments, got {}",
                    action.args.len()
                )));
            }
            let value = first_value()?;
            let decay_s = match action.named("over") {
                Some(expr) => ctx.number(expr).map_err(fail)?,
                None => 0.5,
            };
            Ok(CompiledAction {
                channel: Channel::Spread,
                kind: ActionKind::Push {
                    value,
                    decay_s,
                    ease: Ease::OutSine,
                },
            })
        }
        "hold" => {
            let value = first_value()?;
            Ok(CompiledAction {
                channel: Channel::Energy,
                kind: ActionKind::Hold(value),
            })
        }
        "release" => Ok(CompiledAction {
            channel: Channel::Energy,
            kind: ActionKind::Release,
        }),
        other => Err(fail(format!(
            "unknown channel '{other}' (expected pulse, tighten, hold or release)"
        ))),
    }
}

struct EvalCtx<'a> {
    palette: &'a [Rgba],
    index: Option<f64>,
}

impl EvalCtx<'_> {
    fn at(&self, index: f64) -> EvalCtx<'_> {
        EvalCtx {
            palette: self.palette,
            index: Some(index),
        }
    }

    fn number(&self, expr: &Expr) -> Result<f64, String> {
        match expr {
            Expr::Number(value) => Ok(*value),
            Expr::Index => self
                .index
                .ok_or_else(|| "i is only valid inside a family".to_string()),
            Expr::Name(name) => match name.as_str() {
                "pi" => Ok(std::f64::consts::PI),
                other => Err(format!("unknown name '{other}'")),
            },
            Expr::Neg(inner) => Ok(-self.number(inner)?),
            Expr::Binary(op, left, right) => {
                let l = self.number(left)?;
                let r = self.number(right)?;
                Ok(match op {
                    Op::Add => l + r,
                    Op::Sub => l - r,
                    Op::Mul => l * r,
                    Op::Div => l / r,
                })
            }
            Expr::Call(name, args) => {
                let values: Result<Vec<f64>, String> =
                    args.iter().map(|arg| self.number(arg)).collect();
                let values = values?;
                let arity = |n: usize| -> Result<(), String> {
                    if values.len() == n {
                        Ok(())
                    } else {
                        Err(format!("{name} expects {n} arguments, got {}", values.len()))
                    }
                };
                match name.as_str() {
                    "noise" => {
                        arity(1)?;
                        Ok(fract((values[0] * 12.9898).sin() * 43758.5453))
                    }
                    "random" => {
                        arity(1)?;
                        Ok(fract((values[0] * 78.233).sin() * 43758.5453))
                    }
                    "clamp" => {
                        arity(3)?;
                        Ok(values[0].clamp(values[1], values[2]))
                    }
                    "lerp" => {
                        arity(3)?;
                        Ok(values[0] + (values[1] - values[0]) * values[2])
                    }
                    "smoothstep" => {
                        arity(3)?;
                        let t = ((values[2] - values[0]) / (values[1] - values[0])).clamp(0.0, 1.0);
                        Ok(t * t * (3.0 - 2.0 * t))
                    }
                    "vec2" => {
                        arity(2)?;
                        Ok(values[0])
                    }
                    other => Err(format!("unknown function '{other}'")),
                }
            }
            Expr::PaletteIndex(inner) => self.number(inner),
        }
    }

    fn color(&self, expr: &Expr) -> Result<Rgba, String> {
        match expr {
            Expr::PaletteIndex(inner) => {
                let t = self.number(inner)?.clamp(0.0, 1.0);
                Ok(sample_palette(self.palette, t))
            }
            _ => Err("colour must be written palette[0..1]".to_string()),
        }
    }
}

fn fract(value: f64) -> f64 {
    value - value.floor()
}

fn sample_palette(palette: &[Rgba], t: f64) -> Rgba {
    if palette.len() == 1 {
        return palette[0];
    }
    let position = t * (palette.len() - 1) as f64;
    let lower = position.floor() as usize;
    let upper = (lower + 1).min(palette.len() - 1);
    let mix = position - lower as f64;
    let a = palette[lower];
    let b = palette[upper];
    Rgba::new(
        a.r + (b.r - a.r) * mix as f32,
        a.g + (b.g - a.g) * mix as f32,
        a.b + (b.b - a.b) * mix as f32,
        a.a + (b.a - a.a) * mix as f32,
    )
}

fn series(expr: &Expr, count: u32, ctx: &EvalCtx) -> Result<Vec<f64>, String> {
    (0..count).map(|i| ctx.at(i as f64).number(expr)).collect()
}

fn color_series(expr: &Expr, count: u32, ctx: &EvalCtx) -> Result<Vec<Rgba>, String> {
    (0..count).map(|i| ctx.at(i as f64).color(expr)).collect()
}

fn constant(expr: &Expr, ctx: &EvalCtx) -> Result<f64, String> {
    let first = ctx.at(0.0).number(expr)?;
    let second = ctx.at(1.0).number(expr)?;
    if (first - second).abs() > 1e-12 {
        return Err("this parameter must be constant (it varies with i)".to_string());
    }
    Ok(first)
}

fn affine_series(expr: &Expr, count: u32, ctx: &EvalCtx) -> Result<(f64, f64), String> {
    let a = ctx.at(0.0).number(expr)?;
    let b = ctx.at(1.0).number(expr)? - a;
    for i in 0..count {
        let expected = a + b * i as f64;
        let actual = ctx.at(i as f64).number(expr)?;
        if (actual - expected).abs() > 1e-9 * actual.abs().max(1.0) {
            return Err(format!(
                "radius must be linear in i for the analytic renderer (got {actual} at i={i}, expected {expected})"
            ));
        }
    }
    Ok((a, b))
}

#[allow(dead_code)]
fn _assert_public_types(_: CmpOp) {}
