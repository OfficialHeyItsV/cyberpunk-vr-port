//! Melee for the 2.50 edition.
//!
//! A weapon in a hand is a few boxes on that hand's body (shapes.rs, from the script's weapon_body), and those boxes
//! met nothing but the other hand (hand_filters: a gun stopped by a wall turned the aim), so a blade or a club went
//! through a person whose capsules the empty palm stops on. While the script asks for it (a melee weapon in that hand,
//! not a blade's thrust, not a blade lodged: cvr-ffi's mechanics/melee_collide.rs, every frame) the boxes get the
//! hand's person bit in their group (hand_filters), so the people's kinematic capsules (people.rs) stop them as they
//! stop the palm: the weapon is held at the body, the drawn hand with it, and slides off as tracking moves on. Taken
//! up only while no box is in a person -- given the capsule while in it, PhysX throws the hand out (as other_in_gun
//! has it) -- and never while a blade's joint is asked for or holds, nor seated. Each step it notes whether a box
//! touches a person (within 2 cm), for the script's strike where the weapon is held (melee_collide.rs).
use super::body::{actor, simulating, weapon_on};
use super::loose::{global_pose, penetration};
use super::near::NearShape;
use super::people::{person_dead, person_meets_hand, person_near, person_near_n, person_owner, SELF_OWNER};
use super::px::{self, CapsuleGeometry, PxTransform};
use super::tick_ms;
use super::touch::{body_shapes, BODY_SHAPES};
use super::math::{compose, qconj, qmul, qnorm, qrot};
use core::ffi::c_void;
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering::*};
use std::sync::Mutex;

/// THIS HAND'S WEAPON BOXES MEET PEOPLE (physics thread; hand_filters reads it).
pub static mut melee_meet_on: [bool; 2] = [false; 2];
/// the same, for the script
pub static MEET_SHOWN: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
/// The script's ask (the tick it was last made; 0 none): held for 250 ms, so a script that stops asking lets go.
static WANT_AT: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
/// The last step a weapon box touched a person (within 2 cm), and whose part (people.rs's owner).
pub static TOUCH_AT: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
pub static TOUCH_OWNER: [AtomicI32; 2] = [AtomicI32::new(0), AtomicI32::new(0)];
/// MEL-27 (r84): the part touched then is a dead body's (people.rs's person_dead)
pub static TOUCH_DEAD: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
/// The switch's changes told (the first ones).
static TOLD: AtomicU32 = AtomicU32::new(0);
/// MEL-22 (r82): WHY A HAND'S WEAPON DOES NOT MEET THE PEOPLE (physics thread writes, the script reads): the bits of
/// melee_step's terms that held it back last step (NOT_*), 0 when it meets them.
static WHY_NOT: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
pub const NOT_PEOPLE: u32 = 1;
pub const NOT_ARMED: u32 = 2;
pub const NOT_SEATED: u32 = 4;
pub const NOT_JOINT: u32 = 8;
pub const NOT_HOLDING: u32 = 16;
pub const NOT_BODY: u32 = 32;
pub const NOT_SIMULATING: u32 = 64;
pub const NOT_BOXES: u32 = 128;
pub const NOT_ASKED: u32 = 256;
pub const NOT_INSIDE: u32 = 512;
/// MEL-22: the terms that held `side`'s weapon back from the people last step (NOT_* bits; 0 none).
pub fn why_not(side: usize) -> u32 {
    if side > 1 {
        return 0;
    }
    WHY_NOT[side].load(Relaxed)
}
/// MEL-22: the NOT_* bits by name.
pub fn why_not_names(bits: u32) -> String {
    const NAMES: [(u32, &str); 10] = [
        (NOT_PEOPLE, "the hands' people are off"),
        (NOT_ARMED, "the game says no weapon is out"),
        (NOT_SEATED, "seated"),
        (NOT_JOINT, "a blade's joint is busy"),
        (NOT_HOLDING, "the hand holds something"),
        (NOT_BODY, "the hand has no body yet"),
        (NOT_SIMULATING, "the hand's body is not simulated"),
        (NOT_BOXES, "no boxes on the hand"),
        (NOT_ASKED, "not asked this frame"),
        (NOT_INSIDE, "a box is inside someone, waiting until it is out"),
    ];
    let v: Vec<&str> = NAMES.iter().filter(|(b, _)| bits & b != 0).map(|(_, n)| *n).collect();
    if v.is_empty() {
        "nothing".into()
    } else {
        v.join(", ")
    }
}
/// MEL-18 (r80): THIS HAND'S WEAPON BOXES ARE AN ARM IMPLANT'S BLADE (the Mantis Blades, one on each forearm), the
/// script's say (the tick it was last made; 0 none), held 250 ms: they meet the people only, never the other hand
/// (step.rs's gun_meet_on), so the two blades and the hands still cross each other freely, as before.
static IMPLANT_AT: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
/// The script's say for this frame: `side`'s weapon boxes are an arm implant's blade (or not).
pub fn set_implant(side: usize, on: bool) {
    if side < 2 {
        IMPLANT_AT[side].store(if on { tick_ms().max(1) } else { 0 }, Relaxed);
    }
}
/// `side`'s weapon boxes are an arm implant's blade (said within 250 ms).
pub fn implant(side: usize) -> bool {
    if side > 1 {
        return false;
    }
    let at = IMPLANT_AT[side].load(Relaxed);
    at != 0 && tick_ms().wrapping_sub(at) < 250
}
const TOLD_MOST: u32 = 24;

/// The script's ask for this frame: the weapon in `side`'s hand may meet people now.
pub fn set_want(side: usize, on: bool) {
    if side < 2 {
        WANT_AT[side].store(if on { tick_ms().max(1) } else { 0 }, Relaxed);
    }
}
fn wanted(side: usize, tick: u64) -> bool {
    let at = WANT_AT[side].load(Relaxed);
    at != 0 && tick.wrapping_sub(at) < 250
}
/// The weapon in `side`'s hand touched a person within `within_ms`: whose part (people.rs's owner; 0 a part not
/// named).
pub fn touched(side: usize, within_ms: u64) -> Option<i32> {
    if side > 1 {
        return None;
    }
    let at = TOUCH_AT[side].load(Relaxed);
    (at != 0 && tick_ms().wrapping_sub(at) <= within_ms).then(|| TOUCH_OWNER[side].load(Relaxed))
}
/// MEL-27 (r84): the weapon in `side`'s hand touched a person within `within_ms`: whether that part is a dead body's.
pub fn touched_dead(side: usize, within_ms: u64) -> Option<bool> {
    touched(side, within_ms).map(|_| TOUCH_DEAD[side].load(Relaxed))
}

static mut BOXES: [NearShape; BODY_SHAPES] = [NearShape::ZERO; BODY_SHAPES];
/// A person's part this hand's weapon boxes are in, grown by `grow` (the people as posed this step, the boxes at the
/// hand's body as it stands): its owner, or None.
unsafe fn weapon_in_person(side: usize, grow: f32) -> Option<i32> {
    weapon_in_person_dead(side, grow).map(|(owner, _)| owner)
}
/// MEL-27 (r84): the same, with whether that part is a dead body's.
unsafe fn weapon_in_person_dead(side: usize, grow: f32) -> Option<(i32, bool)> {
    if actor[side].is_null() {
        return None;
    }
    weapon_in_person_full(side, &global_pose(actor[side]), grow)
}
/// MEL-21 (r82): the same with the hand's body at `at` (PhysX's space): a person's part its weapon boxes would be in.
pub unsafe fn weapon_in_person_at(side: usize, at: &PxTransform, grow: f32) -> Option<i32> {
    weapon_in_person_full(side, at, grow).map(|(owner, _)| owner)
}
/// MEL-27 (r84): weapon_in_person_at with whether the part is a dead body's.
unsafe fn weapon_in_person_full(side: usize, at: &PxTransform, grow: f32) -> Option<(i32, bool)> {
    if actor[side].is_null() || weapon_on[side] <= 0 || person_near_n == 0 {
        return None;
    }
    let bs = body_shapes(side)?;
    let at = *at;
    let mut n = 0usize;
    for b in bs.s.iter().take(bs.n.min(BODY_SHAPES)) {
        if b.part != 3 || n >= BODY_SHAPES {
            continue;
        }
        let e = &mut BOXES[n];
        n += 1;
        e.geometry.0 = [0; 64];
        e.geometry.0[..16].copy_from_slice(&b.geometry);
        e.kind = b.kind();
        let (q, p) = compose(&at.q, &at.p, &b.local.q, &b.local.p);
        e.pose = PxTransform { q, p };
    }
    if n == 0 {
        return None;
    }
    // the people within the weapon's reach of the hand (a capsule's middle within 2.2 m: the longest blade and a long
    // capsule's half)
    for i in 0..person_near_n.min(person_near.len()) {
        if !person_meets_hand(i, side) || person_owner[i] == SELF_OWNER {
            continue;
        }
        let shape = &person_near[i];
        if shape.kind != px::GEOM_CAPSULE {
            continue;
        }
        let d2: f32 = (0..3).map(|k| (shape.pose.p[k] - at.p[k]) * (shape.pose.p[k] - at.p[k])).sum();
        if !(d2 < 2.2 * 2.2) {
            continue;
        }
        // SAFETY: 12 of the copied geometry's bytes, the capsule kind() says they hold.
        let mut g: CapsuleGeometry = core::ptr::read_unaligned(shape.geometry.0.as_ptr().cast());
        g.radius += grow;
        let gp = (&g as *const CapsuleGeometry).cast::<c_void>();
        for e in BOXES.iter().take(n) {
            if penetration(gp, &shape.pose, e).is_some_and(|(_, d)| d > 0.0) {
                return Some((person_owner[i], person_dead[i]));
            }
        }
    }
    None
}

/// MeleeStep (physics thread, before each step, after the people are posed): the switch for each hand, and the touch.
pub unsafe fn melee_step(armed: bool, seated: bool, holding: i32, people_on: bool) {
    let tick = tick_ms();
    let joint = super::blade::blade_joint_busy();
    for side in 0..2 {
        let want = people_on && armed && !seated && !joint && holding & (1 << side) == 0 && !actor[side].is_null() && simulating[side] && weapon_on[side] > 0 && wanted(side, tick);
        let was = melee_meet_on[side];
        // MEL-22 (r82): what held it back, for the script's line
        let mut why = 0u32;
        for (held, bit) in [
            (!people_on, NOT_PEOPLE),
            (!armed, NOT_ARMED),
            (seated, NOT_SEATED),
            (joint, NOT_JOINT),
            (holding & (1 << side) != 0, NOT_HOLDING),
            (actor[side].is_null(), NOT_BODY),
            (!simulating[side], NOT_SIMULATING),
            (weapon_on[side] <= 0, NOT_BOXES),
            (!wanted(side, tick), NOT_ASKED),
        ] {
            if held {
                why |= bit;
            }
        }
        if !want {
            melee_meet_on[side] = false;
        } else if !melee_meet_on[side] {
            if weapon_in_person(side, 0.01).is_none() {
                melee_meet_on[side] = true;
            } else {
                why |= NOT_INSIDE;
            }
        }
        WHY_NOT[side].store(if melee_meet_on[side] { 0 } else { why }, Relaxed);
        if melee_meet_on[side] != was && TOLD.fetch_add(1, Relaxed) < TOLD_MOST {
            cvr_host::vlog!( // LOG-02 (r101): only with the launcher's DEBUG
                "[physhands] the melee weapon in the {} hand {} people (MEL-02)\n",
                if side == 1 { "right" } else { "left" },
                if melee_meet_on[side] { "stops on" } else { "no longer stops on" }
            );
        }
        MEET_SHOWN[side].store(melee_meet_on[side], Relaxed);
        if melee_meet_on[side] {
            if let Some((owner, dead)) = weapon_in_person_dead(side, 0.02) {
                TOUCH_OWNER[side].store(owner, Relaxed);
                TOUCH_DEAD[side].store(dead, Relaxed);
                TOUCH_AT[side].store(tick.max(1), Relaxed);
                // CAM-04 (r86): the weapon on a dead body's part: the view held as through a strike (MEL-21's switch)
                if dead && cvr_settings::melee_force::corpse_steady_on() {
                    crate::vrik::shot_camera_hold::note_melee_touch();
                }
            }
        }
    }
}

/// THE DRAWN HAND SHORT OF TRACKING (animation thread writes, the script reads), the game's world, as the last solve had
/// it: the drawn hand's place, tracking's, and the turn from the drawn hand's to tracking's -- a weapon held at a body
/// leaves the hand that far behind (and turned off) where the player's hand is. Applied to a point of the drawn weapon
/// (to_hand), it gives that point where the hand is.
#[derive(Clone, Copy)]
pub struct HandLag {
    pub drawn: [f32; 3],
    pub track: [f32; 3],
    pub turn: [f32; 4],
}
impl HandLag {
    /// A point of what the drawn hand holds, carried with the hand to where tracking has it.
    pub fn to_hand(&self, p: &[f32; 3]) -> [f32; 3] {
        let r = qrot(&self.turn, &[p[0] - self.drawn[0], p[1] - self.drawn[1], p[2] - self.drawn[2]]);
        [self.track[0] + r[0], self.track[1] + r[1], self.track[2] + r[2]]
    }
    /// A direction of what the drawn hand holds, turned with the hand.
    pub fn turned(&self, d: &[f32; 3]) -> [f32; 3] {
        qrot(&self.turn, d)
    }
    /// How far the hand is drawn from tracking's place.
    pub fn distance(&self) -> f32 {
        let d = [self.track[0] - self.drawn[0], self.track[1] - self.drawn[1], self.track[2] - self.drawn[2]];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    }
}
static LAG: [Mutex<(HandLag, u64)>; 2] = [
    Mutex::new((HandLag { drawn: [0.0; 3], track: [0.0; 3], turn: [0.0, 0.0, 0.0, 1.0] }, 0)),
    Mutex::new((HandLag { drawn: [0.0; 3], track: [0.0; 3], turn: [0.0, 0.0, 0.0, 1.0] }, 0)),
];
/// The drawn hand's place and world turn (None: not turned by the solve, tracking's), and tracking's.
pub fn note_lag(side: usize, drawn: &[f32; 3], track: &[f32; 3], drawn_rot: Option<&[f32; 4]>, track_rot: &[f32; 4]) {
    if side > 1 {
        return;
    }
    let mut turn = [0.0f32, 0.0, 0.0, 1.0];
    if let Some(dr) = drawn_rot {
        turn = qmul(track_rot, &qconj(dr));
        if !qnorm(&mut turn) {
            turn = [0.0, 0.0, 0.0, 1.0];
        }
    }
    let all = drawn.iter().chain(track.iter()).chain(turn.iter()).all(|v| v.is_finite());
    if !all {
        return;
    }
    *LAG[side].lock().unwrap_or_else(|p| p.into_inner()) = (HandLag { drawn: *drawn, track: *track, turn }, tick_ms().max(1));
}
/// The hand's lag as last drawn, when within `within_ms`.
pub fn lag(side: usize, within_ms: u64) -> Option<HandLag> {
    if side > 1 {
        return None;
    }
    let (l, at) = *LAG[side].lock().unwrap_or_else(|p| p.into_inner());
    (at != 0 && tick_ms().wrapping_sub(at) <= within_ms).then_some(l)
}
