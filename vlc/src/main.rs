//! plaeyr-vlc 0.1 · puente libVLC → núcleo Rust de Plæyr.
//! libVLC decodifica (cualquier formato, archivo o stream) y entrega cada cuadro
//! RV32 (BGRA en memoria) directo en video_buf del núcleo; el núcleo dibuja el viewport.
//! libVLC (LGPL-2.1) se enlaza dinámicamente: Plæyr sigue Apache-2.0.
//! Uso: plaeyr-vlc <archivo|url> [3d|flat]   Teclas: Espacio pausa · M modo · Esc salir
#[path = "../../src/lib.rs"]
#[allow(dead_code)]
mod core;

use std::ffi::{c_char, c_void, CString};
use std::time::Instant;

#[allow(non_camel_case_types)] type vlc = c_void;
#[link(name = "vlc")]
extern "C" {
    fn libvlc_new(argc: i32, argv: *const *const c_char) -> *mut vlc;
    fn libvlc_media_new_location(inst: *mut vlc, mrl: *const c_char) -> *mut vlc;
    fn libvlc_media_new_path(inst: *mut vlc, path: *const c_char) -> *mut vlc;
    fn libvlc_media_player_new_from_media(m: *mut vlc) -> *mut vlc;
    fn libvlc_media_release(m: *mut vlc);
    fn libvlc_video_set_callbacks(mp: *mut vlc,
        lock: extern "C" fn(*mut c_void, *mut *mut c_void) -> *mut c_void,
        unlock: Option<extern "C" fn(*mut c_void, *mut c_void, *const *mut c_void)>,
        display: Option<extern "C" fn(*mut c_void, *mut c_void)>, opaque: *mut c_void);
    fn libvlc_video_set_format(mp: *mut vlc, chroma: *const c_char, w: u32, h: u32, pitch: u32);
    fn libvlc_media_player_play(mp: *mut vlc) -> i32;
    fn libvlc_media_player_set_pause(mp: *mut vlc, pause: i32);
    fn libvlc_media_player_get_position(mp: *mut vlc) -> f32;
    fn libvlc_media_player_release(mp: *mut vlc);
    fn libvlc_release(i: *mut vlc);
}

const VW: u32 = 640; const VH: u32 = 360;   // cuadro decodificado
const W: usize = 540; const H: usize = 960; // viewport 9:16

extern "C" fn lock(buf: *mut c_void, planes: *mut *mut c_void) -> *mut c_void {
    unsafe { *planes = buf; } std::ptr::null_mut()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let src = a.get(1).expect("uso: plaeyr-vlc <archivo|url> [3d|flat]");
    let mut mode: u32 = if a.get(2).map(|s| s == "flat").unwrap_or(false) { 1 } else { 0 };
    let fb = core::init(W as u32, H as u32);
    let vb = core::video_buf(VW, VH) as *mut c_void;
    core::video_bgra(1);
    unsafe {
        let inst = libvlc_new(0, std::ptr::null());
        assert!(!inst.is_null(), "libVLC no se pudo iniciar (¿VLC instalado?)");
        let c = CString::new(src.as_str()).unwrap();
        let m = if src.contains("://") { libvlc_media_new_location(inst, c.as_ptr()) } else { libvlc_media_new_path(inst, c.as_ptr()) };
        let mp = libvlc_media_player_new_from_media(m); libvlc_media_release(m);
        libvlc_video_set_callbacks(mp, lock, None, None, vb);
        let rv32 = CString::new("RV32").unwrap();
        libvlc_video_set_format(mp, rv32.as_ptr(), VW, VH, VW * 4);
        libvlc_media_player_play(mp);
        let mut win = minifb::Window::new("Plæyr × libVLC", W, H, Default::default()).expect("ventana");
        let mut out = vec![0u32; W * H]; let t0 = Instant::now(); let mut playing = true;
        while win.is_open() && !win.is_key_down(minifb::Key::Escape) {
            if win.is_key_pressed(minifb::Key::Space, minifb::KeyRepeat::No) { playing = !playing; libvlc_media_player_set_pause(mp, !playing as i32); }
            if win.is_key_pressed(minifb::Key::M, minifb::KeyRepeat::No) { mode ^= 1; }
            let t = t0.elapsed().as_secs_f64();
            core::render(t, 0.35 * (t * 0.3).sin(), 0.12, mode, libvlc_media_player_get_position(mp) as f64, playing as u32);
            let px = std::slice::from_raw_parts(fb, W * H * 4);
            for (o, p) in out.iter_mut().zip(px.chunks_exact(4)) { *o = (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32; }
            win.update_with_buffer(&out, W, H).unwrap();
        }
        libvlc_media_player_release(mp); libvlc_release(inst);
    }
}
