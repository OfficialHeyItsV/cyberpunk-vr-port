//! Foveated gaze for the 2.50 edition.
use core::ffi::CStr;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::ffi::CString;
use std::sync::Mutex;

use cvr_xr::eye_gaze_fov::{self as gaze, Calibration, Outcome, Phase, Point};

use crate::foveated;

extern "C" {
    fn GetMenuMode() -> i32;
    static CyberpunkVR_MainIsRightEye: i32;
}

fn tick_ms() -> u64 {
    // SAFETY: a plain clock read.
    unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() }
}

/// The eye (0 left, 1 right) a non-stereo view's image is submitted as: MAIN (view 1) is the right eye when
/// CyberpunkVR_MainIsRightEye is set, VRCAM (view 2) the other.
pub fn submitted_eye(view: u32) -> usize {
    // SAFETY: the C++ half's int.
    let main_right = unsafe { core::ptr::read_volatile(&raw const CyberpunkVR_MainIsRightEye) } != 0;
    usize::from(main_right == (view == 1))
}

/// Where one eye's zones are centred: the centre crop's middle as a share of its eye image, when, and whether a tracked
/// gaze placed it (0.2.7's Region tracking driving) or the fixed placement did.
#[derive(Clone, Copy)]
struct Focus {
    u: f32,
    v: f32,
    ms: u64,
    gaze: bool,
}
static FOCUS: Mutex<[Focus; 2]> = Mutex::new([Focus { u: 0.5, v: 0.5, ms: 0, gaze: false }; 2]);

/// Two pixels of hysteresis: tracker noise does not walk a ring back and forth.
pub fn apart(a: u32, b: u32) -> bool {
    a.abs_diff(b) >= 2
}
/// One evaluation of eye `eye` (0 left, 1 right) centred its zones at `u`, `v` of its image; `gaze`: a tracked gaze
/// placed them.
pub fn publish_focus(eye: usize, u: f32, v: f32, gaze: bool) {
    if eye < 2 && u.is_finite() && v.is_finite() {
        FOCUS.lock().unwrap_or_else(|p| p.into_inner())[eye] = Focus { u, v, ms: tick_ms(), gaze };
    }
}
/// Where eye `eye`'s zones were centred, if an evaluation placed them in the last `max_age_ms`: (u, v, placed by a
/// tracked gaze).
pub fn focus(eye: usize, max_age_ms: u64) -> Option<(f32, f32, bool)> {
    let f = *FOCUS.lock().unwrap_or_else(|p| p.into_inner()).get(eye)?;
    (f.ms != 0 && tick_ms().wrapping_sub(f.ms) <= max_age_ms).then_some((f.u, f.v, f.gaze))
}

// ---- the offsets and the calibration (GazeOffsets)

struct Calibrating {
    calibration: Calibration,
    requested: bool,
    text: String,
}
static CALIBRATING: Mutex<Calibrating> = Mutex::new(Calibrating { calibration: Calibration::NEW, requested: false, text: String::new() });
fn calibrating() -> std::sync::MutexGuard<'static, Calibrating> {
    CALIBRATING.lock().unwrap_or_else(|p| p.into_inner())
}
/// When the overlay last ran its draws with an eye image to put the dot in (the calibration's "active").
static DOT_READY_MS: AtomicU64 = AtomicU64::new(0);
static DOT_VISIBLE: AtomicBool = AtomicBool::new(false);

/// "Calibrate eye tracking" pressed.
pub fn start_calibration() {
    calibrating().requested = true;
}
pub fn calibration_running() -> bool {
    let c = calibrating();
    c.requested || c.calibration.phase() != Phase::Idle
}
/// The calibration's last message (empty before the first).
pub fn calibration_text() -> CString {
    CString::new(calibrating().text.clone()).unwrap_or_default()
}
fn say(c: &mut Calibrating, text: String) {
    c.text = text;
}
/// The new offsets saved as the panel saves (MakeLiveControlsUiState, the keys changed, SetLiveControlsUiState with
/// the file written), the first version's percent offsets cleared.
fn save_offsets(yaw_deg: f32, pitch_deg: f32) {
    use cvr_settings::live_controls_ui_state::LiveControlsUiState;
    // SAFETY: plain numbers and flags, filled from the live controls; the snapshot's foveatedExtras member is a
    // foveated::Extras (44 bytes, 4-aligned).
    unsafe {
        let mut st: LiveControlsUiState = core::mem::zeroed();
        crate::core_services::GetLiveControlsUiState(&mut st);
        let extras = &mut *(st.foveatedExtras.as_mut_ptr() as *mut foveated::Extras);
        extras.gaze_offset_deg = [yaw_deg, pitch_deg];
        extras.gaze_offset_percent = [0.0; 2];
        crate::live_controls_ui::SetLiveControlsUiState(&st, 1);
    }
}
/// Tick, once per game Present: the offset in effect, the percent conversion, the calibration's step.
pub fn tick() {
    let e = foveated::extras();
    gaze::set_offset(e.gaze_offset_deg[0], e.gaze_offset_deg[1]);
    if e.gaze_offset_percent != [0.0; 2] {
        if let (Some(left), Some(right)) = (gaze::image_fov(0), gaze::image_fov(1)) {
            let (yaw0, pitch0) = gaze::percent_to_degrees(e.gaze_offset_percent[0], e.gaze_offset_percent[1], left);
            let (yaw1, pitch1) = gaze::percent_to_degrees(e.gaze_offset_percent[0], e.gaze_offset_percent[1], right);
            let yaw = (e.gaze_offset_deg[0] + (yaw0 + yaw1) * 0.5).clamp(-15.0, 15.0);
            let pitch = (e.gaze_offset_deg[1] + (pitch0 + pitch1) * 0.5).clamp(-15.0, 15.0);
            cvr_host::log!(
                "[eyegaze] offsets converted from {:.1} %, {:.1} % of the eye image to {yaw:.2}, {pitch:.2} deg\n",
                e.gaze_offset_percent[0],
                e.gaze_offset_percent[1]
            );
            save_offsets(yaw, pitch);
            say(&mut calibrating(), format!("Offsets converted from % to degrees: X {yaw:.1}, Y {pitch:.1} deg"));
        }
    }
    let now = tick_ms();
    let mut c = calibrating();
    if core::mem::take(&mut c.requested) {
        c.calibration.start(now);
        say(&mut c, "Close this panel, then look at the dot straight ahead".into());
    }
    if c.calibration.phase() == Phase::Idle {
        DOT_VISIBLE.store(false, Relaxed);
        return;
    }
    let before = c.calibration.phase();
    let raw = gaze::view_direction_raw(50);
    // SAFETY: the C++ half's function.
    let in_game = unsafe { GetMenuMode() } == 0;
    let active = in_game && now.wrapping_sub(DOT_READY_MS.load(Relaxed)) < 500;
    let overlay_open = cvr_body::vr_overlay::cvr_vrui_visible();
    let r = c.calibration.step(now, overlay_open, active, raw.is_some(), raw.unwrap_or(gaze::FORWARD));
    DOT_VISIBLE.store(c.calibration.dot_visible(), Relaxed);
    if before == Phase::Waiting && c.calibration.phase() == Phase::Settling {
        say(&mut c, "Look at the dot and hold still".into());
    }
    match r.outcome {
        Outcome::None => {}
        Outcome::Calibrated => {
            drop(c);
            save_offsets(r.yaw_deg, r.pitch_deg);
            cvr_host::log!(
                "[eyegaze] calibrated: offset {:.2}, {:.2} deg, {:.0} % of frames tracked, spread {:.2} deg\n",
                r.yaw_deg,
                r.pitch_deg,
                r.tracked * 100.0,
                r.spread_deg
            );
            say(
                &mut calibrating(),
                format!("Calibrated: X {:.1}, Y {:.1} deg ({:.0} % tracked, spread {:.1} deg)", r.yaw_deg, r.pitch_deg, r.tracked * 100.0, r.spread_deg),
            );
        }
        Outcome::TimedOut => say(&mut c, "Calibration cancelled: the panel stayed open for 15 s".into()),
        Outcome::NotActive => say(&mut c, "Calibration needs the game (not a menu) and an eye image to show the dot in".into()),
        Outcome::TooFewTracked => {
            cvr_host::log!("[eyegaze] calibration rejected: {:.0} % tracked\n", r.tracked * 100.0);
            say(&mut c, format!("Not calibrated: only {:.0} % of frames tracked. Keep your eyes on the dot and try again", r.tracked * 100.0));
        }
        Outcome::TooMuchSpread => {
            cvr_host::log!("[eyegaze] calibration rejected: spread {:.2} deg\n", r.spread_deg);
            say(&mut c, format!("Not calibrated: the gaze moved (spread {:.1} deg). Hold still on the dot and try again", r.spread_deg));
        }
    }
}

/// The calibration's dot, from the overlay's draws (the panel closed): VIEW's forward in each eye's image -- both halves
/// under engine stereo, MAIN's image otherwise -- white inside a black ring.
pub fn draw_calibration_dot() {
    let engine_stereo = crate::eye_windows::engine_stereo();
    if engine_stereo && crate::eye_windows::one_picture() {
        return;
    }
    let back = crate::imgui::Io::get().display_size();
    let eye_w = if engine_stereo { back[0] * 0.5 } else { back[0] };
    if eye_w <= 1.0 || back[1] <= 1.0 {
        return;
    }
    let main = submitted_eye(1);
    let eyes: &[usize] = if engine_stereo { &[0, 1] } else { core::slice::from_ref(&main) };
    let points: Vec<(f32, Point)> = eyes
        .iter()
        .filter_map(|&e| gaze::project_view(e, gaze::FORWARD).map(|p| (if engine_stereo { e as f32 * eye_w } else { 0.0 }, p)))
        .collect();
    if points.is_empty() {
        return;
    }
    DOT_READY_MS.store(tick_ms(), Relaxed);
    if !DOT_VISIBLE.load(Relaxed) {
        return;
    }
    let Some(dl) = crate::imgui::background_draw_list_handle() else { return };
    const BLACK: u32 = 255 << 24;
    const WHITE: u32 = u32::MAX;
    let radius = (eye_w * 0.006).max(6.0);
    for (left, p) in points {
        let centre = [left + p.u * eye_w, p.v * back[1]];
        dl.push_clip_rect([left, 0.0], [left + eye_w, back[1]], true);
        dl.circle_filled(centre, radius, BLACK);
        dl.circle_filled(centre, radius * 0.55, WHITE);
        dl.pop_clip_rect();
    }
}

/// The calibration button's label for the panel.
pub fn calibrate_label() -> &'static CStr {
    if calibration_running() {
        c"Calibrating..."
    } else {
        c"Calibrate eye tracking"
    }
}
