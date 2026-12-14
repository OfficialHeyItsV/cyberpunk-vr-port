//! SCN-01: the scanner's eye-gaze keys (formerly g_liveControls.xrScanner*, parsed, clamped and written back by
//! src/Core/LiveControlsPoll.cpp), kept here as haptic_route keeps r34's gain: parsed by live_controls.rs as they are
//! read (LiveControlsValues keeps its layout), shown and written back by cvr-render's live_controls_ui.rs, read by the
//! targeting (cvr-rig weapon_aim.rs) and the scanner's feed (cvr-ffi mechanics/scanner_gaze.rs). The circle's keys
//! (its scale, offsets, the port's own circle, its cut-out size, off-target) are carried, so the player's values
//! survive; SCN-01c reads them for the circle at the target (cvr-camera scanner_gaze.rs, cvr-xr hud_quad.rs).
use crate::crt::{ptr, scan};
use core::ffi::{c_char, CStr};
use std::sync::Mutex;

/// The keys, in the old file's order (also the panel snapshot's scannerGaze member).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Keys {
    /// xr_scanner_gaze: the scanner follows the eyes.
    pub gaze: i32,
    /// xr_scanner_lock: holding the right trigger keeps the scan.
    pub lock: i32,
    /// xr_scanner_gaze_smoothing, 0..100.
    pub smoothing: i32,
    /// xr_scanner_reticle_scale, percent 50..200 (the circle).
    pub reticle_scale: i32,
    /// xr_scanner_reticle_offset_x / _y, tenths of a degree -150..150 (the circle).
    pub reticle_offset_x: i32,
    pub reticle_offset_y: i32,
    /// xr_scanner_own_reticle: the port's own circle at the target's depth.
    pub own_reticle: i32,
    /// xr_scanner_reticle_size, percent 50..200 (the circle's cut-out).
    pub reticle_size: i32,
    /// xr_scanner_reticle_idle: 0 hidden off-target, 1 following the gaze (the circle).
    pub reticle_idle: i32,
}
const _: () = assert!(core::mem::size_of::<Keys>() == 36);
/// The old defaults (include/Overlay/LiveControlsUi.hpp, r36).
pub const DEFAULTS: Keys =
    Keys { gaze: 1, lock: 1, smoothing: 50, reticle_scale: 100, reticle_offset_x: 0, reticle_offset_y: 0, own_reticle: 1, reticle_size: 100, reticle_idle: 0 };
impl Keys {
    /// LiveControlsPoll.cpp's clamps.
    pub fn normalized(mut self) -> Keys {
        self.gaze = (self.gaze != 0) as i32;
        self.lock = (self.lock != 0) as i32;
        self.smoothing = self.smoothing.clamp(0, 100);
        self.reticle_scale = self.reticle_scale.clamp(50, 200);
        self.reticle_offset_x = self.reticle_offset_x.clamp(-150, 150);
        self.reticle_offset_y = self.reticle_offset_y.clamp(-150, 150);
        self.own_reticle = (self.own_reticle != 0) as i32;
        self.reticle_size = self.reticle_size.clamp(50, 200);
        self.reticle_idle = (self.reticle_idle != 0) as i32;
        self
    }
    pub fn to_snapshot(self) -> [i32; 9] {
        let k = self;
        [k.gaze, k.lock, k.smoothing, k.reticle_scale, k.reticle_offset_x, k.reticle_offset_y, k.own_reticle, k.reticle_size, k.reticle_idle]
    }
    pub fn from_snapshot(v: [i32; 9]) -> Keys {
        let [gaze, lock, smoothing, reticle_scale, reticle_offset_x, reticle_offset_y, own_reticle, reticle_size, reticle_idle] = v;
        Keys { gaze, lock, smoothing, reticle_scale, reticle_offset_x, reticle_offset_y, own_reticle, reticle_size, reticle_idle }.normalized()
    }
    /// The lines the save writes, after xr_vr_weapon_wheel as the old file had them.
    pub fn lines(self) -> [(&'static CStr, i32); 9] {
        let k = self.normalized();
        [
            (c"xr_scanner_gaze=%d\n", k.gaze),
            (c"xr_scanner_lock=%d\n", k.lock),
            (c"xr_scanner_gaze_smoothing=%d\n", k.smoothing),
            (c"xr_scanner_reticle_scale=%d\n", k.reticle_scale),
            (c"xr_scanner_reticle_offset_x=%d\n", k.reticle_offset_x),
            (c"xr_scanner_reticle_offset_y=%d\n", k.reticle_offset_y),
            (c"xr_scanner_own_reticle=%d\n", k.own_reticle),
            (c"xr_scanner_reticle_size=%d\n", k.reticle_size),
            (c"xr_scanner_reticle_idle=%d\n", k.reticle_idle),
        ]
    }
}
static KEYS: Mutex<Keys> = Mutex::new(DEFAULTS);
fn lock() -> std::sync::MutexGuard<'static, Keys> {
    KEYS.lock().unwrap_or_else(|p| p.into_inner())
}
/// The keys in effect.
pub fn keys() -> Keys {
    lock().normalized()
}
/// Set from the panel's snapshot.
pub fn set_keys(k: Keys) {
    *lock() = k.normalized();
}
/// One of the keys, as `sscanf_s` reads it (the space before `=` also matches none), into the keys in effect; false for
/// any other line.
///
/// # Safety
/// `line` is a C string.
pub unsafe fn parse_line(line: *const c_char) -> bool {
    let mut number = 0i32;
    let mut guard = lock();
    let k = &mut *guard;
    let fields: [(&CStr, &mut i32); 9] = [
        (c"xr_scanner_gaze = %d", &mut k.gaze),
        (c"xr_scanner_lock = %d", &mut k.lock),
        (c"xr_scanner_gaze_smoothing = %d", &mut k.smoothing),
        (c"xr_scanner_reticle_scale = %d", &mut k.reticle_scale),
        (c"xr_scanner_reticle_offset_x = %d", &mut k.reticle_offset_x),
        (c"xr_scanner_reticle_offset_y = %d", &mut k.reticle_offset_y),
        (c"xr_scanner_own_reticle = %d", &mut k.own_reticle),
        (c"xr_scanner_reticle_size = %d", &mut k.reticle_size),
        (c"xr_scanner_reticle_idle = %d", &mut k.reticle_idle),
    ];
    for (format, field) in fields {
        // SAFETY: the caller's line, into an int.
        if unsafe { scan(line, format, &[ptr(&mut number)]) } == 1 {
            *field = number;
            return true;
        }
    }
    false
}
