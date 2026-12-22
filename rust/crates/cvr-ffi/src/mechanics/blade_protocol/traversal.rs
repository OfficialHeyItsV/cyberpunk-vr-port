//! Blade Protocol 1.5.1 Traversal:
//! - Wall Cling, Wall Climb, Wall Slide (cruise speed `2.5..10.0 m/s`), Wall Run (`3.52 s`, `0.55 s` cooldown),
//!   Ledge Mantle, Wall Jump (resets double-jump in `LocomotionAirEvents` & suppresses hard-land/fall FX),
//! - Native 360° Backflip camera (`2π u² (3 - 2u)` Hermite curve directly into `cvr_rig::vrik::patch_camera::set_backflip_pitch_rad`!),
//! - Aerial Dive / Plunge (`idle -> aim -> dive -> land`), gated off during `melee::is_leap_movement` and `vr_perks::finisher_action_active()`.
//!
//! Consumes the shared per-hand `WorldContact` raycast from `mod.rs`. Recheck the surface during sliding and at ledges.

mod run;

use super::{
    dot3, len3, norm3, play_haptic, play_sound, sub3, v3_add, v3_mul, BladeGeom, Config,
    HandWorldSnapshot, WorldContact,
};
use crate::mechanics::lobby_rtti::{self as rt, A};
use crate::mechanics::menu_rt as r;
use crate::script_hooks::Call;
use red4ext_abi::cname::CName;
use red4ext_abi::handle::{Handle, WeakHandle};
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

const WALL_MAX_NORMAL_Z: f32 = 0.42;
fn climb_surface(n: [f32; 3]) -> bool {
    n[2] <= WALL_MAX_NORMAL_Z && (0.85..=1.15).contains(&len3(n))
}
fn overhead(n: [f32; 3]) -> bool {
    n[2] < -WALL_MAX_NORMAL_Z
}
fn tangent_motion(v: [f32; 3], n: [f32; 3]) -> [f32; 3] {
    let t = norm3([-n[1], n[0], 0.]);
    v3_mul(t, dot3(t, v))
}
// Preserve the hand stroke normal to the wall. The anchor belongs to
// the blade, not the camera. Soften only the component moving into the
// capsule limit or beyond arm reach. Never push a stationary hand away.
fn wall_depth(speed: f32, gap: f32, wrist_gap: f32) -> f32 {
    if !speed.is_finite() || !gap.is_finite() || !wrist_gap.is_finite() {
        return 0.;
    }
    let reach = (wrist_gap + 0.80).clamp(0.99, 1.34);
    let inward = ((gap - 0.40) * 9.).clamp(0., 2.6);
    let outward = ((reach - gap) * 9.).clamp(0., 2.6);
    speed.clamp(-inward, outward)
}
// A deliberate lateral stroke spans multiple samples. Take the net
// displacement, so jitter and a duplicated frame cannot start a run.
fn run_stroke(pull: [f32; 3], n: [f32; 3], elapsed: f32) -> Option<[f32; 3]> {
    let side = tangent_motion(pull, n);
    let d = len3(side);
    ((0.025..=0.15).contains(&elapsed)
        && d >= 0.071
        && d > pull[2].abs() * 1.15
        && (1.08..=11.0).contains(&(d / elapsed))
        && !overhead(n))
    .then(|| norm3(side))
}
// The visible tip extends beyond the hand. Measure excess reach relative to the
// planted wrist rather than measuring from the controller to the impact.
const WALL_CLING_RELEASE_DIST: f32 = 0.54;
// Cyberfall 2.0 controller samples at 90 Hz, 120% speed. Preserve the
// extended VR run window and allow up to 0.20 s across wall seams.
const RUN_PACE: f32 = 9.398 * 1.20;
const RUN_SEAM: f64 = 0.20;
const WALL_RUN_MAX_SECS: f32 = 2. * 1.76;
// Retain Cyberfall takeoff, forward pace, landing height and descent.
// Spend the extra time running level at the apex, so the player does
// not hit the ground halfway through the extended run.
fn run_velocity(dir: [f32; 3], n: [f32; 3], entry: f32, t: f32) -> [f32; 3] {
    let speed = entry.max(RUN_PACE) + (entry - RUN_PACE).min(0.) * (-3.6 * t).exp();
    const APEX: f32 = 0.71008;
    let falling = t - (WALL_RUN_MAX_SECS - 1.76);
    let vz = if t <= APEX || falling >= APEX {
        let phase = if t <= APEX { t } else { falling };
        1.905 + 4.445 * (-5.675235 * phase).exp() - 2.794 * phase
    } else { 0. };
    let mut v = v3_add(v3_mul(dir, speed), v3_mul(n, -1.50));
    v[2] = vz;
    v
}

fn tracking_pull(v: [f32; 3], yaw: f32) -> [f32; 3] {
    let (s,c) = yaw.sin_cos();
    [-v[0]*c - v[2]*s, -v[0]*s + v[2]*c, -v[1]]
}

// Keep momentum after the last hand leaves. Solve at the midpoint of the
// simulation step so a duplicate render or a different FPS adds no boost.
#[derive(Clone, Copy)]
struct Flight {
    entry: [f32; 3],
    launch: [f32; 3],
    time: f32,
    gravity: f32,
    wall_jump: bool,
}
impl Flight {
    fn step(&mut self, dt: f32) -> Option<[f32; 3]> {
        // Carry a wall jump through the descending half of its arc. The
        // climb assists still hand off just after their apex.
        let limit = if self.wall_jump {
            2. * self.launch[2] / self.gravity
        } else {
            ((self.launch[2]+1.35)/self.gravity).clamp(0.72,1.28)
        };
        if !(dt > 0. && dt <= 0.14) || self.time >= limit { return None; }
        let t = self.time + dt * 0.5;
        self.time += dt;
        // Integrate a short smoothstep from the last climb velocity. The
        // boost builds over the push, even when release trails the final
        // tracking sample. Integrating both ends also handles 30 Hz frames.
        let remaining = |time: f32| {
            const PUSH: f32 = 0.076;
            let u = (time / PUSH).min(1.);
            PUSH * (u - u*u*u + 0.5*u*u*u*u)
        };
        let weight = (remaining(self.time) - remaining(self.time - dt)) / dt;
        let mut v = v3_add(self.launch, v3_mul(sub3(self.entry, self.launch), weight));
        v[2] -= self.gravity * t;
        (self.wall_jump || v[2] >= -1.35).then_some(v)
    }
}
fn fling(pull: [f32; 3], n: [f32; 3], climb: [f32; 3]) -> Option<Flight> {
    if overhead(n) || pull[2] < 1.28 || !pull[2].is_finite() { return None; }
    let lateral = tangent_motion(pull, n);
    let away = (0.58 + 0.44 * dot3(pull,n).max(0.)).min(3.4);
    let mut launch = v3_add(v3_mul(lateral,0.75),v3_mul(n,away));
    // Preserve a fast pull, taper the assist near the top of the range.
    launch[2] = (2.30 + 1.28 * pull[2]).max(climb[2]).min(7.75);
    let entry = [climb[0], climb[1], climb[2].clamp(0., launch[2])];
    Some(Flight { entry, launch, time: 0., gravity: 13.8, wall_jump: false })
}
const WALL_RUN_COOLDOWN: f64 = 0.55;
const KICK_GRACE: f64 = 0.20;
const RELEASE_PAIR: f64 = 0.145;

// Only the game action is sampled. Respect remapping and consume the edge
// exactly once, including a press just after the last contact with the wall.
static KICK_OPEN: AtomicBool = AtomicBool::new(false);
static KICK_PRESSED: AtomicBool = AtomicBool::new(false);
// The wall impulse owns vertical velocity, so a normal jump would be
// overwritten on the next tracking frame. Spend one fresh press on the
// trajectory itself, after the kick button has come up.
static AIR_CREDIT: AtomicBool = AtomicBool::new(false);
static AIR_RELEASED: AtomicBool = AtomicBool::new(false);
static AIR_PRESSED: AtomicBool = AtomicBool::new(false);
static AIR_SPENT: AtomicBool = AtomicBool::new(false);

fn wall_credit(on: bool) {
    AIR_CREDIT.store(false, Ordering::Release);
    AIR_RELEASED.store(false, Ordering::Release);
    AIR_PRESSED.store(false, Ordering::Release);
    if on {
        AIR_SPENT.store(false, Ordering::Release);
        AIR_CREDIT.store(true, Ordering::Release);
    }
}

fn repeat_jump(flight: &mut Flight) {
    // Preserve tangential motion and the outward kick. Only the vertical
    // component restarts, including when the first arc was descending.
    flight.time = 0.;
    flight.launch[2] = 6.35;
    flight.entry = flight.launch;
}

pub(super) fn jump_window_active() -> bool {
    KICK_OPEN.load(Ordering::Acquire)
}

fn jump_input(si: &Handle) {
    let kick = KICK_OPEN.load(Ordering::Acquire);
    if si.is_null() || !(kick || AIR_CREDIT.load(Ordering::Acquire)) { return; }
    let pressed = r::b(si,"IsActionJustPressed",&[A::Name(CName::hashed("Jump").0)]);
    if kick {
        if pressed { KICK_PRESSED.store(true,Ordering::Release); }
    } else if !pressed {
        AIR_RELEASED.store(true, Ordering::Release);
    } else if AIR_RELEASED.load(Ordering::Acquire) {
        AIR_PRESSED.store(true, Ordering::Release);
    }
}
pub fn on_wall_jump_decision(call: &mut Call) {
    if KICK_OPEN.load(Ordering::Acquire) || AIR_CREDIT.load(Ordering::Acquire) {
        jump_input(&call.arg_handle(1));
        call.set_result_bool(false);
    } else {
        call.original();
    }
}
fn close_kick() {
    KICK_OPEN.store(false, Ordering::Release);
    KICK_PRESSED.store(false, Ordering::Release);
}

fn wall_kick(normal: [f32;3], dir:[f32;3], entry:[f32;3]) -> Flight {
    let run=dot3(entry,dir).max(0.);
    // Use the measured tier-three impulse without requiring a second
    // charge gesture. Preserve fast entries, including on a sloped wall.
    let out = norm3([normal[0], normal[1], 0.]);
    let mut launch=v3_add(v3_mul(out,7.8105),v3_mul(dir,run+2.032));
    launch[2]=6.573;
    // The button impulse starts immediately, even on a descending stride.
    Flight {entry:launch,launch,time:0.,gravity:13.8,wall_jump:true}
}
// Aim on the jump edge, even in the grace period after releasing grip.
// Reflect inward aim off the surface so turning further into the wall
// still steers. Keep enough separation to clear the old wall on a skim.
fn aim_kick(mut kick: Flight, normal: [f32;3], along: [f32;3], gaze: [f32;3]) -> Flight {
    let wall = norm3([normal[0], normal[1], 0.]);
    let flat = [gaze[0], gaze[1], 0.];
    if !gaze.iter().all(|x| x.is_finite()) || len3(flat) < 0.18 { return kick; }
    let look = norm3(flat);
    let away = dot3(look, wall);
    let side = dot3(look, along);
    let heading = if away.abs() >= 0.25 {
        v3_add(v3_mul(wall, away.abs()), v3_mul(along, side))
    } else {
        v3_add(v3_mul(wall, 0.25), v3_mul(along, side.signum() * 0.9375_f32.sqrt()))
    };
    let speed = len3([kick.launch[0], kick.launch[1], 0.]);
    let rise = kick.launch[2] + 3.0 * gaze[2].clamp(-0.5, 0.75);
    kick.launch = v3_mul(heading, speed);
    kick.launch[2] = rise;
    kick.entry = kick.launch;
    kick
}

fn ceiling_depth(speed:f32, gap:f32, wrist:f32)->f32 {
    if !speed.is_finite() || !gap.is_finite() || !wrist.is_finite(){return 0.;}
    let reach=(wrist+0.74).clamp(0.78,1.19);
    speed.clamp(-((gap-0.22)*9.).clamp(0.,2.4), ((reach-gap)*9.).clamp(0.,2.4))
}

fn paired_up(when:[f64;2],now:f64)->bool {
    when.into_iter().all(|at|(0.0..=RELEASE_PAIR).contains(&(now-at)))
}
fn climb_launch(pull:[f32;3],n:[f32;3],entry:[f32;3],paired:bool)->Option<Flight> {
    let mut flight=fling(pull,n,entry)?;
    if paired {flight.launch[2]*=2.;}
    Some(flight)
}

const BACKFLIP_DURATION: f32 = 0.68;
const BACKFLIP_BACK_SPEED: f32 = 4.8;
const BACKFLIP_UP_SPEED: f32 = 5.6;
const DIVE_MIN_HEIGHT: f32 = 2.2;
const DIVE_SPEED: f32 = 15.5;
const DIVE_AOE_RADIUS: f32 = 3.2;

/// Shared lock-free flags read by `LocomotionAirEvents`, `FallEvents`, `LocomotionAirDecisions`, and `vr_healing.rs`.
static NO_FALL_FX: AtomicBool = AtomicBool::new(false);
static WALL_AIR_RESET: AtomicBool = AtomicBool::new(false);
static CLIMBING: [AtomicBool; 2] = [const { AtomicBool::new(false) }; 2];
static TRAVERSAL_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Dive-strike attack deduplication map (`attack_ptr -> (target_eid, hit_consumed, created_at)`).
static DIVE_ATTACKS: Mutex<Option<HashMap<usize, (u64, bool, f64)>>> = Mutex::new(None);

#[inline]
pub fn left_climbing() -> bool {
    climbing(0)
}
pub fn climbing(side: usize) -> bool {
    CLIMBING[side].load(Ordering::Acquire)
}

#[inline]
pub fn is_active() -> bool {
    TRAVERSAL_ACTIVE.load(Ordering::Acquire)
}

pub fn consume_dive_attack(attack_ptr: usize, target_eid: u64) -> Option<bool> {
    let mut g = DIVE_ATTACKS.lock().unwrap_or_else(|p| p.into_inner());
    let map = g.as_mut()?;
    let entry = map.get_mut(&attack_ptr)?;
    if entry.1 || (entry.0 != 0 && entry.0 != target_eid) {
        return Some(false); // already consumed or wrong target -> skip!
    }
    entry.1 = true;
    Some(true)
}

fn register_dive_attack(attack_ptr: usize, target_eid: u64, now: f64) {
    let mut g = DIVE_ATTACKS.lock().unwrap_or_else(|p| p.into_inner());
    let map = g.get_or_insert_with(HashMap::new);
    map.retain(|_, &mut (_, _, t)| now - t < 1.5);
    map.insert(attack_ptr, (target_eid, false, now));
}

pub fn clear_dive_attacks() {
    if let Ok(mut g) = DIVE_ATTACKS.lock() {
        if let Some(m) = g.as_mut() {
            m.clear();
        }
    }
}

/// Cubic Hermite 360-degree backflip pitch curve (`2π * u^2 * (3 - 2u)` from `backflip_camera.lua`).
#[inline]
pub fn backflip_hermite_rad(u: f32) -> f32 {
    let t = u.clamp(0.0, 1.0);
    TAU * t * t * (3.0 - 2.0 * t)
}

/// Maps `climb_slide_speed` (0..100, default 55) to wall-slide terminal speed (`2.5..10.0 m/s`).
#[inline]
pub fn slide_speed_mps(setting: i32) -> f32 {
    let f = (setting.clamp(0, 100) as f32) * 0.01;
    2.5 + f * 7.5
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClimbMode {
    None,
    Cling,
    Slide,
    WallRun,
    Mantle,
    Backflip,
    AirDive,
}

impl HandAnchor {
    fn follow(&mut self, (point, n): run::Plane, dir: [f32; 3], now: f64) -> [f32; 3] {
        self.wrist = v3_add(self.wrist, sub3(point, self.wall_pos));
        self.wall_pos = point;
        self.wall_normal = n;
        self.wall_seen = now;
        norm3(tangent_motion(dir, n))
    }
}

#[derive(Clone, Copy, Default)]
struct HandAnchor {
    anchored: bool,
    wall_pos: [f32; 3],
    wrist: [f32; 3],
    rotation: [f32; 4],
    seated: f64,
    seat_error: [f32; 3],
    wall_normal: [f32; 3],
    prev_hand_track: [f32; 3],
    scrape_haptic_at: f64,
    motion: ReleaseMotion,
    wall_seen: f64,
    blade_seen: f64,
    native: bool,
    stroke: [f32; 3],
    stroke_age: f32,
    chord_age: f32,
}

// The grip edge and the final moving tracking sample often land on different
// game ticks. Keep a short displacement window instead of the last derivative.
#[derive(Clone, Copy, Default)]
struct ReleaseMotion {
    history: [([f32; 3], f64); 24],
    index: usize,
    count: usize,
    push: Option<([f32; 3], f64, f32, [f32; 3])>,
    velocity: [f32; 3],
    slide_peak: Option<(f32, f64)>,
}
impl ReleaseMotion {
    fn track(&mut self, pos: [f32; 3], paired: bool) -> f32 {
        // Resolve the last few tracking samples at sub-frame precision.
        static CLOCK: OnceLock<Instant> = OnceLock::new();
        let now = CLOCK.get_or_init(Instant::now).elapsed().as_secs_f64();
        let speed = self.sample(pos, now);
        if paired { self.paired_speed(now, speed) } else { speed }
    }

    // A second grip can open a few frames after the first. Reuse only a
    // verified downward stroke whose endpoint is still under that hand.
    fn paired_speed(&mut self, now: f64, speed: f32) -> f32 {
        if let Some((_, time, peak, v)) = self.push {
            if v[1] <= -1.28 && peak > speed && (0.0..=0.090 + RELEASE_PAIR).contains(&(now - time)) {
                self.velocity = v;
                return peak;
            }
        }
        speed
    }

    fn sample(&mut self, pos: [f32; 3], now: f64) -> f32 {
        let mut speed = 0.0f32;
        self.velocity = [0.;3];
        // A repeated XR pose followed by a single catch-up sample can look
        // very fast at high refresh rates. Require a sustained upward stroke
        // with an intermediate height, independent of the render delta.
        let mut midpoint = None;
        let mut lift = false;
        for i in 1..=self.count {
            let (p, t) = self.history[(self.index + self.history.len() - i) % self.history.len()];
            let age = (now - t) as f32;
            let rise = pos[1] - p[1];
            if (0.050..=0.105).contains(&age)
                && rise >= 0.060
                && (0.75..9.5).contains(&(rise / age))
                && midpoint.is_some_and(|h: f32| h - p[1] > 0.010)
            {
                lift = true;
            }
            if midpoint.is_none() && age > 0.0 && rise > 0.010 {
                midpoint = Some(p[1]);
            }
            if !(0.035..=0.105).contains(&age) {
                continue;
            }
            let d = len3(sub3(pos, p));
            let v = d / age;
            if d >= 0.095 && v < 11.0 {
                if v > speed {
                    self.velocity = v3_mul(sub3(pos,p),1./age);
                    speed = v;
                }
            }
        }
        // The grip release can be delivered one or two render ticks after the
        // controller stops. Preserve a recent push only near its endpoint.
        // Duplicate tracking poses never refresh this deadline.
        let measured = speed;
        if let Some((end, stamp, peak, velocity)) = self.push {
            if (0.0..=0.090 + RELEASE_PAIR).contains(&(now - stamp)) && len3(sub3(pos, end)) <= 0.060 {
                if now - stamp <= 0.090 && peak > speed {
                    self.velocity = velocity;
                    speed = peak;
                }
            } else {
                self.push = None;
            }
        }
        if self.count > 0 && measured >= 1.65 {
            let previous = self.history[(self.index + self.history.len() - 1) % self.history.len()];
            let step = len3(sub3(pos, previous.0));
            let dt = (now - previous.1) as f32;
            if dt > 0.0 && step >= 0.005 && step / dt >= 1.4 && step / dt < 11.0 {
                self.push = Some((pos, now, measured, self.velocity));
            }
        }
        if let Some((peak, time)) = self.slide_peak {
            if now - time > 0.050 || pos[1] < peak - 0.012 {
                self.slide_peak = None;
            }
        }
        if lift && self.count > 0 {
            let prev = self.history[(self.index + self.history.len() - 1) % self.history.len()].0;
            if pos[1] > prev[1] + 0.002 {
                self.slide_peak = Some((pos[1], now));
            }
        }
        self.history[self.index] = (pos, now);
        self.index = (self.index + 1) % self.history.len();
        self.count = (self.count + 1).min(self.history.len());
        speed
    }
}

fn mantle_step(delta: [f32; 3], dir: [f32; 3]) -> Option<[f32; 3]> {
    let forward = dot3(dir, delta);
    if delta[2] > 0.025 {
        return Some([0., 0., (delta[2] * 15.).clamp(0.5, 4.2)]);
    }
    if forward <= 0.045 {
        return None;
    }
    let mut velocity = v3_mul(dir, (forward * 14.).clamp(0.55, 3.7));
    velocity[2] = (delta[2] * 8.0).clamp(-0.3, 0.3);
    Some(velocity)
}

// The movement override and the player blackboard can report different
// ground states for a frame. Stop driving the player down at a solid floor.
fn floor_under_feet(feet: [f32; 3]) -> bool {
    floor_within(feet, 0.045, &["Static"])
}

fn floor_within(feet: [f32; 3], depth: f32, groups: &[&str]) -> bool {
    let sq = crate::mechanics::game_system("GetSpatialQueriesSystem");
    let a = v3_add(feet, [0., 0., 0.15]);
    let b = sub3(feet, [0., 0., depth]);
    let mut hit = super::TraceHit::default();
    groups.iter().any(|group| {
        super::raycast_method(&sq, a, b, group, false, false, &mut hit, "SyncRaycastByCollisionGroup")
            && hit.normal[2] >= 0.45
    })
}

// Project the new surface under the capsule. Comparing offsets at the
// original plant would reject a gentle bend after a few metres of travel.
fn run_plane(feet: [f32;3], point: [f32;3], normal: [f32;3], dir: [f32;3], hit: [f32;3], n: [f32;3]) -> Option<run::Plane> {
    let flat = norm3([n[0], n[1], 0.]);
    // Allow a 45-degree outside bevel (cosine ~0.707) with a little
    // mesh tolerance. Keep the tighter limit for faces turning into V.
    let min_alignment = if dot3(dir, flat) > 0. { 0.70 } else { 0.78 };
    if n[2].abs() > WALL_MAX_NORMAL_Z || dot3(flat, normal) < min_alignment { return None; }
    let gap = dot3(sub3(feet, hit), flat);
    let old = dot3(sub3(feet, point), normal);
    if !run_contact(gap, 0.) || (gap - old).abs() > 0.44 { return None; }
    let mut projected = sub3(feet, v3_mul(flat, gap));
    projected[2] = point[2];
    Some((projected, flat))
}

fn run_contact(feet_gap: f32, age: f64) -> bool {
    (0.03..=1.35).contains(&feet_gap) && (0.0..=RUN_SEAM).contains(&age)
}

fn wall_at(pos: [f32; 3], n: [f32; 3]) -> bool {
    let sq = crate::mechanics::game_system("GetSpatialQueriesSystem");
    let a = v3_add(pos, v3_mul(n, 0.22));
    let b = sub3(pos, v3_mul(n, 0.22));
    let mut tr = super::TraceHit::default();
    super::raycast_method(&sq, a, b, "Static", false, false, &mut tr, "SyncRaycastByCollisionGroup") && dot3(n, tr.normal) > 0.75
}

// Preserve wrist roll and angle the blade into the surface, with a slight
// upward rake. Keep corrections small for glancing contacts and short arms.
fn seated_wrist(hand: [f32; 3], blade: &BladeGeom, (point, n): run::Plane) -> ([f32; 3], [f32; 4]) {
    let u = norm3(sub3(blade.tip, blade.base));
    let v = norm3(v3_add(v3_mul(n, -1.0), [0., 0., 0.21]));
    let axis = super::cross3(u, v);
    let angle = len3(axis).atan2(dot3(u, v)).min(0.48);
    let half = angle * 0.5;
    let a = v3_mul(norm3(axis), half.sin());
    let rot = [a[0], a[1], a[2], half.cos()];
    let offset = super::qrot(rot, sub3(blade.tip, hand));
    let ideal = sub3(sub3(point, v3_mul(n, 0.045)), offset);
    let delta = sub3(ideal, hand);
    let limit = if blade.is_hybrid { 0.25 } else { 0.095 };
    let wrist = v3_add(hand, v3_mul(delta, limit / len3(delta).max(limit)));
    (wrist, rot)
}

struct DiveState {
    aiming: bool,
    diving: bool,
    target_pos: [f32; 3],
    target_npc: WeakHandle,
    target_eid: u64,
    started_at: f64,
}

impl Default for DiveState {
    fn default() -> Self {
        Self {
            aiming: false,
            diving: false,
            target_pos: [0.0; 3],
            target_npc: WeakHandle::null(),
            target_eid: 0,
            started_at: 0.0,
        }
    }
}

fn can_resume_hold(tracked: bool, open: bool, grip: f32, distance: f32) -> bool {
    tracked && open && grip >= 0.55 && distance <= WALL_CLING_RELEASE_DIST
}

fn hold_pose(side: usize, anchor: &HandAnchor, native: bool, current: [f32; 4]) {
    if native {
        let tip = sub3(anchor.wall_pos, v3_mul(anchor.wall_normal, 0.04));
        cvr_rig::vrik::cyberware::plant_mantis(side, Some(tip));
    }
    // Cancel rotation after seating as well as translation. Apply a world
    // delta to preserve each controller's calibrated wrist offset.
    let [x,y,z,w] = current;
    let delta = super::qmul(anchor.rotation, [-x,-y,-z,w]);
    cvr_rig::vrik::blade_pose::set_hold_world_delta_rot(side, anchor.wrist, Some(delta), 1.0, 1.0, true, 150);
}

pub struct TraversalState {
    pub mode: ClimbMode,
    anchors: [HandAnchor; 2],
    wall_normal: [f32; 3],
    wall_run_elapsed: f32,
    slide_until: f64,
    wall_run_cooldown_until: f64,
    wall_run_dir: [f32; 3],
    run_entry: f32,
    run_probe_at: f64,
    run_clearance: f32,
    climb_velocity: [f32; 3],
    flight: Option<Flight>,
    kick: Option<(f64, Flight, [f32;3], [f32;3])>,
    grip_latch: [bool;2],
    upward_release: [f64;2],
    lip: Option<([f32;3],[f32;3],f64)>,
    probe_at: f64,
    last_body: Option<[f32; 3]>,
    mantle_remaining: f32,
    mantle_goal: [f32; 3],
    mantle_dir: [f32; 3],
    backflip_elapsed: f32,
    backflip_vel: [f32; 3],
    no_fall_until: f64,
    dive: DiveState,
    pub climb_count: u32,
    pub slide_count: u32,
    pub run_count: u32,
    pub mantle_count: u32,
    pub jump_count: u32,
    pub impact_count: u32,
    pub backflip_count: u32,
    pub dive_count: u32,
}

impl Default for TraversalState {
    fn default() -> Self {
        Self {
            mode: ClimbMode::None,
            anchors: [HandAnchor::default(), HandAnchor::default()],
            wall_normal: [0.0, 1.0, 0.0],
            wall_run_elapsed: 0.0,
            slide_until: 0.0,
            wall_run_cooldown_until: 0.0,
            wall_run_dir: [0.0; 3],
            run_entry: 0.,
            run_probe_at: 0.,
            run_clearance: 0.05,
            climb_velocity: [0.; 3],
            flight: None,
            kick: None,
            grip_latch: [false;2],
            upward_release: [f64::NEG_INFINITY;2],
            lip: None,
            probe_at: 0.,
            last_body: None,
            mantle_remaining: 0.0,
            mantle_goal: [0.; 3],
            mantle_dir: [0.0; 3],
            backflip_elapsed: 0.0,
            backflip_vel: [0.0; 3],
            no_fall_until: 0.0,
            dive: DiveState::default(),
            climb_count: 0,
            slide_count: 0,
            run_count: 0,
            mantle_count: 0,
            jump_count: 0,
            impact_count: 0,
            backflip_count: 0,
            dive_count: 0,
        }
    }
}

impl TraversalState {
    // The free blade can point into the ceiling even as the wrist reaches
    // the next wall. Only assist within the physical blade's reach, and
    // only if a second blade is already supporting V overhead.
    pub(super) fn corner_reach(&self, side: usize, snap: &HandWorldSnapshot, blade: &BladeGeom) -> Option<super::TraceHit> {
        let other = &self.anchors[1-side];
        if self.anchors[side].anchored || !other.anchored || !overhead(other.wall_normal)
            || !snap.hand_valid[side] || blade.is_katana {
            return None;
        }
        let hand = snap.hand_world_pos[side];
        let reach = (len3(sub3(blade.tip, hand)) + 0.055).clamp(0.24,0.58);
        let sq = crate::mechanics::game_system("GetSpatialQueriesSystem");
        if sq.is_null() { return None; }
        for dir in [sub3(hand, snap.head_world),snap.head_fwd,sub3(blade.tip,blade.base)] {
            let horizontal = [dir[0],dir[1],0.];
            if len3(horizontal) < 0.055 { continue; }
            let end = v3_add(hand,v3_mul(norm3(horizontal),reach));
            let mut hit = super::TraceHit::default();
            if super::raycast_method(&sq, hand, end, "Static", false, false, &mut hit,"SyncRaycastByCollisionGroup")
                && climb_surface(hit.normal) && !overhead(hit.normal)
                && dot3(hit.normal,norm3(horizontal)) < -0.38 {
                return Some(hit);
            }
        }
        None
    }

    pub fn reset(&mut self) {
        wall_credit(false);
        AIR_SPENT.store(false,Ordering::Release);
        close_kick();
        self.release_all_holds();
        cvr_rig::vrik::roomscale_move::clear_blade_traversal();
        cvr_rig::vrik::patch_camera::set_backflip_pitch_rad(0.0);
        NO_FALL_FX.store(false, Ordering::Release);
        WALL_AIR_RESET.store(false, Ordering::Release);
        for b in &CLIMBING { b.store(false, Ordering::Release); }
        TRAVERSAL_ACTIVE.store(false, Ordering::Release);
        clear_dive_attacks();
        *self = Self::default();
    }

    fn drive_run(&mut self, feet: [f32; 3], now: f64) {
        let n = self.wall_normal;
        let dir = self.wall_run_dir;
        let mut v = run_velocity(dir, n, self.run_entry, self.wall_run_elapsed);
        if let Some(a) = self.anchors.iter().find(|a| a.anchored) {
            let gap = dot3(sub3(feet, a.wall_pos), n);
            v = v3_add(v, v3_mul(n, run::lateral(gap, self.run_clearance) - dot3(v,n)));
        }
        self.climb_velocity = v;
        self.kick = Some((now + KICK_GRACE, wall_kick(n,dir,v), n, dir));
        KICK_OPEN.store(true, Ordering::Release);
        cvr_rig::vrik::roomscale_move::set_blade_traversal(v, true, true, 80);
    }

    // Never extrapolate hand motion across a gap in rendered frames.
    // Resume a previously planted blade only on the exact same wall.
    pub(super) fn resume_hold(
        &mut self, snap: &HandWorldSnapshot, grips: [f32; 2], triggers: [f32; 2],
        open: [bool; 2], dt: f32, now: f64,
    ) -> bool {
        if !snap.valid || !matches!(self.mode, ClimbMode::Cling | ClimbMode::Slide | ClimbMode::WallRun) {
            return false;
        }
        let running = self.mode == ClimbMode::WallRun;
        if running && (dt > 0.35 || self.wall_run_elapsed + dt >= WALL_RUN_MAX_SECS) {
            return false;
        }
        let mut held = false;
        for (side, anchor) in self.anchors.iter_mut().enumerate() {
            if !anchor.anchored {
                continue;
            }
            let distance = len3(sub3(snap.hand_world_pos[side], anchor.wrist));
            if running {
                if !snap.hand_valid[side] || !open[side] || !run::chord(grips[side], triggers[side], true, true) {
                    return false;
                }
                let Some(plane) = run::surface(snap.body_origin, anchor.wall_pos,
                    anchor.wall_normal, self.wall_run_dir, run::static_cast()) else { return false };
                self.wall_run_dir = anchor.follow(plane, self.wall_run_dir, now);
                self.wall_normal = anchor.wall_normal;
            } else if !can_resume_hold(snap.hand_valid[side], open[side], grips[side], distance)
                || !wall_at(anchor.wall_pos, anchor.wall_normal)
            {
                anchor.anchored = false;
                CLIMBING[side].store(false, Ordering::Release);
                cvr_rig::vrik::cyberware::plant_mantis(side, None);
                cvr_rig::vrik::blade_pose::clear_hold(side, 110);
                continue;
            }
            anchor.motion = ReleaseMotion::default();
            anchor.prev_hand_track = snap.hand_track_pos[side];
            anchor.wall_seen = now;
            anchor.blade_seen = now;
            anchor.stroke = [0.; 3];
            anchor.stroke_age = 0.;
            anchor.chord_age = 0.;
            hold_pose(side, anchor, anchor.native, snap.hand_world_rot[side]);
            held = true;
        }
        if held && running {
            // Never replay stale hand motion, and never turn a hitch into a brake.
            self.wall_run_elapsed += dt;
            self.run_probe_at = now;
            self.last_body = Some(snap.body_origin);
            self.drive_run(snap.body_origin, now);
        } else if held {
            self.mode = ClimbMode::Cling;
            self.slide_until = 0.;
            self.no_fall_until = now + 1.25;
            cvr_rig::vrik::roomscale_move::set_blade_traversal([0.; 3], true, true, 90);
        }
        held
    }

    pub(super) fn interrupt(&mut self) {
        wall_credit(false);
        AIR_SPENT.store(false,Ordering::Release);
        close_kick();
        self.kick=None;
        self.upward_release=[f64::NEG_INFINITY;2];
        self.lip=None;
        self.grip_latch=[false;2];
        self.wall_run_elapsed = 0.;
        self.run_probe_at = 0.;
        self.last_body = None;
        self.flight = None;
        self.climb_velocity = [0.;3];
        if self.mode != ClimbMode::None || self.no_fall_until > 0.0 || WALL_AIR_RESET.load(Ordering::Acquire) {
            self.reset();
        }
    }

    pub(super) fn update_feet(&self, snap:&HandWorldSnapshot) {
        let contact = if snap.valid && matches!(self.mode,ClimbMode::Cling|ClimbMode::WallRun) {
            self.anchors.iter().find(|a|a.anchored && !overhead(a.wall_normal)).map(|a| (
                a.wall_pos,a.wall_normal,(self.mode==ClimbMode::WallRun).then_some(self.wall_run_dir),snap.body_origin
            ))
        } else { None };
        cvr_rig::vrik::body::wall::publish(contact);
    }

    fn release_all_holds(&mut self) {
        cvr_rig::vrik::body::wall::publish(None);
        for s in 0..2 {
            if self.anchors[s].anchored {
                cvr_rig::vrik::cyberware::plant_mantis(s, None);
                cvr_rig::vrik::blade_pose::clear_hold(s, 110);
                self.anchors[s].anchored = false;
                CLIMBING[s].store(false, Ordering::Release);
            }
        }
    }

    /// Force-trigger a native 360° backflip (used by wall backflip gesture or `bp backflip` dev_cmd).
    pub fn start_backflip(&mut self, player: &Handle, away_dir: [f32; 3], now: f64) {
        self.release_all_holds();
        let dir = {
            let flat = [away_dir[0], away_dir[1], 0.0];
            if len3(flat) > 0.05 { norm3(flat) } else { [0.0, -1.0, 0.0] }
        };
        self.mode = ClimbMode::Backflip;
        self.backflip_elapsed = 0.0;
        self.backflip_vel = [dir[0] * BACKFLIP_BACK_SPEED, dir[1] * BACKFLIP_BACK_SPEED, BACKFLIP_UP_SPEED];
        self.no_fall_until = now + 2.2;
        self.backflip_count += 1;
        WALL_AIR_RESET.store(true, Ordering::Release);
        NO_FALL_FX.store(true, Ordering::Release);
        play_sound(player, "lcm_player_double_jump");
        play_haptic(3, 0.78, 40.0);
    }

    /// Main per-frame traversal update. Returns `(slide_heat_gain_per_hand, wall_slide_active)`.
    pub fn tick(
        &mut self,
        cfg: &Config,
        player: &Handle,
        snap: &HandWorldSnapshot,
        blades: &[Option<BladeGeom>; 2],
        contacts: &[Option<WorldContact>; 2],
        grips: [f32; 2],
        triggers: [f32; 2],
        deployed: [bool; 2],
        airborne: bool,
        dt: f32,
        now: f64,
    ) -> [f32; 2] {
        let mut heat_gain = [0.0f32; 2];

        if !snap.valid {
            self.interrupt();
            return heat_gain;
        }

        let prev_body = self.last_body.replace(snap.body_origin);
        // 1. Active 360-degree Backflip pitch curve (runs to completion smoothly).
        if self.mode == ClimbMode::Backflip {
            self.backflip_elapsed += dt;
            let u = (self.backflip_elapsed / BACKFLIP_DURATION).clamp(0.0, 1.0);
            let pitch_rad = backflip_hermite_rad(u);
            cvr_rig::vrik::patch_camera::set_backflip_pitch_rad(pitch_rad);
            // Parabolic arc velocity decay.
            let vz = self.backflip_vel[2] - 9.81 * self.backflip_elapsed;
            cvr_rig::vrik::roomscale_move::set_blade_traversal(
                [self.backflip_vel[0], self.backflip_vel[1], vz],
                true,
                true,
                80,
            );
            NO_FALL_FX.store(true, Ordering::Release);
            TRAVERSAL_ACTIVE.store(true, Ordering::Release);
            if u >= 1.0 {
                cvr_rig::vrik::patch_camera::set_backflip_pitch_rad(0.0);
                cvr_rig::vrik::roomscale_move::clear_blade_traversal();
                self.mode = ClimbMode::None;
                TRAVERSAL_ACTIVE.store(false, Ordering::Release);
            }
            return heat_gain;
        }

        // 2. Active Ledge Mantle vault.
        if self.mode == ClimbMode::Mantle {
            self.mantle_remaining -= dt;
            let delta = sub3(self.mantle_goal, snap.body_origin);
            if let Some(vel) = mantle_step(delta, self.mantle_dir).filter(|_| self.mantle_remaining > 0.0 && len3(delta) < 3.65) {
                cvr_rig::vrik::roomscale_move::set_blade_traversal(vel, true, true, 80);
                NO_FALL_FX.store(true, Ordering::Release);
                TRAVERSAL_ACTIVE.store(true, Ordering::Release);
            } else {
                cvr_rig::vrik::roomscale_move::clear_blade_traversal();
                self.mode = ClimbMode::None;
                TRAVERSAL_ACTIVE.store(false, Ordering::Release);
            }
            return heat_gain;
        }

        // 3. Active Aerial Dive / Plunge (gated off during melee leap or finisher!).
        if self.mode == ClimbMode::AirDive {
            self.tick_air_dive(player, snap, airborne, dt, now);
            return heat_gain;
        }

        let climb_on = cfg.climb_enabled.load(Ordering::Relaxed);
        if !climb_on || !snap.valid {
            wall_credit(false);
            close_kick();
            self.kick=None;
            self.lip=None;
            self.upward_release=[f64::NEG_INFINITY;2];
            self.grip_latch=[false;2];
            self.wall_run_elapsed = 0.;
            self.flight = None;
            if self.mode != ClimbMode::None {
                self.release_all_holds();
                cvr_rig::vrik::roomscale_move::clear_blade_traversal();
                self.mode = ClimbMode::None;
            }
            NO_FALL_FX.store(now < self.no_fall_until, Ordering::Release);
            for b in &CLIMBING { b.store(false, Ordering::Release); }
            TRAVERSAL_ACTIVE.store(false, Ordering::Release);
            return heat_gain;
        }

        for (i,held) in self.grip_latch.iter_mut().enumerate() {
            if grips[i] < run::HOLD { *held=false; }
        }
        let continuing = self.mode == ClimbMode::WallRun;
        // Walking-state flags can flicker against trim. A real floor still
        // ends the run, and a grounded player cannot start one.
        let airborne = airborne || (continuing && !floor_under_feet(snap.body_origin));
        if let Some((deadline, pending, normal, along)) = self.kick {
            let pressed=KICK_PRESSED.swap(false,Ordering::AcqRel);
            let valid=now<=deadline && airborne && (deployed.iter().any(|d|*d) || blades.iter().flatten().any(|g|!g.is_katana));
            if valid && pressed {
                let mut kick = aim_kick(pending, normal, along, snap.tracked_head_fwd);
                self.release_all_holds();
                self.grip_latch = grips.map(|v| v >= run::HOLD);
                // A new grip can catch a second wall during the kick.
                self.wall_run_cooldown_until=now+0.14;
                self.wall_run_elapsed=0.;
                self.mode=ClimbMode::None;
                self.kick=None;
                self.lip=None;
                self.upward_release=[f64::NEG_INFINITY;2];
                self.climb_velocity=[0.;3];
                close_kick();
                self.jump_count+=1;
                self.no_fall_until=now+1.5;
                WALL_AIR_RESET.store(true,Ordering::Release);
                play_sound(player,"lcm_player_double_jump");
                play_haptic(3,0.62,29.);
                if crate::mechanics::melee::melee_trace_on() {
                    cvr_host::log!("[traverse] jump button kick contact={} delay={:.3} v={:?} gaze={:?} wall={:?}\n",
                        self.grip_latch.iter().any(|held| *held), now + KICK_GRACE - deadline, kick.launch, snap.tracked_head_fwd, normal);
                }
                if let Some(vel)=kick.step(dt) {
                    cvr_rig::vrik::roomscale_move::set_blade_traversal(vel,true,true,80);
                    NO_FALL_FX.store(true,Ordering::Release);
                    TRAVERSAL_ACTIVE.store(true,Ordering::Release);
                    self.flight=Some(kick);
                    wall_credit(true);
                }
                return heat_gain;
            } else if !valid {
                if crate::mechanics::melee::melee_trace_on() {
                    cvr_host::log!("[traverse] kick expired airborne={} dt={:.3} pressed={}\n", airborne, now-deadline, pressed);
                }
                self.kick=None;
                close_kick();
            }
        }

        // 4. Evaluate per-hand wall anchor (Grip held + Mantis/Hybrid open + wall or ceiling contact).
        let mut anchored_count = 0usize;
        let mut pull_vel = [0.0f32; 3];
        let mut push_speed = 0.0f32;
        let mut release_pull = [0.;3];
        let mut entry = 3.0;
        let mut lead_surface: Option<(f64,[f32;3])> = None;
        let mut correction = [0.;3];
        let mut released_any = false;
        let mut avg_wall_n = [0.0f32; 3];
        let mut on_ceiling = false;
        let mut start_run = None;

        // Bridge a short pose gap for a planted blade only. Validate
        // both blades before selecting the hand that owns the run.
        let blade_ok = [0, 1].map(|s| {
            let a = &mut self.anchors[s];
            if let Some(b) = blades[s] {
                a.blade_seen = now;
                !b.is_katana && (!a.anchored || a.native != b.is_hybrid)
            } else {
                a.anchored && a.native && deployed[s] && now - a.blade_seen <= 0.105
            }
        });
        let mut surfaces = [0, 1].map(|s| contacts[s].as_ref()
            .filter(|c| !c.is_flesh && climb_surface(c.normal)).map(|c| (c.pos, c.normal)));
        let mut runner = None;
        // Select the running hand BEFORE resolving two-hand climbs. A second
        // blade brushing the wall cannot pin a running player in place.
        if airborne && now >= self.wall_run_cooldown_until && (continuing || now >= self.run_probe_at) {
            let eligible = |s: usize| {
                let a = &self.anchors[s];
                !self.grip_latch[s] && snap.hand_valid[s] && (!continuing || a.anchored)
                    && run::chord(grips[s], triggers[s], a.anchored, continuing)
                    && blade_ok[s] && (!a.anchored || !overhead(a.wall_normal))
            };
            runner = (0..2).find(|&s| eligible(s) && self.anchors[s].anchored)
                .or_else(|| (0..2).find(|&s| eligible(s) && surfaces[s].is_some_and(|(_,n)| !overhead(n))));
            if runner.is_none() && !continuing {
                for s in 0..2 {
                    if !eligible(s) || !deployed[s] || contacts[s].is_some() || self.anchors[s].anchored { continue; }
                    self.run_probe_at = now + run::PERIOD;
                    let heading = prev_body.map(|p| sub3(snap.body_origin, p))
                        .filter(|d| (0.003..=0.080).contains(&dt) && len3([d[0],d[1],0.]) > 2.25 * dt && len3(*d) < 26. * dt)
                        .map(|d| v3_mul(d, 1. / dt)).unwrap_or(snap.tracked_head_fwd);
                    surfaces[s] = run::acquire(s, snap.body_origin, snap.hand_world_pos[s], heading, run::static_cast());
                    if surfaces[s].is_some() {
                        runner = Some(s);
                        break;
                    }
                }
            }
        }

        // IsOnGround also reports false during a stationary blade plant.
        // Require actual clearance for takeoff, including from a lifted grip.
        if let Some(s) = runner {
            if !continuing && floor_within(snap.body_origin, 0.30, &["Static", "Terrain"]) {
                self.run_probe_at = now + run::PERIOD;
                runner = None;
                if contacts[s].is_none() {
                    surfaces[s] = None;
                }
            }
        }

        for side in 0..2 {
            if runner != Some(side) {
                self.anchors[side].chord_age = 0.;
            }
            if runner.is_some_and(|s| s != side) {
                if self.anchors[side].anchored {
                    self.anchors[side].anchored = false;
                    cvr_rig::vrik::cyberware::plant_mantis(side, None);
                    cvr_rig::vrik::blade_pose::clear_hold(side, 110);
                }
                continue;
            }
            let grip_held = !self.grip_latch[side] && grips[side] >= if self.anchors[side].anchored {
                if continuing { run::HOLD } else { 0.32 }
            } else { 0.55 };
            let blade_ok = blade_ok[side];
            if self.anchors[side].anchored {
                let hand_world = snap.hand_world_pos[side];
                let anchor_dist = len3(sub3(hand_world, self.anchors[side].wrist));
                let cur_track = snap.hand_track_pos[side];
                let d_track = sub3(cur_track, self.anchors[side].prev_hand_track);
                let hand_v = if dt > 1e-4 && dt <= 0.12 { v3_mul(d_track, 1.0 / dt) } else { [0.0; 3] };

                let following = (0.0..=RELEASE_PAIR).contains(&(now - self.upward_release[1 - side]));
                let speed = self.anchors[side].motion.track(cur_track, !grip_held && following);
                let moving = matches!(self.mode, ClimbMode::WallRun | ClimbMode::Slide);
                let anchor = &mut self.anchors[side];
                let running = self.mode == ClimbMode::WallRun;
                let mut blocked = false;
                if running && now >= self.run_probe_at {
                    self.run_probe_at = now + run::PERIOD;
                    let mut cast = run::static_cast();
                    if let Some(plane) = run::surface(snap.body_origin, anchor.wall_pos, anchor.wall_normal, self.wall_run_dir, &mut cast) {
                        self.wall_run_dir = anchor.follow(plane, self.wall_run_dir, now);
                        let speed = dot3(self.climb_velocity, self.wall_run_dir).max(0.);
                        if let Some(clearance) = run::clearance(snap.body_origin, anchor.wall_pos,
                            anchor.wall_normal, self.wall_run_dir, speed, cast) {
                            self.run_clearance = clearance;
                        } else {
                            blocked = true;
                        }
                    }
                } else if moving && !running && now - anchor.wall_seen > 0.025 {
                    let projected = sub3(
                        hand_world,
                        v3_mul(anchor.wall_normal, dot3(sub3(hand_world, anchor.wall_pos), anchor.wall_normal)),
                    );
                    if wall_at(projected, anchor.wall_normal) {
                        anchor.wall_seen = now;
                    }
                } else if !moving {
                    anchor.wall_seen = now;
                }
                let gap = dot3(sub3(snap.body_origin,anchor.wall_pos),anchor.wall_normal);
                let lost_wall = if running {
                    !run_contact(gap, now - anchor.wall_seen) || blocked
                } else {
                    moving && now - anchor.wall_seen > 0.075
                };
                // A turn away from the wall shifts the tracked wrist relative to
                // the avatar by the eye-to-body offset. Only allow that extra
                // reach during a deliberate push, never while passively hanging.
                let reach = if running { 1.35 } else if moving { WALL_CLING_RELEASE_DIST + 0.24 } else { 1.05 };
                // A running hand may swing across the body while the capsule stays planted.
                let anchor_dist = if running { gap.abs() } else { anchor_dist };
                // Expiry and solid corners end the run. Never fall through
                // to a stationary climb with the same grip still squeezed.
                let expired = runner == Some(side) && self.wall_run_elapsed >= WALL_RUN_MAX_SECS;
                if (running && lost_wall) || expired {
                    self.grip_latch = grips.map(|g| g >= run::HOLD);
                }
                if !grip_held || !blade_ok || !snap.hand_valid[side] || anchor_dist > reach || lost_wall || expired {
                    self.anchors[side].anchored = false;
                    cvr_rig::vrik::cyberware::plant_mantis(side, None);
                    cvr_rig::vrik::blade_pose::clear_hold(side, 110);
                    released_any = true;
                    // Tracking loss or retracting must never launch the player.
                    if !grip_held
                        && blade_ok
                        && snap.hand_valid[side]
                        && !lost_wall
                        && anchor_dist <= reach
                        && !overhead(self.anchors[side].wall_normal)
                    {
                        push_speed = push_speed.max(speed);
                        let pull = tracking_pull(self.anchors[side].motion.velocity, snap.tracking_yaw);
                        if speed >= 1.65 && pull[2]>=1.28 {
                            self.upward_release[side]=now;
                        }
                        if len3(pull) > len3(release_pull) {
                            release_pull = pull;
                        }
                    }
                } else {
                    anchored_count += 1;
                    // Pulling hand down in tracking space (-Y in XR tracking = +Z world climb up).
                    let world_pull = tracking_pull(hand_v, snap.tracking_yaw);
                    let a = &mut self.anchors[side];
                    on_ceiling |= overhead(a.wall_normal);
                    if lead_surface.is_none_or(|(t,_)| a.seated > t) { lead_surface = Some((a.seated,a.wall_normal)); }
                    if !moving {
                        // Correct missed displacement after a physics tick or a
                        // blocked movement. Subtract the initial seating offset.
                        let err = sub3(sub3(a.wrist, hand_world), a.seat_error);
                        if len3(err) > 0.012 {
                            correction = v3_add(correction, v3_mul(err, (1.6 / len3(err)).min(7.5)));
                        }
                    }
                    if !(0.0..=0.12).contains(&dt) || a.stroke_age >= run::STROKE_WINDOW || dot3(a.stroke, world_pull) < -0.005 {
                        a.stroke = [0.; 3];
                        a.stroke_age = 0.;
                    }
                    a.stroke_age += dt;
                    a.stroke = v3_add(a.stroke, v3_mul(world_pull, dt));
                    if let Some(dir) = run_stroke(a.stroke, a.wall_normal, a.stroke_age) {
                        if now - a.seated > 0.14 && a.stroke_age >= 0.036 && len3(a.stroke) >= 0.105 {
                            start_run = Some(dir);
                            entry = (len3(a.stroke) / a.stroke_age).max(3.);
                        }
                    }
                    pull_vel = v3_add(pull_vel, world_pull);
                    avg_wall_n = v3_add(avg_wall_n, self.anchors[side].wall_normal);
                    self.anchors[side].prev_hand_track = cur_track;

                }
            } else if grip_held && blade_ok && snap.hand_valid[side] {
                if let Some(hit) = surfaces[side] {
                    let Some(blade) = blades[side].as_ref() else { continue };
                    let (wrist, rotation) = seated_wrist(snap.hand_world_pos[side], blade, hit);
                    self.upward_release[side]=f64::NEG_INFINITY;
                    self.anchors[side] = HandAnchor {
                        wrist,
                        rotation: super::qmul(rotation, snap.hand_world_rot[side]),
                        seat_error: sub3(wrist, snap.hand_world_pos[side]),
                        seated: now,
                        anchored: true,
                        wall_pos: hit.0,
                        wall_normal: hit.1,
                        prev_hand_track: snap.hand_track_pos[side],
                        scrape_haptic_at: now,
                        motion: ReleaseMotion::default(),
                        wall_seen: now,
                        blade_seen: now,
                        native: !blade.is_hybrid,
                        stroke: [0.; 3],
                        stroke_age: 0.,
                    chord_age: 0.,
                    };
                    anchored_count += 1;
                    lead_surface = Some((now,hit.1));
                    on_ceiling |= overhead(hit.1);
                    // Catch a wall during a running jump without also having to
                    // yank the controller sideways on the contact frame.
                    if airborne && !on_ceiling && self.flight.as_ref().is_none_or(|f| f.wall_jump) && self.mode == ClimbMode::None && (0.003..=0.080).contains(&dt) {
                        if let Some(prev) = prev_body {
                            let v = v3_mul(sub3(snap.body_origin, prev), 1. / dt);
                            let side_v = tangent_motion(v, hit.1);
                            if (2.25..=23.).contains(&len3(side_v)) && len3(v) < 26. {
                                entry = len3([v[0],v[1],0.]);
                                start_run = Some(norm3(side_v));
                            }
                        }
                    }
                    avg_wall_n = v3_add(avg_wall_n, hit.1);
                    if self.mode == ClimbMode::None {
                        self.climb_count += 1;
                    }
                    let mask = if side == 0 { 1 } else { 2 };
                    play_sound(player, "w_cyb_mantis_scrape_medium");
                    play_haptic(mask, 0.65, 30.0);
                }
            }
        }

        for (side, b) in CLIMBING.iter().enumerate() { b.store(self.anchors[side].anchored, Ordering::Release); }

        if anchored_count > 0 {
            let n = norm3(avg_wall_n);
            let inv = 1.0 / (anchored_count as f32);
            wall_credit(false);
            self.flight = None;
            let mut climb_v = v3_mul(v3_add(pull_vel, correction), inv);
            // At a seam let the newest plant choose the movement plane.
            // The old overhead hand can stay attached while the new one pulls up.
            let seam = on_ceiling && self.anchors.iter().any(|a| a.anchored && !overhead(a.wall_normal));
            let n = if seam { lead_surface.map_or(n, |(_,n)| n) } else { n };
            on_ceiling = overhead(n);
            self.wall_normal = n;
            let into = dot3(climb_v, n);
            let depth = if on_ceiling {
                self.anchors.iter().filter(|a| a.anchored && overhead(a.wall_normal)).fold(into,|v,a|{
                    ceiling_depth(v,dot3(sub3(snap.head_world,a.wall_pos),n),dot3(sub3(a.wrist,a.wall_pos),n))
                })
            } else if seam {
                0.
            } else {
                self.anchors.iter().filter(|a| a.anchored).fold(into, |speed, a| {
                    wall_depth(speed, dot3(sub3(snap.body_origin, a.wall_pos), n),
                        dot3(sub3(a.wrist, a.wall_pos), n))
                })
            };
            climb_v = sub3(climb_v, v3_mul(n, into));

            self.lip = None;
            if anchored_count == 2 || on_ceiling || seam {
                self.kick = None;
                close_kick();
            }
            // Don't demand a second hard stroke at the precise instant the
            // head clears the edge. Keep the probe tied to upward intent.
            if runner.is_none() && !seam && !on_ceiling && !continuing
                && (climb_v[2] > 0.22 || pull_vel[2] * inv > 0.18 || self.climb_velocity[2] > 0.4)
            {
                if let Some(point) = self.anchors.iter().filter(|a| a.anchored)
                    .map(|a| a.wall_pos).max_by(|a,b| a[2].total_cmp(&b[2]))
                {
                    if self.try_mantle(player, snap, point, n, grips, now) {
                        return heat_gain;
                    }
                }
            }

            // Decide between Wall Run (airborne lateral rush with single hand), Wall Slide (descending), or Cling/Climb.

            // Once a deliberate two-hand slide begins, ignore brief tracking
            // jitter. Pulling up or letting go of either grip still stops it.
            let recent_slide = self.mode == ClimbMode::Slide && now < self.slide_until;
            let request_slide = !seam && !on_ceiling && airborne && anchored_count == 2 && depth.abs() < 0.16 && len3(climb_v) < 0.22 && snap.head_fwd[2] < -0.35;
            if request_slide {
                self.slide_until = now + 0.085;
            }
            let two_hand_slide = request_slide || (recent_slide && anchored_count == 2 && climb_v[2] < 0.5);
            let lifting = self.anchors.iter().filter(|a| a.anchored).all(|a| a.motion.slide_peak.is_some());
            let slide = !seam && !on_ceiling && depth.abs() < 0.45 && (lifting || two_hand_slide) && !floor_under_feet(snap.body_origin);
            // Tapping trigger on the same plant must not refill the run
            // clock or replay takeoff. A real landing or release resets it.
            if !airborne {
                self.wall_run_elapsed = 0.;
            }
            let run = runner.and_then(|side| {
                if continuing {
                    return Some((side, self.wall_run_dir));
                }
                if let Some(dir) = start_run {
                    return Some((side, dir));
                }
                let a = &mut self.anchors[side];
                a.chord_age += dt;
                entry = 4.5;
                run::direction(side, n, snap.tracked_head_fwd, a.chord_age).map(|dir| (side, dir))
            });
            if let Some((side, dir)) = run {
                if !continuing {
                    self.run_count += 1;
                    self.wall_run_dir = dir;
                    self.run_entry = entry;
                    self.run_clearance = 0.05;
                    self.run_probe_at = now;
                }
                self.mode = ClimbMode::WallRun;
                self.drive_run(snap.body_origin, now);
                self.wall_run_elapsed += dt;
                heat_gain[side] += dt * 0.24;
            } else if slide {
                if self.mode != ClimbMode::Slide {
                    self.slide_count += 1;
                }
                self.mode = ClimbMode::Slide;
                self.climb_velocity = [0.;3];
                let cruise = slide_speed_mps(cfg.climb_slide_speed.load(Ordering::Relaxed));
                let descent = if two_hand_slide {
                    cruise
                } else {
                    cruise.min(climb_v[2].abs().max(2.5))
                };
                cvr_rig::vrik::roomscale_move::set_blade_traversal([climb_v[0] * 0.4, climb_v[1] * 0.4, -descent], false, true, 80);
                for side in 0..2 {
                    if self.anchors[side].anchored {
                        heat_gain[side] += dt * 0.36;
                        if now - self.anchors[side].scrape_haptic_at >= 0.11 {
                            self.anchors[side].scrape_haptic_at = now;
                            play_haptic(if side == 0 { 1 } else { 2 }, 0.48, 22.0);
                        }
                    }
                }
            } else {
                // Wall Cling & Climb!
                if self.mode != ClimbMode::Cling { self.climb_velocity = [0.;3]; }
                self.mode = ClimbMode::Cling;
                let climb_v = v3_add(climb_v, v3_mul(n, depth));
                let clamp_v = [
                    climb_v[0].clamp(-4.5, 4.5),
                    climb_v[1].clamp(-4.5, 4.5),
                    climb_v[2].clamp(-4.5, 5.2),
                ];
                let braking = self.climb_velocity[2] > 1.6 && clamp_v[2].abs() < 0.5;
                let rate = if braking { 22. } else { 45. };
                let weight = 1. - (-dt * rate).exp();
                self.climb_velocity = v3_add(self.climb_velocity, v3_mul(sub3(clamp_v,self.climb_velocity),weight));
                cvr_rig::vrik::roomscale_move::set_blade_traversal(self.climb_velocity, true, true, 90);
            }

            for (side, anchor) in self.anchors.iter_mut().enumerate() {
                if !anchor.anchored {
                    continue;
                }
                // A sliding contact follows the wall instead of stretching the arm back
                // to its initial point while the body is moving.
                if matches!(self.mode, ClimbMode::Slide | ClimbMode::WallRun) {
                    let delta = sub3(snap.hand_world_pos[side], anchor.wrist);
                    let travel = sub3(delta, v3_mul(anchor.wall_normal, dot3(delta, anchor.wall_normal)));
                    anchor.wrist = v3_add(anchor.wrist, travel);
                    anchor.wall_pos = v3_add(anchor.wall_pos, travel);
                }
                // Slide the rendered blade and wrist together, never the
                // physical grab point used for reach, release or wall tests.
                let mut pose=*anchor;
                if self.mode==ClimbMode::WallRun {
                    let t=(self.wall_run_elapsed/0.158).clamp(0.,1.);
                    let blend=t*t*(3.-2.*t);
                    let aim=v3_add(snap.head_world, v3_mul(self.wall_run_dir,-0.20));
                    let shift=sub3([aim[0],aim[1],aim[2]-0.46],anchor.wrist);
                    let slide=sub3(shift,v3_mul(anchor.wall_normal,dot3(shift,anchor.wall_normal)));
                    let delta=v3_mul(slide,blend*(0.28 / len3(slide).max(0.28)));
                    pose.wrist=v3_add(pose.wrist,delta);
                    pose.wall_pos=v3_add(pose.wall_pos,delta);
                }
                hold_pose(side, &pose, anchor.native, snap.hand_world_rot[side]);
            }
            self.no_fall_until = now + 1.25;
            NO_FALL_FX.store(true, Ordering::Release);
            WALL_AIR_RESET.store(true, Ordering::Release);
            TRAVERSAL_ACTIVE.store(true, Ordering::Release);
            return heat_gain;
        }

        // 5. Just released from wall -> evaluate Wall Jump or 360° Backflip!
        if released_any && matches!(self.mode, ClimbMode::Cling | ClimbMode::Slide | ClimbMode::WallRun) {
            if self.mode == ClimbMode::WallRun {
                self.wall_run_cooldown_until = now + WALL_RUN_COOLDOWN;
            }
            self.wall_run_elapsed = 0.0;
            if overhead(self.wall_normal) {
                push_speed = 0.;
            }
            let looking_back = dot3(snap.head_fwd, self.wall_normal) > 0.35;
            if self.mode != ClimbMode::WallRun && cfg.climb_backflip.load(Ordering::Relaxed) && push_speed >= 2.3 && looking_back {
                self.start_backflip(player, self.wall_normal, now);
                return heat_gain;
            }
            let flight = if self.mode == ClimbMode::WallRun && push_speed >= 1.65 {
                Some(aim_kick(wall_kick(self.wall_normal,self.wall_run_dir,self.climb_velocity),
                    self.wall_normal, self.wall_run_dir, snap.tracked_head_fwd))
            } else if push_speed >= 1.65 && !overhead(self.wall_normal) {
                climb_launch(release_pull,self.wall_normal,self.climb_velocity,paired_up(self.upward_release,now)).or_else(|| {
                    // A fast push or pull normal to the wall can kick off.
                    // Tangential tremor and lifting the hand cannot boost V.
                    (dot3(release_pull,self.wall_normal).abs() >= 1.65 && release_pull[2].abs() < 1.28).then(|| {
                        let mut launch = v3_mul(self.wall_normal,5.207);
                        launch[2] = 4.382;
                        Flight { entry: self.climb_velocity, launch, time: 0., gravity: 13.8, wall_jump: false }
                    })
                })
            } else { None };
            if let Some(f)=flight {
                if crate::mechanics::melee::melee_trace_on(){cvr_host::log!("[traverse] release paired={} v={:?}\n",paired_up(self.upward_release,now),f.launch);}
                self.kick=None;
                close_kick();
                if f.launch[2] > 1. && release_pull[2]>=1.28 && self.mode==ClimbMode::Cling {
                    if let Some(a)=self.anchors.iter().filter(|a|now-a.wall_seen<0.16 && !overhead(a.wall_normal)).max_by(|a,b|a.seated.total_cmp(&b.seated)) {
                        self.lip=Some((a.wall_pos,a.wall_normal,now+0.72));
                    }
                }
            }
            self.upward_release=[f64::NEG_INFINITY;2];
            wall_credit(flight.as_ref().is_some_and(|f| f.wall_jump));
            self.flight = flight;
            self.climb_velocity = [0.;3];
            if self.flight.is_some() {
                self.jump_count += 1;
                WALL_AIR_RESET.store(true, Ordering::Release);
                self.no_fall_until = now + 1.5;
                play_sound(player, "lcm_player_jump");
                play_haptic(3, 0.55, 25.0);
            } else {
                cvr_rig::vrik::roomscale_move::clear_blade_traversal();
            }
            self.mode = ClimbMode::None;
        }

        if let Some((point, n, deadline)) = self.lip {
            if now > deadline || self.flight.is_none() {
                self.lip = None;
            } else if self.try_mantle(player, snap, point, n, grips, now) {
                return heat_gain;
            }
        }
        if let Some(flight) = self.flight.as_mut() {
            let landed = flight.wall_jump && flight.time > 0.12
                && (!airborne || (flight.time * flight.gravity >= flight.launch[2] && floor_under_feet(snap.body_origin)));
            if !landed && airborne && flight.wall_jump && AIR_PRESSED.swap(false,Ordering::AcqRel)
                && AIR_CREDIT.swap(false,Ordering::AcqRel) {
                repeat_jump(flight);
                WALL_AIR_RESET.store(false, Ordering::Release);
                AIR_SPENT.store(true, Ordering::Release);
                self.no_fall_until = now + 1.5;
                self.jump_count += 1;
                play_sound(player,"lcm_player_double_jump");
                play_haptic(3,0.53,24.);
                if crate::mechanics::melee::melee_trace_on() {
                    cvr_host::log!("[traverse] air jump after wall kick v={:?}\n", flight.launch);
                }
            }
            if let Some(v) = flight.step(dt).filter(|_| !landed) {
                cvr_rig::vrik::roomscale_move::set_blade_traversal(v,true,true,65);
                NO_FALL_FX.store(true,Ordering::Release);
                TRAVERSAL_ACTIVE.store(true,Ordering::Release);
                return heat_gain;
            }
            self.flight = None;
            wall_credit(false);
            cvr_rig::vrik::roomscale_move::clear_blade_traversal();
        }

        // 6. Check Aerial Dive initiation when airborne (strictly gated off during MeleeLeap or Finishers!).
        if airborne
            && cfg.air_dive_enabled.load(Ordering::Relaxed)
            && !crate::mechanics::melee::is_leap_movement(player)
            && !crate::mechanics::vr_perks::finisher_action_active()
        {
            self.check_air_dive_entry(player, snap, blades, grips, now);
        } else {
            self.dive.aiming = false;
        }

        if self.mode == ClimbMode::None && now >= self.no_fall_until && self.no_fall_until > 0.0 {
            self.no_fall_until = 0.0;
            WALL_AIR_RESET.store(false, Ordering::Release);
        }
        NO_FALL_FX.store(now < self.no_fall_until, Ordering::Release);
        TRAVERSAL_ACTIVE.store(self.mode != ClimbMode::None, Ordering::Release);
        heat_gain
    }

    fn try_mantle(&mut self, player: &Handle, snap: &HandWorldSnapshot,
        point: [f32; 3], n: [f32; 3], grips: [f32; 2], now: f64) -> bool {
        if now < self.probe_at || n[2].abs() > 0.45 { return false; }
        self.probe_at = now + 0.03;
        let into = norm3([-n[0], -n[1], 0.]);
        let Some(goal) = Self::ledge_goal(snap.body_origin, point, into) else { return false };
        let delta = sub3(goal, snap.body_origin);
        let Some(velocity) = mantle_step(delta, into).filter(|_| len3(delta) < 3.65) else { return false };
        if crate::mechanics::melee::melee_trace_on() {
            cvr_host::log!("[traverse] mantle released={} delta={:?}\n", self.lip.is_some(), delta);
        }
        self.release_all_holds();
        wall_credit(false);
        self.flight = None;
        self.kick = None;
        close_kick();
        self.lip = None;
        self.grip_latch = grips.map(|v| v >= 0.32);
        self.upward_release = [f64::NEG_INFINITY; 2];
        self.climb_velocity = [0.; 3];
        self.mantle_count += 1;
        self.mode = ClimbMode::Mantle;
        self.mantle_remaining = 1.95;
        self.mantle_goal = goal;
        self.mantle_dir = into;
        self.wall_run_elapsed = 0.;
        self.no_fall_until = now + 2.1;
        cvr_rig::vrik::roomscale_move::set_blade_traversal(velocity, true, true, 80);
        play_sound(player, "lcm_player_climb");
        play_haptic(3, 0.55, 26.0);
        NO_FALL_FX.store(true, Ordering::Release);
        TRAVERSAL_ACTIVE.store(true, Ordering::Release);
        true
    }

    fn ledge_goal(feet: [f32; 3], point: [f32; 3], into: [f32; 3]) -> Option<[f32; 3]> {
        let dist = dot3(sub3(point, feet), into);
        if !(0.10..1.90).contains(&dist) { return None; }
        let sq = crate::mechanics::game_system("GetSpatialQueriesSystem");
        if sq.is_null() { return None; }
        let mut tr = super::TraceHit::default();
        let cast = |a, b, t: &mut super::TraceHit| {
            super::raycast_method(&sq, a, b, "Static", false, false, t, "SyncRaycastByCollisionGroup")
        };
        // Probe past the wall from the capsule, even when leaning over it.
        // A full-height downcast also finds a lip already below the waist.
        let start = v3_add(feet, [0., 0., 2.40]);
        let end = v3_add(start, v3_mul(into, dist + 0.56));
        if cast(start, end, &mut tr) || !cast(end, sub3(end, [0., 0., 2.58]), &mut tr)
            || tr.normal[2] < 0.65 || tr.pos[2] < point[2] - 0.12 { return None; }
        let goal = v3_add(tr.pos, [0., 0., 0.14]);
        // Require landing support at both feet and headroom for the rise
        // and the crossing. Do not mantle railings or enter an overhang.
        let across = [-into[1], into[0], 0.];
        for side in [-0.18, 0.18] {
            let foot = v3_add(goal, v3_add(v3_mul(across, side), [0., 0., 0.08]));
            if !cast(foot, sub3(foot, [0., 0., 0.44]), &mut tr) || tr.normal[2] < 0.6 { return None; }
        }
        let top = v3_add(goal, [0., 0., 1.85]);
        let high = [feet[0], feet[1], top[2]];
        let front = [feet[0], feet[1], goal[2]];
        if cast(v3_add(feet, [0., 0., 1.36]), high, &mut tr) || cast(high, top, &mut tr)
            || cast(front, goal, &mut tr) || cast(goal, top, &mut tr) { return None; }
        Some(goal)
    }

    fn check_air_dive_entry(
        &mut self,
        player: &Handle,
        snap: &HandWorldSnapshot,
        blades: &[Option<BladeGeom>; 2],
        grips: [f32; 2],
        now: f64,
    ) {
        if snap.head_fwd[2] > -0.45 {
            self.dive.aiming = false;
            return;
        }
        // Check downward thrust velocity on either open blade.
        let plunging = blades.iter().enumerate().any(|(side, blade)| {
            snap.hand_valid[side] && grips[side] >= 0.55 && blade.is_some_and(|b| b.vel[2] <= -2.1 && b.speed >= 2.2)
        });
        if !plunging {
            self.dive.aiming = true;
            return;
        }
        // Raycast downward along gaze cone to verify sufficient drop height (>= 2.2 m).
        let sq = crate::mechanics::game_system("GetSpatialQueriesSystem");
        if sq.is_null() {
            return;
        }
        let ray_dir = norm3([snap.head_fwd[0], snap.head_fwd[1], snap.head_fwd[2].min(-0.55)]);
        let end = v3_add(snap.head_world, v3_mul(ray_dir, 22.0));
        let mut tr = super::TraceHit::default();
        // Preserve direct targeting of a visible enemy. A self-hit at the
        // start of the gaze ray must not mask the ground below the player.
        let hit = super::raycast_preset(&sq, snap.head_world, end, "Bullet logic", false, &mut tr);
        let self_hit =
            hit && !tr.entity.is_null() && crate::mechanics::melee::entity_id(&tr.entity) == crate::mechanics::melee::entity_id(player);
        if (!hit || self_hit)
            && !super::raycast_method(
                &sq,
                snap.head_world,
                end,
                "Static",
                false,
                false,
                &mut tr,
                "SyncRaycastByCollisionGroup",
            )
        {
            return;
        }
        let npc = !tr.entity.is_null() && r::is_a(&tr.entity, "NPCPuppet");
        if !tr.pos.iter().all(|x| x.is_finite()) || (!npc && tr.normal[2] < 0.45) {
            return;
        }
        let drop_z = snap.body_origin[2] - tr.pos[2];
        if drop_z < DIVE_MIN_HEIGHT {
            return;
        }
        self.mode = ClimbMode::AirDive;
        self.dive = DiveState {
            aiming: false,
            diving: true,
            target_pos: tr.pos,
            target_npc: if npc {
                WeakHandle::from_handle(&tr.entity)
            } else {
                WeakHandle::null()
            },
            target_eid: if npc { crate::mechanics::melee::entity_id(&tr.entity) } else { 0 },
            started_at: now,
        };
        self.dive_count += 1;
        self.no_fall_until = now + 3.0;
        NO_FALL_FX.store(true, Ordering::Release);
        TRAVERSAL_ACTIVE.store(true, Ordering::Release);
        play_sound(player, "w_cyb_mantis_whoosh_fast");
        play_haptic(3, 0.72, 35.0);
    }

    fn tick_air_dive(
        &mut self,
        player: &Handle,
        snap: &HandWorldSnapshot,
        airborne: bool,
        _dt: f32,
        now: f64,
    ) {
        let delta = sub3(self.dive.target_pos, snap.body_origin);
        let dist = len3(delta);
        let timed_out = now - self.dive.started_at > 1.6;
        if !airborne || dist <= 1.25 || timed_out {
            // Landing impact!
            cvr_rig::vrik::roomscale_move::clear_blade_traversal();
            // A blocked or timed-out plunge must not deal damage through a wall.
            if dist <= 1.25 {
                self.impact_count += 1;
                self.deliver_dive_impact(player, self.dive.target_pos, now);
            }
            self.mode = ClimbMode::None;
            self.dive = DiveState::default();
            self.no_fall_until = now + 0.6;
            TRAVERSAL_ACTIVE.store(false, Ordering::Release);
            return;
        }
        let dir = norm3(delta);
        cvr_rig::vrik::roomscale_move::set_blade_traversal(v3_mul(dir, DIVE_SPEED), true, true, 80);
        NO_FALL_FX.store(true, Ordering::Release);
        TRAVERSAL_ACTIVE.store(true, Ordering::Release);
    }

    fn deliver_dive_impact(&self, player: &Handle, impact_pos: [f32; 3], now: f64) {
        play_sound(player, "w_melee_katana_impact_block");
        play_sound(player, "lcm_player_land_heavy");
        play_haptic(3, 1.0, 65.0);
        super::spawn_fx_simple(
            "base\\fx\\weapons\\impacts\\concrete\\melee\\imp_concrete_decal_katana.effect",
            impact_pos,
            [0.0, 0.0, 1.0],
        );

        let direct = self.dive.target_npc.lock();
        if !direct.is_null() && !r::b(&direct, "IsDead", &[]) {
            fire_dive_attack(player, &direct, impact_pos, now);
        }

        // Radial knockback/impact to nearby hostile NPCs within `DIVE_AOE_RADIUS`.
        let enemies = crate::mechanics::melee::npcs(player, DIVE_AOE_RADIUS as f64);
        for npc in enemies {
            if !r::is_a(&npc, "NPCPuppet") || r::b(&npc, "IsDead", &[]) {
                continue;
            }
            let tid = crate::mechanics::melee::entity_id(&npc);
            if tid == self.dive.target_eid {
                continue;
            }
            if let Ok(pos) = crate::mechanics::belt::m::<[f32; 4]>(&npc, "GetWorldPosition", &[]) {
                if len3(sub3([pos[0], pos[1], pos[2]], impact_pos)) <= DIVE_AOE_RADIUS {
                    fire_dive_attack(player, &npc, [pos[0], pos[1], pos[2] + 1.0], now);
                }
            }
        }
    }
}

fn fire_dive_attack(player: &Handle, target: &Handle, hit_pos: [f32; 3], now: f64) {
    let attack = super::create_game_effect_attack("MantisBladesAttacks.MantisBladesStrongAttack1", player, None);
    if attack.is_null() {
        return;
    }
    register_dive_attack(attack.instance as usize, crate::mechanics::melee::entity_id(target), now);
    let effect = rt::obj(&attack, "PrepareAttack", &[A::H(player)]);
    if effect.is_null() {
        return;
    }
    let Some(shared) = rt::call(&effect, "GetSharedData", &[]) else { return };
    let defs = super::effect_shared_defs();
    if defs.is_null() {
        return;
    }
    let sptr = shared.as_ptr().cast();
    super::ed_set_variant(sptr, &defs, "attack", &attack);
    super::ed_set_vec4(sptr, &defs, "box", [0.45, 0.45, 0.45, 0.0]);
    super::ed_set_f32(sptr, &defs, "duration", 0.08);
    super::ed_set_vec4(sptr, &defs, "position", [hit_pos[0], hit_pos[1], hit_pos[2] + 0.25, 1.0]);
    super::ed_set_quat_from_dir(sptr, &defs, "rotation", [0.0, 0.0, -1.0]);
    super::ed_set_vec4(sptr, &defs, "forward", [0.0, 0.0, -1.0, 0.0]);
    super::ed_set_f32(sptr, &defs, "range", 0.90);
    super::ed_set_bool(sptr, &defs, "meleeCleave", false);
    super::ed_set_bool(sptr, &defs, "playerOwnedWeapon", true);
    let _ = r::b(&attack, "StartAttack", &[]);
}

// ------------------------------------------------------------------ Script Hooks (LocomotionAir & FallEvents)

/// `LocomotionAirEvents.OnUpdate` (Override):
/// 1. Resets `currentNumberOfJumps = 1` on wall-jump / backflip so the player gets a fresh air jump.
/// 2. Suppresses fall wind/VFX and landing impact speed while wall-clinging, wall-sliding, wall-running, or diving.
pub fn on_locomotion_air_update(call: &mut Call) {
    let sc = call.arg_handle(1);
    let si = call.arg_handle(2);
    jump_input(&si);
    if !sc.is_null() {
        let reset = WALL_AIR_RESET.swap(false, Ordering::AcqRel);
        let spent = AIR_SPENT.swap(false, Ordering::AcqRel);
        if spent || reset {
            rt::call(&sc, "SetPermanentIntParameter", &[A::Name(CName::hashed("currentNumberOfJumps").0),
                A::N(if reset {1.0} else {2.0}), A::B(true)]);
        }
    }
    if NO_FALL_FX.load(Ordering::Acquire) && !sc.is_null() && !si.is_null() {
        let this = call.this();
        rt::call(&this, "ResetFallingParameters", &[A::H(&sc)]);
        rt::call(&sc, "SetPermanentFloatParameter", &[A::Name(CName::hashed("ImpactSpeed").0), A::N(0.0), A::B(true)]);
        rt::call(&sc, "SetPermanentFloatParameter", &[A::Name(CName::hashed("InAirDuration").0), A::N(0.0), A::B(true)]);
        if let Some(owner) = rt::field(&si, "executionOwner").map(|v| v.handle()).filter(|h| !h.is_null()) {
            rt::static_call("GameObjectEffectHelper", "StopEffectEvent", &[A::H(&owner), A::Name(CName::hashed("falling").0)]);
            rt::static_call("GameObjectEffectHelper", "BreakEffectLoopEvent", &[A::H(&owner), A::Name(CName::hashed("falling").0)]);
            rt::static_call("GameObjectEffectHelper", "StopEffectEvent", &[A::H(&owner), A::Name(CName::hashed("Player_falling_wind_loop").0)]);
            play_sound(&owner, "lcm_falling_wind_loop_end");
        }
        call.skip();
        return;
    }
    call.original();
}

/// `FallEvents.OnEnter` (After): immediately silence falling wind/VFX if climbing/diving.
pub fn on_fall_enter(call: &mut Call) {
    if !NO_FALL_FX.load(Ordering::Acquire) {
        return;
    }
    let si = call.arg_handle(1);
    if let Some(owner) = rt::field(&si, "executionOwner").map(|v| v.handle()).filter(|h| !h.is_null()) {
        rt::static_call("GameObjectEffectHelper", "StopEffectEvent", &[A::H(&owner), A::Name(CName::hashed("falling").0)]);
        rt::static_call("GameObjectEffectHelper", "BreakEffectLoopEvent", &[A::H(&owner), A::Name(CName::hashed("falling").0)]);
        play_sound(&owner, "lcm_falling_wind_loop_end");
    }
}

/// `LocomotionAirDecisions.{ToHardLand, ToVeryHardLand, ToDeathLand}` (Override): prevent fall damage during traversal.
pub fn on_to_hard_land(call: &mut Call) {
    if NO_FALL_FX.load(Ordering::Acquire) {
        call.set_result_bool(false);
        return;
    }
    call.original();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jump_button_from_either_wall_keeps_forward_speed() {
        assert_eq!(WALL_RUN_MAX_SECS, 3.52);
        for sign in [-1., 1.] {
            let kick = wall_kick([sign,0.,0.],[0.,1.,0.],[0.,10.,-3.]);
            assert_eq!(kick.launch, [sign*7.8105,12.032,6.573]);
        }
    }

    #[test]
    fn kick_follows_head_on_either_side_without_driving_through_the_wall() {
        for sign in [-1.,1.] {
            let wall = [sign, 0., 0.];
            let run = [0.,1.,0.];
            let initial = wall_kick(wall,run,[0.,11.,-1.]);
            let speed = len3([initial.launch[0],initial.launch[1],0.]);
            for angle in -180..=180 {
                let a = (angle as f32).to_radians();
                let gaze = [sign*a.cos(), a.sin(), 0.];
                let kick = aim_kick(initial,wall,run,gaze);
                let flat = [kick.launch[0],kick.launch[1],0.];
                assert!((len3(flat)-speed).abs()<0.001);
                assert!(dot3(flat,wall)>=speed*0.249);
                if dot3(gaze,wall)>=0.25 { assert!(dot3(norm3(flat),gaze)>0.999); }
                if gaze[1] < -0.19 {assert!(flat[1]<0.);}
            }
            for gaze in [[0.,0.,1.],[0.,0.,0.],[f32::NAN,1.,0.]] {
                assert_eq!(aim_kick(initial,wall,run,gaze).launch,initial.launch);
            }
            let high = aim_kick(initial,wall,run,[0.,0.8,0.6]);
            let low = aim_kick(initial,wall,run,[0.,0.8,-0.6]);
            assert!(high.launch[2]>initial.launch[2] && low.launch[2]<initial.launch[2]);
        }
    }
    #[test]
    fn aiming_inward_banks_the_kick_instead_of_flattening_every_angle() {
        for sign in [-1., 1.] {
            let wall = [sign, 0., 0.];
            let dir = [0., 1., 0.];
            let initial = wall_kick(wall, dir, [0., 10., 0.]);
            for side in [-0.6, 0.6] {
                let kick = aim_kick(initial, wall, dir, [-sign * 0.8, side, 0.]);
                let heading = norm3([kick.launch[0], kick.launch[1], 0.]);
                assert!(dot3(heading, [sign * 0.8, side, 0.]) > 0.999);
            }
        }
    }

    #[test]
    fn second_press_renews_height_without_erasing_kick() {
        for hz in [30, 45, 72, 90, 144] {
            let dt = 1./hz as f32;
            let mut f = wall_kick([1.,0.,0.],[0.,1.,0.],[0.,10.,-3.]);
            for _ in 0..(hz*3/5) { f.step(dt).unwrap(); }
            let v = f.step(dt).unwrap();
            assert!(v[2] < 0.);
            repeat_jump(&mut f);
            let boost = f.step(dt).unwrap();
            assert!(boost[2]>6.);
            assert_eq!(&v[..2], &boost[..2]);
        }
    }

    #[test]
    fn running_plane_turns_without_crossing_a_corner_or_skipping_a_gap() {
        let feet = [0.55, 15., 0.];
        let plant = [0., 0., 1.];
        let old = [1., 0., 0.];
        let bend = [0.8660254, 0.5, 0.];
        let (at,n) = run_plane(feet,plant,old,[0.,1.,0.],[0.,15.,0.9],bend).unwrap();
        assert!((dot3(sub3(at,[0.,15.,0.]),n)).abs()<1e-4);
        assert!(dot3(norm3(tangent_motion([0.,1.,0.],n)),[0.,1.,0.])>0.85);
        for other in [[-1.,0.,0.],[0.,1.,0.],[0.,0.,1.],[0.8,0.,0.6]] {
            assert!(run_plane(feet,plant,old,[0.,1.,0.],[0.,15.,0.9],other).is_none());
        }
        assert!(run_plane(feet,plant,old,[0.,1.,0.],[-0.7,15.,0.9],old).is_none());
    }
    #[test]
    fn kick_arc_and_wall_gaps_are_rate_independent() {
        for hz in [24,30,45,60,72,90,120,144,240] {
            let dt = 1. / hz as f32;
            for sign in [-1.,1.] {
                let mut f = wall_kick([sign,0.,0.],[0.,1.,0.],[0.,10.,-3.]);
                let mut pos = [0.;3];
                let mut peak = 0.0_f32;
                while let Some(v) = f.step(dt) {
                    pos = v3_add(pos,v3_mul(v,dt));
                    peak = peak.max(pos[2]);
                    assert!(f.time < 1.01);
                }
                assert!((7.40..7.82).contains(&(sign*pos[0])));
                assert!((11.4..12.0).contains(&pos[1]));
                assert!((1.55..1.58).contains(&peak));
                assert!(pos[2].abs() < 0.31);
            }
        }
        assert!(run_contact(0.8, 0.195));
        assert!(!run_contact(0.8, 0.205));
        assert!(!run_contact(1.40, 0.01));
        assert!(!run_contact(-0.10, 0.01));
    }

    #[test]
    fn paired_pull_only_doubles_vertical_launch_and_preserves_apex() {
        assert!(paired_up([1.,1.12],1.12));
        assert!(!paired_up([1.,1.16],1.16));
        assert!(!paired_up([f64::NEG_INFINITY,1.],1.));
        for speed in [1.65, 2.5, 4., 8.] {
            let launch = |both| climb_launch([1.,-0.12,speed], [0.,-1.,0.], [0.,0.,1.], both).unwrap();
            let [x,y,z] = launch(false).launch;
            assert_eq!(launch(true).launch, [x,y,2.*z]);
            let apex = |hz: f32| {
                let mut f = launch(true);
                let mut pos = 0f32;
                let mut peak = 0f32;
                while let Some(v) = f.step(1./hz) {
                    pos += v[2]/hz;
                    peak = peak.max(pos);
                }
                peak
            };
            for hz in [30.,45.,60.,72.,90.,120.,144.,240.] {
                assert!((apex(hz)-apex(180.)).abs() < 0.004);
            }
        }
    }

    #[test]
    fn staggered_second_release_keeps_only_a_recent_stationary_endpoint() {
        for hz in [30,45,60,72,90,120,144] {
            let mut m = ReleaseMotion::default();
            let mut last = [0.;3];
            for i in 0..=hz {
                last[1] = 1.6 - (i as f32/hz as f32 - 0.875).max(0.)*3.5;
                m.sample(last, i as f64/hz as f64);
            }
            assert_eq!(m.sample(last, 1.13), 0.);
            assert!(m.paired_speed(1.13, 0.) > 3.);
            assert_eq!(m.paired_speed(1.24, 0.),0.);
            last[0] += 0.09;
            m.sample(last, 1.14);
            assert_eq!(m.paired_speed(1.14, 0.),0.);
        }
    }

    #[test]
    fn running_from_a_low_jump_has_time_to_finish() {
        for hz in [24,30,45,60,72,90,120,144,240] {
            let mut height = 0.50;
            let mut distance = 0.;
            for i in 0..(WALL_RUN_MAX_SECS * hz as f32).ceil() as u32 {
                let v = run_velocity([0.,1.,0.],[1.,0.,0.],3.2,i as f32/hz as f32);
                height += v[2]/hz as f32;
                distance += v[1]/hz as f32;
                assert!(height > 0.0 && height < 2.4);
            }
            assert!(distance > 30.);
        }
    }

    #[test]
    fn ceiling_can_pull_in_and_push_out_without_crossing_plane() {
        assert_eq!(ceiling_depth(-1.,0.54,0.25),-1.);
        assert_eq!(ceiling_depth(1.,0.54,0.25),1.);
        assert_eq!(ceiling_depth(-1.,0.22,0.25),0.);
        assert_eq!(ceiling_depth(1.,1.05,0.25),0.);
        for hz in [24.,45.,60.,72.,90.,120.] {
            let mut gap = 0.65;
            for _ in 0..120 { gap += ceiling_depth(-4.,gap,0.25)/hz; }
            assert!((0.21999..0.221).contains(&gap));
        }
    }

    #[test]
    fn cyberfall_scaled_wall_samples_and_entry_momentum() {
        for (frame, speed, z) in [(1,3.16228,6.35),(10,5.0475,4.1456),(40,8.0876,1.0743),(90,9.2207,-0.8417),(150,9.3819,-2.7203)] {
            let t = (frame-1) as f32 /90.;
            let [x,y,_] = run_velocity([0.,1.,0.],[1.,0.,0.],10f32.sqrt(),t);
            let v = run_velocity([0.,1.,0.],[1.,0.,0.],10f32.sqrt(),if t > 0.71 { t + 1.76 } else { t })[2];
            let scaled = speed + 9.398 * 0.2 * (1. - (-3.6*t).exp());
            assert!((x+1.5).abs()<0.002 && (y-scaled).abs()<0.002 && (v-z).abs()<0.002);
        }
        assert_eq!(run_velocity([0.,-1.,0.],[1.,0.,0.],16.,0.9)[1], -16.);
    }

    #[test]
    fn wall_depth_preserves_push_and_pull_without_forcing_drift() {
        for speed in [-0.75, 0., 0.75] {
            assert_eq!(wall_depth(speed, 0.78, 0.38), speed);
        }
        assert_eq!(wall_depth(-4., 0.39, 0.36), 0.);
        assert_eq!(wall_depth(4., 1.21, 0.36), 0.);
        assert!(wall_depth(-1., 1.21, 0.36) < 0.);
        assert!(wall_depth(1., 0.39, 0.36) > 0.);
        assert_eq!(wall_depth(f32::NAN, 0.9, 0.4), 0.);
    }

    #[test]
    fn climb_release_scales_with_direction_speed_and_time() {
        let n = [0.,-1.,0.];
        for down in [0.,-0.5,-1.2,1.,6.] {
            assert!(fling(tracking_pull([0.,down,0.],0.),n,[0.;3]).is_none());
        }
        let mut prior = 0.;
        for speed in [1.7, 2.3, 3.4, 4.6] {
            let pull = tracking_pull([0.,-speed,0.],0.);
            assert!(fling(pull,[0.,0.,-1.],[0.;3]).is_none());
            let flight = fling(pull,n,[0.;3]).unwrap();
            assert!(flight.launch[2]>prior);
            prior = flight.launch[2];
            for hz in [24,30,45,60,72,90,120,165,240] {
                let mut f = flight;
                let mut peak = 0f32;
                let mut z = 0.;
                let mut prev = 9.;
                while let Some(vel) = f.step(1./hz as f32) {
                    if f.time > 0.076 + 2. / hz as f32 {
                        assert!(vel[2] < prev);
                    } else if prev < 9. {
                        assert!((vel[2]-prev).abs() < 150. / hz as f32);
                    }
                    prev = vel[2];
                    z += vel[2] / hz as f32;
                    peak = peak.max(z);
                }
                let expected = prior * prior / (2. * flight.gravity) - 0.038 * prior;
                assert!((peak - expected).abs() < 0.008);
            }
        }
    }

    #[test]
    fn can_hang_but_never_run_on_a_ceiling() {
        for n in [[0., 0., -1.], [0.6, 0., -0.8]] {
            assert!(climb_surface(n) && overhead(n));
            assert!(run_stroke([0., 0.15, 0.], n, 0.075).is_none());
        }
        for n in [[0., 0., 1.], [0.; 3], [f32::NAN, 0., 0.]] {
            assert!(!climb_surface(n));
        }
        for dir in [-1., 1.] {
            let n = [dir, 0., 0.];
            assert!(climb_surface(n));
            for dt in [0.04, 0.06, 0.10] {
                assert_eq!(run_stroke([0., dir * 0.12, 0.02], n, dt), Some([0., dir, 0.]));
                for p in [[0., 0.02, 0.], [0.14, 0., 0.], [0., 0.13, 0.26]] {
                    assert!(run_stroke(p, n, dt).is_none());
                }
            }
        }
    }
    #[test]
    fn backflip_hermite_starts_zero_ends_tau_smoothly() {
        assert!((backflip_hermite_rad(0.0)).abs() < 1e-6);
        assert!((backflip_hermite_rad(0.5) - std::f32::consts::PI).abs() < 1e-5);
        assert!((backflip_hermite_rad(1.0) - TAU).abs() < 1e-5);
        // Zero derivative at start and end -> monotonic acceleration/deceleration.
        assert!(backflip_hermite_rad(0.1) < backflip_hermite_rad(0.5) * 0.1);
        assert!(backflip_hermite_rad(0.9) > TAU - backflip_hermite_rad(0.5) * 0.1);
    }

    #[test]
    fn deliberate_slide_rejects_jitter_and_duplicate_frames() {
        for hz in [45, 54, 72, 90, 108, 120, 144] {
            for tracking in [30, hz] {
                let mut motion = ReleaseMotion::default();
                let mut entered = false;
                for i in 0..=hz {
                    let time = i as f64 / hz as f64;
                    let seconds = (i * tracking / hz) as f32 / tracking as f32;
                    let y = 1.1 + 0.15 * seconds.min(0.5) + (seconds - 0.5).max(0.0) * 1.2;
                    motion.sample([0., y, 0.], time);
                    let sliding = motion.slide_peak.is_some();
                    if seconds <= 0.5 {
                        assert!(!sliding);
                    }
                    if entered {
                        assert!(sliding, "{hz} Hz, tracking {tracking}, {time}");
                    }
                    entered |= sliding;
                }
                assert!(entered);
                motion.sample([0., 1.74, 0.], 1.012);
                assert!(motion.slide_peak.is_none());

                let mut jump = ReleaseMotion::default();
                for i in 0..=hz {
                    jump.sample([0., if i < hz / 2 { 1.1 } else { 1.21 }, 0.], i as f64 / hz as f64);
                    assert!(jump.slide_peak.is_none());
                }
            }
        }
    }

    #[test]
    fn slide_speed_maps_full_bp151_range() {
        assert!((slide_speed_mps(0) - 2.5).abs() < 1e-5);
        assert!((slide_speed_mps(55) - 6.625).abs() < 1e-4);
        assert!((slide_speed_mps(100) - 10.0).abs() < 1e-5);
    }

    #[test]
    fn release_speed_survives_duplicate_controller_frames() {
        for hz in [24, 30, 45, 60, 72, 80, 90, 120, 144, 165, 240] {
            let mut motion = ReleaseMotion::default();
            for i in 0..hz {
                let now = i as f64 / hz as f64;
                let z = (now - 0.9).max(0.) as f32 * 4.;
                motion.sample([0., 0., z], now);
            }
            let last = motion.history[(motion.index + 23) % 24].0;
            assert!(motion.sample(last, 1.0) > 1.65, "{hz}");
            assert_eq!(motion.sample(last, 1.15), 0.0);
        }
    }

    #[test]
    fn late_grip_edge_preserves_flip_speed_only_for_a_recent_push() {
        for hz in [24, 30, 36, 45, 60, 72, 90, 120, 144, 240] {
            let mut motion = ReleaseMotion::default();
            for i in -hz..=0 {
                let t = i as f64 / hz as f64;
                let position = (0.325 + 4.3 * t).max(0.0) as f32;
                motion.sample([position, 0., 0.], t);
            }
            for ms in [17, 37, 50, 66, 80] {
                assert!(motion.sample([0.325, 0., 0.], ms as f64 / 1000.) >= 2.3, "{hz} Hz, {ms} ms");
            }
            let mut warp = motion;
            assert_eq!(warp.sample([1.8, 0., 0.], 0.069), 0.);
            assert_eq!(motion.sample([0.325, 0., 0.], 0.125), 0.);
        }
    }

    #[test]
    fn hitch_requires_a_tracked_deployed_blade_in_reach_with_grip_held() {
        assert!(can_resume_hold(true, true, 0.71, 0.15));
        assert!(!can_resume_hold(false, true, 0.71, 0.15));
        assert!(!can_resume_hold(true, false, 0.71, 0.15));
        assert!(!can_resume_hold(true, true, 0.10, 0.15));
        assert!(!can_resume_hold(true, true, 0.71, 0.90));
        assert!(!can_resume_hold(true, true, f32::NAN, 0.15));
        assert!(!can_resume_hold(true, true, 0.71, f32::NAN));
    }

    #[test]
    fn release_does_not_launch_on_tremor_or_tracking_warp() {
        let mut m = ReleaseMotion::default();
        for n in 0..900 {
            let jitter = if n % 2 == 0 { 0.015 } else { -0.015 };
            let z = if n < 450 { 0.0 } else { 1.8 };
            assert_eq!(m.sample([jitter, 0., z], n as f64 / 90.), 0.);
        }
    }

    #[test]
    fn lift_clears_lip_before_moving_inward() {
        for hz in [24, 45, 60, 90, 120, 144] {
            for height in [0.95, 1.45, 1.95, 2.16] {
                let mut delta = [1.62, 0., height];
                for _ in 0..hz * 5 / 4 {
                    let Some(v) = mantle_step(delta, [1., 0., 0.]) else { break };
                    if delta[2] > 0.025 {
                        assert_eq!(v[0], 0.);
                    }
                    delta = sub3(delta, v3_mul(v, 1.0 / hz as f32));
                }
                assert!(delta[2] <= 0.025 && delta[0] <= 0.045, "{hz} {height} {delta:?}");
            }
        }
    }
}
