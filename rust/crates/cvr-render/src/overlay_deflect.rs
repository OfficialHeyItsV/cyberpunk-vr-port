//! MEL-36 (r110): the faint white dot where bullets deflected by V's blade go. cvr-ffi's mechanics/deflect_aim.rs
//! hands over the point each frame while a deflect would happen (the crosshair's line, traced, in the active camera's
//! axes: x right, y forward, z up); it is drawn on the background list as the left gun's dot is (overlay_barrel.rs):
//! once in the first eye without engine stereo (the second eye's composite carries the overlay), else in both halves
//! of the backbuffer, each eye seeing it from its own place. A point older than FRESH_MS is not drawn, so the dot goes
//! the moment the block ends or the mechanics stop handing it over.

use crate::eye_windows as ew;
use crate::imgui::{background_draw_list_handle, Io};
use crate::overlay_exports::{CyberpunkVR_BarrelDotEyeSign, CyberpunkVR_BarrelDotOffX2};
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Acquire, Ordering::Relaxed, Ordering::Release};
use cvr_camera::barrel_dot::{eye_pixel, half_ipd, main_sign, ndc};
use cvr_camera::projection::{map_ndc_x, map_ndc_y, EyeWindow};

#[allow(non_upper_case_globals)]
extern "C" {
    fn CyberpunkVRPort_HalfIpd() -> f32;
    static CyberpunkVR_MainIsRightEye: i32;
}

/// The point (f32 bits) and when it was handed over (GetTickCount64 ms; 0 for none).
static AIM: [AtomicU32; 3] = [const { AtomicU32::new(0) }; 3];
static AIM_MS: AtomicU64 = AtomicU64::new(0);
const FRESH_MS: u64 = 200;
const HALF_IPD_SLOT: i32 = 95;
/// IM_COL32(255, 255, 255, 150) and its glow IM_COL32(255, 255, 255, 40): faint, white.
const WHITE: u32 = (150 << 24) | (255 << 16) | (255 << 8) | 255;
const GLOW: u32 = (40 << 24) | (255 << 16) | (255 << 8) | 255;
const RADIUS: f32 = 2.5;

fn now_ms() -> u64 {
    // SAFETY: a plain clock read.
    unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() }
}
/// The point the deflected bullets go to, in the camera's axes (the game thread, each frame while it holds).
pub fn show(at: [f32; 3]) {
    for (k, v) in at.iter().enumerate() {
        AIM[k].store(v.to_bits(), Relaxed);
    }
    AIM_MS.store(now_ms().max(1), Release);
}
/// No dot.
pub fn hide() {
    AIM_MS.store(0, Release);
}

/// The dot, drawn with the overlay's world-space marks (imgui_overlay.rs debug_draws).
pub fn draw() {
    let ms = AIM_MS.load(Acquire);
    if ms == 0 || now_ms().wrapping_sub(ms) > FRESH_MS {
        return;
    }
    let local = [0, 1, 2].map(|k| f32::from_bits(AIM[k].load(Relaxed)));
    if !local.iter().all(|v| v.is_finite()) || !(local[1] > 0.3) {
        return;
    }
    let engine_stereo = ew::engine_stereo();
    if engine_stereo && ew::one_picture() {
        return;
    }
    let back = Io::get().display_size();
    let display = [if engine_stereo { back[0] * 0.5 } else { back[0] }, back[1]];
    if display[0] <= 1.0 || display[1] <= 1.0 {
        return;
    }
    // SAFETY: a plain call.
    let half = half_ipd(unsafe { CyberpunkVRPort_HalfIpd() }, ew::shared_slot(HALF_IPD_SLOT));
    // SAFETY: globals the overlay's other marks read the same way (volatile).
    let (eye_sign, off_x2, main_is_right) = unsafe {
        (
            core::ptr::read_volatile(core::ptr::addr_of!(CyberpunkVR_BarrelDotEyeSign)),
            core::ptr::read_volatile(core::ptr::addr_of!(CyberpunkVR_BarrelDotOffX2)),
            core::ptr::read_volatile(core::ptr::addr_of!(CyberpunkVR_MainIsRightEye)) != 0,
        )
    };
    // the point from one eye: half the eyes' distance along the camera's own x
    let dot_for_eye = |sign: f32| -> Option<[f32; 2]> {
        let mut out = [0.0f32; 2];
        // SAFETY: Projection writes the two coordinates of this local point.
        unsafe { ew::project(local[0] - half * sign, local[2], -local[1], display[0], display[1], &mut out) }.then_some(out)
    };
    let s_main = main_sign(engine_stereo, main_is_right, eye_sign);
    let Some(sc) = dot_for_eye(s_main) else { return };
    let sc_second = dot_for_eye(-s_main).unwrap_or(sc);
    let Some(dl) = background_draw_list_handle() else { return };
    if !engine_stereo {
        dl.circle_filled(sc, RADIUS * 2.2, GLOW);
        dl.circle_filled(sc, RADIUS, WHITE);
        return;
    }
    let main_eye = usize::from(main_is_right);
    let [mut x2, mut y2] = ndc(sc_second, display);
    let mut windows = [EyeWindow::default(); 2];
    // SAFETY: The local array holds both eye windows.
    if unsafe { ew::asym_windows(&mut windows) } {
        x2 = map_ndc_x(x2, &windows[main_eye], &windows[1 - main_eye]);
        y2 = map_ndc_y(y2, &windows[main_eye], &windows[1 - main_eye]);
    }
    x2 += off_x2;
    let first = ndc(sc, display);
    for eye in 0..2usize {
        let left = eye as f32 * display[0];
        let at = eye_pixel(if eye == main_eye { first } else { [x2, y2] }, eye as i32, display);
        dl.push_clip_rect([left, 0.0], [left + display[0], display[1]], true);
        dl.circle_filled(at, RADIUS * 2.2, GLOW);
        dl.circle_filled(at, RADIUS, WHITE);
        dl.pop_clip_rect();
    }
}
