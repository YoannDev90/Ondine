use crate::ast::{self, CmpOp, Expr, Modifier, Op, Rgba};
use crate::error::Diagnostic;
use crate::ir::{
    ActionKind, AuroraTable, BoltTable, CausticTable, Channel, CheckedScene, CompiledAction,
    CompiledRule, CrystalTable, Ease, FamilyTable, Formula, FrondTable, Ink, MoonTable, OceanTable,
    PrecipTable, Program, RidgeTable, RippleTable, SignalId, SmokeTable, StarTable, SurfaceTable,
    Target, Trigger, Value,
};

const FAMILY_PARAMS: [&str; 7] = ["radius", "sweep", "reach", "width", "color", "dot", "cap"];
const FILAMENT_PARAMS: [&str; 8] = [
    "count", "scale", "warp", "drift", "width", "opacity", "color", "dust",
];
const STAR_PARAMS: [&str; 5] = ["count", "size", "brightness", "twinkle", "color"];
const RIPPLE_PARAMS: [&str; 9] = [
    "sources", "reach", "waves", "decay", "width", "opacity", "color", "body", "refract",
];
const CAUSTIC_PARAMS: [&str; 8] = [
    "scale",
    "speed",
    "drift",
    "refract",
    "sharpness",
    "opacity",
    "color",
    "body",
];

pub fn check(scene: &ast::Scene) -> Result<CheckedScene, Vec<Diagnostic>> {
    let mut errors = Vec::new();

    if scene.families.len() > 1 {
        errors.push(Diagnostic::new(
            1,
            1,
            format!(
                "a scene takes at most one strands family, found {}",
                scene.families.len()
            ),
        ));
        return Err(errors);
    }
    if scene.families.is_empty()
        && scene.filaments.is_none()
        && scene.stars.is_none()
        && scene.ripple.is_none()
        && scene.caustic.is_none()
        && scene.smoke.is_none()
        && scene.crystal.is_none()
        && scene.ocean.is_none()
        && scene.aurora.is_none()
        && scene.moon.is_none()
        && scene.frond.is_none()
        && scene.surface.is_none()
        && scene.precip.is_none()
        && scene.ridge.is_none()
        && scene.bolt.is_none()
    {
        errors.push(Diagnostic::new(
            1,
            1,
            "a scene needs at least one layer: strands, filaments, stars, ripple, caustic, smoke, crystal, ocean, aurora, moon, frond or surface",
        ));
        return Err(errors);
    }

    let ctx = EvalCtx {
        palette: &scene.palette,
        index: None,
        lets: &[],
    };

    // The strands are optional: a scene can be the luminous layers alone, with
    // no central motif.
    let family = match scene.families.first() {
        Some(family) => match check_family(family, &ctx) {
            Ok(table) => Some(table),
            Err(mut family_errors) => {
                errors.append(&mut family_errors);
                None
            }
        },
        None => None,
    };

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

    let frond = match &scene.frond {
        Some(layer) => match check_frond(layer, &ctx) {
            Ok(table) => Some(table),
            Err(diagnostics) => {
                errors.extend(diagnostics);
                None
            }
        },
        None => None,
    };
    let surface = match &scene.surface {
        Some(layer) => match check_surface(layer, &ctx) {
            Ok(table) => Some(table),
            Err(diagnostics) => {
                errors.extend(diagnostics);
                None
            }
        },
        None => None,
    };
    let moon = match &scene.moon {
        Some(layer) => match check_moon(layer, &ctx) {
            Ok(table) => Some(table),
            Err(mut layer_errors) => {
                errors.append(&mut layer_errors);
                None
            }
        },
        None => None,
    };

    let stars = match &scene.stars {
        Some(layer) => match check_stars(layer, &ctx) {
            Ok(table) => Some(table),
            Err(mut layer_errors) => {
                errors.append(&mut layer_errors);
                None
            }
        },
        None => None,
    };

    let ripple = match &scene.ripple {
        Some(layer) => match check_ripple(layer, &ctx) {
            Ok(table) => Some(table),
            Err(mut layer_errors) => {
                errors.append(&mut layer_errors);
                None
            }
        },
        None => None,
    };

    let caustic = match &scene.caustic {
        Some(layer) => match check_caustic(layer, &ctx) {
            Ok(table) => Some(table),
            Err(mut layer_errors) => {
                errors.append(&mut layer_errors);
                None
            }
        },
        None => None,
    };

    let smoke = match &scene.smoke {
        Some(layer) => match check_smoke(layer, &ctx) {
            Ok(table) => Some(table),
            Err(mut layer_errors) => {
                errors.append(&mut layer_errors);
                None
            }
        },
        None => None,
    };

    let crystal = match &scene.crystal {
        Some(layer) => match check_crystal(layer, &ctx) {
            Ok(table) => Some(table),
            Err(mut layer_errors) => {
                errors.append(&mut layer_errors);
                None
            }
        },
        None => None,
    };

    let ocean = match &scene.ocean {
        Some(layer) => match check_ocean(layer, &ctx) {
            Ok(table) => Some(table),
            Err(mut layer_errors) => {
                errors.append(&mut layer_errors);
                None
            }
        },
        None => None,
    };

    let aurora = match &scene.aurora {
        Some(layer) => match check_aurora(layer, &ctx) {
            Ok(table) => Some(table),
            Err(mut layer_errors) => {
                errors.append(&mut layer_errors);
                None
            }
        },
        None => None,
    };

    let precip = match &scene.precip {
        Some(layer) => match check_precip(layer, &ctx) {
            Ok(table) => Some(table),
            Err(mut layer_errors) => {
                errors.append(&mut layer_errors);
                None
            }
        },
        None => None,
    };

    let ridge = match &scene.ridge {
        Some(layer) => match check_ridge(layer, &ctx) {
            Ok(table) => Some(table),
            Err(mut layer_errors) => {
                errors.append(&mut layer_errors);
                None
            }
        },
        None => None,
    };

    let bolt = match &scene.bolt {
        Some(layer) => match check_bolt(layer, &ctx) {
            Ok(table) => Some(table),
            Err(mut layer_errors) => {
                errors.append(&mut layer_errors);
                None
            }
        },
        None => None,
    };

    let targets = [
        (
            family.as_ref().map_or("", |table| table.alias.as_str()),
            Target::Strands,
        ),
        (
            scene.filaments.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Filaments,
        ),
        (
            scene.stars.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Stars,
        ),
        (
            scene.ripple.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Ripple,
        ),
        (
            scene.caustic.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Caustic,
        ),
        (
            scene.smoke.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Smoke,
        ),
        (
            scene.crystal.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Crystal,
        ),
        (
            scene.ocean.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Ocean,
        ),
        (
            scene.aurora.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Aurora,
        ),
        (
            scene.precip.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Precip,
        ),
        (
            scene.ridge.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Ridge,
        ),
        (
            scene.bolt.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Bolt,
        ),
        (
            scene.moon.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Moon,
        ),
        (
            scene.frond.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Frond,
        ),
        (
            scene.surface.as_ref().map_or("", |l| l.alias.as_str()),
            Target::Surface,
        ),
    ];
    let mut program = Program::default();
    let mut visible: Vec<String> = Vec::new();
    for binding in &scene.lets {
        if let Some(signal) = SignalId::from_name(&binding.name) {
            errors.push(Diagnostic::new(
                binding.line,
                binding.col,
                format!(
                    "'{}' is a signal, so it cannot be a let name",
                    signal.name()
                ),
            ));
            continue;
        }
        if visible.contains(&binding.name) {
            errors.push(Diagnostic::new(
                binding.line,
                binding.col,
                format!("'{}' is already bound", binding.name),
            ));
            continue;
        }
        let ctx = EvalCtx {
            lets: &visible,
            ..ctx
        };
        match ctx.formula(&binding.value) {
            Ok(formula) => {
                program.lets.push((binding.name.clone(), formula));
                visible.push(binding.name.clone());
            }
            Err(message) => errors.push(Diagnostic::new(binding.line, binding.col, message)),
        }
    }
    let ctx = EvalCtx {
        lets: &visible,
        ..ctx
    };
    if let Some(expr) = &scene.palette_follow {
        match ctx.formula(expr) {
            Ok(formula) => program.palette_follow = Some(formula),
            Err(message) => errors.push(Diagnostic::new(1, 1, message)),
        }
    }
    for rule in &scene.rules {
        match compile_rule(rule, &targets, &ctx) {
            Ok(compiled) => program.rules.push(compiled),
            Err(mut rule_errors) => errors.append(&mut rule_errors),
        }
    }

    check_modifiers(&scene.modifiers, &mut errors);

    let finish = scene.finish.unwrap_or_default();
    for (term, value) in [
        ("bloom", finish.bloom),
        ("vignette", finish.vignette),
        ("grain", finish.grain),
        ("aberration", finish.aberration),
        ("dither", finish.dither),
    ] {
        if !(0.0..=1.0).contains(&value) {
            errors.push(Diagnostic::new(
                1,
                1,
                format!("finish {term} must be between 0 and 1"),
            ));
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
        family,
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
        modifiers: scene.modifiers.clone(),
        finish,
        program,
    })
}

fn check_family(family: &ast::Family, ctx: &EvalCtx) -> Result<FamilyTable, Vec<Diagnostic>> {
    let mut errors = Vec::new();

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
    match affine_series(radius, count, ctx) {
        Ok((a, b)) => {
            table.radius_a = a;
            table.radius_b = b;
        }
        Err(message) => errors.push(Diagnostic::new(family.line, family.col, message)),
    }

    let sweep = family.param("sweep").unwrap();
    match series(sweep, count, ctx) {
        Ok(values) => table.sweep = values,
        Err(message) => errors.push(Diagnostic::new(family.line, family.col, message)),
    }

    let reach = family.param("reach").unwrap();
    match series(reach, count, ctx) {
        Ok(values) => table.reach = values,
        Err(message) => errors.push(Diagnostic::new(family.line, family.col, message)),
    }

    let width = family.param("width").unwrap();
    match constant(width, ctx) {
        Ok(value) => table.width = value,
        Err(message) => errors.push(Diagnostic::new(family.line, family.col, message)),
    }

    if let Some(dot) = family.param("dot") {
        match constant(dot, ctx) {
            Ok(value) => table.dot = value,
            Err(message) => errors.push(Diagnostic::new(family.line, family.col, message)),
        }
    }

    let color = family.param("color").unwrap();
    match color_series(color, count, ctx) {
        Ok(values) => table.colors = values,
        Err(message) => errors.push(Diagnostic::new(family.line, family.col, message)),
    }

    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn check_filaments(
    layer: &ast::Layer,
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
            "color" => match ctx.at(0.0).ink(expr) {
                Ok(ink) => table.color = ink,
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
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "filaments count must be at least 1",
        ));
    }
    if table.scale <= 0.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "filaments scale must be positive",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

/// The folds are cheap to apply and expensive to get wrong: a tile of zero
/// repeats nothing, and a kaleidoscope of one wedge splits the frame.
fn check_modifiers(modifiers: &[Modifier], errors: &mut Vec<Diagnostic>) {
    let mut seen: Vec<&str> = Vec::new();
    for modifier in modifiers {
        let name = match modifier {
            Modifier::Mirror { .. } => "mirror",
            Modifier::Tile(_) => "tile",
            Modifier::Kaleidoscope(_) => "kaleidoscope",
            Modifier::Polar => "polar",
        };
        match modifier {
            Modifier::Tile(count) if !(1.0..=8.0).contains(count) => errors.push(Diagnostic::new(
                1,
                1,
                "tile must be between 1 and 8 repeats",
            )),
            Modifier::Kaleidoscope(count) if !(2.0..=24.0).contains(count) => errors.push(
                Diagnostic::new(1, 1, "kaleidoscope takes between 2 and 24 wedges"),
            ),
            _ => {}
        }
        if seen.contains(&name) {
            errors.push(Diagnostic::new(
                1,
                1,
                format!("the {name} fold is applied twice"),
            ));
        }
        seen.push(name);
    }
}

const SMOKE_PARAMS: [&str; 8] = [
    "scale", "speed", "billow", "softness", "density", "opacity", "color", "body",
];

const AURORA_PARAMS: [&str; 9] = [
    "ribbons", "fall", "scale", "sway", "top", "gap", "opacity", "color", "body",
];

const MOON_PARAMS: [&str; 7] = ["x", "y", "size", "phase", "halo", "opacity", "color"];

const FROND_PARAMS: [&str; 10] = [
    "count", "segments", "spread", "height", "width", "taper", "anchor", "motion", "opacity",
    "color",
];

const SURFACE_PARAMS: [&str; 7] = [
    "level",
    "depth",
    "motion",
    "crest",
    "reflection",
    "opacity",
    "color",
];

const PRECIP_PARAMS: [&str; 8] = [
    "count", "speed", "slant", "width", "length", "opacity", "color", "body",
];

const RIDGE_PARAMS: [&str; 9] = [
    "layers", "height", "spread", "scale", "sway", "drift", "opacity", "color", "haze",
];

const BOLT_PARAMS: [&str; 8] = [
    "rate", "sway", "zigzag", "width", "decay", "opacity", "color", "body",
];

const CRYSTAL_PARAMS: [&str; 7] = ["scale", "warp", "edge", "facet", "opacity", "color", "body"];

const OCEAN_PARAMS: [&str; 8] = [
    "horizon", "swell", "chop", "glitter", "haze", "opacity", "color", "body",
];

/// Rejects a parameter the layer does not take, so a typo is a message and not
/// a silently ignored line.
fn allowed(layer: &ast::Layer, kind: &str, known: &[&str]) -> Result<(), Vec<Diagnostic>> {
    let mut errors = Vec::new();
    for (name, _) in &layer.params {
        if !known.contains(&name.as_str()) {
            errors.push(Diagnostic::new(
                layer.line,
                layer.col,
                format!(
                    "unknown {kind} parameter '{name}' (expected one of {})",
                    known.join(", ")
                ),
            ));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        errors.sort_by_key(|e| (e.line, e.col));
        Err(errors)
    }
}

/// One number from a layer body, refused when it is negative: every numeric
/// parameter of these three layers is a size, a rate or an amount.
fn amount(
    layer: &ast::Layer,
    expr: &Expr,
    ctx: &EvalCtx,
    kind: &str,
    field: &str,
    errors: &mut Vec<Diagnostic>,
) -> Option<f64> {
    match constant(expr, ctx) {
        Ok(value) if value < 0.0 => {
            errors.push(Diagnostic::new(
                layer.line,
                layer.col,
                format!("{kind} '{field}' cannot be negative"),
            ));
            None
        }
        Ok(value) => Some(value),
        Err(message) => {
            errors.push(Diagnostic::new(layer.line, layer.col, message));
            None
        }
    }
}

fn tint(
    layer: &ast::Layer,
    expr: &Expr,
    ctx: &EvalCtx,
    fallback: Ink,
    errors: &mut Vec<Diagnostic>,
) -> Ink {
    match ctx.at(0.0).ink(expr) {
        Ok(ink) => ink,
        Err(message) => {
            errors.push(Diagnostic::new(layer.line, layer.col, message));
            fallback
        }
    }
}

fn check_smoke(layer: &ast::Layer, ctx: &EvalCtx) -> Result<SmokeTable, Vec<Diagnostic>> {
    allowed(layer, "smoke", &SMOKE_PARAMS)?;
    let mut errors = Vec::new();
    let mut table = SmokeTable::default();
    for (name, expr) in &layer.params {
        if name == "color" {
            table.color = tint(layer, expr, ctx, table.color, &mut errors);
            continue;
        }
        let Some(value) = amount(layer, expr, ctx, "smoke", name, &mut errors) else {
            continue;
        };
        match name.as_str() {
            "scale" => table.scale = value,
            "speed" => table.speed = value,
            "billow" => table.billow = value,
            "softness" => table.softness = value,
            "density" => table.density = value,
            "opacity" => table.opacity = value,
            "body" => table.body = value,
            _ => unreachable!("validated above"),
        }
    }
    if table.scale <= 0.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "smoke scale must be greater than zero",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn check_crystal(layer: &ast::Layer, ctx: &EvalCtx) -> Result<CrystalTable, Vec<Diagnostic>> {
    allowed(layer, "crystal", &CRYSTAL_PARAMS)?;
    let mut errors = Vec::new();
    let mut table = CrystalTable::default();
    for (name, expr) in &layer.params {
        if name == "color" {
            table.color = tint(layer, expr, ctx, table.color, &mut errors);
            continue;
        }
        let Some(value) = amount(layer, expr, ctx, "crystal", name, &mut errors) else {
            continue;
        };
        match name.as_str() {
            "scale" => table.scale = value,
            "warp" => table.warp = value,
            "edge" => table.edge = value,
            "facet" => table.facet = value,
            "opacity" => table.opacity = value,
            "body" => table.body = value,
            _ => unreachable!("validated above"),
        }
    }
    if !(1.0..=24.0).contains(&table.scale) {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "crystal scale must be between 1 and 24 cells",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn check_ocean(layer: &ast::Layer, ctx: &EvalCtx) -> Result<OceanTable, Vec<Diagnostic>> {
    allowed(layer, "ocean", &OCEAN_PARAMS)?;
    let mut errors = Vec::new();
    let mut table = OceanTable::default();
    for (name, expr) in &layer.params {
        if name == "color" {
            table.color = tint(layer, expr, ctx, table.color, &mut errors);
            continue;
        }
        let Some(value) = amount(layer, expr, ctx, "ocean", name, &mut errors) else {
            continue;
        };
        match name.as_str() {
            "horizon" => table.horizon = value,
            "swell" => table.swell = value,
            "chop" => table.chop = value,
            "glitter" => table.glitter = value,
            "haze" => table.haze = value,
            "opacity" => table.opacity = value,
            "body" => table.body = value,
            _ => unreachable!("validated above"),
        }
    }
    if !(0.05..=0.95).contains(&table.horizon) {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "ocean horizon must sit between 0.05 and 0.95",
        ));
    }
    if table.chop < 1.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "ocean chop must be at least 1",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn check_precip(layer: &ast::Layer, ctx: &EvalCtx) -> Result<PrecipTable, Vec<Diagnostic>> {
    allowed(layer, "precip", &PRECIP_PARAMS)?;
    let mut errors = Vec::new();
    let mut table = PrecipTable::default();
    for (name, expr) in &layer.params {
        if name == "color" {
            table.color = tint(layer, expr, ctx, table.color, &mut errors);
            continue;
        }
        let mixed = if name == "slant" {
            match constant(expr, ctx) {
                Ok(value) => Some(value),
                Err(message) => {
                    errors.push(Diagnostic::new(layer.line, layer.col, message));
                    None
                }
            }
        } else {
            amount(layer, expr, ctx, "precip", name, &mut errors)
        };
        let Some(value) = mixed else {
            continue;
        };
        match name.as_str() {
            "count" => table.count = value,
            "speed" => table.speed = value,
            "slant" => table.slant = value,
            "width" => table.width = value,
            "length" => table.length = value,
            "opacity" => table.opacity = value,
            "body" => table.body = value,
            _ => unreachable!("validated above"),
        }
    }
    if !(4.0..=160.0).contains(&table.count) {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "precip count must be between 4 and 160 drops",
        ));
    }
    if table.width <= 0.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "precip width must be greater than zero",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn check_ridge(layer: &ast::Layer, ctx: &EvalCtx) -> Result<RidgeTable, Vec<Diagnostic>> {
    allowed(layer, "ridge", &RIDGE_PARAMS)?;
    let mut errors = Vec::new();
    let mut table = RidgeTable::default();
    for (name, expr) in &layer.params {
        if name == "color" {
            table.color = tint(layer, expr, ctx, table.color, &mut errors);
            continue;
        }
        let Some(value) = amount(layer, expr, ctx, "ridge", name, &mut errors) else {
            continue;
        };
        match name.as_str() {
            "layers" => table.layers = value,
            "height" => table.height = value,
            "spread" => table.spread = value,
            "scale" => table.scale = value,
            "sway" => table.sway = value,
            "drift" => table.drift = value,
            "opacity" => table.opacity = value,
            "haze" => table.haze = value,
            _ => unreachable!("validated above"),
        }
    }
    if !(1.0..=5.0).contains(&table.layers) {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "ridge layers must be between 1 and 5",
        ));
    }
    if !(0.02..=0.95).contains(&table.height) {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "ridge height must be between 0.02 and 0.95",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn check_bolt(layer: &ast::Layer, ctx: &EvalCtx) -> Result<BoltTable, Vec<Diagnostic>> {
    allowed(layer, "bolt", &BOLT_PARAMS)?;
    let mut errors = Vec::new();
    let mut table = BoltTable::default();
    for (name, expr) in &layer.params {
        if name == "color" {
            table.color = tint(layer, expr, ctx, table.color, &mut errors);
            continue;
        }
        let Some(value) = amount(layer, expr, ctx, "bolt", name, &mut errors) else {
            continue;
        };
        match name.as_str() {
            "rate" => table.rate = value,
            "sway" => table.sway = value,
            "zigzag" => table.zigzag = value,
            "width" => table.width = value,
            "decay" => table.decay = value,
            "opacity" => table.opacity = value,
            "body" => table.body = value,
            _ => unreachable!("validated above"),
        }
    }
    if table.rate <= 0.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "bolt rate must be greater than zero",
        ));
    }
    if table.decay <= 0.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "bolt decay must be greater than zero",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn check_aurora(layer: &ast::Layer, ctx: &EvalCtx) -> Result<AuroraTable, Vec<Diagnostic>> {
    allowed(layer, "aurora", &AURORA_PARAMS)?;
    let mut errors = Vec::new();
    let mut table = AuroraTable::default();
    for (name, expr) in &layer.params {
        if name == "color" {
            table.color = tint(layer, expr, ctx, table.color, &mut errors);
            continue;
        }
        let Some(value) = amount(layer, expr, ctx, "aurora", name, &mut errors) else {
            continue;
        };
        match name.as_str() {
            "ribbons" => table.ribbons = value,
            "fall" => table.fall = value,
            "scale" => table.scale = value,
            "sway" => table.sway = value,
            "top" => table.top = value,
            "gap" => table.gap = value,
            "opacity" => table.opacity = value,
            "body" => table.body = value,
            _ => unreachable!("validated above"),
        }
    }
    if !(1.0..=5.0).contains(&table.ribbons) {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "aurora ribbons must be between 1 and 5",
        ));
    }
    if table.fall <= 0.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "aurora fall must be greater than zero",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn check_moon(layer: &ast::Layer, ctx: &EvalCtx) -> Result<MoonTable, Vec<Diagnostic>> {
    allowed(layer, "moon", &MOON_PARAMS)?;
    let mut errors = Vec::new();
    let mut table = MoonTable::default();
    for (name, expr) in &layer.params {
        if name == "color" {
            table.color = tint(layer, expr, ctx, table.color, &mut errors);
            continue;
        }
        // `live` is not a value but a source: the daemon measures the sky and
        // the shader follows it, so the number never reaches the shader.
        if matches!(expr, ast::Expr::Name(word) if word == "live") {
            match name.as_str() {
                "phase" => table.live_phase = true,
                "y" => table.live_y = true,
                _ => errors.push(Diagnostic::new(
                    layer.line,
                    layer.col,
                    format!("moon '{name}' cannot be live; only phase and y can"),
                )),
            }
            continue;
        }
        let Some(value) = amount(layer, expr, ctx, "moon", name, &mut errors) else {
            continue;
        };
        match name.as_str() {
            "x" => table.x = value,
            "y" => table.y = value,
            "size" => table.size = value,
            "phase" => table.phase = value,
            "halo" => table.halo = value,
            "opacity" => table.opacity = value,
            _ => unreachable!("validated above"),
        }
    }
    if table.size <= 0.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "moon size must be positive",
        ));
    }
    if table.phase > 1.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "moon phase runs from 0 (new) to 1 (full)",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn check_frond(layer: &ast::Layer, ctx: &EvalCtx) -> Result<FrondTable, Vec<Diagnostic>> {
    allowed(layer, "frond", &FROND_PARAMS)?;
    let mut errors = Vec::new();
    let mut table = FrondTable::default();
    for (name, expr) in &layer.params {
        if name == "color" {
            table.color = tint(layer, expr, ctx, table.color, &mut errors);
            continue;
        }
        let Some(value) = amount(layer, expr, ctx, "frond", name, &mut errors) else {
            continue;
        };
        match name.as_str() {
            "count" => table.count = value.round().clamp(1.0, 32.0) as u32,
            "segments" => table.segments = value.round().clamp(2.0, 16.0) as u32,
            "spread" => table.spread = value.clamp(0.1, 2.0),
            "height" => table.height = value,
            "width" => table.width = value,
            "taper" => table.taper = value.clamp(0.0, 1.5),
            "anchor" => table.anchor = value,
            "motion" => table.motion = value.clamp(0.0, 1.0),
            "opacity" => table.opacity = value.clamp(0.0, 1.0),
            _ => unreachable!("validated above"),
        }
    }
    // The solver is handed the same grid, so a bed too fine to draw is refused
    // here rather than silently thinned later.
    if table.height <= 0.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "frond height must be positive",
        ));
    }
    if table.width <= 0.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "frond width must be positive",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn check_surface(layer: &ast::Layer, ctx: &EvalCtx) -> Result<SurfaceTable, Vec<Diagnostic>> {
    allowed(layer, "surface", &SURFACE_PARAMS)?;
    let mut errors = Vec::new();
    let mut table = SurfaceTable::default();
    for (name, expr) in &layer.params {
        if name == "color" {
            table.color = tint(layer, expr, ctx, table.color, &mut errors);
            continue;
        }
        let Some(value) = amount(layer, expr, ctx, "surface", name, &mut errors) else {
            continue;
        };
        match name.as_str() {
            "level" => table.level = value,
            "depth" => table.depth = value,
            "motion" => table.motion = value.clamp(0.0, 1.0),
            "crest" => table.crest = value.clamp(0.0, 1.0),
            "reflection" => table.reflection = value.clamp(0.0, 1.0),
            "opacity" => table.opacity = value.clamp(0.0, 1.0),
            _ => unreachable!("validated above"),
        }
    }
    if table.depth <= 0.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "surface depth must be positive",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn check_ripple(layer: &ast::Layer, ctx: &EvalCtx) -> Result<RippleTable, Vec<Diagnostic>> {
    let mut errors = Vec::new();

    for (name, _) in &layer.params {
        if !RIPPLE_PARAMS.contains(&name.as_str()) {
            errors.push(Diagnostic::new(
                layer.line,
                layer.col,
                format!(
                    "unknown ripple parameter '{name}' (expected one of {})",
                    RIPPLE_PARAMS.join(", ")
                ),
            ));
        }
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }

    let mut table = RippleTable::default();
    for (name, expr) in &layer.params {
        let line = layer.line;
        let col = layer.col;
        match name.as_str() {
            "color" => match ctx.at(0.0).ink(expr) {
                Ok(ink) => table.color = ink,
                Err(message) => errors.push(Diagnostic::new(line, col, message)),
            },
            field => match constant(expr, ctx) {
                Ok(value) if value < 0.0 => errors.push(Diagnostic::new(
                    line,
                    col,
                    format!("ripple '{field}' cannot be negative"),
                )),
                Ok(value) => match field {
                    "sources" => table.sources = value,
                    "reach" => table.reach = value,
                    "waves" => table.waves = value,
                    "decay" => table.decay = value,
                    "width" => table.width = value,
                    "opacity" => table.opacity = value,
                    "body" => table.body = value,
                    "refract" => table.refract = value,
                    _ => unreachable!("validated above"),
                },
                Err(message) => errors.push(Diagnostic::new(line, col, message)),
            },
        }
    }

    if !(1.0..=12.0).contains(&table.sources) {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "ripple sources must be between 1 and 12",
        ));
    }
    if table.waves < 1.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "ripple waves must be at least 1",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn check_caustic(layer: &ast::Layer, ctx: &EvalCtx) -> Result<CausticTable, Vec<Diagnostic>> {
    let mut errors = Vec::new();

    for (name, _) in &layer.params {
        if !CAUSTIC_PARAMS.contains(&name.as_str()) {
            errors.push(Diagnostic::new(
                layer.line,
                layer.col,
                format!(
                    "unknown caustic parameter '{name}' (expected one of {})",
                    CAUSTIC_PARAMS.join(", ")
                ),
            ));
        }
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }

    let mut table = CausticTable::default();
    for (name, expr) in &layer.params {
        let line = layer.line;
        let col = layer.col;
        match name.as_str() {
            "color" => match ctx.at(0.0).ink(expr) {
                Ok(ink) => table.color = ink,
                Err(message) => errors.push(Diagnostic::new(line, col, message)),
            },
            field => match constant(expr, ctx) {
                Ok(value) if value < 0.0 => errors.push(Diagnostic::new(
                    line,
                    col,
                    format!("caustic '{field}' cannot be negative"),
                )),
                Ok(value) => match field {
                    "scale" => table.scale = value,
                    "speed" => table.speed = value,
                    "drift" => table.drift = value,
                    "refract" => table.refract = value,
                    "sharpness" => table.sharpness = value,
                    "opacity" => table.opacity = value,
                    "body" => table.body = value,
                    _ => unreachable!("validated above"),
                },
                Err(message) => errors.push(Diagnostic::new(line, col, message)),
            },
        }
    }

    if table.scale <= 0.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "caustic scale must be positive",
        ));
    }
    if table.sharpness < 1.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "caustic sharpness must be at least 1",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}

fn compile_rule(
    rule: &ast::Rule,
    targets: &[(&str, Target)],
    ctx: &EvalCtx,
) -> Result<CompiledRule, Vec<Diagnostic>> {
    let mut errors = Vec::new();

    let trigger = match (&rule.source, rule.every) {
        (Some(source), None) => match SignalId::from_name(source) {
            Some(id) => Some(Trigger::Value {
                value: Formula::Signal(id),
                condition: rule.condition,
            }),
            // A `let` is a value like any other, so a rule may watch one.
            None if ctx.lets.iter().any(|name| name == source) => Some(Trigger::Value {
                value: Formula::Let(source.clone()),
                condition: rule.condition,
            }),
            None => {
                let signals: Vec<&str> = SignalId::ALL.iter().map(|s| s.name()).collect();
                let lets: Vec<&str> = ctx.lets.iter().map(String::as_str).collect();
                errors.push(Diagnostic::new(
                    rule.line,
                    rule.col,
                    format!(
                        "unknown signal or let '{source}' (signals: {}; lets: {})",
                        signals.join(", "),
                        if lets.is_empty() {
                            "none".to_string()
                        } else {
                            lets.join(", ")
                        }
                    ),
                ));
                None
            }
        },
        (None, Some(period_s)) if period_s > 0.0 => Some(Trigger::Every { period_s }),
        (None, Some(_)) => {
            errors.push(Diagnostic::new(
                rule.line,
                rule.col,
                "every needs a period above zero".to_string(),
            ));
            None
        }
        (None, None) => None,
        (Some(_), Some(_)) => unreachable!("the parser writes one or the other"),
    };

    if rule.every.is_some() && rule.condition.is_some() {
        errors.push(Diagnostic::new(
            rule.line,
            rule.col,
            "every runs on a clock, so it takes no threshold".to_string(),
        ));
    }

    let mut actions = Vec::new();
    for action in &rule.actions {
        let target = targets
            .iter()
            .find(|(alias, _)| !alias.is_empty() && *alias == action.target)
            .map(|(_, target)| *target);
        let Some(target) = target else {
            let known: Vec<&str> = targets
                .iter()
                .filter(|(alias, _)| !alias.is_empty())
                .map(|(alias, _)| *alias)
                .collect();
            errors.push(Diagnostic::new(
                action.line,
                action.col,
                format!(
                    "unknown layer '{}' (known: {})",
                    action.target,
                    known.join(", ")
                ),
            ));
            continue;
        };
        match compile_action(action, target, ctx) {
            Ok(compiled) => actions.push(compiled),
            Err(diagnostic) => errors.push(diagnostic),
        }
    }

    match trigger {
        Some(trigger) if errors.is_empty() => Ok(CompiledRule { trigger, actions }),
        _ => Err(errors),
    }
}

fn compile_action(
    action: &ast::Action,
    target: Target,
    ctx: &EvalCtx,
) -> Result<CompiledAction, Diagnostic> {
    let fail = |message: String| Diagnostic::new(action.line, action.col, message);
    let positional = action.positional();

    match action.name.as_str() {
        "pulse" => push(action, target, Channel::Energy, Ease::Linear, ctx),
        "tighten" => push(action, target, Channel::Spread, Ease::OutSine, ctx),
        "glow" => push(action, target, Channel::Glow, Ease::Linear, ctx),
        "tint" => push(action, target, Channel::Tint, Ease::Linear, ctx),
        // Leaning is not loudness: wind drives an amount, not a brightness.
        "lean" => push(action, target, Channel::Reach, Ease::OutSine, ctx),
        "hold" => {
            let expr = positional
                .first()
                .ok_or_else(|| fail("hold needs a value".to_string()))?;
            let value = ctx.value(expr).map_err(fail)?;
            Ok(CompiledAction {
                target,
                channel: Channel::Energy,
                kind: ActionKind::Hold(value),
            })
        }
        "release" => Ok(CompiledAction {
            target,
            channel: Channel::Energy,
            kind: ActionKind::Release,
        }),
        other => Err(fail(format!(
            "unknown channel '{other}' (expected pulse, tighten, glow, tint, lean, hold or release)"
        ))),
    }
}

/// The actions that raise a channel and let it decay: `pulse`, `tighten`, `glow`
/// and `tint`. All of them take one value, an optional `over` and an optional
/// `ease`.
fn push(
    action: &ast::Action,
    target: Target,
    channel: Channel,
    default_ease: Ease,
    ctx: &EvalCtx,
) -> Result<CompiledAction, Diagnostic> {
    let fail = |message: String| Diagnostic::new(action.line, action.col, message);
    let positional = action.positional();
    if positional.len() != 1 {
        return Err(fail(format!(
            "{} expects one value, an optional 'over' and an optional 'ease'",
            action.name
        )));
    }
    let value = ctx.value(positional[0]).map_err(fail)?;
    let decay_s = match action.named("over") {
        Some(expr) => ctx.number(expr).map_err(fail)?,
        None => 0.5,
    };
    let ease = match action.named("ease") {
        Some(Expr::Name(name)) => {
            Ease::from_name(name).ok_or_else(|| fail(format!("unknown easing '{name}'")))?
        }
        Some(_) => return Err(fail("ease takes an easing name".to_string())),
        None => default_ease,
    };
    Ok(CompiledAction {
        target,
        channel,
        kind: ActionKind::Push {
            value,
            decay_s,
            ease,
        },
    })
}

struct EvalCtx<'a> {
    palette: &'a [Rgba],
    index: Option<f64>,
    /// Names bound by `let` above this point.
    lets: &'a [String],
}

impl EvalCtx<'_> {
    fn at(&self, index: f64) -> EvalCtx<'_> {
        EvalCtx {
            palette: self.palette,
            index: Some(index),
            lets: self.lets,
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
                other if self.lets.iter().any(|let_name| let_name == other) => Err(format!(
                    "'{other}' is a let binding, so it can only be used where a value is drawn"
                )),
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
                        Err(format!(
                            "{name} expects {n} arguments, got {}",
                            values.len()
                        ))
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

    /// A value an action hands to a channel: a literal when the expression has
    /// nothing live in it, a formula the daemon recomputes otherwise.
    fn value(&self, expr: &Expr) -> Result<Value, String> {
        if !self.live(expr) {
            return Ok(Value::Fixed(self.number(expr)?));
        }
        Ok(Value::Formula(self.formula(expr)?))
    }

    /// True when a name in the expression is a signal or a `let` binding, i.e.
    /// when the value cannot be settled at build time.
    fn live(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Name(name) => {
                SignalId::from_name(name).is_some() || self.lets.iter().any(|l| l == name)
            }
            Expr::Number(_) | Expr::Index => false,
            Expr::Neg(inner) | Expr::PaletteIndex(inner) => self.live(inner),
            Expr::Binary(_, left, right) => self.live(left) || self.live(right),
            Expr::Call(_, args) => args.iter().any(|arg| self.live(arg)),
        }
    }

    fn formula(&self, expr: &Expr) -> Result<Formula, String> {
        match expr {
            Expr::Number(value) => Ok(Formula::Lit(*value)),
            Expr::Index => Err("i is only valid inside a family".to_string()),
            Expr::PaletteIndex(_) => Err("a rule value cannot be a colour".to_string()),
            Expr::Neg(inner) => Ok(Formula::Neg(Box::new(self.formula(inner)?))),
            Expr::Binary(op, left, right) => Ok(Formula::Binary(
                *op,
                Box::new(self.formula(left)?),
                Box::new(self.formula(right)?),
            )),
            Expr::Name(name) => {
                if let Some(signal) = SignalId::from_name(name) {
                    return Ok(Formula::Signal(signal));
                }
                if self.lets.iter().any(|l| l == name) {
                    return Ok(Formula::Let(name.clone()));
                }
                if name == "pi" {
                    return Ok(Formula::Lit(std::f64::consts::PI));
                }
                Err(format!("unknown name '{name}'"))
            }
            Expr::Call(name, args) => {
                let args: Result<Vec<Formula>, String> =
                    args.iter().map(|arg| self.formula(arg)).collect();
                let args = args?;
                let probe = vec![0.0; args.len()];
                crate::ir::call(name, &probe)
                    .ok_or_else(|| format!("unknown function '{name}'"))?;
                Ok(Formula::Call(name.clone(), args))
            }
        }
    }

    fn color(&self, expr: &Expr) -> Result<Rgba, String> {
        Ok(self.ink(expr)?.rgba)
    }

    fn ink(&self, expr: &Expr) -> Result<Ink, String> {
        match expr {
            Expr::PaletteIndex(inner) => {
                let pos = self.number(inner)?.clamp(0.0, 1.0);
                Ok(Ink::sampled(pos, sample_palette(self.palette, pos)))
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

fn check_stars(layer: &ast::Layer, ctx: &EvalCtx) -> Result<StarTable, Vec<Diagnostic>> {
    let mut errors = Vec::new();

    for (name, _) in &layer.params {
        if !STAR_PARAMS.contains(&name.as_str()) {
            errors.push(Diagnostic::new(
                layer.line,
                layer.col,
                format!(
                    "unknown stars parameter '{name}' (expected one of {})",
                    STAR_PARAMS.join(", ")
                ),
            ));
        }
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }

    let mut table = StarTable::default();
    for (name, expr) in &layer.params {
        let (line, col) = (layer.line, layer.col);
        match name.as_str() {
            "color" => match ctx.at(0.0).ink(expr) {
                Ok(ink) => table.color = ink,
                Err(message) => errors.push(Diagnostic::new(line, col, message)),
            },
            field => match constant(expr, ctx) {
                Ok(value) if value < 0.0 => errors.push(Diagnostic::new(
                    line,
                    col,
                    format!("stars '{field}' cannot be negative"),
                )),
                Ok(value) => match field {
                    "count" => table.count = value,
                    "size" => table.size = value,
                    "brightness" => table.brightness = value,
                    "twinkle" => table.twinkle = value,
                    _ => unreachable!("validated above"),
                },
                Err(message) => errors.push(Diagnostic::new(line, col, message)),
            },
        }
    }

    if table.count < 1.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "stars count must be at least 1",
        ));
    }
    if table.size <= 0.0 {
        errors.push(Diagnostic::new(
            layer.line,
            layer.col,
            "stars size must be positive",
        ));
    }
    if !errors.is_empty() {
        errors.sort_by_key(|e| (e.line, e.col));
        return Err(errors);
    }
    Ok(table)
}
