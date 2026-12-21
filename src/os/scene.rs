//! The map in 3D on the graphics card: the window's OpenGL.

use super::fancy::{self, Beauty, Fancy};
use eframe::glow::{self, HasContext as _};
use std::ffi::{CStr, c_void};
use std::sync::OnceLock;

/// The card's glClipControl, where it has one (OpenGL 4.5, or `GL_ARB_clip_control`; not OpenGL ES, not macOS's 4.1).
/// With it the scene's depth is reversed and in floats: 1 at the near plane, falling to 0 at no end (the view's matrix,
/// `solid::Cam::matrix`), as exact 12 thousand blocks away as near. Without it 24 bits from the near plane to the far one
/// lose a block every 2 at 3 thousand blocks, 34 at 12 thousand: far faces would show through those before them. Found
/// once, as the window's OpenGL starts (`find_clip_control`).
static CLIP_CONTROL: OnceLock<unsafe extern "system" fn(u32, u32)> = OnceLock::new();

/// Looks for glClipControl in the window's OpenGL (`get`: its own loader of functions; its context current).
pub fn find_clip_control(gl: &glow::Context, get: &dyn Fn(&CStr) -> *const c_void) {
    let v = gl.version();
    if v.is_embedded || (v.major, v.minor) < (4, 5) && !gl.supported_extensions().contains("GL_ARB_clip_control") {
        return;
    }
    let f = get(c"glClipControl");
    if !f.is_null() {
        // SAFETY: the context's own pointer to its glClipControl, which it has: void (GLenum origin, GLenum depth), in
        // the system's way of calling, as all of OpenGL's.
        let _ = CLIP_CONTROL.set(unsafe { std::mem::transmute::<*const c_void, unsafe extern "system" fn(u32, u32)>(f) });
    }
}

/// Whether the scene's depth is reversed (`CLIP_CONTROL`).
pub fn depth_reversed() -> bool {
    CLIP_CONTROL.get().is_some()
}

/// Depth from 0 to 1, as reversed depth wants it (`on`), or from −1 to 1, as OpenGL has it: for the scene, and back
/// for the rest (the maps of shadows, egui).
///
/// # Safety
/// The window's context is current.
unsafe fn clip_control(on: bool) {
    if let Some(f) = CLIP_CONTROL.get() {
        // SAFETY: as the function's own; two of the values glClipControl takes.
        unsafe { f(glow::LOWER_LEFT, if on { glow::ZERO_TO_ONE } else { glow::NEGATIVE_ONE_TO_ONE }) };
    }
}

/// How many pictures of blocks one scene has at most (`world/textures.rs` stops there). They lie on pages, 16 × 16 of them
/// each: a picture on a layer of its own takes some drivers 64 KB, whatever its size.
pub const PICTURES: usize = 4096;
/// A page's side in pictures, and a picture's in pixels.
const PAGE: usize = 16;
const PIXELS: usize = 16;

/// How many smaller levels a picture has with its own: 16 × 16 down to 1 × 1.
const LEVELS: usize = 5;

/// Makes the pages for `count` pictures, empty.
///
/// # Safety
/// The window's context is current; the texture is the caller's to delete.
unsafe fn make_pages(gl: &glow::Context, texture: glow::Texture, count: usize) {
    // SAFETY: as the function's own.
    unsafe {
        gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(texture));
        let pages = count.div_ceil(PAGE * PAGE).max(1) as i32;
        for k in 0..LEVELS {
            let side = ((PAGE * PIXELS) >> k) as i32;
            gl.tex_image_3d(glow::TEXTURE_2D_ARRAY, k as i32, glow::RGBA8 as i32, side, side, pages, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
        }
        for (key, value) in [
            (glow::TEXTURE_MIN_FILTER, glow::NEAREST_MIPMAP_LINEAR),
            (glow::TEXTURE_MAG_FILTER, glow::NEAREST),
            (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_BASE_LEVEL, 0),
            (glow::TEXTURE_MAX_LEVEL, LEVELS as u32 - 1),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D_ARRAY, key, value as i32);
        }
    }
}

/// Puts pictures (`levels`: level after level, in each the pictures one after another, RGBA) on the bound pages, from number
/// `from` on, by `blocks`.
///
/// # Safety
/// The window's context is current, pages for them bound (`make_pages`); each level has all their pixels.
unsafe fn put_pictures(gl: &glow::Context, levels: &[Vec<u8>], from: usize) {
    for Block { level, at: [x, y, page], size: [w, h], pixels } in blocks(levels, from) {
        // SAFETY: as the function's own; the part written is inside the page, its pixels all there.
        unsafe {
            gl.tex_sub_image_3d(glow::TEXTURE_2D_ARRAY, level as i32, x as i32, y as i32, page as i32, w as i32, h as i32, 1, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(&pixels)));
        }
    }
}

/// A part of a page of pictures sent to the card in one call: its level, corner (x, y, page), size and pixels.
struct Block {
    level: usize,
    at: [usize; 3],
    size: [usize; 2],
    pixels: Vec<u8>,
}

/// Pictures (as `put_pictures` takes them) in blocks of a page: its whole rows of them at once, and the part of a row before
/// and after. A few calls a level, where a call each picture made a square's some 400 pictures 2000 calls.
fn blocks(levels: &[Vec<u8>], from: usize) -> Vec<Block> {
    let count = levels[0].len() / (PIXELS * PIXELS * 4);
    let mut out = Vec::new();
    for (k, level) in levels.iter().enumerate() {
        let side = PIXELS >> k;
        let one = side * side * 4;
        let mut n = 0;
        while n < count {
            let at = from + n;
            let (col, row, page) = (at % PAGE, at / PAGE % PAGE, at / (PAGE * PAGE));
            let (wide, rows) = if col == 0 && count - n >= PAGE { (PAGE, ((count - n) / PAGE).min(PAGE - row)) } else { ((PAGE - col).min(count - n), 1) };
            // The block's pixel rows, each of its pictures' rows side by side.
            let mut block = vec![0u8; wide * rows * one];
            for (r, y, p) in (0..rows).flat_map(|r| (0..side).flat_map(move |y| (0..wide).map(move |p| (r, y, p)))) {
                let picture = &level[(n + r * wide + p) * one..][..one];
                block[((r * side + y) * wide + p) * side * 4..][..side * 4].copy_from_slice(&picture[y * side * 4..][..side * 4]);
            }
            out.push(Block { level: k, at: [col * side, row * side, page], size: [wide * side, rows * side], pixels: block });
            n += wide * rows;
        }
    }
    out
}

/// What light does to a colour, in the shaders that need it: the sky's by the time of day (`u_day`: how bright, its colour),
/// blocks' warm, neither darker than `u_least` (one looks round caves, not for a lamp).
pub(super) const SHADE_LIGHT: &str = r#"uniform vec4 u_day;
uniform float u_least;
vec3 in_light(float sky, float block) {
    float s = pow(sky, 1.3) * u_day.w;
    float b = pow(block, 1.3);
    float bright = u_least + (1.0 - u_least) * max(s, b);
    return bright * mix(u_day.rgb, vec3(1.0, 0.92, 0.74), clamp(b - s, 0.0, 1.0));
}
"#;

/// The vertex shader of `Scene3d`: a face's four corners and their places on its picture from its record.
const SHADE_FACES: &str = r#"uniform mat4 u_matrix;
uniform isampler2D u_quads;
uniform vec3 u_scale;
uniform vec3 u_shift;
uniform vec2 u_target;
uniform float u_reach;
uniform vec2 u_wind;
in vec3 a_at;
in vec2 a_size;
in float a_side;
in float a_box;
in float a_layer;
in vec4 a_color;
out vec4 v_color;
out vec3 v_uv;
out float v_far;
out float v_high;
out vec2 v_at;
#ifdef FANCY
out vec3 v_pos;
flat out ivec2 v_side;
out vec2 v_light;
#endif
// The corners of a face of each side (counter-clockwise from outside), where they land on its picture, and which axes
// its size goes along: as world/solid.rs has them (sides 6 and 7: a plant's crossed pictures).
const vec3 C[32] = vec3[32](
    vec3(0,1,0), vec3(0,1,1), vec3(1,1,1), vec3(1,1,0),
    vec3(0,0,0), vec3(1,0,0), vec3(1,0,1), vec3(0,0,1),
    vec3(1,0,0), vec3(1,1,0), vec3(1,1,1), vec3(1,0,1),
    vec3(0,0,0), vec3(0,0,1), vec3(0,1,1), vec3(0,1,0),
    vec3(0,0,1), vec3(1,0,1), vec3(1,1,1), vec3(0,1,1),
    vec3(0,0,0), vec3(0,1,0), vec3(1,1,0), vec3(1,0,0),
    vec3(0,0,0), vec3(1,0,1), vec3(1,1,1), vec3(0,1,0),
    vec3(0,0,1), vec3(1,0,0), vec3(1,1,0), vec3(0,1,1));
const vec2 T[32] = vec2[32](
    vec2(0,0), vec2(0,1), vec2(1,1), vec2(1,0),
    vec2(0,1), vec2(1,1), vec2(1,0), vec2(0,0),
    vec2(1,1), vec2(1,0), vec2(0,0), vec2(0,1),
    vec2(0,1), vec2(1,1), vec2(1,0), vec2(0,0),
    vec2(0,1), vec2(1,1), vec2(1,0), vec2(0,0),
    vec2(1,1), vec2(1,0), vec2(0,0), vec2(0,1),
    vec2(0,1), vec2(1,1), vec2(1,0), vec2(0,0),
    vec2(0,1), vec2(1,1), vec2(1,0), vec2(0,0));
const ivec2 AXES[8] = ivec2[8](ivec2(0,2), ivec2(0,2), ivec2(2,1), ivec2(2,1), ivec2(0,1), ivec2(0,1), ivec2(0,1), ivec2(0,1));
void main() {
    // The side and its picture's quarter turns; the block's bottom and top (a layer of snow, a slab).
    int code = int(a_side + 0.5);
    int side = code & 7;
    int turns = (code >> 3) & 3;
    // Its light (world/solid.rs `light_code`): the high bits of the picture's number, two more with the side.
    int coded = int(a_layer + 0.5);
    int light = ((coded >> 12) & 15) | ((code >> 6) << 4);
    int sky = 7 - (light >> 3);
    int block = light & 7;
    float layer = float(coded & 4095);
    int bounds = int(a_box + 0.5);
    float low = float(bounds & 15) / 16.0;
    float high = float((bounds >> 4) + 1) / 16.0;
    // The corner: its number in the face, as `CORNERS` gives them (two triangles of four corners).
    int k = side * 4 + gl_VertexID;
    vec2 size = a_size + 1.0;
    vec3 c = C[k];
    vec3 p = a_at;
    vec2 uv = T[k] * size;
    if ((code & 32) != 0) {
        // A face of a model (world/solid.rs SMALL): its number where a face has its size, its corners in `u_quads`
        // (world/model.rs Quad: 256 a row, five texels each), 4096 a block and a picture.
        int n = int(a_size.x + 0.5) | (int(a_size.y + 0.5) << 8);
        ivec2 q = ivec2((n & 255) * 5, n >> 8);
        ivec4 corner = texelFetch(u_quads, q + ivec2(gl_VertexID, 0), 0);
        ivec4 down = texelFetch(u_quads, q + ivec2(4, 0), 0);
        p += vec3(corner.xyz) / 4096.0;
        uv = vec2(float(corner.w), float(down[gl_VertexID])) / 4096.0;
    } else if (side < 2) {
        // A top or a bottom, at the block's top or bottom.
        p += vec3(c.x * size.x, side == 0 ? high : low, c.z * size.y);
    } else if (side < 6) {
        // A wall, from the block's bottom to its top; its picture's lower part where it is low, as in the game.
        float tall = size.y - 1.0 + high - low;
        vec3 ext = vec3(1.0);
        ext[AXES[side].x] = size.x;
        ext.y = tall;
        p += c * ext + vec3(0.0, low, 0.0);
        uv = vec2(T[k].x * size.x, T[k].y * tall + 1.0 - high);
    } else {
        p += c;
    }
    if (turns == 1) {
        uv = vec2(uv.y, -uv.x);
    } else if (turns == 2) {
        uv = -uv;
    } else if (turns == 3) {
        uv = vec2(-uv.y, uv.x);
    }
    // The far land's cubes are as big as its cells (`u_scale`, blocks a cube each way) and lie where their ring is.
    p = p * u_scale + u_shift;
    // The wind: leaves, and plants but their feet.
    bool plant = side > 5 && (code & 32) == 0;
    if (u_wind.y > 0.0 && ((a_color.a > 0.990 && a_color.a < 0.994) || (plant && (c.y > 0.5 || bounds == 1)))) {
        vec3 w = p + u_wind.x * vec3(1.1, 0.7, 0.9);
        p.xz += u_wind.y * vec2(sin(w.x * 0.9 + w.z * 0.5 + w.y * 0.4) + 0.5 * sin(w.z * 2.3 - w.x), sin(w.z * 0.8 - w.x * 0.6 + w.y * 0.5) + 0.5 * sin(w.x * 2.1 + w.y)) * 0.045;
    }
    gl_Position = u_matrix * vec4(p, 1.0);
    if (side < 6 && (code & 32) == 0) {
        // A twelfth of a pixel wider each way: where big faces meet small ones, no hair's gap with the sky in it.
        vec3 wider = c * 2.0 - 1.0;
        wider[side < 2 ? 1 : side < 4 ? 0 : 2] = 0.0;
        p += wider * max(gl_Position.w, 0.0) * 8e-5;
        gl_Position = u_matrix * vec4(p, 1.0);
    }
    v_uv = vec3(uv, layer);
    vec2 lit = vec2(sky == 7 ? 1.0 : float(sky) * 2.0 / 15.0, block == 7 ? 1.0 : float(block) * 2.0 / 15.0);
#ifdef FANCY
    v_pos = p;
    v_side = ivec2(side, (code >> 5) & 1);
    v_light = lit;
    v_color = a_color;
#else
    v_color = vec4(a_color.rgb * in_light(lit.x, lit.y), a_color.a);
#endif
    v_at = p.xz;
    v_far = distance(p.xz, u_target) / u_reach;
    // How high it is, for the height cut; a face looking down at the cut's own height belongs to the block over it.
    v_high = p.y + (side == 1 ? 0.02 : 0.0);
}
"#;

/// The fragment shader: the picture, its holes cut out (`u_cut`; not water's, which is see-through as a whole),
/// coloured by the face's colour (the side's light, the biome's tint), faded far away.
const SHADE_PICTURES: &str = r#"uniform sampler2DArray u_pictures;
uniform float u_cut;
uniform float u_top;
uniform vec3 u_back;
uniform vec4 u_hole;
uniform vec3 u_eye;
uniform vec2 u_sides;
uniform vec3 u_lo;
uniform vec3 u_hi;
in vec4 v_color;
in vec3 v_uv;
in float v_far;
in float v_high;
in vec2 v_at;
out vec4 f_color;
void main() {
    // Under the square the far land's tiles are not drawn (`u_hole`: west, north, east, south).
    if (v_at.x > u_hole.x && v_at.x < u_hole.z && v_at.y > u_hole.y && v_at.y < u_hole.w) discard;
    // Inside the frame of «Изучить» (`u_lo`, `u_hi`), when only some of its blocks are shown: they are drawn apart.
    vec3 q = vec3(v_at.x, v_high, v_at.y);
    if (all(greaterThan(q, u_lo)) && all(lessThan(q, u_hi))) discard;
    // The picture's place on its page (16 x 16 of them), repeated by hand: a page is not.
    float n = floor(v_uv.z + 0.5);
    vec2 cell = vec2(mod(n, 16.0), mod(floor(n / 16.0), 16.0));
    vec2 uv = (cell + clamp(fract(v_uv.xy), 0.0001, 0.9999)) / 16.0;
    vec4 t = textureGrad(u_pictures, vec3(uv, floor(n / 256.0)), dFdx(v_uv.xy) / 16.0, dFdy(v_uv.xy) / 16.0);
    if (t.a < u_cut || v_high > u_top) discard;
    // A block one sees through by its picture (world/solid.rs SHEER), or water by its colour; leaves and the far land's water are whole.
    float a = v_color.a > 0.994 && v_color.a < 0.998 ? t.a : v_color.a > 0.975 && v_color.a < 0.994 ? 1.0 : v_color.a;
    // Water by the box's side (`u_sides`: how wide it is), where one would look out of the box under the far land's: whole, as that is.
    if (v_color.a < 0.975 && u_sides.x > 0.0) {
        vec3 way = vec3(v_at.x, v_high, v_at.y) - u_eye;
        vec2 under = v_at + way.xz / max(-way.y, length(way) * 0.05) * 12.0;
        vec2 past = max(-under, under - u_sides);
        a = mix(a, 0.97, smoothstep(-2.0, 2.0, max(past.x, past.y)) * step(way.y, 0.0));
    }
    // Far away the land fades into the view's back colour: no edge where the far land ends.
    f_color = vec4(mix(t.rgb * v_color.rgb, u_back, smoothstep(0.55, 1.0, v_far)), a);
}
"#;

/// The sky behind the scene: its own colour above, the haze's (`u_back`) at the horizon and under it. `u_ways`: which
/// way the view's corners look.
const SHADE_SKY: [&str; 2] = [
    r#"uniform vec3 u_ways[4];
out vec3 v_way;
void main() {
    v_way = u_ways[gl_VertexID];
    gl_Position = vec4(float(gl_VertexID & 1) * 2.0 - 1.0, float(gl_VertexID >> 1) * 2.0 - 1.0, 0.0, 1.0);
}
"#,
    r#"uniform vec3 u_sky;
uniform vec3 u_back;
uniform vec3 u_sun;
uniform vec3 u_axis;
uniform vec4 u_glow;
uniform vec3 u_bodies;
in vec3 v_way;
out vec4 f_color;
float hash(vec3 p) {
    p = fract(p * vec3(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yxz + 33.33);
    return fract((p.x + p.y) * p.z);
}
void main() {
    vec3 way = normalize(v_way);
    vec3 c = mix(u_back, u_sky, smoothstep(0.0, 0.45, way.y));
    float s = dot(way, u_sun);
    // The sun's side of the sky, low over the land, where it rises and sets.
    c += u_glow.rgb * u_glow.a * pow(max(s, 0.0), 6.0) * (1.0 - smoothstep(0.0, 0.5, abs(way.y)));
    vec3 side = normalize(cross(u_axis, u_sun));
    vec3 turned = vec3(dot(way, side), dot(way, u_axis), s);
    float over = smoothstep(-0.06, 0.06, way.y);
    if (u_bodies.z > 0.0) {
        // Stars, going round with the sky; some tell from the rest by their colour.
        vec3 g = turned * 110.0;
        vec3 cell = floor(g);
        float h = hash(cell);
        float there = step(0.9962, h) * smoothstep(0.42, 0.1, length(g - cell - 0.5));
        vec3 hue = mix(vec3(1.0, 0.86, 0.7), vec3(0.75, 0.86, 1.0), fract(h * 5741.0));
        c += hue * there * u_bodies.z * over * (0.45 + 0.55 * fract(h * 9173.0));
    }
    // The sun and the moon, square as the game's.
    if (u_bodies.x > 0.0 && s > 0.0) {
        float q = max(abs(turned.x), abs(turned.y)) / s;
        c = mix(c, vec3(1.0, 0.97, 0.80), (1.0 - smoothstep(0.072, 0.076, q)) * u_bodies.x * over);
        c += vec3(1.0, 0.8, 0.5) * exp(-length(turned.xy) / s * 7.0) * 0.28 * u_bodies.x * over;
    }
    if (u_bodies.y > 0.0 && s < 0.0) {
        vec2 q = turned.xy / -s;
        float m = max(abs(q.x), abs(q.y));
        vec2 px = floor((q / 0.052 + 1.0) * 4.0);
        float spot = step(0.62, hash(vec3(px, 7.0))) * 0.16;
        c = mix(c, vec3(0.87, 0.89, 0.96) * (1.0 - spot), (1.0 - smoothstep(0.052, 0.055, m)) * u_bodies.y * over);
        c += vec3(0.4, 0.5, 0.75) * exp(-length(q) * 9.0) * 0.16 * u_bodies.y * over;
    }
    f_color = vec4(c, 1.0);
}
"#,
];

/// What `Scene3d::paint` draws: `matrix` from `world::solid::Cam`, the sky, the middle the land fades from (x, z, in the
/// view's blocks) and how far it reaches, whether what is deep under the land is drawn too (one looks from under it, or
/// cuts it), and how high the land is cut (in the view's blocks: without the far land then).
pub struct View3d {
    pub matrix: [f32; 16],
    pub sky: Sky,
    pub fade: [f32; 3],
    pub deep: bool,
    pub wet: bool, // the eye is under water
    pub top: Option<f32>,
    pub eye: [f32; 3],    // in the view's blocks
    pub origin: [f32; 3], // the view's corner in the world
    pub hole: [f32; 4],   // the square, in the view's blocks: west, north, east, south
    pub tiles: Vec<(i32, i32, u8)>, // the far land's tiles in sight (`Lods`)
    pub day: Day,
    pub time: f32,           // seconds, for what moves
    pub wind: f32,           // how much leaves sway (0: not)
    pub sight: [[f32; 3]; 2], // the eye's right and up
    pub beauty: Option<Beauty>, // the beautiful look (`fancy.rs`)
    pub areas: u32,             // the kinds of «Где могут появиться монстры» shown: 1 always, 2 at night (`areas.rs`)
    pub strong: bool,           // in the contrast mode: thicker borders, denser fill
    pub clip: Option<[[f32; 3]; 2]>, // the frame of «Изучить» whose blocks are hidden but those of `Scene3d::set_inside`
    pub ghosts: Vec<super::ghost::Ghost>, // what «Где строить портал» shows among the blocks (`ghost.rs`)
    pub bare: bool, // the land's ground left out («Рентген»): water by the box's side is as pale as elsewhere
}

/// The time of day: the sky's light on the land (its colour, how bright), how bright it is with none, where the sun is (the
/// moon is across) and the axis it goes round, the glow on its side of the sky (and how strong), how much of the sun, the
/// moon, the stars is seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Day {
    pub tone: [f32; 3],
    pub light: f32,
    pub least: f32,
    pub sun: [f32; 3],
    pub axis: [f32; 3],
    pub glow: [f32; 4],
    pub bodies: [f32; 3],
}

/// The vertex shader of what is not blocks (`world/mob/place.rs`): a face's corners, lit as the game lights its mobs.
const SHADE_THINGS: [&str; 2] = [
    r#"uniform mat4 u_matrix;
uniform vec2 u_target;
uniform float u_reach;
uniform vec2 u_sheet;
uniform float u_time;
uniform vec3 u_right;
uniform vec3 u_up;
in vec3 a_o;
in vec3 a_u;
in vec3 a_v;
in vec3 a_round;
in vec2 a_at;
in vec2 a_au;
in vec2 a_av;
in vec4 a_color;
in vec4 a_light;
out vec4 v_color;
out vec2 v_uv;
out float v_far;
out float v_high;
#ifdef FANCY
out vec3 v_pos;
out vec3 v_normal;
out vec3 v_light;
#endif
const vec2 K[6] = vec2[6](vec2(0,0), vec2(0,1), vec2(1,1), vec2(0,0), vec2(1,1), vec2(1,0));
void main() {
    vec2 k = K[gl_VertexID];
    vec3 u = a_u;
    vec3 v = a_v;
    vec3 p = a_o + u * k.x + v * k.y;
    int does = int(a_light.z + 0.5);
    if ((does & 2) != 0) {
        // A thing on the ground: round and up and down, each in its own time.
        float own = dot(a_round, vec3(1.7, 0.3, 2.9));
        float a = u_time + own;
        mat3 r = mat3(cos(a), 0.0, -sin(a), 0.0, 1.0, 0.0, sin(a), 0.0, cos(a));
        p = a_round + r * (p - a_round);
        u = r * u;
        v = r * v;
        p.y += sin(u_time * 2.0 + own) * 0.06;
    }
    if ((does & 4) != 0) {
        p = a_round + u_right * (k.x - 0.5) * length(a_u) + u_up * (0.5 - k.y) * length(a_v);
        u = u_right;
        v = -u_up;
    }
    vec3 n = normalize(cross(v, u));
    float shade = min(1.0, 0.4 + 0.6 * max(dot(n, vec3(0.1617, 0.8085, -0.5659)), 0.0) + 0.6 * max(dot(n, vec3(-0.1617, 0.8085, 0.5659)), 0.0));
    bool shines = (does & 1) != 0;
    vec3 lit = shines ? vec3(1.0) : in_light(a_light.x / 15.0, a_light.y / 15.0) * ((does & 6) == 4 ? 1.0 : shade);
#ifdef FANCY
    v_pos = p;
    v_normal = (does & 6) == 4 ? vec3(0.0, 1.0, 0.0) : n;
    v_light = vec3(a_light.xy / 15.0, shines ? 1.0 : 0.0);
    v_color = a_color;
#else
    v_color = vec4(a_color.rgb * lit, a_color.a);
#endif
    v_uv = (a_at + a_au * k.x + a_av * k.y) / 8.0 / u_sheet;
    v_far = distance(p.xz, u_target) / u_reach;
    v_high = p.y;
    gl_Position = u_matrix * vec4(p, 1.0);
}
"#,
    r#"uniform sampler2D u_pictures;
uniform float u_top;
uniform vec3 u_back;
in vec4 v_color;
in vec2 v_uv;
in float v_far;
in float v_high;
out vec4 f_color;
void main() {
    vec4 t = texture(u_pictures, v_uv);
    if (t.a < 0.1 || v_high > u_top) discard;
    // See-through (a slime): every other pixel.
    if (t.a * v_color.a < 0.9 && mod(floor(gl_FragCoord.x) + floor(gl_FragCoord.y), 2.0) < 0.5) discard;
    f_color = vec4(mix(t.rgb * v_color.rgb, u_back, smoothstep(0.55, 1.0, v_far)), 1.0);
}
"#,
];

const THING_INPUTS: [&str; 9] = ["a_o", "a_u", "a_v", "a_round", "a_at", "a_au", "a_av", "a_color", "a_light"];
/// A thing's face's bytes (`world/mob/place.rs`).
const THING: i32 = 68;

/// A program and where its inputs are.
pub(super) struct Prog {
    pub(super) program: glow::Program,
    at: std::collections::HashMap<&'static str, glow::UniformLocation>,
}

impl Prog {
    /// # Safety
    /// The window's context is current.
    pub(super) unsafe fn new(gl: &glow::Context, program: glow::Program, names: &[&'static str]) -> Prog {
        // SAFETY: as the function's own.
        let at = names.iter().filter_map(|&n| unsafe { gl.get_uniform_location(program, n) }.map(|l| (n, l))).collect();
        Prog { program, at }
    }

    pub(super) fn at(&self, name: &str) -> Option<&glow::UniformLocation> {
        self.at.get(name)
    }
}

/// What lives and lies in the square, on the card: the programs, kept from square to square; its faces (`count`, none
/// where the square has nothing), their pictures.
struct Things {
    program: glow::Program,
    fancy: Option<glow::Program>,
    vao: glow::VertexArray,
    buffer: glow::Buffer,
    sheet: glow::Texture,
    size: [f32; 2],
    count: i32,
}

impl Things {
    /// The programs, and where the faces and their pictures go, empty.
    ///
    /// # Safety
    /// The window's context is current.
    unsafe fn new(gl: &glow::Context) -> Option<Things> {
        let version = eframe::egui_glow::ShaderVersion::get(gl);
        let head = format!("{}{}", version.version_declaration(), if version.is_embedded() { "precision highp float;\n" } else { "" });
        // SAFETY: as the function's own; what is made is kept in the scene, which deletes it on drop.
        unsafe {
            let mut m = Making::new(gl);
            let program = m.program(&format!("{head}{SHADE_LIGHT}{}", SHADE_THINGS[0]), &format!("{head}{}", SHADE_THINGS[1]), &THING_INPUTS)?;
            let (vao, buffer, sheet) = (m.array()?, m.buffer()?, m.texture()?);
            m.keep();
            let more = fancy::head(gl);
            let fancy = shaders(gl, &format!("{more}{}{SHADE_LIGHT}{}", fancy::DEFINE, SHADE_THINGS[0]), &format!("{more}{SHADE_LIGHT}{}{}", fancy::SHADE_SHADOW, fancy::SHADE_MOBS), &THING_INPUTS);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(sheet));
            for (key, value) in [(glow::TEXTURE_MIN_FILTER, glow::NEAREST), (glow::TEXTURE_MAG_FILTER, glow::NEAREST), (glow::TEXTURE_MAX_LEVEL, 0), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, key, value as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
            // The faces' fields where they lie in the buffer: they stay so as its bytes are put anew.
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            for (k, (n, kind, norm, from)) in [
                (3, glow::FLOAT, false, 0),
                (3, glow::FLOAT, false, 12),
                (3, glow::FLOAT, false, 24),
                (3, glow::FLOAT, false, 36),
                (2, glow::SHORT, false, 48),
                (2, glow::SHORT, false, 52),
                (2, glow::SHORT, false, 56),
                (4, glow::UNSIGNED_BYTE, true, 60),
                (4, glow::UNSIGNED_BYTE, false, 64),
            ].into_iter().enumerate() {
                gl.enable_vertex_attrib_array(k as u32);
                gl.vertex_attrib_pointer_f32(k as u32, n, kind, norm, THING, from);
                gl.vertex_attrib_divisor(k as u32, 1);
            }
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            Some(Things { program, fancy, vao, buffer, sheet, size: [1.0; 2], count: 0 })
        }
    }
}

/// The sky for `Scene3d::paint`: its colour above and at the horizon (0..1), and which way the view's corners look
/// (lower left, lower right, upper left, upper right).
#[derive(Clone, Copy)]
pub struct Sky {
    pub top: [f32; 3],
    pub back: [f32; 3],
    pub ways: [[f32; 3]; 4],
}

/// A face's two triangles, of its four corners: each corner is worked out once (the card keeps what it made of a corner
/// for the next triangle), not once for each triangle it is in.
const CORNERS: [u16; 6] = [0, 1, 2, 0, 2, 3];

/// The vertex shader's inputs, in the order of their places.
const ATTRIBUTES: [&str; 6] = ["a_at", "a_size", "a_side", "a_box", "a_layer", "a_color"];

/// A ring's part of the far land's faces (`world/far.rs`), scaled by `scale` (blocks a cube each way) and moved by `shift`
/// (in the view's blocks): its pieces, each from face `first`, `count` of them, inside a box (in the ring's cubes: its
/// low and high corner). A piece out of sight is not drawn.
pub struct FarPart {
    pub scale: [f32; 3],
    pub shift: [f32; 3],
    pub pieces: Vec<(i32, i32, [[f32; 3]; 2])>,
}

/// The far land's tiles on the graphics card (`world/lod.rs`): they stay while the square changes. `Scene3d` draws them.
pub struct Lods {
    gl: std::sync::Arc<glow::Context>,
    pictures: Option<glow::Texture>,
    tiles: std::collections::HashMap<(i32, i32, u8), LodTile>,
}

/// A tile: its faces, where it lies in the world, its cells' size.
struct LodTile {
    buffer: glow::Buffer,
    count: i32,
    at: [f32; 3],
    cell: f32,
}

impl Lods {
    pub fn new(gl: &std::sync::Arc<glow::Context>) -> Lods {
        Lods { gl: gl.clone(), pictures: None, tiles: Default::default() }
    }

    /// More pictures of the tiles' blocks (their levels, as `Scene3d::new` takes them), from number `from` on. There is room for as
    /// many as an array holds from the start: made anew each time, the driver keeps the old ones for a while.
    pub fn add_pictures(&mut self, levels: &[Vec<u8>], from: usize) {
        let layers = levels.first().map_or(0, |l| l.len() / (PIXELS * PIXELS * 4));
        let whole = levels.len() == LEVELS && levels.iter().enumerate().all(|(k, l)| l.len() == layers * (16 >> k) * (16 >> k) * 4);
        if layers == 0 || from + layers > PICTURES || !whole {
            return;
        }
        let gl = &self.gl;
        // SAFETY: on the window's thread with its context current (egui's paint callback); the texture is kept until this goes,
        // it has room for `PICTURES` of them, the pixels of each level are all there.
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            if self.pictures.is_none() {
                let Ok(texture) = gl.create_texture() else { return };
                make_pages(gl, texture, PICTURES);
                self.pictures = Some(texture);
            }
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, self.pictures);
            put_pictures(gl, levels, from);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, None);
        }
    }

    /// A tile in place of the one there.
    pub fn put(&mut self, key: (i32, i32, u8), faces: &[u8], at: [f32; 3], cell: f32) {
        self.drop_tile(key);
        if faces.is_empty() || faces.len() / 16 > i32::MAX as usize {
            return;
        }
        let gl = &self.gl;
        // SAFETY: as `set_pictures`; the buffer is deleted with its tile.
        unsafe {
            let Ok(buffer) = gl.create_buffer() else { return };
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, faces, glow::STATIC_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            self.tiles.insert(key, LodTile { buffer, count: (faces.len() / 16) as i32, at, cell });
        }
    }

    pub fn drop_tile(&mut self, key: (i32, i32, u8)) {
        if let Some(t) = self.tiles.remove(&key) {
            // SAFETY: as `set_pictures`; the buffer is this tile's own.
            unsafe { self.gl.delete_buffer(t.buffer) }
        }
    }

    /// What the tiles take on the card.
    pub fn bytes(&self) -> usize {
        self.tiles.values().map(|t| t.count as usize * 16).sum()
    }
}

impl Drop for Lods {
    fn drop(&mut self) {
        // SAFETY: the scene is used and dropped only on the window's thread, where its context is current.
        unsafe {
            for t in self.tiles.values() {
                self.gl.delete_buffer(t.buffer);
            }
            if let Some(t) = self.pictures {
                self.gl.delete_texture(t);
            }
        }
    }
}

/// An object on the card.
pub(super) enum Object {
    Program(glow::Program),
    Array(glow::VertexArray),
    Buffer(glow::Buffer),
    Texture(glow::Texture),
    Frame(glow::Framebuffer),
    Render(glow::Renderbuffer),
}

/// Objects made one after another: deleted again, unless all that was wanted came to be (`keep`).
pub(super) struct Making<'a> {
    gl: &'a glow::Context,
    pub made: Vec<Object>,
}

impl<'a> Making<'a> {
    /// # Safety
    /// The window's context is current as long as this is there; what is put in `made` is its maker's own.
    pub(super) unsafe fn new(gl: &'a glow::Context) -> Making<'a> {
        Making { gl, made: Vec::new() }
    }

    pub(super) fn array(&mut self) -> Option<glow::VertexArray> {
        // SAFETY: as `new`.
        let o = unsafe { self.gl.create_vertex_array() }.ok()?;
        self.made.push(Object::Array(o));
        Some(o)
    }

    pub(super) fn buffer(&mut self) -> Option<glow::Buffer> {
        // SAFETY: as `new`.
        let o = unsafe { self.gl.create_buffer() }.ok()?;
        self.made.push(Object::Buffer(o));
        Some(o)
    }

    pub(super) fn texture(&mut self) -> Option<glow::Texture> {
        // SAFETY: as `new`.
        let o = unsafe { self.gl.create_texture() }.ok()?;
        self.made.push(Object::Texture(o));
        Some(o)
    }

    pub(super) fn frame(&mut self) -> Option<glow::Framebuffer> {
        // SAFETY: as `new`.
        let o = unsafe { self.gl.create_framebuffer() }.ok()?;
        self.made.push(Object::Frame(o));
        Some(o)
    }

    pub(super) fn render(&mut self) -> Option<glow::Renderbuffer> {
        // SAFETY: as `new`.
        let o = unsafe { self.gl.create_renderbuffer() }.ok()?;
        self.made.push(Object::Render(o));
        Some(o)
    }

    /// A program by `shaders`.
    pub(super) fn program(&mut self, vs: &str, fs: &str, inputs: &[&str]) -> Option<glow::Program> {
        // SAFETY: as `new`.
        let o = unsafe { shaders(self.gl, vs, fs, inputs) }?;
        self.made.push(Object::Program(o));
        Some(o)
    }

    /// All of it stays: its maker has it.
    pub(super) fn keep(mut self) {
        self.made.clear();
    }
}

impl Drop for Making<'_> {
    fn drop(&mut self) {
        let gl = self.gl;
        for o in self.made.drain(..) {
            // SAFETY: as `new`; none of these was given away.
            unsafe {
                match o {
                    Object::Program(o) => gl.delete_program(o),
                    Object::Array(o) => gl.delete_vertex_array(o),
                    Object::Buffer(o) => gl.delete_buffer(o),
                    Object::Texture(o) => gl.delete_texture(o),
                    Object::Frame(o) => gl.delete_framebuffer(o),
                    Object::Render(o) => gl.delete_renderbuffer(o),
                }
            }
        }
    }
}

/// A program from a vertex and a fragment shader, its inputs at the places of `inputs`; None where it does not build.
///
/// # Safety
/// The window's context is current.
pub(super) unsafe fn shaders(gl: &glow::Context, vs: &str, fs: &str, inputs: &[&str]) -> Option<glow::Program> {
    // SAFETY: as the function's own; the shaders are deleted once linked, the program when it does not link.
    unsafe {
        let program = gl.create_program().ok()?;
        let mut shaders = Vec::new();
        for (kind, src) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
            let Ok(s) = gl.create_shader(kind) else { continue };
            gl.shader_source(s, src);
            gl.compile_shader(s);
            gl.attach_shader(program, s);
            shaders.push(s);
        }
        for (k, name) in inputs.iter().enumerate() {
            gl.bind_attrib_location(program, k as u32, name);
        }
        gl.link_program(program);
        for s in shaders.drain(..) {
            gl.detach_shader(program, s);
            gl.delete_shader(s);
        }
        if !gl.get_program_link_status(program) {
            eprintln!("3D: {}", gl.get_program_info_log(program)); // a broken shader; the view says the card cannot
            gl.delete_program(program);
            return None;
        }
        Some(program)
    }
}

/// A piece of the world in 3D on the graphics card (`world/view3d`): its faces (`world/solid.rs`: 16 bytes each,
/// in the order of `Mesh::counts`; the card makes each one's six corners), the shapes of its models' faces, its blocks'
/// pictures as one array with their smaller levels, the program that draws it, and a picture of the view's size with depth that it is drawn in and then copied onto the
/// window (the window has no depth of its own: that would cost its whole size for as long as Modivi runs). All of it
/// goes when this does.
pub struct Scene3d {
    gl: std::sync::Arc<glow::Context>,
    prog: Prog,
    pictures: glow::Texture,
    quads: glow::Texture,
    sky: Option<(glow::Program, glow::VertexArray)>, // none: only the haze's colour
    vao: glow::VertexArray,
    buffer: glow::Buffer,
    corners: glow::Buffer, // `CORNERS`, in the vertex array
    counts: [i32; 6],
    target: Option<(glow::Framebuffer, [glow::Renderbuffer; 2], [i32; 2])>,
    caps: Option<(glow::Buffer, [i32; 2])>, // what a height cut goes through: the land's faces, water's
    inside: Option<(glow::Buffer, i32)>,    // the frame's walls and the blocks shown in it (`View3d::clip`)
    clip: Option<[[f32; 3]; 2]>,            // as the last frame had it
    things: Option<Things>,
    areas: Option<super::areas::Areas>,
    ghosts: Option<super::ghost::Ghosts>, // made when first asked for
    no_ghosts: bool,                      // the card cannot
    fancy: Option<Fancy>,
    cells: Option<(Vec<u8>, [u32; 3])>, // what the beautiful look is made of, till it is first drawn
    no_fancy: bool,                     // the card cannot
    far: Option<(glow::Buffer, Vec<FarPart>)>, // the far land's cubes (`world/far.rs`), each ring's part of them
    clock: Option<(glow::Query, bool)>, // a timer of the graphics card (desktop OpenGL), and whether it runs
    pub drawn_ns: Option<u64>,          // how long the card took for the last frame timed
}

impl Scene3d {
    /// The mesh on the card; None where the window's OpenGL is too old for it (2.1, ES 2) or something failed.
    /// `counts`: how many faces of each sort there are (`world::solid::Mesh::counts`). `quads`: the shapes of models'
    /// faces, 20 numbers each (`world::model::Quad`), at most 65536. `pictures`: their levels (16 × 16 pixels down to
    /// 1 × 1, RGBA, the pictures one after another) and how many. `old`: the scene of the square before, whose programs,
    /// pictures drawn in and the beautiful look's maps this one takes over: made anew, they cost the frame of the swap tens
    /// of milliseconds on a laptop's own card, and more memory each time.
    pub fn new(gl: &std::sync::Arc<glow::Context>, faces: &[u8], counts: [usize; 6], quads: &[[i16; 20]], (levels, layers): (&[Vec<u8>], usize), old: Option<Scene3d>) -> Option<Scene3d> {
        let version = eframe::egui_glow::ShaderVersion::get(gl);
        let sizes = levels.len() == LEVELS && levels.iter().enumerate().all(|(k, l)| l.len() == layers * (16 >> k) * (16 >> k) * 4);
        let count = faces.len() / 16;
        if !version.is_new_shader_interface() || count > i32::MAX as usize || counts.iter().sum::<usize>() != count || layers == 0 || !sizes {
            return None;
        }
        let mut scene = match old {
            Some(s) => s,
            None => Scene3d::made(gl, &version)?,
        };
        // SAFETY: the window's context is current on this thread (egui paints here); the mesh is as checked above.
        unsafe { scene.fill(faces, counts, quads, (levels, layers)) };
        Some(scene)
    }

    /// What a scene keeps from square to square, with no square in it yet: the programs, the vertex array and buffer, the
    /// textures the pictures and the models' shapes go to.
    fn made(gl: &std::sync::Arc<glow::Context>, version: &eframe::egui_glow::ShaderVersion) -> Option<Scene3d> {
        // GLSL 1.40 on desktop (also the 4.1 core of macOS), 3.00 on ES: the versions egui's own shaders use there.
        let head = format!("{}{}", version.version_declaration(), if version.is_embedded() { "precision highp float;\nprecision mediump sampler2DArray;\nprecision highp isampler2D;\n" } else { "" });
        let (vs, fs) = (format!("{head}{SHADE_LIGHT}{SHADE_FACES}"), format!("{head}{SHADE_PICTURES}"));
        // SAFETY: the window's context is current on this thread (egui paints here); every object made is either kept
        // in the scene, which deletes it on drop, or deleted here before returning.
        unsafe {
            let mut m = Making::new(gl);
            let program = m.program(&vs, &fs, &ATTRIBUTES)?;
            gl.use_program(Some(program));
            gl.uniform_1_i32(gl.get_uniform_location(program, "u_pictures").as_ref(), 0);
            gl.uniform_1_i32(gl.get_uniform_location(program, "u_quads").as_ref(), 1);
            let (vao, buffer, corners, pictures, shapes) = (m.array()?, m.buffer()?, m.buffer()?, m.texture()?, m.texture()?);
            m.keep();
            // egui's own vertex array is bound: ours first, so that nothing of ours goes into egui's.
            gl.bind_vertex_array(Some(vao));
            for k in 0..ATTRIBUTES.len() as u32 {
                gl.enable_vertex_attrib_array(k);
                gl.vertex_attrib_divisor(k, 1); // a face is one instance of its corners
            }
            // The corners' order stays with the vertex array (not unbound while it is bound).
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(corners));
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, &CORNERS.map(u16::to_ne_bytes).concat(), glow::STATIC_DRAW);
            gl.bind_vertex_array(None);
            let sky = shaders(gl, &format!("{head}{}", SHADE_SKY[0]), &format!("{head}{}", SHADE_SKY[1]), &[]).and_then(|p| match gl.create_vertex_array() {
                Ok(v) => Some((p, v)),
                Err(_) => {
                    gl.delete_program(p);
                    None
                }
            });
            let clock = if version.is_embedded() { None } else { gl.create_query().ok().map(|q| (q, false)) };
            let prog = Prog::new(gl, program, &["u_matrix", "u_cut", "u_scale", "u_shift", "u_target", "u_reach", "u_back", "u_top", "u_hole", "u_day", "u_least", "u_wind", "u_eye", "u_sides", "u_lo", "u_hi"]);
            Some(Scene3d { gl: gl.clone(), prog, pictures, quads: shapes, sky, vao, buffer, corners, counts: [0; 6], target: None, caps: None, inside: None, clip: None, things: None, areas: None, ghosts: None, no_ghosts: false, fancy: None, cells: None, no_fancy: false, far: None, clock, drawn_ns: None })
        }
    }

    /// The square's own on the card, in place of the one before's: its faces, its pictures, the shapes of its models'
    /// faces. What else was of the square before goes; the frame of «Изучить» stays till it is put anew (it is, once its
    /// place changed).
    ///
    /// # Safety
    /// The window's context is current; the mesh is as `new` checks it.
    unsafe fn fill(&mut self, faces: &[u8], counts: [usize; 6], quads: &[[i16; 20]], (levels, layers): (&[Vec<u8>], usize)) {
        let gl = self.gl.clone();
        // SAFETY: as the function's own; the objects are the scene's own, what is deleted is no longer drawn.
        unsafe {
            // The pictures, each repeated over a joined face; pixels sharp up close (as in the game), the smaller levels far
            // away.
            gl.active_texture(glow::TEXTURE0);
            make_pages(&gl, self.pictures, layers);
            put_pictures(&gl, levels, 0);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, None);
            // The shapes of models' faces: a table of numbers the vertex shader reads, 256 shapes a row.
            let mut table: Vec<u8> = quads.iter().flatten().flat_map(|v| v.to_ne_bytes()).collect();
            let rows = quads.len().div_ceil(256).clamp(1, 256);
            table.resize(rows * 256 * 40, 0);
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.quads));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA16I as i32, 256 * 5, rows as i32, 0, glow::RGBA_INTEGER, glow::SHORT, glow::PixelUnpackData::Slice(Some(&table)));
            for (key, value) in [(glow::TEXTURE_MIN_FILTER, glow::NEAREST), (glow::TEXTURE_MAG_FILTER, glow::NEAREST), (glow::TEXTURE_MAX_LEVEL, 0)] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, key, value as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.active_texture(glow::TEXTURE0);
            // Binding a buffer to ARRAY_BUFFER changes no vertex array: egui's, bound now, stays as it is.
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, faces, glow::STATIC_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            self.counts = counts.map(|c| c as i32);
            for buffer in [self.far.take().map(|f| f.0), self.caps.take().map(|c| c.0)].into_iter().flatten() {
                gl.delete_buffer(buffer);
            }
            if let Some(a) = self.areas.take() {
                a.free(&gl);
            }
        }
        if let Some(t) = self.things.as_mut() {
            t.count = 0;
        }
        self.cells = None;
        if let Some(f) = self.fancy.as_mut() {
            f.redraw(); // its shadows are of the square before
        }
        // What the card could not make for the square before, it tries again for this one, as when each square had a
        // scene of its own: one picture it could not draw in (F2's, twice the view's size) does not keep the beautiful
        // look off till the 3D view closes.
        (self.no_fancy, self.no_ghosts) = (false, false);
    }

    /// Draws the scene into `info`'s rectangle of the window; `screen`: the window's framebuffer
    /// (`egui_glow::Painter::intermediate_fbo`).
    pub fn paint(&mut self, info: &eframe::egui::PaintCallbackInfo, view: &View3d, lods: Option<&Lods>, screen: Option<glow::Framebuffer>) {
        let vp = info.viewport_in_pixels();
        self.paint_in([vp.left_px, vp.from_bottom_px, vp.width_px, vp.height_px], view, lods, screen);
    }

    /// The view as a picture of `w` by `h` pixels (RGBA, from the top): drawn apart from the window.
    pub fn picture(&mut self, [w, h]: [i32; 2], view: &View3d, lods: Option<&Lods>, screen: Option<glow::Framebuffer>) -> Option<Vec<u8>> {
        let gl = self.gl.clone();
        // SAFETY: as `paint`; what is made here is deleted, the window's framebuffer bound again.
        unsafe {
            let most = gl.get_parameter_i32(glow::MAX_RENDERBUFFER_SIZE);
            if w < 1 || h < 1 || w > most || h > most {
                return None;
            }
            let mut m = Making::new(&gl);
            let (fbo, color) = (m.frame()?, m.render()?);
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(color));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, w, h);
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(color));
            let whole = gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            let mut raw = None;
            if whole {
                let mut clip = [0; 4];
                gl.get_parameter_i32_slice(glow::SCISSOR_BOX, &mut clip);
                gl.scissor(0, 0, w, h);
                self.paint_in([0, 0, w, h], view, lods, Some(fbo));
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
                let mut px = vec![0u8; (w * h * 4) as usize];
                gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
                gl.read_pixels(0, 0, w, h, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut px)));
                gl.pixel_store_i32(glow::PACK_ALIGNMENT, 4);
                gl.scissor(clip[0], clip[1], clip[2], clip[3]);
                // From the bottom, as OpenGL has it.
                let row = (w * 4) as usize;
                let mut out = Vec::with_capacity(px.len());
                for r in px.chunks_exact(row).rev() {
                    out.extend(r.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2], 255]));
                }
                raw = Some(out);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, screen);
            drop(m);
            // What was made for its size is not the window's.
            self.drop_target();
            raw
        }
    }

    /// Draws the scene into a rectangle (left, bottom, width, height) of a framebuffer.
    fn paint_in(&mut self, [left, bottom, w, h]: [i32; 4], view: &View3d, lods: Option<&Lods>, screen: Option<glow::Framebuffer>) {
        let View3d { matrix, sky, fade, deep, wet, top, eye, origin, hole, tiles, day, time, wind, sight, beauty, areas, strong, clip, ghosts, bare } = view;
        let deep = *deep;
        if *clip != self.clip {
            self.clip = *clip;
            if let Some(f) = self.fancy.as_mut() {
                f.redraw(); // its shadows are of what is shown
            }
        }
        if w <= 0 || h <= 0 {
            return;
        }
        let gl = self.gl.clone();
        // SAFETY: called from egui's paint callback, with the window's context current; what is bound and switched
        // here is put back before returning, but for what egui sets again itself after a callback (its program,
        // vertex array, viewport, blending, scissor test).
        unsafe {
            if let Some((q, running)) = self.clock.as_mut()
                && *running
                && gl.get_query_parameter_u32(*q, glow::QUERY_RESULT_AVAILABLE) != 0
            {
                self.drawn_ns = Some(gl.get_query_parameter_u64(*q, glow::QUERY_RESULT));
                *running = false;
            }
            let timing = self.clock.as_mut().filter(|(_, running)| !*running).map(|(q, running)| {
                *running = true;
                *q
            });
            if let Some(q) = timing {
                gl.begin_query(glow::TIME_ELAPSED, q);
            }
            // The beautiful look, where it is asked for and the card can.
            if beauty.is_none() {
                (self.fancy, self.cells) = (None, None); // switched on again, the square is made anew
            } else if self.fancy.is_none() && !self.no_fancy {
                let (cells, size) = self.cells.take().unwrap_or((Vec::new(), [1; 3]));
                self.fancy = Fancy::new(&gl, SHADE_FACES, &ATTRIBUTES, &cells, size);
                self.no_fancy = self.fancy.is_none();
            }
            let fancy_target = self.fancy.as_mut().filter(|_| beauty.is_some()).and_then(|f| f.target(w, h));
            if beauty.is_some() && fancy_target.is_none() {
                (self.fancy, self.no_fancy) = (None, true); // the card cannot draw in such a picture
            }
            let beauty = beauty.filter(|_| self.fancy.is_some());
            if let Some(b) = &beauty {
                self.drop_target();
                self.maps(b, *top, deep, *time);
            }
            if beauty.is_none() {
                if self.target.is_some_and(|t| t.2 != [w, h]) {
                    self.drop_target();
                }
                if self.target.is_none() {
                    self.target = self.make_target(w, h);
                }
            }
            let Some(fbo) = fancy_target.or(self.target.map(|t| t.0)) else {
                if timing.is_some() {
                    gl.end_query(glow::TIME_ELAPSED);
                }
                gl.bind_framebuffer(glow::FRAMEBUFFER, screen);
                return;
            };
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.viewport(0, 0, w, h);
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::BLEND);
            gl.color_mask(true, true, true, true);
            let back = sky.back;
            gl.clear_color(back[0], back[1], back[2], 1.0);
            gl.depth_mask(true);
            let reversed = depth_reversed();
            clip_control(reversed);
            gl.clear_depth_f32(if reversed { 0.0 } else { 1.0 });
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            if let Some((program, vao)) = self.sky {
                gl.disable(glow::DEPTH_TEST);
                gl.disable(glow::CULL_FACE);
                gl.use_program(Some(program));
                let at = |n: &str| gl.get_uniform_location(program, n);
                gl.uniform_3_f32_slice(at("u_ways").as_ref(), sky.ways.as_flattened());
                gl.uniform_3_f32_slice(at("u_sky").as_ref(), &sky.top);
                gl.uniform_3_f32_slice(at("u_back").as_ref(), &back);
                gl.uniform_3_f32_slice(at("u_sun").as_ref(), &day.sun);
                gl.uniform_3_f32_slice(at("u_axis").as_ref(), &day.axis);
                gl.uniform_4_f32_slice(at("u_glow").as_ref(), &day.glow);
                gl.uniform_3_f32_slice(at("u_bodies").as_ref(), &day.bodies);
                gl.bind_vertex_array(Some(vao));
                gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            }
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(if reversed { glow::GEQUAL } else { glow::LEQUAL }); // a model's later face over its earlier one, as the game has them
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::BACK);
            gl.front_face(glow::CCW);
            let beautiful = self.fancy.as_ref().filter(|_| beauty.is_some());
            let prog = beautiful.map_or(&self.prog, |f| &f.faces);
            gl.use_program(Some(prog.program));
            gl.uniform_matrix_4_f32_slice(prog.at("u_matrix"), false, matrix);
            if let (Some(f), Some(b)) = (beautiful, &beauty) {
                gl.uniform_1_i32(prog.at("u_pictures"), 0);
                gl.uniform_1_i32(prog.at("u_quads"), 1);
                f.bind(prog);
                lights(&gl, &|n| prog.at(n), f, b, *eye, sky);
                gl.uniform_3_f32_slice(prog.at("u_skies"), &sky.top);
                gl.uniform_matrix_4_f32_slice(prog.at("u_above"), false, &f.above);
                gl.uniform_4_f32(prog.at("u_weather"), b.grey, b.rain, b.snow, 0.0);
                gl.uniform_2_f32(prog.at("u_drift"), b.drift[0], b.drift[1]);
                gl.uniform_2_f32(prog.at("u_wet"), b.wet, if b.dives { 1.0 } else { 0.0 });
            }
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(self.pictures));
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.quads));
            gl.active_texture(glow::TEXTURE0);
            let u = |n: &str| prog.at(n);
            gl.uniform_3_f32_slice(u("u_eye"), eye);
            gl.uniform_2_f32(u("u_sides"), 0.0, 0.0);
            gl.uniform_1_f32(u("u_cut"), 0.1);
            gl.uniform_3_f32(u("u_scale"), 1.0, 1.0, 1.0);
            gl.uniform_3_f32(u("u_shift"), 0.0, 0.0, 0.0);
            gl.uniform_2_f32(u("u_target"), fade[0], fade[1]);
            gl.uniform_1_f32(u("u_reach"), fade[2]);
            gl.uniform_3_f32(u("u_back"), back[0], back[1], back[2]);
            gl.uniform_1_f32(u("u_top"), top.map_or(1e9, |t| t + 0.01));
            gl.uniform_4_f32(u("u_hole"), 1.0, 1.0, -1.0, -1.0);
            clipped(&gl, &u, *clip);
            gl.uniform_4_f32(u("u_day"), day.tone[0], day.tone[1], day.tone[2], day.light);
            gl.uniform_1_f32(u("u_least"), day.least);
            gl.uniform_2_f32(u("u_wind"), *time, *wind);
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            let counts = self.counts;
            let at: [i32; 6] = std::array::from_fn(|k| counts[..k].iter().sum());
            for k in if deep { &[0, 3][..] } else { &[0] } {
                self.faces(at[*k], counts[*k]);
                // Plants: one picture for both sides, as the game draws them.
                gl.disable(glow::CULL_FACE);
                self.faces(at[k + 1], counts[k + 1]);
                gl.enable(glow::CULL_FACE);
            }
            // What a height cut goes through.
            let caps = self.caps.filter(|_| top.is_some());
            if let Some((buffer, n)) = caps {
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
                self.faces(0, n[0]);
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            }
            self.inside(&u, *clip);
            // The far land: the same faces, each ring's scaled to its cubes and put where the ring is; its pieces in sight.
            if let Some((buffer, parts)) = self.far.as_ref().filter(|_| top.is_none()) {
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(*buffer));
                for part in parts {
                    gl.uniform_3_f32(u("u_scale"), part.scale[0], part.scale[1], part.scale[2]);
                    gl.uniform_3_f32(u("u_shift"), part.shift[0], part.shift[1], part.shift[2]);
                    let placed = |c: [f32; 3]| std::array::from_fn(|k| c[k] * part.scale[k] + part.shift[k]);
                    for (first, count, [lo, hi]) in &part.pieces {
                        if !out_of_sight(matrix, placed(*lo), placed(*hi)) {
                            self.faces(*first, *count);
                        }
                    }
                }
                gl.uniform_3_f32(u("u_scale"), 1.0, 1.0, 1.0);
                gl.uniform_3_f32(u("u_shift"), 0.0, 0.0, 0.0);
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            }
            // The far land's tiles, each scaled to its cells and put in its place, with their own pictures.
            if let Some((l, pictures)) = lods.filter(|_| top.is_none() && !tiles.is_empty()).and_then(|l| Some((l, l.pictures?))) {
                gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(pictures));
                gl.uniform_4_f32(u("u_hole"), hole[0], hole[1], hole[2], hole[3]);
                for t in tiles.iter().filter_map(|k| l.tiles.get(k)) {
                    gl.uniform_3_f32(u("u_scale"), t.cell, t.cell, t.cell);
                    gl.uniform_3_f32(u("u_shift"), t.at[0] - origin[0], t.at[1] - origin[1], t.at[2] - origin[2]);
                    gl.bind_buffer(glow::ARRAY_BUFFER, Some(t.buffer));
                    self.faces(0, t.count);
                }
                gl.uniform_4_f32(u("u_hole"), 1.0, 1.0, -1.0, -1.0);
                gl.uniform_3_f32(u("u_scale"), 1.0, 1.0, 1.0);
                gl.uniform_3_f32(u("u_shift"), 0.0, 0.0, 0.0);
                gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(self.pictures));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            }
            // What is not blocks: seen from both sides, over the land, under water.
            if let Some(t) = self.things.as_ref().filter(|t| t.count > 0) {
                gl.disable(glow::CULL_FACE);
                let program = t.fancy.filter(|_| beautiful.is_some()).unwrap_or(t.program);
                gl.use_program(Some(program));
                let at = |n: &str| gl.get_uniform_location(program, n);
                if let (Some(f), Some(b)) = (beautiful, &beauty) {
                    gl.uniform_1_i32(at("u_shadow").as_ref(), 4);
                    for (name, v) in things_lit(f, b, *eye, sky) {
                        match v {
                            Value::Matrix(m) => gl.uniform_matrix_4_f32_slice(at(name).as_ref(), false, &m),
                            Value::Three(v) => gl.uniform_3_f32_slice(at(name).as_ref(), &v),
                            Value::Four(v) => gl.uniform_4_f32_slice(at(name).as_ref(), &v),
                        }
                    }
                }
                gl.uniform_matrix_4_f32_slice(at("u_matrix").as_ref(), false, matrix);
                gl.uniform_2_f32(at("u_target").as_ref(), fade[0], fade[1]);
                gl.uniform_1_f32(at("u_reach").as_ref(), fade[2]);
                gl.uniform_3_f32(at("u_back").as_ref(), back[0], back[1], back[2]);
                gl.uniform_1_f32(at("u_top").as_ref(), top.map_or(1e9, |t| t + 0.5));
                gl.uniform_4_f32(at("u_day").as_ref(), day.tone[0], day.tone[1], day.tone[2], day.light);
                gl.uniform_1_f32(at("u_least").as_ref(), day.least);
                gl.uniform_2_f32(at("u_sheet").as_ref(), t.size[0], t.size[1]);
                gl.uniform_1_f32(at("u_time").as_ref(), *time);
                gl.uniform_3_f32_slice(at("u_right").as_ref(), &sight[0]);
                gl.uniform_3_f32_slice(at("u_up").as_ref(), &sight[1]);
                gl.uniform_1_i32(at("u_pictures").as_ref(), 2);
                gl.active_texture(glow::TEXTURE2);
                gl.bind_texture(glow::TEXTURE_2D, Some(t.sheet));
                gl.bind_vertex_array(Some(t.vao));
                gl.draw_arrays_instanced(glow::TRIANGLES, 0, 6, t.count);
                gl.bind_texture(glow::TEXTURE_2D, None);
                gl.active_texture(glow::TEXTURE0);
                gl.enable(glow::CULL_FACE);
                gl.use_program(Some(prog.program));
                gl.bind_vertex_array(Some(self.vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            }
            // Where monsters can appear: on the floors drawn, under water and what is see-through.
            if let Some(a) = &self.areas
                && *areas != 0
            {
                a.draw(&gl, (matrix, *eye), *fade, *top, (*areas, *strong, deep));
                gl.use_program(Some(prog.program));
                gl.bind_vertex_array(Some(self.vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            }
            // The water shows what is behind it and over it.
            if let Some(f) = beautiful {
                f.copy();
            }
            if counts[2] + counts[5] + caps.map_or(0, |c| c.1[1]) > 0 {
                // See-through over the land, without hiding each other: blended, depth not written. The picture's
                // alpha stays whole (it is copied onto the window as it is).
                gl.enable(glow::BLEND);
                gl.blend_func_separate(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA, glow::ZERO, glow::ONE);
                gl.depth_mask(false);
                gl.uniform_1_f32(u("u_cut"), 0.0);
                if top.is_none() && !*wet && !*bare {
                    gl.uniform_2_f32(u("u_sides"), hole[2], hole[3]);
                }
                if *wet {
                    gl.disable(glow::CULL_FACE); // its top is seen from under it
                }
                self.faces(at[2], counts[2]);
                if deep {
                    self.faces(at[5], counts[5]);
                }
                if let Some((buffer, n)) = caps {
                    gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
                    self.faces(n[0], n[1]);
                }
                gl.depth_mask(true);
            }
            // «Где строить портал»: over all, the land hiding it.
            if !ghosts.is_empty() && self.ghosts.is_none() && !self.no_ghosts {
                let version = eframe::egui_glow::ShaderVersion::get(&gl);
                let head = format!("{}{}", version.version_declaration(), if version.is_embedded() { "precision highp float;
" } else { "" });
                self.ghosts = super::ghost::Ghosts::new(&gl, &head);
                self.no_ghosts = self.ghosts.is_none();
            }
            if let Some(g) = self.ghosts.as_ref().filter(|_| !ghosts.is_empty()) {
                g.draw(&gl, matrix, ghosts);
            }
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, None);
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.active_texture(glow::TEXTURE0);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            clip_control(false);
            gl.clear_depth_f32(1.0);
            // Onto the window, inside the clip egui set (the scissor box is still its).
            if let (Some(f), Some(b)) = (beautiful, &beauty) {
                f.whole(screen, [left, bottom, w, h], (matrix, *eye), b, day, back, *time, top.is_some());
            } else {
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fbo));
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, screen);
                gl.enable(glow::SCISSOR_TEST);
                gl.blit_framebuffer(0, 0, w, h, left, bottom, left + w, bottom + h, glow::COLOR_BUFFER_BIT, glow::NEAREST);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, screen);
            if timing.is_some() {
                gl.end_query(glow::TIME_ELAPSED);
            }
        }
    }

    /// The box's light and what closes its cells, for the beautiful look: a byte a cell, a column's one after another.
    pub fn set_cells(&mut self, cells: Vec<u8>, size: [u32; 3]) {
        match self.fancy.as_mut() {
            Some(f) => f.set_cells(&cells, size),
            None => self.cells = Some((cells, size)),
        }
    }

    /// Puts «Где могут появиться монстры» on the card (`areas.rs`), in place of what was there: the cells the sky's air
    /// reaches first (`shallow` of them), then those deep under the land.
    pub fn set_areas(&mut self, cells: &[[u16; 4]], shallow: usize) {
        let gl = self.gl.clone();
        let version = eframe::egui_glow::ShaderVersion::get(&gl);
        let head = format!("{}{}", version.version_declaration(), if version.is_embedded() { "precision highp float;
precision highp int;
" } else { "" });
        // SAFETY: on the window's thread with its context current (egui's paint callback); the old layer is deleted once
        // replaced, the new one with the scene.
        unsafe {
            if let Some(old) = self.areas.take() {
                old.free(&gl);
            }
            self.areas = super::areas::Areas::new(&gl, &head, cells, shallow);
        }
    }

    /// Whether the card cannot show the beautiful look: found out once it was asked for.
    pub fn plain_only(&self) -> bool {
        self.no_fancy
    }

    /// What the sun does not see, and the sky: drawn where they changed.
    ///
    /// # Safety
    /// The window's context is current.
    unsafe fn maps(&mut self, b: &Beauty, top: Option<f32>, deep: bool, time: f32) {
        let gl = self.gl.clone();
        let Some(mut f) = self.fancy.take() else { return };
        let me = &*self;
        f.maps(b.light, top, deep, |m| {
            // SAFETY: as the function's own; what is bound here `paint` binds anew after.
            unsafe {
                gl.disable(glow::BLEND);
                gl.disable(glow::CULL_FACE);
                gl.depth_func(glow::LEQUAL);
                gl.use_program(Some(me.prog.program));
                let u = |n: &str| me.prog.at(n);
                gl.uniform_matrix_4_f32_slice(u("u_matrix"), false, m);
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(me.pictures));
                gl.active_texture(glow::TEXTURE1);
                gl.bind_texture(glow::TEXTURE_2D, Some(me.quads));
                gl.active_texture(glow::TEXTURE0);
                gl.uniform_1_f32(u("u_cut"), 0.5);
                gl.uniform_3_f32(u("u_scale"), 1.0, 1.0, 1.0);
                gl.uniform_3_f32(u("u_shift"), 0.0, 0.0, 0.0);
                gl.uniform_1_f32(u("u_reach"), 1e9);
                gl.uniform_1_f32(u("u_top"), top.map_or(1e9, |t| t + 0.01));
                gl.uniform_4_f32(u("u_hole"), 1.0, 1.0, -1.0, -1.0);
                clipped(&gl, &u, me.clip);
                gl.uniform_2_f32(u("u_wind"), 0.0, 0.0);
                gl.bind_vertex_array(Some(me.vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(me.buffer));
                let at: [i32; 6] = std::array::from_fn(|k| me.counts[..k].iter().sum());
                // Plants shade nothing: a meadow would be dark all over, and the land past the square is without them.
                for k in if deep { &[0, 3][..] } else { &[0] } {
                    me.faces(at[*k], me.counts[*k]);
                }
                if let Some((buffer, n)) = me.caps.filter(|_| top.is_some()) {
                    gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
                    me.faces(0, n[0]);
                    gl.bind_buffer(glow::ARRAY_BUFFER, Some(me.buffer));
                }
                me.inside(&u, me.clip);
                if let Some(t) = me.things.as_ref().filter(|t| t.count > 0) {
                    gl.use_program(Some(t.program));
                    let at = |n: &str| gl.get_uniform_location(t.program, n);
                    gl.uniform_matrix_4_f32_slice(at("u_matrix").as_ref(), false, m);
                    gl.uniform_1_f32(at("u_reach").as_ref(), 1e9);
                    gl.uniform_1_f32(at("u_top").as_ref(), top.map_or(1e9, |t| t + 0.5));
                    gl.uniform_2_f32(at("u_sheet").as_ref(), t.size[0], t.size[1]);
                    gl.uniform_1_f32(at("u_time").as_ref(), time);
                    gl.uniform_1_i32(at("u_pictures").as_ref(), 2);
                    gl.active_texture(glow::TEXTURE2);
                    gl.bind_texture(glow::TEXTURE_2D, Some(t.sheet));
                    gl.active_texture(glow::TEXTURE0);
                    gl.bind_vertex_array(Some(t.vao));
                    gl.draw_arrays_instanced(glow::TRIANGLES, 0, 6, t.count);
                }
            }
        });
        self.fancy = Some(f);
    }

    /// Puts what lives and lies there on the card: its faces (`world/mob/place.rs`), and the sheet of their pictures.
    pub fn set_things(&mut self, faces: &[u8], sheet: &[u8], size: [u32; 2]) {
        let gl = self.gl.clone();
        let count = faces.len() / THING as usize;
        if count == 0 || sheet.len() != (size[0] * size[1] * 4) as usize || !faces.len().is_multiple_of(THING as usize) {
            return;
        }
        if self.things.is_none() {
            // SAFETY: on the window's thread with its context current (egui's paint callback).
            self.things = unsafe { Things::new(&gl) };
        }
        let Some(t) = self.things.as_mut() else { return };
        // SAFETY: as above; the texture and the buffer are the scene's own, the pixels and the faces all there.
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(t.sheet));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, size[0] as i32, size[1] as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(sheet)));
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(t.buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, faces, glow::STATIC_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
        }
        (t.size, t.count) = (size.map(|v| v as f32), count as i32);
    }

    /// Puts the frame's inside on the card (`world::room::Room::inside`), in place of what was there.
    pub fn set_inside(&mut self, faces: &[u8]) {
        let gl = &self.gl;
        // SAFETY: as `set_far`.
        unsafe {
            let buffer = match self.inside.take() {
                Some((b, _)) => b,
                None => match gl.create_buffer() {
                    Ok(b) => b,
                    Err(_) => return,
                },
            };
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, faces, glow::DYNAMIC_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            self.inside = Some((buffer, (faces.len() / 16) as i32));
        }
    }

    /// The frame's inside, where it is hidden: drawn with nothing hidden, the scene's faces bound again after.
    ///
    /// # Safety
    /// The window's context is current, a program of faces in use with its vertex array bound.
    unsafe fn inside<'p>(&self, u: &dyn Fn(&str) -> Option<&'p glow::UniformLocation>, clip: Option<[[f32; 3]; 2]>) {
        let (Some(_), Some((buffer, n))) = (clip, self.inside) else { return };
        // SAFETY: as the function's own.
        unsafe {
            clipped(&self.gl, u, None);
            self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            self.faces(0, n);
            self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            clipped(&self.gl, u, clip);
        }
    }

    /// Puts what a height cut goes through on the card: faces as `world/solid.rs` makes them, `land` of them the land's, the
    /// rest water's.
    pub fn set_caps(&mut self, faces: &[u8], land: usize) {
        let gl = &self.gl;
        // SAFETY: as `set_far`.
        unsafe {
            let buffer = match self.caps.take() {
                Some((b, _)) => b,
                None => match gl.create_buffer() {
                    Ok(b) => b,
                    Err(_) => return,
                },
            };
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, faces, glow::DYNAMIC_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            self.caps = Some((buffer, [land as i32, (faces.len() / 16 - land) as i32]));
        }
    }

    /// Shows other frames of the pictures that move: each one's number and its levels (16 × 16 pixels down to 1 × 1, one
    /// after another, RGBA).
    pub fn animate(&mut self, frames: &[(u16, &[u8])]) {
        let gl = &self.gl;
        // SAFETY: on the window's thread with its context current (egui's paint callback); the texture is the scene's own,
        // each level's part is inside it and its pixels are all there.
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(self.pictures));
            for (layer, all) in frames {
                let mut from = 0;
                let mut levels = Vec::with_capacity(LEVELS);
                for k in 0..LEVELS {
                    let one = (PIXELS >> k) * (PIXELS >> k) * 4;
                    let Some(part) = all.get(from..from + one) else { break };
                    levels.push(part.to_vec());
                    from += one;
                }
                if levels.len() == LEVELS {
                    put_pictures(gl, &levels, *layer as usize);
                }
            }
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, None);
        }
    }

    /// Puts the far land's cubes on the card (faces as `world/solid.rs` makes them), in place of the ones there.
    pub fn set_far(&mut self, faces: &[u8], parts: Vec<FarPart>) {
        let gl = self.gl.clone();
        // SAFETY: on the window's thread with its context current (egui's paint callback); the old buffer is deleted
        // once replaced, the new one kept until the scene goes. Our own vertex array is not bound here: binding a
        // buffer to ARRAY_BUFFER changes no vertex array.
        unsafe {
            if let Some((old, _)) = self.far.take() {
                gl.delete_buffer(old);
            }
            if faces.is_empty() || faces.len() / 16 > i32::MAX as usize {
                return;
            }
            let Ok(buffer) = gl.create_buffer() else { return };
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, faces, glow::STATIC_DRAW);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            self.far = Some((buffer, parts));
        }
    }

    /// Draws `count` faces from face `first`: each an instance of four corners in two triangles, its record read from where
    /// it lies.
    ///
    /// # Safety
    /// The window's context is current, the scene's vertex array and buffer bound.
    unsafe fn faces(&self, first: i32, count: i32) {
        if count <= 0 {
            return;
        }
        let gl = &self.gl;
        // The corner (u16 × 3), the size less one (u8 × 2), the side with its turns (u8), the bottom and top (u8), the
        // picture (u16), the colour (u8 × 4, as 0..1): `world/solid.rs`'s `FACE`.
        let at = first * 16;
        // SAFETY: as the function's own; the pointers are offsets into the bound buffer, inside it.
        unsafe {
            for (k, (n, ty, norm, off)) in [(3, glow::UNSIGNED_SHORT, false, 0), (2, glow::UNSIGNED_BYTE, false, 6), (1, glow::UNSIGNED_BYTE, false, 8), (1, glow::UNSIGNED_BYTE, false, 9), (1, glow::UNSIGNED_SHORT, false, 10), (4, glow::UNSIGNED_BYTE, true, 12)].into_iter().enumerate() {
                gl.vertex_attrib_pointer_f32(k as u32, n, ty, norm, 16, at + off);
            }
            gl.draw_elements_instanced(glow::TRIANGLES, CORNERS.len() as i32, glow::UNSIGNED_SHORT, 0, count);
        }
    }

    /// The picture with depth that the scene is drawn in, `w` × `h` pixels.
    ///
    /// # Safety
    /// The window's context is current.
    unsafe fn make_target(&self, w: i32, h: i32) -> Option<(glow::Framebuffer, [glow::Renderbuffer; 2], [i32; 2])> {
        let gl = &self.gl;
        // SAFETY: as the function's own; what is made is returned, or deleted when the picture is not complete.
        unsafe {
            let mut m = Making::new(gl);
            let (fbo, color, depth) = (m.frame()?, m.render()?, m.render()?);
            for (rb, format) in [(color, glow::RGBA8), (depth, if depth_reversed() { glow::DEPTH_COMPONENT32F } else { glow::DEPTH_COMPONENT24 })] {
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(rb));
                gl.renderbuffer_storage(glow::RENDERBUFFER, format, w, h);
            }
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(color));
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, Some(depth));
            let complete = gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            if complete {
                m.keep();
            }
            complete.then_some((fbo, [color, depth], [w, h]))
        }
    }

    fn drop_target(&mut self) {
        if let Some((fbo, [color, depth], _)) = self.target.take() {
            // SAFETY: the scene is used and dropped only on the window's thread, where its context is current.
            unsafe {
                self.gl.delete_framebuffer(fbo);
                self.gl.delete_renderbuffer(color);
                self.gl.delete_renderbuffer(depth);
            }
        }
    }
}

/// A value for a program.
enum Value {
    Matrix([f32; 16]),
    Three([f32; 3]),
    Four([f32; 4]),
}

/// The sky's own light on the land: its colour, a little towards white.
fn ambient(sky: &Sky) -> [f32; 3] {
    let m = sky.top.iter().fold(0.05f32, |a, b| a.max(*b));
    sky.top.map(|v| 0.62 + 0.38 * v / m)
}

/// What the beautiful look's light needs, for what is not blocks.
fn things_lit(f: &Fancy, b: &Beauty, eye: [f32; 3], sky: &Sky) -> Vec<(&'static str, Value)> {
    vec![
        ("u_light", Value::Matrix(f.light)),
        ("u_sun", Value::Four([b.light[0], b.light[1], b.light[2], b.shadows])),
        ("u_size", Value::Three(f.known())),
        ("u_ambient", Value::Three(ambient(sky))),
        ("u_eye", Value::Three(eye)),
        ("u_weather", Value::Four([b.grey, b.rain, b.snow, 0.0])),
        ("u_dive", Value::Four([if b.dives { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0])),
    ]
}

/// The same for the land's program, in use.
///
/// # Safety
/// The window's context is current, the program in use.
unsafe fn lights<'a>(gl: &glow::Context, at: &dyn Fn(&str) -> Option<&'a glow::UniformLocation>, f: &Fancy, b: &Beauty, eye: [f32; 3], sky: &Sky) {
    for (name, v) in things_lit(f, b, eye, sky) {
        // SAFETY: as the function's own.
        unsafe {
            match v {
                Value::Matrix(m) => gl.uniform_matrix_4_f32_slice(at(name), false, &m),
                Value::Three(v) => gl.uniform_3_f32_slice(at(name), &v),
                Value::Four(v) => gl.uniform_4_f32_slice(at(name), &v),
            }
        }
    }
}

impl Drop for Scene3d {
    fn drop(&mut self) {
        self.drop_target();
        // SAFETY: as in `drop_target`; these were made by `new` and are not used after this.
        unsafe {
            self.gl.delete_program(self.prog.program);
            self.gl.delete_texture(self.pictures);
            self.gl.delete_texture(self.quads);
            if let Some((program, vao)) = self.sky {
                self.gl.delete_program(program);
                self.gl.delete_vertex_array(vao);
            }
            if let Some((buffer, _)) = self.far.take() {
                self.gl.delete_buffer(buffer);
            }
            if let Some((buffer, _)) = self.caps.take() {
                self.gl.delete_buffer(buffer);
            }
            if let Some((buffer, _)) = self.inside.take() {
                self.gl.delete_buffer(buffer);
            }
            if let Some(a) = self.areas.take() {
                a.free(&self.gl);
            }
            if let Some(g) = self.ghosts.take() {
                g.free(&self.gl);
            }
            if let Some(t) = self.things.take() {
                self.gl.delete_program(t.program);
                if let Some(p) = t.fancy {
                    self.gl.delete_program(p);
                }
                self.gl.delete_vertex_array(t.vao);
                self.gl.delete_buffer(t.buffer);
                self.gl.delete_texture(t.sheet);
            }
            self.gl.delete_vertex_array(self.vao);
            self.gl.delete_buffer(self.buffer);
            self.gl.delete_buffer(self.corners);
            if let Some((q, _)) = self.clock {
                self.gl.delete_query(q);
            }
        }
    }
}

/// Whether a box (in the view's blocks: its low and high corner) is wholly on the far side of one of the sides of what
/// `matrix` sees.
fn out_of_sight(matrix: &[f32; 16], lo: [f32; 3], hi: [f32; 3]) -> bool {
    (0..4).any(|plane| {
        let (axis, sign) = (plane / 2, if plane % 2 == 0 { 1.0 } else { -1.0 });
        let d: [f32; 4] = std::array::from_fn(|c| matrix[c * 4 + 3] + sign * matrix[c * 4 + axis]);
        // The box's corner nearest to the plane's inside.
        let p: [f32; 3] = std::array::from_fn(|k| if d[k] >= 0.0 { hi[k] } else { lo[k] });
        d[0] * p[0] + d[1] * p[1] + d[2] * p[2] + d[3] < 0.0
    })
}

/// What the frame of «Изучить» hides (`View3d::clip`), in a program of faces: a little past its sides, so that the
/// faces on them go too; none, nothing.
///
/// # Safety
/// The window's context is current, the program in use.
unsafe fn clipped<'p>(gl: &glow::Context, u: &dyn Fn(&str) -> Option<&'p glow::UniformLocation>, clip: Option<[[f32; 3]; 2]>) {
    let [lo, hi] = clip.map_or([[1e9; 3], [-1e9; 3]], |[lo, hi]| [lo.map(|v| v - 0.002), hi.map(|v| v + 0.002)]);
    // SAFETY: as the function's own.
    unsafe {
        gl.uniform_3_f32(u("u_lo"), lo[0], lo[1], lo[2]);
        gl.uniform_3_f32(u("u_hi"), hi[0], hi[1], hi[2]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pictures in blocks land where they would one by one: from the middle of a row, over whole rows, onto the next page.
    #[test]
    fn pictures_in_blocks() {
        let (from, count) = (13, 300);
        let levels: Vec<Vec<u8>> = (0..LEVELS).map(|k| (0..count * (16 >> k) * (16 >> k)).flat_map(|i| (i as u32).to_le_bytes()).collect()).collect();
        for (k, level) in levels.iter().enumerate() {
            let side = PIXELS >> k;
            let wide = PAGE * side;
            let mut pages = vec![0u8; 2 * wide * wide * 4];
            let mut calls = 0;
            for Block { at: [x, y, page], size: [w, h], pixels, .. } in blocks(&levels, from).into_iter().filter(|b| b.level == k) {
                calls += 1;
                for row in 0..h {
                    let to = ((page * wide + y + row) * wide + x) * 4;
                    pages[to..to + w * 4].copy_from_slice(&pixels[row * w * 4..(row + 1) * w * 4]);
                }
            }
            for n in 0..count {
                let at = from + n;
                let (x, y, page) = (at % PAGE * side, at / PAGE % PAGE * side, at / (PAGE * PAGE));
                for row in 0..side {
                    let to = ((page * wide + y + row) * wide + x) * 4;
                    assert_eq!(pages[to..to + side * 4], level[(n * side + row) * side * 4..][..side * 4], "level {k}, picture {n}, row {row}");
                }
            }
            // The rest of the first row, its page's whole rows, the next page's, the rest.
            assert_eq!(calls, 4, "level {k}");
        }
    }

    /// Looking north (−z) from the middle, 90° each way: what is before the eyes is in sight, what is behind them or
    /// far to a side is not.
    #[test]
    fn sight() {
        let (near, far) = (1.0, 100.0);
        let mut m = [0.0; 16];
        (m[0], m[5], m[10], m[11], m[14]) = (1.0, 1.0, -(far + near) / (far - near), -1.0, -2.0 * far * near / (far - near));
        assert!(!out_of_sight(&m, [-1.0, -1.0, -10.0], [1.0, 1.0, -5.0]));
        assert!(!out_of_sight(&m, [-50.0, -1.0, -10.0], [50.0, 1.0, 10.0]), "round the eyes");
        assert!(out_of_sight(&m, [-1.0, -1.0, 5.0], [1.0, 1.0, 10.0]), "behind");
        assert!(out_of_sight(&m, [50.0, -1.0, -10.0], [60.0, 1.0, -5.0]), "to the right");
    }
}
