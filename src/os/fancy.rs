//! The beautiful look of the map in 3D (chosen by the player): the sun's shadows, soft light in corners, water that moves and
//! reflects, clouds, rain and snow, light that spreads. Its textures and programs are made when it is first drawn and go when it is
//! switched off.

use super::scene::{Day, Making, Object, Prog, SHADE_LIGHT};
use eframe::glow::{self, HasContext as _};
use std::sync::Arc;

/// What is asked of it: the box's light and what closes its cells (a byte a cell, a column's one after another — `h`, `w`, `d`),
/// how much the sky is covered, what falls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beauty {
    pub grey: f32,
    pub rain: f32,
    pub snow: f32,
    pub light: [f32; 3], // the way to what shines on the land: the sun, the moon
    pub shadows: f32,    // how strong its shadows are
    pub clouds: f32,     // their height in the view's blocks
    pub under: f32,      // how much under the land the eye is (0..1): no weather there
    pub sky: bool,       // a world with a sky
    pub drift: [f32; 2], // the view's corner in the world (x, z): clouds and waves stay where they are in the world
    pub dives: bool,     // the eye is under water
    pub wet: f32,        // how wet the land is of the rain
}

/// The shadow map's side, and the map's of what is open to the sky.
const SHADOW: i32 = 2048;
const ROOF: i32 = 1024;

/// Added to a face's vertex shader (`scene::SHADE_FACES`, where `FANCY` is defined): its place, its side, its light.
pub(super) const DEFINE: &str = "#define FANCY\n";

/// What light does, with shadows: shared by blocks and what is not blocks.
pub(super) const SHADE_SHADOW: &str = r#"uniform highp sampler2DShadow u_shadow;
uniform mat4 u_light;
uniform vec4 u_sun;
uniform vec3 u_size;
uniform vec3 u_ambient;
float noise(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))); }
// How much of the sun a place has: 1 all. Outside the box nothing is known to shade it.
float lit_by_sun(vec3 p, vec3 n) {
    vec4 q = u_light * vec4(p + n * 0.07, 1.0);
    vec3 s = q.xyz * 0.5 + 0.5;
    if (s.x < 0.002 || s.x > 0.998 || s.y < 0.002 || s.y > 0.998 || s.z > 1.0) return 1.0;
    float a = noise(gl_FragCoord.xy) * 6.2832;
    mat2 r = mat2(cos(a), sin(a), -sin(a), cos(a)) * (1.35 / float(textureSize(u_shadow, 0).x));
    float z = s.z - 0.0006;
    float v = texture(u_shadow, vec3(s.xy, z));
    v += texture(u_shadow, vec3(s.xy + r * vec2(0.9, 0.2), z));
    v += texture(u_shadow, vec3(s.xy + r * vec2(-0.4, 0.8), z));
    v += texture(u_shadow, vec3(s.xy + r * vec2(-0.7, -0.6), z));
    v += texture(u_shadow, vec3(s.xy + r * vec2(0.4, -0.9), z));
    return v / 5.0;
}
// The light of a place by the sky's and blocks' light there, how open it is round it, and the sun.
vec3 shone(float sky, float block, float open, float sun) {
    float s = pow(sky, 1.3) * u_day.w;
    float b = pow(block, 1.4);
    vec3 from_sky = s * (u_ambient * 0.46 + u_day.rgb * 0.12);
    vec3 from_sun = u_day.rgb * (u_day.w * 0.66 * sun * smoothstep(0.15, 0.75, sky));
    vec3 from_blocks = b * vec3(1.06, 0.80, 0.52) * (1.0 - 0.45 * min(s, 1.0));
    vec3 least = vec3(u_least) * vec3(0.34, 0.36, 0.42);
    return (least + from_sky + from_blocks) * open + from_sun * (0.4 + 0.6 * open);
}
"#;

/// The fragment shader of the land.
const SHADE_LAND: &str = r#"uniform sampler2DArray u_pictures;
uniform highp usampler3D u_cells;
uniform sampler2D u_scene;
uniform highp sampler2D u_depth;
uniform highp sampler2DShadow u_roof;
uniform mat4 u_above;
uniform mat4 u_matrix;
uniform vec4 u_weather;
uniform vec3 u_eye;
uniform float u_cut;
uniform float u_top;
uniform vec3 u_back;
uniform vec3 u_skies;
uniform vec4 u_hole;
uniform vec3 u_lo;
uniform vec3 u_hi;
uniform vec2 u_wind;
uniform vec2 u_drift;
uniform vec2 u_wet;
in vec4 v_color;
in vec3 v_uv;
in float v_far;
in float v_high;
in vec2 v_at;
in vec3 v_pos;
flat in ivec2 v_side;
in vec2 v_light;
out vec4 f_color;
const vec3 N[8] = vec3[8](vec3(0,1,0), vec3(0,-1,0), vec3(1,0,0), vec3(-1,0,0), vec3(0,0,1), vec3(0,0,-1), vec3(0,1,0), vec3(0,1,0));
// What the side's own shade took of its colour (world/solid.rs LIGHT), half given back: the sun shades it here.
const float BACK[8] = float[8](1.0, 1.25, 1.22, 1.22, 1.12, 1.12, 1.05, 1.05);
uvec4 cell(ivec3 c) { return texelFetch(u_cells, c.yxz, 0); }
// Light and how open it is, smooth over the face: of the nine cells before it.
vec3 smooth_light(vec3 p, vec3 n) {
    vec3 s = p + n * 0.5;
    ivec3 c = ivec3(floor(s));
    ivec3 a = abs(n.y) > 0.5 ? ivec3(1, 0, 0) : abs(n.x) > 0.5 ? ivec3(0, 0, 1) : ivec3(1, 0, 0);
    ivec3 b = abs(n.y) > 0.5 ? ivec3(0, 0, 1) : ivec3(0, 1, 0);
    vec2 f = vec2(dot(fract(s), vec3(a)), dot(fract(s), vec3(b)));
    ivec3 top = ivec3(u_size) - 1;
    vec3 sum = vec3(0.0);
    for (int i = -1; i <= 1; i++) {
        float wi = i < 0 ? 0.5 * (1.0 - f.x) : i == 0 ? 0.5 : 0.5 * f.x;
        for (int j = -1; j <= 1; j++) {
            float w = wi * (j < 0 ? 0.5 * (1.0 - f.y) : j == 0 ? 0.5 : 0.5 * f.y);
            ivec3 q = clamp(c + a * i + b * j, ivec3(0), top);
            uint v = cell(q).r;
            if ((v & 64u) == 0u) sum += w * vec3(float((v >> 3) & 7u), float(v & 7u), 1.0);
        }
    }
    if (sum.z < 0.01) return vec3(v_light, 1.0);
    return vec3(sum.xy / sum.z / 7.0, sum.z);
}
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float soft(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
// How the water leans at a place: waves of all sizes and ways over one another, each led a little by those before it, so that no
// pattern is seen in them. Those smaller than a pixel (`foot`: its size in blocks) are not drawn: `rough` grows by them.
vec2 waves(vec2 p, float t, float foot, out float rough) {
    float dir = 0.6;
    float freq = 0.42;
    float weight = 1.0;
    float all = 0.0;
    vec2 sum = vec2(0.0);
    rough = 0.0;
    for (int i = 0; i < 10; i++) {
        float k = exp(-0.6 * freq * freq * foot * foot);
        if (k > 0.02) {
            vec2 d = vec2(cos(dir), sin(dir));
            float x = dot(d, p) * freq + t * 1.35 * sqrt(freq) + dir * 3.7;
            float w = exp(sin(x) - 1.0) * cos(x);
            sum += d * (w * freq * weight * k);
            p -= d * (w * weight * 0.55);
        }
        rough += (1.0 - k * k) * 0.13 * freq * freq * weight * weight;
        all += weight;
        dir += 2.399963;
        weight *= 0.80;
        freq *= 1.33;
    }
    rough = sqrt(rough) / all;
    return sum / all;
}
// Rings of raindrops: how they lean the water.
vec2 rings(vec2 p, float t) {
    vec2 drop = fract(p * 1.7) - 0.5;
    float ring = sin((length(drop) * 26.0) - t * 11.0 + hash(floor(p * 1.7)) * 40.0) * exp(-length(drop) * 5.0);
    return drop * ring;
}
vec3 sky_of(vec3 way) { return mix(u_back, u_skies, smoothstep(0.0, 0.45, way.y)); }
// How deep the water is under its surface here, straight down: to the land behind it on the screen. Past the box's side nothing
// of its bottom is known: as deep as can be.
float depth_under(vec3 view, float dist, ivec2 px) {
    float d = texelFetch(u_depth, px, 0).r;
    if (sky_depth(d)) return 99.0;
    vec4 from = u_matrix * vec4(u_eye, 1.0);
    vec4 by = u_matrix * vec4(view, 0.0);
    float z = ndc_depth(d);
    float t = (from.z - z * from.w) / (z * by.w - by.z);
    vec2 at = u_eye.xz + view.xz * t;
    if (any(lessThan(at, vec2(-0.1))) || any(greaterThan(at, u_size.xz + 0.1))) return 99.0;
    return max(t - dist, 0.0) * max(abs(view.y), 0.06);
}
// The sun's light on the bottom, moving: where the waves gather it.
float gathered(vec2 p, float t) {
    float a = soft(p * 0.9 + vec2(t * 0.35, -t * 0.22));
    float b = soft(p * 1.25 - vec2(t * 0.28, t * 0.31) + 11.0);
    float v = 1.0 - abs(a - b) * 2.6;
    return pow(max(v, 0.0), 5.0);
}
// What is seen in the water: the land on the screen, where the way back from it meets some; the sky.
vec3 mirrored(vec3 p, vec3 way, vec3 sky) {
    float step = 0.6;
    vec3 at = p + way * 0.4;
    float dither = noise(gl_FragCoord.xy);
    at += way * step * dither;
    for (int k = 0; k < 22; k++) {
        vec4 q = u_matrix * vec4(at, 1.0);
        if (q.w <= 0.1) break;
        vec3 s = q.xyz / q.w * 0.5 + 0.5;
        if (REVERSED) s.z = q.z / q.w;
        if (s.x < 0.0 || s.x > 1.0 || s.y < 0.0 || s.y > 1.0) break;
        // How much nearer the land there is than this point of the way.
        float d = textureLod(u_depth, s.xy, 0.0).r;
        float before = REVERSED ? d - s.z : s.z - d;
        if (before > 0.0) {
            // Not what is far before it.
            if (before < 0.0025 * max(1.0, 40.0 / q.w)) {
                vec2 e = smoothstep(vec2(0.0), vec2(0.09), min(s.xy, 1.0 - s.xy));
                return mix(sky, textureLod(u_scene, s.xy, 0.0).rgb, e.x * e.y * (1.0 - float(k) / 26.0));
            }
        }
        at += way * step;
        step *= 1.22;
    }
    return sky;
}
void main() {
    if (v_at.x > u_hole.x && v_at.x < u_hole.z && v_at.y > u_hole.y && v_at.y < u_hole.w) discard;
    vec3 q = vec3(v_at.x, v_high, v_at.y);
    if (all(greaterThan(q, u_lo)) && all(lessThan(q, u_hi))) discard; // the frame of «Изучить» (scene.rs)
    float num = floor(v_uv.z + 0.5);
    vec2 cell_at = vec2(mod(num, 16.0), mod(floor(num / 16.0), 16.0));
    vec2 uv = (cell_at + clamp(fract(v_uv.xy), 0.0001, 0.9999)) / 16.0;
    vec4 t = textureGrad(u_pictures, vec3(uv, floor(num / 256.0)), dFdx(v_uv.xy) / 16.0, dFdy(v_uv.xy) / 16.0);
    if (t.a < u_cut || v_high > u_top) discard;
    bool leaves = v_color.a > 0.990 && v_color.a < 0.994;
    bool sheer = v_color.a > 0.994 && v_color.a < 0.998;
    float a = sheer ? t.a : leaves ? 1.0 : v_color.a;
    bool water = v_color.a < 0.985;
    bool whole = water && v_color.a > 0.975; // the far land's: nothing is seen through it
    int side = v_side.x;
    bool flat_face = side < 6 && v_side.y == 0;
    vec3 n = N[side];
    bool inside = all(greaterThan(v_pos, vec3(0.0))) && all(lessThan(v_pos, u_size)) && u_hole.x > u_hole.z;
    vec3 l = inside && flat_face && !leaves ? smooth_light(v_pos, n) : vec3(v_light, 1.0);
    float open = mix(0.42, 1.0, l.z);
    float ndl = side > 5 ? 0.72 : leaves ? 0.35 + 0.5 * max(dot(n, u_sun.xyz), 0.0) : flat_face ? max(dot(n, u_sun.xyz), 0.0) : 0.45 + 0.4 * max(dot(n, u_sun.xyz), 0.0);
    float sun = ndl * u_sun.w;
    if (sun > 0.0 && l.x > 0.1) sun *= lit_by_sun(v_pos, n);
    vec3 albedo = t.rgb * v_color.rgb * BACK[side];
    float dist = distance(v_pos, u_eye);
    vec3 view = (v_pos - u_eye) / max(dist, 1e-3);
    vec3 c;
    if (water) {
        vec2 wp = v_pos.xz + u_drift;
        float time = u_wind.x;
        vec3 wn = n;
        float rough = 0.0;
        // Its picture is a picture of pixels: a little of it, less and less far off.
        vec3 plain = textureLod(u_pictures, vec3((cell_at + 0.5) / 16.0, floor(num / 256.0)), 4.0).rgb;
        albedo *= mix(plain, t.rgb, 0.4 / (1.0 + dist * 0.02)) / max(t.rgb, vec3(0.02));
        if (side == 0) {
            float strong = 0.85 + 0.45 * u_weather.x;
            vec2 lean = waves(wp, time, max(length(dFdx(wp)), length(dFdy(wp))), rough) * strong;
            rough *= strong;
            if (u_wet.x > 0.0 && dist < 60.0) lean += rings(wp, time) * 0.35 * u_wet.x * (1.0 - dist / 60.0);
            wn = normalize(vec3(-lean.x, 1.0, -lean.y));
            if (view.y > 0.0) wn = -wn;
        }
        if (u_wet.y > 0.5 && side == 0) {
            // From under it: the sky through a round window over one's head, the deep mirrored past it.
            vec3 out_way = refract(view, wn, 1.33);
            float window = dot(out_way, out_way) > 0.01 ? 1.0 - pow(1.0 - max(dot(view, -wn), 0.0), 4.0) : 0.0;
            vec3 above = mix(vec3(0.62, 0.78, 0.95), vec3(1.0), 0.25) * u_day.rgb * (0.15 + 0.85 * u_day.w);
            above += u_day.rgb * pow(max(dot(normalize(out_way + 1e-4), u_sun.xyz), 0.0), 120.0) * 1.6 * u_sun.w;
            c = mix(u_back * 1.3, above, window * 0.8 * smoothstep(0.1, 0.7, l.x));
            f_color = vec4(mix(c, u_back, 1.0 - exp(-dist * 0.028)), mix(0.96, 0.82, window));
            return;
        }
        vec3 back = reflect(view, wn);
        bool top = side == 0 && view.y < 0.0;
        if (top) back.y = abs(back.y);
        // What is mirrored of rough water, seen flat, is less than of a still one (after Bruneton's mean of it).
        float still = 0.07 + rough;
        float face = max(dot(-view, top ? normalize(mix(n, wn, 0.65)) : wn), 0.0);
        float fres = top ? 0.02 + 0.98 * pow(1.0 - face, 5.0 * exp(-2.69 * still)) / (1.0 + 22.7 * pow(still, 1.5)) : 0.03 + 0.97 * pow(1.0 - face, 5.0);
        if (whole && side > 0) fres = max(fres, 0.32); // a step between two tiles of it: no dark line across the sea
        vec3 sky = sky_of(normalize(back + vec3(0.0, still, 0.0))) * smoothstep(0.1, 0.7, l.x);
        vec3 seen = top && !whole && fres > 0.045 ? mirrored(v_pos, normalize(back + vec3(0.0, 0.02, 0.0)), sky) : sky;
        vec3 wavers = vec3(0.0);
        if (top && !whole) {
            // Deeper water is darker and hides its bottom, smoothly: the faces themselves have it in steps (world/solid.rs).
            ivec2 px = ivec2(gl_FragCoord.xy);
            float deep = depth_under(view, dist, px);
            float had = clamp((v_color.a * 255.0 - 150.0) / 8.0, 0.0, 12.0);
            albedo *= (1.0 - 0.48 * smoothstep(0.0, 13.0, deep)) / (1.0 - 0.04 * had);
            a = mix(0.28, 0.97, 1.0 - exp(-deep * 0.24));
            // What is under it wavers with the waves: blended with what is there, it comes out as what is beside.
            vec2 size = vec2(textureSize(u_scene, 0));
            vec2 at = (gl_FragCoord.xy + wn.xz * min(deep, 3.0) * 0.30 * size.y / max(dist, 1.5)) / size;
            float there = textureLod(u_depth, at, 0.0).r;
            if (all(greaterThan(at, vec2(0.0))) && all(lessThan(at, vec2(1.0))) && (REVERSED ? there < gl_FragCoord.z : there > gl_FragCoord.z)) {
                wavers = (textureLod(u_scene, at, 0.0).rgb - texelFetch(u_scene, px, 0).rgb) * (1.0 - a) / a;
            }
        }
        vec3 body = albedo * shone(l.x, l.y, 1.0, sun * 0.8) * 0.92 + wavers;
        c = mix(body, seen, fres * 0.9);
        // The sun's and the moon's glitter: wider where the waves are too small to be seen.
        float wide = 1.0 + rough * 40.0;
        float g = max(dot(back, u_sun.xyz), 0.0);
        float glint = pow(g, 380.0 / wide) * 2.2 / wide + pow(g, 60.0) * 0.14;
        c += u_day.rgb * glint * u_sun.w * sun / max(ndl * u_sun.w, 1e-3) * (0.25 + 0.75 * u_day.w);
        a = whole ? 1.0 : mix(clamp(a, 0.0, 1.0), 1.0, fres);
    } else {
        // Wet by the rain where it is open above.
        float wet = 0.0;
        if (u_wet.x > 0.0 && n.y > 0.5 && inside) {
            vec4 q = u_above * vec4(v_pos + vec3(0.0, 0.3, 0.0), 1.0);
            wet = u_wet.x * texture(u_roof, q.xyz * 0.5 + 0.5);
            albedo *= 1.0 - 0.28 * wet;
        }
        c = albedo * shone(l.x, l.y, open, sun);
        if (u_wet.y > 0.5 && l.x > 0.1) c += albedo * u_day.rgb * gathered(v_pos.xz + u_drift + v_pos.y * 0.4, u_wind.x) * (0.35 + 0.65 * max(n.y, 0.0)) * 0.85 * u_day.w * smoothstep(0.1, 0.8, l.x);
        if (wet > 0.0 && flat_face) {
            vec2 wp = v_pos.xz + u_drift;
            float pool = smoothstep(0.50, 0.72, soft(wp * 0.35));
            vec2 lean = rings(wp, u_wind.x) * 0.5;
            vec3 wn = normalize(vec3(lean.x, 1.0, lean.y));
            float fres = 0.04 + 0.96 * pow(1.0 - max(dot(-view, wn), 0.0), 5.0);
            c = mix(c, sky_of(reflect(view, wn)), clamp(fres * wet * (0.35 + 0.65 * pool), 0.0, 0.9));
        }
        // Light goes through leaves and grass held against the sun.
        if (leaves || side > 5) c += albedo * u_day.rgb * u_day.w * sun * pow(max(dot(view, u_sun.xyz), 0.0), 4.0) * 0.7;
    }
    if (u_wet.y > 0.5) {
        // Under water colours go with the way: red first.
        c *= exp(-dist * vec3(0.075, 0.026, 0.016));
        f_color = vec4(mix(c, u_back, 1.0 - exp(-dist * 0.030)), a);
        return;
    }
    // The air: a little haze over the land, the sun's on its side.
    float air = 1.0 - exp(-dist / (u_weather.x > 0.0 ? mix(1500.0, 420.0, u_weather.x) : 1500.0));
    vec3 haze = u_back + u_day.rgb * 0.10 * pow(max(dot(view, u_sun.xyz), 0.0), 5.0) * u_sun.w;
    c = mix(c, haze, air * 0.62);
    f_color = vec4(mix(c, u_back, smoothstep(0.55, 1.0, v_far)), a);
}
"#;

/// The fragment shader of what is not blocks.
pub(super) const SHADE_MOBS: &str = r#"uniform sampler2D u_pictures;
uniform float u_top;
uniform vec3 u_back;
uniform vec3 u_eye;
uniform vec4 u_weather;
uniform vec4 u_dive;
in vec4 v_color;
in vec2 v_uv;
in float v_far;
in float v_high;
in vec3 v_pos;
in vec3 v_normal;
in vec3 v_light;
out vec4 f_color;
void main() {
    vec4 t = texture(u_pictures, v_uv);
    if (t.a < 0.1 || v_high > u_top) discard;
    if (t.a * v_color.a < 0.9 && mod(floor(gl_FragCoord.x) + floor(gl_FragCoord.y), 2.0) < 0.5) discard;
    vec3 n = normalize(v_normal);
    vec3 albedo = t.rgb * v_color.rgb;
    float ndl = max(dot(n, u_sun.xyz), 0.0);
    float sun = ndl * u_sun.w;
    if (sun > 0.0) sun *= lit_by_sun(v_pos, n);
    float round = 0.72 + 0.28 * n.y;
    vec3 c = v_light.z > 0.5 ? albedo * 1.15 : albedo * shone(v_light.x, v_light.y, round, sun);
    float dist = distance(v_pos, u_eye);
    float air = 1.0 - exp(-dist / mix(1500.0, 420.0, u_weather.x));
    c = mix(c, u_back, air * 0.62);
    if (u_dive.x > 0.5) c = mix(c * exp(-dist * vec3(0.075, 0.026, 0.016)), u_back, 1.0 - exp(-dist * 0.030));
    f_color = vec4(mix(c, u_back, smoothstep(0.55, 1.0, v_far)), 1.0);
}
"#;

/// The whole view at the end: clouds, what falls, light that spreads, the colours.
const SHADE_WHOLE: [&str; 2] = [
    r#"out vec2 v_uv;
void main() {
    vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    v_uv = p;
    gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
"#,
    r#"uniform sampler2D u_scene;
uniform highp sampler2D u_depth;
uniform highp sampler2DShadow u_roof;
uniform mat4 u_above;
uniform mat4 u_inverse;
uniform vec3 u_eye;
uniform vec4 u_sun;
uniform vec4 u_sun_at;
uniform vec4 u_weather;
uniform vec4 u_day;
uniform vec3 u_back;
uniform vec4 u_clouds;
uniform vec2 u_drift;
uniform float u_time;
uniform vec2 u_view;
in vec2 v_uv;
out vec4 f_color;
float noise(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))); }
float hash(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
float soft(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
// How much of a cloud is over a cell of the sky: 12 x 12 blocks, as the game's; its edges come and go softly.
float cloud(vec2 c) {
    float v = soft(c * 0.11) * 0.6 + soft(c * 0.27 + 17.0) * 0.4;
    return smoothstep(0.0, 0.02, v - u_clouds.y);
}
vec3 place(vec2 uv, float d) {
    vec4 p = u_inverse * vec4(uv * 2.0 - 1.0, ndc_depth(d), 1.0);
    return p.xyz / p.w;
}
void main() {
    vec2 at_uv = v_uv;
    // Under water all sways a little.
    if (u_weather.w > 0.5) at_uv += vec2(sin(v_uv.y * 22.0 + u_time * 1.6), cos(v_uv.x * 18.0 + u_time * 1.3)) * 0.0016;
    vec3 c = textureLod(u_scene, at_uv, 0.0).rgb;
    float d = texture(u_depth, v_uv).r;
    vec3 p = place(v_uv, d);
    vec3 far_at = place(v_uv, REVERSED ? 1e-4 : 0.9999);
    vec3 way = normalize(far_at - u_eye);
    float dist = sky_depth(d) ? 1e9 : distance(p, u_eye);
    // Clouds: the layer between two heights, cell by cell along the way.
    if (u_clouds.z > 0.0) {
        float low = u_clouds.x;
        float high = low + 4.0;
        float a = (low - u_eye.y) / way.y;
        float b = (high - u_eye.y) / way.y;
        float from = max(min(a, b), 0.0);
        float to = min(max(a, b), min(dist, 2600.0));
        if (abs(way.y) > 1e-4 && from < to) {
            vec2 off = u_drift + vec2(u_time * 0.6, 0.0);
            vec2 q = (u_eye.xz + way.xz * from + off) / 12.0;
            vec2 cell = floor(q);
            vec2 dir = sign(way.xz);
            vec2 inv = 12.0 / max(abs(way.xz), vec2(1e-5));
            vec2 next = (dir * (cell - q) + dir * 0.5 + 0.5) * inv;
            float t = from;
            float hit = 0.0;
            int face = 2;
            for (int k = 0; k < 40; k++) {
                hit = cloud(cell);
                if (hit > 0.05) break;
                if (next.x < next.y) {
                    t = from + next.x;
                    next.x += inv.x;
                    cell.x += dir.x;
                    face = 0;
                } else {
                    t = from + next.y;
                    next.y += inv.y;
                    cell.y += dir.y;
                    face = 1;
                }
                if (t > to) break;
            }
            if (hit > 0.05 && t <= to) {
                float shade = face == 0 ? 0.90 : face == 1 ? 0.84 : way.y > 0.0 ? 0.74 : 1.0;
                vec3 lit = mix(u_back, u_day.rgb, 0.72) * (0.16 + 0.90 * u_day.w) * shade;
                lit += u_day.rgb * 0.30 * pow(max(dot(way, u_sun.xyz), 0.0), 6.0) * u_sun.w;
                lit = mix(lit, vec3(dot(lit, vec3(0.33))) * 0.62, u_weather.x);
                float k = u_clouds.z * hit * 0.86 * (1.0 - smoothstep(700.0, 2300.0, t));
                c = mix(c, lit, k);
            }
        }
    }
    // Rays of the sun between the leaves and hills.
    if (u_sun_at.w > 0.0) {
        vec2 to = (u_sun_at.xy - v_uv) / 18.0;
        vec2 at = v_uv + to * noise(gl_FragCoord.xy);
        float sum = 0.0;
        for (int k = 0; k < 18; k++) {
            if (at.x > 0.0 && at.x < 1.0 && at.y > 0.0 && at.y < 1.0) sum += sky_depth(textureLod(u_depth, at, 0.0).r) ? 1.0 : 0.0;
            at += to;
        }
        float near = 1.0 - smoothstep(0.0, 0.85, length((u_sun_at.xy - v_uv) * vec2(u_view.x / u_view.y, 1.0)));
        c += u_day.rgb * vec3(1.0, 0.86, 0.66) * (sum / 18.0) * near * near * 0.30 * u_sun_at.w;
    }
    // Light that spreads from what is bright.
    vec3 glow = vec3(0.0);
    for (int k = 2; k < 6; k++) {
        vec3 g = textureLod(u_scene, v_uv, float(k)).rgb;
        glow += max(g - vec3(0.86), vec3(0.0)) * (k < 4 ? 0.22 : 0.30);
    }
    c += glow * 0.8;
    // What falls: a few layers before the eye, where it is open above.
    if (u_weather.y + u_weather.z > 0.0) {
        for (int k = 0; k < 4; k++) {
            float r = 2.2 + float(k) * float(k) * 3.4;
            float hd = length(way.xz);
            float t = r / max(hd, 0.18);
            if (t > dist) continue;
            vec3 at = u_eye + way * t;
            vec4 q = u_above * vec4(at, 1.0);
            vec3 s = q.xyz * 0.5 + 0.5;
            bool known = s.x > 0.0 && s.x < 1.0 && s.y > 0.0 && s.y < 1.0;
            float open = known ? texture(u_roof, s) : 1.0;
            if (open < 0.1) continue;
            float turn = atan(way.z, way.x);
            float density = 26.0 + float(k) * 13.0;
            if (u_weather.y > 0.0) {
                vec2 g = vec2(turn * density + at.y * 0.035, at.y * 0.16 + u_time * 2.6 + float(k) * 3.7);
                float col = floor(g.x);
                g.y += hash(vec2(col, float(k))) * 13.0;
                float row = floor(g.y);
                float on = step(1.0 - 0.30 * u_weather.y, hash(vec2(col, row + float(k) * 91.0)));
                float x = abs(fract(g.x) - 0.5);
                float y = fract(g.y);
                float streak = on * smoothstep(0.075, 0.0, x) * smoothstep(0.0, 0.2, y) * smoothstep(1.0, 0.75, y);
                c = mix(c, mix(u_back, vec3(0.75, 0.82, 0.95), 0.5), streak * 0.34 * open);
            }
            if (u_weather.z > 0.0) {
                vec2 g = vec2(turn * density * 0.55, at.y * 0.8 + u_time * 0.9 + float(k) * 5.1);
                g.x += sin(u_time * 0.6 + floor(g.y) + float(k)) * 0.25;
                vec2 i = floor(g);
                float h = hash(i + float(k) * 37.0);
                vec2 o = vec2(hash(i + 3.1), hash(i + 7.7)) * 0.6 + 0.2;
                // As wide as tall, in blocks: a cell of the layer is so wide around the eye.
                vec2 e = (fract(g) - o) * vec2(r / (density * 0.55), 1.25);
                float flake = step(1.0 - 0.5 * u_weather.z, h) * smoothstep(0.055, 0.02, length(e) * (k == 0 ? 1.9 : 1.0));
                c = mix(c, vec3(0.95, 0.97, 1.0) * (0.3 + 0.7 * u_day.w), flake * 0.85 * open);
            }
        }
    }
    // The colours: bright ones gently held, a little deeper.
    c = c * (1.0 + 0.06 * c) / (1.0 + 0.14 * c * c);
    float l = dot(c, vec3(0.30, 0.59, 0.11));
    c = mix(vec3(l), c, 1.10);
    c = clamp(c, 0.0, 1.0);
    c = mix(c, c * c * (3.0 - 2.0 * c), 0.22);
    c *= 1.0 - 0.16 * smoothstep(0.45, 0.95, length(v_uv - 0.5));
    c += (noise(gl_FragCoord.xy) - 0.5) / 255.0;
    f_color = vec4(c, 1.0);
}
"#,
];

/// The beautiful look's shaders' first lines: the version, and how the scene's depth is kept (`REVERSED`:
/// `scene::depth_reversed`).
pub(super) fn head(gl: &glow::Context) -> String {
    let v = eframe::egui_glow::ShaderVersion::get(gl);
    let precision = if v.is_embedded() { "precision highp float;\nprecision highp int;\nprecision mediump sampler2DArray;\nprecision highp isampler2D;\nprecision highp usampler3D;\nprecision highp sampler2DShadow;\n" } else { "" };
    format!("{}{precision}const bool REVERSED = {};\n{DEPTH}", v.version_declaration(), super::scene::depth_reversed())
}

/// The scene's depth (`u_depth`) as the view's matrix has it: from −1 to 1, or reversed from 0 to 1 — the near plane at
/// 1, falling to 0 at no end — and whether a pixel is the sky's (nothing drawn there).
const DEPTH: &str = r#"float ndc_depth(float d) { return REVERSED ? d : d * 2.0 - 1.0; }
bool sky_depth(float d) { return REVERSED ? d <= 0.0 : d >= 1.0; }
"#;

/// A picture drawn into: its framebuffer, its colours and depth as textures.
struct Target {
    fbo: glow::Framebuffer,
    color: glow::Texture,
    depth: glow::Texture,
    size: [i32; 2],
}

/// A depth map: what is nearest to a light.
struct Map {
    fbo: glow::Framebuffer,
    depth: glow::Texture,
    side: i32,
}

/// What a depth map was drawn for: the light's way, the height cut, whether what is deep is there.
type DrawnFor = ([f32; 3], Option<f32>, bool);

/// All of it on the card.
pub struct Fancy {
    gl: Arc<glow::Context>,
    pub(super) faces: Prog,
    whole: Prog,
    vao: glow::VertexArray,
    cells: Option<glow::Texture>,
    shadow: Map,
    roof: Map,
    target: Option<[Target; 2]>, // what is drawn, and its copy for what the water shows
    drawn: [Option<DrawnFor>; 2],
    pub(super) light: [f32; 16],
    pub(super) above: [f32; 16],
    pub(super) size: [f32; 3],
}

const UNIFORMS: [&str; 36] = [
    "u_matrix", "u_cut", "u_pictures", "u_quads", "u_scale", "u_shift", "u_target", "u_reach", "u_back", "u_top", "u_hole", "u_day", "u_least", "u_wind", "u_shadow", "u_light", "u_sun", "u_size", "u_ambient", "u_cells", "u_scene", "u_depth", "u_roof", "u_above",
    "u_weather", "u_eye", "u_skies", "u_drift", "u_wet", "u_inverse", "u_sun_at", "u_clouds", "u_time", "u_view", "u_lo", "u_hi",
];

impl Fancy {
    /// The programs and the maps; `cells` a byte each, `size` of the box (east, up, south). None where the card cannot.
    pub fn new(gl: &Arc<glow::Context>, vertex: &str, inputs: &[&str], cells: &[u8], size: [u32; 3]) -> Option<Fancy> {
        let head = head(gl);
        // SAFETY: on the window's thread with its context current (egui's paint callback); every object made is kept here, and
        // deleted on drop, or deleted before returning.
        unsafe {
            let mut m = Making::new(gl);
            let faces = m.program(&format!("{head}{DEFINE}{SHADE_LIGHT}{vertex}"), &format!("{head}{SHADE_LIGHT}{SHADE_SHADOW}{SHADE_LAND}"), inputs)?;
            let whole = m.program(&format!("{head}{}", SHADE_WHOLE[0]), &format!("{head}{}", SHADE_WHOLE[1]), &[])?;
            let shadow = Map::new(gl, SHADOW)?;
            m.made.extend([Object::Frame(shadow.fbo), Object::Texture(shadow.depth)]);
            let roof = Map::new(gl, ROOF)?;
            m.made.extend([Object::Frame(roof.fbo), Object::Texture(roof.depth)]);
            let vao = m.array()?;
            m.keep();
            let (faces, whole) = (Prog::new(gl, faces, &UNIFORMS), Prog::new(gl, whole, &UNIFORMS));
            let cells = cells_texture(gl, cells, size);
            Some(Fancy { gl: gl.clone(), faces, whole, vao, cells, shadow, roof, target: None, drawn: [None; 2], light: [0.0; 16], above: [0.0; 16], size: size.map(|v| v as f32) })
        }
    }

    /// The next square's cells (as `new` takes them) in place of these: the rest stays, the maps are drawn anew.
    pub(super) fn set_cells(&mut self, cells: &[u8], size: [u32; 3]) {
        // SAFETY: as `new`; the old texture is this one's own, the shaders see the new one from the next frame.
        unsafe {
            if let Some(t) = self.cells.take() {
                self.gl.delete_texture(t);
            }
            self.cells = cells_texture(&self.gl, cells, size);
        }
        self.size = size.map(|v| v as f32);
        self.redraw();
    }

    /// The box whose cells' light is known: none where they could not be put on the card.
    pub(super) fn known(&self) -> [f32; 3] {
        if self.cells.is_some() { self.size } else { [0.0; 3] }
    }

    /// The picture to draw in, `w` by `h`.
    pub(super) fn target(&mut self, w: i32, h: i32) -> Option<glow::Framebuffer> {
        if self.target.as_ref().is_some_and(|t| t[0].size != [w, h]) {
            self.drop_targets();
        }
        if self.target.is_none() {
            let a = Target::new(&self.gl, w, h, true)?;
            let Some(b) = Target::new(&self.gl, w, h, false) else {
                a.delete(&self.gl);
                return None;
            };
            self.target = Some([a, b]);
        }
        self.target.as_ref().map(|t| t[0].fbo)
    }

    /// The maps are drawn anew when what they are of changed: each map's framebuffer, matrix and side, by `draw`.
    pub(super) fn maps(&mut self, light: [f32; 3], top: Option<f32>, deep: bool, mut draw: impl FnMut(&[f32; 16])) {
        let near = |a: [f32; 3], b: [f32; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 0.0015);
        let gl = self.gl.clone();
        for (n, way) in [light, [0.0, 1.0, 0.001]].into_iter().enumerate() {
            if self.drawn[n].is_some_and(|(l, t, d)| near(l, way) && t == top && d == deep) {
                continue;
            }
            self.drawn[n] = Some((way, top, deep));
            let m = from_light(way, self.size);
            let map = if n == 0 {
                self.light = m;
                &self.shadow
            } else {
                self.above = m;
                &self.roof
            };
            // SAFETY: as `new`; the caller sets the framebuffer it draws in next.
            unsafe {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(map.fbo));
                gl.viewport(0, 0, map.side, map.side);
                gl.disable(glow::SCISSOR_TEST);
                gl.depth_mask(true);
                gl.enable(glow::DEPTH_TEST);
                gl.clear(glow::DEPTH_BUFFER_BIT);
            }
            draw(&m);
        }
    }

    /// Its shadows are drawn again in the next frame: what is shown changed.
    pub(super) fn redraw(&mut self) {
        self.drawn = [None, None];
    }

    /// Its textures where the shaders look for them.
    pub(super) fn bind(&self, p: &Prog) {
        let gl = &self.gl;
        // SAFETY: as `new`.
        unsafe {
            for (unit, name, kind, t) in [(3, "u_cells", glow::TEXTURE_3D, self.cells), (4, "u_shadow", glow::TEXTURE_2D, Some(self.shadow.depth)), (5, "u_roof", glow::TEXTURE_2D, Some(self.roof.depth)), (6, "u_scene", glow::TEXTURE_2D, self.target.as_ref().map(|t| t[1].color)), (7, "u_depth", glow::TEXTURE_2D, self.target.as_ref().map(|t| t[1].depth))] {
                gl.active_texture(glow::TEXTURE0 + unit);
                gl.bind_texture(kind, t);
                gl.uniform_1_i32(p.at(name), unit as i32);
            }
            gl.active_texture(glow::TEXTURE0);
        }
    }

    pub(super) fn unbind(&self) {
        // SAFETY: as `new`.
        unsafe {
            for unit in 3..8 {
                self.gl.active_texture(glow::TEXTURE0 + unit);
                self.gl.bind_texture(glow::TEXTURE_2D, None);
                self.gl.bind_texture(glow::TEXTURE_3D, None);
            }
            self.gl.active_texture(glow::TEXTURE0);
        }
    }

    /// What was drawn so far, for what the water shows.
    pub(super) fn copy(&self) {
        let Some([a, b]) = &self.target else { return };
        let gl = &self.gl;
        let [w, h] = a.size;
        // SAFETY: as `new`; both are of one size and format.
        unsafe {
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(a.fbo));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(b.fbo));
            gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT, glow::NEAREST);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(a.fbo));
        }
    }

    /// The whole onto the window: `at` its rectangle there (left, bottom, width, height).
    #[allow(clippy::too_many_arguments)] // a frame is all of these
    pub(super) fn whole(&self, screen: Option<glow::Framebuffer>, at: [i32; 4], (matrix, eye): (&[f32; 16], [f32; 3]), b: &Beauty, day: &Day, back: [f32; 3], time: f32, dark: bool) {
        let Some([a, _]) = &self.target else { return };
        let gl = &self.gl;
        let p = &self.whole;
        let inverse = inverted(matrix);
        // Where the sun is on the screen.
        let far = [0, 1, 2].map(|k| eye[k] + day.sun[k] * 1000.0);
        let q: [f32; 4] = std::array::from_fn(|r| matrix[r] * far[0] + matrix[4 + r] * far[1] + matrix[8 + r] * far[2] + matrix[12 + r]);
        let sun_at = if q[3] > 0.0 { [q[0] / q[3] * 0.5 + 0.5, q[1] / q[3] * 0.5 + 0.5] } else { [9.0, 9.0] };
        let off = (sun_at[0] - 0.5).abs().max((sun_at[1] - 0.5).abs());
        let rays = if q[3] > 0.0 { day.bodies[0] * (1.0 - ((off - 0.5) / 0.35).clamp(0.0, 1.0)) } else { 0.0 };
        // SAFETY: as `new`; what is bound is put back by the caller, but for what egui sets again itself.
        unsafe {
            gl.active_texture(glow::TEXTURE0 + 6);
            gl.bind_texture(glow::TEXTURE_2D, Some(a.color));
            gl.generate_mipmap(glow::TEXTURE_2D);
            gl.bind_framebuffer(glow::FRAMEBUFFER, screen);
            gl.viewport(at[0], at[1], at[2], at[3]);
            gl.enable(glow::SCISSOR_TEST);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
            gl.use_program(Some(p.program));
            self.bind(p);
            for (unit, name, t) in [(6, "u_scene", a.color), (7, "u_depth", a.depth)] {
                gl.active_texture(glow::TEXTURE0 + unit);
                gl.bind_texture(glow::TEXTURE_2D, Some(t));
                gl.uniform_1_i32(p.at(name), unit as i32);
            }
            gl.active_texture(glow::TEXTURE0);
            gl.uniform_matrix_4_f32_slice(p.at("u_inverse"), false, &inverse);
            gl.uniform_matrix_4_f32_slice(p.at("u_above"), false, &self.above);
            gl.uniform_3_f32_slice(p.at("u_eye"), &eye);
            gl.uniform_4_f32(p.at("u_sun"), b.light[0], b.light[1], b.light[2], b.shadows);
            gl.uniform_4_f32(p.at("u_sun_at"), sun_at[0], sun_at[1], 0.0, rays);
            let out = 1.0 - b.under;
            gl.uniform_4_f32(p.at("u_weather"), b.grey, b.rain * out, b.snow * out, if b.dives { 1.0 } else { 0.0 });
            gl.uniform_4_f32(p.at("u_day"), day.tone[0], day.tone[1], day.tone[2], day.light);
            gl.uniform_3_f32_slice(p.at("u_back"), &back);
            let clouds = if b.sky && !dark && !b.dives { out } else { 0.0 };
            gl.uniform_4_f32(p.at("u_clouds"), b.clouds, 0.56 - 0.30 * b.grey, clouds, 0.0);
            gl.uniform_2_f32(p.at("u_drift"), b.drift[0], b.drift[1]);
            gl.uniform_1_f32(p.at("u_time"), time);
            gl.uniform_2_f32(p.at("u_view"), at[2] as f32, at[3] as f32);
            gl.bind_vertex_array(Some(self.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
        }
        self.unbind();
    }

    fn drop_targets(&mut self) {
        for t in self.target.take().into_iter().flatten() {
            t.delete(&self.gl);
        }
    }
}

impl Drop for Fancy {
    fn drop(&mut self) {
        self.drop_targets();
        let gl = &self.gl;
        // SAFETY: dropped only on the window's thread, where its context is current; these are its own.
        unsafe {
            gl.delete_program(self.faces.program);
            gl.delete_program(self.whole.program);
            gl.delete_vertex_array(self.vao);
            if let Some(t) = self.cells {
                gl.delete_texture(t);
            }
            for m in [&self.shadow, &self.roof] {
                gl.delete_framebuffer(m.fbo);
                gl.delete_texture(m.depth);
            }
        }
    }
}

/// The box's cells on the card (a byte each, `size`: east, up, south); none where they are not all there or the card has no
/// room for its height.
///
/// # Safety
/// The window's context is current; the texture is the caller's to delete.
unsafe fn cells_texture(gl: &glow::Context, cells: &[u8], size: [u32; 3]) -> Option<glow::Texture> {
    let [w, h, d] = size.map(|v| v as i32);
    // SAFETY: as the function's own; the pixels are all there.
    unsafe {
        if cells.len() != (w * h * d) as usize || h > gl.get_parameter_i32(glow::MAX_3D_TEXTURE_SIZE) {
            return None;
        }
        let t = gl.create_texture().ok()?;
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_3D, Some(t));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_image_3d(glow::TEXTURE_3D, 0, glow::R8UI as i32, h, w, d, 0, glow::RED_INTEGER, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(cells)));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 4);
        for (key, value) in [(glow::TEXTURE_MIN_FILTER, glow::NEAREST), (glow::TEXTURE_MAG_FILTER, glow::NEAREST), (glow::TEXTURE_MAX_LEVEL, 0)] {
            gl.tex_parameter_i32(glow::TEXTURE_3D, key, value as i32);
        }
        gl.bind_texture(glow::TEXTURE_3D, None);
        Some(t)
    }
}

impl Map {
    /// # Safety
    /// The window's context is current.
    unsafe fn new(gl: &glow::Context, side: i32) -> Option<Map> {
        // SAFETY: as the function's own; what is made is the caller's, or deleted here.
        unsafe {
            let mut m = Making::new(gl);
            let (fbo, depth) = (m.frame()?, m.texture()?);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(depth));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::DEPTH_COMPONENT16 as i32, side, side, 0, glow::DEPTH_COMPONENT, glow::UNSIGNED_SHORT, glow::PixelUnpackData::Slice(None));
            for (key, value) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE), (glow::TEXTURE_COMPARE_MODE, glow::COMPARE_REF_TO_TEXTURE), (glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL)] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, key, value as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(depth), 0);
            gl.draw_buffers(&[glow::NONE]);
            gl.read_buffer(glow::NONE);
            let whole = gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            if whole {
                m.keep();
            }
            whole.then_some(Map { fbo, depth, side })
        }
    }
}

impl Target {
    /// `levels`: with its smaller levels, for the light that spreads.
    fn new(gl: &glow::Context, w: i32, h: i32, levels: bool) -> Option<Target> {
        // SAFETY: on the window's thread with its context current; what is made is the caller's, or deleted here.
        unsafe {
            let mut m = Making::new(gl);
            let (fbo, color, depth) = (m.frame()?, m.texture()?, m.texture()?);
            gl.active_texture(glow::TEXTURE0);
            let wrap = [(glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)];
            gl.bind_texture(glow::TEXTURE_2D, Some(color));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::R11F_G11F_B10F as i32, w, h, 0, glow::RGB, glow::FLOAT, glow::PixelUnpackData::Slice(None));
            for (key, value) in [(glow::TEXTURE_MIN_FILTER, if levels { glow::LINEAR_MIPMAP_LINEAR } else { glow::LINEAR }), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_MAX_LEVEL, if levels { 6 } else { 0 })].into_iter().chain(wrap) {
                gl.tex_parameter_i32(glow::TEXTURE_2D, key, value as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D, Some(depth));
            let (format, kind) = if super::scene::depth_reversed() { (glow::DEPTH_COMPONENT32F, glow::FLOAT) } else { (glow::DEPTH_COMPONENT24, glow::UNSIGNED_INT) };
            gl.tex_image_2d(glow::TEXTURE_2D, 0, format as i32, w, h, 0, glow::DEPTH_COMPONENT, kind, glow::PixelUnpackData::Slice(None));
            for (key, value) in [(glow::TEXTURE_MIN_FILTER, glow::NEAREST), (glow::TEXTURE_MAG_FILTER, glow::NEAREST), (glow::TEXTURE_MAX_LEVEL, 0)].into_iter().chain(wrap) {
                gl.tex_parameter_i32(glow::TEXTURE_2D, key, value as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(color), 0);
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(depth), 0);
            let whole = gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            if whole {
                m.keep();
            }
            whole.then_some(Target { fbo, color, depth, size: [w, h] })
        }
    }

    fn delete(&self, gl: &glow::Context) {
        // SAFETY: as `new`; they are this target's own.
        unsafe {
            gl.delete_framebuffer(self.fbo);
            gl.delete_texture(self.color);
            gl.delete_texture(self.depth);
        }
    }
}

/// The box as a light far away sees it (`way`: to the light): all of it in −1..1.
fn from_light(way: [f32; 3], size: [f32; 3]) -> [f32; 16] {
    let len = way.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
    let z = way.map(|v| v / len);
    let up = if z[1].abs() > 0.98 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
    let cross = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let unit = |v: [f32; 3]| {
        let l = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
        v.map(|x| x / l)
    };
    let x = unit(cross(up, z));
    let y = cross(z, x);
    let mut out = [0.0; 16];
    for (row, axis, sign) in [(0, x, 1.0), (1, y, 1.0), (2, z, -1.0)] {
        // How far the box goes along that way.
        let ends: Vec<f32> = (0..8).map(|c| (0..3).map(|k| if c >> k & 1 == 1 { size[k] * axis[k] } else { 0.0 }).sum()).collect();
        let (lo, hi) = (ends.iter().copied().fold(f32::MAX, f32::min) - 2.0, ends.iter().copied().fold(f32::MIN, f32::max) + 2.0);
        for (k, a) in axis.into_iter().enumerate() {
            out[k * 4 + row] = a * 2.0 / (hi - lo) * sign;
        }
        out[12 + row] = -(hi + lo) / (hi - lo) * sign;
    }
    out[15] = 1.0;
    out
}

/// A matrix turned the other way round.
fn inverted(m: &[f32; 16]) -> [f32; 16] {
    // By rows put together with the unit's (Gauss and Jordan), in doubles: the far plane is thousands of times the near one's.
    let mut a = [[0f64; 8]; 4];
    for (r, row) in a.iter_mut().enumerate() {
        for c in 0..4 {
            row[c] = m[c * 4 + r] as f64;
        }
        row[4 + r] = 1.0;
    }
    for k in 0..4 {
        let best = (k..4).max_by(|x, y| a[*x][k].abs().total_cmp(&a[*y][k].abs())).unwrap_or(k);
        a.swap(k, best);
        let p = a[k][k];
        if p.abs() < 1e-12 {
            return *m;
        }
        a[k].iter_mut().for_each(|v| *v /= p);
        for r in (0..4).filter(|r| *r != k) {
            let by = a[r][k];
            let row = a[k];
            a[r].iter_mut().zip(row).for_each(|(v, w)| *v -= by * w);
        }
    }
    std::array::from_fn(|i| a[i % 4][4 + i / 4] as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(m: &[f32; 16], p: [f32; 3]) -> [f32; 4] {
        std::array::from_fn(|r| m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r])
    }

    #[test]
    fn matrices() {
        let size = [256.0, 120.0, 256.0];
        for way in [[0.3, 0.9, 0.2], [-0.9, 0.2, 0.3], [0.0, 1.0, 0.001]] {
            let m = from_light(way, size);
            for c in 0..8 {
                let p = [0, 1, 2].map(|k| if c >> k & 1 == 1 { size[k] } else { 0.0 });
                assert!(at(&m, p)[..3].iter().all(|v| v.abs() <= 1.0), "{way:?}");
            }
            // What is nearer to the light has less depth.
            let [a, b] = [0.0, 20.0].map(|k| at(&m, [100.0 + way[0] * k, 50.0 + way[1] * k, 100.0 + way[2] * k])[2]);
            assert!(b < a);
            let back = inverted(&m);
            let q = at(&m, [10.0, 20.0, 30.0]);
            let p = at(&back, [q[0], q[1], q[2]]);
            assert!((p[0] - 10.0).abs() < 0.01 && (p[1] - 20.0).abs() < 0.01 && (p[2] - 30.0).abs() < 0.01, "{p:?}");
        }
    }
}
