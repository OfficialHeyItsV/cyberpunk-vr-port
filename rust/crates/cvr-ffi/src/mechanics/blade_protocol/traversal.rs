//! Blade Protocol 1.5.1 Traversal:
//! - Wall Cling, Wall Climb, Wall Slide (cruise speed `2.5..10.0 m/s`), Wall Run (`2.1 s`, `0.55 s` cooldown),
//!   Ledge Mantle, Wall Jump (resets double-jump in `LocomotionAirEvents` & suppresses hard-land/fall FX),
//! - Native 360° Backflip camera (`2π u² (3 - 2u)` Hermite curve directly into `cvr_rig::vrik::patch_camera::set_backflip_pitch_rad`!),
//! - Aerial Dive / Plunge (`idle -> aim -> dive -> land`), gated off during `melee::is_leap_movement` and `vr_perks::finisher_action_active()`.
//!
//! Consumes the shared per-hand `WorldContact` raycast from `mod.rs`. Recheck the surface during sliding and at ledges.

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
const WALL_RUN_MAX_SECS: f32 = 2.10;
const WALL_RUN_COOLDOWN: f64 = 0.55;
const WALL_JUMP_SPEED: f32 = 6.2;
const WALL_JUMP_UP: f32 = 5.4;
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

#[derive(Clone, Copy, Default)]
struct HandAnchor {
    anchored: bool,
    wall_pos: [f32; 3],
    wrist: [f32; 3],
    rotation: [f32; 4],
    wall_normal: [f32; 3],
    prev_hand_track: [f32; 3],
    scrape_haptic_at: f64,
    motion: ReleaseMotion,
    wall_seen: f64,
    stroke: [f32; 3],
    stroke_age: f32,
}

// The grip edge and the final moving tracking sample often land on different
// game ticks. Keep a short displacement window instead of the last derivative.
#[derive(Clone, Copy, Default)]
struct ReleaseMotion {
    history: [([f32; 3], f64); 24],
    index: usize,
    count: usize,
    push: Option<([f32; 3], f64, f32)>,
    slide_peak: Option<(f32, f64)>,
}
impl ReleaseMotion {
    fn track(&mut self, pos: [f32; 3]) -> f32 {
        // Resolve the last few tracking samples at sub-frame precision.
        static CLOCK: OnceLock<Instant> = OnceLock::new();
        self.sample(pos, CLOCK.get_or_init(Instant::now).elapsed().as_secs_f64())
    }

    fn sample(&mut self, pos: [f32; 3], now: f64) -> f32 {
        let mut speed = 0.0f32;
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
                speed = speed.max(v);
            }
        }
        // The grip release can be delivered one or two render ticks after the
        // controller stops. Preserve a recent push only near its endpoint.
        // Duplicate tracking poses never refresh this deadline.
        let measured = speed;
        if let Some((end, stamp, peak)) = self.push {
            if (0.0..=0.090).contains(&(now - stamp)) && len3(sub3(pos, end)) <= 0.060 {
                speed = speed.max(peak);
            } else {
                self.push = None;
            }
        }
        if self.count > 0 && measured >= 1.65 {
            let previous = self.history[(self.index + self.history.len() - 1) % self.history.len()];
            let step = len3(sub3(pos, previous.0));
            let dt = (now - previous.1) as f32;
            if dt > 0.0 && step >= 0.005 && step / dt >= 1.4 && step / dt < 11.0 {
                self.push = Some((pos, now, measured));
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
    let sq = crate::mechanics::game_system("GetSpatialQueriesSystem");
    let a = v3_add(feet, [0., 0., 0.15]);
    let b = sub3(feet, [0., 0., 0.045]);
    let mut hit = super::TraceHit::default();
    super::raycast_method(&sq, a, b, "Static", false, false, &mut hit, "SyncRaycastByCollisionGroup") && hit.normal[2] >= 0.45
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
fn seated_wrist(hand: [f32; 3], blade: &BladeGeom, hit: &WorldContact) -> ([f32; 3], [f32; 4]) {
    let n = hit.normal;
    let u = norm3(sub3(blade.tip, blade.base));
    let v = norm3(v3_add(v3_mul(n, -1.0), [0., 0., 0.21]));
    let axis = super::cross3(u, v);
    let angle = len3(axis).atan2(dot3(u, v)).min(0.48);
    let half = angle * 0.5;
    let a = v3_mul(norm3(axis), half.sin());
    let rot = [a[0], a[1], a[2], half.cos()];
    let offset = super::qrot(rot, sub3(blade.tip, hand));
    let ideal = sub3(sub3(hit.pos, v3_mul(n, 0.045)), offset);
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

fn hold_pose(side: usize, anchor: &HandAnchor, native: bool) {
    if native {
        let tip = sub3(anchor.wall_pos, v3_mul(anchor.wall_normal, 0.04));
        cvr_rig::vrik::cyberware::plant_mantis(side, Some(tip));
    }
    cvr_rig::vrik::blade_pose::set_hold_world_delta_rot(side, anchor.wrist, Some(anchor.rotation), 1.0, 1.0, true, 90);
}

pub struct TraversalState {
    pub mode: ClimbMode,
    anchors: [HandAnchor; 2],
    wall_normal: [f32; 3],
    wall_run_elapsed: f32,
    slide_until: f64,
    wall_run_cooldown_until: f64,
    wall_run_dir: [f32; 3],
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
    pub fn reset(&mut self) {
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

    // Never extrapolate hand motion across a gap in rendered frames.
    // Resume a previously planted blade only on the exact same wall.
    pub(super) fn resume_hold(&mut self, snap: &HandWorldSnapshot, grips: [f32; 2], open: [bool; 2], now: f64) -> bool {
        if !snap.valid || !matches!(self.mode, ClimbMode::Cling | ClimbMode::Slide | ClimbMode::WallRun) {
            return false;
        }
        let mut held = false;
        for (side, anchor) in self.anchors.iter_mut().enumerate() {
            if !anchor.anchored {
                continue;
            }
            let distance = len3(sub3(snap.hand_world_pos[side], anchor.wrist));
            if !can_resume_hold(snap.hand_valid[side], open[side], grips[side], distance)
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
            hold_pose(side, anchor, true);
            held = true;
        }
        if held {
            self.mode = ClimbMode::Cling;
            self.wall_run_elapsed = 0.;
            self.slide_until = 0.;
            self.no_fall_until = now + 1.25;
            cvr_rig::vrik::roomscale_move::set_blade_traversal([0.; 3], true, true, 90);
        }
        held
    }

    pub(super) fn interrupt(&mut self) {
        self.last_body = None;
        if self.mode != ClimbMode::None || self.no_fall_until > 0.0 || WALL_AIR_RESET.load(Ordering::Acquire) {
            self.reset();
        }
    }

    fn release_all_holds(&mut self) {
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
            if let Some(vel) = mantle_step(delta, self.mantle_dir).filter(|_| self.mantle_remaining > 0.0 && len3(delta) < 3.2) {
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

        // 4. Evaluate per-hand wall anchor (Grip held + Mantis/Hybrid open + wall or ceiling contact).
        let mut anchored_count = 0usize;
        let mut pull_vel = [0.0f32; 3];
        let mut push_speed = 0.0f32;
        let mut released_any = false;
        let mut avg_wall_n = [0.0f32; 3];
        let mut on_ceiling = false;
        let mut start_run = None;

        for side in 0..2 {
            let grip_held = grips[side] >= 0.55;
            let blade_ok = blades[side].is_some_and(|b| !b.is_katana);
            let wall_hit = contacts[side].as_ref().filter(|c| !c.is_flesh && climb_surface(c.normal));

            if self.anchors[side].anchored {
                let hand_world = snap.hand_world_pos[side];
                let anchor_dist = len3(sub3(hand_world, self.anchors[side].wrist));
                let cur_track = snap.hand_track_pos[side];
                let d_track = sub3(cur_track, self.anchors[side].prev_hand_track);
                let hand_v = if dt > 1e-4 && dt <= 0.12 { v3_mul(d_track, 1.0 / dt) } else { [0.0; 3] };

                let speed = self.anchors[side].motion.track(cur_track);
                let moving = matches!(self.mode, ClimbMode::WallRun | ClimbMode::Slide);
                let anchor = &mut self.anchors[side];
                if moving && now - anchor.wall_seen > 0.025 {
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
                let lost_wall = moving && now - anchor.wall_seen > 0.075;
                // A turn away from the wall shifts the tracked wrist relative to
                // the avatar by the eye-to-body offset. Only allow that extra
                // reach during a deliberate push, never while passively hanging.
                let reach = if speed >= 1.65 {
                    WALL_CLING_RELEASE_DIST + 0.21
                } else {
                    WALL_CLING_RELEASE_DIST
                };
                if !grip_held || !blade_ok || !snap.hand_valid[side] || anchor_dist > reach || lost_wall {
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
                    }
                } else {
                    anchored_count += 1;
                    // Pulling hand down in tracking space (-Y in XR tracking = +Z world climb up).
                    let cy = snap.tracking_yaw.cos();
                    let sy = snap.tracking_yaw.sin();
                    let gx = -hand_v[0];
                    let gy = hand_v[2];
                    let gz = -hand_v[1];
                    let world_pull = [gx * cy - gy * sy, gx * sy + gy * cy, gz];
                    let a = &mut self.anchors[side];
                    on_ceiling |= overhead(a.wall_normal);
                    if !(0.0..=0.12).contains(&dt) || a.stroke_age >= 0.095 || dot3(a.stroke, world_pull) < -0.005 {
                        a.stroke = [0.; 3];
                        a.stroke_age = 0.;
                    }
                    a.stroke_age += dt;
                    a.stroke = v3_add(a.stroke, v3_mul(world_pull, dt));
                    if let Some(dir) = run_stroke(a.stroke, a.wall_normal, a.stroke_age) {
                        start_run = Some(dir);
                    }
                    pull_vel = v3_add(pull_vel, world_pull);
                    avg_wall_n = v3_add(avg_wall_n, self.anchors[side].wall_normal);
                    self.anchors[side].prev_hand_track = cur_track;

                }
            } else if grip_held && blade_ok && snap.hand_valid[side] {
                if let Some(hit) = wall_hit {
                    let Some(blade) = blades[side].as_ref() else { continue };
                    let (wrist, rotation) = seated_wrist(snap.hand_world_pos[side], blade, hit);
                    self.anchors[side] = HandAnchor {
                        wrist,
                        rotation,
                        anchored: true,
                        wall_pos: hit.pos,
                        wall_normal: hit.normal,
                        prev_hand_track: snap.hand_track_pos[side],
                        scrape_haptic_at: now,
                        motion: ReleaseMotion::default(),
                        wall_seen: now,
                        stroke: [0.; 3],
                        stroke_age: 0.,
                    };
                    anchored_count += 1;
                    on_ceiling |= overhead(hit.normal);
                    // Catch a wall during a running jump without also having to
                    // yank the controller sideways on the contact frame.
                    if airborne && !on_ceiling && self.mode == ClimbMode::None && (0.003..=0.080).contains(&dt) {
                        if let Some(prev) = prev_body {
                            let v = v3_mul(sub3(snap.body_origin, prev), 1. / dt);
                            let side_v = tangent_motion(v, hit.normal);
                            if (2.25..=10.).contains(&len3(side_v)) && len3(v) < 14. {
                                start_run = Some(norm3(side_v));
                            }
                        }
                    }
                    avg_wall_n = v3_add(avg_wall_n, hit.normal);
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
            let mut climb_v = v3_mul(pull_vel, inv);
            // Project climb velocity strictly onto wall tangent plane (no tunneling through wall).
            // At a wall-to-ceiling seam use the overhead plane. Averaging
            // perpendicular normals lets horizontal pulls lift the player's head.
            let n = if on_ceiling {
                self.anchors
                    .iter()
                    .find(|a| a.anchored && overhead(a.wall_normal))
                    .map_or(n, |a| a.wall_normal)
            } else {
                n
            };
            self.wall_normal = n;
            let into = dot3(climb_v, n);
            climb_v = sub3(climb_v, v3_mul(n, into));

            // Check ledge mantle if pulling upward near top of wall (head-height forward ray clears).
            if let Some(goal) = (!on_ceiling && climb_v[2] > 0.65).then(|| self.ledge_goal(snap, n)).flatten() {
                self.release_all_holds();
                self.mantle_count += 1;
                self.mode = ClimbMode::Mantle;
                self.mantle_remaining = 1.25;
                self.mantle_goal = goal;
                self.mantle_dir = norm3([-n[0], -n[1], 0.0]);
                self.wall_run_elapsed = 0.;
                self.no_fall_until = now + 1.2;
                play_sound(player, "lcm_player_climb");
                play_haptic(3, 0.55, 26.0);
                TRAVERSAL_ACTIVE.store(true, Ordering::Release);
                return heat_gain;
            }

            // Decide between Wall Run (airborne lateral rush with single hand), Wall Slide (descending), or Cling/Climb.

            let continuing = self.mode == ClimbMode::WallRun;
            // Once a deliberate two-hand slide begins, ignore brief tracking
            // jitter. Pulling up or letting go of either grip still stops it.
            let recent_slide = self.mode == ClimbMode::Slide && now < self.slide_until;
            let request_slide = !on_ceiling && airborne && anchored_count == 2 && len3(climb_v) < 0.22 && snap.head_fwd[2] < -0.35;
            if request_slide {
                self.slide_until = now + 0.085;
            }
            let two_hand_slide = request_slide || (recent_slide && anchored_count == 2 && climb_v[2] < 0.5);
            let lifting = self.anchors.iter().filter(|a| a.anchored).all(|a| a.motion.slide_peak.is_some());
            let slide = !on_ceiling && (lifting || two_hand_slide) && !floor_under_feet(snap.body_origin);
            if continuing && (on_ceiling || anchored_count != 1 || !airborne || self.wall_run_elapsed >= WALL_RUN_MAX_SECS) {
                self.wall_run_cooldown_until = now + WALL_RUN_COOLDOWN;
                self.wall_run_elapsed = 0.;
            }
            if airborne
                && anchored_count == 1
                && !on_ceiling
                && (continuing || start_run.is_some())
                && now >= self.wall_run_cooldown_until
                && self.wall_run_elapsed < WALL_RUN_MAX_SECS
            {
                if !continuing {
                    self.run_count += 1;
                }
                self.mode = ClimbMode::WallRun;
                self.wall_run_elapsed += dt;
                if !continuing {
                    self.wall_run_dir = start_run.unwrap_or_default();
                }
                // Slight upward parabolic arc then gentle drop over 2.1 s.
                let arc_z = 1.2 * (1.0 - (self.wall_run_elapsed / WALL_RUN_MAX_SECS) * 1.4);
                cvr_rig::vrik::roomscale_move::set_blade_traversal(
                    [self.wall_run_dir[0] * 5.8, self.wall_run_dir[1] * 5.8, arc_z],
                    true,
                    true,
                    80,
                );
                for side in 0..2 {
                    if self.anchors[side].anchored {
                        heat_gain[side] += dt * 0.24;
                    }
                }
            } else if slide {
                if self.mode != ClimbMode::Slide {
                    self.slide_count += 1;
                }
                self.mode = ClimbMode::Slide;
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
                self.mode = ClimbMode::Cling;
                let clamp_v = [
                    climb_v[0].clamp(-4.5, 4.5),
                    climb_v[1].clamp(-4.5, 4.5),
                    climb_v[2].clamp(-4.5, 5.2),
                ];
                cvr_rig::vrik::roomscale_move::set_blade_traversal(clamp_v, true, true, 90);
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
                hold_pose(side, anchor, blades[side].is_some_and(|b| !b.is_hybrid));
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
            if cfg.climb_backflip.load(Ordering::Relaxed) && push_speed >= 2.3 && looking_back {
                self.start_backflip(player, self.wall_normal, now);
                return heat_gain;
            } else if push_speed >= 1.65 {
                self.jump_count += 1;
                // Wall Jump launch away from wall + reset double jump.
                let launch = [
                    self.wall_normal[0] * WALL_JUMP_SPEED,
                    self.wall_normal[1] * WALL_JUMP_SPEED,
                    WALL_JUMP_UP,
                ];
                cvr_rig::vrik::roomscale_move::set_blade_traversal(launch, true, true, 140);
                WALL_AIR_RESET.store(true, Ordering::Release);
                self.no_fall_until = now + 1.5;
                play_sound(player, "lcm_player_jump");
                play_haptic(3, 0.55, 25.0);
            } else {
                cvr_rig::vrik::roomscale_move::clear_blade_traversal();
            }
            self.mode = ClimbMode::None;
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

    fn ledge_goal(&self, snap: &HandWorldSnapshot, wall_normal: [f32; 3]) -> Option<[f32; 3]> {
        let sq = crate::mechanics::game_system("GetSpatialQueriesSystem");
        if sq.is_null() {
            return None;
        }
        // A clear ray that ends *before* reaching the wall is not a ledge.
        let Some(anchor) = self.anchors.iter().find(|a| a.anchored) else {
            return None;
        };
        let into = norm3([-wall_normal[0], -wall_normal[1], 0.]);
        let dist = dot3(sub3(anchor.wall_pos, snap.head_world), into);
        if !(0.1..1.65).contains(&dist) {
            return None;
        }
        let start = v3_add(snap.head_world, [0., 0., 0.25]);
        let end = v3_add(start, v3_mul(into, dist + 0.40));
        let mut tr = super::TraceHit::default();
        let cast =
            |a, b, t: &mut super::TraceHit| super::raycast_method(&sq, a, b, "Static", false, false, t, "SyncRaycastByCollisionGroup");
        if cast(start, end, &mut tr) || !cast(end, sub3(end, [0., 0., 1.18]), &mut tr) || tr.normal[2] < 0.65 {
            return None;
        }
        let goal = v3_add(tr.pos, [0., 0., 0.14]);
        // Check headroom both above V and over the standing surface.
        let top = v3_add(goal, [0., 0., 1.85]);
        let high = [start[0], start[1], top[2]];
        if cast(start, high, &mut tr) || cast(high, top, &mut tr) || cast(goal, top, &mut tr) {
            return None;
        }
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
    if WALL_AIR_RESET.swap(false, Ordering::AcqRel) && !sc.is_null() {
        rt::call(&sc, "SetPermanentIntParameter", &[A::Name(CName::hashed("currentNumberOfJumps").0), A::N(1.0), A::B(true)]);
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
