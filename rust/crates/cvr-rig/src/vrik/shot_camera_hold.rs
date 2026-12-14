//! THE VIEW HELD STILL THROUGH A SHOT (r68): the camera's binding bone kept where it stood before the round, forward and
//! sideways in model space, until the shot's animation has played out, then let go over a quarter of a second. Its
//! height is always the body's.
//!
//! Why. The VR view's position is the engine camera's, plus the head's own movement, and the engine camera rides the
//! model position of Torso_fppCamera_Aim_JNT (Root > Torso_COG_Control_JNT > Torso_Chest_Control_GRP >
//! Torso_fppCamera_Control_GRP > Aim_JNT, which has no children). Every right-hand shot enters the Shoot state of
//! player_base.animgraph (the RightShoot event; the port's copy of the graph has the same path), which adds the weapon
//! class's camera recoil (add_camera_recoil_single_shot_shoulder / _ironsight, weight 0.7 in first person): it moves
//! Torso_Chest_Control_GRP along the model's forward axis only, back and forward again over 0.63 s, and the fppCamera
//! freeze (pose_hook.rs) only ever pinned the five joints under that bone. As stored, at most: a handgun 5.0 cm, an SMG
//! 10.4, an assault rifle 10.9, a revolver, a shotgun and a sniper rifle 17.3, a precision rifle 21.2, a double-barrel
//! shotgun 22.7 (read on the PC from the pma_w_base_*.anims sets, Nov 29). Archangel, the one revolver that fires
//! full-auto (its fanning), starts the revolver's push again with every round, so the view was shoved back and forth
//! all through a burst. In VR only the head moves the view: whatever a round does to the camera's bone is undone here,
//! for every weapon and both hands, without knowing which animation did it.
//!
//! How. Every player pass the bone's model position is sampled (the last 400 ms are kept). A new round (the recoil's
//! shot clock, RecoilLastShotMs) takes the sample from before it (PRE_MS earlier, so a first kicked frame drawn just
//! ahead of the round's own report is not taken as the rest) as the hold; until HOLD_MS after the last round the bone is
//! written back there, forward and sideways (model x and y); then the hold eases over RELEASE_MS to wherever the
//! animation has the bone by then. The height (model z) is never held: no camera recoil moves it, and a crouch, a
//! stand, a jump or a landing during a burst stays the body's. The bone's rotation and every other bone are left as
//! they are; only Aim_JNT's local translation is written. A move that is the body's own lets go at once, eased over
//! BREAK_RELEASE_MS: a slide, a jump, a fall or a landing, a ladder, a mount or a dismount, the bone more than BREAK_M
//! from the hold across the ground (a teleport), or no pass for GAP_MS (a cutscene took the body).
//!
//! The log says once per burst how far the rounds tried to move the camera, and whether the hold let go early.

use super::env::{g_VRBoneCount, g_VRBoneParent, g_VRLocomotionDetailed, g_VRLocomotionState};
use super::*;
use crate::math::{quat_conj, quat_mul, quat_rotate_vec};
use cvr_body::cmath::sqrt;

/// The rest is the sample from at least this long before the round's report.
pub const PRE_MS: f64 = 60.0;
/// Held this long after the last round (the camera recoil runs 0.63 s; a full-auto's end recoil 0.57 to 0.67 s).
pub const HOLD_MS: f64 = 750.0;
/// Then eased back to the animation's bone over this long.
pub const RELEASE_MS: f64 = 250.0;
/// A body move lets go over this long.
pub const BREAK_RELEASE_MS: f64 = 120.0;
/// Farther than this from the hold is not a shot's push.
pub const BREAK_M: f32 = 0.45;
/// No pass for this long: the hold is dropped.
pub const GAP_MS: f64 = 250.0;
/// CAM-05 (r103): a burst with a slow-motion melee hit is held on past HOLD_MS while the bone is farther than this from
/// the hold, across the ground ...
pub const SLOW_PUSHED_M: f32 = 0.01;
/// ... up to this long after the last.
pub const SLOW_MOST_MS: f64 = 2000.0;
/// How long the samples go back.
const KEEP_MS: f64 = 400.0;
const RING: usize = 64;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Idle,
    /// Holding at `rest`.
    Hold,
    /// Easing from the hold to the animation's bone: started at `since`, over `span` ms.
    Release,
}

/// What a burst did, for the log line at its end.
#[derive(Clone, Copy, Debug, Default)]
pub struct Burst {
    pub rounds: u32,
    pub first_ms: f64,
    pub last_ms: f64,
    /// The largest distance across the ground the animation put the bone from the hold, metres, and that offset
    /// (model x, y; z 0).
    pub push_m: f32,
    pub push: V3,
    /// Why the hold let go early (0 none, 1 a body move, 2 too far, 3 a gap).
    pub broke: u8,
    /// How far the bone had already gone from the hold in the passes between the rest's sample and the first round's
    /// report (an animation that starts before the round reaches the recoil's clock), metres.
    pub lead_m: f32,
    /// CAM-03 (r85): how many of the burst's rounds were strikes on a dead body (the melee clock).
    pub melee: u32,
    /// CAM-04 (r86): how many times the weapon met a dead body in the burst without a strike (the touch clock).
    pub touches: u32,
    /// CAM-05 (r103): how many slow-motion melee hits the burst held for (the slow clock), and how long past HOLD_MS it
    /// was held on for the bone still pushed (ms).
    pub slow: u32,
    pub held_on_ms: f64,
}

/// The hold's state; one per player rig. Pure: the times, the shot clock and the live position come in.
#[derive(Clone, Copy, Debug)]
pub struct ShotHold {
    ring_t: [f64; RING],
    ring_p: [V3; RING],
    ring_n: usize,
    ring_head: usize,
    pub phase: Phase,
    pub rest: V3,
    since: f64,
    span: f64,
    release_from: V3,
    seen_shot: f64,
    last_pass: f64,
    pub burst: Burst,
}

pub const SHOT_HOLD0: ShotHold = ShotHold {
    ring_t: [0.0; RING],
    ring_p: [[0.0; 3]; RING],
    ring_n: 0,
    ring_head: 0,
    phase: Phase::Idle,
    rest: [0.0; 3],
    since: 0.0,
    span: RELEASE_MS,
    release_from: [0.0; 3],
    seen_shot: 0.0,
    last_pass: 0.0,
    burst: Burst { rounds: 0, first_ms: 0.0, last_ms: 0.0, push_m: 0.0, push: [0.0; 3], broke: 0, lead_m: 0.0, melee: 0, touches: 0, slow: 0, held_on_ms: 0.0 },
};

/// How far apart across the ground (model x and y): the part the hold keeps.
fn flat(a: &V3, b: &V3) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1]];
    sqrt(d[0] * d[0] + d[1] * d[1])
}

/// `p` across the ground, `live`'s height.
fn at_height(p: &V3, live: &V3) -> V3 {
    [p[0], p[1], live[2]]
}

fn smooth(s: f64) -> f32 {
    let s = s.clamp(0.0, 1.0) as f32;
    s * s * (3.0 - 2.0 * s)
}

fn lerp3(a: &V3, b: &V3, w: f32) -> V3 {
    [a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w, a[2] + (b[2] - a[2]) * w]
}

/// The end of a burst: what to log, once.
#[derive(Clone, Copy, Debug)]
pub struct Ended(pub Burst);

impl ShotHold {
    fn sample(&mut self, now: f64, live: &V3) {
        self.ring_t[self.ring_head] = now;
        self.ring_p[self.ring_head] = *live;
        self.ring_head = (self.ring_head + 1) % RING;
        if self.ring_n < RING {
            self.ring_n += 1;
        }
    }

    /// The farthest any sample after `t` is from `p`, across the ground.
    fn farthest_after(&self, t: f64, now: f64, p: &V3) -> f32 {
        let mut m = 0.0f32;
        for k in 0..self.ring_n {
            let i = (self.ring_head + RING - 1 - k) % RING;
            if now - self.ring_t[i] > KEEP_MS || self.ring_t[i] <= t {
                break;
            }
            m = m.max(flat(&self.ring_p[i], p));
        }
        m
    }

    /// The newest sample at or before `t`; else the oldest kept; else `live`.
    fn sample_at(&self, t: f64, now: f64, live: &V3) -> V3 {
        let mut oldest: Option<(f64, V3)> = None;
        for k in 0..self.ring_n {
            let i = (self.ring_head + RING - 1 - k) % RING;
            let (ti, pi) = (self.ring_t[i], self.ring_p[i]);
            if now - ti > KEEP_MS {
                break;
            }
            if ti <= t {
                return pi;
            }
            oldest = Some((ti, pi));
        }
        oldest.map_or(*live, |o| o.1)
    }

    fn let_go(&mut self, now: f64, from: V3, span: f64) {
        self.phase = Phase::Release;
        self.since = now;
        self.span = span;
        self.release_from = from;
    }

    /// One pass. `last_shot` is the recoil's clock of the last round (0 none yet), `body_move` a move that is the
    /// body's own. Returns where the bone goes this pass (None: as the animation has it; a place given always has
    /// `live`'s height), and a burst's end.
    pub fn step(&mut self, now: f64, last_shot: f64, live: &V3, body_move: bool) -> (Option<V3>, Option<Ended>) {
        let gap = self.last_pass > 0.0 && now - self.last_pass > GAP_MS;
        self.last_pass = now;
        let mut ended = None;
        if gap && self.phase != Phase::Idle {
            self.burst.broke = 3;
            ended = Some(Ended(self.burst));
            self.phase = Phase::Idle;
            self.ring_n = 0;
        }
        let new_round = last_shot > 0.0 && last_shot != self.seen_shot && now - last_shot >= -1.0 && now - last_shot < HOLD_MS;
        if last_shot != self.seen_shot {
            self.seen_shot = last_shot;
        }
        if new_round && !body_move {
            match self.phase {
                Phase::Idle => {
                    self.rest = self.sample_at(last_shot - PRE_MS, now, live);
                    let lead_m = self.farthest_after(last_shot - PRE_MS, now, &self.rest);
                    self.burst = Burst { rounds: 1, first_ms: last_shot, last_ms: last_shot, lead_m, ..Burst::default() };
                    self.phase = Phase::Hold;
                }
                Phase::Hold => {
                    self.burst.rounds += 1;
                    self.burst.last_ms = last_shot;
                }
                Phase::Release => {
                    // Back to holding from where the ease has the bone now: no step.
                    let w = smooth((now - self.since) / self.span);
                    self.rest = lerp3(&self.release_from, live, w);
                    self.burst.rounds += 1;
                    self.burst.last_ms = last_shot;
                    self.phase = Phase::Hold;
                }
            }
        }
        let out = match self.phase {
            Phase::Idle => None,
            Phase::Hold => {
                let d = flat(live, &self.rest);
                if body_move || d > BREAK_M {
                    self.burst.broke = if body_move { 1 } else { 2 };
                    let from = self.rest;
                    self.let_go(now, from, BREAK_RELEASE_MS);
                    Some(at_height(&from, live))
                } else {
                    if d > self.burst.push_m {
                        self.burst.push_m = d;
                        self.burst.push = [live[0] - self.rest[0], live[1] - self.rest[1], 0.0];
                    }
                    let since = now - self.burst.last_ms;
                    // CAM-05 (r103): a slow-motion melee hit's burst held on while the bone is still pushed
                    let held_on = self.burst.slow > 0 && d > SLOW_PUSHED_M && since < SLOW_MOST_MS;
                    if since >= HOLD_MS && held_on {
                        self.burst.held_on_ms = self.burst.held_on_ms.max(since - HOLD_MS);
                    } else if since >= HOLD_MS {
                        let from = self.rest;
                        self.let_go(now, from, RELEASE_MS);
                    }
                    Some(at_height(&self.rest, live))
                }
            }
            Phase::Release => {
                let s = (now - self.since) / self.span;
                if s >= 1.0 {
                    self.phase = Phase::Idle;
                    if ended.is_none() {
                        ended = Some(Ended(self.burst));
                    }
                    None
                } else {
                    Some(at_height(&lerp3(&self.release_from, live, smooth(s)), live))
                }
            }
        };
        if self.phase == Phase::Idle {
            self.sample(now, live);
        }
        (out, ended)
    }
}

// ---------------------------------------------------------------- the pose glue

extern "C" {
    static mut g_VRFppCamIdx: [i32; 5];
    static mut CyberpunkVR_WeaponClass: i32;
    static mut CyberpunkVR_WeaponKickDeg: f32;
}

/// On by default; 0 leaves the camera's bone to the animation (a debugger's or a test's switch).
#[no_mangle]
pub static mut CyberpunkVR_ShotCameraHold: i32 = 1;
/// Read-outs: the last burst's largest push (mm), the bursts held, the bursts let go early.
#[no_mangle]
pub static mut CyberpunkVR_DebugShotCameraPushMm: f32 = 0.0;
#[no_mangle]
pub static mut CyberpunkVR_DebugShotCameraBursts: u32 = 0;
#[no_mangle]
pub static mut CyberpunkVR_DebugShotCameraBroken: u32 = 0;

static mut HOLD: ShotHold = SHOT_HOLD0;
static mut ANNOUNCED: bool = false;
static mut WAS_MOUNTED: Option<bool> = None;

/// CAM-03 (r85): the melee clock -- when the port last struck a dead body (melee_force.rs struck_corpse, with MEL-21's
/// switch on), on the shot clock's own clock (QPC, ms), as f64 bits; 0 none yet. Any thread writes, the pose pass reads.
static MELEE_HIT_MS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
/// The melee clock the pose pass last saw (CAM-03's count of a burst's strikes).
static mut MELEE_SEEN: f64 = 0.0;
/// CAM-03 (r85): a strike on a dead body now: the view is held through it as through a round. Any thread.
pub fn note_melee_hit() {
    // SAFETY: the clock's reads (QueryPerformanceCounter, or the tests' hook).
    let now = unsafe {
        let f = super::reload_handoff::clock_qpc_frequency();
        if f == 0.0 {
            return;
        }
        super::reload_handoff::clock_qpc() as f64 * 1000.0 / f
    };
    if now.is_finite() && now > 0.0 {
        MELEE_HIT_MS.store(now.to_bits(), core::sync::atomic::Ordering::Relaxed);
    }
}
fn melee_hit_ms() -> f64 {
    clock_of(&MELEE_HIT_MS)
}
fn clock_of(c: &core::sync::atomic::AtomicU64) -> f64 {
    let t = f64::from_bits(c.load(core::sync::atomic::Ordering::Relaxed));
    if t.is_finite() && t > 0.0 {
        t
    } else {
        0.0
    }
}

static MELEE_TOUCH_MS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
/// The touch clock the pose pass last saw.
static mut TOUCH_SEEN: f64 = 0.0;
/// A new player: the pose pass starts the hold over at its next pass (any thread asks).
static RESET_ASKED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// The meetings the hold did not take, told this load; the camera's bones not known, told this load.
static mut SKIPS_TOLD: u32 = 0;
static mut GUARD_TOLD: bool = false;
const SKIPS_MOST: u32 = 12;
/// CAM-04 (r86): V's weapon met a dead body now without a strike: the view is held as through a round. Any thread.
pub fn note_melee_touch() {
    // SAFETY: the clock's reads (QueryPerformanceCounter, or the tests' hook).
    let now = unsafe {
        let f = super::reload_handoff::clock_qpc_frequency();
        if f == 0.0 {
            return;
        }
        super::reload_handoff::clock_qpc() as f64 * 1000.0 / f
    };
    if now.is_finite() && now > 0.0 {
        MELEE_TOUCH_MS.store(now.to_bits(), core::sync::atomic::Ordering::Relaxed);
    }
}
fn melee_touch_ms() -> f64 {
    clock_of(&MELEE_TOUCH_MS)
}
/// CAM-05 (r103): the slow clock -- when a VR melee strike, or the game's taking of its hit, last came while the world's
/// time was slowed (mechanics/melee_slow.rs), on the shot clock's own clock; 0 none yet.
static MELEE_SLOW_MS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
/// The slow clock the pose pass last saw.
static mut SLOW_SEEN: f64 = 0.0;
/// CAM-05's lines told this load (the bursts', and the hits the hold did not take).
static mut SLOW_TOLD: u32 = 0;
const SLOW_LINES: u32 = 12;
/// CAM-05 (r103): a melee strike or hit in slow motion now: the view is held as through a round. Any thread.
pub fn note_slow_melee() {
    // SAFETY: the clock's reads (QueryPerformanceCounter, or the tests' hook).
    let now = unsafe {
        let f = super::reload_handoff::clock_qpc_frequency();
        if f == 0.0 {
            return;
        }
        super::reload_handoff::clock_qpc() as f64 * 1000.0 / f
    };
    if now.is_finite() && now > 0.0 {
        MELEE_SLOW_MS.store(now.to_bits(), core::sync::atomic::Ordering::Relaxed);
    }
}
fn melee_slow_ms() -> f64 {
    clock_of(&MELEE_SLOW_MS)
}
/// CAM-04 (r86): a new player (a load): the hold starts over at the pose pass's next pass. Any thread.
pub fn player_changed() {
    RESET_ASKED.store(true, core::sync::atomic::Ordering::Relaxed);
}
/// A dead body met within the hold's time before `now` (either clock).
fn fresh(now: f64, t: f64) -> bool {
    t > 0.0 && now - t >= -1.0 && now - t < HOLD_MS
}

/// The model transform of bone `bi` (rotation, position) from the local pose, the chain walked to the root.
unsafe fn model_of(bone_buf: *mut u8, bi: i32) -> Option<(Q, V3)> {
    let mut chain = [0i32; 32];
    let mut n = 0usize;
    let mut b = bi;
    while (0..MAXB).contains(&b) && b < g_VRBoneCount {
        if n == chain.len() {
            return None;
        }
        chain[n] = b;
        n += 1;
        b = g_VRBoneParent[b as usize] as i32;
    }
    if n == 0 {
        return None;
    }
    let (mut r, mut p): (Q, V3) = (ID, [0.0; 3]);
    for k in (0..n).rev() {
        let t = a3(bt(bone_buf, chain[k]));
        let q = a4(br(bone_buf, chain[k]));
        let o = quat_rotate_vec(&r, &t);
        p = [p[0] + o[0], p[1] + o[1], p[2] + o[2]];
        r = quat_mul(&r, &q);
    }
    let l = r[0] * r[0] + r[1] * r[1] + r[2] * r[2] + r[3] * r[3];
    if !(0.5..2.0).contains(&l) || !p.iter().all(|v| v.is_finite()) {
        return None;
    }
    Some((r, p))
}

/// THE CLIP'S MOVES (body.rs clip_move): a slide (detailed 5, or plain 10), a fall (14), the jumps (18..22), the
/// landings (23..25).
fn clip_move(detailed: i32, plain: i32) -> bool {
    plain == 10 || detailed == 5 || detailed == 14 || (18..=25).contains(&detailed)
}

/// After the fppCamera freeze, every player pass: Aim_JNT back where it stood before the round, while a shot plays.
pub unsafe fn apply(bone_buf: *mut u8, now_ms: f64, last_shot_ms: f64, mounted: bool, ladder: bool) {
    // CAM-04 (r86): a new player: the hold and its lines start over
    if RESET_ASKED.swap(false, core::sync::atomic::Ordering::Relaxed) {
        HOLD = SHOT_HOLD0;
        WAS_MOUNTED = None;
        MELEE_SEEN = melee_hit_ms();
        TOUCH_SEEN = melee_touch_ms();
        SLOW_SEEN = melee_slow_ms();
        SLOW_TOLD = 0;
        SKIPS_TOLD = 0;
        GUARD_TOLD = false;
        // LOG-02 (r101): this line and the bursts' only with the launcher's DEBUG
        cvr_host::vlog_to!(env::log, "[shot-cam] a new player (a load): the view's hold starts over, and its lines are told again (CAM-04)\n");
    }
    let aim = g_VRFppCamIdx[1];
    let ctrl = g_VRFppCamIdx[0];
    if CyberpunkVR_ShotCameraHold == 0 || !(0..MAXB).contains(&aim) || !(0..MAXB).contains(&ctrl) || aim >= g_VRBoneCount
        || g_VRBoneParent[aim as usize] as i32 != ctrl
    {
        HOLD = SHOT_HOLD0;
        // CAM-04 (r86): a dead body met while the camera's bones are not known is told (once a load)
        if CyberpunkVR_ShotCameraHold != 0 && !GUARD_TOLD && (fresh(now_ms, melee_hit_ms()) || fresh(now_ms, melee_touch_ms())) {
            GUARD_TOLD = true;
            let parent = if (0..MAXB).contains(&aim) && aim < g_VRBoneCount { g_VRBoneParent[aim as usize] as i32 } else { -1 };
            env::log(&format!(
                "[shot-cam] a dead body met, but the view is not held: the camera's bones are not known (aim {aim}, \
                 control {ctrl}, aim's parent {parent}, bones {}) (CAM-04)\n",
                g_VRBoneCount
            ));
        }
        return;
    }
    if !ANNOUNCED {
        ANNOUNCED = true;
        env::log(&format!(
            "[shot-cam] the view is held still through a shot: the camera's bone kept where it stood before the round, \
             forward and sideways (its height stays the body's), {HOLD_MS:.0} ms after the last, eased back over \
             {RELEASE_MS:.0} ms (CAM-01)\n"
        ));
        env::log(
            "[shot-cam] a strike on a dead body holds the view the same way, and the line at its end says how far the \
             hit would have moved the camera (CAM-03; F10 > Controls > PHYSICAL MELEE > Steady against dead bodies)\n",
        );
    }
    let Some((rc, pc)) = model_of(bone_buf, ctrl) else { return };
    let ta = a3(bt(bone_buf, aim));
    let oa = quat_rotate_vec(&rc, &ta);
    let live = [pc[0] + oa[0], pc[1] + oa[1], pc[2] + oa[2]];
    let mount_change = WAS_MOUNTED.is_some_and(|m| m != mounted);
    WAS_MOUNTED = Some(mounted);
    let body_move = mount_change || ladder || clip_move(g_VRLocomotionDetailed, g_VRLocomotionState);
    // CAM-03 (r85): a strike on a dead body is a round to the hold (the later of the two clocks); CAM-04 (r86): and
    // any other meeting of V's weapon with a dead body (the latest of the three)
    let melee = melee_hit_ms();
    let touch = melee_touch_ms();
    let mut last = if melee > last_shot_ms { melee } else { last_shot_ms };
    if touch > last {
        last = touch;
    }
    // CAM-05 (r103): and a melee strike or hit in slow motion (the latest of the four)
    let slow = melee_slow_ms();
    if slow > last {
        last = slow;
    }
    let (out, ended) = HOLD.step(now_ms, last, &live, body_move);
    let mut met = false;
    if melee != MELEE_SEEN {
        MELEE_SEEN = melee;
        if fresh(now_ms, melee) {
            met = true;
            if HOLD.phase == Phase::Hold {
                HOLD.burst.melee += 1;
            }
        }
    }
    if touch != TOUCH_SEEN {
        TOUCH_SEEN = touch;
        if fresh(now_ms, touch) {
            met = true;
            if HOLD.phase == Phase::Hold {
                HOLD.burst.touches += 1;
            }
        }
    }
    // CAM-05 (r103): a slow-motion melee hit; one the hold did not take is told always (the first few of a load)
    if slow != SLOW_SEEN {
        SLOW_SEEN = slow;
        if fresh(now_ms, slow) {
            if HOLD.phase == Phase::Hold {
                HOLD.burst.slow += 1;
            } else if SLOW_TOLD < SLOW_LINES {
                SLOW_TOLD += 1;
                env::log(&format!(
                    "[shot-cam] slow motion: a melee hit, but the view is not held: {} (locomotion {}, detailed {}{}{}) (CAM-05)\n",
                    if body_move { "a move of the body's own" } else { "the hold let go" },
                    g_VRLocomotionState,
                    g_VRLocomotionDetailed,
                    if ladder { ", on a ladder" } else { "" },
                    if mount_change { ", mounted or dismounted" } else { "" }
                ));
            }
        }
    }
    // CAM-04 (r86): a meeting the hold did not take, and why (the first few of a load)
    if met && HOLD.phase != Phase::Hold && SKIPS_TOLD < SKIPS_MOST {
        SKIPS_TOLD += 1;
        cvr_host::vlog_to!(env::log,
            "[shot-cam] a dead body met, but the view is not held: {} (locomotion {}, detailed {}{}{}) (CAM-04)\n",
            if body_move { "a move of the body's own" } else { "the hold let go" },
            g_VRLocomotionState,
            g_VRLocomotionDetailed,
            if ladder { ", on a ladder" } else { "" },
            if mount_change { ", mounted or dismounted" } else { "" }
        );
    }
    if let Some(target) = out {
        let w = [target[0] - pc[0], target[1] - pc[1], target[2] - pc[2]];
        let local = quat_rotate_vec(&quat_conj(&rc), &w);
        if local.iter().all(|v| v.is_finite()) {
            put3(bt(bone_buf, aim), &local);
        }
    }
    if let Some(Ended(b)) = ended {
        CyberpunkVR_DebugShotCameraPushMm = b.push_m * 1000.0;
        CyberpunkVR_DebugShotCameraBursts = CyberpunkVR_DebugShotCameraBursts.wrapping_add(1);
        if b.broke != 0 {
            CyberpunkVR_DebugShotCameraBroken = CyberpunkVR_DebugShotCameraBroken.wrapping_add(1);
        }
        let lead = if b.lead_m >= 0.005 {
            format!(", {:.0} mm of it before the first round reached the recoil's clock", b.lead_m * 1000.0)
        } else {
            String::new()
        };
        let why = match b.broke {
            1 => ", let go early for a move of the body's own",
            2 => ", let go early: the bone went too far for a shot",
            3 => ", let go: the pose stopped coming",
            _ => "",
        };
        if b.slow > 0 {
            // CAM-05 (r103): the burst held for melee hits in slow motion, always written (the first few of a load)
            if SLOW_TOLD < SLOW_LINES {
                SLOW_TOLD += 1;
                let on = if b.held_on_ms >= 1.0 { format!(", held on {:.0} ms past {HOLD_MS:.0} while the bone was still pushed", b.held_on_ms) } else { String::new() };
                env::log(&format!(
                    "[shot-cam] slow motion: the view held through {} melee hit(s) ({} on a dead body, {} round(s) in all) over {:.0} ms: the hits would \
                     have moved the camera {:.0} mm (forward {:.0}, right {:.0}){lead}{why}{on} (CAM-05)\n",
                    b.slow,
                    b.melee,
                    b.rounds,
                    b.last_ms - b.first_ms,
                    b.push_m * 1000.0,
                    b.push[1] * 1000.0,
                    b.push[0] * 1000.0
                ));
            }
            return;
        }
        if b.melee > 0 {
            // CAM-03 (r85): the burst held for strikes on a dead body (and any rounds with them)
            cvr_host::vlog_to!(env::log,
                "[shot-cam] {} strike(s) on a dead body ({} round(s) in all) over {:.0} ms: the hit would have moved the \
                 camera {:.0} mm (forward {:.0}, right {:.0}){lead}{why} (CAM-03)\n",
                b.melee,
                b.rounds,
                b.last_ms - b.first_ms,
                b.push_m * 1000.0,
                b.push[1] * 1000.0,
                b.push[0] * 1000.0
            );
            return;
        }
        if b.touches > 0 {
            // CAM-04 (r86): the burst held for the weapon meeting a dead body without a strike (and any rounds with it)
            cvr_host::vlog_to!(env::log,
                "[shot-cam] the weapon met a dead body {} time(s) ({} round(s) in all) over {:.0} ms: the camera would have \
                 moved {:.0} mm (forward {:.0}, right {:.0}){lead}{why} (CAM-04)\n",
                b.touches,
                b.rounds,
                b.last_ms - b.first_ms,
                b.push_m * 1000.0,
                b.push[1] * 1000.0,
                b.push[0] * 1000.0
            );
            return;
        }
        cvr_host::vlog_to!(env::log,
            "[shot-cam] {} round(s) over {:.0} ms (class {}, kick {:.2}): the shots would have moved the camera {:.0} mm \
             (forward {:.0}, right {:.0}){lead}{why}\n",
            b.rounds,
            b.last_ms - b.first_ms,
            CyberpunkVR_WeaponClass,
            CyberpunkVR_WeaponKickDeg,
            b.push_m * 1000.0,
            b.push[1] * 1000.0,
            b.push[0] * 1000.0
        );
    }
}
