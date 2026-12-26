use crate::ast::Rgba;
use crate::ir::CheckedScene;
use std::fmt::Write;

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

const HELPERS: &str = "
float sdSegment(vec2 p, vec2 a, vec2 b) {
    vec2 pa = p - a;
    vec2 ba = b - a;
    float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-9), 0.0, 1.0);
    return length(pa - ba * h);
}

float hash21(vec2 p) {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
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

void main() {
    float unit = min(ubuf.u_res.x, ubuf.u_res.y);
    vec2 px = vec2(gl_FragCoord.x, ubuf.u_res.y - gl_FragCoord.y);
    vec2 centered = (px - CENTER * ubuf.u_res) / unit;

    float rot = ubuf.u_chan2 * 0.2;
    float cr = cos(rot);
    float sr = sin(rot);
    vec2 q = vec2(cr * centered.x - sr * centered.y, sr * centered.x + cr * centered.y);
    q.y -= ubuf.u_chan0 * 0.02 * sin(q.x * 8.0 + ubuf.u_time * 1.5);

    float scale = 1.0 + ubuf.u_chan3 * 0.05;
    float extraReach = ubuf.u_chan1 * 0.2;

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

    float aa = fwidth(best) * 1.5 + 1e-5;
    float cover = 1.0 - smoothstep(WIDTH - aa, WIDTH + aa, best);

    float rEnd = (RADIUS_A + RADIUS_B * float(bestIndex)) * scale;
    vec2 dotCenter = vec2(reachAt(bestIndex) + extraReach, rEnd);
    float dotCover = 1.0 - smoothstep(-aa, aa, length(q - dotCenter) - DOT);
    if (DOT > 0.0) {
        cover = max(cover, dotCover);
    }

    float t = (float(bestIndex) + ubuf.u_chan4 * 3.0) / float(COUNT - 1);
    vec3 ink = paletteAt(t).rgb * clamp(1.0 + ubuf.u_chan5, 0.0, 3.0);

    vec2 uv = px / ubuf.u_res;
    float grain = hash21(floor(px * 0.75)) * 0.02;
    vec3 bg = BACKGROUND.rgb * (0.85 + 0.30 * (1.0 - uv.y)) + grain;
    vec3 rgb = mix(bg, ink, cover);
    fragColor = vec4(rgb, 1.0) * ubuf.qt_Opacity;
}
";

pub fn emit(scene: &CheckedScene) -> String {
    let family = &scene.family;
    let mut out = String::from(HEADER);

    writeln!(out, "const int COUNT = {};", family.count).unwrap();
    writeln!(
        out,
        "const vec2 CENTER = vec2({:.6}, {:.6});",
        scene.center.0, scene.center.1
    )
    .unwrap();
    writeln!(out, "const float RADIUS_A = {:.6};", family.radius_a).unwrap();
    writeln!(out, "const float RADIUS_B = {:.6};", family.radius_b).unwrap();
    writeln!(out, "const float WIDTH = {:.6};", family.width).unwrap();
    writeln!(
        out,
        "const float DOT = {:.6};",
        family.width * family.dot * 2.5
    )
    .unwrap();
    writeln!(out, "const vec4 BACKGROUND = {};", vec4(scene.background)).unwrap();

    out.push_str(&lookup_function("sweepAt", &family.sweep));
    out.push_str(&lookup_function("reachAt", &family.reach));
    out.push_str(&palette_function(&scene.palette));
    out.push_str(HELPERS);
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
