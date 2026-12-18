//! Melee collide for the 2.50 edition.
//!
//! The physics hands (cvr-rig's physhands) carry the weapon in a hand as boxes on that hand's body, and those boxes
//! met only the other hand: a blade or a club went through a person whose capsules the empty palm stops on. Every
//! frame of an ordinary melee weapon in hand (weapon_combat.rs) this asks the physics hands to let that hand's weapon
//! boxes meet the people (physhands/melee.rs), unless F10's "Weapons stop on bodies (MEL-02)" is off, the weapon is
//! fists, or a blade is being thrust tip first (its stab and its lodging go in as before: the thrust's direction is
//! the controller's own motion along the blade, held 0.35 s). The weapon is then held at the body, the drawn hand
//! with it.
//!
//! THE STRIKE. The melee hit is found by sweeping the weapon as drawn between frames against the person's hit shapes
//! (melee.rs contacts, blade sweep): a weapon held at the body's capsule would never reach them. So while the weapon
//! touches a person (within 2 cm, the last 0.2 s), the sweep is made where the player's hand is: the drawn weapon moved
//! on by how far the drawn hand is short of tracking (physhands/melee.rs's lag; at most 0.6 m). The swing, its speed and
//! everything after it are the game's and the port's as before; the blade's lodged pose still has the weapon as drawn.
//! A weapon with no boxes of its own (only the katana, the baton and three knives have them, weapon_shapes.json) gets a
//! line of boxes from the grip to its end (melee_boxes, for hand_collision's weapon_body).
use super::menu_rt as r;
use crate::script_call::Value;
use cvr_rig::vrik::physhands::melee as phys;
use cvr_settings::melee_force as mf;
use red4ext_abi::handle::Handle;
use std::sync::Mutex;

type V4 = [f32; 4];

struct State {
    /// a blade's thrust: the physics may not take its boxes until then (sim time)
    thrust_until: f64,
    /// the hand the weapon was in last frame (0 left, 1 right), -1 none
    side: i32,
    /// the strike sweeping where the hand is, told (episodes)
    held_told: u32,
    holding: bool,
    said: bool,
    thrusts_told: u32,
    /// MEL-12: slow pushes tip first that stopped on the body, told
    pushes_told: u32,
    /// MEL-11: the people asked for until then (an ordinary melee weapon in hand), and said once
    people_until: Option<std::time::Instant>,
    people_said: bool,
    /// asked since (sim time), and whether a weapon asked for 3 s that the physics never took was told
    want_since: f64,
    untaken_told: bool,
    /// the hand's speed (m/s) and when it was measured (monotonic time)
    speed: f64,
    speed_at: f64,
    /// a stroke against a body: since its touch, its speed, its catch (s), when it is let through, and until when it
    /// goes through
    in_touch: bool,
    last_touch: f64,
    contact_speed: f64,
    catch: f64,
    pass_at: f64,
    passing_until: f64,
    contacts_told: u32,
}
static STATE: Mutex<State> = Mutex::new(State {
    thrust_until: -1.0,
    side: -1,
    held_told: 0,
    holding: false,
    said: false,
    thrusts_told: 0,
    pushes_told: 0,
    people_until: None,
    people_said: false,
    want_since: -1.0,
    untaken_told: false,
    speed: 0.0,
    speed_at: -1.0,
    in_touch: false,
    last_touch: -1.0,
    contact_speed: 0.0,
    catch: 0.0,
    pass_at: -1.0,
    passing_until: -1.0,
    contacts_told: 0,
});
fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    f(&mut STATE.lock().unwrap_or_else(|p| p.into_inner()))
}
fn native<T: crate::script_call::Ret>(name: &str, values: &[Value]) -> Option<T> {
    super::belt::native::<T>(name, values)
}
/// How long a weapon held at a body counts as touching it, and how far the strike may be moved on to the hand.
const TOUCH_MS: u64 = 200;
const MOST_LAG: f32 = 0.6;
/// a blade's thrust: tip first at this speed and along the blade by this much (cosine), and held this long
const THRUST_SPEED: f64 = 0.8;
const THRUST_ALONG: f64 = 0.7;
const THRUST_HOLD: f64 = 0.35;
/// a stroke let through a body goes through this long (s); it touches while it was within 2 cm in the last 60 ms
const PASS_HOLD: f64 = 0.3;
const TOUCHING_MS: u64 = 60;
/// MEL-11: how long one frame's ask for the people holds (s)
const PEOPLE_HOLD: f64 = 0.25;

/// MEL-11 (r76): hand_collision, each frame a weapon is held that is not a gun: whether the people near the hands are
/// made for it -- while weapon_combat asked for an ordinary melee weapon's boxes to meet them in the last 0.25 s and F10's
/// MEL-02 and MEL-11 are on. Said once.
pub(in crate::mechanics) fn people_wanted() -> bool {
    if !mf::collide_on() || !mf::people_solid_on() {
        return false;
    }
    // MEL-18 (r80): the Mantis Blades' ask as well
    let implant = implant_with(|m| m.people_until.is_some_and(|t| std::time::Instant::now() <= t));
    let (on, first) = with(|s| {
        let on = implant || s.people_until.is_some_and(|t| std::time::Instant::now() <= t);
        (on, on && !std::mem::replace(&mut s.people_said, true))
    });
    if first {
        cvr_host::log!("[melee-collide] bodies solid to your melee weapon (MEL-11): the people near the hands are given to the physics while a melee weapon is in hand, so it stops on them\n");
    }
    on
}

/// A stroke against a body this frame (`touching`): whether it goes through now, and a carry-through just begun (its
/// speed, its catch) or a stop (its speed, no catch).
fn contact_step(s: &mut State, now: f64, touching: bool) -> (bool, Option<(f64, Option<f64>)>) {
    if now < s.last_touch || s.passing_until - now > PASS_HOLD + 0.01 || s.pass_at - now > 0.2 {
        // the time went back (a load): start over
        s.in_touch = false;
        s.last_touch = -1.0;
        s.pass_at = -1.0;
        s.passing_until = -1.0;
    }
    // a stroke going through is not met again until it has gone through
    let touching = touching && now >= s.passing_until;
    let mut told = None;
    if touching {
        if !s.in_touch {
            s.in_touch = true;
            let speed = if now >= s.speed_at && now - s.speed_at <= 0.1 { s.speed } else { 0.0 };
            s.contact_speed = speed;
            let catch = if mf::pass_on() { mf::catch_secs(speed, f64::from(mf::pass_speed())) } else { None };
            s.pass_at = catch.map_or(-1.0, |c| now + c);
            s.catch = catch.unwrap_or(0.0);
            if catch.is_none() {
                told = Some((speed, None));
            }
        }
        s.last_touch = now;
    } else if s.in_touch && now - s.last_touch > 0.1 {
        s.in_touch = false;
        s.pass_at = -1.0;
    }
    if s.pass_at >= 0.0 && now >= s.pass_at {
        s.pass_at = -1.0;
        s.in_touch = false;
        s.passing_until = now + PASS_HOLD;
        told = Some((s.contact_speed, Some(s.catch)));
    }
    (now < s.passing_until, told)
}

fn weapon_side() -> i32 {
    if native::<bool>("VRWeaponInLeftHand", &[]) == Some(true) {
        0
    } else {
        1
    }
}

/// weapon_combat.rs, before an ordinary melee weapon's sweep: the physics hands asked to let its boxes meet people (or
/// not), and the place and direction the strike sweeps with -- the weapon as drawn, carried to where the hand is (its
/// place and its turn) while the weapon is held at a body.
pub(super) fn frame(weapon: &Handle, drawn: V4, forward: V4) -> (V4, V4) {
    let side = weapon_side();
    let previous = with(|s| std::mem::replace(&mut s.side, side));
    if previous >= 0 && previous != side {
        phys::set_want(previous as usize, false);
    }
    let fists = super::melee::weapon_is_type(weapon, "Wea_Fists");
    // MEL-11 (r76): the people near the hands asked for while a melee weapon is in hand (a thrust keeps them: only its
    // own boxes go off)
    if mf::collide_on() && !weapon.is_null() && !fists {
        let until = std::time::Instant::now() + std::time::Duration::from_secs_f64(PEOPLE_HOLD);
        with(|s| s.people_until = Some(until));
    }
    let now = super::gesture_time::now();
    // a thrust's hold (a load's time jump back does not hold it longer)
    let thrust = with(|s| now < s.thrust_until && s.thrust_until - now <= THRUST_HOLD + 0.01);
    let mut want = mf::collide_on() && !weapon.is_null() && !fists && !thrust;
    // a fast stroke caught on a body a moment, then let through
    let met = want && phys::MEET_SHOWN[side as usize].load(core::sync::atomic::Ordering::Relaxed) && phys::touched(side as usize, TOUCHING_MS).is_some();
    let (passing, told) = with(|s| contact_step(s, now, met));
    if passing {
        want = false;
    }
    if let Some((speed, catch)) = told {
        mf::publish_contact(mf::LastContact { speed: speed as f32, carried: catch.is_some(), caught_ms: (1000.0 * catch.unwrap_or(0.0)) as f32 });
        let line = with(|s| {
            s.contacts_told += 1;
            s.contacts_told <= 40
        });
        if line {
            match catch {
                Some(c) => cvr_host::vlog!("[melee-collide] a stroke at {:.1} m/s met a body: caught {:.0} ms, then carried through (MEL-02)\n", speed, 1000.0 * c),
                None => cvr_host::vlog!(
                    "[melee-collide] a stroke at {:.1} m/s met a body: it stops there (carry-through from {:.1} m/s{}) (MEL-02)\n",
                    speed,
                    mf::pass_speed(),
                    if mf::pass_on() { "" } else { ", off" }
                ),
            }
        }
    }
    phys::set_want(side as usize, want);
    let first = want && with(|s| !std::mem::replace(&mut s.said, true));
    if first {
        cvr_host::log!(
            "[melee-collide] melee weapons stop on bodies (MEL-02): the weapon in the {} hand is asked to meet people; a blade's thrust still goes in (F10 > Controls > PHYSICAL MELEE)\n",
            if side == 1 { "right" } else { "left" }
        );
    }
    let as_drawn = (drawn, forward);
    let taken = phys::MEET_SHOWN[side as usize].load(core::sync::atomic::Ordering::Relaxed);
    // asked for 3 s and never taken: no boxes for this weapon, or the hands' physics off (said once)
    let untaken = with(|s| {
        if !want || taken {
            s.want_since = -1.0;
            return false;
        }
        if s.want_since < 0.0 || now < s.want_since {
            s.want_since = now;
        }
        now - s.want_since > 3.0 && !std::mem::replace(&mut s.untaken_told, true)
    });
    if untaken {
        cvr_host::log!("[melee-collide] the weapon in hand was asked to stop on bodies for 3 s and the physics hands have not taken it: no collision boxes for it, or the hands' physics or their people are off (MEL-02)\n");
    }
    if !want || !taken || phys::touched(side as usize, TOUCH_MS).is_none() {
        with(|s| s.holding = false);
        return as_drawn;
    }
    // the strike where the hand is, while the weapon is held at a person
    let Some(lag) = phys::lag(side as usize, 100) else { return as_drawn };
    let n = lag.distance();
    if !(n.is_finite() && n >= 0.01 && n <= MOST_LAG) {
        return as_drawn;
    }
    let p = lag.to_hand(&[drawn[0], drawn[1], drawn[2]]);
    let f = lag.turned(&[forward[0], forward[1], forward[2]]);
    if !p.iter().chain(f.iter()).all(|v| v.is_finite()) {
        return as_drawn;
    }
    let tell = n >= 0.03
        && with(|s| {
            let fresh = !std::mem::replace(&mut s.holding, true);
            if fresh {
                s.held_told += 1;
            }
            fresh && s.held_told <= 30
        });
    if tell {
        cvr_host::vlog!("[melee-collide] the weapon is held at a body {:.0} cm short of the hand: the strike sweeps where the hand is (MEL-02)\n", 100.0 * n);
    }
    ([p[0], p[1], p[2], drawn[3]], [f[0], f[1], f[2], forward[3]])
}
/// weapon_combat.rs, any frame without an ordinary melee weapon in hand: nothing asked of the physics.
pub(super) fn idle() {
    with(|s| s.people_until = None);
    let side = with(|s| std::mem::replace(&mut s.side, -1));
    if side >= 0 {
        phys::set_want(side as usize, false);
    }
}
/// weapon_combat.rs ordinary_update: the controller's motion this interval (the world's, `seconds` long) and the blade's
/// direction: a blade moved tip first is a thrust, and its boxes are kept off people for a moment.
pub(super) fn note_motion(weapon: &Handle, motion: V4, seconds: f64, forward: [f64; 3]) {
    if !(seconds > 0.0) || motion[3] < 0.0 {
        return;
    }
    let m = [f64::from(motion[0]), f64::from(motion[1]), f64::from(motion[2])];
    let d = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt();
    // the hand's speed, for a stroke that meets a body
    if d.is_finite() {
        let now = super::gesture_time::now();
        with(|s| {
            s.speed = d / seconds;
            s.speed_at = now;
        });
    }
    if super::blade::kind(weapon) <= 0 {
        return;
    }
    let f = (forward[0] * forward[0] + forward[1] * forward[1] + forward[2] * forward[2]).sqrt();
    if !(d.is_finite() && f > 0.5) || d / seconds < THRUST_SPEED {
        return;
    }
    let along = (m[0] * forward[0] + m[1] * forward[1] + m[2] * forward[2]) / (d * f);
    if along < THRUST_ALONG {
        return;
    }
    // MEL-12 (r76): tip first but slower than a strike: a push, its boxes kept on people, so it stops on the body
    let least = mf::thrust_least(THRUST_SPEED, f64::from(mf::strike_speed()), mf::arm_strike_on(), mf::strike_on());
    if d / seconds < least {
        let tell = with(|s| {
            s.pushes_told += 1;
            s.pushes_told <= 10
        });
        if tell {
            cvr_host::vlog!("[melee-collide] a blade pushed tip first at {:.1} m/s, under the strike speed {least:.1} m/s: not a stab, it stops on a body (MEL-12)\n", d / seconds);
        }
        return;
    }
    let now = super::gesture_time::now();
    let tell = with(|s| {
        let fresh = now >= s.thrust_until;
        s.thrust_until = now + THRUST_HOLD;
        if fresh {
            s.thrusts_told += 1;
        }
        fresh && s.thrusts_told <= 20
    });
    if tell {
        cvr_host::vlog!("[melee-collide] a blade's thrust at {:.1} m/s: it goes in, not stopped on a body (MEL-02)\n", d / seconds);
    }
}

// ---------------------------------------------------------------- the boxes of a weapon that has none
/// The melee item types, with the half thickness of their line of boxes and of the last one (a head).
const KINDS: [(&str, f32, f32); 14] = [
    ("Wea_Knife", 0.012, 0.012),
    ("Wea_ShortBlade", 0.012, 0.012),
    ("Wea_Machete", 0.015, 0.02),
    ("Wea_Katana", 0.012, 0.012),
    ("Wea_Sword", 0.015, 0.015),
    ("Wea_LongBlade", 0.015, 0.015),
    ("Wea_Chainsword", 0.02, 0.02),
    ("Wea_Axe", 0.02, 0.05),
    ("Wea_OneHandedClub", 0.025, 0.03),
    ("Wea_TwoHandedClub", 0.03, 0.04),
    ("Wea_Melee", 0.025, 0.03),
    ("Cyb_MantisBlades", 0.0, 0.0),
    ("Cyb_StrongArms", 0.0, 0.0),
    ("Wea_Fists", 0.0, 0.0),
];
/// hand_collision.rs weapon_parts, for a weapon whose mesh family has no boxes: a melee weapon's line of boxes from
/// just above the grip to its end (blade::local_end, the weapon's own frame), as weapon_shapes.json's boxes are given
/// ([min x, max x, min y, max y, min z, max z]); None for anything else (a gun keeps none, as before).
pub(in crate::mechanics) fn melee_boxes(weapon: &Handle) -> Option<(Vec<[f32; 6]>, String)> {
    if weapon.is_null() || !r::is_a(weapon, "WeaponObject") || super::melee::kind(weapon) != 0 {
        return None;
    }
    if super::melee::weapon_is_type(weapon, "Wea_Hammer") {
        return Some((super::hammer::BOXES.to_vec(), "Wea_Hammer (lower grip, shaft and steel head)".into()));
    }
    let (kind, half, head) = KINDS.iter().copied().find(|(t, _, _)| super::melee::weapon_is_type(weapon, t))?;
    if half <= 0.0 {
        return None;
    }
    let end = super::blade::local_end(weapon);
    let reach = (end[0] * end[0] + end[1] * end[1] + end[2] * end[2]).sqrt();
    if !(reach.is_finite() && (0.2..=2.0).contains(&reach)) {
        return None;
    }
    let dir = [end[0] / reach, end[1] / reach, end[2] / reach];
    let from = 0.06f32;
    let n = (((reach - from) / 0.14).ceil() as usize).clamp(1, 10);
    let mut boxes = Vec::with_capacity(n);
    for i in 0..n {
        let t0 = from + (reach - from) * i as f32 / n as f32;
        let t1 = from + (reach - from) * (i + 1) as f32 / n as f32;
        let h = if i + 1 == n { head } else { half };
        let mut b = [0.0f32; 6];
        for k in 0..3 {
            let (a, c) = (dir[k] * t0, dir[k] * t1);
            b[2 * k] = a.min(c) - h;
            b[2 * k + 1] = a.max(c) + h;
        }
        boxes.push(b);
    }
    Some((boxes, format!("{kind} (MEL-02: {n} boxes to {reach:.2} m)")))
}

// ---------------------------------------------------------------- MEL-18 (r80): the Mantis Blades
/// One forearm's blade: as drawn this frame (world), and its stroke against a body (contact_step's, for this blade).
#[derive(Clone, Copy)]
struct Blade {
    /// the blade's hinge and tip as drawn, and when (None: not drawn lately)
    base: [f32; 3],
    tip: [f32; 3],
    /// MEL-24 (r82): the blade's line (unit, from its hinge through blade05) and its back (unit, square to it; None
    /// without VRCyberwarePoint 3)
    along: [f32; 3],
    back: Option<[f32; 3]>,
    at: Option<std::time::Instant>,
    /// the tip last frame (sim time), for a thrust
    last_tip: Option<([f32; 3], f64)>,
    thrust_until: f64,
    speed: f64,
    speed_at: f64,
    in_touch: bool,
    last_touch: f64,
    contact_speed: f64,
    catch: f64,
    pass_at: f64,
    passing_until: f64,
    want_since: f64,
    untaken_told: bool,
    holding: bool,
}
const BLADE: Blade = Blade {
    base: [0.0; 3],
    tip: [0.0; 3],
    along: [0.0; 3],
    back: None,
    at: None,
    last_tip: None,
    thrust_until: -1.0,
    speed: 0.0,
    speed_at: -1.0,
    in_touch: false,
    last_touch: -1.0,
    contact_speed: 0.0,
    catch: 0.0,
    pass_at: -1.0,
    passing_until: -1.0,
    want_since: -1.0,
    untaken_told: false,
    holding: false,
};
struct Implant {
    blades: [Blade; 2],
    people_until: Option<std::time::Instant>,
    said: bool,
    contacts_told: u32,
    thrusts_told: u32,
    pushes_told: u32,
    held_told: u32,
    /// MEL-19 (r80): each blade's last strike (sim time; -1 none), and the both-at-once lines said
    struck_at: [f64; 2],
    both_told: u32,
    /// MEL-24 (r82): each blade's tip and back as the port gives them, told (bit 1 seen, 2 not seen)
    points_told: [u8; 2],
}
static IMPLANT: Mutex<Implant> =
    Mutex::new(Implant { blades: [BLADE; 2], people_until: None, said: false, contacts_told: 0, thrusts_told: 0, pushes_told: 0, held_told: 0, struck_at: [-1.0; 2], both_told: 0, points_told: [0; 2] });
fn implant_with<T>(f: impl FnOnce(&mut Implant) -> T) -> T {
    f(&mut IMPLANT.lock().unwrap_or_else(|p| p.into_inner()))
}
/// How long a blade's line, given each frame, stands for hand_collision (s).
const LINE_HOLD: f64 = 0.25;
/// MEL-22 (r82): the player was replaced (a load, a death's reload): each blade's state and the melee weapon's stroke
/// start over, and the "not taken" line may be told again. Said once a load.
pub(in crate::mechanics) fn player_changed() {
    let blades = implant_with(|m| {
        let had = m.blades.iter().any(|b| b.at.is_some() || b.in_touch || b.passing_until >= 0.0);
        m.blades = [BLADE; 2];
        m.points_told = [0; 2];
        m.struck_at = [-1.0; 2];
        m.people_until = None;
        had
    });
    with(|s| {
        s.thrust_until = -1.0;
        s.side = -1;
        s.holding = false;
        s.people_until = None;
        s.want_since = -1.0;
        s.untaken_told = false;
        s.speed_at = -1.0;
        s.in_touch = false;
        s.last_touch = -1.0;
        s.pass_at = -1.0;
        s.passing_until = -1.0;
    });
    for side in 0..2 {
        phys::set_want(side, false);
        phys::set_implant(side, false);
    }
    cvr_host::vlog!("[melee-collide] a new player (a load): the melee weapon's and the Mantis Blades' strokes start over{} (MEL-22)\n", if blades { ", a blade's contact let go" } else { "" });
}
fn side_name(side: usize) -> &'static str {
    if side == 1 {
        "right"
    } else {
        "left"
    }
}

/// contact_step for one blade: the same rule, its own stroke. MEL-23 (r82): `carry` whether a fast stroke may carry
/// through (contact_step's F10 switch; never for the Mantis Blades while "never pass through" is on).
fn blade_step(b: &mut Blade, now: f64, touching: bool, carry: bool) -> (bool, Option<(f64, Option<f64>)>) {
    if now < b.last_touch || b.passing_until - now > PASS_HOLD + 0.01 || b.pass_at - now > 0.2 {
        // the time went back (a load): start over
        b.in_touch = false;
        b.last_touch = -1.0;
        b.pass_at = -1.0;
        b.passing_until = -1.0;
    }
    // a stroke going through is not met again until it has gone through
    let touching = touching && now >= b.passing_until;
    let mut told = None;
    if touching {
        if !b.in_touch {
            b.in_touch = true;
            let speed = if now >= b.speed_at && now - b.speed_at <= 0.1 { b.speed } else { 0.0 };
            b.contact_speed = speed;
            let catch = if carry { mf::catch_secs(speed, f64::from(mf::pass_speed())) } else { None };
            b.pass_at = catch.map_or(-1.0, |c| now + c);
            b.catch = catch.unwrap_or(0.0);
            if catch.is_none() {
                told = Some((speed, None));
            }
        }
        b.last_touch = now;
    } else if b.in_touch && now - b.last_touch > 0.1 {
        b.in_touch = false;
        b.pass_at = -1.0;
    }
    if b.pass_at >= 0.0 && now >= b.pass_at {
        b.pass_at = -1.0;
        b.in_touch = false;
        b.passing_until = now + PASS_HOLD;
        told = Some((b.contact_speed, Some(b.catch)));
    }
    (now < b.passing_until, told)
}

/// A blade moved tip first (`along`, its motion's cosine with the blade) at `speed` m/s: true for a stab (MEL-02's thrust
/// from MEL-12's least speed), its boxes kept off the people a moment.
fn blade_thrust(along: f64, speed: f64) -> Option<bool> {
    if !(speed.is_finite() && along.is_finite()) || speed < THRUST_SPEED || along < THRUST_ALONG {
        return None;
    }
    let least = mf::thrust_least(THRUST_SPEED, f64::from(mf::strike_speed()), mf::arm_strike_on(), mf::strike_on());
    Some(speed >= least)
}

/// MEL-18 (r80): weapon_combat.rs cyber_update, every frame of the Mantis Blades, for each forearm's blade (`side` 0 the
/// left, 1 the right) before its contacts: `points` the blade as drawn (VRCyberwarePoint: its hinge, then its tip; fewer
/// than two: not out), `hand_speed` the hand's stroke speed (m/s). The physics hands asked to let this blade's boxes
/// meet the people (or not), and the points its strike sweeps: as drawn, or carried to where the hand is while the blade
/// is held at a body.
pub(super) fn implant_frame(side: usize, points: &[V4], hand_speed: f64) -> Vec<V4> {
    if side > 1 {
        return points.to_vec();
    }
    let out = points.len() >= 2 && points.iter().all(|p| p[0].is_finite() && p[1].is_finite() && p[2].is_finite());
    // MEL-24 (r82): the visible tip, for the boxes and for the strike's sweep (stopping on bodies or not), and the
    // blade's back, for its boxes
    let tipped: Vec<V4>;
    let (mut along, mut back) = ([0.0f32; 3], None);
    let points: &[V4] = if out {
        let mut p = points.to_vec();
        let (h, l) = (p[0], p[p.len() - 1]);
        let (t, a, k) = measured(side, [h[0], h[1], h[2]], [l[0], l[1], l[2]]);
        (along, back) = (a, k);
        let n = p.len();
        p[n - 1] = [t[0], t[1], t[2], l[3]];
        tipped = p;
        &tipped
    } else {
        points
    };
    let on = out && mf::collide_on() && mf::mantis_collide_on();
    phys::set_implant(side, on);
    let now = super::melee::sim_time();
    if !on {
        phys::set_want(side, false);
        implant_with(|m| {
            m.blades[side].at = None;
            m.blades[side].last_tip = None;
            m.blades[side].holding = false;
        });
        return points.to_vec();
    }
    let (base, tip) = ([points[0][0], points[0][1], points[0][2]], {
        let t = points[points.len() - 1];
        [t[0], t[1], t[2]]
    });
    let instant = std::time::Instant::now();
    // the line for hand_collision's boxes, the people asked for (MEL-11), the hand's speed, and a thrust (MEL-12)
    let thrust = implant_with(|m| {
        m.people_until = Some(instant + std::time::Duration::from_secs_f64(PEOPLE_HOLD));
        let b = &mut m.blades[side];
        (b.base, b.tip, b.at) = (base, tip, Some(instant));
        (b.along, b.back) = (along, back);
        if hand_speed.is_finite() {
            (b.speed, b.speed_at) = (hand_speed, now);
        }
        let mut stab = None;
        if let Some((last, at)) = b.last_tip {
            let dt = now - at;
            if dt > 0.0 && dt <= 0.1 {
                let m3 = [f64::from(tip[0] - last[0]), f64::from(tip[1] - last[1]), f64::from(tip[2] - last[2])];
                let along_blade = [f64::from(tip[0] - base[0]), f64::from(tip[1] - base[1]), f64::from(tip[2] - base[2])];
                let (d, f) = ((m3[0] * m3[0] + m3[1] * m3[1] + m3[2] * m3[2]).sqrt(), (along_blade[0] * along_blade[0] + along_blade[1] * along_blade[1] + along_blade[2] * along_blade[2]).sqrt());
                if d > 1e-4 && f > 0.05 {
                    let along = (m3[0] * along_blade[0] + m3[1] * along_blade[1] + m3[2] * along_blade[2]) / (d * f);
                    // the blade's motion no faster than the hand's own (MEL-12's rule: a turn of the wrist is no stab)
                    let speed = (d / dt).min(if hand_speed.is_finite() { hand_speed } else { d / dt });
                    stab = blade_thrust(along, speed).map(|s| (s, speed));
                }
            }
        }
        b.last_tip = Some((tip, now));
        stab
    });
    match thrust {
        Some((true, speed)) => {
            let tell = implant_with(|m| {
                let fresh = now >= m.blades[side].thrust_until;
                m.blades[side].thrust_until = now + THRUST_HOLD;
                if fresh {
                    m.thrusts_told += 1;
                }
                fresh && m.thrusts_told <= 20
            });
            if tell {
                cvr_host::vlog!("[melee-collide] the {} Mantis blade's thrust at {speed:.1} m/s: it goes in, not stopped on a body (MEL-18)\n", side_name(side));
            }
        }
        Some((false, speed)) => {
            let tell = implant_with(|m| {
                m.pushes_told += 1;
                m.pushes_told <= 10
            });
            if tell {
                cvr_host::vlog!(
                    "[melee-collide] the {} Mantis blade pushed tip first at {speed:.1} m/s, under the strike speed: not a stab, it stops on a body (MEL-18)\n",
                    side_name(side)
                );
            }
        }
        None => {}
    }
    let thrusting = implant_with(|m| {
        let t = m.blades[side].thrust_until;
        now < t && t - now <= THRUST_HOLD + 0.01
    });
    let mut want = !thrusting;
    // a fast stroke caught on a body a moment, then let through
    let met = want && phys::MEET_SHOWN[side].load(core::sync::atomic::Ordering::Relaxed) && phys::touched(side, TOUCHING_MS).is_some();
    // MEL-23 (r82): a Mantis blade is not let through at any speed while F10's switch is on
    let carry = mf::pass_on() && !mf::mantis_hold_on();
    let (passing, told) = implant_with(|m| blade_step(&mut m.blades[side], now, met, carry));
    if passing {
        want = false;
    }
    if let Some((speed, catch)) = told {
        mf::publish_contact(mf::LastContact { speed: speed as f32, carried: catch.is_some(), caught_ms: (1000.0 * catch.unwrap_or(0.0)) as f32 });
        let line = implant_with(|m| {
            m.contacts_told += 1;
            m.contacts_told <= 40
        });
        if line {
            match catch {
                Some(c) => cvr_host::vlog!(
                    "[melee-collide] the {} Mantis blade at {speed:.1} m/s met a body: caught {:.0} ms, then carried through (MEL-18)\n",
                    side_name(side),
                    1000.0 * c
                ),
                None if mf::mantis_hold_on() => cvr_host::vlog!(
                    "[melee-collide] the {} Mantis blade at {speed:.1} m/s met a body: it stops there (the Mantis Blades never pass through, MEL-23)\n",
                    side_name(side)
                ),
                None => cvr_host::vlog!(
                    "[melee-collide] the {} Mantis blade at {speed:.1} m/s met a body: it stops there (carry-through from {:.1} m/s{}) (MEL-18)\n",
                    side_name(side),
                    mf::pass_speed(),
                    if mf::pass_on() { "" } else { ", off" }
                ),
            }
        }
    }
    phys::set_want(side, want);
    let first = want && implant_with(|m| !std::mem::replace(&mut m.said, true));
    if first {
        cvr_host::log!(
            "[melee-collide] the Mantis Blades stop on bodies (MEL-18): each forearm's blade is asked to meet people, both at once; a stab still goes in (F10 > Controls > PHYSICAL MELEE)\n"
        );
    }
    let taken = phys::MEET_SHOWN[side].load(core::sync::atomic::Ordering::Relaxed);
    // asked for 3 s and never taken: no boxes for the blade, or the hands' physics off (said once a blade)
    let untaken = implant_with(|m| {
        let b = &mut m.blades[side];
        if !want || taken {
            b.want_since = -1.0;
            return false;
        }
        if b.want_since < 0.0 || now < b.want_since {
            b.want_since = now;
        }
        now - b.want_since > 3.0 && !std::mem::replace(&mut b.untaken_told, true)
    });
    if untaken {
        // MEL-22 (r82): what held it back, as the physics hands' last step had it
        cvr_host::log!(
            "[melee-collide] the {} Mantis blade was asked to stop on bodies for 3 s and the physics hands have not taken it: {} (MEL-18, MEL-22)\n",
            side_name(side),
            phys::why_not_names(phys::why_not(side))
        );
    }
    if !want || !taken || phys::touched(side, TOUCH_MS).is_none() {
        implant_with(|m| m.blades[side].holding = false);
        return points.to_vec();
    }
    // the strike where the hand is, while the blade is held at a person
    let Some(lag) = phys::lag(side, 100) else { return points.to_vec() };
    let n = lag.distance();
    if !(n.is_finite() && n >= 0.01 && n <= MOST_LAG) {
        return points.to_vec();
    }
    let moved: Vec<V4> = points
        .iter()
        .map(|p| {
            let q = lag.to_hand(&[p[0], p[1], p[2]]);
            [q[0], q[1], q[2], p[3]]
        })
        .collect();
    if !moved.iter().all(|p| p[0].is_finite() && p[1].is_finite() && p[2].is_finite()) {
        return points.to_vec();
    }
    let tell = n >= 0.03
        && implant_with(|m| {
            let fresh = !std::mem::replace(&mut m.blades[side].holding, true);
            if fresh {
                m.held_told += 1;
            }
            fresh && m.held_told <= 30
        });
    if tell {
        cvr_host::vlog!("[melee-collide] the {} Mantis blade is held at a body {:.0} cm short of the hand: the strike sweeps where the hand is (MEL-18)\n", side_name(side), 100.0 * n);
    }
    moved
}
/// MEL-19 (r80): weapon_combat's cyber_update, a Mantis blade's sweep that struck `hits` people: the two blades striking
/// within 0.3 s of each other said (the first ten), each blade's strike its own stroke (melee.rs, per side).
pub(super) fn implant_struck(side: usize, hits: i32) {
    if side > 1 || hits <= 0 {
        return;
    }
    let now = super::melee::sim_time();
    let both = implant_with(|m| {
        m.struck_at[side] = now;
        let other = m.struck_at[1 - side];
        let gap = now - other;
        if other >= 0.0 && (0.0..=0.3).contains(&gap) {
            m.both_told += 1;
            (m.both_told <= 10).then_some(gap)
        } else {
            None
        }
    });
    if let Some(gap) = both {
        cvr_host::vlog!(
            "[melee-collide] both Mantis blades struck {:.0} ms apart, the {} after the {}: each its own stroke and its own hit (MEL-19)\n",
            1000.0 * gap,
            side_name(side),
            side_name(1 - side)
        );
    }
}
/// MEL-18 (r80): hand_collision, each frame: `side`'s Mantis blade as last drawn (world: its hinge, its tip; MEL-24, its
/// line and its back) while implant_frame gives it (within 0.25 s), for that hand's boxes.
pub(in crate::mechanics) fn implant_line(side: usize) -> Option<BladeLine> {
    if side > 1 {
        return None;
    }
    implant_with(|m| {
        let b = &m.blades[side];
        b.at.filter(|t| t.elapsed().as_secs_f64() <= LINE_HOLD).map(|_| BladeLine { base: b.base, tip: b.tip, along: b.along, back: b.back })
    })
}
/// A Mantis blade as hand_collision lays its boxes (world): its hinge, its tip, its line (unit, hinge through
/// blade05), and its back (unit, square to the line; None: the boxes are laid on the line from the hinge to the tip).
#[derive(Clone, Copy)]
pub(in crate::mechanics) struct BladeLine {
    pub base: [f32; 3],
    pub tip: [f32; 3],
    pub along: [f32; 3],
    pub back: Option<[f32; 3]>,
}
/// MEL-24 (r82): `side`'s blade as the port measures it, from its hinge and blade05 as drawn: its tip (the visible tip,
/// VRCyberwarePoint 2, or 2.1 cm past blade05 without it; and F10's "Mantis blade tip" past that), its line (unit), and
/// its back (VRCyberwarePoint 3 from the hinge, square to the line). Told once a load which it had.
fn measured(side: usize, hinge: [f32; 3], last: [f32; 3]) -> ([f32; 3], [f32; 3], Option<[f32; 3]>) {
    let d = [last[0] - hinge[0], last[1] - hinge[1], last[2] - hinge[2]];
    let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if !(n.is_finite() && n > 1e-3) {
        return (last, [0.0; 3], None);
    }
    let along = d.map(|v| v / n);
    let point = |i: i32| {
        native::<[f32; 4]>("VRCyberwarePoint", &[Value::Int32(side as i32), Value::Int32(i)])
            .filter(|q| q[3] == 1.0 && q[..3].iter().all(|v| v.is_finite()))
            .map(|q| [q[0], q[1], q[2]])
    };
    // the visible tip: along the blade, from 10 cm short of blade05 to 20 cm past it, within 6 cm of its line
    let seen = point(2).filter(|t| {
        let e = [t[0] - hinge[0], t[1] - hinge[1], t[2] - hinge[2]];
        let k = e[0] * along[0] + e[1] * along[1] + e[2] * along[2];
        let off = [e[0] - along[0] * k, e[1] - along[1] * k, e[2] - along[2] * k];
        (n - 0.1..=n + 0.2).contains(&k) && (off[0] * off[0] + off[1] * off[1] + off[2] * off[2]).sqrt() <= 0.06
    });
    let back = point(3).and_then(|b| mf::blade_back(hinge, b, along));
    let tip = match seen {
        Some(t) => mf::blade_tip(hinge, t, mf::mantis_tip()),
        None => mf::blade_tip(hinge, last, mf::MANTIS_TIP_PAST_LAST + mf::mantis_tip()),
    };
    let bits = if seen.is_some() && back.is_some() { 1u8 } else { 2 };
    if implant_with(|m| {
        let was = m.points_told[side];
        m.points_told[side] = was | bits;
        was & bits == 0
    }) {
        if bits == 1 {
            cvr_host::log!(
                "[melee-collide] the {} Mantis blade's visible tip and back from the port (VRCyberwarePoint 2 and 3): its boxes are the blade as measured, {:.2} m to its tip (MEL-24)\n",
                side_name(side),
                ((tip[0] - hinge[0]).powi(2) + (tip[1] - hinge[1]).powi(2) + (tip[2] - hinge[2]).powi(2)).sqrt()
            );
        } else {
            cvr_host::log!(
                "[melee-collide] the {} Mantis blade has no visible tip or back from the port (tip {}, back {}): its tip 2.1 cm past its last joint, its boxes on its line (MEL-24)\n",
                side_name(side),
                if seen.is_some() { "seen" } else { "not seen" },
                if back.is_some() { "seen" } else { "not seen" }
            );
        }
    }
    (tip, along, back)
}
/// MEL-18 (r80): the boxes of a Mantis blade `reach` long, in its own frame (+Y from its hinge to its tip), as
/// melee_boxes gives a weapon's ([min x, max x, min y, max y, min z, max z]): from 2 cm out, a box every 12 cm or less,
/// 1.2 cm thick each way.
#[cfg_attr(not(test), allow(dead_code))]
pub(in crate::mechanics) fn implant_boxes(reach: f32) -> Vec<[f32; 6]> {
    implant_boxes_w(reach, 0.012)
}
/// MEL-24 (r82): the same, `half` m thick each way (F10's "Mantis blade width", halved; 6 mm at the least).
pub(in crate::mechanics) fn implant_boxes_w(reach: f32, half: f32) -> Vec<[f32; 6]> {
    if !(reach.is_finite() && reach > 0.05) {
        return Vec::new();
    }
    let (from, h) = (0.02f32, if half.is_finite() { half.clamp(0.006, 0.04) } else { 0.012 });
    let n = (((reach - from) / 0.12).ceil() as usize).clamp(1, 8);
    (0..n)
        .map(|i| {
            let t0 = from + (reach - from) * i as f32 / n as f32;
            let t1 = from + (reach - from) * (i + 1) as f32 / n as f32;
            [-h, h, t0 - h, t1 + h, -h, h]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A blade's stroke follows the melee weapon's rule step for step (contact_step).
    #[test]
    fn blade_step_is_contact_step() {
        let mut s = State {
            thrust_until: -1.0,
            side: -1,
            held_told: 0,
            holding: false,
            said: false,
            thrusts_told: 0,
            pushes_told: 0,
            people_until: None,
            people_said: false,
            want_since: -1.0,
            untaken_told: false,
            speed: 0.0,
            speed_at: -1.0,
            in_touch: false,
            last_touch: -1.0,
            contact_speed: 0.0,
            catch: 0.0,
            pass_at: -1.0,
            passing_until: -1.0,
            contacts_told: 0,
        };
        let mut b = BLADE;
        // slow, then fast strokes, touches on and off, and a load's time jump back
        let mut now = 10.0;
        let steps: Vec<(f64, f64, bool)> = (0..400)
            .map(|i| {
                let speed = if (i / 40) % 2 == 0 { 1.5 } else { 6.0 };
                let touching = (i % 40) >= 10 && (i % 40) < 30;
                let dt = if i == 250 { -5.0 } else { 0.011 };
                (dt, speed, touching)
            })
            .collect();
        for (dt, speed, touching) in steps {
            now += dt;
            (s.speed, s.speed_at) = (speed, now);
            (b.speed, b.speed_at) = (speed, now);
            assert_eq!(contact_step(&mut s, now, touching), blade_step(&mut b, now, touching, mf::pass_on()));
        }
        // MEL-23 (r82): never carried through: a fast stroke stops on the body and is never let through
        let mut b = BLADE;
        let mut now = 10.0;
        for i in 0..100 {
            now += 0.011;
            (b.speed, b.speed_at) = (9.0, now);
            let (passing, told) = blade_step(&mut b, now, i >= 10, false);
            assert!(!passing);
            if let Some((_, catch)) = told {
                assert!(catch.is_none());
            }
        }
    }

    #[test]
    fn blade_thrust_rules() {
        // not tip first, or too slow to be a push at all
        assert_eq!(blade_thrust(0.5, 3.0), None);
        assert_eq!(blade_thrust(0.9, 0.5), None);
        // a push under the strike speed stops; a stab from it goes in (MEL-12, the switches as they start)
        let least = mf::thrust_least(THRUST_SPEED, f64::from(mf::strike_speed()), mf::arm_strike_on(), mf::strike_on());
        assert_eq!(blade_thrust(0.9, least - 0.1), Some(false));
        assert_eq!(blade_thrust(0.9, least + 0.1), Some(true));
    }

    #[test]
    fn implant_box_line() {
        assert!(implant_boxes(0.0).is_empty());
        let b = implant_boxes(0.5);
        assert_eq!(b.len(), 4);
        assert!((b[0][2] - (0.02 - 0.012)).abs() < 1e-6);
        assert!((b[3][3] - (0.5 + 0.012)).abs() < 1e-6);
        assert!(b.iter().all(|x| x[0] < 0.0 && x[1] > 0.0 && x[4] < 0.0 && x[5] > 0.0 && x[3] > x[2]));
        assert_eq!(implant_boxes(2.0).len(), 8);
        // MEL-24 (r82): as wide as asked, 6 mm at the least
        let w = implant_boxes_w(0.5, 0.02);
        assert!(w.iter().all(|x| (x[1] - 0.02).abs() < 1e-6 && (x[5] - 0.02).abs() < 1e-6));
        assert!((w[3][3] - (0.5 + 0.02)).abs() < 1e-6);
        assert!(implant_boxes_w(0.5, 0.001).iter().all(|x| (x[1] - 0.006).abs() < 1e-6));
        assert_eq!(implant_boxes_w(0.5, 0.012), implant_boxes(0.5));
    }
}
