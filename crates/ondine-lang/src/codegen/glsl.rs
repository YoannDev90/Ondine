use crate::ast::Rgba;
use crate::ir::{Channel, CheckedScene, Target};
use std::fmt::Write;

// Hoskins' hash rather than the usual sin(dot(...)): sin over a large argument
// loses its low bits in fp32 and lays flat bands across the frame.
const HASH: &str = "
float hash21(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}
";

const HEADER: &str = "#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec2 u_res;
    float u_time;
    float u_chan0;
    float u_chan1;
    float u_chan2;
    float u_chan3;
    float u_chan4;
    float u_chan5;
} ubuf;

";

const STRANDS_HELPERS: &str = "
float sdSegment(vec2 p, vec2 a, vec2 b) {
    vec2 pa = p - a;
    vec2 ba = b - a;
    float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-9), 0.0, 1.0);
    return length(pa - ba * h);
}

float strokeDistance(vec2 q, int index, float scale, float extraReach) {
    float r = (RADIUS_A + RADIUS_B * float(index)) * scale;
    vec2 begin = vec2(0.0, r);
    vec2 end = vec2(reachAt(index) + extraReach, r);
    float d = sdSegment(q, begin, end);
    float angle = abs(atan(q.y, q.x));
    if (angle >= 1.5707963 && angle <= 1.5707963 + sweepAt(index)) {
        d = min(d, abs(length(q) - abs(r)));
    }
    return d;
}

void consider(float indexF, vec2 q, float scale, float extraReach, inout float best, inout int bestIndex) {
    if (indexF < 0.0 || indexF > float(COUNT - 1)) {
        return;
    }
    int index = int(floor(indexF));
    float d = strokeDistance(q, index, scale, extraReach);
    if (d < best) {
        best = d;
        bestIndex = index;
    }
}

";

/// The strands layer: the bar-and-arc distance field, and the channels a
/// rule may steer on it. Only emitted for a scene that has a family.
const STRANDS_MAIN: &str = "    vec2 centered = (px - CENTER * ubuf.u_res) / unit;

__DECLS__

    float rot = e2 * 0.2;
    float cr = cos(rot);
    float sr = sin(rot);
    vec2 q = vec2(cr * centered.x - sr * centered.y, sr * centered.x + cr * centered.y);
    q.y -= e0 * 0.02 * sin(q.x * 8.0 + ubuf.u_time * 1.5);

    float scale = 1.0 + e3 * 0.05;
    float extraReach = e1 * 0.2;

    float indexH = (q.y / scale - RADIUS_A) / RADIUS_B;
    float indexUp = (length(q) / scale - RADIUS_A) / RADIUS_B;
    float indexDown = (-length(q) / scale - RADIUS_A) / RADIUS_B;

    float best = 1e9;
    int bestIndex = 0;
    consider(indexH - 1.0, q, scale, extraReach, best, bestIndex);
    consider(indexH, q, scale, extraReach, best, bestIndex);
    consider(indexH + 1.0, q, scale, extraReach, best, bestIndex);
    consider(indexUp - 1.0, q, scale, extraReach, best, bestIndex);
    consider(indexUp, q, scale, extraReach, best, bestIndex);
    consider(indexUp + 1.0, q, scale, extraReach, best, bestIndex);
    consider(indexDown - 1.0, q, scale, extraReach, best, bestIndex);
    consider(indexDown, q, scale, extraReach, best, bestIndex);
    consider(indexDown + 1.0, q, scale, extraReach, best, bestIndex);

    // The distance field jumps where a bar hands over to its arc, and an
    // unclamped fwidth then paints the whole scanline at half coverage. Cap the
    // width at two pixels and drop the pixels that found no bar at all.
    float aa = min(fwidth(best) * 1.5, 2.0 / unit) + 1e-5;
    float cover = best < 1e8 ? 1.0 - smoothstep(WIDTH - aa, WIDTH + aa, best) : 0.0;

    float rEnd = (RADIUS_A + RADIUS_B * float(bestIndex)) * scale;
    vec2 dotCenter = vec2(reachAt(bestIndex) + extraReach, rEnd);
    float dotCover = 1.0 - smoothstep(-aa, aa, length(q - dotCenter) - DOT);
    if (DOT > 0.0) {
        cover = max(cover, dotCover);
    }

    float t = (float(bestIndex) + e4 * 3.0) / float(COUNT - 1);
    vec3 ink = paletteAt(t).rgb * clamp(1.0 + e5, 0.0, 3.0);
";

/// The thin-line layer: the level sets of a noise field that drifts with time,
/// which is what makes the lines creep and braid instead of sliding as one sheet.
const FILAMENTS: &str = "
float vnoise(vec2 p) {
    vec2 cell = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    float a = hash21(cell);
    float b = hash21(cell + vec2(1.0, 0.0));
    float c = hash21(cell + vec2(0.0, 1.0));
    float d = hash21(cell + vec2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

float fbm(vec2 p) {
    float v = 0.0;
    float amp = 0.5;
    for (int octave = 0; octave < 4; ++octave) {
        v += amp * vnoise(p);
        p *= 2.02;
        amp *= 0.5;
    }
    return v;
}

vec3 filaments(vec3 bg, vec2 px, float unit, vec3 react) {
    vec2 p = px / unit;
    float t = ubuf.u_time * FIL_DRIFT * (1.0 + react.x * 2.5);

    // The lines are the level sets of a field that is mostly a vertical ramp, so
    // they run across the screen and only bend where the drifting noise pushes
    // them. A pure noise field would close them into topographic loops.
    vec2 n = vec2(p.x * FIL_SCALE + t * 0.55, p.y * FIL_SCALE * 0.45 - t * 0.12);
    float bend = (fbm(n) - 0.5) + 0.5 * (fbm(n * 2.3 + 4.0) - 0.5);

    float level = ((p.y + 0.10 * p.x + t * 0.03) + FIL_WARP * bend) * FIL_COUNT;
    float gap = abs(fract(level + 0.5) - 0.5);
    float aa = fwidth(level) * 1.5 + 1e-5;
    float cover = 1.0 - smoothstep(FIL_WIDTH, FIL_WIDTH + aa, gap);
    cover *= FIL_OPACITY * (0.65 + 0.35 * bend + 0.7) * (1.0 + react.y);
    cover = clamp(cover, 0.0, 1.0);

    vec3 ink = FIL_COLOR.rgb * (1.0 - 0.5 * clamp(react.z, 0.0, 2.0));
    vec3 rgb = mix(bg, ink, cover);

    float speck = smoothstep(0.9975, 1.0, hash21(floor(px / 2.5) + 17.0)) * FIL_DUST;
    return mix(rgb, vec3(0.86, 1.0, 0.95), speck);
}
";

/// The star field: one candidate per cell of a jittered grid, so the sky never
/// needs an array. The stars hold still and blink; only the blink is animated.
const STARS: &str = "
vec3 stars(vec3 bg, vec2 px, float unit, vec3 react) {
    vec2 p = px / unit;
    float aspect = max(ubuf.u_res.x / ubuf.u_res.y, 0.1);
    float rows = max(1.0, floor(sqrt(STAR_COUNT / aspect) + 0.5));
    float cols = max(1.0, floor(STAR_COUNT / rows + 0.5));
    vec2 cellSize = vec2(aspect / cols, 1.0 / rows);
    // Every other row is shifted by half a cell: without that, the jittered stars
    // still line up into visible dashed rows.
    vec2 g = p / cellSize;
    g.x += 0.5 * mod(floor(g.y), 2.0);
    vec2 cell = floor(g);
    vec2 f = fract(g);

    // Most cells are empty, otherwise the sky reads as a grid.
    float keep = step(0.42, hash21(cell + 3.0));
    vec2 at = 0.06 + 0.88 * vec2(hash21(cell + 11.0), hash21(cell + 23.0));
    // delta jumps a whole cell at a cell border, so its derivative is useless as
    // an antialiasing width; a pixel is the right measure here.
    vec2 delta = (f - at) * cellSize * unit;
    float bright = hash21(cell + 37.0);
    float radius = STAR_SIZE * (0.45 + bright * bright);
    float cover = 1.0 - smoothstep(radius * 0.35, radius + 0.8, length(delta));

    float phase = hash21(cell + 53.0) * 6.283185;
    float speed = 0.30 + 1.30 * hash21(cell + 71.0);
    float blink = 1.0 + STAR_TWINKLE * (1.0 + 2.0 * react.x) * sin(ubuf.u_time * speed + phase);

    float alpha = cover * keep * STAR_BRIGHT * (0.30 + 0.70 * bright) * blink;
    alpha *= clamp(1.0 + react.y, 0.0, 2.5);
    vec3 tint = STAR_COLOR.rgb * (1.0 - 0.5 * clamp(react.z, 0.0, 2.0));
    return mix(bg, tint, clamp(alpha, 0.0, 1.0));
}
";

pub fn emit(scene: &CheckedScene) -> String {
    let mut out = String::from(HEADER);

    if let Some(family) = &scene.family {
        writeln!(out, "const int COUNT = {};", family.count).unwrap();
    }
    writeln!(
        out,
        "const vec2 CENTER = vec2({:.6}, {:.6});",
        scene.center.0, scene.center.1
    )
    .unwrap();
    if let Some(family) = &scene.family {
        writeln!(out, "const float RADIUS_A = {:.6};", family.radius_a).unwrap();
        writeln!(out, "const float RADIUS_B = {:.6};", family.radius_b).unwrap();
        writeln!(out, "const float WIDTH = {:.6};", family.width).unwrap();
        writeln!(
            out,
            "const float DOT = {:.6};",
            family.width * family.dot * 2.5
        )
        .unwrap();
    }
    writeln!(out, "const vec4 BACKGROUND = {};", vec4(scene.background)).unwrap();
    if let Some(family) = &scene.family {
        out.push_str(&lookup_function("sweepAt", &family.sweep));
        out.push_str(&lookup_function("reachAt", &family.reach));
    }
    if let Some(filaments) = &scene.filaments {
        writeln!(out, "const float FIL_COUNT = {:.6};", filaments.count).unwrap();
        writeln!(out, "const float FIL_SCALE = {:.6};", filaments.scale).unwrap();
        writeln!(out, "const float FIL_WARP = {:.6};", filaments.warp).unwrap();
        writeln!(out, "const float FIL_DRIFT = {:.6};", filaments.drift).unwrap();
        writeln!(out, "const float FIL_WIDTH = {:.6};", filaments.width).unwrap();
        writeln!(out, "const float FIL_OPACITY = {:.6};", filaments.opacity).unwrap();
        writeln!(out, "const float FIL_DUST = {:.6};", filaments.dust).unwrap();
        writeln!(out, "const vec4 FIL_COLOR = {};", vec4(filaments.color)).unwrap();
    }
    if let Some(stars) = &scene.stars {
        writeln!(out, "const float STAR_COUNT = {:.6};", stars.count).unwrap();
        writeln!(out, "const float STAR_SIZE = {:.6};", stars.size).unwrap();
        writeln!(out, "const float STAR_BRIGHT = {:.6};", stars.brightness).unwrap();
        writeln!(out, "const float STAR_TWINKLE = {:.6};", stars.twinkle).unwrap();
        writeln!(out, "const vec4 STAR_COLOR = {};", vec4(stars.color)).unwrap();
    }

    out.push_str(&palette_function(&scene.palette));
    out.push_str(HASH);
    if scene.family.is_some() {
        out.push_str(STRANDS_HELPERS);
    }
    if scene.filaments.is_some() {
        out.push_str(FILAMENTS);
    }
    if scene.stars.is_some() {
        out.push_str(STARS);
    }
    out.push_str(&main_function(scene));
    out
}

fn main_function(scene: &CheckedScene) -> String {
    // A layer only reacts to the rules that name it, channel by channel. A scene
    // that never mentions a layer folds its channels to zero, so the layer
    // cannot move; a rule for the stars does not reach the filaments.
    let read = |target: Target, channel: Channel| {
        let index = channel.index();
        if scene.program.drives(target, channel) {
            format!("ubuf.u_chan{index}")
        } else {
            "0.0".to_string()
        }
    };
    let react = |target: Target| {
        format!(
            "vec3({}, {}, {})",
            read(target, Channel::Energy),
            read(target, Channel::Glow),
            read(target, Channel::Tint)
        )
    };

    let mut out = String::from("void main() {\n");
    out.push_str("    float unit = min(ubuf.u_res.x, ubuf.u_res.y);\n");
    out.push_str("    vec2 px = vec2(gl_FragCoord.x, ubuf.u_res.y - gl_FragCoord.y);\n");

    // Without a family the scene has no central motif: the luminous layers are
    // the whole picture.
    if scene.family.is_some() {
        let decls: Vec<String> = Channel::ORDER
            .iter()
            .map(|channel| {
                format!(
                    "    float e{} = {};",
                    channel.index(),
                    read(Target::Strands, *channel)
                )
            })
            .collect();
        out.push_str(&STRANDS_MAIN.replace("__DECLS__", &decls.join("\n")));
        out.push('\n');
    }

    out.push_str("    vec2 uv = px / ubuf.u_res;\n");
    out.push_str("    float grain = hash21(floor(px * 0.75)) * 0.02;\n");
    out.push_str("    vec3 bg = BACKGROUND.rgb * (0.85 + 0.30 * (1.0 - uv.y)) + grain;\n");

    let mut canvas = "bg".to_string();
    if scene.filaments.is_some() {
        out.push_str(&format!(
            "    vec3 f_react = {};\n",
            react(Target::Filaments)
        ));
        canvas = format!("filaments({canvas}, px, unit, f_react)");
    }
    if scene.stars.is_some() {
        out.push_str(&format!("    vec3 s_react = {};\n", react(Target::Stars)));
        canvas = format!("stars({canvas}, px, unit, s_react)");
    }

    out.push_str(&format!("    vec3 canvas = {canvas};\n"));
    if scene.family.is_some() {
        out.push_str("    vec3 rgb = mix(canvas, ink, cover);\n");
    } else {
        out.push_str("    vec3 rgb = canvas;\n");
    }
    out.push_str("    fragColor = vec4(rgb, 1.0) * ubuf.qt_Opacity;\n}\n");
    out
}

fn vec4(color: Rgba) -> String {
    format!(
        "vec4({:.6}, {:.6}, {:.6}, {:.6})",
        color.r, color.g, color.b, color.a
    )
}

fn lookup_function(name: &str, values: &[f64]) -> String {
    let mut out = format!("float {name}(int i) {{\n");
    lookup_body(values, 0, 1, &mut out);
    out.push_str("}\n\n");
    out
}

fn lookup_body(values: &[f64], offset: usize, depth: usize, out: &mut String) {
    let pad = "    ".repeat(depth);
    if values.len() == 1 {
        writeln!(out, "{pad}return {:.6};", values[0]).unwrap();
        return;
    }
    let mid = values.len() / 2;
    writeln!(out, "{pad}if (i < {}) {{", offset + mid).unwrap();
    lookup_body(&values[..mid], offset, depth + 1, out);
    writeln!(out, "{pad}}} else {{").unwrap();
    lookup_body(&values[mid..], offset + mid, depth + 1, out);
    writeln!(out, "{pad}}}").unwrap();
}

fn palette_function(palette: &[Rgba]) -> String {
    let mut out = String::from("vec4 paletteAt(float t) {\n    t = clamp(t, 0.0, 1.0);\n");
    for (index, color) in palette.iter().enumerate() {
        writeln!(out, "    vec4 c{index} = {};", vec4(*color)).unwrap();
    }
    if palette.len() == 1 {
        out.push_str("    return c0;\n}\n\n");
        return out;
    }
    writeln!(out, "    float p = t * {:.6};", (palette.len() - 1) as f64).unwrap();
    for segment in 0..palette.len() - 1 {
        writeln!(
            out,
            "    if (p < {}) return mix(c{segment}, c{}, p - {}.0);",
            segment + 1,
            segment + 1,
            segment
        )
        .unwrap();
    }
    writeln!(out, "    return c{};", palette.len() - 1).unwrap();
    out.push_str("}\n\n");
    out
}
