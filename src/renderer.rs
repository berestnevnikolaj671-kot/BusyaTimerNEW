//! OpenGL ES 2.0 SDF rounded-rect & cached UTF-8 text renderer for BusyaTM Timer.

use std::collections::HashMap;
use std::ffi::{c_void, CString};
use std::ptr;

use crate::ffi::*;
use crate::jni_bridge::JniBridge;
use crate::theme::rgba_u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct TextKey {
    text_hash: u64,
    size_q: i32,
    color: u32,
    weight: i32,
    align: i32,
}

struct CachedTex {
    tex: GLuint,
    w: f32,
    h: f32,
    last_used: u64,
}

fn fnv1a_hash(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub struct Renderer {
    // Rounded-rect SDF shader
    rect_prog: GLuint,
    r_pos: GLint,
    r_uv: GLint,
    r_res: GLint,
    r_rect: GLint, // x, y, w, h (px)
    r_radius: GLint,
    r_border_w: GLint,
    r_fill: GLint,
    r_border: GLint,

    // Textured quad shader (for rasterized text)
    tex_prog: GLuint,
    t_pos: GLint,
    t_uv: GLint,
    t_res: GLint,
    t_rect: GLint,
    t_sampler: GLint,
    t_alpha: GLint,

    // Cached text textures
    cache: HashMap<TextKey, CachedTex>,
    frame_counter: u64,

    // Viewport dimensions in px
    pub width: f32,
    pub height: f32,
}

const RECT_VERT: &str = r#"
precision highp float;
attribute vec2 aPos;
attribute vec2 aUv;
uniform vec2 uRes;
uniform vec4 uRect;
varying vec2 vLocal;
void main() {
    vec2 px = uRect.xy + aPos * uRect.zw;
    vec2 ndc = (px / uRes) * 2.0 - 1.0;
    gl_Position = vec4(ndc.x, -ndc.y, 0.0, 1.0);
    vLocal = aUv * uRect.zw;
}
"#;

const RECT_FRAG: &str = r#"
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 vLocal;
uniform vec4 uRect;
uniform float uRadius;
uniform float uBorderW;
uniform vec4 uFill;
uniform vec4 uBorder;

float roundedBoxSdf(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + vec2(r);
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

void main() {
    vec2 halfSize = uRect.zw * 0.5;
    float r = min(uRadius, min(halfSize.x, halfSize.y));
    float d = roundedBoxSdf(vLocal - halfSize, halfSize, r);
    float outerAlpha = 1.0 - smoothstep(-0.75, 0.75, d);
    if (outerAlpha <= 0.002) discard;

    vec4 col = uFill;
    if (uBorderW > 0.0) {
        float innerMask = smoothstep(-uBorderW - 0.75, -uBorderW + 0.75, d);
        col = mix(uFill, uBorder, innerMask);
    }
    gl_FragColor = vec4(col.rgb, col.a * outerAlpha);
}
"#;

const TEX_VERT: &str = r#"
precision highp float;
attribute vec2 aPos;
attribute vec2 aUv;
uniform vec2 uRes;
uniform vec4 uRect;
varying vec2 vUv;
void main() {
    vec2 px = uRect.xy + aPos * uRect.zw;
    vec2 ndc = (px / uRes) * 2.0 - 1.0;
    gl_Position = vec4(ndc.x, -ndc.y, 0.0, 1.0);
    vUv = aUv;
}
"#;

const TEX_FRAG: &str = r#"
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 vUv;
uniform sampler2D uTex;
uniform float uAlpha;
void main() {
    vec4 c = texture2D(uTex, vUv);
    gl_FragColor = vec4(c.rgb, c.a * uAlpha);
}
"#;

const QUAD_VERTS: [f32; 24] = [
    // pos.x, pos.y, uv.x, uv.y
    0.0, 0.0, 0.0, 0.0,
    1.0, 0.0, 1.0, 0.0,
    0.0, 1.0, 0.0, 1.0,
    0.0, 1.0, 0.0, 1.0,
    1.0, 0.0, 1.0, 0.0,
    1.0, 1.0, 1.0, 1.0,
];

unsafe fn compile_shader(kind: GLenum, src: &str) -> Result<GLuint, String> {
    let sh = glCreateShader(kind);
    let csrc = CString::new(src).unwrap();
    let ptr = csrc.as_ptr();
    glShaderSource(sh, 1, &ptr, ptr::null());
    glCompileShader(sh);
    let mut ok: GLint = 0;
    glGetShaderiv(sh, GL_COMPILE_STATUS, &mut ok);
    if ok == 0 {
        let mut buf = [0u8; 512];
        let mut len: GLsizei = 0;
        glGetShaderInfoLog(sh, buf.len() as GLsizei, &mut len, buf.as_mut_ptr() as *mut _);
        glDeleteShader(sh);
        return Err(String::from_utf8_lossy(&buf[..len.max(0) as usize]).into_owned());
    }
    Ok(sh)
}

unsafe fn link_program(vs_src: &str, fs_src: &str) -> Result<GLuint, String> {
    let vs = compile_shader(GL_VERTEX_SHADER, vs_src)?;
    let fs = compile_shader(GL_FRAGMENT_SHADER, fs_src)?;
    let prog = glCreateProgram();
    glAttachShader(prog, vs);
    glAttachShader(prog, fs);
    glLinkProgram(prog);
    glDeleteShader(vs);
    glDeleteShader(fs);
    let mut ok: GLint = 0;
    glGetProgramiv(prog, GL_LINK_STATUS, &mut ok);
    if ok == 0 {
        let mut buf = [0u8; 512];
        let mut len: GLsizei = 0;
        glGetProgramInfoLog(prog, buf.len() as GLsizei, &mut len, buf.as_mut_ptr() as *mut _);
        glDeleteProgram(prog);
        return Err(String::from_utf8_lossy(&buf[..len.max(0) as usize]).into_owned());
    }
    Ok(prog)
}

unsafe fn loc(prog: GLuint, name: &str) -> GLint {
    let c = CString::new(name).unwrap();
    glGetUniformLocation(prog, c.as_ptr())
}

unsafe fn attr(prog: GLuint, name: &str) -> GLint {
    let c = CString::new(name).unwrap();
    glGetAttribLocation(prog, c.as_ptr())
}

impl Renderer {
    pub fn new() -> Result<Self, String> {
        unsafe {
            let rect_prog = link_program(RECT_VERT, RECT_FRAG)?;
            let tex_prog = link_program(TEX_VERT, TEX_FRAG)?;
            glEnable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            glPixelStorei(GL_UNPACK_ALIGNMENT, 1);

            Ok(Self {
                r_pos: attr(rect_prog, "aPos"),
                r_uv: attr(rect_prog, "aUv"),
                r_res: loc(rect_prog, "uRes"),
                r_rect: loc(rect_prog, "uRect"),
                r_radius: loc(rect_prog, "uRadius"),
                r_border_w: loc(rect_prog, "uBorderW"),
                r_fill: loc(rect_prog, "uFill"),
                r_border: loc(rect_prog, "uBorder"),
                rect_prog,

                t_pos: attr(tex_prog, "aPos"),
                t_uv: attr(tex_prog, "aUv"),
                t_res: loc(tex_prog, "uRes"),
                t_rect: loc(tex_prog, "uRect"),
                t_sampler: loc(tex_prog, "uTex"),
                t_alpha: loc(tex_prog, "uAlpha"),
                tex_prog,

                cache: HashMap::new(),
                frame_counter: 0,
                width: 1.0,
                height: 1.0,
            })
        }
    }

    pub fn begin_frame(&mut self, w: i32, h: i32, bg: [f32; 4]) {
        self.width = w.max(1) as f32;
        self.height = h.max(1) as f32;
        self.frame_counter = self.frame_counter.wrapping_add(1);
        unsafe {
            glViewport(0, 0, w.max(1), h.max(1));
            glDisable(GL_SCISSOR_TEST);
            glClearColor(bg[0], bg[1], bg[2], bg[3]);
            glClear(GL_COLOR_BUFFER_BIT);
        }
    }

    pub fn push_scissor(&self, x: f32, y: f32, w: f32, h: f32) {
        unsafe {
            glEnable(GL_SCISSOR_TEST);
            let sx = x.max(0.0) as GLint;
            let sy = (self.height - (y + h)).max(0.0) as GLint;
            let sw = w.max(0.0) as GLsizei;
            let sh = h.max(0.0) as GLsizei;
            glScissor(sx, sy, sw, sh);
        }
    }

    pub fn pop_scissor(&self) {
        unsafe {
            glDisable(GL_SCISSOR_TEST);
        }
    }

    pub fn fill_rect(&self, x: f32, y: f32, w: f32, h: f32, radius: f32, fill: [f32; 4]) {
        self.draw_rect(x, y, w, h, radius, 0.0, fill, fill);
    }

    pub fn draw_rect(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        border_w: f32,
        fill: [f32; 4],
        border: [f32; 4],
    ) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        unsafe {
            glUseProgram(self.rect_prog);
            glUniform2f(self.r_res, self.width, self.height);
            glUniform4f(self.r_rect, x, y, w, h);
            glUniform1f(self.r_radius, radius);
            glUniform1f(self.r_border_w, border_w);
            glUniform4f(self.r_fill, fill[0], fill[1], fill[2], fill[3]);
            glUniform4f(self.r_border, border[0], border[1], border[2], border[3]);

            let stride = 4 * std::mem::size_of::<f32>() as GLsizei;
            let base = QUAD_VERTS.as_ptr() as *const u8;
            glEnableVertexAttribArray(self.r_pos as GLuint);
            glVertexAttribPointer(self.r_pos as GLuint, 2, GL_FLOAT, 0, stride, base as *const c_void);
            glEnableVertexAttribArray(self.r_uv as GLuint);
            glVertexAttribPointer(
                self.r_uv as GLuint,
                2,
                GL_FLOAT,
                0,
                stride,
                base.add(2 * std::mem::size_of::<f32>()) as *const c_void,
            );
            glDrawArrays(GL_TRIANGLES, 0, 6);
        }
    }

    pub fn draw_circle(&self, cx: f32, cy: f32, r: f32, color: [f32; 4]) {
        self.fill_rect(cx - r, cy - r, r * 2.0, r * 2.0, r, color);
    }

    /// Draws a crisp gear settings icon centered at `(cx, cy)` with outer radius `r`.
    pub fn draw_gear_icon(&self, cx: f32, cy: f32, r: f32, color: [f32; 4], bg: [f32; 4]) {
        // 8 teeth represented cleanly as circles around the ring
        let teeth = 8;
        for i in 0..teeth {
            let a = (i as f32) * std::f32::consts::TAU / (teeth as f32);
            let tx = cx + a.cos() * (r * 0.78);
            let ty = cy + a.sin() * (r * 0.78);
            self.draw_circle(tx, ty, r * 0.22, color);
        }
        self.draw_circle(cx, cy, r * 0.72, color);
        self.draw_circle(cx, cy, r * 0.34, bg);
    }

    /// Draws a text string using Android's system font & emoji renderer, cached on GPU.
    /// `anchor_x`, `anchor_y` depend on `h_align` (0=left, 1=center, 2=right) and vertical center.
    pub fn draw_text(
        &mut self,
        jni: &JniBridge,
        text: &str,
        anchor_x: f32,
        center_y: f32,
        size_px: f32,
        color: [f32; 4],
        weight: i32,
        h_align: i32,
    ) -> (f32, f32) {
        if text.is_empty() {
            return (0.0, 0.0);
        }
        let size_q = size_px.round().clamp(10.0, 260.0) as i32;
        let argb = rgba_u32(color);
        let key = TextKey {
            text_hash: fnv1a_hash(text),
            size_q,
            color: argb,
            weight,
            align: h_align,
        };

        let frame = self.frame_counter;
        let (tex, tw, th) = if let Some(entry) = self.cache.get_mut(&key) {
            entry.last_used = frame;
            (entry.tex, entry.w, entry.h)
        } else {
            self.evict_if_needed();
            let Some((w, h, bytes)) = jni.render_text_rgba(text, size_q as f32, argb, weight, h_align) else {
                return (0.0, 0.0);
            };
            let mut tex: GLuint = 0;
            unsafe {
                glGenTextures(1, &mut tex);
                glBindTexture(GL_TEXTURE_2D, tex);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
                glTexImage2D(
                    GL_TEXTURE_2D,
                    0,
                    GL_RGBA as GLint,
                    w,
                    h,
                    0,
                    GL_RGBA,
                    GL_UNSIGNED_BYTE,
                    bytes.as_ptr() as *const c_void,
                );
            }
            let entry = CachedTex {
                tex,
                w: w as f32,
                h: h as f32,
                last_used: frame,
            };
            let dims = (entry.tex, entry.w, entry.h);
            self.cache.insert(key, entry);
            dims
        };

        let x = match h_align {
            1 => anchor_x - tw * 0.5,
            2 => anchor_x - tw,
            _ => anchor_x,
        };
        let y = center_y - th * 0.5;

        unsafe {
            glUseProgram(self.tex_prog);
            glActiveTexture(GL_TEXTURE0);
            glBindTexture(GL_TEXTURE_2D, tex);
            glUniform1i(self.t_sampler, 0);
            glUniform2f(self.t_res, self.width, self.height);
            glUniform4f(self.t_rect, x, y, tw, th);
            glUniform1f(self.t_alpha, color[3]);

            let stride = 4 * std::mem::size_of::<f32>() as GLsizei;
            let base = QUAD_VERTS.as_ptr() as *const u8;
            glEnableVertexAttribArray(self.t_pos as GLuint);
            glVertexAttribPointer(self.t_pos as GLuint, 2, GL_FLOAT, 0, stride, base as *const c_void);
            glEnableVertexAttribArray(self.t_uv as GLuint);
            glVertexAttribPointer(
                self.t_uv as GLuint,
                2,
                GL_FLOAT,
                0,
                stride,
                base.add(2 * std::mem::size_of::<f32>()) as *const c_void,
            );
            glDrawArrays(GL_TRIANGLES, 0, 6);
        }

        (tw, th)
    }

    fn evict_if_needed(&mut self) {
        if self.cache.len() < 220 {
            return;
        }
        // Evict oldest 64 entries
        let mut items: Vec<(TextKey, u64)> = self
            .cache
            .iter()
            .map(|(k, v)| (*k, v.last_used))
            .collect();
        items.sort_by_key(|(_, used)| *used);
        for (k, _) in items.into_iter().take(64) {
            if let Some(entry) = self.cache.remove(&k) {
                unsafe {
                    glDeleteTextures(1, &entry.tex);
                }
            }
        }
    }

    pub fn clear_cache(&mut self) {
        for (_, entry) in self.cache.drain() {
            unsafe {
                glDeleteTextures(1, &entry.tex);
            }
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        self.clear_cache();
        unsafe {
            glDeleteProgram(self.rect_prog);
            glDeleteProgram(self.tex_prog);
        }
    }
}
