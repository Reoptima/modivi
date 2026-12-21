//! What «Где строить портал» shows in 3D (`world/view3d/plan_view.rs`): see-through boxes among the blocks — the walls of
//! the square where the game looks for a portal, a thin column at a point, the frame of a portal to be built, the road
//! through the Nether. The land hides them as it would the game's own blocks; they hide nothing (depth is not written).
//! Those marked `through` (the road) are drawn again, faintly, only where the land is in front of them: in the rock the
//! road is to be dug. A few boxes, sent each frame.

use super::scene::{Making, Prog};
use eframe::glow::{self, HasContext as _};

/// A box in the view's blocks, its colour (alpha: how see-through), whether it is walls only (no top and bottom, in
/// slanting stripes), whether it is seen faintly where the land hides it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ghost {
    pub lo: [f32; 3],
    pub hi: [f32; 3],
    pub color: [f32; 4],
    pub walls: bool,
    pub through: bool,
}

/// How strong a box hidden by the land is drawn: faint, so what is in the open stands out.
const FAINT: f32 = 0.3;

const SHADE: [&str; 2] = [
    r#"uniform mat4 u_matrix;
in vec3 a_lo;
in vec3 a_hi;
in vec4 a_color;
in float a_walls;
out vec3 v_at;
out vec4 v_color;
out float v_walls;
const vec2 K[6] = vec2[6](vec2(0,0), vec2(0,1), vec2(1,1), vec2(0,0), vec2(1,1), vec2(1,0));
void main() {
    int f = gl_VertexID / 6;
    int ax = f / 2;
    float s = float(f - ax * 2);
    vec2 k = K[gl_VertexID - f * 6];
    vec3 u = ax == 0 ? vec3(s, k.x, k.y) : (ax == 1 ? vec3(k.x, s, k.y) : vec3(k.x, k.y, s));
    vec3 p = mix(a_lo, a_hi, u);
    v_at = p;
    v_color = a_color;
    v_walls = a_walls;
    // Walls only: the top and the bottom out of sight.
    gl_Position = (a_walls > 0.5 && ax == 1) ? vec4(2.0, 2.0, 2.0, 1.0) : u_matrix * vec4(p, 1.0);
}
"#,
    r#"uniform float u_fade;
in vec3 v_at;
in vec4 v_color;
in float v_walls;
out vec4 f_color;
void main() {
    float a = v_color.a * u_fade;
    // Slanting stripes, so a wall reads as one across the land.
    if (v_walls > 0.5 && fract((v_at.x + v_at.y + v_at.z) / 3.0) >= 0.5) a *= 0.4;
    // No discard: Intel's driver then dropped whole faces (`areas.rs`).
    f_color = vec4(v_color.rgb, a);
}
"#,
];

/// The program and the buffer the boxes go to.
pub(super) struct Ghosts {
    prog: Prog,
    vao: glow::VertexArray,
    buffer: glow::Buffer,
}

impl Ghosts {
    /// None where the card cannot.
    ///
    /// # Safety
    /// The window's context is current.
    pub(super) unsafe fn new(gl: &glow::Context, head: &str) -> Option<Ghosts> {
        // SAFETY: as the function's own; what is made is kept here, or deleted on the way out.
        unsafe {
            let mut m = Making::new(gl);
            let program = m.program(&format!("{head}{}", SHADE[0]), &format!("{head}{}", SHADE[1]), &["a_lo", "a_hi", "a_color", "a_walls"])?;
            let (vao, buffer) = (m.array()?, m.buffer()?);
            m.keep();
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            let stride = 11 * 4;
            for (k, (n, at)) in [(3, 0), (3, 12), (4, 24), (1, 40)].into_iter().enumerate() {
                gl.enable_vertex_attrib_array(k as u32);
                gl.vertex_attrib_pointer_f32(k as u32, n, glow::FLOAT, false, stride, at);
                gl.vertex_attrib_divisor(k as u32, 1);
            }
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            let prog = Prog::new(gl, program, &["u_matrix", "u_fade"]);
            Some(Ghosts { prog, vao, buffer })
        }
    }

    /// Draws `boxes` over what is drawn, see-through, depth tested and not written; then those `through` again, faintly,
    /// where what is drawn is in front of them (the depth test turned round). What is bound and switched here the caller
    /// binds anew; the depth test is left as it was.
    ///
    /// # Safety
    /// The window's context is current, the scene's picture with its depth bound and tested.
    pub(super) unsafe fn draw(&self, gl: &glow::Context, matrix: &[f32; 16], boxes: &[Ghost]) {
        if boxes.is_empty() || boxes.len() > 4096 {
            return;
        }
        let bytes = |list: &mut dyn Iterator<Item = &Ghost>| -> Vec<u8> { list.flat_map(|g| g.lo.into_iter().chain(g.hi).chain(g.color).chain([if g.walls { 1.0 } else { 0.0 }])).flat_map(f32::to_ne_bytes).collect() };
        let through: Vec<u8> = bytes(&mut boxes.iter().filter(|g| g.through));
        // SAFETY: as the function's own.
        unsafe {
            gl.use_program(Some(self.prog.program));
            gl.uniform_matrix_4_f32_slice(self.prog.at("u_matrix"), false, matrix);
            gl.uniform_1_f32(self.prog.at("u_fade"), 1.0);
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &bytes(&mut boxes.iter()), glow::STREAM_DRAW);
            gl.enable(glow::BLEND);
            gl.blend_func_separate(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA, glow::ZERO, glow::ONE);
            gl.depth_mask(false);
            gl.disable(glow::CULL_FACE); // seen from inside the square too
            gl.draw_arrays_instanced(glow::TRIANGLES, 0, 36, boxes.len() as i32);
            if !through.is_empty() {
                // Behind what is drawn: farther — a greater depth, or a smaller one where depth is reversed.
                let was = gl.get_parameter_i32(glow::DEPTH_FUNC) as u32;
                gl.depth_func(if super::scene::depth_reversed() { glow::LESS } else { glow::GREATER });
                gl.uniform_1_f32(self.prog.at("u_fade"), FAINT);
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &through, glow::STREAM_DRAW);
                gl.draw_arrays_instanced(glow::TRIANGLES, 0, 36, (through.len() / (11 * 4)) as i32);
                gl.depth_func(was);
            }
            gl.enable(glow::CULL_FACE);
            gl.depth_mask(true);
            gl.disable(glow::BLEND);
        }
    }

    /// # Safety
    /// The window's context is current; not used after.
    pub(super) unsafe fn free(&self, gl: &glow::Context) {
        // SAFETY: as the function's own.
        unsafe {
            gl.delete_program(self.prog.program);
            gl.delete_vertex_array(self.vao);
            gl.delete_buffer(self.buffer);
        }
    }
}
