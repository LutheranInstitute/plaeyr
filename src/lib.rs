//! Plæyr 0.3 · the æ player. Rust × WASM viewport that plays HTML video.
//! The page decodes video with a plain <video> element and copies each frame
//! into `video_buf`. Rust draws every pixel of the viewport: the grid, the HUD,
//! and the video itself on a perspective-correct 3D screen (or flat).

use std::cell::RefCell;
use std::f64::consts::TAU;

const PALETTE: [[u8; 3]; 14] = [
    [10, 14, 20],    // 0 background
    [18, 28, 40],    // 1 grid
    [0, 255, 198],   // 2 cyan
    [0, 180, 140],   // 3 cyan dim
    [0, 100, 80],    // 4 teal
    [255, 200, 87],  // 5 gold
    [255, 255, 255], // 6 white
    [30, 215, 96],   // 7 green
    [14, 20, 28],    // 8 HUD bar
    [80, 110, 130],  // 9 slate
    [255, 90, 120],  // 10 red
    [40, 140, 255],  // 11 blue
    [0, 0, 0],       // 12 black
    [255, 138, 0],   // 13 orange
];

const VERTS: [[f64; 3]; 8] = [
    [-1.0, -1.0, -1.0], [1.0, -1.0, -1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0],
    [-1.0, -1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0],
];

const EDGES: [[usize; 2]; 12] = [
    [0, 1], [1, 2], [2, 3], [3, 0],
    [4, 5], [5, 6], [6, 7], [7, 4],
    [0, 4], [1, 5], [2, 6], [3, 7],
];

/// Camera distance; matches the 0.1 projection f = 3.6 / (3.6 + z).
const CAM: f64 = 3.6;

fn rot(v: [f64; 3], ay: f64, ax: f64) -> [f64; 3] {
    let rx = v[0] * ay.cos() - v[2] * ay.sin();
    let rz = v[0] * ay.sin() + v[2] * ay.cos();
    let ry = v[1] * ax.cos() - rz * ax.sin();
    let rz2 = v[1] * ax.sin() + rz * ax.cos();
    [rx, ry, rz2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// One RGBA video frame, written by the page.
struct Tex {
    w: usize,
    h: usize,
    px: Vec<u8>,
    bgra: bool,
}

impl Tex {
    /// Bilinear sample at u, v in [0, 1].
    fn sample(&self, u: f64, v: f64) -> [f64; 3] {
        let x = u.clamp(0.0, 1.0) * (self.w - 1) as f64;
        let y = v.clamp(0.0, 1.0) * (self.h - 1) as f64;
        let x0 = x as usize;
        let y0 = y as usize;
        let x1 = (x0 + 1).min(self.w - 1);
        let y1 = (y0 + 1).min(self.h - 1);
        let fx = x - x0 as f64;
        let fy = y - y0 as f64;
        let at = |xx: usize, yy: usize, c: usize| self.px[(yy * self.w + xx) * 4 + c] as f64;
        let mut out = [0.0; 3];
        let order = if self.bgra { [2, 1, 0] } else { [0, 1, 2] };
        for (o, &c) in order.iter().enumerate() {
            let top = at(x0, y0, c) * (1.0 - fx) + at(x1, y0, c) * fx;
            let bot = at(x0, y1, c) * (1.0 - fx) + at(x1, y1, c) * fx;
            out[o] = top * (1.0 - fy) + bot * fy;
        }
        out
    }
}

struct Fb {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

impl Fb {
    fn rgb(&mut self, x: isize, y: isize, p: [u8; 3]) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        let i = (y as usize * self.w + x as usize) * 4;
        self.px[i] = p[0];
        self.px[i + 1] = p[1];
        self.px[i + 2] = p[2];
        self.px[i + 3] = 255;
    }

    fn put(&mut self, x: isize, y: isize, c: u8) {
        self.rgb(x, y, PALETTE[c as usize % PALETTE.len()]);
    }

    fn clear(&mut self, c: u8) {
        let p = PALETTE[c as usize % PALETTE.len()];
        for q in self.px.chunks_exact_mut(4) {
            q[0] = p[0];
            q[1] = p[1];
            q[2] = p[2];
            q[3] = 255;
        }
    }

    fn line(&mut self, mut x0: isize, mut y0: isize, x1: isize, y1: isize, c: u8) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.put(x0, y0, c);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    fn ring(&mut self, cx: isize, cy: isize, r: isize, c: u8) {
        let inner = (r - 2).max(0);
        for y in -r..=r {
            for x in -r..=r {
                let d2 = x * x + y * y;
                if d2 <= r * r && d2 >= inner * inner {
                    self.put(cx + x, cy + y, c);
                }
            }
        }
    }

    fn scale(&self) -> f64 {
        self.w as f64 / 480.0
    }

    fn bar(&self) -> isize {
        (34.0 * self.scale()) as isize
    }

    fn grid(&mut self) {
        let s = self.scale();
        let (w, h) = (self.w as isize, self.h as isize);
        let margin = (36.0 * s) as isize;
        let step = ((32.0 * s) as isize).max(4);
        let mut gy = margin;
        while gy < h - margin {
            self.line(0, gy, w - 1, gy, 1);
            gy += step;
        }
        let mut gx = margin;
        while gx < w - margin {
            self.line(gx, margin, gx, h - margin, 1);
            gx += step;
        }
    }

    /// The 0.1 scene: wireframe cube. Shown while no video frame has arrived.
    fn cube(&mut self, ay: f64, ax: f64) {
        let s = self.scale();
        let cx = self.w as f64 / 2.0;
        let cy = self.h as f64 / 2.0;
        let mut proj = [(0isize, 0isize); 8];
        for (k, v) in VERTS.iter().enumerate() {
            let r = rot(*v, ay, ax);
            let f = CAM / (CAM + r[2]);
            proj[k] = ((cx + r[0] * 92.0 * s * f) as isize, (cy + r[1] * 92.0 * s * f) as isize);
        }
        for [u, v] in EDGES {
            self.line(proj[u].0, proj[u].1, proj[v].0, proj[v].1, 2);
            self.line(proj[u].0 + 1, proj[u].1, proj[v].0 + 1, proj[v].1, 3);
        }
    }

    /// The video on a rotating screen, ray-cast per pixel so the texture is
    /// perspective-correct. The back face shows mirrored and dimmed.
    fn screen(&mut self, tex: &Tex, ay: f64, ax: f64) {
        let s = self.scale();
        let cx = self.w as f64 / 2.0;
        let cy = self.h as f64 / 2.0;
        let focal = 92.0 * s * CAM;

        let aspect = tex.h as f64 / tex.w as f64;
        let mut hw = 2.0;
        let mut hh = hw * aspect;
        if hh > 1.6 {
            hh = 1.6;
            hw = hh / aspect;
        }
        let ux = rot([1.0, 0.0, 0.0], ay, ax);
        let vy = rot([0.0, 1.0, 0.0], ay, ax);
        let n = cross(ux, vy);

        let mut corners = [(0isize, 0isize); 4];
        for (k, (su, sv)) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().enumerate() {
            let p = [
                su * hw * ux[0] + sv * hh * vy[0],
                su * hw * ux[1] + sv * hh * vy[1],
                su * hw * ux[2] + sv * hh * vy[2],
            ];
            let d = CAM + p[2];
            corners[k] = ((cx + p[0] * focal / d) as isize, (cy + p[1] * focal / d) as isize);
        }

        let bar = self.bar();
        let x_lo = corners.iter().map(|c| c.0).min().unwrap().max(0);
        let x_hi = corners.iter().map(|c| c.0).max().unwrap().min(self.w as isize - 1);
        let y_lo = corners.iter().map(|c| c.1).min().unwrap().max(bar + 1);
        let y_hi = corners.iter().map(|c| c.1).max().unwrap().min(self.h as isize - bar - 2);

        // Ray from (0, 0, -CAM) through each pixel meets the plane through the
        // origin. den, dir·ux and dir·vy are linear in x, so each row steps
        // them and pays one division per pixel.
        let num = n[2] * CAM;
        let (cu, cv) = (CAM * ux[2], CAM * vy[2]);
        let inv = 1.0 / focal;
        for py in y_lo..=y_hi {
            let dy = (py as f64 - cy) * inv;
            let x0 = (x_lo as f64 - cx) * inv;
            let mut den = n[0] * x0 + n[1] * dy + n[2];
            let mut du = ux[0] * x0 + ux[1] * dy + ux[2];
            let mut dv = vy[0] * x0 + vy[1] * dy + vy[2];
            let (sd, su, sv) = (n[0] * inv, ux[0] * inv, vy[0] * inv);
            for px in x_lo..=x_hi {
                if den.abs() > 1e-9 {
                    let t = num / den;
                    let hu = t * du - cu;
                    let hv = t * dv - cv;
                    if hu.abs() <= hw && hv.abs() <= hh {
                        let c = tex.sample((hu / hw + 1.0) * 0.5, (hv / hh + 1.0) * 0.5);
                        let k = if den > 0.0 { 1.0 } else { 0.35 };
                        self.rgb(px, py, [(c[0] * k) as u8, (c[1] * k) as u8, (c[2] * k) as u8]);
                    }
                }
                den += sd;
                du += su;
                dv += sv;
            }
        }

        // Reflection: mirror the rows above the lowest edge, fading out.
        let yb = corners.iter().map(|c| c.1).max().unwrap();
        let reach = ((60.0 * s) as isize).min(self.h as isize - bar - 2 - yb);
        let bg = PALETTE[0];
        for d in 1..reach {
            let (dst, src) = (yb + d, yb - d);
            if src < bar + 1 {
                break;
            }
            let k = 0.32 * (1.0 - d as f64 / reach as f64);
            for x in x_lo..=x_hi {
                let si = (src as usize * self.w + x as usize) * 4;
                let di = (dst as usize * self.w + x as usize) * 4;
                for c in 0..3 {
                    let b = self.px[di + c] as f64;
                    let v = self.px[si + c] as f64;
                    let base = if b > bg[c] as f64 { b } else { bg[c] as f64 };
                    self.px[di + c] = (base + (v - base) * k).clamp(0.0, 255.0) as u8;
                }
            }
        }

        for k in 0..4 {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            self.line(a.0, a.1, b.0, b.1, 2);
            self.line(a.0 + 1, a.1, b.0 + 1, b.1, 3);
        }
    }

    /// The video letterboxed between the HUD bars.
    fn flat(&mut self, tex: &Tex) {
        let bar = self.bar();
        let top = bar + 1;
        let area_w = self.w as f64;
        let area_h = (self.h as isize - 2 * bar - 2).max(1) as f64;
        let k = (area_w / tex.w as f64).min(area_h / tex.h as f64);
        let dw = tex.w as f64 * k;
        let dh = tex.h as f64 * k;
        let x0 = ((area_w - dw) / 2.0) as isize;
        let y0 = top + ((area_h - dh) / 2.0) as isize;
        for y in 0..dh as isize {
            let v = (y as f64 + 0.5) / dh;
            for x in 0..dw as isize {
                let c = tex.sample((x as f64 + 0.5) / dw, v);
                self.rgb(x0 + x, y0 + y, [c[0] as u8, c[1] as u8, c[2] as u8]);
            }
        }
    }

    fn hud(&mut self, progress: f64, playing: bool) {
        let s = self.scale();
        let (w, h) = (self.w as isize, self.h as isize);
        let bar = self.bar();
        for y in 0..bar {
            for x in 0..w {
                self.put(x, y, 8);
                self.put(x, h - 1 - y, 8);
            }
        }
        self.line(0, bar, w - 1, bar, 2);
        self.line(0, h - bar - 1, w - 1, h - bar - 1, 2);

        // Status lamp, top left: green while playing, slate when paused.
        self.ring((18.0 * s) as isize, bar / 2, (6.0 * s) as isize, if playing { 7 } else { 9 });

        // Progress track, bottom bar.
        if progress >= 0.0 {
            let m = (18.0 * s) as isize;
            let yc = h - bar / 2;
            let th = ((2.0 * s) as isize).max(1);
            let len = w - 2 * m;
            let fill = (len as f64 * progress.clamp(0.0, 1.0)) as isize;
            for dy in -th..=th {
                self.line(m, yc + dy, m + len, yc + dy, 9);
                if fill > 0 {
                    self.line(m, yc + dy, m + fill, yc + dy, 13);
                }
            }
            self.ring(m + fill, yc, (5.0 * s) as isize, 6);
        }
    }

    fn render(&mut self, tex: &Tex, atlas: &[[f32; 4]], a: f64, yaw: f64, pitch: f64, mode: u32, progress: f64, playing: bool) {
        let s = self.scale();
        let cx = self.w as f64 / 2.0;
        let cy = self.h as f64 / 2.0;
        self.clear(0);
        self.grid();

        let have_video = tex.w > 1 && tex.h > 1 && !tex.px.is_empty();
        if !have_video {
            self.cube(a + yaw, a * 0.5 + pitch);
        } else if mode == 1 {
            self.flat(tex);
        } else {
            // A gentle sway so the screen reads as 3D; drag adds to it.
            self.screen(tex, yaw + 0.35 * (a * 0.5).sin(), pitch + 0.12 * (a * 0.35).sin());
        }

        if !atlas.is_empty() && !(have_video && mode == 1) {
            // æ-space: every atlas surface orbits the screen; colour = authority æ0..æ3.
            let ay = yaw + 0.35 * (a * 0.5).sin() + a * 0.15;
            let ax = pitch + 0.12 * (a * 0.35).sin();
            let mut pts: Vec<(f64, isize, isize, u8)> = atlas.iter().map(|p| {
                let v = rot([p[0] as f64, p[1] as f64, p[2] as f64], ay, ax);
                let f = CAM / (CAM + v[2]);
                let c = match p[3] as i32 { 0 => 2, 1 => 7, 2 => 5, _ => 10 };
                (v[2], (cx + v[0] * f * 150.0 * s) as isize, (cy - v[1] * f * 150.0 * s) as isize, c)
            }).collect();
            pts.sort_by(|p, q| q.0.partial_cmp(&p.0).unwrap_or(core::cmp::Ordering::Equal));
            for (z, x, y, c) in pts {
                let r = ((5.0 * CAM / (CAM + z)) * s).max(2.0) as isize;
                self.ring(x, y, r, c);
                self.put(x, y, c);
            }
            self.ring(cx as isize, cy as isize, (9.0 * s) as isize, 5); // HUMAN://ROOT at the origin
        } else if !(have_video && mode == 1) {
            for n in 0..3 {
                let na = a + (n as f64) * TAU / 3.0;
                let nx = (cx + na.cos() * 205.0 * s) as isize;
                let ny = (cy + na.sin() * 150.0 * s) as isize;
                self.ring(nx, ny, (7.0 * s) as isize, 5);
            }
        }

        self.hud(if have_video { progress } else { -1.0 }, playing);
    }
}

struct State {
    fb: Fb,
    tex: Tex,
    atlas: Vec<[f32; 4]>,
}

thread_local! {
    static ST: RefCell<State> = RefCell::new(State {
        fb: Fb { w: 0, h: 0, px: Vec::new() },
        tex: Tex { w: 0, h: 0, px: Vec::new(), bgra: false },
        atlas: Vec::new(),
    });
}

/// Allocate the viewport. Returns a pointer to its RGBA pixels.
#[no_mangle]
pub extern "C" fn init(w: u32, h: u32) -> *const u8 {
    ST.with(|s| {
        let fb = &mut s.borrow_mut().fb;
        fb.w = (w as usize).clamp(64, 2048);
        fb.h = (h as usize).clamp(64, 2048);
        fb.px = vec![0; fb.w * fb.h * 4];
        fb.px.as_ptr()
    })
}

/// Allocate the video frame buffer. The page writes RGBA frames here.
#[no_mangle]
pub extern "C" fn video_buf(w: u32, h: u32) -> *mut u8 {
    ST.with(|s| {
        let t = &mut s.borrow_mut().tex;
        t.w = (w as usize).clamp(2, 1920);
        t.h = (h as usize).clamp(2, 1920);
        t.px = vec![0; t.w * t.h * 4];
        t.px.as_mut_ptr()
    })
}

/// 1 when the page writes BGRA frames (VideoFrame from some decoders), 0 for RGBA.
#[no_mangle]
pub extern "C" fn video_bgra(on: u32) {
    ST.with(|s| s.borrow_mut().tex.bgra = on != 0)
}

/// Drop the video frame (back to the idle cube).
#[no_mangle]
pub extern "C" fn video_clear() {
    ST.with(|s| {
        let t = &mut s.borrow_mut().tex;
        t.w = 0;
        t.h = 0;
        t.px = Vec::new();
    })
}

/// mode 0 = 3D screen, 1 = flat. progress in [0, 1]. playing 0 or 1.
#[no_mangle]
pub extern "C" fn render(a: f64, yaw: f64, pitch: f64, mode: u32, progress: f64, playing: u32) {
    ST.with(|s| {
        let st = &mut *s.borrow_mut();
        st.fb.render(&st.tex, &st.atlas, a, yaw, pitch, mode, progress, playing != 0);
    });
}

#[no_mangle]
pub extern "C" fn frame_len() -> usize {
    ST.with(|s| s.borrow().fb.px.len())
}

#[no_mangle]
pub extern "C" fn version() -> u32 {
    3
}

/// æ-space layer: room for `n` surfaces as [x, y, z, æ] f32, written by the host.
/// Coordinates are already centred around HUMAN://ROOT (about -1.6..1.6). n = 0 turns it off.
#[no_mangle]
pub extern "C" fn atlas_buf(n: u32) -> *mut f32 {
    ST.with(|s| {
        let at = &mut s.borrow_mut().atlas;
        at.clear();
        at.resize((n as usize).min(4096), [0.0; 4]);
        at.as_mut_ptr() as *mut f32
    })
}
