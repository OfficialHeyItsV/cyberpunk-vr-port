//! FOV-01's gaze readers on 0.2.7 (r90): the gaze in each eye's image, the follower, the eye-tracking offset and its
//! calibration -- what our features that follow the eyes read: the foveated rings (FOV-01 part b), peripheral shading
//! that follows the eyes (FOV-02), the scanner's gaze (SCN-01) and the clean HUD's and the watch's (HUD-01, HUD-03).
//! Formerly src/Runtimes/EyeGaze.cpp and the pure math of include/Render/FoveatedGaze.hpp, as cvr-xr's eye_gaze.
//!
//! The math (the projection, the follower, the offset, the calibration) is pure and testable here. Its readers:
//! fixed VRS's "Follow eye tracking" and the foveated rings (cvr-render) and the scanner's gaze (cvr-rig, through
//! `cvr_eye_gaze_view_direction`). The sharp centre of foveated DLSS follows 0.2.7's own eye tracking (cvr-render
//! eye_gaze.rs), not this.
#![allow(clippy::missing_safety_doc, unsafe_op_in_unsafe_fn)]
use cvr_host::log;
use openxr_sys as xr;
use std::ffi::CStr;
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};
use std::sync::Mutex;

// ---- the math (include/Render/FoveatedGaze.hpp) ------------------------------------------------------------------

/// A direction in the head's VIEW space (-Z forward, +Y up, +X right).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub const FORWARD: Vec3 = Vec3 { x: 0.0, y: 0.0, z: -1.0 };
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
pub const IDENTITY: Quat = Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
/// Radians, OpenXR's convention (left and down negative).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fov {
    pub left: f32,
    pub right: f32,
    pub up: f32,
    pub down: f32,
}
/// What was submitted for one eye: its orientation and field of view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EyeImage {
    pub orientation: Quat,
    pub fov: Fov,
    pub valid: bool,
}
const NO_EYE: EyeImage = EyeImage { orientation: IDENTITY, fov: Fov { left: 0.0, right: 0.0, up: 0.0, down: 0.0 }, valid: false };
/// A place in an eye's image: u from the left edge (0) to the right (1), v from the top (0) to the bottom (1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub u: f32,
    pub v: f32,
    pub valid: bool,
}
pub const NO_POINT: Point = Point { u: 0.5, v: 0.5, valid: false };
pub const DEGREES: f32 = 0.017_453_292;

pub fn conj(q: Quat) -> Quat {
    Quat { x: -q.x, y: -q.y, z: -q.z, w: q.w }
}
pub fn mul(a: Quat, b: Quat) -> Quat {
    Quat {
        x: a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
        y: a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
        z: a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
        w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
    }
}
pub fn rotate(q: Quat, v: Vec3) -> Vec3 {
    let r = mul(mul(q, Quat { x: v.x, y: v.y, z: v.z, w: 0.0 }), conj(q));
    Vec3 { x: r.x, y: r.y, z: r.z }
}
pub fn normalize(q: Quat) -> Quat {
    let n = (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w).sqrt();
    if !(n > 1e-6) {
        return IDENTITY;
    }
    Quat { x: q.x / n, y: q.y / n, z: q.z / n, w: q.w / n }
}
/// The head both eye images hang from: midway between the two orientations (sign-aligned).
pub fn head(a: Quat, mut b: Quat) -> Quat {
    if a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w < 0.0 {
        b = Quat { x: -b.x, y: -b.y, z: -b.z, w: -b.w };
    }
    normalize(Quat { x: a.x + b.x, y: a.y + b.y, z: a.z + b.z, w: a.w + b.w })
}
/// A field of view the projection can use: finite, ordered, each edge inside 85 degrees.
pub fn usable_fov(f: Fov) -> bool {
    const MAX: f32 = 1.48;
    [f.left, f.right, f.up, f.down].iter().all(|a| a.is_finite())
        && f.left > -MAX
        && f.left < f.right
        && f.right < MAX
        && f.down > -MAX
        && f.down < f.up
        && f.up < MAX
}
/// The gaze (VIEW space, unit or not) in one eye's image; `eye_rel_head` = conj(head) * the eye's orientation.
pub fn project(gaze: Vec3, eye_rel_head: Quat, fov: Fov) -> Point {
    if !usable_fov(fov) {
        return NO_POINT;
    }
    let d = rotate(conj(eye_rel_head), gaze);
    if !(d.z < -1e-3) || !d.x.is_finite() || !d.y.is_finite() {
        return NO_POINT;
    }
    let (tx, ty) = (d.x / -d.z, d.y / -d.z);
    let (l, r, u, dn) = (fov.left.tan(), fov.right.tan(), fov.up.tan(), fov.down.tan());
    let mut p = Point { u: (tx - l) / (r - l), v: (u - ty) / (u - dn), valid: true };
    p.valid = p.u.is_finite() && p.v.is_finite();
    // A gaze well outside the picture is not a gaze at it (a bad sample, a blink's artefact).
    if p.valid && (p.u < -0.25 || p.u > 1.25 || p.v < -0.25 || p.v > 1.25) {
        p.valid = false;
    }
    if p.valid {
        p.u = p.u.clamp(0.0, 1.0);
        p.v = p.v.clamp(0.0, 1.0);
    }
    p
}
/// Both eyes at once, from the two submitted eye images.
pub fn project_both(gaze: Vec3, eyes: &[EyeImage; 2]) -> [Point; 2] {
    if !eyes[0].valid || !eyes[1].valid {
        return [NO_POINT; 2];
    }
    let h = conj(head(eyes[0].orientation, eyes[1].orientation));
    [project(gaze, mul(h, eyes[0].orientation), eyes[0].fov), project(gaze, mul(h, eyes[1].orientation), eyes[1].fov)]
}
/// The crop origin on a render grid that puts the crop's centre on `at` (0..1), clamped inside the image.
pub fn origin(full: u32, size: u32, at: f32) -> u32 {
    if size >= full {
        return 0;
    }
    let want = (f64::from(at) * f64::from(full) - f64::from(size) * 0.5).round() as i64;
    want.clamp(0, i64::from(full - size)) as u32
}

/// The follower's timing: a short ease toward the newest gaze (only the tracker's noise; the eye's own saccades are
/// faster than any frame), a hold through brief losses (blinks), then a return to the fixed placement.
#[derive(Clone, Copy, Debug)]
pub struct FollowConfig {
    pub smoothing_ms: f32,
    pub hold_ms: u64,
    pub return_ms: u64,
}
pub const FOLLOW: FollowConfig = FollowConfig { smoothing_ms: 12.0, hold_ms: 400, return_ms: 150 };
/// Per-eye follower (Follower).
#[derive(Clone, Copy, Debug)]
pub struct Follower {
    u: f32,
    v: f32,
    have: bool,
    last_valid_ms: u64,
}
impl Follower {
    pub const NEW: Follower = Follower { u: 0.5, v: 0.5, have: false, last_valid_ms: 0 };
    /// Where the centre goes now, and whether gaze (live or held) drives it. `fixed_*`: where the fixed placement puts
    /// it; `dt_ms`: since the last call.
    pub fn update(&mut self, sample: Point, fixed_u: f32, fixed_v: f32, now_ms: u64, dt_ms: f32, c: &FollowConfig) -> (Point, bool) {
        if sample.valid {
            if !self.have {
                (self.u, self.v, self.have) = (sample.u, sample.v, true);
            } else {
                let a = if c.smoothing_ms > 0.0 { 1.0 - (-dt_ms.max(0.0) / c.smoothing_ms).exp() } else { 1.0 };
                self.u += (sample.u - self.u) * a;
                self.v += (sample.v - self.v) * a;
            }
            self.last_valid_ms = now_ms;
            return (Point { u: self.u, v: self.v, valid: true }, true);
        }
        let fixed = Point { u: fixed_u, v: fixed_v, valid: true };
        if !self.have {
            return (fixed, false);
        }
        let since = now_ms.wrapping_sub(self.last_valid_ms);
        if since <= c.hold_ms {
            return (Point { u: self.u, v: self.v, valid: true }, true);
        }
        let t = if c.return_ms != 0 { ((since - c.hold_ms) as f32 / c.return_ms as f32).clamp(0.0, 1.0) } else { 1.0 };
        if t >= 1.0 {
            *self = Follower { u: fixed_u, v: fixed_v, have: false, last_valid_ms: self.last_valid_ms };
            return (fixed, false);
        }
        (Point { u: self.u + (fixed_u - self.u) * t, v: self.v + (fixed_v - self.v) * t, valid: true }, false)
    }
    pub fn reset(&mut self) {
        *self = Follower::NEW;
    }
}

/// The eye-tracking offset (xr_eye_gaze_offset_x / _y): the ray turned by yaw (positive right) and pitch (positive up)
/// degrees, as angles of its two tangents in VIEW. Zero is the identity.
pub fn offset_gaze(d: Vec3, yaw_deg: f32, pitch_deg: f32) -> Vec3 {
    if (yaw_deg == 0.0 && pitch_deg == 0.0) || !(d.z < -1e-3) || !yaw_deg.is_finite() || !pitch_deg.is_finite() {
        return d;
    }
    const LIMIT: f32 = 1.48;
    let ax = ((d.x / -d.z).atan() + yaw_deg * DEGREES).clamp(-LIMIT, LIMIT);
    let ay = ((d.y / -d.z).atan() + pitch_deg * DEGREES).clamp(-LIMIT, LIMIT);
    let (tx, ty) = (ax.tan(), ay.tan());
    let n = (tx * tx + ty * ty + 1.0).sqrt();
    let len = (d.x * d.x + d.y * d.y + d.z * d.z).sqrt();
    Vec3 { x: tx / n * len, y: ty / n * len, z: -1.0 / n * len }
}
/// The first offsets were a share of the eye image (+x right, +y DOWN, xr_foveated_gaze_offset_x / _y): the same move
/// as degrees at that image's centre, so a value already set keeps its effect.
pub fn percent_to_degrees(percent_x: f32, percent_y: f32, f: Fov) -> (f32, f32) {
    if !usable_fov(f) {
        return (0.0, 0.0);
    }
    let (l, r, u, dn) = (f.left.tan(), f.right.tan(), f.up.tan(), f.down.tan());
    let (cx, cy) = ((l + r) * 0.5, (u + dn) * 0.5);
    (((cx + percent_x / 100.0 * (r - l)).atan() - cx.atan()) / DEGREES, ((cy - percent_y / 100.0 * (u - dn)).atan() - cy.atan()) / DEGREES)
}

/// "Calibrate eye tracking": the player presses it, closes the overlay and looks at a dot straight ahead (VIEW's
/// forward, in each eye). After a settling time the RAW gaze is averaged; the offsets that turn that average onto the
/// dot are the result, unless too few frames were tracked or the gaze wandered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Waiting,
    Settling,
    Collecting,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    None,
    Calibrated,
    TimedOut,
    NotActive,
    TooFewTracked,
    TooMuchSpread,
}
#[derive(Clone, Copy, Debug)]
pub struct CalibrationResult {
    pub outcome: Outcome,
    /// The new offsets (Calibrated).
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    /// The share of frames tracked while collecting.
    pub tracked: f32,
    /// The gaze's standard deviation while collecting.
    pub spread_deg: f32,
}
const NO_RESULT: CalibrationResult = CalibrationResult { outcome: Outcome::None, yaw_deg: 0.0, pitch_deg: 0.0, tracked: 0.0, spread_deg: 0.0 };
#[derive(Clone, Copy, Debug)]
pub struct Calibration {
    phase: Phase,
    since: u64,
    frames: u32,
    tracked: u32,
    sx: f64,
    sy: f64,
    sxx: f64,
    syy: f64,
}
impl Calibration {
    pub const START_TIMEOUT_MS: u64 = 15000;
    pub const SETTLE_MS: u64 = 600;
    pub const COLLECT_MS: u64 = 1500;
    pub const MIN_TRACKED: f32 = 0.70;
    pub const MAX_SPREAD_DEG: f32 = 2.0;
    pub const MAX_OFFSET_DEG: f32 = 15.0;
    pub const NEW: Calibration = Calibration { phase: Phase::Idle, since: 0, frames: 0, tracked: 0, sx: 0.0, sy: 0.0, sxx: 0.0, syy: 0.0 };
    pub fn start(&mut self, now: u64) {
        *self = Calibration { phase: Phase::Waiting, since: now, ..Calibration::NEW };
    }
    pub fn cancel(&mut self) {
        self.phase = Phase::Idle;
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn dot_visible(&self) -> bool {
        matches!(self.phase, Phase::Settling | Phase::Collecting)
    }
    /// One frame: `overlay_open`, the overlay the button is in is still up (the dot waits for it); `active`, the dot is
    /// shown; `tracked` and `raw`, this frame's raw gaze in VIEW. An outcome once, when it ends.
    pub fn step(&mut self, now: u64, overlay_open: bool, active: bool, tracked: bool, raw: Vec3) -> CalibrationResult {
        let ended = |c: &mut Calibration, outcome: Outcome| {
            c.phase = Phase::Idle;
            CalibrationResult { outcome, ..NO_RESULT }
        };
        match self.phase {
            Phase::Idle => NO_RESULT,
            Phase::Waiting => {
                if overlay_open {
                    if now.wrapping_sub(self.since) > Self::START_TIMEOUT_MS {
                        return ended(self, Outcome::TimedOut);
                    }
                    return NO_RESULT;
                }
                if !active {
                    return ended(self, Outcome::NotActive);
                }
                (self.phase, self.since) = (Phase::Settling, now);
                NO_RESULT
            }
            Phase::Settling => {
                if !active {
                    return ended(self, Outcome::NotActive);
                }
                if now.wrapping_sub(self.since) >= Self::SETTLE_MS {
                    *self = Calibration { phase: Phase::Collecting, since: now, ..Calibration::NEW };
                }
                NO_RESULT
            }
            Phase::Collecting => {
                if !active {
                    return ended(self, Outcome::NotActive);
                }
                self.sample(tracked, raw);
                if now.wrapping_sub(self.since) < Self::COLLECT_MS {
                    return NO_RESULT;
                }
                self.phase = Phase::Idle;
                self.finish()
            }
        }
    }
    /// One collected frame.
    pub fn sample(&mut self, tracked: bool, raw: Vec3) {
        self.frames += 1;
        if tracked && raw.z < -0.2 && raw.x.is_finite() && raw.y.is_finite() {
            let ax = f64::from((raw.x / -raw.z).atan() / DEGREES);
            let ay = f64::from((raw.y / -raw.z).atan() / DEGREES);
            self.tracked += 1;
            self.sx += ax;
            self.sy += ay;
            self.sxx += ax * ax;
            self.syy += ay * ay;
        }
    }
    /// The decision, from the collected sums.
    pub fn finish(&self) -> CalibrationResult {
        let mut r = NO_RESULT;
        r.tracked = if self.frames != 0 { self.tracked as f32 / self.frames as f32 } else { 0.0 };
        if self.tracked == 0 || r.tracked < Self::MIN_TRACKED {
            r.outcome = Outcome::TooFewTracked;
            return r;
        }
        let n = f64::from(self.tracked);
        let (mx, my) = (self.sx / n, self.sy / n);
        let (vx, vy) = ((self.sxx / n - mx * mx).max(0.0), (self.syy / n - my * my).max(0.0));
        r.spread_deg = (vx + vy).sqrt() as f32;
        if r.spread_deg > Self::MAX_SPREAD_DEG {
            r.outcome = Outcome::TooMuchSpread;
            return r;
        }
        r.yaw_deg = (-mx as f32).clamp(-Self::MAX_OFFSET_DEG, Self::MAX_OFFSET_DEG);
        r.pitch_deg = (-my as f32).clamp(-Self::MAX_OFFSET_DEG, Self::MAX_OFFSET_DEG);
        r.outcome = Outcome::Calibrated;
        r
    }
}

// ---- the runtime side (src/Runtimes/EyeGaze.cpp) -------------------------------------------------------------------

/// What the eye gaze is doing, for the panels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GazeState {
    Unsupported = 0,
    NoSystem = 1,
    NotPermitted = 2,
    Waiting = 3,
    Tracking = 4,
}
impl GazeState {
    pub fn text(self) -> &'static CStr {
        match self {
            GazeState::Unsupported => c"Runtime has no eye-gaze extension",
            GazeState::NoSystem => c"Headset reports no eye tracking",
            GazeState::NotPermitted => c"Eye gaze not active (check the runtime's eye tracking setting)",
            GazeState::Waiting => c"Waiting for eye tracking",
            GazeState::Tracking => c"Tracking",
        }
    }
}
static GAZE_STATE: AtomicU8 = AtomicU8::new(GazeState::Unsupported as u8);
pub fn gaze_state() -> GazeState {
    match GAZE_STATE.load(Ordering::Relaxed) {
        1 => GazeState::NoSystem,
        2 => GazeState::NotPermitted,
        3 => GazeState::Waiting,
        4 => GazeState::Tracking,
        _ => GazeState::Unsupported,
    }
}
fn set_gaze_state(s: GazeState) {
    GAZE_STATE.store(s as u8, Ordering::Relaxed);
}

/// What pull() keeps between cycles (the XR thread): the log's counts and the state last said.
struct State {
    samples: u64,
    tracked: u64,
    last_report: u64,
    first_logged: bool,
    said: u8,
}
static STATE: Mutex<State> = Mutex::new(State { samples: 0, tracked: 0, last_report: 0, first_logged: false, said: 0xff });
/// The newest gaze and the submitted eye images (Read, ProjectView ...).
struct Shared {
    eyes: [EyeImage; 2],
    gaze: Vec3,
    gaze_ms: u64,
    gaze_valid: bool,
}
static SHARED: Mutex<Shared> = Mutex::new(Shared { eyes: [NO_EYE; 2], gaze: FORWARD, gaze_ms: 0, gaze_valid: false });
/// SetOffset's degrees (f32 bits).
static OFFSET_YAW: AtomicU32 = AtomicU32::new(0);
static OFFSET_PITCH: AtomicU32 = AtomicU32::new(0);

fn lock() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|p| p.into_inner())
}
fn shared() -> std::sync::MutexGuard<'static, Shared> {
    SHARED.lock().unwrap_or_else(|p| p.into_inner())
}
fn now_ms() -> u64 {
    // SAFETY: the system clock.
    unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() }
}
fn quat(q: xr::Quaternionf) -> Quat {
    Quat { x: q.x, y: q.y, z: q.z, w: q.w }
}
/// The gaze with the player's offset.
fn corrected(gaze: Vec3) -> Vec3 {
    offset_gaze(gaze, f32::from_bits(OFFSET_YAW.load(Ordering::Relaxed)), f32::from_bits(OFFSET_PITCH.load(Ordering::Relaxed)))
}
/// What the gaze is doing, from 0.2.7's snapshot.
fn state_of(s: &crate::eye_gaze::XrGazeSnapshot) -> GazeState {
    if s.sample_valid {
        GazeState::Tracking
    } else if !s.extension_enabled {
        GazeState::Unsupported
    } else if s.bound_any {
        GazeState::Waiting
    } else if s.system_supported {
        GazeState::NotPermitted
    } else {
        GazeState::NoSystem
    }
}

/// Pull: once per XR cycle, right after 0.2.7 sampled the eye gaze (cvr_xr_cycle_hands, after the actions' sync): its
/// direction in VIEW kept when the sample is tracked. 0.2.7's test gaze (dev command) counts as tracked, as it does
/// for its own foveation.
/// SCN-01g (r93): `time` is the cycle's target (hand_locate_time), the instant the game builds its frame for, and
/// `display_time` the frame's: a tracked cycle's direction is located again at the target through 0.2.7's gaze space,
/// as our own eye gaze located it before 0.2.7 (at_target).
pub fn pull(time: i64, display_time: i64) {
    let snap = crate::eye_gaze::snapshot();
    let now = now_ms();
    let state = state_of(&snap);
    set_gaze_state(state);
    let mut s = lock();
    s.samples += 1;
    let d = snap.dir;
    if snap.sample_valid && d.iter().all(|x| x.is_finite()) {
        s.tracked += 1;
        let dir = Vec3 { x: d[0], y: d[1], z: d[2] };
        let dir = at_target(dir, time, display_time);
        let mut g = shared();
        (g.gaze, g.gaze_ms, g.gaze_valid) = (dir, now, true);
        drop(g);
        if !s.first_logged {
            s.first_logged = true;
            log!("[eyegaze] first tracked sample from 0.2.7's eye gaze: dir=({:.3}, {:.3}, {:.3}) (FOV-01's readers, r90)\n", dir.x, dir.y, dir.z);
        }
    }
    if s.said != state as u8 {
        // LOG-02 (r101): the first state always (whether eye tracking is on), a change after it only with the launcher's
        // DEBUG; the once-a-minute lines below only with it
        let first = s.said == 0xff;
        s.said = state as u8;
        if first || cvr_host::log::verbose() {
            log!("[eyegaze] the readers' gaze (rings, VRS follow, scanner, HUD): {}\n", state.text().to_string_lossy());
        }
    }
    if now.wrapping_sub(s.last_report) >= 60000 {
        if s.last_report != 0 {
            cvr_host::vlog!("[eyegaze] {}: {} of {} frames tracked in the last minute\n", state.text().to_string_lossy(), s.tracked, s.samples);
            let (at, lead_n) = (AT_TARGET.load(Ordering::Relaxed), LEAD_N.load(Ordering::Relaxed));
            let lead_ms = if lead_n > 0 { LEAD_SUM_US.load(Ordering::Relaxed) as f64 / lead_n as f64 / 1000.0 } else { 0.0 };
            cvr_host::vlog!(
                "[eyegaze] the readers' gaze at the frame's target time: {} of {} tracked frames, the rest at 0.2.7's display time; the target {:+.1} ms from it on average (SCN-01g)\n",
                at,
                s.tracked,
                lead_ms
            );
        }
        (s.last_report, s.samples, s.tracked) = (now, 0, 0);
        AT_TARGET.store(0, Ordering::Relaxed);
        LEAD_SUM_US.store(0, Ordering::Relaxed);
        LEAD_N.store(0, Ordering::Relaxed);
    }
}


/// Tracked cycles whose gaze was located at the target, since the last minute's report.
static AT_TARGET: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// The target's lead over the display time (microseconds summed, signed, and how many), since the last report.
static LEAD_SUM_US: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
static LEAD_N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Whether the first gaze located at the target was logged.
static AT_TARGET_SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The direction kept for the readers: the one located at the target when there is one, else 0.2.7's sample.
pub fn choose(located: Option<[f32; 3]>, sample: Vec3) -> (Vec3, bool) {
    match located {
        Some(v) if v.iter().all(|x| x.is_finite()) => (Vec3 { x: v[0], y: v[1], z: v[2] }, true),
        _ => (sample, false),
    }
}
/// A tracked cycle's direction for the readers (the XR thread, right after 0.2.7's sample): located again at `time`.
fn at_target(sample: Vec3, time: i64, display_time: i64) -> Vec3 {
    let view = crate::frame::VIEW_SPACE.load(Ordering::Acquire);
    let (dir, located) = choose(crate::eye_gaze::locate_view_dir_at(view, time), sample);
    if located {
        AT_TARGET.fetch_add(1, Ordering::Relaxed);
        if display_time > 0 {
            LEAD_SUM_US.fetch_add((time - display_time) / 1000, Ordering::Relaxed);
            LEAD_N.fetch_add(1, Ordering::Relaxed);
        }
        if !AT_TARGET_SAID.swap(true, Ordering::Relaxed) {
            log!(
                "[eyegaze] the readers' gaze is located at the frame's target time, the instant the game builds the frame for, as before 0.2.7; 0.2.7's foveation keeps its sample (SCN-01g): {:+.1} ms from the display time\n",
                (time - display_time) as f64 / 1_000_000.0
            );
        }
    }
    dir
}
/// The session goes: the gaze and the eye images with it.
pub fn clear() {
    let mut g = shared();
    g.gaze_valid = false;
    g.eyes = [NO_EYE; 2];
}
/// PublishEyeImages: each accepted stereo frame's submitted eyes (orientation in the layer's space, FOV).
pub fn publish_eye_images(poses: &[xr::Posef; 2], fovs: &[xr::Fovf; 2]) {
    if !crate::eye_gaze::snapshot().extension_enabled {
        return;
    }
    let mut g = shared();
    for e in 0..2 {
        let fov = Fov { left: fovs[e].angle_left, right: fovs[e].angle_right, up: fovs[e].angle_up, down: fovs[e].angle_down };
        g.eyes[e] = EyeImage { orientation: quat(poses[e].orientation), fov, valid: usable_fov(fov) };
    }
}
/// Read: the gaze (with the offset) in both eyes' images, when a tracked sample is at most `max_age_ms` old.
pub fn read(max_age_ms: u64) -> Option<[Point; 2]> {
    let g = shared();
    if !g.gaze_valid || now_ms().wrapping_sub(g.gaze_ms) > max_age_ms {
        return None;
    }
    let both = project_both(corrected(g.gaze), &g.eyes);
    (both[0].valid || both[1].valid).then_some(both)
}
/// The gaze in VIEW with the offset (the scanner's), when fresh.
pub fn view_direction(max_age_ms: u64) -> Option<Vec3> {
    let g = shared();
    (g.gaze_valid && now_ms().wrapping_sub(g.gaze_ms) <= max_age_ms).then(|| corrected(g.gaze))
}
/// The gaze in VIEW without the offset (the calibration's), when fresh.
pub fn view_direction_raw(max_age_ms: u64) -> Option<Vec3> {
    let g = shared();
    (g.gaze_valid && now_ms().wrapping_sub(g.gaze_ms) <= max_age_ms).then_some(g.gaze)
}
/// 0.2.7's gaze direction (VIEW) turned by the eye-tracking offset, for 0.2.7's own eye-tracked foveation: the
/// calibration moves its centre as it moves every other reader's gaze (no offset: the direction unchanged).
pub fn with_offset(d: [f32; 3]) -> [f32; 3] {
    let v = corrected(Vec3 { x: d[0], y: d[1], z: d[2] });
    [v.x, v.y, v.z]
}
/// SetOffset: the degrees every reader's gaze is turned by.
pub fn set_offset(yaw_deg: f32, pitch_deg: f32) {
    OFFSET_YAW.store(if yaw_deg.is_finite() { yaw_deg } else { 0.0 }.to_bits(), Ordering::Relaxed);
    OFFSET_PITCH.store(if pitch_deg.is_finite() { pitch_deg } else { 0.0 }.to_bits(), Ordering::Relaxed);
}
/// ImageFov: eye `eye`'s submitted field of view, when one was published.
pub fn image_fov(eye: usize) -> Option<Fov> {
    let g = shared();
    (eye < 2 && g.eyes[eye].valid).then_some(g.eyes[eye].fov)
}
/// ProjectView: a VIEW direction in eye `eye`'s image.
pub fn project_view(eye: usize, direction: Vec3) -> Option<Point> {
    let both = project_both(direction, &shared().eyes);
    (eye < 2 && both[eye].valid).then(|| both[eye])
}
/// The gaze in VIEW with the offset, for the crates without cvr-xr (the scanner in cvr-rig): false without a tracked
/// sample at most `max_age_ms` old.
///
/// # Safety
/// `out` has room for three floats.
#[no_mangle]
pub unsafe extern "C" fn cvr_eye_gaze_view_direction(out: *mut f32, max_age_ms: u32) -> bool {
    match (view_direction(u64::from(max_age_ms)), out.is_null()) {
        (Some(d), false) => {
            *out = d.x;
            *out.add(1) = d.y;
            *out.add(2) = d.z;
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fov(deg: f32) -> Fov {
        Fov { left: -deg * DEGREES, right: deg * DEGREES, up: deg * DEGREES, down: -deg * DEGREES }
    }
    #[test]
    fn forward_lands_in_the_middle_of_a_symmetric_eye() {
        let p = project(FORWARD, IDENTITY, fov(45.0));
        assert!(p.valid && (p.u - 0.5).abs() < 1e-5 && (p.v - 0.5).abs() < 1e-5);
    }
    #[test]
    fn up_and_right_move_toward_the_top_right() {
        let d = Vec3 { x: 0.2, y: 0.2, z: -1.0 };
        let p = project(d, IDENTITY, fov(45.0));
        assert!(p.valid && p.u > 0.5 && p.v < 0.5);
    }
    #[test]
    fn behind_and_far_outside_are_not_gazes() {
        assert!(!project(Vec3 { x: 0.0, y: 0.0, z: 1.0 }, IDENTITY, fov(45.0)).valid);
        assert!(!project(Vec3 { x: 10.0, y: 0.0, z: -1.0 }, IDENTITY, fov(45.0)).valid);
    }
    #[test]
    fn canted_eyes_keep_their_cant() {
        // Each eye turned 10 degrees outward around Y; the head is midway, so forward lands off-centre in both.
        let half = 5.0 * DEGREES;
        let left = Quat { x: 0.0, y: half.sin(), z: 0.0, w: half.cos() };
        let right = Quat { x: 0.0, y: -half.sin(), z: 0.0, w: half.cos() };
        let eyes = [EyeImage { orientation: left, fov: fov(45.0), valid: true }, EyeImage { orientation: right, fov: fov(45.0), valid: true }];
        let p = project_both(FORWARD, &eyes);
        assert!(p[0].valid && p[1].valid && p[0].u > 0.5 && p[1].u < 0.5);
    }
    #[test]
    fn origin_centres_and_clamps() {
        assert_eq!(origin(1000, 200, 0.5), 400);
        assert_eq!(origin(1000, 200, 0.0), 0);
        assert_eq!(origin(1000, 200, 1.0), 800);
        assert_eq!(origin(100, 200, 0.5), 0);
    }
    #[test]
    fn the_follower_holds_then_returns() {
        let mut f = Follower::NEW;
        let p = Point { u: 0.8, v: 0.2, valid: true };
        assert_eq!(f.update(p, 0.5, 0.5, 1000, 11.0, &FOLLOW), (p, true));
        let (held, following) = f.update(NO_POINT, 0.5, 0.5, 1300, 11.0, &FOLLOW);
        assert!(following && held.u == 0.8);
        let (mid, following) = f.update(NO_POINT, 0.5, 0.5, 1475, 11.0, &FOLLOW);
        assert!(!following && mid.u < 0.8 && mid.u > 0.5);
        let (back, following) = f.update(NO_POINT, 0.5, 0.5, 1600, 11.0, &FOLLOW);
        assert!(!following && back.u == 0.5);
    }
    #[test]
    fn the_offset_turns_the_ray() {
        let d = offset_gaze(FORWARD, 10.0, -5.0);
        assert!(((d.x / -d.z).atan() / DEGREES - 10.0).abs() < 1e-3);
        assert!(((d.y / -d.z).atan() / DEGREES + 5.0).abs() < 1e-3);
        assert_eq!(offset_gaze(FORWARD, 0.0, 0.0), FORWARD);
    }
    #[test]
    fn calibration_takes_the_mean_and_refuses_spread_and_losses() {
        let mut c = Calibration::NEW;
        let off = offset_gaze(FORWARD, 2.0, -3.0);
        for _ in 0..100 {
            c.sample(true, off);
        }
        let r = c.finish();
        assert_eq!(r.outcome, Outcome::Calibrated);
        assert!((r.yaw_deg + 2.0).abs() < 1e-3 && (r.pitch_deg - 3.0).abs() < 1e-3);
        let mut lost = Calibration::NEW;
        for i in 0..100 {
            lost.sample(i % 2 == 0, off);
        }
        assert_eq!(lost.finish().outcome, Outcome::TooFewTracked);
        let mut wide = Calibration::NEW;
        for i in 0..100 {
            wide.sample(true, offset_gaze(FORWARD, if i % 2 == 0 { 6.0 } else { -6.0 }, 0.0));
        }
        assert_eq!(wide.finish().outcome, Outcome::TooMuchSpread);
    }
    #[test]
    fn calibration_waits_for_the_overlay_and_times_out() {
        let mut c = Calibration::NEW;
        c.start(0);
        assert_eq!(c.step(1000, true, true, true, FORWARD).outcome, Outcome::None);
        assert_eq!(c.step(16000, true, true, true, FORWARD).outcome, Outcome::TimedOut);
        c.start(0);
        assert_eq!(c.step(10, false, false, true, FORWARD).outcome, Outcome::NotActive);
    }
    #[test]
    fn percent_offsets_become_degrees() {
        let (yaw, pitch) = percent_to_degrees(0.0, 0.0, fov(45.0));
        assert!(yaw.abs() < 1e-4 && pitch.abs() < 1e-4);
        let (yaw, pitch) = percent_to_degrees(10.0, 10.0, fov(45.0));
        assert!(yaw > 0.0 && pitch < 0.0);
    }
    #[test]
    fn the_target_time_gaze_wins_and_the_sample_stays_without_it() {
        // SCN-01g: located at the target -> that direction; none (or not finite) -> 0.2.7's sample unchanged.
        let sample = Vec3 { x: 0.1, y: -0.2, z: -0.97 };
        assert_eq!(choose(Some([0.0, 0.0, -1.0]), sample), (FORWARD, true));
        assert_eq!(choose(None, sample), (sample, false));
        assert_eq!(choose(Some([f32::NAN, 0.0, -1.0]), sample), (sample, false));
        // No extension, space or view in a test build: nothing is located, so the readers keep 0.2.7's sample.
        assert_eq!(crate::eye_gaze::locate_view_dir_at(0, 1), None);
        assert_eq!(at_target(sample, 2_000, 1_000), sample);
    }
}
