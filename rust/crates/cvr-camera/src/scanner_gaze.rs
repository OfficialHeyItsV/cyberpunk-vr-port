//! SCN-01: THE SCANNER FOLLOWS THE EYES, AND THE RIGHT TRIGGER HOLDS ITS TARGET (formerly include/Camera/ScannerGaze.hpp
//! and the shared state of src/Camera/ScannerGaze.cpp, branch scanner-target-switch). While the game's scanner is open
//! and the headset tracks the eyes, the native head-gaze ray the game picks its scan target with is turned toward where
//! the eyes look, so a target off the centre of the view is scanned without turning the head; without a tracked gaze,
//! or with the scanner closed, the ray is the head's as before. Held, the right trigger keeps the ray on the object that
//! was being scanned when the hold began. cvr-rig's weapon_aim.rs (the targeting update) applies both; cvr-ffi's
//! mechanics/scanner_gaze.rs feeds the scanned object's position and outlines the held object.
//!
//! Pure: the callers pass the time (GetTickCount64 milliseconds).
use std::sync::Mutex;

#[path = "scanner_selection.rs"]
pub mod selection;

/// Along the camera's right and up, per unit forward.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GazeTangents {
    pub x: f32,
    pub y: f32,
}

/// kScannerGazeMaxTangent, tan(35 deg): the eyes rarely aim further from the head's forward than this, and past it the
/// runtime's gaze is the least accurate. Further looks are held at the edge rather than dropped.
pub const MAX_TANGENT: f32 = 0.70;

/// ViewGazeTangents: a VIEW-space gaze direction (OpenXR: +x right, +y up, -z forward) as tangents; None for a gaze that
/// does not look forward at all (a broken sample).
pub fn view_gaze_tangents(v: [f32; 3], max_tangent: f32) -> Option<GazeTangents> {
    if v.iter().any(|c| !c.is_finite()) || !(max_tangent > 0.0) {
        return None;
    }
    let forward = -v[2];
    if forward < 0.2 {
        return None;
    }
    Some(GazeTangents { x: (v[0] / forward).clamp(-max_tangent, max_tangent), y: (v[1] / forward).clamp(-max_tangent, max_tangent) })
}

/// The one-euro filter (Casiez et al. 2012), per axis: a low-pass whose cutoff rises with speed -- steady while the eyes
/// rest on something (tracker jitter is smoothed hard), almost no lag while they move (a look follows at once).
#[derive(Clone, Copy, Debug)]
struct OneEuro {
    x: f32,
    dx: f32,
    has: bool,
}
impl OneEuro {
    const NEW: OneEuro = OneEuro { x: 0.0, dx: 0.0, has: false };
    fn alpha(cutoff_hz: f32, dt_seconds: f32) -> f32 {
        let tau = 1.0 / (core::f32::consts::TAU * cutoff_hz);
        1.0 / (1.0 + tau / dt_seconds)
    }
    fn step(&mut self, value: f32, dt_seconds: f32, min_cutoff_hz: f32, beta: f32) -> f32 {
        if !self.has || !(dt_seconds > 0.0) {
            *self = OneEuro { x: value, dx: 0.0, has: true };
            return value;
        }
        let speed = (value - self.x) / dt_seconds;
        // the derivative's own cutoff, 1 Hz
        self.dx += Self::alpha(1.0, dt_seconds) * (speed - self.dx);
        self.x += Self::alpha(min_cutoff_hz + beta * self.dx.abs(), dt_seconds) * (value - self.x);
        self.x
    }
}

/// ScannerGazeAim: smooths the ray toward the gaze (the eyes jitter; the scan target should not flicker between two
/// neighbours) with the one-euro filter, keeps it through a blink, and gives the head back after a longer loss or when
/// the scanner closes. smoothing (xr_scanner_gaze_smoothing, 0..100): 0 the most responsive, 100 the steadiest.
#[derive(Clone, Copy, Debug)]
pub struct ScannerGazeAim {
    fx: OneEuro,
    fy: OneEuro,
    x: f32,
    y: f32,
    last_sample: u64,
    last_step: u64,
    has: bool,
}
impl ScannerGazeAim {
    /// A blink.
    pub const HOLD_MS: u64 = 225;
    /// Cutoff Hz added per tangent/second of eye speed.
    pub const BETA: f32 = 6.0;
    pub const NEW: ScannerGazeAim = ScannerGazeAim { fx: OneEuro::NEW, fy: OneEuro::NEW, x: 0.0, y: 0.0, last_sample: 0, last_step: 0, has: false };
    /// The resting cutoff: 8 Hz at smoothing 0, 2 Hz at 50, 0.5 Hz at 100.
    pub fn min_cutoff_hz(smoothing: i32) -> f32 {
        8.0 * 0.0625f32.powf(smoothing.clamp(0, 100) as f32 / 100.0)
    }
    /// The tangents to aim along; None means "the head's own ray".
    pub fn step(&mut self, scanning: bool, gaze: Option<GazeTangents>, now: u64, smoothing: i32) -> Option<GazeTangents> {
        if !scanning {
            self.has = false;
            self.last_step = now;
            return None;
        }
        let gap = self.last_step == 0 || now < self.last_step || now - self.last_step > 250;
        if let Some(g) = gaze {
            if !self.has || gap {
                self.fx = OneEuro::NEW;
                self.fy = OneEuro::NEW;
            }
            // A second step in the same millisecond (the clock's granularity, or a second targeting state in the
            // frame) keeps the filter's value: a zero time step would restart the filter on the raw sample.
            if !(self.has && !gap && now == self.last_step) {
                let dt = if self.has && !gap { (now - self.last_step) as f32 / 1000.0 } else { 0.0 };
                let cutoff = Self::min_cutoff_hz(smoothing);
                self.x = self.fx.step(g.x, dt, cutoff, Self::BETA);
                self.y = self.fy.step(g.y, dt, cutoff, Self::BETA);
            }
            self.has = true;
            self.last_sample = now;
        }
        self.last_step = now;
        if !self.has || now < self.last_sample || now - self.last_sample > Self::HOLD_MS {
            self.has = false;
            return None;
        }
        Some(GazeTangents { x: self.x, y: self.y })
    }
}

/// Camera/TakeoverTargeting.hpp CameraFrame: the camera frame the native ray is built in (world space), read from the
/// targeting state by the targeting update.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraFrame {
    pub origin: [f32; 3],
    pub forward: [f32; 3],
    pub right: [f32; 3],
    pub up: [f32; 3],
}
impl CameraFrame {
    /// The camera's ray turned by tangents: forward + x right + y up (not normalised).
    pub fn ray(&self, t: GazeTangents) -> [f32; 3] {
        let (f, r, u) = (self.forward, self.right, self.up);
        [f[0] + t.x * r[0] + t.y * u[0], f[1] + t.x * r[1] + t.y * u[1], f[2] + t.x * r[2] + t.y * u[2]]
    }
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// ScannerTargetLock: THE RIGHT TRIGGER HOLDS THE SCAN. While the scanner is open and the right trigger is held, the ray
/// stays on the object that was being scanned when the hold began, wherever the head and eyes then go -- also behind
/// the head and out of view -- so the quickhack list and the other panels can be read without the target being
/// dropped. The ray is pinned to a point fixed ON the object: where the ray crossed it, at the object's distance, as the
/// hold began; it follows the object if it moves. Only letting go of the trigger, the scanner closing or the object
/// going (dead, despawned: the feed stops reporting it) ends the hold, and a hold that lost its object takes no other.
#[derive(Clone, Copy, Debug)]
pub struct ScannerTargetLock {
    offset: [f32; 3],
    locked: bool,
    /// This hold lost its object: it does not take another before release.
    spent: bool,
    /// SCN-01f: the point the feed last gave while held, and since when it has given none (0: it gives one).
    last: [f32; 3],
    lost_since: u64,
    /// SCN-01d: the D-pad pick's generation last seen; a new one restarts the hold on the picked object.
    generation: u32,
}
impl ScannerTargetLock {
    pub const NEW: ScannerTargetLock =
        ScannerTargetLock { offset: [0.0; 3], locked: false, spent: false, last: [0.0; 3], lost_since: 0, generation: 0 };
    /// SCN-01f: how long a hold keeps aiming at the last point the feed gave before it counts the object as gone.
    pub const LOST_GRACE_MS: u64 = 200;
    pub fn locked(&self) -> bool {
        self.locked
    }
    /// The hold lost its object (it takes no other before the trigger lets go).
    pub fn spent(&self) -> bool {
        self.spent
    }
    /// feed: the scanned (or held, or picked) object's point this frame, None without one, and whether to aim at the
    /// point itself; held: the right trigger holds; current: the tangents the ray had this frame before the lock; now:
    /// GetTickCount64 milliseconds. The unit world direction from the camera to the held point.
    ///
    /// SCN-01d: a D-pad pick (feed.pinned) holds the ray like the trigger, on the picked object's aim point itself; a
    /// new pick (a new feed.generation) starts the hold again on it, also under a held trigger.
    pub fn step(&mut self, scanning: bool, held: bool, feed: TargetFeed, frame: &CameraFrame, current: GazeTangents, now: u64) -> Option<[f32; 3]> {
        let restart = feed.pinned && feed.generation != self.generation;
        self.generation = feed.generation;
        let held = held || feed.pinned;
        if restart {
            self.locked = false;
            self.spent = false;
            self.lost_since = 0;
        }
        if !scanning || !held {
            self.locked = false;
            self.spent = false;
            self.lost_since = 0;
            return None;
        }
        if self.spent {
            return None;
        }
        let origin = frame.origin;
        let usable = feed.position.filter(|t| t.iter().chain(origin.iter()).all(|v| v.is_finite()));
        let target = match usable {
            Some(t) => {
                self.lost_since = 0;
                self.last = t;
                t
            }
            // nothing scanned yet: no hold (it starts once something is)
            None if !self.locked => return None,
            None => {
                if self.lost_since == 0 {
                    self.lost_since = now.max(1);
                }
                if now.saturating_sub(self.lost_since) > Self::LOST_GRACE_MS || !origin.iter().all(|v| v.is_finite()) {
                    self.spent = true;
                    self.locked = false;
                    self.lost_since = 0;
                    return None;
                }
                self.last
            }
        };
        if !self.locked {
            let dir = frame.ray(current);
            let n = dot(dir, dir).sqrt();
            let to = [target[0] - origin[0], target[1] - origin[1], target[2] - origin[2]];
            let distance = dot(to, to).sqrt();
            if !(n > 0.0) || !(distance > 0.1) {
                return None;
            }
            for i in 0..3 {
                self.offset[i] = if feed.pinned { 0.0 } else { origin[i] + dir[i] / n * distance - target[i] };
            }
            self.locked = true;
        }
        if feed.recentre {
            self.offset = [0.0; 3];
        }
        let d = [target[0] + self.offset[0] - origin[0], target[1] + self.offset[1] - origin[1], target[2] + self.offset[2] - origin[2]];
        let length = dot(d, d).sqrt();
        if !(length > 0.05) {
            return None; // standing in the held point: keep the hold, leave the ray this frame
        }
        Some([d[0] / length, d[1] / length, d[2] / length])
    }
}

/// THE RIGHT TRIGGER ALSO TAGS (0.2.5.9's README: with the scanner open the right trigger tags the target; cvr-rig
/// xinput.rs, untouched). A pull still tags at once; the same pull holds the scan from the press, as the old hold did,
/// so the tag lands on the object scanned at the press; but the hold shows (the outline) only once the trigger has
/// stayed down KEEP_AFTER_MS, so a tag's quick pull is a tag alone. The old hold's hysteresis: down past 0.5, held
/// above 0.3.
#[derive(Clone, Copy, Debug)]
pub struct TriggerHold {
    down: bool,
    since: u64,
}
impl TriggerHold {
    pub const KEEP_AFTER_MS: u64 = 300;
    pub const NEW: TriggerHold = TriggerHold { down: false, since: 0 };
    /// (held, kept): held from the press, kept once held KEEP_AFTER_MS.
    pub fn step(&mut self, enabled: bool, trigger: f32, now: u64) -> (bool, bool) {
        let down = enabled && if self.down { trigger > 0.3 } else { trigger > 0.5 };
        if down && !self.down {
            self.since = now;
        }
        self.down = down;
        (down, down && now.saturating_sub(self.since) >= Self::KEEP_AFTER_MS)
    }
}

/// What the targeting holds, for the feed (ScannerHoldState): nothing; the trigger holds the ray (a tag's pull so far);
/// held past TriggerHold::KEEP_AFTER_MS (the held object is outlined); SCN-01d: a D-pad pick holds the ray, the
/// trigger not keeping it (the picked object carries the outline's line alone).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    None,
    Pinned,
    Kept,
    Picked,
}
impl Hold {
    /// The targeting's state: locked or not, the trigger kept (held past KEEP_AFTER_MS), a pick pinning the ray.
    pub fn of(locked: bool, kept: bool, picked: bool) -> Hold {
        match (locked, kept, picked) {
            (false, _, _) => Hold::None,
            (true, true, _) => Hold::Kept,
            (true, false, true) => Hold::Picked,
            (true, false, false) => Hold::Pinned,
        }
    }
}

/// What the feed (cvr-ffi mechanics/scanner_gaze.rs) says about the target each game frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TargetFeed {
    /// The scanned (or held) object's aim point, None without one (none scanned, or the held one gone).
    pub position: Option<[f32; 3]>,
    /// SCN-01f: the game's own scan has drifted off the held object for a while: the hold aims at the object's aim
    /// point itself rather than where the ray crossed it at the press, so the game's targeting finds it again.
    pub recentre: bool,
    /// SCN-01d: the point is a D-pad pick's: the ray holds it without the trigger, aimed at the point itself.
    pub pinned: bool,
    /// SCN-01d: changes with each pick, so a new pick replaces the held object.
    pub generation: u32,
}

struct Shared {
    target: [f32; 3],
    target_valid: bool,
    target_ms: u64,
    recentre: bool,
    pinned: bool,
    generation: u32,
    hold: Hold,
    hold_ms: u64,
    /// SCN-01d: the ray before any pick or hold (the eyes', or the head's), a unit world direction.
    base: [f32; 3],
    base_ms: u64,
    /// SCN-01e: UI_QuickSlotsData.quickhackPanelOpen as the feed read it (None: it could not tell).
    panel: Option<bool>,
    panel_ms: u64,
}
static SHARED: Mutex<Shared> = Mutex::new(Shared {
    target: [0.0; 3],
    target_valid: false,
    target_ms: 0,
    recentre: false,
    pinned: false,
    generation: 0,
    hold: Hold::None,
    hold_ms: 0,
    base: [0.0; 3],
    base_ms: 0,
    panel: None,
    panel_ms: 0,
});
fn shared() -> std::sync::MutexGuard<'static, Shared> {
    SHARED.lock().unwrap_or_else(|p| p.into_inner())
}
/// A published value counts this long.
pub const FRESH_MS: u64 = 250;
/// SCN-01f: a stamp newer than `now` counts too. The writer is another thread (the feed is the game's tick, the hold
/// the targeting update), and it may stamp a clock tick later after the reader took its time and before it locked: the
/// old C++ read the clock under the mutex, the Rust port takes `now` first. Reading that as stale spent the trigger's
/// hold on a frame (the ray back on the eyes) or made the feed drop and re-take it.
fn fresh(at: u64, now: u64) -> bool {
    at != 0 && now.saturating_sub(at) <= FRESH_MS
}
/// PublishScannerTarget: the scanned (or held) object's world position from the feed, each frame; None without one.
pub fn publish_target(position: Option<[f32; 3]>, now: u64) {
    publish_feed(TargetFeed { position, ..TargetFeed::default() }, now);
}
/// The feed's whole word for this frame (publish_target plus SCN-01f's recentre).
pub fn publish_feed(feed: TargetFeed, now: u64) {
    let mut s = shared();
    s.target_valid = feed.position.is_some();
    if let Some(p) = feed.position {
        s.target = p;
    }
    s.recentre = feed.recentre;
    s.pinned = feed.pinned && feed.position.is_some();
    s.generation = feed.generation;
    s.target_ms = now;
}
/// What the feed last said, while it is fresh (else nothing; the pick's generation is kept either way).
pub fn feed(now: u64) -> TargetFeed {
    let s = shared();
    if !fresh(s.target_ms, now) {
        return TargetFeed { generation: s.generation, ..TargetFeed::default() };
    }
    TargetFeed { position: s.target_valid.then_some(s.target), recentre: s.recentre, pinned: s.pinned, generation: s.generation }
}
/// ScannerTarget: the position while it is fresh.
pub fn target(now: u64) -> Option<[f32; 3]> {
    feed(now).position
}
/// PublishScannerHoldState: from the targeting update, each frame it runs.
pub fn publish_hold(hold: Hold, now: u64) {
    let mut s = shared();
    s.hold = hold;
    s.hold_ms = now;
}
/// ScannerHoldState: Hold::None once the targeting has not published lately.
pub fn hold(now: u64) -> Hold {
    let s = shared();
    if fresh(s.hold_ms, now) {
        s.hold
    } else {
        Hold::None
    }
}

// ---- SCN-01d: D-PAD LEFT / RIGHT PICK THE NEXT TARGET WHILE SCANNING (formerly ScannerGaze.hpp's QueueScannerSwitch,
// TakeScannerSwitch, PublishScannerBaseRay and ScannerBaseRay, and scanner_gaze.lua's pick; branch
// scanner-target-switch). cvr-rig xinput.rs takes the presses from the game while the scanner is open and queues them
// here; the feed (cvr-ffi mechanics/scanner_gaze.rs) takes them each game frame and picks the next object on that side:
// what the targeting system knows within PICK_RANGE -- people alive, devices, vehicles -- in front and in line of sight,
// the nearest on that side of the current target (or of the gaze, when nothing is scanned) by horizontal angle with
// height counting half. A pick holds the ray on its aim point until the eyes move PICK_RELEASE_DEG away from where they
// were at the press; under a held trigger the pick moves the hold itself.
use core::sync::atomic::{AtomicI32, Ordering as AtomicOrdering};

/// Metres.
pub const PICK_RANGE: f32 = 40.0;
/// How far to the side (horizontally) a candidate may be, and how far up or down.
pub const PICK_MAX_SIDE_DEG: f32 = 75.0;
pub const PICK_MAX_VERTICAL_DEG: f32 = 45.0;
/// A candidate must be at least this far to that side (one in line with the reference is not "to the left").
pub const PICK_MIN_SIDE_DEG: f32 = 1.0;
/// The gaze moving this far from where it was at the press gives the scan back to the eyes.
pub const PICK_RELEASE_DEG: f32 = 9.0;
/// A fresh pick is kept this long before the targeting's first state for it arrives.
pub const PICK_FRESH_MS: u64 = 300;
/// The most presses queued (a burst while the feed is not running is not replayed in full).
const MAX_QUEUED: i32 = 4;

static SWITCHES: AtomicI32 = AtomicI32::new(0);
/// QueueScannerSwitch: a D-pad press taken while scanning; -1 left, +1 right.
pub fn queue_switch(direction: i32) {
    let step = if direction < 0 { -1 } else { 1 };
    let mut n = SWITCHES.load(AtomicOrdering::Acquire);
    loop {
        let next = (n + step).clamp(-MAX_QUEUED, MAX_QUEUED);
        match SWITCHES.compare_exchange_weak(n, next, AtomicOrdering::AcqRel, AtomicOrdering::Acquire) {
            Ok(_) => return,
            Err(now) => n = now,
        }
    }
}
/// TakeScannerSwitch: the net presses since the last take (left negative).
pub fn take_switches() -> i32 {
    SWITCHES.swap(0, AtomicOrdering::AcqRel)
}
/// PublishScannerBaseRay: the ray the eyes (or the head) give before any pick or hold, a world direction, from the
/// targeting update each frame the scanner is open.
pub fn publish_base_ray(direction: [f32; 3], now: u64) {
    let n = dot(direction, direction).sqrt();
    if !(n > 0.5) || !n.is_finite() {
        return;
    }
    let mut s = shared();
    s.base = [direction[0] / n, direction[1] / n, direction[2] / n];
    s.base_ms = now;
}
/// ScannerBaseRay: None when not published lately.
pub fn base_ray(now: u64) -> Option<[f32; 3]> {
    let s = shared();
    fresh(s.base_ms, now).then_some(s.base)
}
/// SCN-01e: the quickhack panel's state as the feed read it this frame (None: it could not tell).
pub fn publish_quickhack_panel(open: Option<bool>, now: u64) {
    let mut s = shared();
    s.panel = open;
    s.panel_ms = now;
}
/// None when unread or not read lately (the scanner closed, the feed not running).
pub fn quickhack_panel(now: u64) -> Option<bool> {
    let s = shared();
    if fresh(s.panel_ms, now) {
        s.panel
    } else {
        None
    }
}
/// XInput's D-pad bits.
pub const DPAD_UP: u16 = 0x0001;
pub const DPAD_DOWN: u16 = 0x0002;
pub const DPAD_LEFT: u16 = 0x0004;
pub const DPAD_RIGHT: u16 = 0x0008;
/// What the scanner does with the D-pad on one poll (cvr-rig xinput.rs): the bits taken from the game, and the presses
/// to queue as picks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DpadTake {
    pub taken: u16,
    /// A fresh press of D-pad left / right (a pick to queue).
    pub left: bool,
    pub right: bool,
}
/// take: scanning on foot in play (the caller's exclusions); panel: quickhack_panel(); buttons: the pad's buttons this
/// poll; was: the sides taken on the last poll (kept by the caller). SCN-01d: left / right are always taken while
/// scanning, a fresh press of either a pick. SCN-01e: up / down too, unless the quickhack list is up (or its state is
/// unknown), where they page it.
pub fn dpad_take(take: bool, panel: Option<bool>, buttons: u16, was: &mut u16) -> DpadTake {
    let sides = if take { buttons & (DPAD_LEFT | DPAD_RIGHT) } else { 0 };
    let pressed = sides & !*was;
    *was = sides;
    let taken = match (take, panel) {
        (false, _) => 0,
        (true, Some(false)) => DPAD_LEFT | DPAD_RIGHT | DPAD_UP | DPAD_DOWN,
        (true, _) => DPAD_LEFT | DPAD_RIGHT,
    };
    DpadTake { taken, left: pressed & DPAD_LEFT != 0, right: pressed & DPAD_RIGHT != 0 }
}
/// The angle between two unit directions, in degrees.
pub fn degrees_between(a: [f32; 3], b: [f32; 3]) -> f32 {
    dot(a, b).clamp(-1.0, 1.0).acos().to_degrees()
}
/// sideAngles: the signed horizontal angle from a to b, positive to the LEFT (the game's world: X right, Y forward, Z
/// up), and the difference of their elevations; degrees.
pub fn side_angles(a: [f32; 3], b: [f32; 3]) -> (f32, f32) {
    let h = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]).to_degrees();
    let v = b[2].clamp(-1.0, 1.0).asin().to_degrees() - a[2].clamp(-1.0, 1.0).asin().to_degrees();
    (h, v)
}
/// The pick's order: the indices of the candidates (unit directions from the camera) on the `direction` side (-1 left,
/// +1 right) of the reference direction, nearest first by horizontal angle with height counting half. The caller takes
/// the first one in line of sight.
pub fn rank_side(reference: [f32; 3], candidates: &[[f32; 3]], direction: i32) -> Vec<usize> {
    let toward = if direction < 0 { 1.0 } else { -1.0 }; // left is a positive horizontal angle
    let mut scored: Vec<(f32, usize)> = candidates
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            if !c.iter().chain(reference.iter()).all(|v| v.is_finite()) {
                return None;
            }
            let (h, v) = side_angles(reference, *c);
            let side = toward * h;
            (side > PICK_MIN_SIDE_DEG && side < PICK_MAX_SIDE_DEG && v.abs() < PICK_MAX_VERTICAL_DEG).then_some((side + 0.5 * v.abs(), i))
        })
        .collect();
    scored.sort_by(|a, b| a.0.total_cmp(&b.0));
    scored.into_iter().map(|(_, i)| i).collect()
}

// ---- SCN-01c: THE PORT'S OWN SCANNER CIRCLE AT THE TARGET AND ITS DEPTH (formerly include/Camera/ScannerGaze.hpp's
// ReticleFollow, DirectionTangents and ReticleInkOffset, include/Runtimes/ScannerReticle.hpp, and the circle's part of
// src/Camera/ScannerGaze.cpp: LockedReticle, ScannerReticle, ScannerReticleAim, the canvas and the extent; branch
// scanner-target-switch) ----
//
// THE PORT SHOWS THE SCANNER CIRCLE ITSELF (xr_scanner_own_reticle, default on). The game draws its scanner -- frame,
// progress ring, the lot -- into the scanner window's texture, which the HUD shows head-locked (cvr-xr hud_quad.rs, the
// Surveillance channel). Moving the circle inside that flat window put it on the target in the maths but not in the
// headset: one flat picture for both eyes cannot sit on something at a real depth. So the game's pieces stay at home,
// the middle of the texture, and the HUD quad cuts that square out (crop_for), blanks it in the window, and shows the
// cut-out as its own quad in the world AT the target -- along the circle's ray, at the target's distance, its plane
// parallel to the window's and its size scaled with the depth so it covers the same angle it covered in the window
// (place). Both eyes then see it on the target, at the target's depth. The pixels are the game's own, so it looks the
// same and the scan progress still animates. With the key off the game's circle moves inside the window, as before
// (reticle_ink_offset, applied to the pieces by cvr-ffi mechanics/scanner_hud.rs).
use cvr_body::xr::{rotate_vector, Quat, Vec3};

/// ReticleFollow: the circle eased toward where it goes -- on the selected object, or the gaze -- fast enough to stay on
/// a moving target (EASE_MS), slow enough that a switch between the two, or to another object, glides
/// (SWITCH_EASE_MS); kept through a blink, gone after a longer loss.
#[derive(Clone, Copy, Debug)]
pub struct ReticleFollow {
    x: f32,
    y: f32,
    last_sample: u64,
    last_step: u64,
    has: bool,
}
impl ReticleFollow {
    pub const EASE_MS: f32 = 12.0;
    pub const SWITCH_EASE_MS: f32 = 70.0;
    pub const HOLD_MS: u64 = 300;
    pub const NEW: ReticleFollow = ReticleFollow { x: 0.0, y: 0.0, last_sample: 0, last_step: 0, has: false };
    /// want: where the circle goes this frame (None: nowhere). Where it is; None once nothing was wanted for HOLD_MS.
    pub fn step(&mut self, want: Option<GazeTangents>, now: u64, ease_ms: f32) -> Option<GazeTangents> {
        let gap = self.last_step == 0 || now < self.last_step || now - self.last_step > 250;
        if let Some(w) = want {
            if !self.has || gap {
                (self.x, self.y) = (w.x, w.y);
            } else {
                let a = 1.0 - (-((now - self.last_step) as f32) / ease_ms.max(1.0)).exp();
                self.x += (w.x - self.x) * a;
                self.y += (w.y - self.y) * a;
            }
            self.has = true;
            self.last_sample = now;
        }
        self.last_step = now;
        if !self.has || now < self.last_sample || now - self.last_sample > Self::HOLD_MS {
            self.has = false;
            return None;
        }
        Some(GazeTangents { x: self.x, y: self.y })
    }
    pub fn reset(&mut self) {
        self.has = false;
    }
}

/// DirectionTangents: a unit world direction as tangents in a camera frame; None for one not ahead (at most 0.2 along
/// forward) or past max_tangent on either axis.
pub fn direction_tangents(d: [f32; 3], frame: &CameraFrame, max_tangent: f32) -> Option<GazeTangents> {
    let along = dot(d, frame.forward);
    if !(along > 0.2) {
        return None;
    }
    let (x, y) = (dot(d, frame.right) / along, dot(d, frame.up) / along);
    (x.is_finite() && y.is_finite() && x.abs() <= max_tangent && y.abs() <= max_tangent).then_some(GazeTangents { x, y })
}

/// ReticleInkOffset: where the game's circle goes in the scanner root's design units (x right, y down) for a ray given
/// as tangents. The window shows texture_height canvas rows over hud_fov_deg vertically, centred at the view's vertical
/// centre (centre_y), and design_scale canvas pixels make a design unit. Zero for anything unusable.
pub fn reticle_ink_offset(ray: GazeTangents, centre_y: f32, hud_fov_deg: f32, texture_height: f32, design_scale: f32) -> GazeTangents {
    if !ray.x.is_finite() || !ray.y.is_finite() || !centre_y.is_finite() || !(hud_fov_deg > 1.0) || !(texture_height > 1.0) || !(design_scale > 0.01) {
        return GazeTangents::default();
    }
    let tan_half = (hud_fov_deg * 0.5 * 0.017_453_292).tan();
    let per_tangent = texture_height / (2.0 * tan_half * design_scale);
    GazeTangents { x: ray.x * per_tangent, y: -(ray.y - centre_y) * per_tangent }
}

/// IDLE ("off-target: follow gaze"), THE CIRCLE IS WHERE THE EYES ARE: only an object held (right trigger) keeps it on
/// the object; otherwise it is the gaze itself. The eyes' own reach, not the scan ray's 35 degrees (MAX_TANGENT).
pub const CIRCLE_GAZE_MAX_TANGENT: f32 = 1.5;
/// The depth the idle circle takes: the selected object's while the gaze is on it (within this angle), else the last.
pub const NEAR_TARGET_DEG: f32 = 4.0;
pub fn gaze_on_target(gaze: GazeTangents, target: GazeTangents, max_deg: f32) -> bool {
    if !gaze.x.is_finite() || !gaze.y.is_finite() || !target.x.is_finite() || !target.y.is_finite() {
        return false;
    }
    let (dx, dy) = (gaze.x.atan() - target.x.atan(), gaze.y.atan() - target.y.atan());
    (dx * dx + dy * dy).sqrt() <= max_deg * 0.017_453_292
}
/// Locked on, the circle moves with its target exactly; onto a different one it glides over 70 ms. A jump of the aim
/// point by more than this (tangent units, ~3 deg) is a different target.
pub const TARGET_CHANGE_TANGENT: f32 = 0.05;
/// The distance with nothing selected yet, and the nearest and farthest the circle is put (metres).
pub const DEFAULT_DISTANCE: f32 = 3.0;
pub const MIN_DISTANCE: f32 = 0.3;
pub const MAX_DISTANCE: f32 = 200.0;

/// The square cut out of the scanner's canvas, in canvas pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Crop {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}
/// CropFor: the square cut out of a canvas_w x canvas_h scanner canvas: centred on its middle (where the game draws the
/// circle at home), half_design design units each way (the circle's measured extent) at design_scale canvas pixels per
/// unit, times size (the player's slider, 0.5..2). Even sides, inside the canvas, at least 16 px.
pub fn crop_for(canvas_w: u32, canvas_h: u32, half_design: f32, design_scale: f32, size: f32) -> Option<Crop> {
    if canvas_w < 16 || canvas_h < 16 || !(half_design > 0.0) || !(design_scale > 0.0) || !(size > 0.0)
        || !half_design.is_finite() || !design_scale.is_finite() || !size.is_finite()
    {
        return None;
    }
    let half = half_design * design_scale * size.clamp(0.5, 2.0);
    let side = (half.round() as u32).saturating_mul(2).clamp(16, canvas_w.min(canvas_h) & !1);
    Some(Crop { x: (canvas_w - side) / 2, y: (canvas_h - side) / 2, width: side, height: side })
}

/// TargetLock: THE CIRCLE LOCKS ON, OR IS NOT THERE (xr_scanner_reticle_idle 0, the default; following the raw gaze
/// shook). It shows while a target is selected and in view -- the object the scan has, so what is scanned and where the
/// circle is always agree -- sitting exactly on its aim point, and goes once there has been none for RELEASE_MS, so a
/// blink or a saccade does not drop it. Counts what the log reports: locks, their time, flickers (a lock gone within
/// FLICKER_MS).
#[derive(Clone, Copy, Debug)]
pub struct TargetLock {
    shown: bool,
    acquired_at: u64,
    lost_since: u64,
    pub acquisitions: u64,
    pub flickers: u64,
    pub locked_ms: u64,
    pub releases: u64,
}
impl TargetLock {
    pub const RELEASE_MS: u64 = 150;
    pub const FLICKER_MS: u64 = 300;
    pub const NEW: TargetLock = TargetLock { shown: false, acquired_at: 0, lost_since: 0, acquisitions: 0, flickers: 0, locked_ms: 0, releases: 0 };
    pub fn shown(&self) -> bool {
        self.shown
    }
    /// seen: a target in view this frame. True while the circle shows (on the target, or held where it last was).
    pub fn step(&mut self, seen: bool, now: u64) -> bool {
        if seen {
            self.lost_since = 0;
            if !self.shown {
                self.shown = true;
                self.acquired_at = now;
                self.acquisitions += 1;
            }
            return true;
        }
        if !self.shown {
            return false;
        }
        if self.lost_since == 0 {
            self.lost_since = now;
        }
        if now >= self.lost_since && now - self.lost_since >= Self::RELEASE_MS {
            self.shown = false;
            self.lost_since = 0;
            let held = now.saturating_sub(self.acquired_at);
            self.locked_ms += held;
            self.releases += 1;
            if held < Self::FLICKER_MS {
                self.flickers += 1;
            }
        }
        self.shown
    }
    pub fn reset(&mut self) {
        self.shown = false;
        self.lost_since = 0;
    }
}

/// DistanceFollow: the circle's distance -- the selected object's when there is one, else the last one -- eased in log
/// space (2 m to 20 m feels like 20 m to 200 m) over the time the circle takes to move onto it.
#[derive(Clone, Copy, Debug)]
pub struct DistanceFollow {
    value: f32,
    last: u64,
    has: bool,
}
impl DistanceFollow {
    pub const NEW: DistanceFollow = DistanceFollow { value: DEFAULT_DISTANCE, last: 0, has: false };
    /// object: the selected object's distance this frame, None without one.
    pub fn step(&mut self, object: Option<f32>, now: u64, ease_ms: f32) -> f32 {
        if let Some(d) = object.filter(|d| d.is_finite() && *d > 0.0) {
            let want = d.clamp(MIN_DISTANCE, MAX_DISTANCE);
            if !self.has || self.last == 0 || now < self.last || now - self.last > 250 {
                self.value = want;
            } else {
                let a = 1.0 - (-((now - self.last) as f32) / ease_ms.max(1.0)).exp();
                self.value = (self.value.ln() + (want.ln() - self.value.ln()) * a).exp();
            }
            self.has = true;
        }
        self.last = now;
        self.value
    }
    pub fn value(&self) -> f32 {
        self.value
    }
}

/// Where the cut-out goes: its centre, the head's orientation (parallel to the window), its size in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub position: Vec3,
    pub orientation: Quat,
    pub width: f32,
    pub height: f32,
}
/// Place: the head's pose (OpenXR: +x right, +y up, -z forward); tx, ty the circle's ray as tangents in the head's
/// frame; distance the metres from the head to the target along that ray. The window shows canvas_h canvas rows over
/// hud_fov_deg vertically, so a crop_w x crop_h cut-out covers that share of the angle; on a plane parallel to the
/// window at the target's depth, that is its size.
#[allow(clippy::too_many_arguments)]
pub fn place(head_position: Vec3, head_orientation: Quat, tx: f32, ty: f32, distance: f32, crop_w: f32, crop_h: f32, canvas_h: f32, hud_fov_deg: f32) -> Option<Placement> {
    if !tx.is_finite() || !ty.is_finite() || !distance.is_finite() || !(crop_w > 0.0) || !(crop_h > 0.0) || !(canvas_h > 1.0) || !(hud_fov_deg > 1.0)
        || !(hud_fov_deg < 179.0)
    {
        return None;
    }
    let distance = distance.clamp(MIN_DISTANCE, MAX_DISTANCE);
    let depth = distance / (tx * tx + ty * ty + 1.0).sqrt(); // along the head's forward
    let world = rotate_vector(head_orientation, Vec3 { x: tx * depth, y: ty * depth, z: -depth });
    let position = Vec3 { x: head_position.x + world.x, y: head_position.y + world.y, z: head_position.z + world.z };
    let tan_half = (hud_fov_deg * 0.5 * 0.017_453_292).tan();
    let height = crop_h / canvas_h * 2.0 * depth * tan_half;
    let width = height * crop_w / crop_h;
    (position.x.is_finite() && position.y.is_finite() && position.z.is_finite() && width > 0.0).then_some(Placement { position, orientation: head_orientation, width, height })
}

/// The player's trim of where the circle shows (xr_scanner_reticle_offset_x / _y, tenths of a degree, positive = right
/// / up); only the circle moves, not what is scanned.
fn trimmed(ray: GazeTangents, offset_x: i32, offset_y: i32) -> GazeTangents {
    const TENTH_DEGREE: f32 = 0.001_745_329_2;
    let (ox, oy) = (offset_x.clamp(-150, 150) as f32 * TENTH_DEGREE, offset_y.clamp(-150, 150) as f32 * TENTH_DEGREE);
    if ox == 0.0 && oy == 0.0 {
        return ray;
    }
    GazeTangents { x: (ray.x.atan() + ox).tan(), y: (ray.y.atan() + oy).tan() }
}
fn degrees_apart(a: GazeTangents, b: GazeTangents) -> f32 {
    let (dx, dy) = (a.x.atan() - b.x.atan(), a.y.atan() - b.y.atan());
    (dx * dx + dy * dy).sqrt() / 0.017_453_292
}

/// What ScannerReticle counted for its once-a-minute lines.
#[derive(Clone, Copy, Debug)]
struct CircleStats {
    error: f64,
    target_error: f64,
    idle_error: f64,
    max_error: f32,
    max_target_error: f32,
    max_idle_error: f32,
    samples: u64,
    target_samples: u64,
    updates: u64,
    since: u64,
    idle_samples: u64,
    idle_depth_from_target: u64,
}
const NO_STATS: CircleStats = CircleStats {
    error: 0.0,
    target_error: 0.0,
    idle_error: 0.0,
    max_error: 0.0,
    max_target_error: 0.0,
    max_idle_error: 0.0,
    samples: 0,
    target_samples: 0,
    updates: 0,
    since: 0,
    idle_samples: 0,
    idle_depth_from_target: 0,
};
/// The circle's shared state (ScannerGaze.cpp's file statics under its mutex).
struct Circle {
    /// PublishScannerAim: the targeting's ray this frame, whether it is active (the eyes or a hold aim it), held.
    aim: GazeTangents,
    aim_active: bool,
    aim_locked: bool,
    aim_ms: u64,
    /// PublishScannerTargetRay: the selected (or held) object's point as tangents while in view, and its distance.
    target_ray: GazeTangents,
    target_ray_valid: bool,
    target_ray_ms: u64,
    target_distance: f32,
    /// PublishScannerCanvas, PublishScannerReticleExtent, and the canvas pixels per design unit (from the tick).
    canvas_height: f32,
    extent: f32,
    design_scale: f32,
    /// The scanner open with the port's circle on, when the tick last said so.
    up_ms: u64,
    reticle: ReticleFollow,
    reticle_want: GazeTangents,
    reticle_on_object: bool,
    switch_until: u64,
    /// What the circle quad is placed by: its ray (tangents in the head's frame) and distance.
    own_ray: GazeTangents,
    own_valid: bool,
    own_ms: u64,
    distance: DistanceFollow,
    lock: TargetLock,
    /// The circle while locked: the target's aim point, glided onto a new one.
    lock_ray: GazeTangents,
    lock_want: GazeTangents,
    lock_glide_until: u64,
    lock_stats_since: u64,
    lock_error: f64,
    lock_error_samples: u64,
    /// SCN-01g (r93): while locked, the eyes against the target's point (signed degrees right and up, summed) and how
    /// many frames: a lean of the eye-tracking offset shows here.
    lock_gaze_x: f64,
    lock_gaze_y: f64,
    lock_gaze_samples: u64,
    stats: CircleStats,
}
const ZERO: GazeTangents = GazeTangents { x: 0.0, y: 0.0 };
static CIRCLE: Mutex<Circle> = Mutex::new(Circle {
    aim: ZERO,
    aim_active: false,
    aim_locked: false,
    aim_ms: 0,
    target_ray: ZERO,
    target_ray_valid: false,
    target_ray_ms: 0,
    target_distance: 0.0,
    canvas_height: 0.0,
    extent: 0.0,
    design_scale: 0.0,
    up_ms: 0,
    reticle: ReticleFollow::NEW,
    reticle_want: ZERO,
    reticle_on_object: false,
    switch_until: 0,
    own_ray: ZERO,
    own_valid: false,
    own_ms: 0,
    distance: DistanceFollow::NEW,
    lock: TargetLock::NEW,
    lock_ray: ZERO,
    lock_want: ZERO,
    lock_glide_until: 0,
    lock_stats_since: 0,
    lock_error: 0.0,
    lock_error_samples: 0,
    lock_gaze_x: 0.0,
    lock_gaze_y: 0.0,
    lock_gaze_samples: 0,
    stats: NO_STATS,
});
fn circle() -> std::sync::MutexGuard<'static, Circle> {
    CIRCLE.lock().unwrap_or_else(|p| p.into_inner())
}
/// Published within FRESH_MS. A stamp a tick newer than `now` counts: the writer is another thread (the game's tick,
/// the targeting update, the HUD's frame), which may stamp after the reader took its time and before it locked.
fn recent(at: u64, now: u64) -> bool {
    at != 0 && now.saturating_sub(at) <= FRESH_MS
}
/// PublishScannerAim: from the targeting update, each frame it runs. ray: the tangents the eyes or a hold aim the scan
/// ray along (a hold's while its object is in view), None while neither does; locked: the right trigger holds it.
pub fn publish_aim(ray: Option<GazeTangents>, locked: bool, now: u64) {
    let mut c = circle();
    c.aim_active = ray.is_some();
    if let Some(r) = ray {
        c.aim = r;
    }
    c.aim_locked = locked;
    c.aim_ms = now;
}
/// PublishScannerTargetRay: the selected (or held) object's point as tangents in the camera frame and its distance,
/// while it is in view; None otherwise. The circle is centred on it, so it is on target by construction.
pub fn publish_target_ray(target: Option<(GazeTangents, f32)>, now: u64) {
    let mut c = circle();
    c.target_ray_valid = target.is_some();
    if let Some((ray, distance)) = target {
        c.target_ray = ray;
        if distance.is_finite() && distance > 0.0 {
            c.target_distance = distance;
        }
    }
    c.target_ray_ms = now;
}
/// PublishScannerCanvas: the scanner window's canvas height (the HUD quad, each frame it places the window).
pub fn publish_canvas(texture_height: f32) {
    if texture_height.is_finite() && texture_height > 1.0 {
        circle().canvas_height = texture_height;
    }
}
/// PublishScannerReticleExtent: the game circle's half extent about the scanner root's middle, in design units.
pub fn publish_reticle_extent(half_design: f32) {
    if half_design.is_finite() && half_design > 0.0 {
        circle().extent = half_design;
    }
}
/// ScannerReticleExtent: zero before the scanner HUD has measured it.
pub fn reticle_extent() -> f32 {
    circle().extent
}
/// The canvas pixels per design unit the tick last gave (zero before it ran): how big the cut-out is.
pub fn canvas_design_scale() -> f32 {
    circle().design_scale
}
/// The scanner is open with the port's circle on: the circle's layer is submitted only then.
pub fn circle_up(now: u64) -> bool {
    recent(circle().up_ms, now)
}
/// ScannerReticleAim: the circle's ray, None when it has none of its own lately; and its distance either way.
pub fn reticle_aim(now: u64) -> (Option<GazeTangents>, f32) {
    let c = circle();
    ((c.own_valid && recent(c.own_ms, now)).then_some(c.own_ray), c.distance.value())
}

/// What the scanner circle goes by each game frame (the scanner HUD's tick, cvr-ffi mechanics/scanner_hud.rs).
#[derive(Clone, Copy, Debug)]
pub struct CircleInput {
    /// The scanner is open.
    pub open: bool,
    /// xr_scanner_own_reticle: the port's own circle at the target.
    pub own: bool,
    /// xr_scanner_reticle_idle: off-target the circle follows the gaze (else it is hidden).
    pub follow_gaze: bool,
    /// xr_scanner_gaze.
    pub gaze_on: bool,
    /// xr_scanner_reticle_offset_x / _y (tenths of a degree), xr_scanner_reticle_scale (%), and the targeting's
    /// smoothing for the log.
    pub offset_x: i32,
    pub offset_y: i32,
    pub scale: i32,
    pub smoothing: i32,
    /// The eye gaze in VIEW (with the player's eye-tracking offset), when a sample is fresh.
    pub eye_view: Option<[f32; 3]>,
    /// The view's vertical centre as a tangent (where the scanner window is centred).
    pub centre_y: f32,
    pub hud_fov_deg: f32,
    /// Canvas pixels per design unit.
    pub design_scale: f32,
}
/// What the tick does with it: the game's pieces moved by `ink` (design units) while it is Some -- the game's own
/// circle in the window, the key off -- and the lines to log (once a minute).
#[derive(Debug, Default)]
pub struct CircleStep {
    pub ink: Option<GazeTangents>,
    pub lines: Vec<String>,
}

/// GazeLean (SCN-01g, r93): how far the eyes (with the player's offset) are right of and above the target's point, in
/// degrees, signed; None without a fresh gaze or with the scanner's gaze off.
fn gaze_lean(input: &CircleInput, target: GazeTangents) -> Option<(f32, f32)> {
    let g = input.eye_view.filter(|_| input.gaze_on).and_then(|v| view_gaze_tangents(v, CIRCLE_GAZE_MAX_TANGENT))?;
    let (x, y) = ((g.x.atan() - target.x.atan()) / 0.017_453_292, (g.y.atan() - target.y.atan()) / 0.017_453_292);
    (x.is_finite() && y.is_finite()).then_some((x, y))
}

/// LockedReticle: the port's circle locked on its target, or not there. The game's pieces stay home.
fn locked_reticle(c: &mut Circle, input: &CircleInput, now: u64, out: &mut CircleStep) {
    let seen = c.target_ray_valid && recent(c.target_ray_ms, now);
    let was_shown = c.lock.shown();
    let shown = c.lock.step(seen, now);
    if seen {
        let target = c.target_ray;
        if !was_shown || c.aim_locked {
            c.lock_ray = target;
            c.lock_glide_until = 0;
            c.reticle.reset();
        } else if (target.x - c.lock_want.x).hypot(target.y - c.lock_want.y) > TARGET_CHANGE_TANGENT {
            c.lock_glide_until = now + 150;
        }
        c.lock_want = target;
        if now < c.lock_glide_until {
            if let Some(eased) = c.reticle.step(Some(target), now, ReticleFollow::SWITCH_EASE_MS) {
                c.lock_ray = eased;
            }
        } else {
            // exactly on it; seeds a later glide
            c.reticle.reset();
            if let Some(exact) = c.reticle.step(Some(target), now, ReticleFollow::EASE_MS) {
                c.lock_ray = exact;
            }
        }
        c.lock_error += f64::from(degrees_apart(c.lock_ray, target));
        c.lock_error_samples += 1;
        if let Some((x, y)) = gaze_lean(input, target) {
            c.lock_gaze_x += f64::from(x);
            c.lock_gaze_y += f64::from(y);
            c.lock_gaze_samples += 1;
        }
    }
    let ease = if now < c.lock_glide_until { ReticleFollow::SWITCH_EASE_MS } else { ReticleFollow::EASE_MS };
    let object = seen.then_some(c.target_distance);
    c.distance.step(object, now, ease);
    if shown && (seen || !c.aim_locked) {
        c.own_ray = trimmed(c.lock_ray, input.offset_x, input.offset_y);
        c.own_valid = true;
        c.own_ms = now;
    } else {
        c.own_valid = false;
    }
    if c.lock_stats_since == 0 {
        c.lock_stats_since = now;
    }
    if now.saturating_sub(c.lock_stats_since) >= 60_000 {
        let l = c.lock;
        if l.acquisitions != 0 || c.lock_error_samples != 0 {
            out.lines.push(format!(
                "[scanner-gaze] circle locks on: {} locks, {:.0} ms average, {} flickers (gone within {} ms); on-target error {:.2} deg average; depth {:.1} m\n",
                l.acquisitions,
                if l.releases != 0 { l.locked_ms as f64 / l.releases as f64 } else { 0.0 },
                l.flickers,
                TargetLock::FLICKER_MS,
                if c.lock_error_samples != 0 { c.lock_error / c.lock_error_samples as f64 } else { 0.0 },
                c.distance.value()
            ));
        }
        if c.lock_gaze_samples != 0 {
            let n = c.lock_gaze_samples as f64;
            out.lines.push(format!(
                "[scanner-gaze] while locked the eyes looked {:+.2} deg right and {:+.2} deg up of the target's point on average ({} frames); a steady lean is the eye-tracking offset's (SCN-01g)\n",
                c.lock_gaze_x / n,
                c.lock_gaze_y / n,
                c.lock_gaze_samples
            ));
        }
        (c.lock_gaze_x, c.lock_gaze_y, c.lock_gaze_samples) = (0.0, 0.0, 0);
        (c.lock.acquisitions, c.lock.flickers, c.lock.locked_ms, c.lock.releases) = (0, 0, 0, 0);
        (c.lock_error, c.lock_error_samples, c.lock_stats_since) = (0.0, 0, now);
    }
}

/// ScannerReticle, each game frame: where the circle goes. With the port's own circle its ray and distance for the HUD
/// quad (reticle_aim); with the key off the game's pieces' offset inside the window (CircleStep::ink).
pub fn scanner_reticle(input: &CircleInput, now: u64) -> CircleStep {
    let mut out = CircleStep::default();
    let mut guard = circle();
    let c = &mut *guard;
    let own = input.own;
    c.design_scale = if input.design_scale.is_finite() && input.design_scale > 0.0 { input.design_scale } else { 0.0 };
    if input.open && own {
        c.up_ms = now;
    }
    // THE PORT'S CIRCLE LOCKS ON, OR IS NOT THERE (TargetLock), unless the player chose "off-target: follow gaze".
    if own && !input.follow_gaze {
        locked_reticle(c, input, now, &mut out);
        return out;
    }
    if !c.aim_active || !recent(c.aim_ms, now) {
        c.reticle.reset();
        c.own_valid = false;
        return out;
    }
    let design_scale = c.design_scale;
    if !own && (!(c.canvas_height > 1.0) || !(design_scale > 0.01)) {
        return out;
    }
    // WHERE THE CIRCLE GOES: on the selected (or held) object's point while it is in view, so the circle is on target
    // by construction; with nothing selected, the newest gaze (this frame, not the targeting's smoothed aim). A change
    // between the two, or to another object, eases over 70 ms; following either one eases over 12 ms.
    let mut ray = c.aim;
    let gaze = if input.gaze_on {
        input.eye_view.and_then(|v| view_gaze_tangents(v, if own { CIRCLE_GAZE_MAX_TANGENT } else { MAX_TANGENT }))
    } else {
        None
    };
    let target_fresh = c.target_ray_valid && recent(c.target_ray_ms, now);
    // The port's circle: on the object only while it is held, else exactly the gaze. The game's circle (own off) keeps
    // going to the selected object.
    let on_object = target_fresh && (!own || c.aim_locked);
    let want = if on_object {
        Some(c.target_ray)
    } else if !c.aim_locked {
        gaze
    } else {
        None
    };
    // Its depth: the object's while held, or while the gaze is on the selected object; else the last one.
    let depth_from_target = target_fresh && (on_object || gaze.is_some_and(|g| gaze_on_target(g, c.target_ray, NEAR_TARGET_DEG)));
    if let Some(w) = want {
        if on_object != c.reticle_on_object || (w.x - c.reticle_want.x).hypot(w.y - c.reticle_want.y) > 0.05 {
            c.switch_until = now + 150;
        }
        c.reticle_on_object = on_object;
        c.reticle_want = w;
    }
    let ease = if now < c.switch_until { ReticleFollow::SWITCH_EASE_MS } else { ReticleFollow::EASE_MS };
    if let Some(followed) = c.reticle.step(want, now, ease) {
        ray = followed;
    }
    let shown = trimmed(ray, input.offset_x, input.offset_y);
    let object = depth_from_target.then_some(c.target_distance);
    c.distance.step(object, now, ease);
    if own {
        c.own_ray = shown;
        c.own_valid = true;
        c.own_ms = now;
    } else {
        c.own_valid = false;
    }
    let mut ink = reticle_ink_offset(shown, input.centre_y, input.hud_fov_deg, c.canvas_height, design_scale);
    let scale = input.scale.clamp(50, 200) as f32 / 100.0;
    ink.x *= scale;
    ink.y *= scale;
    let s = &mut c.stats;
    if on_object {
        let e = degrees_apart(ray, c.target_ray);
        s.target_error += f64::from(e);
        s.max_target_error = s.max_target_error.max(e);
        s.target_samples += 1;
    }
    // Once a minute: how far the drawn circle is from the gaze and from the selected object, how often this ran.
    if let Some(g) = gaze {
        let e = degrees_apart(ray, g);
        s.error += f64::from(e);
        s.max_error = s.max_error.max(e);
        s.samples += 1;
        if !on_object {
            s.idle_error += f64::from(e);
            s.max_idle_error = s.max_idle_error.max(e);
            s.idle_samples += 1;
            if depth_from_target {
                s.idle_depth_from_target += 1;
            }
        }
    }
    s.updates += 1;
    if s.since == 0 {
        s.since = now;
    }
    if now.saturating_sub(s.since) >= 60_000 {
        if s.samples != 0 {
            out.lines.push(format!(
                "[scanner-gaze] reticle vs gaze {:.2} deg average, {:.2} max; vs selected object {:.2} average, {:.2} max ({} frames); {:.0} updates/s; circle scale {} %, offset {:.1}, {:.1} deg, targeting smoothing {}\n",
                s.error / s.samples as f64,
                s.max_error,
                if s.target_samples != 0 { s.target_error / s.target_samples as f64 } else { 0.0 },
                s.max_target_error,
                s.target_samples,
                s.updates as f64 * 1000.0 / (now - s.since) as f64,
                input.scale,
                f64::from(input.offset_x) / 10.0,
                f64::from(input.offset_y) / 10.0,
                input.smoothing
            ));
        }
        if s.idle_samples != 0 {
            out.lines.push(format!(
                "[scanner-gaze] idle (nothing held): circle vs gaze {:.2} deg average, {:.2} max ({} frames); depth from the object under the gaze {} frames, else the last one held (now {:.1} m); own circle {}\n",
                s.idle_error / s.idle_samples as f64,
                s.max_idle_error,
                s.idle_samples,
                s.idle_depth_from_target,
                c.distance.value(),
                own as i32
            ));
        }
        c.stats = CircleStats { since: now, ..NO_STATS };
    }
    if !own {
        out.ink = Some(ink);
    }
    out
}

#[cfg(test)]
mod tests {
    //! tools/scanner_input_tests/gaze.cpp's checks of these pieces, and the trigger's hold.
    use super::*;

    fn near(a: f32, b: f32, e: f32) -> bool {
        (a - b).abs() <= e
    }
    /// DirectionTangents (the old circle's): a world direction as tangents in a camera frame.
    fn tangents(d: [f32; 3], f: &CameraFrame) -> Option<GazeTangents> {
        let along = dot(d, f.forward);
        if !(along > 0.2) {
            return None;
        }
        Some(GazeTangents { x: dot(d, f.right) / along, y: dot(d, f.up) / along })
    }
    fn frame(origin: [f32; 3], forward: [f32; 3], right: [f32; 3]) -> CameraFrame {
        CameraFrame { origin, forward, right, up: [0.0, 0.0, 1.0] }
    }

    #[test]
    fn view_gaze_to_tangents() {
        let t = view_gaze_tangents([0.0, 0.0, -1.0], MAX_TANGENT).unwrap();
        assert!(t.x == 0.0 && t.y == 0.0, "straight ahead is the centre");
        let (r, c) = (0.2f32.sin(), 0.2f32.cos());
        let t = view_gaze_tangents([r, 0.0, -c], MAX_TANGENT).unwrap();
        assert!(near(t.x, 0.2f32.tan(), 1e-4) && t.y == 0.0, "right look");
        let t = view_gaze_tangents([0.0, -r, -c], MAX_TANGENT).unwrap();
        assert!(near(t.y, -(0.2f32.tan()), 1e-4), "down look");
        let t = view_gaze_tangents([0.9, 0.0, -0.436], MAX_TANGENT).unwrap();
        assert!(t.x == MAX_TANGENT, "a far look is held at the edge");
        assert!(view_gaze_tangents([0.0, 0.0, 1.0], MAX_TANGENT).is_none(), "a backward sample is refused");
        assert!(view_gaze_tangents([f32::NAN, 0.0, -1.0], MAX_TANGENT).is_none(), "a NaN sample is refused");
    }

    #[test]
    fn aim_eases_holds_a_blink_and_gives_the_head_back() {
        let mut a = ScannerGazeAim::NEW;
        let g = |x, y| Some(GazeTangents { x, y });
        assert!(a.step(false, g(0.3, 0.0), 1000, 50).is_none(), "closed scanner: the head's ray");
        let out = a.step(true, g(0.3, 0.1), 1011, 50).unwrap();
        assert!(out.x == 0.3 && out.y == 0.1, "first sample is taken as is");
        let out = a.step(true, g(-0.3, 0.1), 1022, 50).unwrap();
        assert!(out.x > -0.3 && out.x < 0.3, "a jump is eased, not snapped");
        let mut out = out;
        let mut now = 1033;
        while now < 1400 {
            out = a.step(true, g(-0.3, 0.1), now, 50).unwrap();
            now += 11;
        }
        assert!(near(out.x, -0.3, 1e-3), "settles on the gaze");
        assert!(a.step(true, None, 1600, 50).is_some_and(|o| near(o.x, -0.3, 1e-3)), "a blink keeps the target");
        assert!(a.step(true, None, 1720, 50).is_none(), "a longer loss gives the head back");
        assert!(a.step(true, g(0.2, 0.0), 1731, 50).is_some_and(|o| o.x == 0.2), "the gaze back starts fresh");
        assert!(a.step(false, g(0.2, 0.0), 1742, 50).is_none(), "closing the scanner gives the head back");
    }

    #[test]
    fn the_same_millisecond_does_not_restart_the_filter() {
        let mut a = ScannerGazeAim::NEW;
        let g = |x| Some(GazeTangents { x, y: 0.0 });
        a.step(true, g(0.0), 1000, 50);
        let eased = a.step(true, g(0.3), 1011, 50).unwrap().x;
        assert!(eased > 0.0 && eased < 0.3);
        assert_eq!(a.step(true, g(0.3), 1011, 50).unwrap().x, eased, "a second step in the millisecond keeps the value");
        assert!(a.step(true, g(0.3), 1022, 50).unwrap().x > eased, "and the next one goes on easing");
    }

    #[test]
    fn one_euro_is_fast_on_a_look_and_steady_at_rest() {
        assert!(near(ScannerGazeAim::min_cutoff_hz(0), 8.0, 1e-4) && near(ScannerGazeAim::min_cutoff_hz(50), 2.0, 1e-3));
        assert!(near(ScannerGazeAim::min_cutoff_hz(100), 0.5, 1e-4), "smoothing range");
        let mut a = ScannerGazeAim::NEW;
        a.step(true, Some(GazeTangents { x: 0.0, y: 0.0 }), 1000, 50);
        let mut out = GazeTangents::default();
        let mut now = 1000;
        for _ in 0..6 {
            now += 11;
            out = a.step(true, Some(GazeTangents { x: 0.3, y: 0.0 }), now, 50).unwrap();
        }
        assert!(out.x > 0.25, "a look is followed fast");
        let mut b = ScannerGazeAim::NEW;
        b.step(true, Some(GazeTangents { x: 0.1, y: 0.0 }), 2000, 50);
        let (mut lo, mut hi) = (1.0f32, -1.0f32);
        for i in 0..200u64 {
            let x = 0.1 + if i % 2 == 1 { 0.01 } else { -0.01 };
            let o = b.step(true, Some(GazeTangents { x, y: 0.0 }), 2011 + i * 11, 50).unwrap();
            if i > 50 {
                lo = lo.min(o.x);
                hi = hi.max(o.x);
            }
        }
        assert!(hi - lo < 0.006, "jitter at rest is smoothed");
    }

    /// The feed's word with a point (or none).
    fn at(p: Option<[f32; 3]>) -> TargetFeed {
        TargetFeed { position: p, ..TargetFeed::default() }
    }

    #[test]
    fn the_hold_stays_on_the_object() {
        let f = frame([0.0, 0.0, 1.7], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
        let target = at(Some([0.0, 5.0, 1.0])); // an NPC's feet, 5 m ahead
        let mut lock = ScannerTargetLock::NEW;
        let down = GazeTangents { x: 0.0, y: -0.1 };
        let none = GazeTangents::default();
        assert!(lock.step(true, false, target, &f, down, 1000).is_none(), "no trigger: no hold");
        let t = lock.step(true, true, target, &f, down, 1011).and_then(|d| tangents(d, &f)).unwrap();
        assert!(near(t.x, 0.0, 1e-4) && near(t.y, -0.1, 1e-3), "the hold starts on the current ray");
        // The head turns 30 degrees right: the world direction is unchanged.
        let (s, c) = (std::f32::consts::FRAC_PI_6.sin(), std::f32::consts::FRAC_PI_6.cos());
        let turned = frame(f.origin, [s, c, 0.0], [c, -s, 0.0]);
        let t = lock.step(true, true, target, &turned, none, 1022).and_then(|d| tangents(d, &turned)).unwrap();
        assert!(t.x < -0.5 && t.x > -0.65, "turned right, the ray stays on the object (to the left)");
        let moved = at(Some([1.0, 5.0, 1.0]));
        assert!(lock.step(true, true, moved, &f, none, 1033).is_some_and(|d| d[0] > 0.15), "the hold follows a moving object");
        let back = frame(f.origin, [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]);
        let d = lock.step(true, true, target, &back, none, 1044).unwrap();
        assert!(d[1] > 0.9 && tangents(d, &back).is_none(), "behind the head: still held");
        // SCN-01f: a lost object ends the hold only after LOST_GRACE_MS without one
        assert!(lock.step(true, true, at(None), &f, none, 1055).is_some() && lock.locked(), "a frame without a target keeps the hold");
        assert!(lock.step(true, true, at(None), &f, none, 1055 + ScannerTargetLock::LOST_GRACE_MS).is_some(), "within the grace");
        assert!(lock.step(true, true, at(None), &f, none, 1056 + ScannerTargetLock::LOST_GRACE_MS).is_none() && !lock.locked(), "a lost object ends the hold");
        assert!(lock.spent());
        assert!(lock.step(true, true, moved, &f, none, 1300).is_none(), "a spent hold does not take another object");
        lock.step(true, false, target, &f, none, 1311);
        assert!(!lock.spent() && lock.step(true, true, target, &f, none, 1322).is_some(), "after a release a new hold works");
        assert!(lock.step(false, true, target, &f, none, 1333).is_none(), "the scanner closing ends the hold");
        assert!(lock.step(true, true, at(None), &f, none, 1344).is_none(), "nothing scanned: no hold");
    }

    #[test]
    fn a_missing_frame_does_not_hand_the_hold_to_another_object() {
        let f = frame([0.0, 0.0, 1.7], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
        let held = at(Some([0.0, 10.0, 1.7]));
        let mut lock = ScannerTargetLock::NEW;
        let first = lock.step(true, true, held, &f, GazeTangents::default(), 5000).unwrap();
        let eyes_away = GazeTangents { x: 0.5, y: 0.0 };
        for (i, now) in [5011u64, 5022, 5100, 5199].into_iter().enumerate() {
            let d = lock.step(true, true, at(None), &f, eyes_away, now).unwrap();
            assert!(dot(d, first) > 0.9999, "frame {i} without a target: still on the held point, not the eyes");
        }
        let d = lock.step(true, true, held, &f, eyes_away, 5210).unwrap();
        assert!(dot(d, first) > 0.9999 && lock.locked() && !lock.spent(), "the target back: the same hold");
    }

    #[test]
    fn recentre_aims_at_the_object_itself() {
        let f = frame([0.0, 0.0, 1.7], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
        let mut lock = ScannerTargetLock::NEW;
        let edge = GazeTangents { x: 0.05, y: 0.0 }; // the press caught the object's edge
        let d = lock.step(true, true, at(Some([0.0, 10.0, 1.7])), &f, edge, 1000).unwrap();
        assert!(d[0] > 0.04, "held where the ray crossed it");
        let recentre = TargetFeed { position: Some([0.0, 10.0, 1.7]), recentre: true, ..TargetFeed::default() };
        let d = lock.step(true, true, recentre, &f, edge, 1011).unwrap();
        assert!(near(d[0], 0.0, 1e-5) && near(d[1], 1.0, 1e-5), "recentred: on the object's own point");
        let d = lock.step(true, true, at(Some([0.0, 10.0, 1.7])), &f, edge, 1022).unwrap();
        assert!(near(d[0], 0.0, 1e-5), "and it stays there for the rest of the hold");
    }

    fn unit(v: [f32; 3]) -> [f32; 3] {
        let n = dot(v, v).sqrt();
        [v[0] / n, v[1] / n, v[2] / n]
    }

    #[test]
    fn the_pick_takes_the_nearest_on_that_side() {
        // scanner_gaze.lua's pick: the game's world, X right, Y forward, Z up; the reference straight ahead
        let ahead = [0.0, 1.0, 0.0];
        let c = [
            unit([-0.30, 1.0, 0.0]), // 0: 17 deg left
            unit([0.20, 1.0, 0.0]),  // 1: 11 deg right
            unit([0.50, 1.0, 0.0]),  // 2: 27 deg right
            unit([0.10, 1.0, 0.25]), // 3: 6 deg right, 14 deg up: scores 6 + 7 = 13
            unit([4.00, 1.0, 0.0]),  // 4: 76 deg right: past the side
            unit([0.30, 1.0, 1.5]),  // 5: right, 55 deg up: too high
            unit([0.01, 1.0, 0.0]),  // 6: 0.6 deg right: in line, not to the side
            unit([1.0, -0.2, 0.0]),  // 7: behind and right
        ];
        assert_eq!(rank_side(ahead, &c, 1), vec![1, 3, 2], "right: nearest first, height counting half");
        assert_eq!(rank_side(ahead, &c, -1), vec![0], "left");
        let (h, v) = side_angles(ahead, unit([-1.0, 1.0, 0.0]));
        assert!(near(h, 45.0, 1e-3) && near(v, 0.0, 1e-4), "left is a positive horizontal angle");
        // the reference turned: picks are relative to it, not to the world
        let east = [1.0, 0.0, 0.0];
        assert_eq!(rank_side(east, &[unit([1.0, 0.3, 0.0]), unit([1.0, -0.3, 0.0])], -1), vec![0], "left of facing east is +Y");
        assert!(rank_side(ahead, &[[f32::NAN, 1.0, 0.0]], 1).is_empty(), "a broken candidate is skipped");
        assert!(near(degrees_between(ahead, unit([0.0, 1.0, 1.0])), 45.0, 1e-3));
    }

    #[test]
    fn a_pick_holds_the_ray_on_its_point_and_a_new_one_moves_it() {
        let f = frame([0.0, 0.0, 1.7], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
        let eyes = GazeTangents { x: 0.2, y: 0.0 };
        let mut lock = ScannerTargetLock::NEW;
        let pick = |p: [f32; 3], generation: u32| TargetFeed { position: Some(p), recentre: false, pinned: true, generation };
        // no trigger: the pick alone holds, on the point itself (not where the eyes' ray crossed it)
        let d = lock.step(true, false, pick([3.0, 10.0, 1.7], 1), &f, eyes, 1000).unwrap();
        assert!(near(d[0], unit([3.0, 10.0, 0.0])[0], 1e-5), "exactly at the picked point");
        assert_eq!(Hold::of(lock.locked(), false, true), Hold::Picked);
        // the next pick, the trigger now held: the hold moves to it at once
        let d = lock.step(true, true, pick([-3.0, 10.0, 1.7], 2), &f, eyes, 1011).unwrap();
        assert!(d[0] < -0.2, "a new generation restarts the hold on the new object");
        assert_eq!(Hold::of(lock.locked(), true, true), Hold::Kept, "the trigger kept: line and fill");
        // the pick let go (the eyes looked away), the trigger still held: the hold stays where it is
        let held = TargetFeed { position: Some([-3.0, 10.0, 1.7]), ..TargetFeed::default() };
        assert!(lock.step(true, true, held, &f, eyes, 1022).is_some_and(|d| d[0] < -0.2));
        // a spent hold is restarted by a pick too
        let mut spent = ScannerTargetLock::NEW;
        let none = TargetFeed::default();
        spent.step(true, true, held, &f, eyes, 2000);
        spent.step(true, true, none, &f, eyes, 2001);
        spent.step(true, true, none, &f, eyes, 2300);
        assert!(spent.spent());
        assert!(spent.step(true, true, pick([3.0, 10.0, 1.7], 3), &f, eyes, 2311).is_some() && !spent.spent(), "a pick revives it");
        // the same generation again does not restart a hold that has moved on
        assert_eq!(Hold::of(false, true, true), Hold::None);
    }

    #[test]
    fn the_dpad_is_the_scanners_while_scanning() {
        let mut was = 0u16;
        let t = dpad_take(true, Some(false), DPAD_LEFT | 0x1000, &mut was);
        assert_eq!(t, DpadTake { taken: 0x000f, left: true, right: false }, "a press: a pick, the whole D-pad taken");
        assert!(!dpad_take(true, Some(false), DPAD_LEFT, &mut was).left, "held: one pick per press");
        assert!(dpad_take(true, Some(false), DPAD_RIGHT, &mut was).right, "the other side");
        dpad_take(true, Some(false), 0, &mut was);
        let t = dpad_take(true, Some(true), DPAD_UP | DPAD_LEFT, &mut was);
        assert_eq!(t.taken, DPAD_LEFT | DPAD_RIGHT, "the quickhack list up: up / down page it");
        assert!(t.left);
        assert_eq!(dpad_take(true, None, DPAD_DOWN, &mut was).taken, DPAD_LEFT | DPAD_RIGHT, "its state unknown: up / down left alone");
        let t = dpad_take(false, Some(false), DPAD_LEFT | DPAD_UP, &mut was);
        assert_eq!(t, DpadTake::default(), "not scanning (or in a car, a takeover, a braindance, a menu): nothing taken");
        assert_eq!(was, 0);
        assert!(dpad_take(true, Some(false), DPAD_LEFT, &mut was).left, "a side held as the scanner opens counts as a press");
    }

    #[test]
    fn presses_queue_and_are_taken_once() {
        assert_eq!(take_switches(), 0);
        queue_switch(-1);
        queue_switch(-1);
        queue_switch(1);
        assert_eq!(take_switches(), -1, "the net presses");
        assert_eq!(take_switches(), 0, "taken once");
        for _ in 0..10 {
            queue_switch(1);
        }
        assert_eq!(take_switches(), 4, "a burst is capped");
        publish_base_ray([0.0, 2.0, 0.0], 40_000);
        assert_eq!(base_ray(40_100), Some([0.0, 1.0, 0.0]), "unit");
        assert_eq!(base_ray(40_300), None, "stale");
        publish_base_ray([f32::NAN, 0.0, 0.0], 40_400);
        assert_eq!(base_ray(40_400), None, "a broken ray is not published");
        // SCN-01e: the panel's state counts only while fresh
        assert_eq!(quickhack_panel(50_000), None, "never read");
        publish_quickhack_panel(Some(false), 50_000);
        assert_eq!(quickhack_panel(50_100), Some(false));
        publish_quickhack_panel(Some(true), 50_200);
        assert_eq!(quickhack_panel(50_216), Some(true));
        assert_eq!(quickhack_panel(50_500), None, "stale: unknown");
        publish_quickhack_panel(None, 50_600);
        assert_eq!(quickhack_panel(50_600), None);
    }

    #[test]
    fn a_quick_pull_is_a_tag_and_a_long_one_keeps_the_scan() {
        let mut t = TriggerHold::NEW;
        assert_eq!(t.step(true, 0.4, 1000), (false, false), "below the press: nothing");
        assert_eq!(t.step(true, 0.6, 1010), (true, false), "the press holds at once");
        assert_eq!(t.step(true, 0.35, 1100), (true, false), "held above 0.3");
        assert_eq!(t.step(true, 0.2, 1150), (false, false), "a quick pull lets go: never kept");
        t.step(true, 0.9, 2000);
        assert_eq!(t.step(true, 0.9, 2299), (true, false));
        assert_eq!(t.step(true, 0.9, 2300), (true, true), "held 300 ms: kept");
        assert_eq!(t.step(false, 0.9, 2310), (false, false), "the scanner closing (or the key off) lets go");
        assert_eq!(t.step(true, f32::NAN, 2400), (false, false), "no trigger value: not held");
    }

    #[test]
    fn the_feed_goes_stale() {
        publish_target(Some([1.0, 2.0, 3.0]), 10_000);
        assert_eq!(target(10_100), Some([1.0, 2.0, 3.0]));
        assert_eq!(target(10_300), None, "older than 250 ms");
        publish_target(None, 10_400);
        assert_eq!(target(10_401), None);
        publish_hold(Hold::Kept, 20_000);
        assert_eq!(hold(20_250), Hold::Kept);
        assert_eq!(hold(20_251), Hold::None, "the targeting stopped publishing");
        // SCN-01f: the other thread stamped a clock tick (16 ms) after the reader took its time: still fresh
        publish_target(Some([4.0, 5.0, 6.0]), 30_016);
        assert_eq!(target(30_000), Some([4.0, 5.0, 6.0]), "a feed a tick ahead of the targeting's clock");
        publish_hold(Hold::Kept, 30_016);
        assert_eq!(hold(30_000), Hold::Kept, "a hold a tick ahead of the feed's clock");
        publish_feed(TargetFeed { position: Some([4.0, 5.0, 6.0]), recentre: true, ..TargetFeed::default() }, 30_100);
        assert!(feed(30_101).recentre);
        assert_eq!(feed(30_400), TargetFeed::default(), "stale: nothing, no recentre");
    }
}

#[cfg(test)]
mod circle_tests {
    //! SCN-01c: tools/scanner_input_tests/gaze.cpp's checks of the circle's pieces (the window's offset, the reticle's
    //! ease, the cut, the place, the depth, the lock), and the locked circle through the shared state.
    use super::*;

    fn near(a: f32, b: f32, e: f32) -> bool {
        (a - b).abs() <= e
    }
    const DEG: f32 = 0.017_453_292;

    #[test]
    fn the_window_offset_in_design_units() {
        let (fov, tex, scale) = (65.4f32, 2126.0f32, 0.6896f32);
        let tan_half = (fov * 0.5 * DEG).tan();
        let zero = reticle_ink_offset(GazeTangents { x: 0.0, y: 0.0 }, 0.0, fov, tex, scale);
        assert!(near(zero.x, 0.0, 1e-4) && near(zero.y, 0.0, 1e-4), "centre ray: no offset");
        let per = tex / (2.0 * tan_half * scale);
        let right = reticle_ink_offset(GazeTangents { x: 0.2, y: 0.0 }, 0.0, fov, tex, scale);
        assert!(near(right.x, 0.2 * per, 0.01) && near(right.y, 0.0, 1e-4), "right look: +x");
        let up = reticle_ink_offset(GazeTangents { x: 0.0, y: 0.1 }, 0.0, fov, tex, scale);
        assert!(up.y < 0.0 && near(up.y, -0.1 * per, 0.01), "up look: -y (ink y is down)");
        let centred = reticle_ink_offset(GazeTangents { x: 0.0, y: -0.05 }, -0.05, fov, tex, scale);
        assert!(near(centred.y, 0.0, 1e-4), "the window's own vertical centre is the frame's rest");
        let edge = reticle_ink_offset(GazeTangents { x: 0.0, y: tan_half }, 0.0, fov, tex, scale);
        assert!(near(-edge.y, tex * 0.5 / scale, 0.5), "the window's edge is half its texture away");
        assert_eq!(reticle_ink_offset(GazeTangents { x: f32::NAN, y: 0.0 }, 0.0, fov, tex, scale), GazeTangents::default(), "a NaN ray");
        assert_eq!(reticle_ink_offset(GazeTangents { x: 0.2, y: 0.0 }, 0.0, fov, 0.0, scale).x, 0.0, "no texture yet: no offset");
        // as the player's HUD is set (61 deg): 10 deg right and 5 deg up land at their tangents' share of the window
        let (fov, tan_half) = (61.0f32, (61.0f32 * 0.5 * DEG).tan());
        let per = tex / (2.0 * tan_half * scale);
        let look = reticle_ink_offset(GazeTangents { x: (10.0 * DEG).tan(), y: (5.0 * DEG).tan() }, 0.0, fov, tex, scale);
        assert!(near(look.x, (10.0 * DEG).tan() * per, 0.05) && near(look.y, -(5.0 * DEG).tan() * per, 0.05), "10 deg right, 5 deg up");
    }

    #[test]
    fn direction_tangents_in_view_only() {
        let f = CameraFrame { origin: [0.0; 3], forward: [0.0, 1.0, 0.0], right: [1.0, 0.0, 0.0], up: [0.0, 0.0, 1.0] };
        let t = direction_tangents([0.0, 1.0, 0.0], &f, 1.0).unwrap();
        assert!(t.x == 0.0 && t.y == 0.0, "straight ahead");
        let n = (1.0f32 + 0.09 + 0.04).sqrt();
        let t = direction_tangents([0.3 / n, 1.0 / n, -0.2 / n], &f, 1.0).unwrap();
        assert!(near(t.x, 0.3, 1e-5) && near(t.y, -0.2, 1e-5), "right and down");
        assert!(direction_tangents([0.0, -1.0, 0.0], &f, 1.0).is_none(), "behind: none");
        let n = 2.0f32.sqrt() * 1.2;
        assert!(direction_tangents([1.2 / n, 1.0 / n, 0.0], &f, 1.0).is_none(), "past 45 deg: out of view");
    }

    #[test]
    fn the_reticle_eases_and_holds_a_blink() {
        let g = |x, y| Some(GazeTangents { x, y });
        let mut r = ReticleFollow::NEW;
        assert_eq!(r.step(g(0.2, -0.1), 1000, ReticleFollow::EASE_MS), g(0.2, -0.1), "the first sample is taken as is");
        let out = r.step(g(0.4, -0.1), 1011, ReticleFollow::EASE_MS).unwrap();
        assert!(out.x > 0.31, "one 11 ms frame later 60 % of the way");
        let mut out = out;
        let mut now = 1022;
        while now <= 1066 {
            out = r.step(g(0.4, -0.1), now, ReticleFollow::EASE_MS).unwrap();
            now += 11;
        }
        assert!(near(out.x, 0.4, 0.003), "five frames later it is there");
        assert!(r.step(None, 1250, ReticleFollow::EASE_MS).is_some_and(|o| near(o.x, 0.4, 0.003)), "a blink holds it");
        assert!(r.step(None, 1450, ReticleFollow::EASE_MS).is_none(), "a longer loss gives it up");
        let mut s = ReticleFollow::NEW;
        s.step(g(0.0, 0.0), 1000, ReticleFollow::EASE_MS);
        let out = s.step(g(0.3, 0.0), 1011, ReticleFollow::SWITCH_EASE_MS).unwrap();
        assert!(out.x > 0.03 && out.x < 0.15, "a switch is eased, not a jump");
        let mut out = out;
        let mut now = 1022;
        while now <= 1300 {
            out = s.step(g(0.3, 0.0), now, ReticleFollow::SWITCH_EASE_MS).unwrap();
            now += 11;
        }
        assert!(near(out.x, 0.3, 0.005), "and arrives within about 300 ms");
    }

    #[test]
    fn the_cut_is_centred_even_and_inside() {
        let c = crop_for(2126, 2126, 300.0, 0.6896, 1.0).unwrap();
        assert!(c.width == c.height && c.width % 2 == 0 && c.x + c.width / 2 == 1063 && c.y + c.height / 2 == 1063, "centred on the circle's home");
        assert!((c.width as i32 - (2.0f32 * 300.0 * 0.6896).round() as i32).abs() <= 2, "from the extent and design scale");
        let (big, small) = (crop_for(2126, 2126, 300.0, 0.6896, 2.0).unwrap(), crop_for(2126, 2126, 300.0, 0.6896, 0.5).unwrap());
        assert!(big.width > c.width && small.width < c.width && (big.width as i32 - 2 * c.width as i32).abs() <= 2, "the size slider scales it");
        assert_eq!(crop_for(640, 480, 5000.0, 1.0, 2.0), Some(Crop { x: 80, y: 0, width: 480, height: 480 }), "clamped inside the window");
        assert!(crop_for(2126, 2126, 0.0, 0.69, 1.0).is_none() && crop_for(2126, 2126, 300.0, 0.0, 1.0).is_none(), "no cut from nonsense");
        assert!(crop_for(8, 8, 300.0, 1.0, 1.0).is_none() && crop_for(2126, 2126, f32::NAN, 0.69, 1.0).is_none(), "nor from a tiny canvas or NaN");
        assert!(crop_for(2126, 2126, 1e30, 1.0, 1.0).is_some_and(|c| c.width == 2126), "a huge extent is the whole height");
    }

    #[test]
    fn the_cut_out_goes_to_the_target_at_the_same_angle() {
        let ident = Quat::IDENTITY;
        let at = Vec3 { x: 1.0, y: 1.6, z: -2.0 };
        let ahead = place(at, ident, 0.0, 0.0, 5.0, 400.0, 400.0, 2126.0, 90.0).unwrap();
        assert!(near(ahead.position.x, 1.0, 1e-4) && near(ahead.position.y, 1.6, 1e-4) && near(ahead.position.z, -7.0, 1e-4), "ahead at 5 m");
        assert!(near(ahead.height, 400.0 / 2126.0 * 10.0, 1e-3) && near(ahead.width, ahead.height, 1e-6), "angular size kept");
        let nearer = place(at, ident, 0.0, 0.0, 1.0, 400.0, 400.0, 2126.0, 90.0).unwrap();
        assert!(near(nearer.height * 5.0, ahead.height, 1e-4), "the same angle at any distance");
        let side = place(Vec3::default(), ident, 0.3, -0.2, 4.0, 400.0, 400.0, 2126.0, 90.0).unwrap();
        let depth = -side.position.z;
        assert!(near(side.position.x / depth, 0.3, 1e-4) && near(side.position.y / depth, -0.2, 1e-4), "centre on the ray");
        let p = side.position;
        assert!(near((p.x * p.x + p.y * p.y + depth * depth).sqrt(), 4.0, 1e-3), "at the distance");
        let s = 0.5f32.sqrt();
        let left = Quat { x: 0.0, y: s, z: 0.0, w: s };
        let turned = place(Vec3::default(), left, 0.0, 0.0, 5.0, 400.0, 400.0, 2126.0, 90.0).unwrap();
        assert!(near(turned.position.x, -5.0, 1e-3) && near(turned.position.z, 0.0, 1e-3) && turned.orientation == left, "turns with the head");
        let n = (0.25f32 + 0.04 + 9.0).sqrt();
        let on = place(Vec3::default(), ident, 0.5 / 3.0, 0.2 / 3.0, n, 400.0, 400.0, 2126.0, 90.0).unwrap();
        assert!(near(on.position.x, 0.5, 1e-4) && near(on.position.y, 0.2, 1e-4) && near(on.position.z, -3.0, 1e-4), "at the target's point");
        assert!(place(Vec3::default(), ident, 0.0, 0.0, 1e6, 400.0, 400.0, 2126.0, 90.0).unwrap().position.z >= -MAX_DISTANCE - 1e-3);
        assert!(place(Vec3::default(), ident, 0.0, 0.0, 0.0, 400.0, 400.0, 2126.0, 90.0).unwrap().position.z <= -MIN_DISTANCE + 1e-4, "clamped");
        assert!(place(Vec3::default(), ident, f32::NAN, 0.0, 4.0, 400.0, 400.0, 2126.0, 90.0).is_none());
        assert!(place(Vec3::default(), ident, 0.0, 0.0, 4.0, 0.0, 400.0, 2126.0, 90.0).is_none(), "no place from nonsense");
        for gx in [-1.2f32, -0.4, 0.0, 0.3, 1.1] {
            for gy in [-0.9f32, 0.0, 0.6] {
                let g = place(Vec3::default(), ident, gx, gy, 4.0, 142.0, 142.0, 2126.0, 90.0).unwrap();
                assert!(near(g.position.x / -g.position.z, gx, 1e-4) && near(g.position.y / -g.position.z, gy, 1e-4), "idle circle on the gaze ray");
            }
        }
    }

    #[test]
    fn the_depth_eases_in_log_space_and_is_kept() {
        let mut d = DistanceFollow::NEW;
        assert!(near(d.value(), DEFAULT_DISTANCE, 1e-6), "the default before anything is selected");
        assert!(near(d.step(Some(8.0), 1000, 70.0), 8.0, 1e-5), "the first object at once");
        assert!(near(d.step(None, 1016, 70.0), 8.0, 1e-5), "held without an object");
        let mid = d.step(Some(2.0), 1086, 70.0);
        assert!(mid < 8.0 && mid > 2.0, "eased onto a new object");
        let mut v = mid;
        let mut t = 1102;
        while t < 1700 {
            v = d.step(Some(2.0), t, 70.0);
            t += 16;
        }
        assert!(near(v, 2.0, 1e-3), "reached");
        assert!(near(d.step(Some(50.0), 5000, 70.0), 50.0, 1e-4), "after a gap: at once");
        let mut idle = DistanceFollow::NEW;
        idle.step(Some(6.0), 100, 70.0);
        assert!(near(idle.step(None, 116, 70.0), 6.0, 1e-5) && near(idle.step(None, 2000, 70.0), 6.0, 1e-5), "the last depth is kept");
        let w = |x, y| GazeTangents { x, y };
        assert!(gaze_on_target(w(0.10, 0.05), w(0.12, 0.05), NEAR_TARGET_DEG) && !gaze_on_target(w(0.10, 0.05), w(0.30, 0.05), NEAR_TARGET_DEG));
        assert!(!gaze_on_target(w(f32::NAN, 0.0), w(0.0, 0.0), NEAR_TARGET_DEG), "gaze on the object within 4 deg");
        let wide = view_gaze_tangents([0.8f32.sin(), 0.0, -(0.8f32.cos())], CIRCLE_GAZE_MAX_TANGENT).unwrap();
        assert!(near(wide.x, 0.8f32.tan(), 1e-4), "a 46 deg look is not clamped for the circle");
        assert!(near(view_gaze_tangents([0.8f32.sin(), 0.0, -(0.8f32.cos())], MAX_TANGENT).unwrap().x, 0.7, 1e-6), "the scan ray still is");
    }

    #[test]
    fn the_circle_locks_on_or_is_not_there() {
        let mut lock = TargetLock::NEW;
        let mut t = 0;
        while t < 500 {
            assert!(!lock.step(false, t), "hidden with no target");
            t += 16;
        }
        assert!(lock.step(true, 500) && lock.acquisitions == 1, "shown at once on a target");
        assert!(lock.step(false, 516) && lock.step(false, 640), "a blink (140 ms) does not drop it");
        assert!(lock.step(true, 656) && lock.acquisitions == 1, "the same lock after the blink");
        assert!(lock.step(false, 700) && lock.step(false, 849) && !lock.step(false, 850), "released 150 ms after the target went");
        assert!(lock.releases == 1 && lock.flickers == 0 && lock.locked_ms == 350, "lock time counted, not a flicker");
        let mut edge = TargetLock::NEW;
        let mut seed = 7u32;
        let mut always = true;
        let mut t = 1000u64;
        while t < 4000 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            let seen = (seed >> 16) % 3 != 0;
            if t > 1000 {
                always &= edge.step(seen, t);
            } else {
                edge.step(true, t);
            }
            t += 11;
        }
        assert!(always && edge.acquisitions == 1 && edge.flickers == 0, "a jittery edge: one lock, never dropped");
        let mut brief = TargetLock::NEW;
        brief.step(true, 0);
        brief.step(true, 50);
        brief.step(false, 66);
        brief.step(false, 216);
        assert!(!brief.shown() && brief.flickers == 1, "a lock gone within 300 ms is a flicker");
    }

    #[test]
    fn the_shared_circle_from_the_target_to_the_quad() {
        // the only test of the shared state (one Mutex for the process)
        let input = CircleInput {
            open: true,
            own: true,
            follow_gaze: false,
            gaze_on: true,
            offset_x: 0,
            offset_y: 0,
            scale: 100,
            smoothing: 50,
            eye_view: None,
            centre_y: 0.0,
            hud_fov_deg: 61.0,
            design_scale: 0.6896,
        };
        let t0 = 1_000_000u64;
        assert!(scanner_reticle(&input, t0).ink.is_none(), "the port's circle never moves the game's pieces");
        assert_eq!(reticle_aim(t0).0, None, "no target: no circle");
        assert!(circle_up(t0) && near(canvas_design_scale(), 0.6896, 1e-6), "up, with the canvas scale for the cut");
        let on = GazeTangents { x: 0.2, y: -0.1 };
        publish_target_ray(Some((on, 7.5)), t0 + 11);
        scanner_reticle(&input, t0 + 11);
        let (ray, distance) = reticle_aim(t0 + 11);
        assert_eq!(ray, Some(on), "locked exactly on the target");
        assert!(near(distance, 7.5, 1e-4), "at its depth");
        // another target: glides over 70 ms, its depth eased
        let other = GazeTangents { x: -0.2, y: 0.0 };
        publish_target_ray(Some((other, 3.0)), t0 + 22);
        scanner_reticle(&input, t0 + 22);
        let (ray, distance) = reticle_aim(t0 + 22);
        assert!(ray.is_some_and(|r| r.x < 0.2 && r.x > -0.2), "a new target is glided onto");
        assert!(distance < 7.5 && distance > 3.0, "and its depth eased");
        // the target goes: kept 150 ms, then gone
        publish_target_ray(None, t0 + 33);
        scanner_reticle(&input, t0 + 33);
        assert!(reticle_aim(t0 + 33).0.is_some(), "a blink keeps it");
        publish_target_ray(None, t0 + 190);
        scanner_reticle(&input, t0 + 190);
        assert!(reticle_aim(t0 + 190).0.is_none(), "gone 150 ms later");
        // the player's trim moves only the circle
        publish_target_ray(Some((on, 7.5)), t0 + 1000);
        let trimmed_input = CircleInput { offset_x: 10, offset_y: -10, ..input };
        scanner_reticle(&trimmed_input, t0 + 1000);
        let r = reticle_aim(t0 + 1000).0.unwrap();
        assert!(near(r.x.atan() - on.x.atan(), DEG, 1e-4) && near(r.y.atan() - on.y.atan(), -DEG, 1e-4), "a degree right and down");
        // A large camera movement with a held ID is not a new target. Never lag behind or draw a ghost.
        publish_aim(Some(other), true, t0 + 1011);
        publish_target_ray(Some((other, 7.5)), t0 + 1011);
        scanner_reticle(&input, t0 + 1011);
        assert_eq!(reticle_aim(t0 + 1011).0, Some(other));
        publish_target_ray(None, t0 + 1022);
        scanner_reticle(&input, t0 + 1022);
        assert!(reticle_aim(t0 + 1022).0.is_none());
        // the game's own circle (the key off): its pieces move by the window's offset; nothing for the quad
        publish_canvas(2126.0);
        publish_aim(Some(GazeTangents { x: 0.1, y: 0.0 }), false, t0 + 2000);
        publish_target_ray(None, t0 + 2000);
        let game = CircleInput { own: false, ..input };
        let step = scanner_reticle(&game, t0 + 2000);
        let per = 2126.0 / (2.0 * (61.0f32 * 0.5 * DEG).tan() * 0.6896);
        assert!(step.ink.is_some_and(|i| near(i.x, 0.1 * per, 0.05)), "the game's circle moves to the aim");
        assert_eq!(reticle_aim(t0 + 2000).0, None, "and the port's circle has no ray");
        assert!(!circle_up(t0 + 2300), "nor is it up");
        // the scanner closing: the aim goes stale, the pieces go home
        assert!(scanner_reticle(&CircleInput { open: false, ..game }, t0 + 2400).ink.is_none(), "stale aim: no offset");
    }

    #[test]
    fn the_eyes_lean_off_the_target_is_signed() {
        // SCN-01g: the eyes 2 degrees right of and 1 degree below the target's point; nothing without a gaze or with
        // the scanner's gaze off.
        let input = CircleInput {
            open: true,
            own: true,
            follow_gaze: false,
            gaze_on: true,
            offset_x: 0,
            offset_y: 0,
            scale: 100,
            smoothing: 50,
            eye_view: Some([(2.0 * DEG).tan(), (-1.0 * DEG).tan(), -1.0]),
            centre_y: 0.0,
            hud_fov_deg: 61.0,
            design_scale: 0.6896,
        };
        let (x, y) = gaze_lean(&input, GazeTangents::default()).unwrap();
        assert!(near(x, 2.0, 1e-3) && near(y, -1.0, 1e-3), "right and down, in degrees");
        assert_eq!(gaze_lean(&CircleInput { eye_view: None, ..input }, GazeTangents::default()), None);
        assert_eq!(gaze_lean(&CircleInput { gaze_on: false, ..input }, GazeTangents::default()), None);
    }

    #[test]
    fn a_stamp_from_another_thread_a_tick_ahead_is_fresh() {
        assert!(recent(1_016, 1_000) && recent(1_000, 1_250), "a tick ahead, or FRESH_MS old");
        assert!(!recent(1_000, 1_251) && !recent(0, 5), "older, or never stamped");
    }
}
