//! THE HAND ON THE WEAPON (r43, 2026-11-24; our 0.2.45 build's src/Anim/WeaponGrip.cpp, operation for operation).
//!
//! WHAT WAS WRONG. With finger tracking on (xr_finger_bones) the gloves' layer writes every finger of both hands last
//! (cvr_gestures_apply_gloves), over the hold the animation gives the hand that has a weapon in it: the player's own
//! fingers are round a controller, so the hand was drawn as a fist with the gun's grip through it. And with or without
//! finger tracking the game's holds keep the index finger straight along the frame, off the trigger.
//!
//! WHAT THIS DOES, in two calls round the gloves' layer, every player pose pass (pose_hook.rs):
//!
//!   before   takes both hands' finger rotations as every layer before the gloves left them: the animation's hold of
//!            the weapon in hand, the two-hand grip's support fingers, a native reload's.
//!   after    gives them back to a hand that holds a weapon (the game thread says what each hand holds: `say`, from
//!            cvr-ffi mechanics/weapon_grip.rs), to the support hand while it is on the gun, and to both hands during a
//!            native reload -- eased, so a drawn gun's grip is closed on. Then, for a firearm whose trigger's place is
//!            known, that hand's index finger is laid on the trigger (crate::weapon_grip_solve): its pad on the
//!            trigger's face wherever the animation has the gun in the hand this frame, squeezed as the controller's
//!            trigger is pulled. A hand whose fingers are tracked takes it off the trigger when the player's own index
//!            finger leaves the controller's, back to the hold's straight finger along the frame, and puts it on again
//!            with the player's.
//!
//! The gloves' layer does not write a hand without finger tracking, so the give-back finds nothing changed there and
//! only the index finger is new.
//!
//! WHAT IS LEFT ALONE: a hand with nothing the game thread calls a weapon in it (fists, the arms' own cyberware), arm
//! cyberware drawn natively, a gun the carry moved to the left hand, a hand with the cigarette or the lighter; and the
//! index finger while the grasp is closing the hand on something, while the port's reload has that hand on a part,
//! during a native reload (eased with it), with head aim (the gun turns in the hand), and wherever the trigger is not
//! within a finger's reach of the hand (a scene that takes the gun out of the grip).
//!
//! A WHOLE HAND'S POSE OF THE RELOAD LAYER IS NOT FOR A HAND THAT HOLDS A GUN (r44, 2026-11-24). The port's reload
//! (cvr-ffi mechanics/reload*.rs) poses the FREE hand whole -- an open hand to roll a revolver's cylinder with, a hand
//! round a slide or a magazine -- and of the hand on the gun only its thumb (a hammer, a release) or its index finger.
//! Weapons swapped quickly could leave the free hand's pose on the hand that held the next gun, and since r43 gives that
//! hand back whatever the layers before the gloves left on it, it held the gun with its fingers straight out. The
//! reload no longer does that (holder_of in reload.rs and drop_poses in reload_frame.rs, r44's init.lua and reload.lua).
//! `guard` is the same rule kept here, where what each hand holds is known without the reload's own idea of it: called
//! before and after the reload layer (reload.rs cvr_anim_reload_finger_pose), it puts the fingers of a hand that holds a
//! firearm back as they were whenever that layer has written a whole hand's pose over them. Nothing of the reload's is
//! changed by it -- the pose is the reload's to take off, and shows again on a hand that no longer holds a gun.
//!
//! EVERY GUN ON THE RIFLES' LINE (r44, 2026-11-24; crate::weapon_align has the why and the arithmetic). A gun points
//! wherever its own hold has it in the hand, and the holds differ: a pistol's barrel was 16 degrees off a rifle's in the
//! same fist. So the hand and the gun are turned together about the gun's grip by what the weapon's slot is turned from
//! its rest in the hand, which is where the rifles' holds have it. This layer knows what each hand holds and sees the
//! slot in every pass, so the turn is stepped here, once a batch, by `after`; the arms' solve further down the same pass
//! (pose_hook.rs fresh_solve) takes it in three calls:
//!
//!   align_wrist    the wrist's calibration turned by it, before anything is built from that
//!   align_shift    the wrist's target moved so that the gun's grip stays where the unturned hand had it
//!   align_plain    the wrist as it was without the turn, for what goes by the hand and not by a gun: the holsters'
//!                  zones, the weapon wheel and the menus' pointer
//!
//! No bone is written for it here. A hand without a firearm is not turned: the turn stays a quarter of a second after
//! the gun has gone (one that is back at once finds it) and then eases out; and while the gun is carried in the other
//! hand nothing changes, because it comes back into this one.
//!
//! WITH 0.2.5.9'S PER-WEAPON TURNS (vrik::weapon_wrist, the overlay's "VR weapon grip" window). Those turn the wrist of
//! the hand that holds the drawn weapon by a preset of its model, rifles' included. A hand whose turn is this layer's
//! (align_covers: a firearm seen in it with align=1, or this layer's turn still easing off it) is not given that preset
//! as well, so that no gun is turned twice: every firearm is on the rifles' line, and the rifles are as their holds have
//! them. Everything else keeps 0.2.5.9's preset: a melee weapon, every gun with align=0 or enabled=0, a session in which
//! the game thread never says what the hands hold, head aim, and any pass after 250 ms without a step of this layer.
//!
//! THE HAND THE PORT'S RELOAD POSES KEEPS THAT POSE (r45, 2026-11-24). The port's reload (cvr-ffi mechanics/reload*.rs)
//! poses the free hand for every part it works -- a hand of each gun's own for its slide, its bolt or its charging handle
//! as it comes near and as it takes hold, a hand round the magazine it carries and one for each stretch of putting it
//! in, an open hand to roll a cylinder with -- and the belt poses the hand that pulls a grenade's pin. Those poses are
//! the reload layer's (reload.rs cvr_anim_reload_finger_pose), which runs before the gloves' layer: with finger tracking
//! on the gloves wrote the player's own fingers over every one of them, so that hand reached for a bolt and pulled it as
//! whatever the player's fingers were round the controller. Now the reload layer's pose is laid again over the gloves'
//! fingers (keep_reload_pose, from `after`): each joint the pose names, by the layer's own blend and its own rule, so
//! that the player's fingers glide into the hold as the reload ramps it in and out of it again; a joint it does not name
//! stays the player's. Not on a hand that holds a weapon -- that hand's fingers are the hold's as before, with the thumb
//! or the index finger the reload layer laid on it before the gloves. weapongrip.ini reload_hands=0 is the hand as it
//! was before r45; so is a session in which the game thread never says what the hands hold, because its first word is
//! what reads that file. Nor where `guard` keeps the layer off.
//!
//! THE PASSES. The engine applies the player pose four or five times a tick and every pass must leave the same fingers.
//! So everything that changes with time -- the eases, the finger's on/off latch, the solve -- is stepped once a batch
//! of passes (the gap rule of finger_contact.rs) and written again in every pass of it.
use super::env::*;
use super::grasp::grasp_holding;
use super::reload_handoff::cvr_anim_reload_hand_off_weight;
use super::rig::{VRIK_LadderFingerBone, VRIK_QuatConj, VRIK_QuatMul, VRIK_QuatNorm, VRIK_QuatRotateVec, VRIK_ReferenceFingerRotation,
                 VRIK_ReferenceLocal, VRIK_UsesNativeCyberware};
use super::weapon_arm::{cvr_anim_is_head_aim_weapon_active, cvr_anim_weapon_in_left_hand};
use super::*;
use crate::weapon_align as al;
use crate::weapon_grip_solve as g;
use core::sync::atomic::{fence, AtomicU32, AtomicU64, Ordering::{Acquire, Relaxed, Release}};
use cvr_body::cmath;
use cvr_host::log;
use std::sync::Mutex;

extern "C" {
    static mut CyberpunkVR_VrikBatchGapMs: f32;
    static mut CyberpunkVR_FingerBones: i32;
    static mut CyberpunkVR_CarryLeft: i32;
    static mut CyberpunkVR_TwoHandBlend: f32;
    static mut CyberpunkVR_DebugTwoHandHave: i32;
    static g_hasWeaponEquipped: bool;
    static mut g_VRSmokeFingerCount: i32;
    static mut g_VRSmokeFingerCountL: i32;
    static mut g_VRSmokeFingerIdx: [i32; 32];
    static mut g_VRSmokeFingerIdxL: [i32; 32];
    static mut g_VRSmokeFingerActive: i32;
    static mut g_VRSmokeFingerActiveL: i32;
    static mut g_VRSmokeCigIdx: i32;
    static mut g_VRSmokeLighterIdx: i32;
    static mut g_VRReloadFingerActive: [i32; 2];
    static mut g_VRReloadFingerRot: [[[f32; 4]; 32]; 2];
    static mut g_VRReloadFingerSet: [[i32; 32]; 2];
    static mut g_VRReloadFingerBlend: [f32; 2];
}

// What a hand holds is said again all the time (the game thread, every frame); older than this much of the pose
// passes' own running time it is not believed. A pause, in which no pass runs, does not age it.
const SAID_FRESH_MS: u64 = 1500;
// The most one batch of passes adds to that running time, ms.
const ACTIVE_STEP_MS: f64 = 100.0;
// The whole search of the finger solve, every so many batches; the solve is followed in between.
const SEARCH_EVERY: i32 = 8;
// The solved angles as drawn follow the solve over this long, s.
const SHOWN_TAU: f32 = 0.015;
// The pad's miss, m: the finger is on the trigger in full up to the first, not at all from the second.
const REACH_ALL: f32 = 0.004;
const REACH_NONE: f32 = 0.010;
const TO_DEG: f32 = 180.0 / std::f32::consts::PI;
// The finger coming on and off the trigger is told this many times a session (always with trace=1).
const LIFT_TOLD: i32 = 24;
// A whole hand's pose kept off a hand that holds a gun is told this many times a session, no more often than this, ms.
const KEPT_OFF_TOLD: i32 = 12;
const KEPT_OFF_EVERY_MS: f64 = 5000.0;
// A hand that begins to keep the reload's pose over its tracked fingers is told this many times a session for each
// hand (always with trace=1), no more often than this, ms.
const RELOAD_TOLD: i32 = 16;
const RELOAD_EVERY_MS: f64 = 2000.0;
// EVERY GUN ON THE RIFLES' LINE. The weapon's slot in its hand as the rig's rest pose has it (WeaponLeft in LeftHand,
// WeaponRight in RightHand), which is how the rifles' holds have it: one value in all 130 sets of the man's and the
// woman's weapon animations, and the left the right turned half round its own x. The rig's own is what is used, as long
// as it has one and that is this within REST_WITHIN_DEG; otherwise this is.
const REST_SLOT: [Q; 2] = [[-0.506438613, -0.507859588, 0.513835907, -0.470713526], [-0.470713556, 0.513835907, 0.507859588, 0.506438613]];
const REST_WITHIN_DEG: f32 = 3.0;
// A gun's turn is told this many times a session (always with trace=1).
const ALIGN_TOLD: i32 = 40;
// Turns that were not stepped for this long are not applied, ms (the layer did not run: the arms are as before r44).
const ALIGN_STALE_MS: f64 = 250.0;
// Utils/SharedSlots.hpp: the controllers' trigger values, the two guns' flag.
const SLOT_LEFT_TRIGGER_ANALOG: usize = 154;
const SLOT_RIGHT_TRIGGER_ANALOG: usize = 160;
const SLOT_DUAL_WIELD_ACTIVE: usize = 165;

// ---- one writer, any readers: a sequence counter round each copy (as the C++ Seq), the copy in words ----
struct Seq<const N: usize> {
    seq: AtomicU32,
    data: [AtomicU32; N],
}
impl<const N: usize> Seq<N> {
    const fn new() -> Seq<N> {
        Seq { seq: AtomicU32::new(0), data: [const { AtomicU32::new(0) }; N] }
    }
    fn write(&self, v: &[u32; N]) {
        let s = self.seq.load(Relaxed);
        self.seq.store(s.wrapping_add(1), Relaxed);
        fence(Release);
        for (d, w) in self.data.iter().zip(v) {
            d.store(*w, Relaxed);
        }
        fence(Release);
        self.seq.store(s.wrapping_add(2), Release);
    }
    /// None while it was never written, or when a write was under way all eight times.
    fn read(&self) -> Option<[u32; N]> {
        for _ in 0..8 {
            let a = self.seq.load(Acquire);
            if a & 1 != 0 {
                continue;
            }
            let mut out = [0u32; N];
            for (o, d) in out.iter_mut().zip(&self.data) {
                *o = d.load(Relaxed);
            }
            fence(Acquire);
            if self.seq.load(Relaxed) == a {
                return (a != 0).then_some(out);
            }
        }
        None
    }
}

/// What the game thread says a hand's weapon slot holds. kind: 0 nothing to grip (empty, fists, the arms' own
/// cyberware), 1 a firearm with its trigger's place, 2 a firearm without, 3 a melee weapon. The trigger: the middle of
/// its face in the weapon's own frame (x right, y along the barrel, z up), m; travel: how far it goes back, m (0: the
/// setting's).
#[derive(Clone, Copy)]
struct GripSaid {
    kind: i32,
    trigger: [f32; 3],
    travel: f32,
    /// the pose passes' running time when it was said, ms
    at: u64,
}
const SAID0: GripSaid = GripSaid { kind: 0, trigger: [0.0; 3], travel: 0.0, at: 0 };
impl GripSaid {
    fn words(&self) -> [u32; 7] {
        let t = self.trigger.map(f32::to_bits);
        [self.kind as u32, t[0], t[1], t[2], self.travel.to_bits(), self.at as u32, (self.at >> 32) as u32]
    }
    fn of(w: &[u32; 7]) -> GripSaid {
        GripSaid {
            kind: w[0] as i32,
            trigger: [f32::from_bits(w[1]), f32::from_bits(w[2]), f32::from_bits(w[3])],
            travel: f32::from_bits(w[4]),
            at: u64::from(w[5]) | (u64::from(w[6]) << 32),
        }
    }
    /// Another weapon, or the same one's trigger said elsewhere (the trigger compared as memcmp did: its bits).
    fn other_gun(&self, o: &GripSaid) -> bool {
        self.kind != o.kind || self.trigger.map(f32::to_bits) != o.trigger.map(f32::to_bits) || self.travel != o.travel
    }
}
/// config\weapongrip.ini
#[derive(Clone, Copy)]
struct GripSettings {
    enabled: i32,
    trigger_finger: i32,
    lift: i32,
    trace: i32,
    /// r44: every gun on the rifles' line
    align: i32,
    /// r45: a hand the port's reload poses keeps that pose with finger tracking on
    reload_hands: i32,
    lift_off: f32,
    lift_on: f32,
    lift_prior: f32,
    pull_travel: f32,
    pad_along: f32,
    ease_ms: f32,
    /// every gun's trigger moved by this much in the weapon's frame (right, forward, up), m
    moved: [f32; 3],
}
const SETTINGS0: GripSettings = GripSettings {
    enabled: 1,
    trigger_finger: 1,
    lift: 1,
    trace: 0,
    align: 1,
    reload_hands: 1,
    lift_off: 0.0,
    lift_on: 0.0,
    lift_prior: 0.30,
    pull_travel: 0.004,
    pad_along: 0.012,
    ease_ms: 75.0,
    moved: [0.0; 3],
};
const SETTINGS_WORDS: usize = 15;
impl GripSettings {
    fn words(&self) -> [u32; SETTINGS_WORDS] {
        let i = [self.enabled, self.trigger_finger, self.lift, self.trace, self.align, self.reload_hands].map(|v| v as u32);
        let f = [self.lift_off, self.lift_on, self.lift_prior, self.pull_travel, self.pad_along, self.ease_ms, self.moved[0], self.moved[1], self.moved[2]]
            .map(f32::to_bits);
        [i[0], i[1], i[2], i[3], i[4], i[5], f[0], f[1], f[2], f[3], f[4], f[5], f[6], f[7], f[8]]
    }
    fn of(w: &[u32; SETTINGS_WORDS]) -> GripSettings {
        let f = |k: usize| f32::from_bits(w[k]);
        GripSettings {
            enabled: w[0] as i32,
            trigger_finger: w[1] as i32,
            lift: w[2] as i32,
            trace: w[3] as i32,
            align: w[4] as i32,
            reload_hands: w[5] as i32,
            lift_off: f(6),
            lift_on: f(7),
            lift_prior: f(8),
            pull_travel: f(9),
            pad_along: f(10),
            ease_ms: f(11),
            moved: [f(12), f(13), f(14)],
        }
    }
}
static SAID: [Seq<7>; 2] = [Seq::new(), Seq::new()];
static SETTINGS: Seq<SETTINGS_WORDS> = Seq::new();
/// The pose passes' running time, ms: stepped by the passes, read where a word is said.
static ACTIVE_MS: AtomicU64 = AtomicU64::new(0);

fn settings_now() -> GripSettings {
    SETTINGS.read().map_or(SETTINGS0, |w| GripSettings::of(&w))
}

// ---- the skeleton (as finger_contact.rs) ----
#[derive(Clone, Copy)]
struct Pose {
    q: Q,
    p: V3,
}
const POSE0: Pose = Pose { q: ID, p: [0.0; 3] };

fn rotv(q: &Q, v: &V3) -> V3 {
    let mut o = [0.0f32; 3];
    // SAFETY: three and four floats.
    unsafe { VRIK_QuatRotateVec(q.as_ptr(), v.as_ptr(), o.as_mut_ptr()) };
    o
}
fn qmul(a: &Q, b: &Q) -> Q {
    let mut o = [0.0f32; 4];
    // SAFETY: four floats each.
    unsafe { VRIK_QuatMul(a.as_ptr(), b.as_ptr(), o.as_mut_ptr()) };
    o
}
fn qconj(q: &Q) -> Q {
    let mut o = [0.0f32; 4];
    // SAFETY: four floats each.
    unsafe { VRIK_QuatConj(q.as_ptr(), o.as_mut_ptr()) };
    o
}
fn qnorm(q: &mut Q) {
    // SAFETY: four floats.
    unsafe { VRIK_QuatNorm(q.as_mut_ptr()) };
}
unsafe fn valid(b: i32) -> bool {
    b >= 0 && b < g_VRBoneCount && b < MAXB
}
// Place the wrist 114 mm from the butt. Project onto the slot's shaft
// so the grip is absolute even across repeated animation passes. Preserve
// the palm's lateral placement, orientation and all finger joints.
unsafe fn lower_hammer(buf: *mut u8, side: usize) {
    let (hand,slot) = if side == 1 { (g_VRRightBoneIdx, g_VRSmokeCigIdx) } else { (g_VRLeftBoneIdx, g_VRSmokeLighterIdx) };
    if !valid(hand) || !valid(slot) || g_VRBoneParent[slot as usize] as i32 != hand { return; }
    let w = local(buf,slot);
    let axis = rotv(&w.q, &[0.,0.,1.]);
    let along = axis[0]*w.p[0] + axis[1]*w.p[1] + axis[2]*w.p[2];
    if !(-0.54..=0.20).contains(&along) { return; }
    let translation = buf.add(slot as usize * 48) as *mut f32;
    for k in 0..3 {
        *translation.add(k) = w.p[k] + (0.105 - along) * axis[k];
    }
}

unsafe fn local(buf: *const u8, bone: i32) -> Pose {
    let base = buf.add(bone as usize * 48);
    let t = base as *const f32;
    let q = base.add(16) as *const f32;
    let mut o = Pose { q: [*q, *q.add(1), *q.add(2), *q.add(3)], p: [*t, *t.add(1), *t.add(2)] };
    qnorm(&mut o.q);
    o
}
fn compose(a: &Pose, b: &Pose) -> Pose {
    let r = rotv(&a.q, &b.p);
    let mut q = qmul(&a.q, &b.q);
    qnorm(&mut q);
    Pose { q, p: [a.p[0] + r[0], a.p[1] + r[1], a.p[2] + r[2]] }
}
/// Bone b in the frame of its ancestor `root`.
unsafe fn in_frame(buf: *const u8, bone: i32, root: i32) -> Option<Pose> {
    let mut chain = [0i32; 32];
    let mut n = 0;
    let mut b = bone;
    while b != root {
        if !valid(b) || n >= 32 {
            return None;
        }
        chain[n] = b;
        n += 1;
        b = g_VRBoneParent[b as usize] as i32;
    }
    let mut acc = POSE0;
    for i in (0..n).rev() {
        acc = compose(&acc, &local(buf, chain[i]));
    }
    Some(acc)
}
fn now_ms() -> f64 {
    let (t, f) = super::physhands::qpc();
    t as f64 * 1000.0 / f as f64
}
fn finite4(q: &Q) -> bool {
    q[0].is_finite() && q[1].is_finite() && q[2].is_finite() && q[3].is_finite()
}
/// q toward `to` by w (0 keeps q, 1 is `to`), the short way round. q is left as it is when the mix is not a rotation.
fn mix(q: &mut Q, to: &Q, w: f32) {
    let dot = q[0] * to[0] + q[1] * to[1] + q[2] * to[2] + q[3] * to[3];
    let s = if dot < 0.0 { -w } else { w };
    let mut n = [0.0f32; 4];
    for c in 0..4 {
        n[c] = q[c] * (1.0 - w) + to[c] * s;
    }
    let len = cmath::sqrt(n[0] * n[0] + n[1] * n[1] + n[2] * n[2] + n[3] * n[3]);
    if !len.is_finite() || !(len > 1e-6) {
        return;
    }
    for c in 0..4 {
        q[c] = n[c] / len;
    }
}
/// A bone's rotation in the buffer mixed toward `to` by w, as mix.
unsafe fn mix_at(p: *mut f32, to: &Q, w: f32) {
    let mut q = a4(p);
    mix(&mut q, to, w);
    put4(p, &q);
}
/// The 16 bytes of a bone's rotation are these (memcmp).
unsafe fn same16(p: *const f32, a: &Q) -> bool {
    (0..4).all(|c| (*p.add(c)).to_bits() == a[c].to_bits())
}
fn unit01(x: f32) -> f32 {
    if !(x > 0.0) {
        0.0
    } else if x > 1.0 {
        1.0
    } else {
        x
    }
}
/// std::clamp for doubles, as MSVC has it.
fn clamp64(v: f64, lo: f64, hi: f64) -> f64 {
    if hi < v {
        hi
    } else if v < lo {
        lo
    } else {
        v
    }
}
fn side_name(side: i32) -> &'static str {
    if side != 0 {
        "right"
    } else {
        "left"
    }
}

// ---- the pose path's own, per hand (0 left, 1 right); the player passes are serialized ----
struct GripHand {
    // the fingers before the gloves' layer, this pass
    pre: [Q; 32],
    pre_bone: [i32; 32],
    pre_count: usize,
    /// r45: where in `pre` each finger slot of the hand's list is (-1: not taken)
    pre_of: [i32; 32],
    /// how far the fingers are the hold's
    hold: f32,
    /// how far the index finger is on the trigger
    on: f32,
    // the finger solve
    /// the index finger's three bones
    chain: [i32; 3],
    /// `raw` is a solve to follow
    solved: bool,
    raw: g::Solved,
    since_search: i32,
    /// what the solve is for
    was: GripSaid,
    /// the finger's line at rest
    line: [f64; 3],
    refs: [Q; 3],
    /// the swing and the three bends as drawn
    shown: [f64; 4],
    shown_ok: bool,
    /// the three bones' local rotations of this batch
    target: [Q; 3],
    target_ok: bool,
    // the tracked finger on and off the trigger
    lift: g::Lift,
    was_on: bool,
    // r44: the reload layer's whole-hand pose, kept off a hand that holds a gun (`guard`)
    /// it holds a firearm of its own, as `after` last found
    gun: bool,
    /// ...taken once for this batch of passes
    gun_batch: bool,
    /// such a pose is kept off it, this pass
    kept_off: bool,
    /// its fingers before the reload layer
    kept: [Q; 32],
    kept_bone: [i32; 32],
    kept_count: usize,
    // for the log
    told: bool,
    lift_told: i32,
    traced_at: f64,
    fk_miss: f32,
    curl: f32,
    pull: f32,
    tracked: bool,
    kept_off_told: i32,
    kept_off_at: f64,
    // r45: the reload layer's pose kept over the gloves' fingers
    /// as the last pass found it
    reload_kept: bool,
    reload_told: i32,
    reload_at: f64,
}
impl GripHand {
    const NEW: GripHand = GripHand {
        pre: [ID; 32],
        pre_bone: [0; 32],
        pre_count: 0,
        pre_of: [-1; 32],
        hold: 0.0,
        on: 0.0,
        chain: [-1; 3],
        solved: false,
        raw: g::Solved::NONE,
        since_search: 0,
        was: SAID0,
        line: [-1.0, 0.0, 0.0],
        refs: [ID; 3],
        shown: [0.0; 4],
        shown_ok: false,
        target: [ID; 3],
        target_ok: false,
        lift: g::Lift::NEW,
        was_on: true,
        gun: false,
        gun_batch: false,
        kept_off: false,
        kept: [ID; 32],
        kept_bone: [0; 32],
        kept_count: 0,
        told: false,
        lift_told: 0,
        traced_at: 0.0,
        fk_miss: 0.0,
        curl: -1.0,
        pull: 0.0,
        tracked: false,
        kept_off_told: 0,
        kept_off_at: 0.0,
        reload_kept: false,
        reload_told: 0,
        reload_at: 0.0,
    };
}
static mut HANDS: [GripHand; 2] = [GripHand::NEW, GripHand::NEW];
static mut LAST_PASS_MS: f64 = 0.0;
static mut LAST_BATCH_MS: f64 = 0.0;
static mut ACTIVE: f64 = 0.0;
// every gun on the rifles' line: each hand's turn (0 left, 1 right), stepped by `after` once a batch
static mut ALIGNED: [al::Hand; 2] = [al::Hand::NEW; 2];
/// when, ms
static mut ALIGN_STEPPED_MS: f64 = 0.0;
/// whether align_wrist gave this solve the hand's turn
static mut ALIGN_LIVE: [bool; 2] = [false; 2];
/// whose rest the slot's is taken from: 0 not said yet, 1 the rig's, 2 REST_SLOT
static mut ALIGN_REST: [i32; 2] = [0; 2];
/// the gun last seen in the hand
static mut ALIGN_FOR: [GripSaid; 2] = [SAID0; 2];
static mut ALIGN_FOR_OK: [bool; 2] = [false; 2];
static mut ALIGN_TOLD_N: i32 = 0;
static mut ALIGN_TRACED_AT: [f64; 2] = [0.0; 2];
/// 0.2.5.9: this hand's turn is this layer's, not weapon_wrist's (align_covers)
static mut ALIGN_COVER: [bool; 2] = [false; 2];
/// The buffer `before` took, until `after` has used it.
static mut PRE_BUF: *const u8 = core::ptr::null();
/// The buffer `guard` took before the reload layer, until it is called after.
static mut GUARD_BUF: *const u8 = core::ptr::null();

/// A joint of the middle, ring or little finger: one a whole hand's pose names, and the gun hand's own never does.
unsafe fn lower_finger(side: usize, bone: i32) -> bool {
    const LOWER: [i32; 12] = [2, 3, 4, 7, 8, 9, 12, 13, 14, 16, 17, 18];
    LOWER.iter().any(|&slot| VRIK_LadderFingerBone(side as i32, slot) == bone)
}

unsafe fn trigger_of(side: usize) -> f32 {
    if g_pSharedHands.is_null() {
        return 0.0;
    }
    let t = *g_pSharedHands.add(if side != 0 { SLOT_RIGHT_TRIGGER_ANALOG } else { SLOT_LEFT_TRIGGER_ANALOG });
    if t.is_finite() {
        unit01(t)
    } else {
        0.0
    }
}

unsafe fn give_back(buf: *mut u8, h: &GripHand) {
    for k in 0..h.pre_count {
        let q = br(buf, h.pre_bone[k]);
        let a = &h.pre[k];
        if same16(q, a) {
            continue; // not written since: nothing to give back
        }
        if h.hold >= 0.999 {
            put4(q, a);
        } else {
            mix_at(q, a, h.hold);
        }
    }
}

/// THE RELOAD LAYER'S POSE, OVER THE GLOVES' FINGERS (r45). The reload layer laid its pose before the gloves' layer wrote
/// this hand; each joint the pose names is given it again here, mixed onto what the gloves left by the layer's own blend
/// and its own rule (reload.rs cvr_anim_reload_finger_pose: the pose outright from 0.999, nothing up to 0.001, the short
/// way round in between). Only a joint the gloves' layer wrote: one that is as `before` took it has the reload layer's
/// pose on it already, and a second helping would run its ramp twice. Nor a hand that layer leaves alone because the
/// two-hand grip has it (two_hand_owns_reload_finger, the layer's own test in 0.2.5.9): there is no pose on it to keep.
/// Returns how many joints it gave.
unsafe fn keep_reload_pose(buf: *mut u8, side: usize, h: &GripHand) -> i32 {
    if g_VRReloadFingerActive[side] == 0 || super::two_hand::two_hand_owns_reload_finger(side) {
        return 0;
    }
    let blend = g_VRReloadFingerBlend[side];
    if !(blend > 0.001) {
        return 0; // (also a blend that is not a number)
    }
    let idx = if side != 0 { &g_VRSmokeFingerIdx } else { &g_VRSmokeFingerIdxL };
    let count = (if side != 0 { g_VRSmokeFingerCount } else { g_VRSmokeFingerCountL }).min(32);
    let mut given = 0;
    for k in 0..count.max(0) as usize {
        if g_VRReloadFingerSet[side][k] == 0 {
            continue;
        }
        let (b, at) = (idx[k], h.pre_of[k]);
        if !valid(b) || at < 0 || at as usize >= h.pre_count || h.pre_bone[at as usize] != b {
            continue;
        }
        let q = br(buf, b);
        if same16(q, &h.pre[at as usize]) {
            continue; // not written since: the reload layer's own still
        }
        let to = g_VRReloadFingerRot[side][k];
        if !finite4(&to) || !finite4(&a4(q)) {
            continue;
        }
        if blend >= 0.999 {
            put4(q, &to);
        } else {
            mix_at(q, &to, blend);
        }
        given += 1;
    }
    given
}

/// The index finger's solve for this batch, from the pose as it stands: where the trigger is from the knuckle, what the
/// finger is like. False: no solve (a bone missing, a number that is not one).
unsafe fn solve(buf: *const u8, side: i32, hand: i32, h: &mut GripHand, sd: &GripSaid, s: &GripSettings) -> bool {
    let meta = VRIK_LadderFingerBone(side, 1);
    let slot = if side != 0 { g_VRSmokeCigIdx } else { g_VRSmokeLighterIdx }; // WeaponRight / WeaponLeft
    h.chain[0] = VRIK_LadderFingerBone(side, 6);
    h.chain[1] = VRIK_LadderFingerBone(side, 11);
    h.chain[2] = VRIK_LadderFingerBone(side, 15);
    if !valid(meta) || !valid(slot) || !valid(h.chain[0]) || !valid(h.chain[1]) || !valid(h.chain[2]) {
        return false;
    }
    let Some(w) = in_frame(buf, slot, hand) else { return false };
    let Some(m) = in_frame(buf, meta, hand) else { return false };
    let (k1, k2, k3) = (local(buf, h.chain[0]), local(buf, h.chain[1]), local(buf, h.chain[2]));
    for j in 0..3 {
        if !VRIK_ReferenceFingerRotation(h.chain[j], h.refs[j].as_mut_ptr()) || !finite4(&h.refs[j]) {
            return false;
        }
        qnorm(&mut h.refs[j]);
    }
    // the trigger's point in the metacarpal's frame, then from the knuckle in the knuckle's rest frame; and the way the
    // trigger's face looks (it is pulled back along the barrel)
    let point = [sd.trigger[0] + s.moved[0], sd.trigger[1] + s.moved[1], sd.trigger[2] + s.moved[2]];
    let turned = rotv(&w.q, &point);
    let mut in_hand = [0.0f32; 3];
    for k in 0..3 {
        in_hand[k] = w.p[k] + turned[k] - m.p[k];
    }
    let mc = qconj(&m.q);
    let tm = rotv(&mc, &in_hand);
    let mut from_knuckle = [0.0f32; 3];
    for k in 0..3 {
        from_knuckle[k] = tm[k] - k1.p[k];
    }
    let rc = qconj(&h.refs[0]);
    let v = rotv(&rc, &from_knuckle);
    let back = [0.0f32, -1.0, 0.0];
    let bh = rotv(&w.q, &back);
    let bm = rotv(&mc, &bh);
    let b = rotv(&rc, &bm);
    let mut f = g::Finger::default();
    let d = |x: f32| f64::from(x);
    f.l1 = (d(k2.p[0]) * d(k2.p[0]) + d(k2.p[1]) * d(k2.p[1]) + d(k2.p[2]) * d(k2.p[2])).sqrt();
    f.l2 = (d(k3.p[0]) * d(k3.p[0]) + d(k3.p[1]) * d(k3.p[1]) + d(k3.p[2]) * d(k3.p[2])).sqrt();
    if !(f.l1 > 0.010 && f.l1 < 0.120 && f.l2 > 0.008 && f.l2 < 0.080) {
        return false;
    }
    // the finger's line at rest: to the middle joint, across the hinge (the bones' own z)
    let across = d(k2.p[0]).hypot(d(k2.p[1]));
    if !(across > 0.5 * f.l1) {
        return false;
    }
    h.line[0] = d(k2.p[0]) / across;
    h.line[1] = d(k2.p[1]) / across;
    h.line[2] = 0.0;
    for k in 0..3 {
        f.v[k] = d(v[k]);
        f.d[k] = h.line[k];
        f.b[k] = d(b[k]);
    }
    // the pad's skin off the last bone's line: V's own hand (cvr_physhands::hand_skin), the index finger's last segment
    f.pad = match super::physhands::skin_for(super::physhands::body_female(), side) {
        Some(skin) => d(skin.radius[0][2]) + d(skin.offset[0][2][1]).abs(),
        None => 0.0079,
    };
    f.along = clamp64(d(s.pad_along), g::ALONG_LO, g::ALONG_HI);
    let whole = !h.solved || {
        h.since_search += 1;
        h.since_search >= SEARCH_EVERY
    };
    let r = g::solve_finger(&f, if h.solved { Some(&h.raw) } else { None }, whole);
    if whole {
        h.since_search = 0;
    }
    if !r.ok {
        h.solved = false;
        return false;
    }
    h.raw = r;
    h.solved = true;
    // for the log: where the pad's point is with the bones turned so, as long as the buffer has them
    {
        let q = g::finger_turns(&h.line, r.abduct, &r.flex);
        let mut l = [[0.0f32; 4]; 3];
        for j in 0..3 {
            l[j] = qmul(&h.refs[j], &q[j]);
        }
        let pad = [(h.line[0] * r.along + h.line[1] * f.pad) as f32, (h.line[1] * r.along - h.line[0] * f.pad) as f32, 0.0f32];
        let r1 = rotv(&l[0], &k2.p);
        let acc = qmul(&l[0], &l[1]);
        let r2 = rotv(&acc, &k3.p);
        let t = qmul(&acc, &l[2]);
        let r3 = rotv(&t, &pad);
        let mut e = 0.0f32;
        for k in 0..3 {
            let c = k1.p[k] + r1[k] + r2[k] + r3[k] - tm[k];
            e += c * c;
        }
        h.fk_miss = cmath::sqrt(e);
    }
    if !h.told {
        h.told = true;
        let deg = f64::from(TO_DEG);
        cvr_host::vlog!(
            "[weapon-grip] {} index finger to the trigger: swing {:.0}, bends {:.0} {:.0} {:.0} deg, pad {:.1} mm off it ({:.1} through the bones); bones {:.1} {:.1} mm, pad {:.1} mm off the bone, the trigger {:.0} {:.0} {:.0} mm from the knuckle\n",
            side_name(side),
            r.abduct * deg,
            r.flex[0] * deg,
            r.flex[1] * deg,
            r.flex[2] * deg,
            r.miss * 1000.0,
            d(h.fk_miss) * 1000.0,
            f.l1 * 1000.0,
            f.l2 * 1000.0,
            f.pad * 1000.0,
            d(v[0]) * 1000.0,
            d(v[1]) * 1000.0,
            d(v[2]) * 1000.0
        );
    }
    true
}

/// Once a batch: whether and how far the index finger is on the trigger, and where its three bones go.
unsafe fn step_trigger(buf: *const u8, side: i32, hand: i32, h: &mut GripHand, sd: &GripSaid, s: &GripSettings, can: bool, reload: f32, dt: f32,
                       now: f64) {
    // another weapon, or the same one's trigger said elsewhere: the solve starts again
    if can && h.was.other_gun(sd) {
        h.was = *sd;
        h.solved = false;
        h.shown_ok = false;
        h.told = false;
    }
    let have = can && solve(buf, side, hand, h, sd, s);
    // the player's own finger: on the trigger unless a tracked one is seen to have left it
    let trigger = trigger_of(side as usize);
    let mut curl = [0.0f32; 5];
    h.tracked = CyberpunkVR_FingerBones != 0 && super::fingergrip::cvr_fingergrip_tracked_curl(side, curl.as_mut_ptr());
    h.curl = if h.tracked { curl[1] } else { -1.0 };
    h.pull = g::pull_of(trigger);
    let mut on_trigger = true;
    if can && h.tracked && s.lift != 0 {
        on_trigger = h.lift.step(curl[1], trigger, dt, s.lift_off, s.lift_on, s.lift_prior);
        if on_trigger != h.was_on && (h.lift_told < LIFT_TOLD || s.trace != 0) {
            h.lift_told += 1;
            let lv = h.lift.levels(s.lift_off, s.lift_on, s.lift_prior);
            cvr_host::vlog!(
                "[weapon-grip] {} index finger {} the trigger: bend {:.2}, trigger {:.2}; off below {:.2}, on above {:.2} (lowest {:.2}, on the trigger {:.2}, pulls {}){}\n",
                side_name(side),
                if on_trigger { "on" } else { "off" },
                curl[1],
                trigger,
                lv.off,
                lv.on,
                h.lift.low,
                h.lift.top(),
                h.lift.pulls,
                if h.lift_told == LIFT_TOLD && s.trace == 0 { "; not told again this session without trace=1" } else { "" }
            );
        }
    } else {
        h.lift.on = true; // what was learned is kept; the next gun starts with the finger on the trigger
        h.lift.off_for = 0.0;
        h.lift.prev = -1.0;
    }
    h.was_on = on_trigger;
    // the trigger out of the finger's reach (the gun not in the grip), or bones that do not turn as the solve takes
    // them to (a rig that is not V's): the finger stays the hold's
    let mut reach = 0.0f32;
    if have {
        let miss = cmath::max(h.raw.miss as f32, h.fk_miss);
        let x = if miss.is_finite() { unit01((miss - REACH_ALL) / (REACH_NONE - REACH_ALL)) } else { 1.0 };
        reach = 1.0 - x * x * (3.0 - 2.0 * x);
    }
    let want = if have && on_trigger { (1.0 - reload) * reach } else { 0.0 };
    let from_none = !(h.on > 0.001);
    h.on = g::ease(h.on, want, dt, s.ease_ms * 0.001 / 2.2);
    if (h.on - want).abs() < 0.002 {
        h.on = want;
    }
    if !have {
        return; // the last bones stand while the finger eases off
    }
    // the angles as drawn: after the solve over a moment, at once for a finger that was not on the trigger
    let raw = [h.raw.abduct, h.raw.flex[0], h.raw.flex[1], h.raw.flex[2]];
    if !h.shown_ok || from_none {
        h.shown = raw;
        h.shown_ok = true;
    } else {
        let k01 = 1.0 - (-f64::from(dt) / f64::from(SHOWN_TAU)).exp();
        for k in 0..4 {
            h.shown[k] += (raw[k] - h.shown[k]) * k01;
        }
    }
    let mut flex = [h.shown[1], h.shown[2], h.shown[3]];
    let travel = if sd.travel > 0.0 { sd.travel } else { s.pull_travel };
    g::squeeze(&mut flex, f64::from(h.pull), f64::from(cmath::clamp(travel, 0.0, 0.012)));
    let q = g::finger_turns(&h.line, h.shown[0], &flex);
    let mut t = [[0.0f32; 4]; 3];
    let mut ok = true;
    for j in 0..3 {
        t[j] = qmul(&h.refs[j], &q[j]);
        qnorm(&mut t[j]);
        ok = ok && finite4(&t[j]);
    }
    if ok {
        h.target = t;
        h.target_ok = true;
    }
    if s.trace != 0 && now - h.traced_at > 2000.0 {
        h.traced_at = now;
        let lv = h.lift.levels(s.lift_off, s.lift_on, s.lift_prior);
        let deg = f64::from(TO_DEG);
        log!(
            "[weapon-grip] {}: hold {:.2}, on the trigger {:.2} ({}), swing {:.0}, bends {:.0} {:.0} {:.0} deg, pad {:.1} mm off the trigger ({:.1} through the bones), pull {:.2}, bend {:.2}, off below {:.2}, on above {:.2}{}, reload {:.2}\n",
            side_name(side),
            h.hold,
            h.on,
            if h.tracked {
                if on_trigger {
                    "tracked, on"
                } else {
                    "tracked, off"
                }
            } else {
                "not tracked"
            },
            h.shown[0] * deg,
            flex[0] * deg,
            flex[1] * deg,
            flex[2] * deg,
            h.raw.miss * 1000.0,
            f64::from(h.fk_miss) * 1000.0,
            h.pull,
            h.curl,
            lv.off,
            lv.on,
            if lv.known { "" } else { " (not known)" },
            reload
        );
    }
}

// ---- every gun on the rifles' line ----
/// Once a batch: what this hand's turn is (crate::weapon_align), from what it holds and how the weapon's slot sits in it
/// in this pass's pose. Nothing is written to the pose: the arms' solve takes the turn (align_wrist).
unsafe fn step_align(buf: *const u8, side: usize, kind: i32, sd: &GripSaid, s: &GripSettings, reload: f32, dt: f32, now: f64) {
    let a = &mut ALIGNED[side];
    let mut seen = al::Seen::default();
    // the gun carried in the other hand comes back into this one: its turn is kept for it, so that it comes back to
    // the wrist it left (the carry measures the gun against this wrist as it leaves and as it returns)
    seen.frozen = CyberpunkVR_CarryLeft != 0;
    seen.other = kind == 3;
    seen.trusted = !(reload > 0.0); // the game's own reload has the gun moving in the hand, and the arm besides
    let hand = if side != 0 { g_VRRightBoneIdx } else { g_VRLeftBoneIdx };
    let slot = if side != 0 { g_VRSmokeCigIdx } else { g_VRSmokeLighterIdx }; // WeaponRight / WeaponLeft
    // a firearm in this hand, the hand the controller's (head aim turns the gun to the head: not that)
    let w = if (kind == 1 || kind == 2) && s.align != 0 && !cvr_anim_is_head_aim_weapon_active() && valid(hand) && valid(slot) {
        in_frame(buf, slot, hand)
    } else {
        None
    };
    if let Some(w) = w.filter(|w| finite4(&w.q) && w.p[0].is_finite() && w.p[1].is_finite() && w.p[2].is_finite()) {
        // the slot at rest in the hand: the rig's own while it is the rifles' hold, as this rig's is
        let mut p: V3 = [0.0; 3];
        let mut rest: Q = ID;
        let mut from = 2;
        let mut off = -1.0f32;
        if g_VRBoneParent[slot as usize] as i32 == hand && VRIK_ReferenceLocal(slot, p.as_mut_ptr(), rest.as_mut_ptr()) && finite4(&rest) {
            qnorm(&mut rest);
            off = al::between_deg(&rest, &REST_SLOT[side]);
            if off <= REST_WITHIN_DEG {
                from = 1;
            }
        }
        if from == 2 {
            rest = REST_SLOT[side];
        }
        if ALIGN_REST[side] != from {
            ALIGN_REST[side] = from;
            if from == 1 {
                cvr_host::vlog!(
                    "[weapon-grip] {} hand: the weapon's slot at rest is the rig's, {:.2} deg from the rifles' hold as measured\n",
                    side_name(side as i32),
                    f64::from(off)
                );
            } else if off >= 0.0 {
                cvr_host::vlog!(
                    "[weapon-grip] {} hand: the rig's weapon slot at rest is {:.1} deg from the rifles' hold; the rifles' hold as measured is what guns are turned to\n",
                    side_name(side as i32),
                    f64::from(off)
                );
            } else {
                log!(
                    "[weapon-grip] {} hand: the rig has no rest for the weapon's slot in the hand; the rifles' hold as measured is what guns are turned to\n",
                    side_name(side as i32)
                );
            }
        }
        seen.gun = true;
        seen.rest = rest;
        seen.now = w.q;
        seen.at = w.p;
        seen.another = ALIGN_FOR_OK[side] && ALIGN_FOR[side].other_gun(sd);
        ALIGN_FOR[side] = *sd;
        ALIGN_FOR_OK[side] = true;
    }
    a.step(&seen, dt);
    // 0.2.5.9: the hand's turn is this layer's while a firearm is seen in it (a rifle too, which it leaves as the hold
    // has it) and while its turn is still on it, and stays whose it was while the gun is carried in the other hand
    // (align_covers: weapon_wrist's per-weapon turn is not laid over it)
    if !seen.frozen {
        ALIGN_COVER[side] = seen.gun || a.on;
    }
    let moved_mm = f64::from(cmath::sqrt(a.shift[0] * a.shift[0] + a.shift[1] * a.shift[1] + a.shift[2] * a.shift[2])) * 1000.0;
    if a.home_new && (ALIGN_TOLD_N < ALIGN_TOLD || s.trace != 0) {
        ALIGN_TOLD_N += 1;
        let quiet = if ALIGN_TOLD_N == ALIGN_TOLD && s.trace == 0 { "; not told again this session without trace=1" } else { "" };
        if a.on {
            cvr_host::vlog!(
                "[weapon-grip] {} hand: this gun's hold is turned {:.1} deg from a rifle's; the hand and the gun are turned back by that about the grip (the wrist {:.1} mm), onto the rifles' line{}\n",
                side_name(side as i32),
                f64::from(a.live_deg),
                moved_mm,
                quiet
            );
        } else {
            cvr_host::vlog!(
                "[weapon-grip] {} hand: this gun's hold is a rifle's ({:.2} deg from it); nothing is turned{}\n",
                side_name(side as i32),
                f64::from(a.live_deg),
                quiet
            );
        }
    }
    if s.trace != 0 && seen.gun && now - ALIGN_TRACED_AT[side] > 2000.0 {
        ALIGN_TRACED_AT[side] = now;
        log!(
            "[weapon-grip] {} hand's turn: {:.2} deg (the slot {:.2} deg from its rest, counting {:.2}; a steady hold {}), the wrist moved {:.1} mm\n",
            side_name(side as i32),
            f64::from(al::angle_deg(&a.turn)),
            f64::from(a.live_deg),
            f64::from(a.weight),
            if a.home_ok { "known" } else { "not yet" },
            moved_mm
        );
    }
}

// ---- config\weapongrip.ini: written once with the defaults, read again within a second of a save (from `say`) ----
fn settings_path() -> std::path::PathBuf {
    cvr_host::paths::file(cvr_host::paths::Folder::Config, "weapongrip.ini")
}
/// r44's key, as a new file has it and as it is added to a file from r43
const ALIGN_KEY: &str = "; r44: 1 = every gun points the way the rifles do in the same hand: the hand and the gun are turned together, about\n\
                         ; the gun's grip, by what that gun's hold is turned from a rifle's (0: each gun as its own hold has it, as before r44)\n\
                         align=1\n";
/// r45's key, likewise
const RELOAD_KEY: &str = "; r45: 1 = a hand the port's own reload has posed keeps that pose with finger tracking on: the hand that reaches for\n\
                          ; and holds a slide, a bolt, a charging handle or a magazine, rolls a cylinder, pulls a grenade's pin (0: the\n\
                          ; player's own fingers are drawn over it, as before r45)\n\
                          reload_hands=1\n";
/// The file as the C++ wrote it with the defaults (fprintf in text mode: each line ends CRLF).
fn default_text(s: &GripSettings) -> String {
    let text = format!(
        "; The hand on the weapon (r43). Read again while the game runs, within a second of a save.\n\
         ; 1 = a hand that holds a weapon keeps the weapon's own hold with finger tracking on (0: as before r43)\n\
         enabled={}\n\
         {}{}\
         ; 1 = the index finger of the hand on a gun lies on the trigger (0: straight along the frame, as the hold has it)\n\
         trigger_finger={}\n\
         ; with finger tracking: 1 = the index finger leaves the trigger when the player's own does (0: always on it)\n\
         lift={}\n\
         ; the index finger's bend (0 straight .. 1 closed) below which it is off the trigger, and above which it is on\n\
         ; it again. 0 0 = learned while a gun is held: from the lowest it rests at and where it is as a pull begins\n\
         lift_off={:.2}\nlift_on={:.2}\n\
         ; before the first pull of a trigger: a finger straighter than this is off it (0: on it until both are seen)\n\
         lift_prior={:.2}\n\
         ; how far the fingertip goes back at a full pull, m\n\
         pull_travel={:.4}\n\
         ; where on the fingertip the trigger lies, m from the last joint (0.004 .. 0.018)\n\
         pad_along={:.4}\n\
         ; every gun's trigger moved by this much, m (up to 0.03 either way): to the gun's right, forward along the\n\
         ; barrel, up. For a finger that lies beside the trigger the same way on every gun\n\
         trigger_right={:.4}\ntrigger_forward={:.4}\ntrigger_up={:.4}\n\
         ; how quickly the fingers go to the hold, and the index finger on and off the trigger, ms\n\
         ease_ms={:.0}\n\
         ; 1 = a line every two seconds in cyberpunkvrport.log while a gun is held\n\
         trace={}\n",
        s.enabled,
        ALIGN_KEY,
        RELOAD_KEY,
        s.trigger_finger,
        s.lift,
        f64::from(s.lift_off),
        f64::from(s.lift_on),
        f64::from(s.lift_prior),
        f64::from(s.pull_travel),
        f64::from(s.pad_along),
        f64::from(s.moved[0]),
        f64::from(s.moved[1]),
        f64::from(s.moved[2]),
        f64::from(s.ease_ms),
        s.trace
    );
    text.replace('\n', "\r\n")
}
fn is_space(c: u8) -> bool {
    c == b' ' || (b'\t'..=b'\r').contains(&c)
}
/// sscanf(line, "key=%d"): the key and '=' at the line's start, then an int after any whitespace.
fn scan_i(line: &[u8], key: &[u8]) -> Option<i32> {
    let mut rest = line.strip_prefix(key)?.strip_prefix(b"=")?;
    while rest.first().is_some_and(|&c| is_space(c)) {
        rest = &rest[1..];
    }
    let (negative, digits) = match rest.first() {
        Some(b'-') => (true, &rest[1..]),
        Some(b'+') => (false, &rest[1..]),
        _ => (false, rest),
    };
    let count = digits.iter().take_while(|c| c.is_ascii_digit()).count();
    if count == 0 {
        return None;
    }
    let mut v: i64 = 0;
    for &c in &digits[..count] {
        v = v.saturating_mul(10).saturating_add((c - b'0') as i64);
    }
    Some(if negative { v.wrapping_neg() } else { v } as i32)
}
/// sscanf(line, "key=%f"): the key and '=' at the line's start, then the longest float strtof takes after any
/// whitespace (a sign, then digits with one point and an exponent, or inf, infinity, nan).
fn scan_f(line: &[u8], key: &[u8]) -> Option<f32> {
    let mut rest = line.strip_prefix(key)?.strip_prefix(b"=")?;
    while rest.first().is_some_and(|&c| is_space(c)) {
        rest = &rest[1..];
    }
    let negative = rest.first() == Some(&b'-');
    if rest.first().is_some_and(|&c| c == b'+' || c == b'-') {
        rest = &rest[1..];
    }
    let word = |w: &[u8]| rest.len() >= w.len() && rest[..w.len()].eq_ignore_ascii_case(w);
    if word(b"inf") {
        return Some(if negative { f32::NEG_INFINITY } else { f32::INFINITY });
    }
    if word(b"nan") {
        return Some(f32::NAN);
    }
    let int = rest.iter().take_while(|c| c.is_ascii_digit()).count();
    let mut n = int;
    let mut frac = 0;
    if rest.get(n) == Some(&b'.') {
        frac = rest[n + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
        n += 1 + frac;
    }
    if int + frac == 0 {
        return None;
    }
    if rest.get(n).is_some_and(|&c| c == b'e' || c == b'E') {
        let mut e = n + 1;
        if rest.get(e).is_some_and(|&c| c == b'+' || c == b'-') {
            e += 1;
        }
        let digits = rest[e.min(rest.len())..].iter().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0 {
            n = e + digits;
        }
    }
    let v = core::str::from_utf8(&rest[..n]).ok()?.parse::<f32>().ok()?;
    Some(if negative { -v } else { v })
}
/// The file read into `s`; not there (or not read): written with the defaults, and `s` left as it is.
fn read_settings(s: &mut GripSettings) {
    let path = settings_path();
    let Ok(bytes) = std::fs::read(&path) else {
        let _ = std::fs::write(&path, default_text(s));
        return;
    };
    let mut r = *s;
    let (mut has_align, mut has_reload, mut ended) = (false, false, true);
    for line in super::two_hand::text_lines(&bytes) {
        let l = line.as_slice();
        ended = l.contains(&b'\n');
        if let Some(i) = scan_i(l, b"align") {
            r.align = i;
            has_align = true;
        } else if let Some(i) = scan_i(l, b"reload_hands") {
            r.reload_hands = i;
            has_reload = true;
        } else if let Some(i) = scan_i(l, b"enabled") {
            r.enabled = i;
        } else if let Some(i) = scan_i(l, b"trigger_finger") {
            r.trigger_finger = i;
        } else if let Some(i) = scan_i(l, b"lift") {
            r.lift = i;
        } else if let Some(v) = scan_f(l, b"lift_off") {
            r.lift_off = v;
        } else if let Some(v) = scan_f(l, b"lift_on") {
            r.lift_on = v;
        } else if let Some(v) = scan_f(l, b"lift_prior") {
            r.lift_prior = v;
        } else if let Some(v) = scan_f(l, b"pull_travel") {
            r.pull_travel = v;
        } else if let Some(v) = scan_f(l, b"pad_along") {
            r.pad_along = v;
        } else if let Some(v) = scan_f(l, b"trigger_right") {
            r.moved[0] = v;
        } else if let Some(v) = scan_f(l, b"trigger_forward") {
            r.moved[1] = v;
        } else if let Some(v) = scan_f(l, b"trigger_up") {
            r.moved[2] = v;
        } else if let Some(v) = scan_f(l, b"ease_ms") {
            r.ease_ms = v;
        } else if let Some(i) = scan_i(l, b"trace") {
            r.trace = i;
        }
    }
    if !has_align || !has_reload {
        // a file from r43 or r44: each new key it has not is added to it, with what it does, and everything in it is
        // left as it is
        use std::io::Write as _;
        if let Ok(mut out) = std::fs::OpenOptions::new().append(true).create(true).open(&path) {
            let keys = format!(
                "{}{}{}",
                if ended { "" } else { "\n" },
                if has_align { "" } else { ALIGN_KEY },
                if has_reload { "" } else { RELOAD_KEY }
            );
            let _ = out.write_all(keys.replace('\n', "\r\n").as_bytes());
        }
    }
    let within = |x: f32, lo: f32, hi: f32, otherwise: f32| if x.is_finite() { cmath::clamp(x, lo, hi) } else { otherwise };
    let d = SETTINGS0;
    r.lift_off = within(r.lift_off, 0.0, 1.0, d.lift_off);
    r.lift_on = within(r.lift_on, 0.0, 1.0, d.lift_on);
    r.lift_prior = within(r.lift_prior, 0.0, 0.9, d.lift_prior);
    r.pull_travel = within(r.pull_travel, 0.0, 0.012, d.pull_travel);
    r.pad_along = within(r.pad_along, g::ALONG_LO as f32, g::ALONG_HI as f32, d.pad_along);
    for k in 0..3 {
        r.moved[k] = within(r.moved[k], -0.03, 0.03, 0.0);
    }
    r.ease_ms = within(r.ease_ms, 0.0, 1000.0, d.ease_ms);
    *s = r;
}

/// The game thread's side of the layer: what it last said, and the settings file's checks.
struct SayState {
    said_last: [GripSaid; 2],
    said_ever: [bool; 2],
    settings_checked_at: u64,
    /// the file's last write time as last read (None: not there when it was written, or no time)
    settings_seen: Option<std::time::SystemTime>,
    settings_ever: bool,
}
static SAY: Mutex<SayState> =
    Mutex::new(SayState { said_last: [SAID0; 2], said_ever: [false; 2], settings_checked_at: 0, settings_seen: None, settings_ever: false });

fn file_time(path: &std::path::Path) -> Option<Option<std::time::SystemTime>> {
    std::fs::metadata(path).ok().map(|m| m.modified().ok())
}
fn check_settings(st: &mut SayState) {
    // SAFETY: a plain OS call.
    let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
    if st.settings_ever && now.wrapping_sub(st.settings_checked_at) < 1000 {
        return;
    }
    st.settings_checked_at = now;
    let path = settings_path();
    let there = file_time(&path);
    if st.settings_ever && (there.is_none() || there.flatten() == st.settings_seen) {
        return;
    }
    let mut fresh = SETTINGS0;
    read_settings(&mut fresh); // not there: written with the defaults; a file from r43 or r44: the newer keys are added to it
    // (either writes the file, so its time is taken afterwards)
    let seen = match file_time(&path) {
        Some(t) => t,
        None => there.flatten(),
    };
    st.settings_seen = seen;
    st.settings_ever = true;
    SETTINGS.write(&fresh.words());
    log!(
        "[weapon-grip] settings read: on {}, trigger finger {}, lift {} (off {:.2}, on {:.2}, before the first pull {:.2}), travel {:.1} mm, pad {:.1} mm, triggers moved {:.1} {:.1} {:.1} mm (right, forward, up), ease {:.0} ms, trace {}, guns on the rifles' line {}, the reload's hands kept {}\n",
        fresh.enabled,
        fresh.trigger_finger,
        fresh.lift,
        f64::from(fresh.lift_off),
        f64::from(fresh.lift_on),
        f64::from(fresh.lift_prior),
        f64::from(fresh.pull_travel) * 1000.0,
        f64::from(fresh.pad_along) * 1000.0,
        f64::from(fresh.moved[0]) * 1000.0,
        f64::from(fresh.moved[1]) * 1000.0,
        f64::from(fresh.moved[2]) * 1000.0,
        f64::from(fresh.ease_ms),
        fresh.trace,
        fresh.align,
        fresh.reload_hands
    );
}

/// THE GAME THREAD'S WORD on one hand's weapon slot (side 0 the left hand's, 1 the right's), said every frame and
/// believed for SAID_FRESH_MS of pose passes (the C++ half's VRWeaponGrip native, which weapon_grip.lua called). kind: 0
/// nothing to grip (empty, fists, the arms' own cyberware), 1 a firearm with its trigger's place, 2 a firearm without,
/// 3 other held items, 4 a sledgehammer. x, y, z: the middle of the trigger's face in the weapon's own frame (x right,
/// y along the barrel, z up), m; travel: how far it goes back at a full pull, m (0: weapongrip.ini pull_travel).
/// Returns whether the layer is on (weapongrip.ini enabled).
pub fn say(side: i32, kind: i32, x: f32, y: f32, z: f32, travel: f32) -> bool {
    if !(0..=1).contains(&side) {
        return false;
    }
    let mut st = SAY.lock().unwrap_or_else(|p| p.into_inner());
    check_settings(&mut st);
    let mut s = SAID0;
    s.kind = if (0..=4).contains(&kind) { kind } else { 0 };
    let point = x.is_finite() && y.is_finite() && z.is_finite() && x.abs() < 0.5 && y.abs() < 0.5 && z.abs() < 0.5;
    if s.kind == 1 && !point {
        s.kind = 2;
    }
    if s.kind == 1 {
        s.trigger = [x, y, z];
        s.travel = if travel.is_finite() && travel > 0.0 && travel < 0.02 { travel } else { 0.0 };
    }
    s.at = ACTIVE_MS.load(Relaxed);
    let sd = side as usize;
    if !st.said_ever[sd] || st.said_last[sd].other_gun(&s) {
        st.said_ever[sd] = true;
        const NAMES: [&str; 5] = ["nothing to grip", "a firearm", "a firearm, its trigger not known", "a melee weapon", "a hammer (lower grip)"];
        if s.kind == 1 {
            cvr_host::vlog!(
                "[weapon-grip] {} hand: a firearm, its trigger {:.1} mm along the barrel and {:.1} mm up from the slot ({:.1} mm to the side), travel {:.1} mm\n",
                side_name(side),
                f64::from(y) * 1000.0,
                f64::from(z) * 1000.0,
                f64::from(x) * 1000.0,
                f64::from(s.travel) * 1000.0
            );
        } else {
            cvr_host::vlog!("[weapon-grip] {} hand: {}\n", side_name(side), NAMES[s.kind as usize]);
        }
    }
    st.said_last[sd] = s;
    SAID[sd].write(&s.words());
    drop(st);
    settings_now().enabled != 0
}

/// THE RELOAD LAYER KEPT OFF THE GUN HAND (r44): right before the reload layer (reload.rs cvr_anim_reload_finger_pose)
/// with after = false, this takes the fingers of a hand that holds a firearm while that layer has a whole hand's pose for
/// it; right after it, with after = true, it puts them back. In every pass, the layer run or not: what each hand holds
/// is counted from these calls.
pub unsafe fn guard(buf: *mut u8, after: bool) {
    if after {
        // the reload layer has run: a hand it was not to write is as it was before it
        let same = !buf.is_null() && GUARD_BUF == buf as *const u8;
        GUARD_BUF = core::ptr::null();
        for side in 0..2 {
            let h = &HANDS[side];
            if !same || !h.kept_off {
                continue;
            }
            for k in 0..h.kept_count {
                put4(br(buf, h.kept_bone[k]), &h.kept[k]);
            }
        }
        return;
    }
    GUARD_BUF = core::ptr::null();
    let bound = !buf.is_null() && g_VRBind == 4 && g_VRBoneCount > 0;
    // what each hand holds is taken once a batch of passes, like everything here that changes: the passes of a tick
    // must leave the same fingers
    let new_batch = bound && now_ms() - LAST_PASS_MS > f64::from(CyberpunkVR_VrikBatchGapMs);
    for side in 0..2 {
        let h = &mut HANDS[side];
        if !bound {
            (h.gun, h.gun_batch) = (false, false);
        }
        if new_batch {
            h.gun_batch = h.gun;
            h.gun = false; // said again by `after` in every pass: a batch it does not run in keeps nothing off
        }
        h.kept_off = false;
        h.kept_count = 0;
        if !h.gun_batch || g_VRReloadFingerActive[side] == 0 {
            continue;
        }
        let idx = if side != 0 { &g_VRSmokeFingerIdx } else { &g_VRSmokeFingerIdxL };
        let count = (if side != 0 { g_VRSmokeFingerCount } else { g_VRSmokeFingerCountL }).min(32);
        // a whole hand's pose names a joint of the middle, ring or little finger; the gun hand's own (a thumb on a
        // hammer, the index finger in a trigger) names none
        let mut named = 0;
        let mut whole = false;
        for k in 0..count.max(0) as usize {
            if g_VRReloadFingerSet[side][k] == 0 || !valid(idx[k]) {
                continue;
            }
            named += 1;
            whole = whole || lower_finger(side, idx[k]);
        }
        if !whole {
            continue;
        }
        // every finger bone the layer can write, whatever the reload names between now and then
        for k in 0..count.max(0) as usize {
            let b = idx[k];
            if !valid(b) {
                continue;
            }
            h.kept[h.kept_count] = a4(br(buf, b));
            h.kept_bone[h.kept_count] = b;
            h.kept_count += 1;
        }
        h.kept_off = true;
        if h.kept_off_told < KEPT_OFF_TOLD {
            let now = now_ms();
            if h.kept_off_told == 0 || now - h.kept_off_at > KEPT_OFF_EVERY_MS {
                h.kept_off_at = now;
                h.kept_off_told += 1;
                log!(
                    "[weapon-grip] {} hand holds a gun: a whole hand's pose of the reload layer ({} joints, at {:.2}) is kept off it{}\n",
                    side_name(side as i32),
                    named,
                    f64::from(g_VRReloadFingerBlend[side]),
                    if h.kept_off_told == KEPT_OFF_TOLD { "; not told again this session" } else { "" }
                );
            }
        }
    }
    GUARD_BUF = buf as *const u8;
}

/// BEFORE THE GLOVES: both hands' finger rotations as every layer above left them.
pub unsafe fn before(buf: *const u8) {
    PRE_BUF = core::ptr::null();
    if buf.is_null() || g_VRBind != 4 || g_VRBoneCount <= 0 {
        return;
    }
    for side in 0..2 {
        let h = &mut HANDS[side];
        let idx = if side != 0 { &g_VRSmokeFingerIdx } else { &g_VRSmokeFingerIdxL };
        let count = (if side != 0 { g_VRSmokeFingerCount } else { g_VRSmokeFingerCountL }).min(32);
        h.pre_count = 0;
        h.pre_of = [-1; 32];
        for k in 0..count.max(0) as usize {
            let b = idx[k];
            if !valid(b) {
                continue;
            }
            h.pre[h.pre_count] = a4(buf.add(b as usize * 48 + 16) as *const f32);
            if !finite4(&h.pre[h.pre_count]) {
                continue; // nothing to give back
            }
            h.pre_bone[h.pre_count] = b;
            h.pre_of[k] = h.pre_count as i32;
            h.pre_count += 1;
        }
    }
    PRE_BUF = buf;
}

/// AFTER THE GLOVES: the hold given back to a hand on a weapon, the index finger laid on a gun's trigger.
pub unsafe fn after(buf: *mut u8) {
    let took = !buf.is_null() && PRE_BUF == buf as *const u8;
    PRE_BUF = core::ptr::null();
    if buf.is_null() || g_VRBind != 4 || g_VRBoneCount <= 0 {
        // no rig to read: no hand is turned
        ALIGNED[0].reset();
        ALIGNED[1].reset();
        ALIGN_COVER = [false; 2];
        return;
    }
    let now = now_ms();
    let new_batch = now - LAST_PASS_MS > f64::from(CyberpunkVR_VrikBatchGapMs);
    LAST_PASS_MS = now;
    let since = now - LAST_BATCH_MS;
    let dt = clamp64(since / 1000.0, 0.001, 0.05) as f32;
    if new_batch {
        LAST_BATCH_MS = now;
        ACTIVE += clamp64(since, 0.0, ACTIVE_STEP_MS);
        ACTIVE_MS.store(ACTIVE as u64, Relaxed);
    }
    let ran = ACTIVE as u64;
    let read = SETTINGS.read();
    let known = read.is_some(); // weapongrip.ini has been read: the game thread's first word does that (`say`)
    let s = read.map_or(SETTINGS0, |w| GripSettings::of(&w));
    let reload = unit01(cvr_anim_reload_hand_off_weight());
    let dual = !g_pSharedHands.is_null() && *g_pSharedHands.add(SLOT_DUAL_WIELD_ACTIVE) > 0.5;
    let left_gun = cvr_anim_weapon_in_left_hand();
    let usable = s.enabled != 0 && !VRIK_UsesNativeCyberware() && CyberpunkVR_CarryLeft == 0;
    // what each hand holds, as far as this layer goes
    let mut sd = [SAID0; 2];
    let mut kind = [0i32; 2];
    let mut gun = false;
    for side in 0..2 {
        let fresh = match SAID[side].read() {
            Some(w) => {
                sd[side] = GripSaid::of(&w);
                ran.wrapping_sub(sd[side].at) < SAID_FRESH_MS
            }
            None => false,
        };
        // r102 (0.2.8.5): its grip-held gun let go of (cvr-ffi gun_flight.rs: flying, lying, or in the other hand) leaves
        // the drawing hand a free one (xinput::HAND_EMPTY): no hold, no trigger finger and no turn on it meanwhile
        let let_go = side == (if left_gun { 0 } else { 1 }) && super::xinput::HAND_EMPTY.load(Relaxed);
        let gun_hand = g_hasWeaponEquipped && (dual || side == (if left_gun { 0 } else { 1 })) && !let_go;
        let smoking = (if side == 0 { g_VRSmokeFingerActiveL } else { g_VRSmokeFingerActive }) != 0;
        kind[side] = if usable && fresh && gun_hand && !smoking { sd[side].kind } else { 0 };
        if kind[side] == 4 {
            kind[side] = 3;
            lower_hammer(buf, side);
        }
        gun = gun || kind[side] == 1 || kind[side] == 2;
        // for `guard`, from the next batch of passes. A firearm only: the belt's grenade wears the reload layer's poses,
        // whole hands', on the hand that holds it, and to the game thread a grenade in a hand's slot is a thing held
        // (kind 3).
        HANDS[side].gun = kind[side] == 1 || kind[side] == 2;
    }
    // EVERY GUN ON THE RIFLES' LINE: each hand's turn for this batch, before the arms are solved further down the pass
    if new_batch {
        for side in 0..2 {
            step_align(buf, side, kind[side], &sd[side], &s, reload, dt, now);
        }
        ALIGN_STEPPED_MS = now;
    }
    let support = if left_gun { 1 } else { 0 };
    for side in 0..2 {
        let h = &mut HANDS[side];
        let hand = if side != 0 { g_VRRightBoneIdx } else { g_VRLeftBoneIdx };
        // THE HOLD: this hand's own weapon; or the support hand on the other one's gun; or a native reload, which has
        // both hands' fingers (as the layers before the gloves hand them back: pose_hook.rs carried_fingers)
        if new_batch {
            let mut want = if kind[side] != 0 { 1.0f32 } else { 0.0 };
            if usable && kind[side] == 0 {
                if side == support && kind[1 - side] != 0 && CyberpunkVR_TwoHandActive != 0 && CyberpunkVR_DebugTwoHandHave != 0 {
                    want = cmath::max(want, unit01(CyberpunkVR_TwoHandBlend));
                }
                if gun {
                    want = cmath::max(want, reload);
                }
            }
            h.hold = g::ease(h.hold, want, dt, s.ease_ms * 0.001 / (if want > h.hold { 3.0 } else { 2.0 }));
            if (h.hold - want).abs() < 0.002 {
                h.hold = want;
            }
        }
        // THE RELOAD'S HAND (r45): the pose the reload layer laid on a hand that holds no weapon, over the gloves' fingers.
        // Before the give-back, which has the last word on a hand it is easing out of a hold. Not before weapongrip.ini
        // has been read: until then reload_hands could not be obeyed, and the hand is as it was before r45. Nor where
        // `guard` kept that layer's pose off.
        {
            let can = took && known && s.enabled != 0 && s.reload_hands != 0 && kind[side] == 0 && !h.kept_off;
            let given = if can { keep_reload_pose(buf, side, h) } else { 0 };
            if given > 0 && !h.reload_kept && (s.trace != 0 || (h.reload_told < RELOAD_TOLD && now - h.reload_at > RELOAD_EVERY_MS)) {
                h.reload_at = now;
                h.reload_told += 1;
                log!(
                    "[weapon-grip] {} hand: the reload's pose ({} joints, at {:.2}) is kept over the tracked fingers{}\n",
                    side_name(side as i32),
                    given,
                    f64::from(g_VRReloadFingerBlend[side]),
                    if h.reload_told == RELOAD_TOLD && s.trace == 0 { "; not told again this session without trace=1" } else { "" }
                );
            }
            h.reload_kept = given > 0;
        }
        if took && h.hold > 0.0 {
            give_back(buf, h);
        }
        // THE INDEX FINGER ON THE TRIGGER
        if new_batch {
            let can = kind[side] == 1
                && s.trigger_finger != 0
                && valid(hand)
                && !grasp_holding(side)
                && !cvr_anim_is_head_aim_weapon_active()
                && (g_VRReloadFingerActive[side] == 0 || h.kept_off);
            step_trigger(buf, side as i32, hand, h, &sd[side], &s, can, reload, dt, now);
        }
        if h.on > 0.0 && h.target_ok {
            for j in 0..3 {
                if !valid(h.chain[j]) {
                    continue;
                }
                let q = br(buf, h.chain[j]);
                if h.on >= 0.999 {
                    put4(q, &h.target[j]);
                } else {
                    mix_at(q, &h.target[j], h.on);
                }
            }
        }
    }
}

// EVERY GUN ON THE RIFLES' LINE, as the arms' solve takes it (pose_hook.rs fresh_solve; side 0 the left arm, 1 the
// right), in the same pass `after` stepped it in. The anim thread's, as the passes are.
/// The wrist's calibration turned by the hand's turn: called where that calibration is taken, before anything is built
/// from it. A hand that is not turned is not touched, to the bit.
pub unsafe fn align_wrist(side: usize, wrist: Q) -> Q {
    if side > 1 {
        return wrist;
    }
    ALIGN_LIVE[side] = false;
    let a = &ALIGNED[side];
    if !a.on || now_ms() - ALIGN_STEPPED_MS > ALIGN_STALE_MS {
        return wrist;
    }
    let mut turned = qmul(&wrist, &a.turn);
    if !finite4(&turned) {
        return wrist; // a calibration that is not a number stays what it is
    }
    qnorm(&mut turned);
    ALIGN_LIVE[side] = true;
    turned
}
/// The wrist's target moved so that the gun's grip stays where the unturned hand had it. hand_rot: the hand in model
/// space, built with the turned wrist.
pub unsafe fn align_shift(side: usize, hand_rot: &Q, target: &mut V3) {
    if side > 1 || !ALIGN_LIVE[side] {
        return;
    }
    let moved = rotv(hand_rot, &ALIGNED[side].shift);
    if !moved[0].is_finite() || !moved[1].is_finite() || !moved[2].is_finite() {
        return;
    }
    for k in 0..3 {
        target[k] += moved[k];
    }
}
/// The wrist without the turn: what goes by the hand and not by a gun (the holsters' zones, the weapon wheel, the menus'
/// pointer) is to stay where the controller is and point where it does. The target and the rotation the hand would have
/// had.
pub unsafe fn align_plain(side: usize, target: &V3, hand_rot: &Q) -> (V3, Q) {
    if side > 1 || !ALIGN_LIVE[side] {
        return (*target, *hand_rot);
    }
    let mut rot = qmul(hand_rot, &qconj(&ALIGNED[side].turn));
    qnorm(&mut rot);
    let moved = rotv(hand_rot, &ALIGNED[side].shift);
    if !finite4(&rot) || !moved[0].is_finite() || !moved[1].is_finite() || !moved[2].is_finite() {
        return (*target, *hand_rot);
    }
    ([target[0] - moved[0], target[1] - moved[1], target[2] - moved[2]], rot)
}
/// 0.2.5.9's per-weapon wrist turn (vrik::weapon_wrist, the overlay's "VR weapon grip" window) is for what this layer
/// does not turn. True while the hand's turn is this layer's: a firearm seen in it with align=1 (a rifle too, which our
/// line leaves as its hold has it), or this layer's turn still easing off it, or either kept while the carry has the gun
/// in the other hand -- so that no gun is turned twice. False when the layer has not stepped for ALIGN_STALE_MS.
pub unsafe fn align_covers(side: usize) -> bool {
    side <= 1 && ALIGN_COVER[side] && now_ms() - ALIGN_STEPPED_MS <= ALIGN_STALE_MS
}
