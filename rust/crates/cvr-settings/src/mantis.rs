//! Mantis for the 2.50 edition.
//!
//! MNT-01, the blades follow the arm's reach: the game's own blade is telescopic (its three sections slide out along
//! the blade, about 0.31 m from the hinge in the game's idle pose and 0.57 m at an attack's furthest), and the port held
//! it at the attack's furthest, whatever the arm did. Now its length follows the elbow: shortest (the game's idle
//! length) with the elbow bent to the shortest angle (45 degrees between upper arm and forearm at first), full at the
//! full angle (135 degrees at first) and beyond, in proportion between. MNT-02: finger tracking reaches the mantis
//! hands (cvr-rig's gestures.rs and cyberware.rs).
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::OnceLock;
use std::time::Instant;

pub const FULL_ANGLE_DEFAULT: f32 = 135.0;
pub const FULL_ANGLE_MIN: f32 = 60.0;
pub const FULL_ANGLE_MAX: f32 = 180.0;
pub const SHORT_ANGLE_DEFAULT: f32 = 75.0;
pub const SHORT_ANGLE_MIN: f32 = 0.0;
pub const SHORT_ANGLE_MAX: f32 = 170.0;
/// The full angle stays at least this far above the shortest one (the slider that moved last gives way).
pub const ANGLE_GAP: f32 = 10.0;

static REACH: AtomicBool = AtomicBool::new(true);
static FINGERS: AtomicBool = AtomicBool::new(true);
static FULL_ANGLE: AtomicU32 = AtomicU32::new(FULL_ANGLE_DEFAULT.to_bits());
static SHORT_ANGLE: AtomicU32 = AtomicU32::new(SHORT_ANGLE_DEFAULT.to_bits());
/// What the rig last did per side (0 left, 1 right): the elbow's angle and the blade's extension, f32 bits; and when
/// (this module's clock, `clock_ms`, 0 never).
static SEEN_ANGLE: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
static SEEN_EXTENSION: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
static SEEN_AT: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
/// MNT-02: the last time (`clock_ms`) the player's tracked fingers were put on each mantis hand, 0 never.
static FINGERS_AT: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

/// MNT-01: the blades' length follows the arm's reach (off: always full length, as before r74).
pub fn reach_on() -> bool {
    REACH.load(Relaxed)
}
pub fn set_reach(on: bool) {
    REACH.store(on, Relaxed);
}
/// MNT-02: finger tracking poses the mantis hands' fingers (off: the game's own grip on them, as before r74).
pub fn fingers_on() -> bool {
    FINGERS.load(Relaxed)
}
pub fn set_fingers(on: bool) {
    FINGERS.store(on, Relaxed);
}
fn get(a: &AtomicU32, min: f32, max: f32, default: f32) -> f32 {
    let v = f32::from_bits(a.load(Relaxed));
    if v.is_finite() {
        v.clamp(min, max)
    } else {
        default
    }
}
/// The elbow angle (degrees) from which the blade is at full length.
pub fn full_angle() -> f32 {
    get(&FULL_ANGLE, FULL_ANGLE_MIN, FULL_ANGLE_MAX, FULL_ANGLE_DEFAULT)
}
/// The elbow angle (degrees) at and under which the blade is at its shortest.
pub fn short_angle() -> f32 {
    get(&SHORT_ANGLE, SHORT_ANGLE_MIN, SHORT_ANGLE_MAX, SHORT_ANGLE_DEFAULT)
}
/// Sets the full angle; the shortest one moves down if it would be closer than ANGLE_GAP.
pub fn set_full_angle(v: f32) {
    if !v.is_finite() {
        return;
    }
    let full = v.clamp(FULL_ANGLE_MIN, FULL_ANGLE_MAX);
    FULL_ANGLE.store(full.to_bits(), Relaxed);
    if short_angle() > full - ANGLE_GAP {
        SHORT_ANGLE.store((full - ANGLE_GAP).clamp(SHORT_ANGLE_MIN, SHORT_ANGLE_MAX).to_bits(), Relaxed);
    }
}
/// Sets the shortest angle; the full one moves up if it would be closer than ANGLE_GAP.
pub fn set_short_angle(v: f32) {
    if !v.is_finite() {
        return;
    }
    let short = v.clamp(SHORT_ANGLE_MIN, SHORT_ANGLE_MAX);
    SHORT_ANGLE.store(short.to_bits(), Relaxed);
    if full_angle() < short + ANGLE_GAP {
        FULL_ANGLE.store((short + ANGLE_GAP).clamp(FULL_ANGLE_MIN, FULL_ANGLE_MAX).to_bits(), Relaxed);
    }
}

/// The angle (degrees, 0 to 180) at the elbow between the upper arm (elbow to shoulder) and the forearm (elbow to
/// wrist): 180 a straight arm. None for a degenerate arm (a segment under 1 cm) or a value that is not finite.
pub fn elbow_angle(shoulder: [f32; 3], elbow: [f32; 3], wrist: [f32; 3]) -> Option<f32> {
    let a = [shoulder[0] - elbow[0], shoulder[1] - elbow[1], shoulder[2] - elbow[2]];
    let b = [wrist[0] - elbow[0], wrist[1] - elbow[1], wrist[2] - elbow[2]];
    let la = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    let lb = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt();
    if !(la >= 0.01 && lb >= 0.01) || !la.is_finite() || !lb.is_finite() {
        return None;
    }
    let c = ((a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / (la * lb)).clamp(-1.0, 1.0);
    let degrees = c.acos().to_degrees();
    degrees.is_finite().then_some(degrees)
}

/// MNT-01's rule: how far the blade is out, 0 (the game's idle length) to 1 (full), for an elbow angle: 0 at and under
/// `short`, 1 at and over `full`, in proportion between. An unknown angle gives full length (the blade as before r74).
pub fn extension(angle: Option<f32>, short: f32, full: f32) -> f32 {
    let Some(angle) = angle.filter(|a| a.is_finite()) else { return 1.0 };
    let full = if full.is_finite() { full.clamp(FULL_ANGLE_MIN, FULL_ANGLE_MAX) } else { FULL_ANGLE_DEFAULT };
    let short = if short.is_finite() { short.clamp(SHORT_ANGLE_MIN, SHORT_ANGLE_MAX) } else { SHORT_ANGLE_DEFAULT };
    let short = short.min(full - 1.0);
    ((angle - short) / (full - short)).clamp(0.0, 1.0)
}

/// This module's own clock for the panel's reports: milliseconds since its first use, never 0.
pub fn clock_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1
}
/// The rig's report of one side's blade (MNT-01): the elbow angle (None when not known) and the extension it gave.
pub fn note_blade(side: usize, angle: Option<f32>, extension: f32) {
    if side > 1 {
        return;
    }
    SEEN_ANGLE[side].store(angle.unwrap_or(f32::NAN).to_bits(), Relaxed);
    SEEN_EXTENSION[side].store(extension.to_bits(), Relaxed);
    SEEN_AT[side].store(clock_ms(), Relaxed);
}
/// The last report of a side's blade: (elbow angle, extension, its age in ms), None when there was none.
pub fn seen_blade(side: usize) -> Option<(Option<f32>, f32, u64)> {
    let at = SEEN_AT.get(side)?.load(Relaxed);
    if at == 0 {
        return None;
    }
    let angle = f32::from_bits(SEEN_ANGLE[side].load(Relaxed));
    Some((angle.is_finite().then_some(angle), f32::from_bits(SEEN_EXTENSION[side].load(Relaxed)), clock_ms().saturating_sub(at)))
}
/// MNT-02: the rig put the tracked fingers on this mantis hand now.
pub fn note_fingers(side: usize) {
    if let Some(a) = FINGERS_AT.get(side) {
        a.store(clock_ms(), Relaxed);
    }
}
/// MNT-02: how long ago (ms) the tracked fingers were last put on this mantis hand, None never.
pub fn fingers_age(side: usize) -> Option<u64> {
    let at = FINGERS_AT.get(side)?.load(Relaxed);
    (at != 0).then(|| clock_ms().saturating_sub(at))
}

// ---------------------------------------------------------------- MNT-03 / MNT-04 (r75)

/// MNT-03: the link's angle (degrees in the hinges' plane, from the forearm's line towards the back of the hand) with the
/// arm bent, a guard: folded back and low. The game's attack pose has 136; its idle about 155.
pub const GUARD_LINK_DEFAULT: f32 = 160.0;
pub const REACH_LINK_DEFAULT: f32 = 20.0;
pub const LINK_MIN: f32 = 20.0;
pub const LINK_MAX: f32 = 175.0;
/// MNT-03: the blade's tilt (degrees, from the forearm's line towards the back of the hand; under 0 points it down)
/// with the arm bent and with it out. Parallel to the forearm at first.
pub const GUARD_TILT_DEFAULT: f32 = 0.0;
pub const REACH_TILT_DEFAULT: f32 = 0.0;
pub const TILT_MIN: f32 = -30.0;
pub const TILT_MAX: f32 = 30.0;
/// MNT-04: the time the hinges and sections take to go into and out of the block (seconds, 0 to all of it).
pub const BLOCK_EASE_S: f32 = 0.15;
/// MNT-04: a block report older than this (ms) is no block (the game side stopped reporting).
pub const BLOCK_STALE_MS: u64 = 500;

static HINGES: AtomicBool = AtomicBool::new(true);
static BLOCK_SLIDE: AtomicBool = AtomicBool::new(true);
static GUARD_LINK: AtomicU32 = AtomicU32::new(GUARD_LINK_DEFAULT.to_bits());
static REACH_LINK: AtomicU32 = AtomicU32::new(REACH_LINK_DEFAULT.to_bits());
static GUARD_TILT: AtomicU32 = AtomicU32::new(GUARD_TILT_DEFAULT.to_bits());
static REACH_TILT: AtomicU32 = AtomicU32::new(REACH_TILT_DEFAULT.to_bits());
/// MNT-04: the game side's last report (the game's block on), and when (`clock_ms`, 0 never).
static BLOCKING: AtomicBool = AtomicBool::new(false);
static BLOCK_AT: AtomicU64 = AtomicU64::new(0);
/// What the rig last did per side: the link's angle and the blade's tilt (NaN: the attack pose's, hinges off), the
/// block's weight (0..1), f32 bits.
static SEEN_LINK: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
static SEEN_TILT: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
static SEEN_BLOCK: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];

/// MNT-03: the hinges follow the arm's reach (off: both where the game's attack has them, as before r75).
pub fn hinges_on() -> bool {
    HINGES.load(Relaxed)
}
pub fn set_hinges(on: bool) {
    HINGES.store(on, Relaxed);
}
/// MNT-04: the game's block folds the hinges and slides the blade out (off: the block changes nothing, as before r75).
pub fn block_slide_on() -> bool {
    BLOCK_SLIDE.load(Relaxed)
}
pub fn set_block_slide(on: bool) {
    BLOCK_SLIDE.store(on, Relaxed);
}
fn set(a: &AtomicU32, v: f32, min: f32, max: f32) {
    if v.is_finite() {
        a.store(v.clamp(min, max).to_bits(), Relaxed);
    }
}
pub fn guard_link() -> f32 {
    get(&GUARD_LINK, LINK_MIN, LINK_MAX, GUARD_LINK_DEFAULT)
}
pub fn set_guard_link(v: f32) {
    set(&GUARD_LINK, v, LINK_MIN, LINK_MAX);
}
pub fn reach_link() -> f32 {
    get(&REACH_LINK, LINK_MIN, LINK_MAX, REACH_LINK_DEFAULT)
}
pub fn set_reach_link(v: f32) {
    set(&REACH_LINK, v, LINK_MIN, LINK_MAX);
}
pub fn guard_tilt() -> f32 {
    get(&GUARD_TILT, TILT_MIN, TILT_MAX, GUARD_TILT_DEFAULT)
}
pub fn set_guard_tilt(v: f32) {
    set(&GUARD_TILT, v, TILT_MIN, TILT_MAX);
}
pub fn reach_tilt() -> f32 {
    get(&REACH_TILT, TILT_MIN, TILT_MAX, REACH_TILT_DEFAULT)
}
pub fn set_reach_tilt(v: f32) {
    set(&REACH_TILT, v, TILT_MIN, TILT_MAX);
}

/// MNT-04: the game side's report, every frame with a player: the game's block is on (its melee state Block or
/// Deflect).
pub fn note_block(on: bool) {
    BLOCKING.store(on, Relaxed);
    BLOCK_AT.store(clock_ms(), Relaxed);
}
/// MNT-04: the game's block is on now (a report within BLOCK_STALE_MS that says so).
pub fn blocking() -> bool {
    let at = BLOCK_AT.load(Relaxed);
    at != 0 && clock_ms().saturating_sub(at) <= BLOCK_STALE_MS && BLOCKING.load(Relaxed)
}

/// MNT-04's easing: `current` moved towards `target` (each 0..1) by `dt` seconds of a change that takes `time` seconds
/// from end to end; a time of 0 or less jumps.
pub fn approach(current: f32, target: f32, dt: f32, time: f32) -> f32 {
    let current = if current.is_finite() { current.clamp(0.0, 1.0) } else { target };
    if !(time > 0.0) || !dt.is_finite() {
        return target;
    }
    let step = (dt.max(0.0) / time).min(1.0);
    if target > current {
        (current + step).min(target)
    } else {
        (current - step).max(target)
    }
}

/// What a blade does for an arm (MNT-01, MNT-03, MNT-04): the link's angle and the blade's tilt (None: the attack
/// pose's, as before r75) and how far the sections are out (0 idle .. 1 full).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BladePose {
    pub link: Option<f32>,
    pub tilt: Option<f32>,
    pub sections: f32,
}
/// The rule: `reach` is MNT-01's extension for the elbow's angle (None when the angle is not known), `block` the block's
/// weight (0..1, eased), `hinges` MNT-03's switch, `block_slide` MNT-04's, `slide` MNT-01's (off: sections full).
/// The hinges go from the guard's angles to the reach's by the reach, and back to the guard's by the block; the sections
/// from MNT-01's length to full by the block. An unknown angle keeps the attack pose and full length (as before).
#[allow(clippy::too_many_arguments)]
pub fn blade_pose(reach: Option<f32>, block: f32, slide: bool, hinges: bool, block_slide: bool, guard: (f32, f32), out: (f32, f32)) -> BladePose {
    let block = if block_slide && block.is_finite() { block.clamp(0.0, 1.0) } else { 0.0 };
    let Some(e) = reach.filter(|e| e.is_finite()).map(|e| e.clamp(0.0, 1.0)) else {
        return BladePose { link: None, tilt: None, sections: 1.0 };
    };
    let length = if slide { e } else { 1.0 };
    let sections = length + (1.0 - length) * block;
    if !hinges {
        return BladePose { link: None, tilt: None, sections };
    }
    let h = e * (1.0 - block);
    let lerp = |a: f32, b: f32| a + (b - a) * h;
    BladePose { link: Some(lerp(guard.0, out.0)), tilt: Some(lerp(guard.1, out.1)), sections }
}
/// The current sliders' (guard, reach) pairs of (link, tilt).
pub fn hinge_angles() -> ((f32, f32), (f32, f32)) {
    ((guard_link(), guard_tilt()), (reach_link(), reach_tilt()))
}

/// The rig's report of one side's hinges and block (MNT-03 / MNT-04).
pub fn note_hinges(side: usize, link: Option<f32>, tilt: Option<f32>, block: f32) {
    if side > 1 {
        return;
    }
    SEEN_LINK[side].store(link.unwrap_or(f32::NAN).to_bits(), Relaxed);
    SEEN_TILT[side].store(tilt.unwrap_or(f32::NAN).to_bits(), Relaxed);
    SEEN_BLOCK[side].store(block.to_bits(), Relaxed);
}
/// The last report of a side's hinges: (link, tilt, block weight); its time is `seen_blade`'s.
pub fn seen_hinges(side: usize) -> Option<(Option<f32>, Option<f32>, f32)> {
    let link = f32::from_bits(SEEN_LINK.get(side)?.load(Relaxed));
    let tilt = f32::from_bits(SEEN_TILT[side].load(Relaxed));
    Some((link.is_finite().then_some(link), tilt.is_finite().then_some(tilt), f32::from_bits(SEEN_BLOCK[side].load(Relaxed))))
}

// ---------------------------------------------------------------- MNT-05 (r79)

/// The arm lengths (m) a calibration can give (the T-pose's 0.40 to 0.85, the height's 0.45 to 0.85, a saved
/// vrik_calibration.ini's 0.45 to 0.95; cvr-xr calibration.rs); outside them (0: none) the arm counts as not calibrated.
pub const ARM_MIN: f32 = 0.40;
pub const ARM_MAX: f32 = 0.95;
/// A hand report older than this (ms) is not used (that hand's tracking stopped, or its arm is not built from it).
pub const HAND_STALE_MS: u64 = 250;

pub const BODY_REACH_DEFAULT: bool = false;
static BODY_REACH: AtomicBool = AtomicBool::new(BODY_REACH_DEFAULT);
/// The rig's last report per side (0 left, 1 right): the real hand's distance from its shoulder and the calibrated arm
/// (m, f32 bits), and when (`clock_ms`, 0 never).
static HAND_DISTANCE: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
static HAND_ARM: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
static HAND_AT: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
/// What drove each side's blade last (the share, f32 bits; NaN: the elbow's angle, MNT-01).
static SEEN_SHARE: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];

/// MNT-05: the reach comes from the real hand's distance to the body (off: the game body's elbow, as r74 to r78; off
/// at launch since r83, MNT-08).
pub fn body_reach_on() -> bool {
    BODY_REACH.load(Relaxed)
}
pub fn set_body_reach(on: bool) {
    BODY_REACH.store(on, Relaxed);
}

/// The hand's share of the calibrated arm: its distance from the shoulder over the arm's length. None when the arm is
/// not a measured one (outside ARM_MIN..ARM_MAX: no T-pose) or a value is not finite.
pub fn arm_share(distance: f32, arm: f32) -> Option<f32> {
    if !distance.is_finite() || distance < 0.0 || !arm.is_finite() || !(ARM_MIN..=ARM_MAX).contains(&arm) {
        return None;
    }
    Some(distance / arm)
}
/// MNT-05: the angle (degrees, 0 to 180) at the real elbow for a hand `share` of the calibrated arm from its shoulder.
/// The calibration splits the arm evenly between upper arm and forearm (vrik arm.rs), so the two halves and the hand's
/// distance make an isosceles triangle and the share is the sine of half the angle: 0.61 is 75 degrees, 0.92 is 135.
/// A share of 1 and over (the arm straight, or the shoulder pushed forward) is 180. None for a share not finite or
/// under 0.
pub fn real_elbow_angle(share: f32) -> Option<f32> {
    if !share.is_finite() || share < 0.0 {
        return None;
    }
    Some(2.0 * share.min(1.0).asin().to_degrees())
}

/// MNT-06 (r81): the arm lengths vrik_calibration.ini holds (m, f32 bits; 0 none), per side (0 left, 1 right), as
/// cvr-xr's calibration load reads them at launch. The rig's own arm (g_VRUserArmLenR/L) comes only from a T-pose or a
/// height given in this session: the load never marks the saved arm measured (nor did the C++ before it), and the
/// port's arm-bone scaling is left as it is. MNT-05 measures the hands against the saved arm until the rig has one,
/// so the blades follow the calibration from the first frame of every launch.
static SAVED_ARM: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
/// Whether each side's last hand report was measured against the saved arm (MNT-06) rather than the rig's.
static HAND_SAVED: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
/// MNT-06: cvr-xr's calibration load, for one side's saved arm (m).
pub fn set_saved_arm(side: usize, arm: f32) {
    if let Some(a) = SAVED_ARM.get(side) {
        a.store(arm.to_bits(), Relaxed);
    }
}
/// MNT-06: one side's saved arm (m; 0 none).
pub fn saved_arm(side: usize) -> f32 {
    SAVED_ARM.get(side).map_or(0.0, |a| f32::from_bits(a.load(Relaxed)))
}
/// MNT-06: the arm a hand is measured against: the rig's (`live`) when it is a calibrated one, else the `saved` one when
/// that is; else `live` as it is (not calibrated). Returns (arm m, whether it is the saved one).
pub fn pick_arm(live: f32, saved: f32) -> (f32, bool) {
    let calibrated = |a: f32| a.is_finite() && (ARM_MIN..=ARM_MAX).contains(&a);
    if !calibrated(live) && calibrated(saved) {
        (saved, true)
    } else {
        (live, false)
    }
}

/// The rig's report of one real hand, each frame its arm is built from it: the hand's distance (m) from the
/// calibrated shoulder and the calibrated arm's length (m; 0 or out of range when not measured this session, and then
/// the saved arm, MNT-06).
pub fn note_hand(side: usize, distance: f32, arm: f32) {
    if side > 1 {
        return;
    }
    let (arm, saved) = pick_arm(arm, saved_arm(side));
    HAND_DISTANCE[side].store(distance.to_bits(), Relaxed);
    HAND_ARM[side].store(arm.to_bits(), Relaxed);
    HAND_SAVED[side].store(saved, Relaxed);
    HAND_AT[side].store(clock_ms(), Relaxed);
}
/// MNT-06: whether a side's last hand report used the saved arm (vrik_calibration.ini) for want of one this session.
pub fn hand_arm_saved(side: usize) -> bool {
    HAND_SAVED.get(side).is_some_and(|a| a.load(Relaxed))
}
/// Where a side's real hand is for MNT-05.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hand {
    /// A fresh report with a calibrated arm: (share of the arm, distance m, arm m).
    At(f32, f32, f32),
    /// A fresh report, but the arm is not calibrated.
    NotCalibrated,
    /// No report within HAND_STALE_MS.
    Unknown,
}
/// The last report of a side's real hand, as `Hand`.
pub fn hand(side: usize) -> Hand {
    let Some(at) = HAND_AT.get(side).map(|a| a.load(Relaxed)) else { return Hand::Unknown };
    if at == 0 || clock_ms().saturating_sub(at) > HAND_STALE_MS {
        return Hand::Unknown;
    }
    let (distance, arm) = (f32::from_bits(HAND_DISTANCE[side].load(Relaxed)), f32::from_bits(HAND_ARM[side].load(Relaxed)));
    match arm_share(distance, arm) {
        Some(share) => Hand::At(share, distance, arm),
        None => Hand::NotCalibrated,
    }
}
/// The reach (MNT-01's extension, by its two elbow angles) for a side: by the real elbow's angle from the real hand
/// (MNT-05 on, a fresh report, a calibrated arm), else by the game body's elbow `angle`. Returns (reach, the share that
/// gave it; None when the game body's elbow did).
pub fn reach_for(side: usize, angle: Option<f32>, short_angle: f32, full_angle: f32) -> (Option<f32>, Option<f32>) {
    if body_reach_on() {
        if let Hand::At(share, _, _) = hand(side) {
            return (Some(extension(real_elbow_angle(share), short_angle, full_angle)), Some(share));
        }
    }
    (angle.map(|a| extension(Some(a), short_angle, full_angle)), None)
}
/// The rig's note of what drove a side's blade: the share (MNT-05) or None (the elbow, MNT-01).
pub fn note_share(side: usize, share: Option<f32>) {
    if let Some(a) = SEEN_SHARE.get(side) {
        a.store(share.unwrap_or(f32::NAN).to_bits(), Relaxed);
    }
}
/// What drove a side's blade last: Some(share) for the real hand (MNT-05), None for the elbow; its time is `seen_blade`'s.
pub fn seen_share(side: usize) -> Option<f32> {
    let v = f32::from_bits(SEEN_SHARE.get(side)?.load(Relaxed));
    v.is_finite().then_some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elbow_angles() {
        let e = [0.0, 0.0, 0.0];
        let straight = elbow_angle([0.0, 0.3, 0.0], e, [0.0, -0.28, 0.0]).unwrap();
        assert!((straight - 180.0).abs() < 0.01, "{straight}");
        let right = elbow_angle([0.0, 0.3, 0.0], e, [0.28, 0.0, 0.0]).unwrap();
        assert!((right - 90.0).abs() < 0.01, "{right}");
        let c = 135f32.to_radians();
        let open = elbow_angle([0.3, 0.0, 0.0], e, [0.28 * c.cos(), 0.28 * c.sin(), 0.0]).unwrap();
        assert!((open - 135.0).abs() < 0.01, "{open}");
        assert!(elbow_angle([0.0, 0.005, 0.0], e, [0.3, 0.0, 0.0]).is_none());
        assert!(elbow_angle([f32::NAN, 0.3, 0.0], e, [0.3, 0.0, 0.0]).is_none());
    }

    #[test]
    fn extension_is_proportional_and_full_at_135() {
        let (s, f) = (SHORT_ANGLE_DEFAULT, FULL_ANGLE_DEFAULT);
        assert_eq!(s, 75.0);
        assert_eq!(extension(Some(135.0), s, f), 1.0);
        assert_eq!(extension(Some(180.0), s, f), 1.0);
        assert_eq!(extension(Some(75.0), s, f), 0.0);
        assert_eq!(extension(Some(45.0), s, f), 0.0);
        assert_eq!(extension(Some(20.0), s, f), 0.0);
        assert!((extension(Some(105.0), s, f) - 0.5).abs() < 1e-6);
        assert!((extension(Some(120.0), s, f) - 0.75).abs() < 1e-6);
        // r74 to r78's 45: 90 was half out
        assert!((extension(Some(90.0), 45.0, f) - 0.5).abs() < 1e-6);
        // unknown: full, as before r74
        assert_eq!(extension(None, s, f), 1.0);
        assert_eq!(extension(Some(f32::NAN), s, f), 1.0);
        // a shortest angle over the full one never divides by zero or inverts
        let x = extension(Some(100.0), 150.0, 120.0);
        assert!(x.is_finite() && (0.0..=1.0).contains(&x));
    }

    #[test]
    fn sliders_keep_their_gap_and_limits() {
        set_full_angle(135.0);
        set_short_angle(45.0);
        set_full_angle(50.0);
        assert_eq!((short_angle(), full_angle()), (45.0, FULL_ANGLE_MIN));
        set_short_angle(55.0);
        assert_eq!((short_angle(), full_angle()), (55.0, 65.0));
        set_full_angle(60.0);
        assert_eq!((short_angle(), full_angle()), (50.0, 60.0));
        set_short_angle(175.0);
        assert_eq!(short_angle(), SHORT_ANGLE_MAX);
        assert_eq!(full_angle(), FULL_ANGLE_MAX);
        set_full_angle(f32::NAN);
        assert_eq!(full_angle(), FULL_ANGLE_MAX);
        set_short_angle(SHORT_ANGLE_DEFAULT);
        set_full_angle(FULL_ANGLE_DEFAULT);
        assert_eq!((short_angle(), full_angle()), (SHORT_ANGLE_DEFAULT, FULL_ANGLE_DEFAULT));
        assert!(seen_blade(1).is_none() && fingers_age(0).is_none());
        note_blade(1, Some(120.0), 0.83);
        let (a, e, age) = seen_blade(1).unwrap();
        assert_eq!((a, e), (Some(120.0), 0.83));
        assert!(age < 1000);
        note_blade(0, None, 1.0);
        assert_eq!(seen_blade(0).map(|s| (s.0, s.1)), Some((None, 1.0)));
        assert!(seen_blade(2).is_none());
        note_fingers(0);
        assert!(fingers_age(0).unwrap() < 1000 && fingers_age(1).is_none() && fingers_age(5).is_none());
    }

    #[test]
    fn hinges_follow_reach_and_block() {
        let (g, o) = ((GUARD_LINK_DEFAULT, GUARD_TILT_DEFAULT), (REACH_LINK_DEFAULT, REACH_TILT_DEFAULT));
        // arm bent: the guard, idle length
        let p = blade_pose(Some(0.0), 0.0, true, true, true, g, o);
        assert_eq!(p, BladePose { link: Some(160.0), tilt: Some(0.0), sections: 0.0 });
        // arm out: the reach, full length
        let p = blade_pose(Some(1.0), 0.0, true, true, true, g, o);
        assert_eq!(p, BladePose { link: Some(20.0), tilt: Some(0.0), sections: 1.0 });
        // halfway: in proportion
        let p = blade_pose(Some(0.5), 0.0, true, true, true, g, o);
        assert_eq!((p.link, p.sections), (Some(90.0), 0.5));
        // the block: hinges to the guard, sections all the way out, whatever the arm does
        for e in [0.0, 0.3, 1.0] {
            let p = blade_pose(Some(e), 1.0, true, true, true, g, o);
            assert_eq!(p, BladePose { link: Some(160.0), tilt: Some(0.0), sections: 1.0 });
        }
        // half eased into the block from a bent arm: sections half out, hinges at the guard
        let p = blade_pose(Some(0.0), 0.5, true, true, true, g, o);
        assert_eq!((p.link, p.sections), (Some(160.0), 0.5));
        // MNT-04 off: the block changes nothing
        assert_eq!(blade_pose(Some(0.2), 1.0, true, true, false, g, o), blade_pose(Some(0.2), 0.0, true, true, false, g, o));
        // MNT-03 off: the attack pose's hinges, MNT-01 and MNT-04 still slide the sections
        let p = blade_pose(Some(0.25), 0.0, true, false, true, g, o);
        assert_eq!(p, BladePose { link: None, tilt: None, sections: 0.25 });
        assert_eq!(blade_pose(Some(0.25), 1.0, true, false, true, g, o).sections, 1.0);
        // MNT-01 off: full sections, hinges still follow the reach
        let p = blade_pose(Some(0.0), 0.0, false, true, true, g, o);
        assert_eq!(p, BladePose { link: Some(160.0), tilt: Some(0.0), sections: 1.0 });
        // unknown angle: as before r75 (attack pose, full)
        assert_eq!(blade_pose(None, 1.0, true, true, true, g, o), BladePose { link: None, tilt: None, sections: 1.0 });
        assert_eq!(blade_pose(Some(f32::NAN), 0.0, true, true, true, g, o).link, None);
        // out of range values are held in
        let p = blade_pose(Some(7.0), -3.0, true, true, true, g, o);
        assert_eq!(p, BladePose { link: Some(20.0), tilt: Some(0.0), sections: 1.0 });
    }

    #[test]
    fn block_eases_and_goes_stale() {
        assert_eq!(approach(0.0, 1.0, 0.075, BLOCK_EASE_S), 0.5);
        assert_eq!(approach(0.5, 1.0, 1.0, BLOCK_EASE_S), 1.0);
        assert_eq!(approach(1.0, 0.0, 0.03, BLOCK_EASE_S), 0.8);
        assert_eq!(approach(0.2, 0.0, 0.5, BLOCK_EASE_S), 0.0);
        assert_eq!(approach(f32::NAN, 1.0, 0.01, BLOCK_EASE_S), 1.0);
        assert_eq!(approach(0.3, 1.0, 0.01, 0.0), 1.0);
        assert_eq!(approach(0.3, 0.0, -1.0, BLOCK_EASE_S), 0.3);
        assert!(!blocking());
        note_block(true);
        assert!(blocking());
        note_block(false);
        assert!(!blocking());
        BLOCK_AT.store(1, Relaxed);
        BLOCKING.store(true, Relaxed);
        std::thread::sleep(std::time::Duration::from_millis(BLOCK_STALE_MS + 20));
        assert!(!blocking(), "a stale report is no block");
    }

    #[test]
    fn hinge_sliders_hold_their_limits() {
        set_guard_link(200.0);
        assert_eq!(guard_link(), LINK_MAX);
        set_reach_link(-5.0);
        assert_eq!(reach_link(), LINK_MIN);
        set_guard_tilt(f32::NAN);
        assert_eq!(guard_tilt(), GUARD_TILT_DEFAULT);
        set_reach_tilt(-45.0);
        assert_eq!(reach_tilt(), TILT_MIN);
        set_guard_link(GUARD_LINK_DEFAULT);
        set_reach_link(REACH_LINK_DEFAULT);
        set_reach_tilt(REACH_TILT_DEFAULT);
        assert_eq!(hinge_angles(), ((160.0, 0.0), (20.0, 0.0)));
        note_hinges(0, Some(120.0), Some(-5.0), 0.25);
        assert_eq!(seen_hinges(0), Some((Some(120.0), Some(-5.0), 0.25)));
        note_hinges(1, None, None, 0.0);
        assert_eq!(seen_hinges(1), Some((None, None, 0.0)));
        assert!(seen_hinges(2).is_none());
        assert!(hinges_on() && block_slide_on());
        set_hinges(false);
        set_block_slide(false);
        assert!(!hinges_on() && !block_slide_on());
        set_hinges(true);
        set_block_slide(true);
    }

    #[test]
    fn mnt05_share_of_the_calibrated_arm() {
        // not calibrated: no share
        assert_eq!(arm_share(0.3, 0.0), None);
        assert_eq!(arm_share(0.3, 0.30), None);
        assert_eq!(arm_share(0.3, 1.20), None);
        assert!(arm_share(0.3, 0.40).is_some() && arm_share(0.3, 0.95).is_some());
        assert_eq!(arm_share(f32::NAN, 0.65), None);
        assert_eq!(arm_share(-0.1, 0.65), None);
        let s = arm_share(0.325, 0.65).unwrap();
        assert!((s - 0.5).abs() < 1e-6, "{s}");
        // the real elbow's angle: the share is the sine of half of it (the calibration's even split)
        let near = |a: Option<f32>, b: f32| (a.unwrap() - b).abs() < 0.01;
        assert!(near(real_elbow_angle(0.0), 0.0));
        assert!(near(real_elbow_angle(0.5), 60.0));
        assert!(near(real_elbow_angle(37.5f32.to_radians().sin()), 75.0));
        assert!(near(real_elbow_angle(67.5f32.to_radians().sin()), 135.0));
        assert!(near(real_elbow_angle(1.0), 180.0));
        assert!(near(real_elbow_angle(1.08), 180.0));
        assert_eq!(real_elbow_angle(f32::NAN), None);
        assert_eq!(real_elbow_angle(-0.1), None);
        // it grows with the share
        let mut last = -1.0;
        for i in 0..=110 {
            let a = real_elbow_angle(i as f32 / 100.0).unwrap();
            assert!(a >= last && (0.0..=180.0).contains(&a));
            last = a;
        }
        // with MNT-01's angles (75 and 135): folded at the guard and under, all the way from 135, in proportion between
        let (lo, hi) = (SHORT_ANGLE_DEFAULT, FULL_ANGLE_DEFAULT);
        let by_share = |sh: f32| extension(real_elbow_angle(sh), lo, hi);
        assert_eq!(by_share(0.30), 0.0);
        assert_eq!(by_share(0.60), 0.0);
        assert!((by_share(52.5f32.to_radians().sin()) - 0.5).abs() < 1e-4);
        assert_eq!(by_share(0.93), 1.0);
        assert_eq!(by_share(1.05), 1.0);
        let tucked = arm_share(0.28, 0.66).unwrap();
        assert_eq!(by_share(tucked), 0.0);
    }

    #[test]
    fn mnt06_the_saved_arm_until_the_session_has_one() {
        // the rig's arm, when this session calibrated one (a T-pose or a height), whatever is saved
        assert_eq!(pick_arm(0.66, 0.70), (0.66, false));
        assert_eq!(pick_arm(0.66, 0.0), (0.66, false));
        // none this session: the saved one (vrik_calibration.ini), at launch and after every reload
        assert_eq!(pick_arm(0.0, 0.70), (0.70, true));
        assert_eq!(pick_arm(f32::NAN, 0.70), (0.70, true));
        assert_eq!(pick_arm(0.30, 0.45), (0.45, true));
        // neither: not calibrated, as before (the elbow's angle drives the blades)
        assert_eq!(pick_arm(0.0, 0.0), (0.0, false));
        assert_eq!(pick_arm(0.0, 1.20), (0.0, false));
        assert!(arm_share(0.3, pick_arm(0.0, 0.0).0).is_none());
        // the saved arm gives the same share and the same blade as a calibrated one of that length
        let saved = pick_arm(0.0, 0.66).0;
        assert_eq!(arm_share(0.28, saved), arm_share(0.28, 0.66));
    }

    #[test]
    fn mnt05_reach_from_the_hand_or_the_elbow() {
        let (sa, fa) = (SHORT_ANGLE_DEFAULT, FULL_ANGLE_DEFAULT);
        // MNT-08 (r83): off at launch; switched on here (F10's MNT-05) for the rest
        set_body_reach(true);
        // no report yet: the elbow's angle (MNT-01), as before
        assert_eq!(hand(0), Hand::Unknown);
        assert_eq!(reach_for(0, Some(105.0), sa, fa), (Some(0.5), None));
        assert_eq!(reach_for(0, None, sa, fa), (None, None));
        // a report without a calibrated arm: still the elbow
        note_hand(0, 0.3, 0.0);
        assert_eq!(hand(0), Hand::NotCalibrated);
        assert_eq!(reach_for(0, Some(105.0), sa, fa), (Some(0.5), None));
        // a calibrated arm: the hand. Tucked in (the real elbow about 54 degrees) with the game body's elbow at 105: folded
        note_hand(0, 0.30, 0.66);
        let (r, s) = reach_for(0, Some(105.0), sa, fa);
        assert_eq!(r, Some(0.0));
        assert!((s.unwrap() - 0.30 / 0.66).abs() < 1e-6);
        // a guard at the real elbow's 75 degrees: still folded; a little further out: on its way
        note_hand(0, 0.66 * 37.4f32.to_radians().sin(), 0.66);
        assert_eq!(reach_for(0, Some(150.0), sa, fa).0, Some(0.0));
        note_hand(0, 0.66 * 52.5f32.to_radians().sin(), 0.66);
        assert!((reach_for(0, Some(60.0), sa, fa).0.unwrap() - 0.5).abs() < 1e-3);
        // the arm out: all the way, whatever the elbow says
        note_hand(0, 0.62, 0.66);
        assert_eq!(reach_for(0, Some(60.0), sa, fa).0, Some(1.0));
        // the other side is its own
        assert_eq!(hand(1), Hand::Unknown);
        assert!(matches!(hand(5), Hand::Unknown));
        // MNT-05 off: the elbow again
        set_body_reach(false);
        assert_eq!(reach_for(0, Some(105.0), sa, fa), (Some(0.5), None));
        set_body_reach(true);
        // what the panel reads back
        note_share(1, Some(0.7));
        assert_eq!(seen_share(1), Some(0.7));
        note_share(1, None);
        assert_eq!(seen_share(1), None);
        assert_eq!(seen_share(7), None);
        set_body_reach(BODY_REACH_DEFAULT);
    }

    #[test]
    fn mnt08_the_elbow_drives_at_launch() {
        // MNT-08 (r83): MNT-05 starts off, so a launch's reach is the elbow's (MNT-01's two angles), hand or no hand
        assert!(!BODY_REACH_DEFAULT);
        let (sa, fa) = (SHORT_ANGLE_DEFAULT, FULL_ANGLE_DEFAULT);
        assert_eq!(extension(Some(75.0), sa, fa), 0.0);
        assert_eq!(extension(Some(105.0), sa, fa), 0.5);
        assert_eq!(extension(Some(135.0), sa, fa), 1.0);
        assert_eq!(extension(Some(170.0), sa, fa), 1.0);
    }
}
