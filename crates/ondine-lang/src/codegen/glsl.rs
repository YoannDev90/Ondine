use crate::ast::{Modifier, Rgba};
use crate::ir::{Channel, CheckedScene, Ink, Target};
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

// The 4x4 ordered-dither matrix: every value 0..15 once, laid out so adjacent
// pixels differ as much as possible. Longer than a hash table, but it has no
// noise of its own, so a still frame stays still.
const BAYER: &str = "
const float BAYER4[4][4] = {
    {  0.0 / 16.0,  8.0 / 16.0,  2.0 / 16.0, 10.0 / 16.0 },
    { 12.0 / 16.0,  4.0 / 16.0, 14.0 / 16.0,  6.0 / 16.0 },
    {  3.0 / 16.0, 11.0 / 16.0,  1.0 / 16.0,  9.0 / 16.0 },
    { 15.0 / 16.0,  7.0 / 16.0, 13.0 / 16.0,  5.0 / 16.0 },
};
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
    float u_moon_phase;
    float u_moon_height;
";

/// The rest of the block, after the members a scene may add.
const HEADER_END: &str = "} ubuf;

";

/// A ramp is not a loop: sliding it with a wrap would put the last colour next
/// to the first and show a seam. The triangle slides it to the end and back.
const TRI: &str = "float tri(float x) {
    return 1.0 - abs(mod(x, 2.0) - 1.0);
}

";

const SIMULATED: &str = "
// glslang refuses a sampler without a binding, and Qt binds them by name in
// the order they are declared: 1 and 2, never 0, which the uniform block owns.
//
// Nothing else is declared here on purpose. Vulkan GLSL forbids a loose scalar
// outside a block, and the block is shared by every scene, so the shader needs
// no flag to say whether a field is live: the alpha channel says it. The daemon
// writes 255, and a field nobody filled is a texture of zeros, which a wallpaper
// gets before the first frame and after the daemon dies.
layout(binding = 1) uniform sampler2D u_fronds;
layout(binding = 2) uniform sampler2D u_water;

";

const FROND_HELPERS: &str = "
float nodeDistance(vec2 p, vec2 a, vec2 b) {
    vec2 pa = p - a;
    vec2 ba = b - a;
    float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-9), 0.0, 1.0);
    return length(pa - ba * h);
}

// Where a node sits when nothing is moving it: the stem straight up from its
// root. Drawn when the daemon has no world to hand over, so a still picture of a
// scene with fronds is still a picture.
vec2 frondRest(int node, float root) {
    float seg = FRN_HEIGHT / max(float(FRN_SEGMENTS - 1), 1.0);
    return vec2(root, 1.0 - (FRN_ANCHOR + float(node) * seg));
}
";

const FROND: &str = "
vec3 frond(vec3 bg, vec2 px, float unit, vec4 react) {
    vec2 uv = px / ubuf.u_res;
    float left = 0.5 - 0.5 * FRN_SPREAD;
    float spacing = FRN_SPREAD / max(float(FRN_COUNT - 1), 1.0);
    // How far the scene lets the bed move. Whether it moves at all is in the
    // texels: alpha is zero until the daemon has something to say.
    float live = FRN_MOTION;

    // The bed is even, so only the three stems around this column can reach the
    // pixel. Walking all of them would cost sixteen times as much per fragment.
    int nearest = int(floor((uv.x - left) / max(spacing, 1e-6) + 0.5));
    float ink = 0.0;
    float tip = 0.0;
    float bend = 0.0;
    for (int side = -1; side <= 1; ++side) {
        int index = nearest + side;
        if (index < 0 || index >= FRN_COUNT) {
            continue;
        }
        float root = left + float(index) * spacing;
        vec2 was = frondRest(0, root);
        for (int node = 1; node < FRN_SEGMENTS; ++node) {
            // The wire carries the offset from the rest pose, not the pose: a
            // byte is FRN_RANGE of travel, so the bed may be redrawn anywhere.
            vec4 state = texelFetch(u_fronds, ivec2(node, index), 0);
            vec2 offset = (state.rg - 0.5) * (2.0 * FRN_RANGE) * state.a;
            vec2 now = frondRest(node, root) + vec2(offset.x, -offset.y);
            float along = float(node) / float(FRN_SEGMENTS - 1);
            float half_width = FRN_WIDTH * mix(1.0, FRN_TAPER, along);
            float d = nodeDistance(uv, was, now);
            float cover = 1.0 - smoothstep(half_width, half_width + 1.6 / unit, d);
            // A round stem catches the light on one side and turns away on the
            // other, which is most of what makes a stem look round.
            float across = (uv.x - mix(was.x, now.x, 0.5)) / max(half_width, 1e-5);
            float shade = 0.62 + 0.42 * clamp(0.5 - 0.5 * across, 0.0, 1.0);
            // Drag moves the tip fastest, so the tip is what flickers brightest.
            float speed = clamp(state.b * 2.0, 0.0, 1.0) * state.a;
            cover *= shade * (0.92 + 0.35 * along) * (1.0 + 0.45 * speed);
            if (cover > ink) {
                ink = cover;
                tip = along;
                bend = now.x - was.x;
            }
            was = now;
        }
    }

    ink = clamp(ink * FRN_OPACITY * (0.9 + 0.3 * clamp(react.y, 0.0, 2.0)), 0.0, 1.0);
    vec3 light = FRN_COLOR.rgb * (0.92 + 0.22 * clamp(react.y, 0.0, 2.0));
    light *= 1.0 + 0.30 * clamp(bend * 45.0, -1.0, 1.0);
    light = mix(light, light * 1.35 + 0.05, tip * 0.6);
    return mix(bg, light, ink);
}
";

const SURFACE_HELPERS: &str = "
vec2 waterUv(vec2 uv) {
    float top = 1.0 - SUR_LEVEL;
    return vec2(uv.x, clamp((uv.y - top) / max(SUR_DEPTH, 1e-4), 0.0, 1.0));
}
";

const SURFACE: &str = "
vec3 surface(vec3 bg, vec2 px, float unit, vec4 react) {
    vec2 uv = px / ubuf.u_res;
    float top = 1.0 - SUR_LEVEL;
    float live = SUR_MOTION;
    vec2 wp = waterUv(uv);
    // One byte per cell, standing for SUR_RANGE of height either way; alpha is
    // the flag that says anyone is home.
    vec4 cell = texture(u_water, wp);
    float height = (cell.r - 0.5) * (2.0 * SUR_RANGE) * cell.a;
    // The line the water draws across the frame rides the wave under it.
    float line = top + height;
    float under = uv.y - line;
    float body = smoothstep(0.0, 0.0016, under);
    float deep = clamp(under / max(SUR_DEPTH, 1e-4), 0.0, 1.0);

    // How steep the water is just here, in pixels, so a crest reads the same
    // whatever grid the daemon solves on.
    vec2 grid = vec2(textureSize(u_water, 0));
    vec2 texel = 1.0 / grid;
    vec4 across = texture(u_water, wp + vec2(texel.x, 0.0));
    vec4 down = texture(u_water, wp - vec2(0.0, texel.y));
    float next_x = (across.r - 0.5) * (2.0 * SUR_RANGE) * across.a;
    float next_y = (down.r - 0.5) * (2.0 * SUR_RANGE) * down.a;
    vec2 slope = vec2(next_x - height, next_y - height) * grid;

    vec3 water = SUR_COLOR.rgb * (1.20 - 0.60 * deep);
    // What the water gives back is the sky it lies under, thinned with depth.
    water = mix(water, bg, SUR_REFLECTION * (0.20 + 0.50 * (1.0 - deep)));
    // Steep faces turn away from the sky and go dark; flat water mirrors it.
    water *= 1.0 - 0.35 * clamp(length(slope) * 0.8, 0.0, 1.0);
    float thread = 1.0 - smoothstep(0.0, 0.0025, abs(under));
    water += vec3(0.55, 0.66, 0.74) * thread * SUR_CREST
             * (0.55 + 0.65 * clamp(react.y, 0.0, 2.0));
    return mix(bg, water, body * SUR_OPACITY);
}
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

/// The value noise the luminous layers share. Kept apart from any one layer so a
/// scene pays for it only when something asks for it.
const NOISE: &str = "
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
";

/// The thin-line layer: the level sets of a noise field that drifts with time,
/// which is what makes the lines creep and braid instead of sliding as one sheet.
const FILAMENTS: &str = "
vec3 filaments(vec3 bg, vec2 px, float unit, vec4 react) {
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
vec3 stars(vec3 bg, vec2 px, float unit, vec4 react) {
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

/// Plumes that fold as they travel, and the light caught on their rim.
const SMOKE: &str = "
vec3 smoke(vec3 bg, vec2 px, float unit, vec4 react) {
    vec2 p = px / unit;
    float t = ubuf.u_time * (0.35 + 0.65 * react.x);
    vec2 q = p * SMO_SCALE - vec2(0.0, t * SMO_SPEED);
    // Two noise fields give a direction and the warp follows it, which is what
    // makes a plume fold over itself instead of sliding across the frame.
    vec2 flow = vec2(
        fbm(q * 0.8 + vec2(0.0, t * 0.20)),
        fbm(q * 0.8 + vec2(4.7, 1.3 - t * 0.20))
    );
    vec2 w = q + SMO_BILLOW * (flow - 0.5);
    float d = fbm(w * 1.7 + vec2(t * 0.15, -t * 0.45));
    // fbm sits in a narrow band around a half, so a veil cut straight out of it
    // washes the whole frame instead of drawing a plume. Stretch it first.
    d = clamp((d - 0.5) * 2.6 + 0.5, 0.0, 1.0);
    float veil = smoothstep(SMO_DENSITY - SMO_SOFTNESS, SMO_DENSITY + SMO_SOFTNESS, d);
    // The rim of a plume catches the light; the flat middle does not.
    float rim = veil * (1.0 - veil) * 4.0;
    vec3 lit = SMO_COLOR.rgb * (0.80 + 0.35 * react.y);
    vec3 out_c = mix(bg, lit, veil * SMO_BODY * SMO_OPACITY);
    out_c += lit * rim * SMO_OPACITY * (0.30 + 0.85 * react.y);
    return mix(out_c, vec3(dot(out_c, vec3(0.333))), react.z * 0.45);
}
";

/// Jittered cells whose boundaries are lit: frost, shards, cracked earth.
const CRYSTAL: &str = "
vec3 crystal(vec3 bg, vec2 px, float unit, vec4 react) {
    vec2 p = px / unit;
    float t = ubuf.u_time;
    vec2 g = p * CRY_SCALE;
    g += CRY_WARP * vec2(
        fbm(g * 0.7 + vec2(0.0, t * 0.05)),
        fbm(g * 0.7 + vec2(3.1, -t * 0.05))
    );
    vec2 cell = floor(g);
    vec2 f = fract(g);
    float f1 = 8.0;
    float f2 = 8.0;
    float id = 0.0;
    for (int j = -1; j <= 1; ++j) {
        for (int i = -1; i <= 1; ++i) {
            vec2 o = vec2(float(i), float(j));
            vec2 pt = o + vec2(hash21(cell + o + 3.0), hash21(cell + o + 9.0)) - f;
            float d = dot(pt, pt);
            if (d < f1) {
                f2 = f1;
                f1 = d;
                id = hash21(cell + o + 21.0);
            } else if (d < f2) {
                f2 = d;
            }
        }
    }
    // The border between two cells is where the two nearest seeds are as far
    // apart as each other: F2 - F1 goes to zero exactly on it.
    float edge = 1.0 - smoothstep(0.0, CRY_EDGE, sqrt(f2) - sqrt(f1));
    float shade = mix(1.0 - CRY_FACET, 1.0, id);
    vec3 facet = CRY_COLOR.rgb * shade * (0.80 + 0.40 * react.y);
    vec3 out_c = mix(bg, facet, CRY_BODY * CRY_OPACITY);
    out_c += CRY_COLOR.rgb * edge * CRY_OPACITY * (0.50 + 0.95 * react.y);
    return mix(out_c, vec3(dot(out_c, vec3(0.333))), react.z * 0.45);
}
";

/// A sea in perspective: crests that tighten toward the horizon, and a path of
/// light under the centre.
const OCEAN: &str = "
vec3 ocean(vec3 bg, vec2 px, float unit, vec4 react) {
    vec2 uv = px / ubuf.u_res;
    // px counts from the top of the screen, so up is zero at the bottom edge.
    float up = 1.0 - uv.y;
    float horizon = OCE_HORIZON;
    if (up > horizon) {
        return bg;
    }
    float t = ubuf.u_time * (0.55 + 0.45 * react.x);
    // w is one at the viewer and zero at the horizon. Dividing by it squeezes
    // the crests together with distance, which is the whole of the perspective;
    // a 1/depth mapping instead aliases into a blinding band at the horizon.
    float w = clamp((horizon - up) / horizon, 0.0, 1.0);
    float spread = 1.0 / (w + 0.05);
    float xw = (uv.x - 0.5) * spread;
    float roll = fbm(vec2(xw * 0.60, w * 6.0) + vec2(0.0, t * 0.20));
    float phase = OCE_CHOP * 0.30 * spread - t * 0.55 + roll * OCE_SWELL * 7.0;
    float crest = 0.5 + 0.5 * sin(phase);
    // A crest with no variation along its length is a scan line. The ridge
    // term breaks it up, and the slope is what the eye reads as a surface: a
    // face turned away goes dark, a face turned to the light throws a spark.
    float ridge = 0.45 + 0.55 * fbm(vec2(uv.x * 7.0, w * 5.0 - t * 0.06));
    float slope = cos(phase);
    float body = 0.45 + 0.55 * crest * ridge;
    // Distance washes the sea into the sky, and hides the squeezed crests.
    float near = smoothstep(0.0, 0.22, w);
    vec3 water = OCE_COLOR.rgb * (0.70 + 0.45 * OCE_BODY + 0.55 * body);
    water = mix(bg, water, near);
    vec3 out_c = mix(bg, water, OCE_OPACITY * near * 0.85);
    // The path of light sits under the centre and widens toward the viewer.
    float path = exp(-pow((uv.x - CENTER.x) * (1.6 + 4.0 * w), 2.0));
    float glint = pow(max(slope, 0.0), 12.0) * ridge * path * near * near;
    out_c += vec3(1.0) * glint * OCE_GLITTER * (0.55 + 1.10 * react.y);
    return mix(out_c, vec3(dot(out_c, vec3(0.333))), react.z * (1.0 - OCE_HAZE) * 0.35);
}
";

/// Curtains of light. A ribbon hangs from a line the noise swings up and down;
/// below that line the light thins out, and the vertical streaks are what make
/// it read as a curtain rather than a band.
const MOON: &str = "
vec3 moon(vec3 bg, vec2 px, float unit, vec4 react) {
    vec2 uv = px / ubuf.u_res;
    // A live sky: the disc sits where the moon is and wears the phase it has.
    float phase = MOO_LIVE_PHASE > 0.5 ? ubuf.u_moon_phase : MOO_PHASE;
    float y = MOO_LIVE_Y > 0.5 ? 0.92 - 0.80 * ubuf.u_moon_height : MOO_Y;
    vec2 d = uv - vec2(MOO_X, y);
    // A disc has to stay round on a wide screen, so x is measured in the same
    // pixels as y.
    d.x *= ubuf.u_res.x / ubuf.u_res.y;
    float radius = MOO_SIZE * (1.0 + 0.30 * clamp(react.x, 0.0, 2.0));
    float dist = length(d);
    float ny = clamp(d.y / radius, -1.0, 1.0);

    // Phase: the terminator is the half ellipse a sphere throws across its own
    // face. At 0 the lit limb has no width, at 0.5 it is straight, at 1 the
    // whole disc is lit.
    float k = 1.0 - 2.0 * phase;
    float nx = d.x / radius;
    float edge = k * sqrt(max(1.0 - ny * ny, 0.0));
    float lit = smoothstep(-0.06, 0.06, nx - edge);

    // Shade the lit face: a sphere is dimmer along its rim than at its centre.
    float face = 0.72 + 0.28 * sqrt(max(1.0 - nx * nx - ny * ny, 0.0));
    float disc = 1.0 - smoothstep(radius - 0.0015, radius + 0.0015, dist);

    // The halo is air lit by the moon: it falls away with distance and is a
    // little stronger on the lit side.
    float halo = MOO_HALO * exp(-max(dist - radius, 0.0) / max(radius * 1.4, 1e-4));
    halo *= 0.55 + 0.45 * lit;
    halo *= 1.0 + 0.8 * clamp(react.y, 0.0, 2.0);

    vec3 body = MOO_COLOR.rgb * face;
    vec3 sky = bg + MOO_COLOR.rgb * halo * MOO_OPACITY * 0.55;
    return mix(sky, body, disc * lit * MOO_OPACITY);
}
";

const AURORA: &str = "
vec3 aurora(vec3 bg, vec2 px, float unit, vec4 react) {
    vec2 uv = px / ubuf.u_res;
    float up = 1.0 - uv.y;                 // px counts down from the top of the screen
    float t = ubuf.u_time * (0.20 + 0.45 * react.x);
    vec3 glow = vec3(0.0);
    for (int i = 0; i < 5; ++i) {
        float fi = float(i);
        if (fi >= AUR_RIBBONS) {
            break;
        }
        // The line each ribbon hangs from, near the top of the frame.
        // Wind shears the curtain: the higher a ribbon hangs, the further down
        // the wind has pushed it.
        float shear = clamp(react.w, -1.5, 1.5) * 0.22 * up;
        float fold = fbm(vec2((uv.x + shear) * AUR_SCALE + fi * 9.7, t * 0.6 + fi * 3.1)) - 0.5;
        // A curtain's bright edge is its lower border, and the light hangs
        // above it and fades out as it rises. `top` is that border, so the
        // first ribbon hugs the horizon and each one after it stands higher.
        float border = AUR_TOP + fi * AUR_GAP + fold * 2.0 * AUR_SWAY;
        float rise = max(up - border, 0.0);
        float reach = smoothstep(0.0, AUR_FALL, rise);
        float curtain = (1.0 - reach) * (1.0 - reach) * step(border, up);
        // Rays: the vertical filaments a curtain is made of. High frequency
        // across x, low down y, so they read as columns that bend with the
        // curtain instead of as stripes standing on their own.
        float ray = fbm(vec2((uv.x + shear) * AUR_SCALE * 20.0 + fi * 13.1, up * 0.8 - t * 0.4));
        float streak = 0.40 + 0.70 * ray;
        float weight = 1.0 - fi / (AUR_RIBBONS + 0.5);
        glow += AUR_COLOR.rgb * curtain * streak * weight;
    }
    // Ribbons overlap, so average them: three curtains crossing the same patch
    // of sky must not add up to a white sheet.
    glow /= AUR_RIBBONS;
    glow *= AUR_OPACITY * (1.6 + 1.4 * react.y);
    // A little of the colour washes the whole sky, oldest and dimmest at the
    // bottom, so the curtains sit in air instead of on a blackboard.
    vec3 wash = AUR_COLOR.rgb * AUR_BODY * 0.18 * AUR_OPACITY * (1.0 - up * 0.6);
    return bg * (1.0 - 0.25 * AUR_OPACITY) + glow + wash;
}
";

/// Rain or snow. The frame is cut into cells, one drop per cell, and the cell
/// grid falls with time; a drop keeps its column but not its neighbours, so
/// nothing repeats. Length separates the two weathers, not the code.
const PRECIP: &str = "
vec3 precip(vec3 bg, vec2 px, float unit, vec4 react) {
    vec2 uv = px / ubuf.u_res;
    float aspect = max(ubuf.u_res.x / ubuf.u_res.y, 0.1);
    // Positive x is the way the wind blows, so a rule bound to a wind signal
    // leans the whole shower without touching the scene.
    float wind = clamp(PRE_SLANT + 1.8 * react.w, -1.4, 1.4);
    float t = ubuf.u_time * PRE_SPEED * (0.7 + 0.6 * react.x);
    // uv.y grows downward, so a drop that falls has to travel with the clock:
    // subtract, and the grid moves down the screen.
    vec2 grid = vec2(PRE_COUNT * aspect, PRE_COUNT);
    vec2 p = vec2(uv.x * grid.x - t * wind, uv.y * grid.y - t);
    // A drop may sit anywhere in its cell, so the nearest one can belong to a
    // neighbour: the four cells around the point are searched and the closest
    // drop wins. That is what keeps a shower off a lattice, and it is also why
    // no drop is ever cut in half at a cell edge.
    vec2 base = floor(p);
    vec2 side = step(0.0, fract(p) - 0.5);
    float wind_cs = inversesqrt(1.0 + wind * wind);
    float wind_sn = wind * wind_cs;
    // Round flakes wander on their way down; long streaks are rain and do not.
    float flake = 1.0 - smoothstep(0.35, 0.75, PRE_LENGTH);
    float r = 1e9;
    float glint = 1.0;
    float keep = 0.0;
    for (int k = 0; k < 4; ++k) {
        vec2 off = vec2(float(k & 1), float((k >> 1) & 1));
        vec2 cell = base + off + side - 1.0;
        vec2 d = p - cell - vec2(hash21(cell + 7.7), hash21(cell + 2.3));
        d.x += flake * 0.10 * sin(ubuf.u_time * (0.9 + hash21(cell + 3.9)) + hash21(cell + 5.1) * 6.283);
        // The streak leans into its own fall, which is what makes driven rain
        // read as driven rather than as a lattice of vertical dashes.
        vec2 q = vec2(d.x * wind_cs + d.y * wind_sn, d.y * wind_cs - d.x * wind_sn);
        // One ellipse per drop, narrow across the fall and long along it: with
        // a long axis it is a rain streak, with a short one a snowflake. Cells
        // hold drops of different sizes and some hold none at all.
        float size = 0.55 + 0.9 * hash21(cell + 13.7);
        float rr = length(vec2(q.x / max(PRE_WIDTH * size, 1e-4), q.y / max(PRE_LENGTH * size, 1e-4)));
        if (rr < r) {
            r = rr;
            // Drops differ: some are brighter, the way a real shower catches light.
            glint = mix(1.0, 0.35 + 1.3 * hash21(cell + 11.1), PRE_BODY);
            keep = step(0.18, hash21(cell + 17.3));
        }
    }
    // The edge is measured in pixels, and it is soft: a flake out of focus has
    // no outline, and a hard one reads as noise at any resolution.
    float aa = max(fwidth(r) * 1.5, 0.22);
    float body = 1.0 - smoothstep(1.0 - aa, 1.0 + aa, r);
    body += flake * 0.35 * (1.0 - smoothstep(0.4, 1.6, r));
    float ink = body * glint * PRE_OPACITY * keep;
    return bg + PRE_COLOR.rgb * ink * (0.55 + 0.75 * react.y);
}
";

/// Hills. Each ridge is a noise profile, and the ones behind sit higher and
/// paler: that is all the depth a silhouette needs.
const RIDGE: &str = "
vec3 ridge(vec3 bg, vec2 px, float unit, vec4 react) {
    vec2 uv = px / ubuf.u_res;
    float up = 1.0 - uv.y;                 // px counts down from the top of the screen
    float t = ubuf.u_time * RID_DRIFT * (0.4 + 0.9 * react.x + 1.6 * clamp(react.w, -1.5, 1.5));
    vec3 canvas = bg;
    for (int i = 0; i < 5; ++i) {
        float fi = float(i);
        if (fi >= RID_LAYERS) {
            break;
        }
        // The farthest ridge is painted first and the nearest last, so the
        // dark ground in front covers the pale hills behind it.
        float depth = RID_LAYERS > 1.0 ? (RID_LAYERS - 1.0 - fi) / (RID_LAYERS - 1.0) : 0.0;
        // The far ridges are higher on the screen and gentler of outline.
        // Folding the noise around its middle turns smooth dunes into peaks.
        // fbm gathers around its middle, so stretch it before folding, or the
        // skyline is a flat line with a wobble on it.
        float n = clamp((fbm(vec2(uv.x * RID_SCALE * (1.0 - 0.6 * depth) + fi * 17.3, t + fi * 5.1)) - 0.47) * 2.6 + 0.5, 0.0, 1.0);
        float peaks = 1.0 - abs(2.0 * n - 1.0);
        float line = RID_HEIGHT + depth * RID_SPREAD + (peaks - 0.55) * RID_SWAY * (1.0 - 0.45 * depth);
        // The edge is one pixel wide whatever the resolution, or a slow
        // diagonal turns into a staircase.
        float edge = max(fwidth(up) * 1.2, 1e-4);
        float below = 1.0 - smoothstep(line - edge, line + edge, up);
        // Distance turns rock into air: the far ridges take the sky's colour,
        // and the haze pools at the foot of every slope.
        vec3 air = bg * 0.7 + vec3(0.34, 0.38, 0.46);
        float grain = 0.86 + 0.28 * fbm(vec2(uv.x * RID_SCALE * 7.0 + fi * 3.0, up * 4.0 + t));
        vec3 rock = RID_COLOR.rgb * (0.55 + 0.40 * up) * grain;
        vec3 hue = mix(rock, air, depth * RID_HAZE);
        hue = mix(hue, air, (1.0 - smoothstep(0.0, 0.22, up)) * 0.30 * (1.0 - depth * 0.5));
        canvas = mix(canvas, hue, below * RID_OPACITY);
    }
    return canvas;
}
";

/// Lightning. The bolt only exists while a rule drives it, and it dies away
/// faster than the sky it lights, which is what makes a flash read as one.
const BOLT: &str = "
vec3 bolt(vec3 bg, vec2 px, float unit, vec4 react) {
    vec2 uv = px / ubuf.u_res;
    float up = 1.0 - uv.y;                 // px counts down from the top of the screen
    float energy = clamp(react.x, 0.0, 1.0);
    // One flash per BOL_RATE, with its own afterglow.
    float clock = ubuf.u_time * BOL_RATE;
    float seed = floor(clock);
    float age = fract(clock);
    float env = energy * exp(-age * BOL_DECAY);
    if (env < 0.002) {
        return bg;
    }
    // Where the flash starts, and the path it takes down the sky. The kinks
    // come from noise sampled along the descent, so the bolt is a line, not a
    // scribble.
    float x0 = 0.15 + 0.70 * hash21(vec2(seed, 1.0));
    float kink = vnoise(vec2(up * BOL_ZIGZAG, seed * 3.7)) - 0.5;
    float kink2 = vnoise(vec2(up * BOL_ZIGZAG * 2.7, seed * 9.1)) - 0.5;
    // A bolt in a gale leans: the whole path tips away from the wind by the
    // time it reaches the ground.
    float x = x0 + (kink * 1.0 + kink2 * 0.5) * BOL_SWAY * 2.0 + (1.0 - up) * clamp(react.w, -1.5, 1.5) * 0.35;
    float d = abs(uv.x - x);
    // The bolt thins as it falls, the way a real one does.
    float width = BOL_WIDTH * (1.35 - 0.55 * uv.y);
    float core = 1.0 - smoothstep(width * 0.15, width, d);
    // Three glows, tight to wide: the filament, its halo, and the sky.
    float halo = exp(-d * 60.0) * 0.45 + exp(-d * 11.0) * 0.16;
    bg += BOL_COLOR.rgb * BOL_BODY * env * 0.30 * exp(-d * 2.5);
    return bg + BOL_COLOR.rgb * (core * 1.7 + halo) * env * BOL_OPACITY;
}
";
/// The folds that repeat, mirror or wrap the frame. Each one maps the sampling
/// coordinate onto the part of the frame it wants read, so a scene pays for a
/// fold only when it asks for one and every layer sees the folded frame.
const FOLDS: &str = "
vec2 fold_mirror(vec2 p, vec2 axes) {
    vec2 half_res = ubuf.u_res * 0.5;
    vec2 q = mod(p, ubuf.u_res);
    return mix(p, half_res - abs(q - half_res), axes);
}

vec2 fold_tile(vec2 p, float n) {
    vec2 size = ubuf.u_res / n;
    return mod(p, size) * n;
}

vec2 fold_kaleidoscope(vec2 p, float n) {
    vec2 c = CENTER * ubuf.u_res;
    vec2 d = p - c;
    float seg = 6.28318530718 / n;
    float a = abs(mod(atan(d.y, d.x), seg) - seg * 0.5);
    return c + vec2(cos(a), sin(a)) * length(d);
}

// Reads the frame as (angle, radius): horizontal lines come out as rings and
// vertical lines as spokes.
vec2 fold_polar(vec2 p) {
    vec2 c = CENTER * ubuf.u_res;
    vec2 d = p - c;
    float half_h = max(ubuf.u_res.y * 0.5, 1.0);
    float r = length(d) / half_h;
    // A triangle wave of the angle, not the angle itself: the angle jumps from
    // one turn to the next, and that jump is a hard seam across the frame. The
    // fold turns it into a mirror, which reads as a symmetry.
    float turn = atan(d.y, d.x) * 0.15915494;
    float a = abs(fract(turn + 0.5) * 2.0 - 1.0);
    return vec2(c.x + (a - 0.5) * ubuf.u_res.x, c.y + r * half_h);
}
";

/// Rings spreading from drops on a liquid surface. Each source keeps its own
/// clock, so the fronts slide through each other and interfere; a rule that
/// fires sends one more front from the centre.
const RIPPLE: &str = "
vec3 ripple(vec3 bg, vec2 px, float unit, vec4 react) {
    vec2 p = px / unit;
    float aspect = max(ubuf.u_res.x / ubuf.u_res.y, 0.1);
    float cols = max(1.0, floor(sqrt(RIP_SOURCES * aspect) + 0.5));
    vec2 cellSize = vec2(aspect / cols, 1.0 / max(1.0, ceil(RIP_SOURCES / cols)));
    float t = ubuf.u_time;

    float crest = 0.0;
    float pool = 0.0;
    float radial = 0.0;

        // One source per cell, laid out across the frame. The bound is the most the
    // checker allows, so a portrait screen does not lose the last row.
    for (int s = 0; s < 12; ++s) {
        if (float(s) >= RIP_SOURCES) {
            break;
        }
        vec2 cell = vec2(mod(float(s), cols), floor(float(s) / cols));
        vec2 at = (cell + 0.5 + 0.38 * (vec2(hash21(cell + 7.0), hash21(cell + 17.0)) - 0.5)) * cellSize;
        float clock = fract(t * (0.16 + 0.10 * hash21(cell + 29.0)) + hash21(cell + 41.0));
        vec2 d = p - at;
        float r = length(d) + 1e-4;
        // A perfect circle reads as a target, not as water. The bend is
        // angular only and grows with the radius, so a front stays a closed
        // curve instead of folding back over itself. Two harmonics of the
        // angle, not noise: a noise cell border shifts the front by a whole
        // ring along a straight seam, which cuts the frame into bands.
        float a = atan(d.y, d.x);
        float seed = hash21(cell + 61.0) * 6.283185;
        float wobble = sin(a * 3.0 + seed + t * 0.40)
                     + 0.5 * sin(a * 5.0 - seed * 1.7 - t * 0.27);
        // The warp saturates past the reach: left to grow with the radius it
        // bends the far fronts into wandering parallel lines, which is the
        // contour look the ripple is meant to break away from.
        float bend = RIP_REFRACT * wobble * 0.5 * min(r, RIP_REACH);
        float phase = (r - clock * RIP_REACH + bend) * RIP_WAVES;
        float gap = abs(fract(phase + 0.5) - 0.5);
        // The antialiasing width comes from the radius, never from the phase:
        // the phase holds an atan, and fwidth of an atan is infinite along
        // its branch cut, which smears a hard ray out of every source.
        float aa = min(fwidth(r) * RIP_WAVES * 1.2, 0.35);
        float line = 1.0 - smoothstep(RIP_WIDTH, RIP_WIDTH + aa, gap);
        // A front is lit unevenly along its own length, the way a real crest is
        // bright where it focuses and dim elsewhere. Without this the rings come
        // out as contour lines of equal ink, which is the look to avoid.
        float shine = 0.45 + 0.55 * sin(a * 2.0 + seed * 3.1 + t * 0.55);
        // A front fades with distance and with its own age.
        float env = exp(-r * RIP_DECAY) * (1.0 - clock);
        crest += line * env * shine + exp(-gap * 3.0) * env * 0.22;
        radial += line * env * clamp(r / max(RIP_REACH, 0.05), 0.0, 1.0);
        pool += exp(-r * 2.6) * (0.35 + 0.65 * (1.0 - clock));
    }

    // A rule that fires drops one stone in the water: a single front leaving the
    // centre, not another train of rings.
    float stone = clamp(react.x, 0.0, 1.0);
    if (stone > 0.002) {
        vec2 fit = (px - CENTER * ubuf.u_res) / unit;
        float r = length(fit) + 1e-4;
        float front = (1.0 - stone) * RIP_REACH;
        float spread = 0.010 + 0.030 * (1.0 - stone);
        float x = (r - front) / spread;
        float ring = exp(-x * x) * exp(-r * RIP_DECAY * 0.5) * stone;
        crest += ring * 1.3;
        radial += ring * 0.8;
        pool += exp(-r * 3.0) * stone * 0.6;
    }

    // The water is not lit evenly: a slow field under the fronts keeps the frame
    // from reading as a set of contours on black.
    float deep = 0.45 + 0.95 * fbm(p * 1.7 + vec2(t * 0.03, 3.1));
    pool *= deep;

    // A front takes its colour from how far it has travelled, so one scene reads
    // as several bands of water.
    float hue = clamp(0.12 + 0.75 * (radial / max(crest, 1e-3)), 0.0, 1.0);
    vec3 ink = mix(RIP_COLOR.rgb, paletteAt(hue).rgb, 0.75);
    ink *= clamp(1.0 + react.y, 0.0, 2.5);
    ink = mix(ink, vec3(dot(ink, vec3(0.33))), clamp(react.z, 0.0, 1.0) * 0.6);

    // The body is colour in the water, not light added to it: adding would veil
    // the frame in milk instead of making it look deep.
    vec3 rgb = mix(bg, ink * 0.55, clamp(pool * RIP_BODY, 0.0, 0.85));
    rgb = mix(rgb, ink, clamp(crest * RIP_OPACITY, 0.0, 1.0));
    rgb += ink * pow(clamp(crest, 0.0, 1.5), 2.5) * 0.35;
    return rgb;
}
";

/// The bright web under a moving water surface: light focused by the bent
/// surface onto the bottom. The lattice is only the skeleton; the warp is what
/// draws the rounded cells.
const CAUSTIC: &str = "
vec3 caustic(vec3 bg, vec2 px, float unit, vec4 react) {
    vec2 p = px / unit;
    float aspect = max(ubuf.u_res.x / ubuf.u_res.y, 0.1);
    vec2 q = vec2(p.x * aspect, p.y) * CAU_SCALE;
    float t = ubuf.u_time * CAU_SPEED * (1.0 + 1.5 * clamp(react.x, 0.0, 2.0));
    q += vec2(t * CAU_DRIFT, t * CAU_DRIFT * 0.4);

    // A caustic is where a water surface focuses light, so model the focusing
    // instead of drawing a web: five travelling waves make a height field, its
    // curvature bends the rays, and the light piles up wherever the bending
    // shrinks the beam to nothing. That is a curve, not a cell.
    float hxx = 0.0;
    float hyy = 0.0;
    float hxy = 0.0;
    for (int i = 0; i < 7; ++i) {
        float fi = float(i);
        float angle = 2.399963 * fi + 0.4;
        vec2 k = vec2(cos(angle), sin(angle)) * (1.0 + 0.62 * fi);
        float amp = 0.55 / (1.0 + 0.35 * fi);
        float phase = dot(k, q) + t * (0.6 + 0.31 * fi);
        float bend = sin(phase);
        hxx -= amp * k.x * k.x * bend;
        hyy -= amp * k.y * k.y * bend;
        hxy -= amp * k.x * k.y * bend;
    }
    // How much one patch of surface covers on the bottom: where the beam
    // narrows, the determinant goes to zero and the light runs off to infinity.
    float det = (1.0 + CAU_REFRACT * hxx) * (1.0 + CAU_REFRACT * hyy)
              - CAU_REFRACT * CAU_REFRACT * hxy * hxy;
    // The band has to be measured in the determinant's own gradient, or the
    // curves vanish at one resolution and blur at another.
    float band = max(fwidth(det), 1e-6) * max(CAU_SHARP, 0.5);
    float curve = 1.0 - smoothstep(0.0, band, abs(det));
    // Light does not stop at the edge of a fold: it pools around it.
    float pool = clamp(1.0 / (abs(det) + 0.30) - 1.6, 0.0, 1.0);
    float lit = clamp(curve + 0.45 * pool, 0.0, 1.0);

    // The colour varies smoothly: a per-cell hash would paint the frame as a
    // quilt of squares, which water never does. The slow field under it is the
    // depth of the pool, so the light is not spread evenly over the frame.
    float tone = fbm(q * 0.7 + 4.3);
    lit *= 0.35 + 1.1 * fbm(q * 0.22 + vec2(t * 0.05, 2.7));
    vec3 ink = mix(CAU_COLOR.rgb, paletteAt(clamp(0.15 + 0.55 * tone, 0.0, 1.0)).rgb, 0.75);
    ink *= clamp(1.0 + react.y, 0.0, 2.5);
    ink = mix(ink, vec3(dot(ink, vec3(0.33))), clamp(react.z, 0.0, 1.0) * 0.6);

    vec3 water = mix(bg, ink * 0.45, clamp(CAU_BODY * (0.15 + 0.85 * tone), 0.0, 1.0));
    vec3 rgb = mix(water, ink, clamp(lit * CAU_OPACITY, 0.0, 1.0));
    rgb += ink * lit * lit * 0.25;
    return rgb;
}
";

pub fn emit(scene: &CheckedScene) -> String {
    let follows = scene.program.palette_follow.is_some();
    let mut out = String::from(HEADER);
    if follows {
        out.push_str("    float u_palette;\n");
    }
    out.push_str(HEADER_END);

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
    if scene.frond.is_some() || scene.surface.is_some() {
        // The state the daemon solves, one texel per node and per cell. Declared
        // only for a scene that has something to simulate, so the other scenes
        // keep the uniforms they always had.
        out.push_str(SIMULATED);
    }
    if let Some(frond) = &scene.frond {
        writeln!(out, "const int FRN_COUNT = {};", frond.count).unwrap();
        writeln!(out, "const int FRN_SEGMENTS = {};", frond.segments).unwrap();
        writeln!(out, "const float FRN_SPREAD = {:.6};", frond.spread).unwrap();
        writeln!(out, "const float FRN_HEIGHT = {:.6};", frond.height).unwrap();
        writeln!(out, "const float FRN_WIDTH = {:.6};", frond.width).unwrap();
        writeln!(out, "const float FRN_TAPER = {:.6};", frond.taper).unwrap();
        writeln!(out, "const float FRN_ANCHOR = {:.6};", frond.anchor).unwrap();
        writeln!(out, "const float FRN_MOTION = {:.6};", frond.motion).unwrap();
        writeln!(out, "const float FRN_OPACITY = {:.6};", frond.opacity).unwrap();
        out.push_str(&ink_line("FRN", &frond.color, follows));
        writeln!(
            out,
            "const float FRN_RANGE = {:.6};",
            ondine_proto::FROND_RANGE
        )
        .unwrap();
    }
    if let Some(surface) = &scene.surface {
        writeln!(out, "const float SUR_LEVEL = {:.6};", surface.level).unwrap();
        writeln!(out, "const float SUR_DEPTH = {:.6};", surface.depth).unwrap();
        writeln!(out, "const float SUR_MOTION = {:.6};", surface.motion).unwrap();
        writeln!(out, "const float SUR_CREST = {:.6};", surface.crest).unwrap();
        writeln!(
            out,
            "const float SUR_REFLECTION = {:.6};",
            surface.reflection
        )
        .unwrap();
        writeln!(out, "const float SUR_OPACITY = {:.6};", surface.opacity).unwrap();
        out.push_str(&ink_line("SUR", &surface.color, follows));
        writeln!(
            out,
            "const float SUR_RANGE = {:.6};",
            ondine_proto::WATER_RANGE
        )
        .unwrap();
    }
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
        out.push_str(&ink_line("FIL", &filaments.color, follows));
    }
    if let Some(ripple) = &scene.ripple {
        writeln!(out, "const float RIP_SOURCES = {:.6};", ripple.sources).unwrap();
        writeln!(out, "const float RIP_REACH = {:.6};", ripple.reach).unwrap();
        writeln!(out, "const float RIP_WAVES = {:.6};", ripple.waves).unwrap();
        writeln!(out, "const float RIP_DECAY = {:.6};", ripple.decay).unwrap();
        writeln!(out, "const float RIP_WIDTH = {:.6};", ripple.width).unwrap();
        writeln!(out, "const float RIP_OPACITY = {:.6};", ripple.opacity).unwrap();
        writeln!(out, "const float RIP_BODY = {:.6};", ripple.body).unwrap();
        writeln!(out, "const float RIP_REFRACT = {:.6};", ripple.refract).unwrap();
        out.push_str(&ink_line("RIP", &ripple.color, follows));
    }
    if let Some(caustic) = &scene.caustic {
        writeln!(out, "const float CAU_SCALE = {:.6};", caustic.scale).unwrap();
        writeln!(out, "const float CAU_SPEED = {:.6};", caustic.speed).unwrap();
        writeln!(out, "const float CAU_DRIFT = {:.6};", caustic.drift).unwrap();
        writeln!(out, "const float CAU_REFRACT = {:.6};", caustic.refract).unwrap();
        writeln!(out, "const float CAU_SHARP = {:.6};", caustic.sharpness).unwrap();
        writeln!(out, "const float CAU_OPACITY = {:.6};", caustic.opacity).unwrap();
        writeln!(out, "const float CAU_BODY = {:.6};", caustic.body).unwrap();
        out.push_str(&ink_line("CAU", &caustic.color, follows));
    }
    if let Some(smoke) = &scene.smoke {
        writeln!(out, "const float SMO_SCALE = {:.6};", smoke.scale).unwrap();
        writeln!(out, "const float SMO_SPEED = {:.6};", smoke.speed).unwrap();
        writeln!(out, "const float SMO_BILLOW = {:.6};", smoke.billow).unwrap();
        writeln!(out, "const float SMO_SOFTNESS = {:.6};", smoke.softness).unwrap();
        writeln!(out, "const float SMO_DENSITY = {:.6};", smoke.density).unwrap();
        writeln!(out, "const float SMO_OPACITY = {:.6};", smoke.opacity).unwrap();
        writeln!(out, "const float SMO_BODY = {:.6};", smoke.body).unwrap();
        out.push_str(&ink_line("SMO", &smoke.color, follows));
    }
    if let Some(crystal) = &scene.crystal {
        writeln!(out, "const float CRY_SCALE = {:.6};", crystal.scale).unwrap();
        writeln!(out, "const float CRY_WARP = {:.6};", crystal.warp).unwrap();
        writeln!(out, "const float CRY_EDGE = {:.6};", crystal.edge).unwrap();
        writeln!(out, "const float CRY_FACET = {:.6};", crystal.facet).unwrap();
        writeln!(out, "const float CRY_OPACITY = {:.6};", crystal.opacity).unwrap();
        writeln!(out, "const float CRY_BODY = {:.6};", crystal.body).unwrap();
        out.push_str(&ink_line("CRY", &crystal.color, follows));
    }
    if let Some(ocean) = &scene.ocean {
        writeln!(out, "const float OCE_HORIZON = {:.6};", ocean.horizon).unwrap();
        writeln!(out, "const float OCE_SWELL = {:.6};", ocean.swell).unwrap();
        writeln!(out, "const float OCE_CHOP = {:.6};", ocean.chop).unwrap();
        writeln!(out, "const float OCE_GLITTER = {:.6};", ocean.glitter).unwrap();
        writeln!(out, "const float OCE_HAZE = {:.6};", ocean.haze).unwrap();
        writeln!(out, "const float OCE_OPACITY = {:.6};", ocean.opacity).unwrap();
        writeln!(out, "const float OCE_BODY = {:.6};", ocean.body).unwrap();
        out.push_str(&ink_line("OCE", &ocean.color, follows));
    }
    if let Some(precip) = &scene.precip {
        writeln!(out, "const float PRE_COUNT = {:.6};", precip.count).unwrap();
        writeln!(out, "const float PRE_SPEED = {:.6};", precip.speed).unwrap();
        writeln!(out, "const float PRE_SLANT = {:.6};", precip.slant).unwrap();
        writeln!(out, "const float PRE_WIDTH = {:.6};", precip.width).unwrap();
        writeln!(out, "const float PRE_LENGTH = {:.6};", precip.length).unwrap();
        writeln!(out, "const float PRE_OPACITY = {:.6};", precip.opacity).unwrap();
        writeln!(out, "const float PRE_BODY = {:.6};", precip.body).unwrap();
        out.push_str(&ink_line("PRE", &precip.color, follows));
    }
    if let Some(ridge) = &scene.ridge {
        writeln!(out, "const float RID_LAYERS = {:.6};", ridge.layers).unwrap();
        writeln!(out, "const float RID_HEIGHT = {:.6};", ridge.height).unwrap();
        writeln!(out, "const float RID_SPREAD = {:.6};", ridge.spread).unwrap();
        writeln!(out, "const float RID_SCALE = {:.6};", ridge.scale).unwrap();
        writeln!(out, "const float RID_SWAY = {:.6};", ridge.sway).unwrap();
        writeln!(out, "const float RID_DRIFT = {:.6};", ridge.drift).unwrap();
        writeln!(out, "const float RID_OPACITY = {:.6};", ridge.opacity).unwrap();
        writeln!(out, "const float RID_HAZE = {:.6};", ridge.haze).unwrap();
        out.push_str(&ink_line("RID", &ridge.color, follows));
    }
    if let Some(bolt) = &scene.bolt {
        writeln!(out, "const float BOL_RATE = {:.6};", bolt.rate).unwrap();
        writeln!(out, "const float BOL_SWAY = {:.6};", bolt.sway).unwrap();
        writeln!(out, "const float BOL_ZIGZAG = {:.6};", bolt.zigzag).unwrap();
        writeln!(out, "const float BOL_WIDTH = {:.6};", bolt.width).unwrap();
        writeln!(out, "const float BOL_DECAY = {:.6};", bolt.decay).unwrap();
        writeln!(out, "const float BOL_OPACITY = {:.6};", bolt.opacity).unwrap();
        writeln!(out, "const float BOL_BODY = {:.6};", bolt.body).unwrap();
        out.push_str(&ink_line("BOL", &bolt.color, follows));
    }
    if let Some(aurora) = &scene.aurora {
        writeln!(out, "const float AUR_RIBBONS = {:.6};", aurora.ribbons).unwrap();
        writeln!(out, "const float AUR_FALL = {:.6};", aurora.fall).unwrap();
        writeln!(out, "const float AUR_SCALE = {:.6};", aurora.scale).unwrap();
        writeln!(out, "const float AUR_SWAY = {:.6};", aurora.sway).unwrap();
        writeln!(out, "const float AUR_TOP = {:.6};", aurora.top).unwrap();
        writeln!(out, "const float AUR_GAP = {:.6};", aurora.gap).unwrap();
        writeln!(out, "const float AUR_OPACITY = {:.6};", aurora.opacity).unwrap();
        writeln!(out, "const float AUR_BODY = {:.6};", aurora.body).unwrap();
        out.push_str(&ink_line("AUR", &aurora.color, follows));
    }
    if let Some(moon) = &scene.moon {
        writeln!(out, "const float MOO_X = {:.6};", moon.x).unwrap();
        writeln!(out, "const float MOO_Y = {:.6};", moon.y).unwrap();
        writeln!(out, "const float MOO_SIZE = {:.6};", moon.size).unwrap();
        writeln!(out, "const float MOO_PHASE = {:.6};", moon.phase).unwrap();
        writeln!(
            out,
            "const float MOO_LIVE_PHASE = {};",
            if moon.live_phase { 1 } else { 0 }
        )
        .unwrap();
        writeln!(
            out,
            "const float MOO_LIVE_Y = {};",
            if moon.live_y { 1 } else { 0 }
        )
        .unwrap();
        writeln!(out, "const float MOO_HALO = {:.6};", moon.halo).unwrap();
        writeln!(out, "const float MOO_OPACITY = {:.6};", moon.opacity).unwrap();
        out.push_str(&ink_line("MOO", &moon.color, follows));
    }
    if let Some(stars) = &scene.stars {
        writeln!(out, "const float STAR_COUNT = {:.6};", stars.count).unwrap();
        writeln!(out, "const float STAR_SIZE = {:.6};", stars.size).unwrap();
        writeln!(out, "const float STAR_BRIGHT = {:.6};", stars.brightness).unwrap();
        writeln!(out, "const float STAR_TWINKLE = {:.6};", stars.twinkle).unwrap();
        out.push_str(&ink_line("STAR", &stars.color, follows));
    }

    if follows {
        out.push_str(TRI);
    }
    out.push_str(&palette_function(&scene.palette, follows));
    out.push_str(HASH);
    if scene.finish.dither > 0.0 {
        out.push_str(BAYER);
    }
    if scene.family.is_some() {
        out.push_str(STRANDS_HELPERS);
    }
    if scene.filaments.is_some()
        || scene.ripple.is_some()
        || scene.caustic.is_some()
        || scene.smoke.is_some()
        || scene.crystal.is_some()
        || scene.ocean.is_some()
        || scene.aurora.is_some()
        || scene.precip.is_some()
        || scene.ridge.is_some()
        || scene.bolt.is_some()
    {
        out.push_str(NOISE);
    }
    if !scene.modifiers.is_empty() {
        out.push_str(FOLDS);
    }
    if scene.caustic.is_some() {
        out.push_str(CAUSTIC);
    }
    if scene.filaments.is_some() {
        out.push_str(FILAMENTS);
    }
    if scene.ripple.is_some() {
        out.push_str(RIPPLE);
    }
    if scene.ocean.is_some() {
        out.push_str(OCEAN);
    }
    if scene.smoke.is_some() {
        out.push_str(SMOKE);
    }
    if scene.crystal.is_some() {
        out.push_str(CRYSTAL);
    }
    if scene.aurora.is_some() {
        out.push_str(AURORA);
    }
    if scene.precip.is_some() {
        out.push_str(PRECIP);
    }
    if scene.ridge.is_some() {
        out.push_str(RIDGE);
    }
    if scene.bolt.is_some() {
        out.push_str(BOLT);
    }
    if scene.moon.is_some() {
        out.push_str(MOON);
    }
    if scene.frond.is_some() {
        out.push_str(FROND_HELPERS);
        out.push_str(FROND);
    }
    if scene.surface.is_some() {
        out.push_str(SURFACE_HELPERS);
        out.push_str(SURFACE);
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
            "vec4({}, {}, {}, {})",
            read(target, Channel::Energy),
            read(target, Channel::Glow),
            read(target, Channel::Tint),
            read(target, Channel::Reach)
        )
    };

    // The picture is a function of the sampling coordinate, because the finish
    // may need it more than once: a chromatic split is three slightly different
    // frames read one channel at a time.
    let mut out = String::from("vec3 shade(vec2 px) {\n");
    out.push_str("    float unit = min(ubuf.u_res.x, ubuf.u_res.y);\n");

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
    if scene.caustic.is_some() {
        out.push_str(&format!("    vec4 c_react = {};\n", react(Target::Caustic)));
        canvas = format!("caustic({canvas}, px, unit, c_react)");
    }
    if scene.ocean.is_some() {
        out.push_str(&format!("    vec4 o_react = {};\n", react(Target::Ocean)));
        canvas = format!("ocean({canvas}, px, unit, o_react)");
    }
    if scene.filaments.is_some() {
        out.push_str(&format!(
            "    vec4 f_react = {};\n",
            react(Target::Filaments)
        ));
        canvas = format!("filaments({canvas}, px, unit, f_react)");
    }
    if scene.ripple.is_some() {
        out.push_str(&format!("    vec4 r_react = {};\n", react(Target::Ripple)));
        canvas = format!("ripple({canvas}, px, unit, r_react)");
    }
    if scene.smoke.is_some() {
        out.push_str(&format!("    vec4 m_react = {};\n", react(Target::Smoke)));
        canvas = format!("smoke({canvas}, px, unit, m_react)");
    }
    if scene.crystal.is_some() {
        out.push_str(&format!("    vec4 x_react = {};\n", react(Target::Crystal)));
        canvas = format!("crystal({canvas}, px, unit, x_react)");
    }
    if scene.aurora.is_some() {
        out.push_str(&format!("    vec4 a_react = {};\n", react(Target::Aurora)));
        canvas = format!("aurora({canvas}, px, unit, a_react)");
    }
    if scene.moon.is_some() {
        out.push_str(&format!("    vec4 n_react = {};\n", react(Target::Moon)));
        canvas = format!("moon({canvas}, px, unit, n_react)");
    }
    if scene.surface.is_some() {
        out.push_str(&format!("    vec4 w_react = {};\n", react(Target::Surface)));
        canvas = format!("surface({canvas}, px, unit, w_react)");
    }
    if scene.frond.is_some() {
        out.push_str(&format!("    vec4 d_react = {};\n", react(Target::Frond)));
        canvas = format!("frond({canvas}, px, unit, d_react)");
    }
    if scene.bolt.is_some() {
        out.push_str(&format!("    vec4 b_react = {};\n", react(Target::Bolt)));
        canvas = format!("bolt({canvas}, px, unit, b_react)");
    }
    if scene.ridge.is_some() {
        out.push_str(&format!("    vec4 g_react = {};\n", react(Target::Ridge)));
        canvas = format!("ridge({canvas}, px, unit, g_react)");
    }
    if scene.precip.is_some() {
        out.push_str(&format!("    vec4 p_react = {};\n", react(Target::Precip)));
        canvas = format!("precip({canvas}, px, unit, p_react)");
    }
    if scene.stars.is_some() {
        out.push_str(&format!("    vec4 s_react = {};\n", react(Target::Stars)));
        canvas = format!("stars({canvas}, px, unit, s_react)");
    }

    out.push_str(&format!("    vec3 canvas = {canvas};\n"));
    if scene.family.is_some() {
        out.push_str("    return mix(canvas, ink, cover);\n}\n\n");
    } else {
        out.push_str("    return canvas;\n}\n\n");
    }

    out.push_str("void main() {\n");
    for prefix in follows_then(scene) {
        out.push_str(&format!("    {prefix}_COLOR = paletteAt({prefix}_POS);\n"));
    }
    out.push_str("    vec2 px = vec2(gl_FragCoord.x, ubuf.u_res.y - gl_FragCoord.y);\n");
    // The folds feed every layer the same frame, so the picture repeats as one
    // piece instead of each layer drawing its own copy.
    for modifier in &scene.modifiers {
        let call = match modifier {
            Modifier::Mirror { x, y } => format!(
                "fold_mirror(px, vec2({}, {}))",
                if *x { "1.0" } else { "0.0" },
                if *y { "1.0" } else { "0.0" }
            ),
            Modifier::Tile(count) => format!("fold_tile(px, {count:.6})"),
            Modifier::Kaleidoscope(count) => format!("fold_kaleidoscope(px, {count:.6})"),
            Modifier::Polar => "fold_polar(px)".to_string(),
        };
        out.push_str(&format!("    px = {call};\n"));
    }
    out.push_str(&finish_main(scene));
    out.push_str("    fragColor = vec4(rgb, 1.0) * ubuf.qt_Opacity;\n}\n");
    out
}

/// The last pass over the finished picture. Every term is off unless the scene
/// asks for it, so a scene that never mentions a finish is compiled as before.
fn finish_main(scene: &CheckedScene) -> String {
    let finish = scene.finish;
    let mut out = String::new();
    if finish.aberration > 0.0 {
        // Three frames, one channel each: red where the frame is slightly to the
        // right, blue slightly to the left. The green channel is the real frame.
        out.push_str(&format!(
            "    vec2 split = vec2({:.6}, 0.0) * ubuf.u_res.x * 0.004;\n",
            finish.aberration
        ));
        out.push_str("    vec3 rgb = vec3(\n");
        out.push_str("        shade(px + split).r,\n");
        out.push_str("        shade(px).g,\n");
        out.push_str("        shade(px - split).b\n");
        out.push_str("    );\n");
    } else {
        out.push_str("    vec3 rgb = shade(px);\n");
    }
    if finish.bloom > 0.0 {
        out.push_str(&format!(
            "    float lum = dot(rgb, vec3(0.2126, 0.7152, 0.0722));\n    rgb += rgb * smoothstep(0.45, 1.0, lum) * {:.6};\n",
            finish.bloom
        ));
    }
    if finish.vignette > 0.0 {
        out.push_str(&format!(
            "    vec2 vd = px / ubuf.u_res - 0.5;\n    rgb *= 1.0 - {:.6} * dot(vd, vd) * 2.4;\n",
            finish.vignette
        ));
    }
    if finish.grain > 0.0 {
        out.push_str(&format!(
            "    rgb += (hash21(px + fract(ubuf.u_time) * 91.7) - 0.5) * {:.6};\n",
            finish.grain
        ));
    }
    if finish.dither > 0.0 {
        // A dark sky on 8 bits per channel bands into rings; one screen-space
        // ordered dither breaks the rings into a texture too fine to see.
        out.push_str(&format!(
            "    ivec2 cell = ivec2(mod(floor(px), 4.0));\n    \
             float bayer = BAYER4[cell.y][cell.x];\n    \
             rgb += (bayer - 0.5) * (1.0 / 255.0) * {:.6};\n",
            finish.dither
        ));
    }
    out
}

/// How a layer's colour reaches the shader. A scene whose palette cannot move
/// bakes the colour as a constant; one that follows a value declares where the
/// colour sits and looks it up once per frame, so every layer slides together.
/// The layer colours that are looked up per frame, in declaration order. Empty
/// unless the palette follows a value: without one every colour is a constant.
fn follows_then(scene: &CheckedScene) -> Vec<&'static str> {
    if scene.program.palette_follow.is_none() {
        return Vec::new();
    }
    let mut prefixes = Vec::new();
    let mut add = |prefix: &'static str, ink: &Ink| {
        if ink.pos.is_some() {
            prefixes.push(prefix);
        }
    };
    if let Some(table) = &scene.frond {
        add("FRN", &table.color);
    }
    if let Some(table) = &scene.surface {
        add("SUR", &table.color);
    }
    if let Some(table) = &scene.filaments {
        add("FIL", &table.color);
    }
    if let Some(table) = &scene.ripple {
        add("RIP", &table.color);
    }
    if let Some(table) = &scene.caustic {
        add("CAU", &table.color);
    }
    if let Some(table) = &scene.smoke {
        add("SMO", &table.color);
    }
    if let Some(table) = &scene.crystal {
        add("CRY", &table.color);
    }
    if let Some(table) = &scene.ocean {
        add("OCE", &table.color);
    }
    if let Some(table) = &scene.precip {
        add("PRE", &table.color);
    }
    if let Some(table) = &scene.ridge {
        add("RID", &table.color);
    }
    if let Some(table) = &scene.bolt {
        add("BOL", &table.color);
    }
    if let Some(table) = &scene.aurora {
        add("AUR", &table.color);
    }
    if let Some(table) = &scene.moon {
        add("MOO", &table.color);
    }
    if let Some(table) = &scene.stars {
        add("STAR", &table.color);
    }
    prefixes
}

fn ink_line(prefix: &str, ink: &Ink, follows: bool) -> String {
    match (ink.pos, follows) {
        (Some(pos), true) => {
            format!("const float {prefix}_POS = {pos:.6};\nvec4 {prefix}_COLOR;\n")
        }
        _ => format!("const vec4 {prefix}_COLOR = {};\n", vec4(ink.rgba)),
    }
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

fn palette_function(palette: &[Rgba], follows: bool) -> String {
    let mut out = String::from("vec4 paletteAt(float t) {\n");
    if follows {
        out.push_str("    t = tri(t + ubuf.u_palette - 0.5);\n");
    } else {
        out.push_str("    t = clamp(t, 0.0, 1.0);\n");
    }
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
