//! The layer «Где могут появиться монстры» in 3D (`world/spawn.rs` finds it): each cell a monster's feet can be in is a
//! square on its floor, red where it is dark by day too, blue where only at night, with a border where the next
//! cell is of another kind. One instance a cell, its record 8 bytes (x, y, z in the box, its code): the card makes the
//! square's corners.

use super::scene::{Making, Prog};
use eframe::glow::{self, HasContext as _};

const SHADE: [&str; 2] = [
    r#"uniform mat4 u_matrix;
uniform vec2 u_target;
uniform float u_reach;
uniform int u_kinds;
uniform vec3 u_eye;
in uvec4 a_cell;
out vec2 v_uv;
out float v_far;
out float v_high;
flat out uint v_code;
// Its top seen from over it: counter-clockwise from there.
const vec2 K[6] = vec2[6](vec2(0,0), vec2(0,1), vec2(1,1), vec2(0,0), vec2(1,1), vec2(1,0));
void main() {
    vec2 k = K[gl_VertexID];
    uint code = a_cell.w;
    float lift = float((code >> 6u) & 15u) / 16.0;
    vec3 p = vec3(a_cell.xyz) + vec3(k.x, lift + 0.02, k.y);
    v_uv = k;
    v_code = code;
    v_far = distance(p.xz, u_target) / u_reach;
    v_high = p.y;
    // A little toward the eye along its ray: in the same place on the screen, but over the floor's face, which the land
    // draws a little wider the farther it is.
    vec3 to = u_eye - p;
    float d = length(to);
    p += to / max(d, 0.001) * min(0.03 + d * 0.004, d * 0.5);
    // A kind not shown: out of sight.
    gl_Position = (int(code & 3u) & u_kinds) == 0 ? vec4(2.0, 2.0, 2.0, 1.0) : u_matrix * vec4(p, 1.0);
}
"#,
    r#"uniform float u_top;
uniform float u_strong;
in vec2 v_uv;
in float v_far;
in float v_high;
flat in uint v_code;
out vec4 f_color;
void main() {
    if (v_high > u_top) discard;
    bool always = (v_code & 3u) == 1u;
    float band = mix(0.07, 0.12, u_strong);
    bool edge = ((v_code & 4u) != 0u && v_uv.x < band) || ((v_code & 8u) != 0u && v_uv.x > 1.0 - band)
        || ((v_code & 16u) != 0u && v_uv.y < band) || ((v_code & 32u) != 0u && v_uv.y > 1.0 - band);
    // Always: a muted red. Only at night: the dusk's blue, calm on grass and sand.
    vec3 color = always ? vec3(0.85, 0.18, 0.14) : vec3(0.20, 0.27, 0.80);
    float a = mix(0.36, 0.55, u_strong);
    if (edge) {
        color = always ? vec3(0.50, 0.05, 0.04) : vec3(0.08, 0.11, 0.42);
        a = mix(0.8, 1.0, u_strong);
    }
    a *= 1.0 - smoothstep(0.55, 1.0, v_far);
    // No discard by alpha here: Intel's driver then dropped the whole square however see-through it was.
    f_color = vec4(color, a);
}
"#,
];

/// The layer on the card: its program, the cells (those the sky's air reaches first, then those deep under the land) and
/// how many of each.
pub(super) struct Areas {
    prog: Prog,
    vao: glow::VertexArray,
    buffer: glow::Buffer,
    counts: [i32; 2],
}

impl Areas {
    /// `cells`: those the sky's air reaches first (`shallow` of them), then those deep under the land. None where there
    /// are none or the card cannot.
    ///
    /// # Safety
    /// The window's context is current.
    pub(super) unsafe fn new(gl: &glow::Context, head: &str, cells: &[[u16; 4]], shallow: usize) -> Option<Areas> {
        if cells.is_empty() || cells.len() > i32::MAX as usize || shallow > cells.len() {
            return None;
        }
        let bytes: Vec<u8> = cells.iter().flatten().flat_map(|v| v.to_ne_bytes()).collect();
        // SAFETY: as the function's own; what is made is kept here, or deleted on the way out.
        unsafe {
            let mut m = Making::new(gl);
            let program = m.program(&format!("{head}{}", SHADE[0]), &format!("{head}{}", SHADE[1]), &["a_cell"])?;
            let (vao, buffer) = (m.array()?, m.buffer()?);
            m.keep();
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &bytes, glow::STATIC_DRAW);
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_i32(0, 4, glow::UNSIGNED_SHORT, 8, 0);
            gl.vertex_attrib_divisor(0, 1);
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            let prog = Prog::new(gl, program, &["u_matrix", "u_target", "u_reach", "u_kinds", "u_top", "u_strong", "u_eye"]);
            Some(Areas { prog, vao, buffer, counts: [shallow as i32, (cells.len() - shallow) as i32] })
        }
    }

    /// Draws the kinds asked for (`kinds`: 1 always, 2 at night) over the floors drawn already, see-through, depth kept;
    /// `deep`: those deep under the land too. What is bound and switched here the caller binds anew.
    ///
    /// # Safety
    /// The window's context is current, the scene's picture with its depth bound.
    pub(super) unsafe fn draw(&self, gl: &glow::Context, (matrix, eye): (&[f32; 16], [f32; 3]), fade: [f32; 3], top: Option<f32>, (kinds, strong, deep): (u32, bool, bool)) {
        let count = self.counts[0] + if deep { self.counts[1] } else { 0 };
        if kinds == 0 || count == 0 {
            return;
        }
        // SAFETY: as the function's own.
        unsafe {
            gl.use_program(Some(self.prog.program));
            let u = |n: &str| self.prog.at(n);
            gl.uniform_matrix_4_f32_slice(u("u_matrix"), false, matrix);
            gl.uniform_2_f32(u("u_target"), fade[0], fade[1]);
            gl.uniform_1_f32(u("u_reach"), fade[2]);
            gl.uniform_1_i32(u("u_kinds"), kinds as i32);
            gl.uniform_3_f32(u("u_eye"), eye[0], eye[1], eye[2]);
            // The floor at the cut is seen: a monster stands on it, its feet over the cut.
            gl.uniform_1_f32(u("u_top"), top.map_or(1e9, |t| t + 0.2));
            gl.uniform_1_f32(u("u_strong"), if strong { 1.0 } else { 0.0 });
            gl.enable(glow::BLEND);
            gl.blend_func_separate(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA, glow::ZERO, glow::ONE);
            gl.depth_mask(false);
            // Seen from over it only anyway: what is under a floor is in the rock.
            gl.disable(glow::CULL_FACE);
            gl.bind_vertex_array(Some(self.vao));
            gl.draw_arrays_instanced(glow::TRIANGLES, 0, 6, count);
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
