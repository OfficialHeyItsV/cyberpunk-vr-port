//! mods/cet/CyberpunkVRPort_Reach (what a hand reaches for, marked in the world, and the grip that takes it):
//! modules/world.lua -- the hand chooses, the game offers: of the things the targeting system knows round the player
//! (GetTargetParts: loot, containers, devices) the one nearest the palm, else the one its palm points at within a
//! short pull; the game's look-at ray is turned onto it (VRReachAim) and the game's own choice, prompt and highlight
//! do the rest; a grip closing on a thing in reach presses the interaction button for a moment (VRReachUse), one on a
//! thing pointed at holds it, and the palm snatched back pulls loot to the hand on a low arc (moved a frame at a time)
//! or uses a container or device where it stands; a weapon taken by the weapon hand flies into its hold and is drawn
//! (DrawItemRequest) -- and modules/marker.lua, the ring and brackets (vrport\ui\vr_marker.ent, spawned through
//! exEntitySpawner once the game is in play, turned to the eyes every frame, faded through its parts' appearances).
//! The other mods mark through the Lua host's shim (VRReachMark). The math is in f64, as Lua's numbers were.
use crate::script_call::{call_handle, method, native_class_function, Value};
use core::ffi::c_void;
use cvr_host::log;
use red4ext_abi::cname::CName;
use red4ext_abi::handle::Handle;
use red4ext_abi::rtti::{Class, IType, RttiKind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

type R<T> = Result<T, String>;
type V3 = [f64; 3];

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(v: V3) -> Option<V3> {
    let l = dot(v, v).sqrt();
    (l > 1e-6).then(|| mul(v, 1.0 / l))
}
/// A quaternion (i, j, k, r) as CET's Quaternion carried it.
type Q = [f64; 4];
fn q64(q: [f32; 4]) -> Q {
    [q[0] as f64, q[1] as f64, q[2] as f64, q[3] as f64]
}
fn qrot(q: Q, v: V3) -> V3 {
    let (x, y, z) = (v[0], v[1], v[2]);
    let (tx, ty, tz) = (2.0 * (q[1] * z - q[2] * y), 2.0 * (q[2] * x - q[0] * z), 2.0 * (q[0] * y - q[1] * x));
    [x + q[3] * tx + (q[1] * tz - q[2] * ty), y + q[3] * ty + (q[2] * tx - q[0] * tz), z + q[3] * tz + (q[0] * ty - q[1] * tx)]
}
fn slerp(a: Q, b: Q, t: f64) -> Q {
    let mut d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let sign = if d < 0.0 { -1.0 } else { 1.0 };
    d = d.abs();
    let (mut wa, mut wb) = (1.0 - t, t);
    if d < 0.9995 {
        let th = d.acos();
        let sn = th.sin();
        (wa, wb) = (((1.0 - t) * th).sin() / sn, (t * th).sin() / sn);
    }
    wb *= sign;
    let q = [a[0] * wa + b[0] * wb, a[1] * wa + b[1] * wb, a[2] * wa + b[2] * wb, a[3] * wa + b[3] * wb];
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
}

fn h(o: &Handle, name: &str, values: &[Value]) -> R<Handle> {
    // SAFETY: the caller's live object, held.
    unsafe { call_handle(o.instance, name, values) }.ok_or_else(|| format!("{name} failed"))
}
fn m<T: crate::script_call::Ret>(o: &Handle, name: &str, values: &[Value]) -> R<T> {
    // SAFETY: as above.
    unsafe { method::<T>(o.instance, name, values) }.ok_or_else(|| format!("{name} failed"))
}
fn is_a(o: &Handle, class: &str) -> bool {
    !o.is_null() && m::<bool>(o, "IsA", &[Value::U64(CName::hashed(class).0)]).unwrap_or(false)
}
fn v3_of(v: [f32; 4]) -> V3 {
    [v[0] as f64, v[1] as f64, v[2] as f64]
}
fn player() -> Handle {
    let mut p = Handle::null();
    // SAFETY: GetPlayer(GameInstance) into a handle of ours.
    unsafe { crate::anim_lookup::get_player(&mut p) };
    p
}
fn entity_id(o: &Handle) -> R<u64> {
    m::<u64>(o, "GetEntityID", &[])
}
fn game() -> crate::script_call::GameInstance {
    crate::script_call::game_instance()
}
fn find_entity(id: u64) -> R<Handle> {
    let f = native_class_function("ScriptGameInstance", "FindEntityByID").ok_or("no FindEntityByID")?;
    let g = game();
    // SAFETY: the game instance's static.
    unsafe {
        crate::script_call::invoke_handle(core::ptr::null_mut(), f, &[Value::Ptr((&g as *const crate::script_call::GameInstance).cast()), Value::U64(id)])
    }
    .ok_or_else(|| "FindEntityByID failed".into())
}
/// A WorldTransform (position in the engine's fixed point, x * 131072 truncated; the orientation as given).
#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct WorldTransform([u8; 0x20]);
fn world_transform(p: V3, q: Q) -> WorldTransform {
    let mut t = WorldTransform([0; 0x20]);
    for k in 0..3 {
        t.0[k * 4..k * 4 + 4].copy_from_slice(&(((p[k] as f32) * 131072.0) as i32).to_le_bytes());
    }
    for k in 0..4 {
        t.0[0x10 + k * 4..0x14 + k * 4].copy_from_slice(&(q[k] as f32).to_le_bytes());
    }
    t
}
fn place(e: &Handle, p: V3, q: Q) {
    let t = world_transform(p, q);
    crate::engine_objects::entity_set_world_transform(e, &t.0);
}
/// A scripted object's or struct's field by name.
///
/// # Safety
/// `value` is a live value of `class`.
unsafe fn field_in(value: *mut c_void, class: &Class, name: &str) -> R<(*mut c_void, &'static IType)> {
    // SAFETY: the caller's.
    unsafe {
        let p = class.property_named(name).ok_or_else(|| format!("no {name}"))?;
        Ok((p.value_ptr::<c_void>(value), &*p.ty))
    }
}
fn write_enum(at: *mut c_void, ty: &IType, value: i64) {
    // SAFETY: an enum value of the type's own size.
    unsafe {
        match ty.size() {
            1 => *(at as *mut i8) = value as i8,
            2 => *(at as *mut i16) = value as i16,
            8 => *(at as *mut i64) = value,
            _ => *(at as *mut i32) = value as i32,
        }
    }
}

// ---- marker.lua ---------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::mechanics) enum Kind {
    Near,
    Aim,
    Lock,
    Pull,
    /// pointed at by the controller, holstered (ours: the reach's choosePointed)
    Point,
}
/// One frame's mark of a hand: the thing's centre, its size (how far before the centre the ring hangs when `lift`
/// does not say), the kind, whether it is in reach (near), the hand (where the ring opens to).
#[derive(Clone, Copy, Debug)]
pub(in crate::mechanics) struct Mark {
    pub pos: V3,
    pub radius: Option<f64>,
    pub kind: Kind,
    pub ready: bool,
    pub from: Option<V3>,
    pub lift: Option<f64>,
}

const ENT: &str = "vrport\\ui\\vr_marker.ent";
const PARTS: [&str; 5] = ["ring", "brackets1", "brackets2", "brackets3", "brackets4"];
const SNAP: [f64; 4] = [1.35, 1.24, 1.12, 1.0];
const LEVELS: f64 = 8.0;
const RESPAWN: f64 = 5.0;
const LITTER: f64 = 30.0;
const ASK: f64 = 0.5;
const IN: f64 = 14.0;
const OUT: f64 = 7.0;
const MORPH: f64 = 11.0;

#[derive(Default)]
struct MHand {
    id: Option<u64>,
    entity: Handle,
    comps: Option<[Handle; 5]>,
    level: [Option<i32>; 5],
    shown: f64,
    morph: f64,
    at: Option<Mark>,
    eye: Option<V3>,
    want: Option<Mark>,
    spawned_at: Option<f64>,
    last_turn: f64,
}
struct Marker {
    time: f64,
    hands: [MHand; 2],
    litter: Vec<(u64, f64)>,
    play: bool,
    next_ask: f64,
    pinned: [Option<Mark>; 2],
    reported: bool,
}

fn approach(x: f64, target: f64, rate: f64, dt: f64) -> f64 {
    x + (target - x) * (rate * dt).min(1.0)
}
/// The rotation whose columns are the world images of the local X, Y and Z axes.
fn quat_from_basis(x: V3, y: V3, z: V3) -> Q {
    let (m00, m01, m02) = (x[0], y[0], z[0]);
    let (m10, m11, m12) = (x[1], y[1], z[1]);
    let (m20, m21, m22) = (x[2], y[2], z[2]);
    let tr = m00 + m11 + m22;
    let (qx, qy, qz, qw);
    if tr > 0.0 {
        let s = (tr + 1.0).sqrt() * 2.0;
        (qw, qx, qy, qz) = (0.25 * s, (m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s);
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        (qw, qx, qy, qz) = ((m21 - m12) / s, 0.25 * s, (m01 + m10) / s, (m02 + m20) / s);
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        (qw, qx, qy, qz) = ((m02 - m20) / s, (m01 + m10) / s, 0.25 * s, (m12 + m21) / s);
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        (qw, qx, qy, qz) = ((m10 - m01) / s, (m02 + m20) / s, (m12 + m21) / s, 0.25 * s);
    }
    [qx, qy, qz, qw]
}
/// The marker at C seen from the eyes along N: X the opening's way (R turned by `turn` toward U), -Y the eyes', Z up.
fn transform_for(c: V3, r: V3, u: V3, n: V3, turn: f64) -> (V3, Q) {
    let (co, si) = (turn.cos(), turn.sin());
    let x = add(mul(r, co), mul(u, si));
    let z = sub(mul(u, co), mul(r, si));
    (c, quat_from_basis(x, mul(n, -1.0), z))
}
/// Where the eyes are: the rendered view, else the game's camera; None with no world to look at.
fn eyes() -> Option<V3> {
    // SAFETY: the view pose's read.
    let wp = unsafe { cvr_rig::vrik::hand_body::view_world_pos() };
    if wp[3] > 0.5 {
        return Some(v3_of(wp));
    }
    super::view::camera().ok().flatten().map(|(o, _)| o)
}
/// In play: a game (not the main menu's), the player there, and not paused.
fn in_play() -> bool {
    let Ok(r) = super::requests_handler() else { return false };
    !r.is_null() && m::<bool>(&r, "IsPreGame", &[]) == Ok(false) && m::<bool>(&r, "IsGamePaused", &[]) == Ok(false) && !player().is_null()
}
fn reset(h: &mut MHand) {
    h.id = None;
    h.entity = Handle::null();
    h.comps = None;
    h.level = [None; 5];
    h.at = None;
    h.eye = None;
}
fn spawn(s: &mut Marker, hand: usize, p: V3) {
    let h = &mut s.hands[hand];
    reset(h);
    h.id = super::ent_spawn::spawn(ENT, p, [0.0, 0.0, 0.0, 1.0], 0);
    h.spawned_at = Some(s.time);
}
/// Despawned now if it is there.
fn despawn_id(id: u64) -> bool {
    let Ok(e) = find_entity(id) else { return false };
    if e.is_null() {
        return false;
    }
    super::ent_spawn::despawn(&e)
}
fn despawn(s: &mut Marker, hand: usize) {
    let time = s.time;
    if let Some(id) = s.hands[hand].id {
        if !despawn_id(id) {
            s.litter.push((id, time));
        }
    }
    reset(&mut s.hands[hand]);
}
fn sweep(s: &mut Marker) {
    let time = s.time;
    s.litter.retain(|&(id, at)| !(despawn_id(id) || time - at > LITTER));
}
/// The entity and its parts once the spawn has landed; gone again with the world it was in.
fn resolve(s: &mut Marker, hand: usize) -> bool {
    let Some(id) = s.hands[hand].id else { return false };
    if s.hands[hand].comps.is_some() {
        if find_entity(id).is_ok_and(|e| !e.is_null()) {
            return true;
        }
        reset(&mut s.hands[hand]);
        s.play = false;
        return false;
    }
    let Ok(e) = find_entity(id) else { return false };
    if e.is_null() {
        return false;
    }
    let mut comps: [Handle; 5] = Default::default();
    for (i, part) in PARTS.iter().enumerate() {
        match h(&e, "FindComponentByName", &[Value::U64(CName::hashed(part).0)]) {
            Ok(c) if !c.is_null() => comps[i] = c,
            _ => return false,
        }
    }
    let hd = &mut s.hands[hand];
    hd.entity = e;
    hd.comps = Some(comps);
    hd.level = [None; 5];
    true
}
fn show(hd: &mut MHand, part: usize, level: i32) {
    if hd.level[part] == Some(level) {
        return;
    }
    if let Some(comps) = &hd.comps {
        crate::engine_objects::component_change_appearance(&comps[part], CName::hashed(&format!("l{level}")).0, false);
        hd.level[part] = Some(level);
    }
}
fn level(v: f64) -> i32 {
    ((LEVELS * v + 0.5).floor()).clamp(0.0, LEVELS) as i32
}
fn marker_update(s: &mut Marker, dt: f64) {
    s.time += dt;
    if !s.litter.is_empty() {
        sweep(s);
    }
    let mut eye: Option<V3> = None;
    for hand in 0..2 {
        if let Some(p) = s.pinned[hand] {
            s.hands[hand].want = Some(p);
        }
        let t = s.hands[hand].want.take();
        if s.hands[hand].id.is_none() {
            if t.is_none() && s.time >= s.next_ask {
                s.next_ask = s.time + ASK;
                s.play = in_play();
            }
            if t.is_some() || s.play {
                eye = eye.or_else(eyes);
                if let Some(e) = eye {
                    spawn(s, hand, e);
                }
            }
        } else if s.hands[hand].comps.is_none() && s.time - s.hands[hand].spawned_at.unwrap_or(s.time) > RESPAWN {
            despawn(s, hand);
        }
        if resolve(s, hand) {
            if !s.reported {
                s.reported = true;
                cvr_host::vlog!("[mechanics] reach: marker spawned and resolved from Rust (hand {})\n", hand + 1);
            }
            let lock = if t.is_some_and(|t| matches!(t.kind, Kind::Lock | Kind::Pull)) { 1.0 } else { 0.0 };
            let goal = match t {
                None => 0.0,
                Some(t) if t.kind == Kind::Near && !t.ready => 0.45,
                Some(_) => 1.0,
            };
            let hd = &mut s.hands[hand];
            hd.shown = approach(hd.shown, goal, if goal > hd.shown { IN } else { OUT }, dt);
            hd.morph = approach(hd.morph, lock, MORPH, dt);
            if t.is_some() {
                eye = eye.or_else(eyes);
                hd.at = t;
                hd.eye = eye;
            }
            if let (Some(a), Some(e)) = (hd.at, hd.eye) {
                // Turned to the eyes, before the thing by its lift, the opening toward the hand.
                if let Some(n) = norm(sub(e, a.pos)) {
                    let u = norm(sub([0.0, 0.0, 1.0], mul(n, n[2]))).or_else(|| norm(cross(n, [1.0, 0.0, 0.0])));
                    if let Some(u) = u {
                        let r = cross(u, n);
                        let mut turn = hd.last_turn;
                        if let Some(from) = a.from {
                            let d = sub(from, a.pos);
                            let (x, y) = (dot(d, r), dot(d, u));
                            if x * x + y * y > 1e-6 {
                                turn = y.atan2(x);
                            }
                        }
                        hd.last_turn = turn;
                        // The brackets stand square to the eyes: the turn gives way as they come.
                        let c = add(a.pos, mul(n, a.lift.unwrap_or(a.radius.unwrap_or(0.05))));
                        let (p, q) = transform_for(c, r, u, n, turn * (1.0 - hd.morph));
                        place(&hd.entity, p, q);
                    }
                }
            }
            // The ring fades as the brackets come; the brackets snap in through their steps.
            let mo = hd.morph;
            let (mut snap, mut best) = (0, f64::INFINITY);
            for (i, sc) in SNAP.iter().enumerate() {
                let d = (sc - (1.35 - 0.35 * mo)).abs();
                if d < best {
                    (snap, best) = (i, d);
                }
            }
            show(hd, 0, level(hd.shown * (1.0 - mo)));
            let bl = level(hd.shown * mo);
            for i in 0..4 {
                show(hd, 1 + i, if i == snap { bl } else { 0 });
            }
        }
    }
}
fn marker_clear(s: &mut Marker) {
    for hand in 0..2 {
        despawn(s, hand);
        s.hands[hand] = MHand::default();
    }
}

// ---- world.lua ---------------------------------------------------------------------------------------------------

const NEAR: f64 = 0.32;
const PULL_RANGE: f64 = 1.6;
const POINT_CONE: f64 = 7.0 * core::f64::consts::PI / 180.0;
const RAY_RADIUS: f64 = 0.06;
const PALM_AT: [V3; 2] = [[0.0396, 0.0039, -0.0124], [-0.0396, -0.0039, 0.0124]];
const PALM_OUT: [V3; 2] = [[0.0775, -0.0077, -0.9970], [-0.0775, 0.0077, 0.9970]];
const GRIP_ON: f64 = 0.65;
const GRIP_OFF: f64 = 0.35;
const LIST_EVERY: f64 = 0.25;
const CONFIRM_WITHIN: f64 = 0.35;
const SNUB: f64 = 1.2;
const BESIDE: f64 = 0.6;
const USE_FOR: f32 = 0.12;
const FLICK: f64 = 1.1;
const VEL_SMOOTH: f64 = 0.06;
const FLIGHT_SPEED: f64 = 4.0;
const FLIGHT_MIN: f64 = 0.18;
const FLIGHT_MAX: f64 = 0.45;
const ARC: f64 = 0.12;
const TAKE_AT: f64 = 0.8;
const GIVE_UP: f64 = 0.5;
const ALIGN_BY: f64 = 0.85;
const DRAW_WITHIN: f64 = 1.0;
// FOOD AND DRINK (main's 0.2.3): what lies about to eat is loot without a body, so no hand's ray meets it. The grip
// holds it on the hand's slot, and where the hand takes it decides: at the mouth it is eaten or drunk through the
// game's own take; let go anywhere else it goes back where it lay. It is pulled from further than other loot, and
// chosen first.
const EDIBLE_RANGE: f64 = 6.0;
const EDIBLE_CONE: f64 = 16.0 * core::f64::consts::PI / 180.0;
const EDIBLE_FIRST: f64 = 0.4;
// LOOT LYING ABOUT comes the same way (far): the game's prompt reaches some 2 m and follows the eyes; its word waits
// for the thing to arrive. Only what lies dropped.
const LAND_ASK: f64 = 0.2;
// the game's own outline on this one entity (entRenderHighlightEvent): pointed at, held from afar; 0 off
const OUTLINE_AIM: i32 = 5;
const OUTLINE_LOCK: i32 = 6;
const MOUTH_BELOW: f64 = 0.09;
const MOUTH_NEAR: f64 = 0.17;
const EAT_WAIT: f64 = 1.5;
const ASK_WAIT: f64 = 0.6;
const HAND_SLOTS: [&str; 2] = ["WeaponLeft", "WeaponRight"];
// HOLSTERED, THE CONTROLLER POINTS (ours, r25-r29). With nothing in the weapon hand, a container or a body -- dead,
// knocked out or defeated -- is chosen by the controller's own pointer ray, as far as POINT_REACH from the controller:
// within POINTER_CONE of the ray or POINT_RADIUS of it (m), whichever is wider there; the thing already chosen keeps it
// to POINT_KEEP times that. The ray pointing further down than POINT_DOWN chooses nothing. A body is pointed at by its
// parts (the targeting system's points, which follow it as it lies); without them, BODY_LIFT above where it stands.
const POINT_REACH: f64 = 2.66;
const POINTER_CONE: f64 = 6.0 * core::f64::consts::PI / 180.0;
const POINT_RADIUS: f64 = 0.15;
const POINT_KEEP: f64 = 1.8;
const POINT_DOWN: f64 = 0.94;
// THE TRIGGER'S LASER (r27): a hand whose trigger is held (TRIG_ON, let go under TRIG_OFF) shows its pointer ray as a
// world line (VRDebugLine) to the surface it meets or POINT_REACH: red, yellow while what it chose waits for the game
// (LASER_WAIT, r29), green once the game offers it; LASER_DOT the size of the cross where it ends (m). While the
// trigger stays held, what it chose stays chosen.
const TRIG_ON: f64 = 0.6;
const TRIG_OFF: f64 = 0.3;
const LASER_RED: i32 = 2;
const LASER_GREEN: i32 = 1;
const LASER_WAIT: i32 = 4;
const LASER_DOT: f32 = 0.012;
const BODY_LIFT: f64 = 0.25;
// A TALL OR WIDE CONTAINER (a locker, a wardrobe) is pointed at anywhere on it: the ray traced to the first surface it
// meets (HIT_GROUPS, from HIT_START along it), and a container whose origin is within EXTENT_SIDE of that point across,
// and from EXTENT_BELOW under to EXTENT_UP over it, is pointed at there -- the look-at aimed HIT_INTO into the surface,
// so the game itself says which thing it is on. What the targeting system does not list is found by the probe: with
// nothing chosen and a ray resting PROBE_STEADY s within PROBE_STILL m, the look-at turned onto that point for up to
// PROBE_FOR s; a point with nothing is not asked again for PROBE_NO s within PROBE_NO_R m.
const HIT_GROUPS: [&str; 6] = ["Static", "Terrain", "Dynamic", "Destructible", "AI", "Ragdoll"];
const HIT_START: f64 = 0.25;
const HIT_INTO: f64 = 0.03;
const EXTENT_SIDE: f64 = 0.8;
const EXTENT_BELOW: f64 = 0.3;
const EXTENT_UP: f64 = 2.4;
const PROBE_STEADY: f64 = 0.15;
const PROBE_STILL: f64 = 0.12;
const PROBE_FOR: f64 = 0.2;
const PROBE_NO: f64 = 2.5;
const PROBE_NO_R: f64 = 0.4;
// A STEADIER CHOICE (r28): a thing pointed at is offered only when the game's loot prompt is on that very thing. The
// game has POINT_CONFIRM s for it (found by a surface, CONFIRM_WITHIN); from POINT_NUDGE on, every NUDGE_EVERY s, its
// look-at lets go for NUDGE_GAP s and comes back onto another of its points. One still not offered rests POINT_REST s
// (found by a surface, SURFACE_REST s), only while a ray stays on it: off it UNDER_GONE s, it is asked again at once.
// Of two things on the ray the nearer wins, the one chosen by KEEP_MARGIN m; between two hands, GAZE_PICK per radian
// off the eyes' line. The outline is asked again every frame for OUTLINE_SETTLE s, then every OUTLINE_RENEW s (the
// HUD's repaint took it off); a choice gone less than OUTLINE_GRACE s keeps it.
const POINT_CONFIRM: f64 = 0.8;
const POINT_NUDGE: f64 = 0.2;
const NUDGE_EVERY: f64 = 0.15;
const NUDGE_GAP: f64 = 0.05;
const POINT_REST: f64 = 1.5;
const SURFACE_REST: f64 = 3.0;
const UNDER_GONE: f64 = 0.2;
const KEEP_MARGIN: f64 = 0.05;
const GAZE_PICK: f64 = 0.4;
const OUTLINE_SETTLE: f64 = 0.5;
const OUTLINE_RENEW: f64 = 0.1;
const OUTLINE_GRACE: f64 = 0.12;
// HOLSTERED, A LOOK OPENS NO LOOT (r28). With no hand choosing, the eyes resting on a container, a body or loot turn the
// game's look-at away (straight up, HUSH_UP m over the eyes) while they stay on it: the eyes' ray within HUSH_NEAR m of
// it, or within HUSH_TURN of where it was with the head within HUSH_MOVE m. And the game's loot list shows only what a
// hand chose (LootingGameController.OnUpdateData given any other prompt as no prompt). HUSH_SWITCH (under the port's
// lua folder) brings looking to loot back, read once.
const HUSH_TURN: f64 = 6.0 * core::f64::consts::PI / 180.0;
const HUSH_NEAR: f64 = 0.35;
const HUSH_MOVE: f64 = 0.4;
const HUSH_UP: f64 = 3.0;
const HUSH_SWITCH: &str = "CyberpunkVRPort_Reach\\look_loot.txt";
// STEADIER STILL (r29): a body the ray itself meets (BODY_GROUPS, within BODY_HIT m of one of its parts) is pointed at
// where the ray meets it, and a ray that meets a body never makes the container behind or under it the one pointed at.
const BODY_HIT: f64 = 0.45;
const BODY_GROUPS: [&str; 2] = ["Ragdoll", "AI"];

/// Whose look the game's look-at object is this frame (ours, S.aimKind): the eyes', a hand's, or none (turned away).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Eyes,
    Hand,
    Away,
}
/// How a thing pointed at was found (ours, T.via): the ray near its origin or a body's part; the surface the ray meets
/// on it; the look-at on that surface on it (the one kept, or just found by the probe); a body where the ray meets it.
/// Wide: all of its points (pointsOf, while the laser waits).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Via {
    Origin,
    Extent,
    Look,
    Body,
    Wide,
}
/// What a hand takes instead of a look (ours: pointable, handLoot).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lootable {
    Container,
    Body,
    Loot,
}
/// What the eyes rest on while a look opens no loot, and where they were then (ours, S.hush).
struct Hush {
    thing: Thing,
    o: V3,
    d: V3,
}
/// The look-at turned onto the surface a resting ray is on (ours, S.probe).
struct Probe {
    hand: usize,
    p: V3,
    since: f64,
}
/// Pointed at and not offered yet: the look-at let go and put on the next of its points (ours, T.nudge).
#[derive(Clone, Copy)]
struct Nudge {
    k: u32,
    gap_till: Option<f64>,
    next: f64,
}

#[derive(Clone, Copy)]
struct Edible {
    item: [u8; 16],
    drink: bool,
}
fn aligned_item(item: [u8;16]) -> [u64;2] {
    [0,8].map(|at|u64::from_le_bytes(item[at..at+8].try_into().unwrap()))
}
fn vr_food(item:[u8;16])->bool {
    (1..=3).contains(&super::consume::kind_of(&aligned_item(item)))
}
struct Receipt {
    owner: usize,
    id: [u64;2],
    before: i32,
    requested: bool,
}
impl Edible {
    fn how(&self) -> &'static str {
        if self.drink {
            "drink"
        } else {
            "eat"
        }
    }
}
#[derive(Clone)]
struct Thing {
    id: u64,
    entity: Handle,
    item: bool,
    pos: Option<V3>,
    edible: Option<Edible>,
    far: bool,
    /// ours: a body to loot, a container (a stash, a wardrobe), a body's targeting parts and where they are this frame,
    /// found by the probe (when, by which hand), when the game's look-at was last on it
    body: bool,
    container: bool,
    parts: Vec<Handle>,
    points: Vec<V3>,
    adopted: Option<(f64, usize)>,
    look_seen: f64,
}
impl Thing {
    /// A thing known by its entity alone (ours: a body, what the probe or the eyes found).
    fn found(id: u64, entity: Handle) -> Thing {
        Thing { id, entity, item: false, pos: None, edible: None, far: false, body: false, container: false, parts: Vec::new(), points: Vec::new(), adopted: None, look_seen: -9.0 }
    }
}
/// What a hand holds to eat (S.eating).
struct Eating {
    receipt: Option<Receipt>,
    hand: usize,
    thing: Thing,
    start: V3,
    q: Q,
    since: f64,
    attached: bool,
    lift: f64,
    said: bool,
    asked_at: Option<f64>,
}
/// What the game is to put in the inventory, then eat or drink (S.swallow).
struct Swallow {
    item: [u8; 16],
    drink: bool,
    till: f64,
}
#[derive(Default)]
struct WHand {
    pos: Option<V3>,
    ray: Option<(V3, V3)>,
    palm: Option<(V3, V3)>,
    rel: Option<V3>,
    vel: Option<V3>,
    grip: bool,
    grip_prev: bool,
    busy: bool,
    /// ours: the trigger held (TRIG_ON / TRIG_OFF); holstered, the surface the pointer ray meets and its group
    /// (HIT_GROUPS), where it rests and for how long; where the trigger's laser ends
    trigger: bool,
    hit: Option<V3>,
    hit_group: Option<usize>,
    still: Option<V3>,
    steady_for: f64,
    laser_end: Option<V3>,
}
struct Target {
    hand: usize,
    thing: Thing,
    since: f64,
    confirmed: bool,
    locked: bool,
    snatch: f64,
    /// how it is reached this frame: in reach, pointed at, or held from afar (main's T.how)
    how: Kind,
    /// what the grip would take (main's T.offered)
    offered: Option<Thing>,
    said: bool,
    /// ours, pointed at holstered: when first chosen, by what it was found, the point the look-at is on, the nudge, how
    /// often the laser waited for it, held by the trigger, when the game last offered it, where the game's loot prompt
    /// and its look-at were
    first: f64,
    via: Option<Via>,
    at: Option<V3>,
    nudge: Option<Nudge>,
    waits: u32,
    held: bool,
    offered_at: Option<f64>,
    prompt: Option<u64>,
    looked: Option<u64>,
}
struct Flight {
    hand: usize,
    thing: Thing,
    start: V3,
    lift: f64,
    q: Q,
    since: f64,
    duration: f64,
    asked: bool,
    landed: Option<f64>,
    weapon: bool,
}
struct Draw {
    id: [u8; 16],
    till: f64,
}
struct World {
    time: f64,
    things: Vec<Thing>,
    list_at: f64,
    hands: [WHand; 2],
    target: Option<Target>,
    snubbed: std::collections::HashMap<u64, f64>,
    uses: u32,
    pulls: u32,
    draws: u32,
    last_aim: bool,
    flight: Option<Flight>,
    draw: Option<Draw>,
    held: Option<(V3, f64)>,
    slot_comp: Option<Handle>,
    slot_owner: Option<u64>,
    free_memo: FreeMemo,
    reported: bool,
    edible: std::collections::HashMap<u64, Option<Edible>>,
    eating: Option<Eating>,
    swallow: Option<Swallow>,
    lit: Option<(Thing, i32)>,
    said_outline: bool,
    /// ours (holstered pointing): what the game's look-at is on this frame, whose look it is and was last frame, a look
    /// opening no loot this frame and on what, the probe and the points it found nothing at, what it found, the rests
    /// of things pointed at (till, every way) and when a ray was last on each, the laser, the outline's times (on, sent,
    /// wanted), the gate's last signal, and the log's counts
    looked: Handle,
    looked_id: Option<u64>,
    look: Look,
    look_was: Look,
    hush_on: bool,
    hush: Option<Hush>,
    probe: Option<Probe>,
    probe_no: Vec<(V3, f64)>,
    probe_turn: usize,
    adopted: std::collections::HashMap<u64, Thing>,
    point_rest: std::collections::HashMap<u64, (f64, bool)>,
    under: std::collections::HashMap<u64, f64>,
    laser_at: Option<f64>,
    laser_drew: bool,
    lit_at: [f64; 3],
    gate_at: f64,
    hushes: u32,
    point_says: u32,
    lasers: u32,
    outline_fails: u32,
    /// SLOT-REFIND (our r32): when the slot component was last looked for among the player's, how it was found last (1
    /// by its name, 2 by the scan) and how many kept ones were found on a player no longer in the world
    slot_at: f64,
    slot_how: u8,
    slot_gone: u32,
}

struct State {
    marker: Marker,
    world: World,
}
// SAFETY: the handles are made, used and dropped on the game's main thread, where the mechanics tick.
unsafe impl Send for State {}
static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut guard = STATE.lock().unwrap_or_else(|p| p.into_inner());
    let s = guard.get_or_insert_with(|| State {
        marker: Marker { time: 0.0, hands: Default::default(), litter: Vec::new(), play: false, next_ask: 0.0, pinned: [None, None], reported: false },
        world: World {
            time: 0.0,
            things: Vec::new(),
            list_at: -1.0,
            hands: Default::default(),
            target: None,
            snubbed: Default::default(),
            uses: 0,
            pulls: 0,
            draws: 0,
            last_aim: false,
            flight: None,
            draw: None,
            held: None,
            slot_comp: None,
            slot_owner: None,
            free_memo: FreeMemo::default(),
            reported: false,
            edible: Default::default(),
            eating: None,
            swallow: None,
            lit: None,
            said_outline: false,
            looked: Handle::null(),
            looked_id: None,
            look: Look::Eyes,
            look_was: Look::Eyes,
            hush_on: false,
            hush: None,
            probe: None,
            probe_no: Vec::new(),
            probe_turn: 1,
            adopted: Default::default(),
            point_rest: Default::default(),
            under: Default::default(),
            laser_at: None,
            laser_drew: false,
            lit_at: [0.0; 3],
            gate_at: -9.0,
            hushes: 0,
            point_says: 0,
            lasers: 0,
            outline_fails: 0,
            slot_at: -99.0,
            slot_how: 0,
            slot_gone: 0,
        },
    });
    f(s)
}

/// The ItemID a call returns (16 bytes).
fn item_id(o: &Handle) -> R<[u8; 16]> {
    let v = m::<[u64; 2]>(o, "GetItemID", &[])?;
    let mut out = [0u8; 16];
    out[..8].copy_from_slice(&v[0].to_le_bytes());
    out[8..].copy_from_slice(&v[1].to_le_bytes());
    Ok(out)
}
/// The weapon slots' TweakDBIDs (AttachmentSlots.WeaponLeft, .WeaponRight), hashed once: holds() hashed the name for
/// both hands every frame. Hashing through from_name, once, still tells tdb_names the two names.
fn weapon_slot(hand: usize) -> u64 {
    static SLOTS: std::sync::OnceLock<[u64; 2]> = std::sync::OnceLock::new();
    let slots = SLOTS.get_or_init(|| {
        [red4ext_abi::tweakdbid::from_name("AttachmentSlots.WeaponLeft"), red4ext_abi::tweakdbid::from_name("AttachmentSlots.WeaponRight")]
    });
    slots[usize::from(hand != 1)]
}
/// WeaponObject.IsOfType, the overload the ItemID fits in place: kept once found (a miss is looked up again next call).
fn is_of_type(id: &[u8; 16]) -> Option<&'static red4ext_abi::function::BaseFunction> {
    // the function's address: RTTI functions live as long as the process
    static F: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    if let Some(&f) = F.get() {
        // SAFETY: a function object RTTI keeps for the whole process, found below.
        return Some(unsafe { &*(f as *const red4ext_abi::function::BaseFunction) });
    }
    let f = native_class_function("WeaponObject", "IsOfType")
        // the overload the ItemID fits in place, not the first by name (it also takes a record handle)
        .or_else(|| crate::script_call::static_function_for("WeaponObject", "IsOfType", &[Value::Ptr(id.as_ptr().cast()), Value::U64(0)]))?;
    let _ = F.set(f as *const red4ext_abi::function::BaseFunction as usize);
    Some(f)
}
/// gamedataItemType.<t> for the two free-hand types (0: Wea_Fists, 1: Cyb_StrongArms), kept once resolved (a miss
/// is looked up again next call): each was an enum lookup and a linear scan of its members, every frame per hand.
fn free_type(k: usize) -> Option<i64> {
    static VALUES: [std::sync::OnceLock<i64>; 2] = [std::sync::OnceLock::new(), std::sync::OnceLock::new()];
    if let Some(&v) = VALUES[k].get() {
        return Some(v);
    }
    let v = crate::script_call::enum_value("gamedataItemType", ["Wea_Fists", "Cyb_StrongArms"][k])?;
    let _ = VALUES[k].set(v);
    Some(v)
}
/// The free-hand verdicts already worked out (an item's type is its TweakDB record's: it never changes for an
/// ItemID), so a held gun costs GetItemID a frame instead of GetItemID and two IsOfType calls. Only an answer is kept:
/// a failed check stays "busy" for that frame alone, as before. Cleared when the player instance changes, and when
/// it reaches FREE_MEMO_MAX items (a long session's inventory cycled through the hands).
#[derive(Default)]
struct FreeMemo {
    player: usize,
    free: std::collections::HashMap<[u8; 16], bool>,
}
const FREE_MEMO_MAX: usize = 64;
/// A hand with something in it takes nothing: an item in its weapon slot (bare fists and Gorilla Arms are a free hand),
/// or what the port put there (VRHandHolds). `ts` is the transaction system for both hands of a frame, fetched by the
/// first hand that needs it (it was fetched once per hand).
fn holds(memo: &mut FreeMemo, ts: &mut Option<Handle>, pl: &Handle, hand: usize) -> bool {
    if cvr_rig::vrik::reach::hand_holds(hand as i32 - 1) || cvr_rig::vrik::hand_claim::claimed(hand.wrapping_sub(1)) {
        return true;
    }
    let ts = ts.get_or_insert_with(|| super::game_system("GetTransactionSystem")).instance;
    if ts.is_null() {
        return false;
    }
    let slot = weapon_slot(hand);
    // SAFETY: the transaction system; the item held by its handle.
    let Some(item) = (unsafe { call_handle(ts, "GetItemInSlot", &[Value::Handle(pl), Value::U64(slot)]) }).filter(|i| !i.is_null()) else {
        return false;
    };
    if memo.player != pl.instance as usize {
        memo.player = pl.instance as usize;
        memo.free.clear();
    }
    let free = (|| -> R<bool> {
        let id = item_id(&item)?;
        if let Some(&free) = memo.free.get(&id) {
            return Ok(free);
        }
        let f = is_of_type(&id).ok_or("no WeaponObject.IsOfType")?;
        let is = |k: usize| -> R<bool> {
            let v = free_type(k).ok_or("no gamedataItemType")?;
            // SAFETY: the static with the ItemID in place.
            unsafe { crate::script_call::invoke::<bool>(core::ptr::null_mut(), f, &[Value::Ptr(id.as_ptr().cast()), Value::U64(v as u64)]) }
                .ok_or_else(|| "IsOfType failed".into())
        };
        let free = is(0)? || is(1)?;
        if memo.free.len() >= FREE_MEMO_MAX {
            memo.free.clear();
        }
        memo.free.insert(id, free);
        Ok(free)
    })()
    .unwrap_or(false);
    !free
}
/// The hand the game draws a weapon into: the left one in the left-handed mode.
fn weapon_hand() -> usize {
    // SAFETY: the pose controls' read.
    if unsafe { cvr_rig::vrik::cyberware_natives::left_handed() } {
        1
    } else {
        2
    }
}
/// SLOT-REFIND (our r32, world.lua slotsOf): the scan below is looked for again every SLOT_RECHECK s regardless.
const SLOT_RECHECK: f64 = 1.0;
fn slots_of(w: &mut World, pl: &Handle) -> Option<Handle> {
    let named = h(pl, "FindComponentByName", &[Value::U64(CName::hashed("ItemAttachmentSlots").0)]).unwrap_or(Handle::null());
    if !named.is_null() {
        if w.slot_how != 1 {
            w.slot_how = 1;
            log!("[VRReach] the hands' slots: the player's ItemAttachmentSlots, by its name (from Rust)\n");
        }
        w.slot_comp = None;
        return Some(named);
    }
    let owner = entity_id(pl).ok();
    if owner != w.slot_owner || w.time - w.slot_at >= SLOT_RECHECK {
        w.slot_comp = None;
        w.slot_owner = owner;
    }
    if let Some(c) = w.slot_comp.as_ref() {
        let gone = match h(c, "GetEntity", &[]) {
            Ok(e) => e.is_null() || m::<bool>(&e, "IsAttached", &[]) == Ok(false),
            Err(_) => false,
        };
        if gone {
            w.slot_comp = None;
            w.slot_gone += 1;
            if w.slot_gone <= 3 {
                log!("[VRReach] the hands' slots: the component kept is on a player no longer in the world (a save loaded): found again (from Rust)\n");
            }
        }
    }
    if w.slot_comp.is_none() {
        for c in crate::engine_objects::entity_components(pl) {
            if m::<u64>(&c, "GetName", &[]).is_ok_and(|n| CName(n).text().contains("ItemAttachmentSlots")) {
                w.slot_comp = Some(c);
                break;
            }
        }
        w.slot_at = w.time;
        if w.slot_comp.is_some() && w.slot_how != 2 {
            w.slot_how = 2;
            log!("[VRReach] the hands' slots: no component by the name ItemAttachmentSlots; found among the player's components (from Rust)\n");
        }
    }
    w.slot_comp.clone()
}
/// Where a weapon sits in hand `hand`: that hand's hold slot of the player's ItemAttachmentSlots.
fn hold_slot(w: &mut World, pl: &Handle, hand: usize) -> Option<(V3, Q)> {
    let comp = slots_of(w, pl)?;
    let mut t = WorldTransform([0; 0x20]);
    let name = CName::hashed(if hand == 1 { "WeaponLeft" } else { "WeaponRight" });
    // SAFETY: the slot component, held; the transform's storage for the out parameter.
    let found = unsafe { method::<bool>(comp.instance, "GetSlotTransform", &[Value::U64(name.0), Value::Out(t.0.as_mut_ptr().cast())]) };
    match found {
        None => {
            w.slot_comp = None;
            None
        }
        Some(false) => None,
        Some(true) => {
            let fixed = |k: usize| i32::from_le_bytes(t.0[k * 4..k * 4 + 4].try_into().expect("4 bytes")) as f32 / 131072.0;
            let q = |k: usize| f32::from_le_bytes(t.0[0x10 + k * 4..0x14 + k * 4].try_into().expect("4 bytes")) as f64;
            Some(([fixed(0) as f64, fixed(1) as f64, fixed(2) as f64], [q(0), q(1), q(2), q(3)]))
        }
    }
}
/// LOOT-06 (r85): V was in a vehicle at the last ask, and the times V got in that were told (the first ten).
static IN_VEHICLE_WAS: AtomicBool = AtomicBool::new(false);
static IN_VEHICLE_SAID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub(in crate::mechanics) fn blocked_now(pl: &Handle) -> R<bool> {
    if cvr_render::menu_lobby::active() {
        return Ok(true);
    }
    let in_vehicle = unsafe { core::ptr::read_volatile(&raw const cvr_rig::vrik::env::g_isInVehicle) };
    if in_vehicle != IN_VEHICLE_WAS.swap(in_vehicle, Ordering::Relaxed) && in_vehicle && IN_VEHICLE_SAID.fetch_add(1, Ordering::Relaxed) < 10 {
        cvr_host::vlog!("[VRReach] in a vehicle: no loot pointer and no loot chosen until V gets out; the triggers drive (LOOT-06) (from Rust)\n");
    }
    if in_vehicle {
        return Ok(true);
    }
    let r = super::requests_handler()?;
    if r.is_null() || m::<bool>(&r, "IsGamePaused", &[])? {
        return Ok(!r.is_null());
    }
    // SAFETY: a global script function with the player held.
    let vehicle = unsafe { crate::script_call::call_global_handle(core::ptr::null_mut(), "GetMountedVehicle", &[Value::Handle(pl)]) };
    if vehicle.is_some_and(|v| !v.is_null()) {
        return Ok(true);
    }
    // The definition and the field ids are boards' process cache, the board its per-player-instance one: every frame
    // asked GetAllBlackboardDefs and GetPlayerStateMachineBlackboard again and looked 4 names up. The definition is
    // still asked first, so a missing one fails before the board, as before.
    use super::boards::{cached_field, get};
    super::boards::cached_definition("PlayerStateMachine")?;
    let psm = super::boards::psm_board(pl)?;
    if psm.is_null() {
        return Err("no state machine board".into());
    }
    // The scanner up, a body carried, a grapple or a takedown: both hands are taken.
    const D: &str = "PlayerStateMachine";
    Ok(get::<i32>(&psm, "GetInt", cached_field(D, "Vision")?)? != 0
        || get::<bool>(&psm, "GetBool", cached_field(D, "Carrying")?)?
        || get::<i32>(&psm, "GetInt", cached_field(D, "Takedown")?)? != 0)
}
/// Whether the game offers a choice hub now (an NPC's or a device's choices on the UIInteractions board).
pub(super) fn choice_hub_up() -> bool {
    offers().1
}
/// What the game offers now: the owner of its loot prompt, and whether a choice hub is up.
fn offers() -> (Option<u64>, bool) {
    let (mut owner, mut hub) = (None, false);
    let _ = (|| -> R<()> {
        let defs = super::boards::defs()?;
        let d = super::boards::definition(&defs, "UIInteractions")?;
        let board = super::boards::system_board(d)?;
        if board.is_null() {
            return Err("no board".into());
        }
        if let Some((active, id)) = super::boards::variant_struct(&board, super::boards::field(d, "LootData")?, |data, class| {
            // SAFETY: the LootData value's fields.
            unsafe {
                let active = *(field_in(data, class, "isActive").ok()?.0 as *const bool);
                let id = *(field_in(data, class, "ownerId").ok()?.0 as *const u64);
                Some((active, id))
            }
        })? {
            if active {
                owner = Some(id);
            }
        }
        if let Some((active, choices)) = super::boards::variant_struct(&board, super::boards::field(d, "InteractionChoiceHub")?, |data, class| {
            // SAFETY: the InteractionChoiceHubData value's fields.
            unsafe {
                let active = *(field_in(data, class, "active").ok()?.0 as *const bool);
                let choices = *((field_in(data, class, "choices").ok()?.0 as *const u8).add(0x0C) as *const u32);
                Some((active, choices))
            }
        })? {
            hub = active && choices > 0;
        }
        Ok(())
    })();
    (owner, hub)
}
/// Loot, containers and devices: what a hand can take or use.
fn usable(e: &Handle) -> bool {
    is_a(e, "gameItemDropObject") || is_a(e, "gameItemObject") || is_a(e, "gameLootContainerBase") || is_a(e, "Device")
}
/// The class a live object is (IScriptable.GetClassName), "?" for none.
fn class_of(e: &Handle) -> &'static str {
    if e.is_null() {
        return "?";
    }
    // SAFETY: the caller's live object, held.
    unsafe { red4ext_abi::rtti::object_class(e.instance) }.map_or("?", |c| c.class_name().text())
}
/// A stash or a wardrobe (ours): a device with things in it, pointed at as a container is.
fn is_storage(e: &Handle) -> bool {
    if e.is_null() {
        return false;
    }
    if is_a(e, "Stash") {
        return true;
    }
    let n = class_of(e).to_lowercase();
    ["wardrobe", "stash", "locker", "closet"].iter().any(|k| n.contains(k))
}
/// A body to loot (ours): a person dead, knocked out or defeated -- never the player. Whether it has anything on it is
/// the game's to say: it offers its loot prompt or not, as for a look.
fn body(e: &Handle) -> bool {
    (|| -> R<bool> {
        if !is_a(e, "ScriptedPuppet") || m::<bool>(e, "IsPlayer", &[])? {
            return Ok(false);
        }
        Ok(m::<bool>(e, "IsDead", &[])?
            || m::<bool>(e, "IsIncapacitated", &[])?
            || super::lobby_rtti::static_call("ScriptedPuppet", "IsDefeated", &[super::lobby_rtti::A::H(e)])
                .map(|o| super::lobby_rtti::Val::of(&o).bool())
                .ok_or("IsDefeated failed")?)
    })()
    .unwrap_or(false)
}
/// What the look-at is on, if it is something to point at (ours): a container, a stash or a wardrobe, a body.
fn pointable(e: &Handle) -> Option<Lootable> {
    if e.is_null() {
        None
    } else if is_a(e, "gameLootContainerBase") || is_storage(e) {
        Some(Lootable::Container)
    } else if body(e) {
        Some(Lootable::Body)
    } else {
        None
    }
}
/// What a look opens no more, holstered (ours): what a hand could take instead -- a container or a body, listed or not,
/// loot the targeting system lists (`t`), or loot just dropped that the next refresh lists.
fn hand_loot(e: &Handle, t: Option<&Thing>) -> Option<Lootable> {
    pointable(e).or_else(|| match t {
        Some(t) => t.item.then_some(Lootable::Loot),
        None => is_a(e, "gameItemDropObject").then_some(Lootable::Loot),
    })
}
fn refresh(w: &mut World, pl: &Handle) {
    let mut list = Vec::new();
    let result = (|| -> R<(bool, u32)> {
        let qt: &'static IType = unsafe { &*(crate::script_call::class_any("TargetSearchQuery").ok_or("no TargetSearchQuery")? as *const Class as *const IType) };
        let mut query = crate::script_call::Owned::of_type(qt).ok_or("no query storage")?;
        // SAFETY: the query constructed by its own type; its fields by RTTI.
        unsafe {
            let class = &*(qt as *const IType as *const Class);
            let at = query.as_mut_ptr().cast::<c_void>();
            *(field_in(at, class, "maxDistance")?.0 as *mut f32) = (EDIBLE_RANGE + 1.0) as f32;
            let (set, set_ty) = field_in(at, class, "testedSet")?;
            write_enum(set, set_ty, crate::script_call::enum_value("TargetingSet", "Complete").ok_or("no TargetingSet.Complete")?);
            *(field_in(at, class, "ignoreInstigator")?.0 as *mut bool) = true;
        }
        let targeting_held = super::game_system("GetTargetingSystem");
        let targeting = targeting_held.instance;
        if targeting.is_null() {
            return Err("no targeting system".into());
        }
        // SAFETY: the targeting system; the parts array constructed by its type for the out parameter.
        let class = unsafe { red4ext_abi::rtti::object_class(targeting) }.ok_or("no class")?;
        let f = class.function(CName::hashed("GetTargetParts")).ok_or("no GetTargetParts")?;
        let parts_ty: &IType = unsafe { &*f.params.as_slice().get(2).and_then(|p| p.as_ref()).ok_or("no parts parameter")?.ty };
        let mut parts = crate::script_call::Owned::of_type(parts_ty).ok_or("no parts storage")?;
        let ok = unsafe {
            crate::script_call::invoke::<bool>(targeting, f, &[Value::Handle(pl), Value::Ptr(query.as_ptr().cast()), Value::Out(parts.as_mut_ptr().cast())])
        }
        .ok_or("GetTargetParts failed")?;
        if !ok {
            return Ok((false, 0));
        }
        let get = native_class_function("TS_TargetPartInfo", "GetComponent").ok_or("no TS_TargetPartInfo.GetComponent")?;
        let mut seen = std::collections::HashSet::new();
        let mut bodies: std::collections::HashMap<u64, Vec<Handle>> = Default::default();
        let count;
        // SAFETY: the array's elements by its own type.
        unsafe {
            let storage = parts.as_mut_ptr().cast::<c_void>();
            count = parts_ty.array_length(storage);
            for i in 0..count {
                let part = parts_ty.array_element(storage, i);
                let c = crate::script_call::invoke_handle(core::ptr::null_mut(), get, &[Value::Ptr(part)]).ok_or("GetComponent failed")?;
                if c.is_null() {
                    continue;
                }
                let e = h(&c, "GetEntity", &[])?;
                if e.is_null() {
                    continue;
                }
                let id = entity_id(&e)?;
                if !seen.insert(id) {
                    // ours: a body's further parts, each a point it is pointed at by
                    if let Some(parts) = bodies.get_mut(&id) {
                        parts.push(c);
                    }
                } else if body(&e) {
                    bodies.insert(id, vec![c]);
                    list.push(Thing { body: true, ..Thing::found(id, e) });
                } else if usable(&e) {
                    let item = is_a(&e, "gameItemDropObject") || is_a(&e, "gameItemObject");
                    let container = is_a(&e, "gameLootContainerBase") || is_storage(&e);
                    let mut thing = Thing { item, container, ..Thing::found(id, e) };
                    if item {
                        if !w.edible.contains_key(&id) {
                            if let Some(e) = edible_of(&thing.entity) {
                                w.edible.insert(id, e);
                            }
                        }
                        thing.edible = w.edible.get(&id).copied().flatten();
                        thing.far = thing.edible.is_some() || is_a(&thing.entity, "gameItemDropObject");
                    }
                    list.push(thing);
                }
            }
        }
        for t in list.iter_mut() {
            if let Some(parts) = bodies.remove(&t.id) {
                t.parts = parts;
            }
        }
        Ok((true, count))
    })();
    // Reported once per player when it answers (the first one in a world can come before the targeting system is
    // there), a failure each time it changes.
    static REFRESH_REPORTED: super::PerPlayer = super::PerPlayer::new();
    static LAST_ERROR: Mutex<Option<String>> = Mutex::new(None);
    match &result {
        Ok((ok, parts)) => {
            if REFRESH_REPORTED.first() {
                cvr_host::vlog!("[mechanics] reach: GetTargetParts from Rust (ok={ok}, {parts} parts, {} usable things)\n", list.len());
            }
        }
        Err(e) => {
            let mut last = LAST_ERROR.lock().unwrap_or_else(|p| p.into_inner());
            if last.as_deref() != Some(e.as_str()) {
                log!("[mechanics] reach: the targeting query failed: {e}\n");
                *last = Some(e.clone());
            }
        }
    }
    // ours: what the look-at found that the list does not have (the probe), kept while it is there and near
    let pp = m::<[f32; 4]>(pl, "GetWorldPosition", &[]).ok().map(v3_of);
    let old = std::mem::take(&mut w.things);
    w.adopted.retain(|id, t| {
        if list.iter().any(|x| x.id == *id) {
            return true;
        }
        let here = if alive(&t.entity) { m::<[f32; 4]>(&t.entity, "GetWorldPosition", &[]).ok().map(v3_of) } else { None };
        if !here.zip(pp).is_some_and(|(here, pp)| len(sub(here, pp)) < EDIBLE_RANGE + 1.0) {
            return false;
        }
        let mut t = t.clone();
        t.look_seen = old.iter().find(|x| x.id == *id).map_or(t.look_seen, |x| x.look_seen);
        list.push(t);
        true
    });
    w.things = list;
    let time = w.time;
    w.snubbed.retain(|_, till| *till >= time);
    w.under.retain(|_, at| time - *at <= 5.0);
    w.point_rest.retain(|_, r| r.0 >= time);
}
/// What an item lying about is to eat or drink (ItemActionsHelper's eat and drink actions): None before its item
/// object answers, Some(None) for neither.
fn edible_of(e: &Handle) -> Option<Option<Edible>> {
    let io = if is_a(e, "gameItemDropObject") { h(e, "GetItemObject", &[]).ok()? } else { e.clone() };
    if !is_a(&io, "gameItemObject") {
        return None;
    }
    let item = item_id(&io).ok()?;
    let kind=super::consume::kind_of(&aligned_item(item));
    if (1..=3).contains(&kind) {return Some(Some(Edible{item,drink:kind!=1}));}
    let action = |name: &str| {
        let values = [Value::Ptr(item.as_ptr().cast())];
        let f = crate::script_call::static_function_for("ItemActionsHelper", name, &values)?;
        // SAFETY: a static with the ItemID in place.
        unsafe { crate::script_call::invoke_handle(core::ptr::null_mut(), f, &values) }
    };
    let drink = action("GetDrinkAction").is_some_and(|a| !a.is_null());
    let eat = action("GetEatAction").is_some_and(|a| !a.is_null());
    Some((drink || eat).then_some(Edible { item, drink }))
}
/// Where a thing is this frame: its origin, nudged up a little for loot (a drop's origin is its bottom).
fn where_of(t: &Thing) -> Option<V3> {
    let p = v3_of(m::<[f32; 4]>(&t.entity, "GetWorldPosition", &[]).ok()?);
    Some([p[0], p[1], p[2] + if t.item { 0.02 } else if t.body { BODY_LIFT } else { 0.0 }])
}
/// The points a body is pointed at by this frame (ours): its targeting parts where they are now (they follow it as it
/// lies), or its place without them.
fn body_points(t: &Thing) -> Vec<V3> {
    let mut pts: Vec<V3> = t.parts.iter().filter_map(|c| m::<[[f32; 4]; 4]>(c, "GetLocalToWorld", &[]).ok()).map(|l2w| v3_of(l2w[3])).filter(|p| !p[0].is_nan()).collect();
    if pts.is_empty() {
        pts.extend(t.pos);
    }
    pts
}
fn hands(w: &mut World, pl: &Handle, dt: f64) -> R<()> {
    let wp = m::<[f32; 4]>(pl, "GetWorldPosition", &[])?;
    // SAFETY: the menu pointer's read.
    let hits = unsafe {
        cvr_rig::vrik::vr_menu::menu_pointer([wp[0], wp[1], wp[2], 1.0], [1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [1.0, 1.0, 0.0, 0.0])
    };
    let hits = (hits.len() >= 8).then_some(hits);
    let (pp, pq) = (v3_of(wp), q64(m::<[f32; 4]>(pl, "GetWorldOrientation", &[])?));
    let mut ts = None;
    for hand in 1..=2 {
        let busy = holds(&mut w.free_memo, &mut ts, pl, hand);
        let hd = &mut w.hands[hand - 1];
        hd.pos = None;
        hd.palm = None;
        hd.ray = None;
        // SAFETY: the palm's read.
        let mp = unsafe { cvr_rig::vrik::hand_body::palm_model_pos(hand == 2) };
        if mp[3] > 0.5 {
            hd.pos = Some(add(pp, qrot(pq, v3_of(mp))));
        }
        // The ray things are pointed at with: out of the middle of the palm.
        if let Some(pos) = hd.pos {
            // SAFETY: as above.
            let r = q64(unsafe { cvr_rig::vrik::hand_body::palm_model_rot(hand == 2) });
            hd.palm = Some((add(pos, qrot(pq, qrot(r, PALM_AT[hand - 1]))), qrot(pq, qrot(r, PALM_OUT[hand - 1]))));
        }
        let mut grip = 0.0;
        let mut trig = 0.0;
        let was = hd.rel.take();
        if let Some(hits) = &hits {
            let (o, e) = (hits[4 * hand - 2], hits[4 * hand - 1]);
            grip = e[3] as f64;
            trig = o[3] as f64;
            if super::computer_pointer::live_hand() == hand {
                trig = 0.0; // CMP-03 (r105): this hand's ray is a computer's pointer now, its trigger that pointer's click
            }
            let d = sub(v3_of(e), v3_of(o));
            let l = len(d);
            if l > 1e-3 {
                hd.ray = Some((v3_of(o), mul(d, 1.0 / l)));
            }
            hd.rel = Some(sub(v3_of(o), pp));
        }
        // The controller's velocity against the body, smoothed: what a snatch is read from.
        match (hd.rel, was) {
            (Some(rel), Some(was)) if dt > 1e-4 => {
                let v = mul(sub(rel, was), 1.0 / dt);
                let k = (dt / VEL_SMOOTH).min(1.0);
                hd.vel = Some(match hd.vel {
                    Some(old) => add(old, mul(sub(v, old), k)),
                    None => v,
                });
            }
            _ => hd.vel = None,
        }
        hd.grip_prev = hd.grip;
        hd.grip = grip >= GRIP_ON || (hd.grip && grip > GRIP_OFF);
        hd.trigger = trig >= TRIG_ON || (hd.trigger && trig > TRIG_OFF);
        hd.busy = busy;
    }
    Ok(())
}
/// The thing a hand reaches for: nearest the palm within NEAR, else the one its palm points at within PULL_RANGE.
fn choose(w: &World, hd: &WHand) -> Option<(usize, Kind, f64)> {
    let pos = hd.pos.filter(|_| !hd.busy)?;
    let fresh = |t: &Thing| w.snubbed.get(&t.id).copied().unwrap_or(-1.0) < w.time && !super::door_panel::claims_green_door(t.id);
    let mut best: Option<(usize, f64)> = None;
    for (i, t) in w.things.iter().enumerate() {
        if let Some(tp) = t.pos.filter(|_| fresh(t) && !t.body) {
            let d = len(sub(tp, pos));
            if d < NEAR && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
    }
    if let Some((i, d)) = best {
        return Some((i, Kind::Near, d));
    }
    let (o, dir) = hd.palm?;
    let mut best_a: Option<(usize, f64)> = None;
    let angle = |v: V3, d: V3| {
        let along = dot(v, d);
        (along > 0.1).then(|| (len(sub(v, mul(d, along))) - RAY_RADIUS).max(0.0).atan2(along))
    };
    for (i, t) in w.things.iter().enumerate() {
        if let Some(tp) = t.pos.filter(|tp| fresh(t) && !t.body && len(sub(*tp, pos)) <= if t.far { EDIBLE_RANGE } else { PULL_RANGE }) {
            if let Some(mut a) = angle(sub(tp, o), dir) {
                if a < if t.far { EDIBLE_CONE } else { POINT_CONE } {
                    if t.far {
                        a *= EDIBLE_FIRST;
                    }
                    if best_a.is_none_or(|(_, ba)| a < ba) {
                        best_a = Some((i, a));
                    }
                }
            }
            // these are also what the fingers point at
            if let (true, Some((po, pd))) = (t.far, hd.ray) {
                if let Some(a) = angle(sub(tp, po), pd).filter(|a| *a < EDIBLE_CONE) {
                    let a = a * EDIBLE_FIRST;
                    if best_a.is_none_or(|(_, ba)| a < ba) {
                        best_a = Some((i, a));
                    }
                }
            }
        }
    }
    best_a.map(|(i, a)| (i, Kind::Aim, a))
}
fn aim(w: &mut World, p: Option<V3>) {
    w.look = if p.is_some() { Look::Hand } else { Look::Eyes };
    match p {
        Some(p) => {
            cvr_rig::vrik::reach::set_aim_point([p[0] as f32, p[1] as f32, p[2] as f32, 1.0]);
            w.last_aim = true;
        }
        None if w.last_aim => {
            cvr_rig::vrik::reach::set_aim_point([0.0; 4]);
            w.last_aim = false;
        }
        None => {}
    }
}
fn use_(w: &mut World) {
    cvr_rig::vrik::reach::set_use_seconds(USE_FOR);
    w.uses += 1;
}

// ---- holstered, the controller points (ours: POINT_*, HIT_*, EXTENT_*, PROBE_* at the top)

/// The first surface the controller's ray meets within `reach` (m): the point, how far along the ray, and its group
/// (HIT_GROUPS' index: a body's ragdoll is Ragdoll or AI). A group this build lacks finds nothing.
fn pointer_hit(o: V3, d: V3, reach: f64) -> Option<(V3, f64, usize)> {
    let sq = super::game_system("GetSpatialQueriesSystem");
    if sq.is_null() {
        return None;
    }
    let (a, b) = (add(o, mul(d, HIT_START)), add(o, mul(d, reach)));
    let mut best: Option<(V3, f64, usize)> = None;
    for (g, group) in HIT_GROUPS.iter().enumerate() {
        if let Ok(Some(p)) = super::view::raycast(sq.instance, "SyncRaycastByCollisionGroup", a, b, group, &[Value::Bool(false), Value::Bool(false)]) {
            let on = dot(sub(p, o), d);
            if on > HIT_START * 0.5 && best.is_none_or(|(_, nearest, _)| on < nearest) {
                best = Some((p, on, g));
            }
        }
    }
    best
}
/// The point the look-at is turned onto for the surface a hand's ray hit: a little into it, so the line from the eyes
/// meets it.
fn into_hit(hd: &WHand) -> Option<V3> {
    hd.hit.zip(hd.ray).map(|(hit, (_, d))| add(hit, mul(d, HIT_INTO)))
}
/// The surface a hand's ray hit is a body's (BODY_GROUPS).
fn body_hit(hd: &WHand) -> bool {
    hd.hit.is_some() && hd.hit_group.is_some_and(|g| BODY_GROUPS.contains(&HIT_GROUPS[g]))
}
/// A ray is on a thing (touch): one no ray has been on for UNDER_GONE s is asked again at once.
fn touch(w: &mut World, id: u64) {
    let last = w.under.get(&id).copied();
    if last != Some(w.time) {
        if last.is_none_or(|l| w.time - l > UNDER_GONE) {
            w.point_rest.remove(&id);
        }
        w.under.insert(id, w.time);
    }
}
/// A thing pointed at the game would not offer rests (POINT_REST): found by the surface the ray meets (`surface`), only
/// that way of finding it rests; by its origin or a body's parts, every way.
fn resting(w: &mut World, id: u64, surface: bool) -> bool {
    let Some(&(till, all)) = w.point_rest.get(&id) else { return false };
    if w.time >= till {
        w.point_rest.remove(&id);
        return false;
    }
    all || surface
}
/// The points of a thing the look-at is turned onto by turns while the game offers nothing for it (POINT_NUDGE): a
/// body's parts and its middle (where the ray meets it first, r29); a container's surface where the ray meets it, a
/// little over its origin, and its origin. Found by the surface the ray meets, only that surface.
fn points_of(t: &Thing, hd: &WHand, via: Option<Via>) -> Vec<V3> {
    let into = into_hit(hd);
    let mut pts = Vec::new();
    if matches!(via, Some(Via::Extent | Via::Look)) {
        pts.extend(into);
    } else if t.body {
        if matches!(via, Some(Via::Body | Via::Wide)) && body_hit(hd) {
            pts.extend(into);
        }
        pts.extend(t.points.iter().copied());
        pts.extend(t.pos);
    } else if let Some(pos) = t.pos {
        if let (Some(hit), Some(p)) = (hd.hit, into) {
            let (dx, dy, up) = (hit[0] - pos[0], hit[1] - pos[1], hit[2] - pos[2]);
            if (dx * dx + dy * dy).sqrt() <= EXTENT_SIDE && up >= -EXTENT_BELOW && up <= EXTENT_UP {
                pts.push(p);
            }
        }
        pts.push(add(pos, [0.0, 0.0, 0.35]));
        pts.push(pos);
    }
    pts
}
/// HOLSTERED (choosePointed): the container or body the controller's ray is on within POINT_REACH -- the one already
/// chosen (`keep`, and how it was found) with POINT_KEEP times the room: its index, how far off the ray beyond
/// POINT_RADIUS (rad; below 0 within it: m), the point the look-at is turned onto, and by what it was found. Nothing
/// while the ray points at the floor by the feet. What a ray is on is touched whether it rests or not.
fn choose_pointed(w: &mut World, hand: usize, keep: Option<(u64, Option<Via>)>) -> Option<(usize, f64, V3, Via)> {
    let hd = &w.hands[hand - 1];
    let (o, d) = hd.ray?;
    if hd.busy || d[2] < -POINT_DOWN {
        return None;
    }
    let (hit, into, on_body) = (hd.hit, into_hit(hd), body_hit(hd));
    let time = w.time;
    // (what it is on: index, how far off, the point, by what, found by a surface)
    let mut on: Vec<(usize, f64, V3, Via, bool)> = Vec::new();
    for (i, t) in w.things.iter().enumerate() {
        let Some(pos) = t.pos.filter(|_| t.container || t.body) else { continue };
        let kept = keep.is_some_and(|(id, _)| id == t.id);
        // (the look-at may miss a frame or two: a thing already chosen is kept that long)
        let on_it = w.looked_id == Some(t.id) || (kept && time - t.look_seen < 0.15);
        if let (Some(p), true) = (into, on_it) {
            if (kept && keep.is_some_and(|(_, via)| via != Some(Via::Origin))) || t.adopted.is_some_and(|(at, by)| by == hand && time - at < 1.0) {
                on.push((i, POINTER_CONE * 0.4, p, Via::Look, true));
            }
        }
        // the ray meets a body: that body, never the container behind or under it (r29)
        if let (true, true, Some(hit), Some(p)) = (t.body, on_body, hit, into) {
            let mut near: Option<f64> = None;
            for q in &t.points {
                let dq = len(sub(*q, hit));
                if near.is_none_or(|n| dq < n) {
                    near = Some(dq);
                }
            }
            if let Some(near) = near.filter(|n| *n <= BODY_HIT) {
                on.push((i, -POINT_RADIUS - KEEP_MARGIN - 0.01 - near * 0.1, p, Via::Body, false));
            }
        }
        if let (true, false, Some(hit), Some(p)) = (t.container, on_body, hit, into) {
            let (dx, dy) = (hit[0] - pos[0], hit[1] - pos[1]);
            let (across, up) = ((dx * dx + dy * dy).sqrt(), hit[2] - pos[2]);
            let room = if kept { 1.25 } else { 1.0 };
            if across <= EXTENT_SIDE * room && up >= -EXTENT_BELOW && up <= EXTENT_UP && len(sub(pos, o)) <= POINT_REACH + EXTENT_SIDE {
                let mut a = POINTER_CONE * (0.5 + 0.5 * (across / EXTENT_SIDE).min(1.0));
                if w.looked_id == Some(t.id) {
                    // of containers side by side, the one the look-at is on
                    a *= 0.5;
                }
                on.push((i, a, p, Via::Extent, true));
            }
        }
        if w.snubbed.get(&t.id).copied().unwrap_or(-1.0) < time {
            // kept within POINT_KEEP times the room; but between two things near the ray the nearer wins, by its
            // distance from the ray (m, below 0 within POINT_RADIUS), the one kept by KEEP_MARGIN
            let room = if kept { POINT_KEEP } else { 1.0 };
            let mut here: Option<(f64, V3)> = None;
            let points = if t.body { t.points.as_slice() } else { core::slice::from_ref(&pos) };
            for &p in points {
                let v = sub(p, o);
                let along = dot(v, d);
                if along > 0.1 && len(v) <= POINT_REACH * if kept { 1.1 } else { 1.0 } {
                    let off = len(sub(v, mul(d, along)));
                    if (off - POINT_RADIUS * room).atan2(along) < POINTER_CONE * room {
                        let mut a = off - POINT_RADIUS - if kept { KEEP_MARGIN } else { 0.0 };
                        if a > 0.0 {
                            a = a.atan2(along);
                        }
                        if here.is_none_or(|(h, _)| a < h) {
                            here = Some((a, p));
                        }
                    }
                }
            }
            if let Some((a, p)) = here {
                on.push((i, a, p, Via::Origin, false));
            }
        }
    }
    let mut best: Option<(usize, f64, V3, Via)> = None;
    for (i, a, p, via, surface) in on {
        let id = w.things[i].id;
        touch(w, id);
        if !resting(w, id, surface) && best.is_none_or(|(_, b, _, _)| a < b) {
            best = Some((i, a, p, via));
        }
    }
    best
}
/// What the game's look-at is on now (GetLookAtObject), and its id.
fn looking(pl: &Handle) -> Option<(Handle, u64)> {
    let targeting_held = super::game_system("GetTargetingSystem");
    if targeting_held.is_null() {
        return None;
    }
    // SAFETY: the targeting system with the player held.
    let o = unsafe { call_handle(targeting_held.instance, "GetLookAtObject", &[Value::Handle(pl), Value::Bool(false), Value::Bool(false)]) }.filter(|o| !o.is_null())?;
    let id = entity_id(&o).ok()?;
    Some((o, id))
}
/// A point the probe found nothing at: not asked again for PROBE_NO s within PROBE_NO_R.
fn refused(w: &mut World, p: V3) -> bool {
    let time = w.time;
    w.probe_no.retain(|(_, till)| *till >= time);
    w.probe_no.iter().any(|(q, _)| len(sub(*q, p)) < PROBE_NO_R)
}
fn refuse(w: &mut World, p: Option<V3>) {
    if let Some(p) = p {
        w.probe_no.push((p, w.time + PROBE_NO));
    }
}
/// With nothing chosen (the probe): the look-at turned onto the surface a resting ray is on, and what it finds there
/// taken into the list. True while it holds the look-at.
fn probe(w: &mut World) -> bool {
    if let Some(pr) = w.probe.as_ref() {
        let (hand, p, since) = (pr.hand, pr.p, pr.since);
        let hd = &w.hands[hand - 1];
        let (Some(hit), Some((ro, _)), false) = (hd.hit, hd.ray, hd.busy) else {
            w.probe = None;
            return false;
        };
        let into = into_hit(hd);
        let kind = if w.time - since > 0.04 { pointable(&w.looked) } else { None };
        if let (Some(kind), Some(id)) = (kind, w.looked_id) {
            if !resting(w, id, true) {
                let i = match w.things.iter().position(|t| t.id == id) {
                    Some(i) => i,
                    None => {
                        let (container, body) = (kind == Lootable::Container, kind == Lootable::Body);
                        w.things.push(Thing { container, body, ..Thing::found(id, w.looked.clone()) });
                        w.things.len() - 1
                    }
                };
                let time = w.time;
                let t = &mut w.things[i];
                t.adopted = Some((time, hand));
                t.pos = where_of(t);
                let t = t.clone();
                w.adopted.insert(id, t);
                w.probe = None;
                log!(
                    "[VRReach] the look-at on the pointer found {} {id} ({}) {:.2} m off (from Rust)\n",
                    if kind == Lootable::Body { "a body" } else { "a container" },
                    class_of(&w.looked),
                    len(sub(hit, ro))
                );
                aim(w, into);
                return true;
            }
        }
        if w.time - since > PROBE_FOR {
            refuse(w, Some(p));
            w.probe = None;
            return false;
        }
        aim(w, into);
        return true;
    }
    // the hands take turns, so a ray resting on a wall does not keep the other hand's from being asked
    for k in 0..2 {
        let h = (w.probe_turn + k) % 2 + 1;
        let (hit, busy, steady) = (w.hands[h - 1].hit, w.hands[h - 1].busy, w.hands[h - 1].steady_for);
        let Some(hit) = hit.filter(|_| !busy) else { continue };
        if steady >= PROBE_STEADY && !refused(w, hit) {
            let (owner, hub) = offers();
            if owner.is_some() || hub {
                return false;
            }
            w.probe = Some(Probe { hand: h, p: hit, since: w.time });
            w.probe_turn = h % 2;
            let into = into_hit(&w.hands[h - 1]);
            aim(w, into);
            return true;
        }
    }
    false
}
/// The weapon a thing on the ground is (its ItemID), or None.
fn weapon_in(t: &Thing) -> Option<[u8; 16]> {
    let io = if is_a(&t.entity, "gameItemDropObject") { h(&t.entity, "GetItemObject", &[]).ok()? } else { t.entity.clone() };
    if is_a(&io, "gameweaponObject") {
        item_id(&io).ok()
    } else {
        None
    }
}
/// What hand `hand` takes: the interaction button pressed on it, and a weapon taken by the weapon hand drawn into it.
fn take(w: &mut World, hand: usize, t: &Thing) {
    use_(w);
    // SHD-03 (our r29, world.lua take): a data shard read as it is taken appears in this hand (data_shard.rs TOOK)
    *LAST_TAKE.lock().unwrap_or_else(|p| p.into_inner()) = Some((hand, std::time::Instant::now()));
    if hand == weapon_hand() {
        if let Some(id) = weapon_in(t) {
            w.draw = Some(Draw { id, till: w.time + DRAW_WITHIN });
        }
    }
}
/// The game's take-and-equip: a DrawItemRequest, made at once -- the weapon is in the hand already.
fn draw_taken(w: &mut World, pl: &Handle) {
    let Some(d) = w.draw.as_ref() else { return };
    let ts_held = super::game_system("GetTransactionSystem");
    let ts = ts_held.instance;
    // SAFETY: the transaction system with the ItemID in place.
    let has = !ts.is_null() && unsafe { method::<bool>(ts, "HasItem", &[Value::Handle(pl), Value::Ptr(d.id.as_ptr().cast())]) }.unwrap_or(false);
    if has {
        let id = d.id;
        w.draw = None;
        let ok = (|| -> R<()> {
            let class = crate::script_call::class_any("DrawItemRequest").ok_or("no DrawItemRequest")?;
            // SAFETY: a new request owned by its handle; its fields by RTTI.
            let r = unsafe { Handle::from_instance(class.create_instance()) };
            unsafe {
                let (owner, owner_ty) = field_in(r.instance, class, "owner")?;
                if owner_ty.kind() == RttiKind::WeakHandle as u8 {
                    let weak = red4ext_abi::handle::WeakHandle::from_handle(pl);
                    owner_ty.assign(owner, (&weak as *const red4ext_abi::handle::WeakHandle).cast());
                } else {
                    owner_ty.assign(owner, (pl as *const Handle).cast());
                }
                let (item, _) = field_in(r.instance, class, "itemID")?;
                core::ptr::copy_nonoverlapping(id.as_ptr(), item as *mut u8, 16);
                let (anim, anim_ty) = field_in(r.instance, class, "equipAnimationType")?;
                write_enum(anim, anim_ty, crate::script_call::enum_value("gameEquipAnimationType", "Instant").ok_or("no Instant")?);
            }
            let f = native_class_function("ScriptGameInstance", "GetScriptableSystemsContainer").ok_or("no container")?;
            let g = game();
            // SAFETY: the game instance's static; the equipment system held for the call.
            unsafe {
                let container = crate::script_call::invoke_handle(core::ptr::null_mut(), f, &[Value::Ptr((&g as *const crate::script_call::GameInstance).cast())])
                    .filter(|c| !c.is_null())
                    .ok_or("no container")?;
                let system = call_handle(container.instance, "Get", &[Value::U64(CName::hashed("EquipmentSystem").0)]).filter(|s| !s.is_null()).ok_or("no EquipmentSystem")?;
                method::<()>(system.instance, "QueueRequest", &[Value::Handle(&r)]).ok_or("QueueRequest failed")?;
            }
            Ok(())
        })();
        if ok.is_ok() {
            w.draws += 1;
        }
    } else if w.time > d.till {
        w.draw = None;
    }
}
fn alive(e: &Handle) -> bool {
    !e.is_null() && m::<bool>(e, "IsAttached", &[]).unwrap_or(false)
}
/// Loot snatched by hand `hand`: it leaves from where it lies toward the palm -- a weapon for that hand toward its hold.
fn pull(w: &mut World, hand: usize, t: &Thing) -> bool {
    let Some(from) = where_of(t) else { return false };
    let (Ok(p), Ok(q)) = (m::<[f32; 4]>(&t.entity, "GetWorldPosition", &[]), m::<[f32; 4]>(&t.entity, "GetWorldOrientation", &[])) else { return false };
    let Some(hp) = w.hands[hand - 1].pos else { return false };
    let d = len(sub(hp, from));
    w.flight = Some(Flight {
        hand,
        thing: t.clone(),
        start: v3_of(p),
        lift: from[2] - p[2] as f64,
        q: q64(q),
        since: w.time,
        duration: (d / FLIGHT_SPEED).clamp(FLIGHT_MIN, FLIGHT_MAX),
        asked: false,
        landed: None,
        weapon: hand == weapon_hand() && weapon_in(t).is_some(),
    });
    w.pulls += 1;
    let what = t.edible.map(|e| e.how()).unwrap_or(if weapon_in(t).is_some() { "a weapon" } else { "loot" });
    log!("[VRReach] pulled {what} from {d:.2} m (from Rust)\n");
    true
}
/// A frame of the flight.
fn fly(w: &mut World, pl: &Handle, marks: &mut [Option<Mark>; 2]) {
    let Some(f) = w.flight.as_ref() else { return };
    let (hand, e) = (f.hand, f.thing.entity.clone());
    if !alive(&e) {
        w.flight = None;
        return;
    }
    let s = ((w.time - f.since) / f.duration).min(1.0);
    let k = s * s * (3.0 - 2.0 * s);
    let (mut to, mut q, mut take_at) = (None, f.q, TAKE_AT);
    if f.weapon {
        let (fq, _) = (f.q, ());
        if let Some((hp, hq)) = hold_slot(w, pl, hand) {
            let r = (s / ALIGN_BY).min(1.0);
            (to, q, take_at) = (Some(hp), slerp(fq, hq, r * r * (3.0 - 2.0 * r)), 1.0);
        }
    }
    let f = w.flight.as_ref().expect("checked");
    let hand_pos = w.hands[hand - 1].pos;
    let to = to.or_else(|| hand_pos.map(|p| sub(p, [0.0, 0.0, f.lift]))).unwrap_or(f.start);
    let p = add(add(f.start, mul(sub(to, f.start), k)), [0.0, 0.0, ARC * 4.0 * k * (1.0 - k)]);
    place(&e, p, q);
    let at = [p[0], p[1], p[2] + f.lift];
    aim(w, Some(at));
    let f = w.flight.as_mut().expect("checked");
    if s >= 1.0 && f.landed.is_none() {
        f.landed = Some(w.time);
    }
    if f.thing.edible.is_some() {
        if s >= 1.0 {
            let (thing, start, fq) = (f.thing.clone(), f.start, f.q);
            w.flight = None;
            // A completed flick commits the pull. A short squeeze may
            // already have ended during the arc. Never catch into lost tracking.
            let supported=thing.edible.is_some_and(|f|vr_food(f.item));
            if hand_pos.is_some() && (supported || w.hands[hand - 1].grip) {
                hold_food(w, pl, hand, &thing, Some((start, fq)));
            } else {
                place(&e, start, fq);
            }
        }
        if w.flight.is_some() {
            marks[hand - 1] = Some(Mark { pos: at, radius: Some(0.05), kind: Kind::Lock, ready: true, from: hand_pos, lift: Some(0.06) });
        }
        return;
    }
    if s >= take_at && !f.asked && offers().0 == Some(f.thing.id) {
        f.asked = true;
        let t = f.thing.clone();
        take(w, hand, &t);
        log!("[VRReach] flying loot: the game offered it, taken (from Rust)\n");
    }
    // it has arrived, the ray is on it, and the prompt stayed on something beside it
    let f = w.flight.as_mut().expect("checked");
    if f.landed.is_some_and(|l| w.time - l > LAND_ASK) && !f.asked {
        if let Some(owner) = offers().0 {
            f.asked = true;
            let t = f.thing.clone();
            take(w, hand, &t);
            log!("[VRReach] flying loot: the prompt is on {owner}, not on it; pressed anyway (from Rust)\n");
        }
    }
    let f = w.flight.as_ref().expect("checked");
    if f.landed.is_some_and(|l| w.time - l > GIVE_UP) {
        log!("[VRReach] flying loot: the game did not take it, back where it lay; asked {} (from Rust)\n", f.asked);
        let (start, fq, id) = (f.start, f.q, f.thing.id);
        place(&e, start, fq);
        w.snubbed.insert(id, w.time + SNUB);
        w.flight = None;
        return;
    }
    marks[hand - 1] = Some(Mark { pos: at, radius: Some(0.05), kind: Kind::Lock, ready: true, from: hand_pos, lift: Some(0.06) });
}

// ---- food and drink in the hand
fn placed_now(t: &Thing) -> Option<(V3, Q)> {
    let p = m::<[f32; 4]>(&t.entity, "GetWorldPosition", &[]).ok()?;
    let q = m::<[f32; 4]>(&t.entity, "GetWorldOrientation", &[]).ok()?;
    Some((v3_of(p), q64(q)))
}
fn haptic(hand: usize) {
    // SAFETY: the plugin's own native.
    unsafe { crate::script_call::call_native::<()>("VRHapticEvent", &[Value::Int32(20), Value::Int32(hand as i32)]) };
}
/// holdFood: the grip holds it -- lifted from where it is now (after a flight, not where it lay).
fn hold_food(w: &mut World, pl:&Handle, hand: usize, t: &Thing, from: Option<(V3, Q)>) {
    let now = placed_now(t);
    let (start, q) = from.or(now).unwrap_or(([0.0; 3], [0.0, 0.0, 0.0, 1.0]));
    let mut receipt=None;
    if let Some(food)=t.edible {
        let id=aligned_item(food.item);
        if vr_food(food.item) {
            w.target=None;
            w.snubbed.insert(t.id,w.time+SNUB);
            // Recheck cached loot before issuing a single, addressed pickup.
            if alive(&t.entity) && edible_of(&t.entity).flatten().is_some_and(|x|x.item==food.item) {
                if let Some((before,requested))=super::consume::request_pull(pl,&t.entity,&id,hand-1) {
                    receipt=Some(Receipt{owner:pl.instance as usize,id,before,requested});
                }
            }
            if receipt.is_none() {
                if alive(&t.entity) {place(&t.entity,start,q);}
                aim(w,None);
                return;
            }
        }
    }
    w.eating = Some(Eating { receipt,hand, thing: t.clone(), start, q, since: w.time, attached: false, lift: if t.item { 0.02 } else { 0.0 }, said: false, asked_at: None });
    if w.eating.as_ref().is_some_and(|e|e.receipt.is_some()) {
        eat_frame(w,pl);
        return;
    }
    log!("[VRReach] holding {} {} (from Rust)\n", t.edible.map(|e| e.how()).unwrap_or("?"), t.id);
    haptic(hand);
}
fn detach(e: &Handle) {
    // SAFETY: the plugin's own native.
    unsafe { crate::script_call::call_native::<bool>("VRDetachFromSlot", &[Value::Handle(e)]) };
}
fn let_food_go(w: &mut World, back: bool) {
    let Some(eat) = w.eating.take() else { return };
    if eat.attached {
        detach(&eat.thing.entity);
    }
    if back && alive(&eat.thing.entity) {
        place(&eat.thing.entity, eat.start, eat.q);
    }
    w.snubbed.insert(eat.thing.id, w.time + SNUB);
}
/// eatFrame: on the hand's slot once it is at the palm; at the mouth the game's take, a little later its eating.
fn eat_frame(w: &mut World, pl: &Handle) {
    let Some(eat) = w.eating.as_ref() else { return };
    let (hand, e) = (eat.hand, eat.thing.entity.clone());
    // A successful transaction can despawn the drop immediately. Check the
    // receipt before checking entity lifetime or the pickup grip's release.
    if let Some(r)=&eat.receipt {
        let age=w.time-eat.since;
        if r.owner!=pl.instance as usize || !(0.0..=1.5).contains(&age) {
            let_food_go(w,r.owner==pl.instance as usize);
            aim(w,None);
        } else if r.requested {
            if super::consume::finish_pull(pl,r.id,hand-1,r.before) {
                w.edible.remove(&eat.thing.id);
                let_food_go(w,true);
                aim(w,None);
            }
        } else if !alive(&e) || age>0.55 {
            let_food_go(w,true);
            aim(w,None);
        } else {
            let target=eat.thing.id;
            aim(w,where_of(&eat.thing));
            let (owner,hub)=offers();
            // Some freestanding drops only expose an interaction hub.
            // A hub without a positively identified target is not enough.
            if owner==Some(target) || (owner.is_none() && hub && looking(pl).is_some_and(|(_,id)|id==target)) {
                if let Some(r)=w.eating.as_mut().and_then(|a|a.receipt.as_mut()) {
                    r.requested=true;
                    use_(w);
                }
            }
        }
        return;
    }
    if !alive(&e) {
        w.eating = None;
        return;
    }
    let (grip, pos) = (w.hands[hand - 1].grip, w.hands[hand - 1].pos);
    let Some(pos) = pos.filter(|_| grip) else {
        let_food_go(w, true);
        return;
    };
    let time = w.time;
    let eat = w.eating.as_mut().expect("checked");
    if !eat.attached {
        place(&e, sub(pos, [0.0, 0.0, eat.lift]), eat.q);
        if time - eat.since > 0.03 {
            let slots = h(pl, "FindComponentByName", &[Value::U64(CName::hashed("ItemAttachmentSlots").0)]).unwrap_or_else(|_| Handle::null());
            // SAFETY: the plugin's own native.
            eat.attached = !slots.is_null() && unsafe { crate::script_call::call_native::<bool>("VRAttachToSlot", &[Value::Handle(&e), Value::Handle(&slots), Value::U64(CName::hashed(HAND_SLOTS[hand - 1]).0)]) } == Some(true);
            if !eat.said {
                eat.said = true;
                let from = placed_now(&eat.thing).map_or(-1.0, |(p, _)| len(sub(p, pos)));
                log!("[VRReach] food on the slot: {}, {from:.3} m from the palm (from Rust)\n", eat.attached);
            }
        }
    }
    let thing = eat.thing.clone();
    let at = where_of(&thing).unwrap_or(pos);
    aim(w, Some(at));
    let to_mouth = eyes().is_some_and(|y| len(sub(pos, [y[0], y[1], y[2] - MOUTH_BELOW])) <= MOUTH_NEAR);
    let eat = w.eating.as_mut().expect("checked");
    if !to_mouth {
        eat.asked_at = None;
        return;
    }
    let asked = *eat.asked_at.get_or_insert(time);
    let (owner, hub) = offers();
    if owner == Some(thing.id) || hub || time - asked > ASK_WAIT {
        if eat.attached {
            detach(&e);
        }
        let Some(edible) = thing.edible else { return };
        use_(w);
        w.swallow = Some(Swallow { item: edible.item, drink: edible.drink, till: time + EAT_WAIT });
        log!("[VRReach] {}: taken, the game offered {} (from Rust)\n", edible.how(), owner == Some(thing.id) || hub);
        haptic(hand);
        w.eating = None;
    }
}
/// swallowFrame: once the game has it in the inventory, eaten or drunk by its own action.
fn swallow_frame(w: &mut World, pl: &Handle) {
    let Some(sw) = w.swallow.as_ref() else { return };
    let ts = super::game_system("GetTransactionSystem");
    // SAFETY: the transaction system with the ItemID in place.
    let has = !ts.is_null() && unsafe { method::<bool>(ts.instance, "HasItem", &[Value::Handle(pl), Value::Ptr(sw.item.as_ptr().cast())]) }.unwrap_or(false);
    if has {
        let (item, drink) = (sw.item, sw.drink);
        w.swallow = None;
        let values = [Value::Handle(pl), Value::Ptr(item.as_ptr().cast()), Value::Bool(true)];
        let ok = crate::script_call::static_function_for("ItemActionsHelper", if drink { "DrinkItem" } else { "EatItem" }, &values)
            // SAFETY: the static with the player and the ItemID.
            .and_then(|f| unsafe { crate::script_call::invoke::<()>(core::ptr::null_mut(), f, &values) })
            .is_some();
        log!("[VRReach] {}: {} (from Rust)\n", if drink { "drink" } else { "eat" }, if ok { "done" } else { "failed" });
    } else if w.time > sw.till {
        log!("[VRReach] {}: the game did not take it (from Rust)\n", if sw.drink { "drink" } else { "eat" });
        w.swallow = None;
    }
}

// ---- holstered, a look opens no loot (ours: HUSH_* at the top)

/// The eyes: the game's camera, where its look-at ray starts, and the way it looks; None without one.
fn eyes_ray() -> Option<(V3, V3)> {
    let (o, f) = super::view::camera().ok().flatten()?;
    let d = v3_of(f);
    if o[0].is_nan() || d[0].is_nan() {
        return None;
    }
    let l = len(d);
    (l >= 1e-3).then(|| (o, mul(d, 1.0 / l)))
}
/// The look-at turned away from everything: straight up from the eyes.
fn look_away(w: &mut World) {
    match eyes_ray() {
        Some((o, _)) => {
            aim(w, Some(add(o, [0.0, 0.0, HUSH_UP])));
            w.look = Look::Away;
        }
        None => aim(w, None),
    }
}
/// Whether the eyes' ray passes within HUSH_NEAR of a thing: of a body's parts, of a container from its foot up its
/// height, of loot.
fn eyes_on(o: V3, d: V3, t: &Thing) -> bool {
    let near = |p: V3| {
        let v = sub(p, o);
        let on = dot(v, d);
        on > 0.05 && on < POINT_REACH + 2.0 && len(sub(v, mul(d, on))) <= HUSH_NEAR
    };
    if t.body {
        return body_points(t).into_iter().any(near);
    }
    let Some(p) = t.pos else { return false };
    near(p) || (t.container && (1..=4).any(|k| near(add(p, [0.0, 0.0, EXTENT_UP * f64::from(k) / 4.0]))))
}
fn hush_say(w: &mut World, t: &Thing, why: &str) {
    w.hushes += 1;
    if w.hushes > 12 {
        return;
    }
    let what = if t.body { "a body " } else if t.container { "a container " } else { "loot " };
    cvr_host::vlog!(
        "[VRReach] holstered, looking opens no loot: the look-at turned away from {what}{} ({why}){} (from Rust)\n",
        t.id,
        if w.hushes == 12 { "; no more of these lines" } else { "" }
    );
}
/// With no hand choosing, holstered: while the eyes rest on a container, a body or loot, the game's look-at is turned
/// away from it, so the game offers nothing there. `was`: what a hand chose until this frame. True while it is turned
/// away.
fn hush_frame(w: &mut World, was: Option<&Target>) -> bool {
    if !w.hush_on {
        w.hush = None;
        return false;
    }
    let Some((o, d)) = eyes_ray() else {
        w.hush = None;
        return false;
    };
    let mut hs = w.hush.take();
    // a hand has just let go of what the eyes are on: away at once, before a look opens it again
    if let Some(t) = was.map(|t| &t.thing).filter(|t| hs.is_none() && alive(&t.entity) && (t.container || t.body || t.item) && eyes_on(o, d, t)) {
        hush_say(w, t, "a hand let go of it with the eyes on it");
        hs = Some(Hush { thing: t.clone(), o, d });
    }
    // the eyes' own look-at, last frame, on one
    if let (true, Look::Eyes, false, Some(id)) = (hs.is_none(), w.look_was, w.looked.is_null(), w.looked_id) {
        let i = w.things.iter().position(|t| t.id == id);
        if let Some(kind) = hand_loot(&w.looked, i.map(|i| &w.things[i])) {
            let t = match i {
                Some(i) => w.things[i].clone(),
                None => {
                    let (body, container, item) = (kind == Lootable::Body, kind == Lootable::Container, kind == Lootable::Loot);
                    let mut t = Thing { body, container, item, ..Thing::found(id, w.looked.clone()) };
                    t.pos = where_of(&t);
                    t
                }
            };
            hush_say(w, &t, "the eyes are on it");
            hs = Some(Hush { thing: t, o, d });
        }
    }
    let Some(hs) = hs else { return false };
    // kept while the eyes stay on it; once they leave, the eyes' own look-at for a frame, and what it rests on decides
    // again
    let still = alive(&hs.thing.entity) && (eyes_on(o, d, &hs.thing) || (len(sub(o, hs.o)) <= HUSH_MOVE && dot(d, hs.d) >= HUSH_TURN.cos()));
    if !still {
        return false;
    }
    w.hush = Some(hs);
    aim(w, Some(add(o, [0.0, 0.0, HUSH_UP])));
    w.look = Look::Away;
    true
}

// ---- holstered, the loot list shows only what a hand chose (ours: the loot list's gate)

/// What the gate's hook reads, set by each tick's gate_frame: kept out of STATE, since the hook runs inside the game's
/// own UI updates and inside the signal below, and never takes STATE (nor holds this across a game call).
struct Gate {
    /// the hook is in, and not turned off by its failures
    on: bool,
    fails: u32,
    /// holstered and in play at the last tick, and when that tick was
    hush_on: bool,
    tick_at: Option<std::time::Instant>,
    /// any prompt shows (the probe asking, the look-at held for a test); and the owners one shows for (what a hand
    /// chose and the game offers it, for the palm's loot one beside it, a flight, a meal, what the probe just found)
    any: bool,
    allowed: Vec<u64>,
    /// the things round the player, and whether each is what a hand takes instead (loot, a container, a body)
    listed: Vec<(u64, bool)>,
    /// what the list was last given: its owner, and whether as no prompt (None: a failure)
    saw: Option<(Option<u64>, bool)>,
}
static GATE: Mutex<Gate> = Mutex::new(Gate { on: false, fails: 0, hush_on: false, tick_at: None, any: false, allowed: Vec::new(), listed: Vec::new(), saw: None });
static GATE_TRIED: AtomicBool = AtomicBool::new(false);
/// HUSH_SWITCH is there: a look loots as the game lets it
static HUSH_OFF: AtomicBool = AtomicBool::new(false);
/// The list's prompt to be given again, once STATE is let go.
static GATE_SIGNAL: AtomicBool = AtomicBool::new(false);
fn gate() -> std::sync::MutexGuard<'static, Gate> {
    GATE.lock().unwrap_or_else(|p| p.into_inner())
}
/// Once: the switch file read at the first tick; without it, the gate hooked at the first tick the port's hooks may go
/// in (after NightCoop's wraps). With it, nothing is hooked.
fn gate_install() {
    static READ: std::sync::Once = std::sync::Once::new();
    READ.call_once(|| {
        let switch = cvr_host::paths::file(cvr_host::paths::Folder::Lua, HUSH_SWITCH);
        if std::fs::File::open(&switch).is_ok() {
            HUSH_OFF.store(true, Ordering::Relaxed);
            log!("[VRReach] holstered, looking loots as the game lets it: {} is there (from Rust)\n", switch.display());
        }
    });
    if HUSH_OFF.load(Ordering::Relaxed) || GATE_TRIED.load(Ordering::Relaxed) || !super::coop_gate::hooks_may_install() {
        return;
    }
    GATE_TRIED.store(true, Ordering::Relaxed);
    let ok = crate::script_hooks::install("LootingGameController", "OnUpdateData", crate::script_hooks::Kind::Override, gate_hook);
    gate().on = ok;
    log!(
        "[VRReach] holstered, the loot list shows only what a hand chose: {} (no {}) (from Rust)\n",
        if ok { "gated" } else { "not gated: LootingGameController.OnUpdateData not hooked" },
        cvr_host::paths::file(cvr_host::paths::Folder::Lua, HUSH_SWITCH).display()
    );
}
/// LootingGameController.OnUpdateData: a prompt the gate holds back is given to the list as no prompt.
fn gate_hook(call: &mut crate::script_hooks::Call) {
    if let Err(e) = gate_value(call) {
        let (fails, off) = {
            let mut g = gate();
            g.saw = None;
            g.fails += 1;
            let off = g.fails >= 20 && g.on;
            if off {
                g.on = false;
            }
            (g.fails, off)
        };
        if fails == 1 {
            log!("[VRReach] the loot list's gate: {e} (from Rust)\n");
        }
        if off {
            log!("[VRReach] the loot list's gate is off for this session: it failed 20 times (from Rust)\n");
        }
    }
}
/// The list's data as the gate passes it on (gateValue): Ok(false) as it is (the original runs after the hook); Ok(true)
/// answered -- the original run with the same prompt not active, and the caller's value put back after it.
fn gate_value(call: &mut crate::script_hooks::Call) -> R<bool> {
    let (p, ty) = call.arg(0).ok_or("no value")?;
    if ty.name().text() != "Variant" {
        return Err(format!("its value is {}, not a Variant", ty.name().text()));
    }
    // SAFETY: a Variant: its type word (the inline flag in the low bit), then the value inline or behind a pointer.
    let (inner, data) = unsafe {
        let word = *(p as *const usize);
        let data = if word & 1 != 0 { (p as *mut u8).add(8) as *mut c_void } else { *((p as *const u8).add(8) as *const *mut c_void) };
        (((word & !1) as *const IType).as_ref(), data)
    };
    let Some(inner) = inner.filter(|t| t.kind() == RttiKind::Class as u8 && !data.is_null()) else {
        gate().saw = Some((None, false));
        return Ok(false);
    };
    // SAFETY: a struct type is its Class; the LootData value's fields.
    let class = unsafe { &*(inner as *const IType as *const Class) };
    let (active, owner) = unsafe { (*(field_in(data, class, "isActive")?.0 as *const bool), *(field_in(data, class, "ownerId")?.0 as *const u64)) };
    if !active {
        gate().saw = Some((None, false));
        return Ok(false);
    }
    let (gated, allowed, listed) = {
        let g = gate();
        let gated = g.on && g.hush_on && g.tick_at.is_some_and(|t| t.elapsed().as_secs_f64() < 0.5);
        (gated, g.any || g.allowed.contains(&owner), g.listed.iter().find(|(id, _)| *id == owner).map(|(_, yes)| *yes))
    };
    let quiet = gated && !allowed && listed.unwrap_or_else(|| owner_hand_loot(&[], owner));
    gate().saw = Some((Some(owner), false));
    if !quiet {
        return Ok(false);
    }
    let mut copy = crate::script_call::Owned::of_type(inner).ok_or("no copy of the loot data")?;
    let mut was = crate::script_call::Owned::of_type(ty).ok_or("no copy of the value")?;
    // SAFETY: the copies made by their own types; the copy's isActive by RTTI.
    unsafe {
        inner.assign(copy.as_mut_ptr().cast(), data);
        *(field_in(copy.as_mut_ptr().cast(), class, "isActive")?.0 as *mut bool) = false;
        ty.assign(was.as_mut_ptr().cast(), p);
    }
    // ToVariant: the type, then the value behind a pointer; the call's argument is assigned from it (these bytes are
    // never destroyed as a Variant), the original runs with it, and the caller's own value goes back
    let quiet_value: [usize; 3] = [inner as *const IType as usize, copy.as_ptr() as usize, 0];
    call.set_arg_from(0, quiet_value.as_ptr().cast());
    if let Some(saw) = gate().saw.as_mut() {
        saw.1 = true;
    }
    call.original();
    call.set_arg_from(0, was.as_ptr().cast());
    Ok(true)
}
/// Whether a prompt's owner is what a hand could take instead (ownerHandLoot): listed loot, a container or a body,
/// listed or not, loot just dropped.
fn owner_hand_loot(listed: &[(u64, bool)], owner: u64) -> bool {
    match listed.iter().find(|(id, _)| *id == owner) {
        Some(&(_, yes)) => yes,
        None => find_entity(owner).is_ok_and(|e| hand_loot(&e, None).is_some()),
    }
}
/// Each tick (gateFrame): what the hook reads, set; and the prompt the list was given before the choice changed asked
/// to be given again (the board signalled after the tick): shown now a hand has chosen it, hidden now none has. At most
/// ten times a second.
fn gate_frame(w: &mut World) {
    if !gate().on {
        return;
    }
    let time = w.time;
    let mut allowed: Vec<u64> = Vec::new();
    if let Some(t) = w.target.as_ref() {
        allowed.push(t.thing.id);
        allowed.extend(t.offered.as_ref().map(|o| o.id));
        if let Some(p) = t.thing.pos.filter(|_| t.how != Kind::Point) {
            allowed.extend(w.things.iter().filter(|o| o.pos.is_some_and(|q| len(sub(q, p)) <= BESIDE)).map(|o| o.id));
        }
    }
    allowed.extend(w.flight.as_ref().map(|f| f.thing.id));
    allowed.extend(w.eating.as_ref().map(|e| e.thing.id));
    allowed.extend(w.adopted.values().filter(|a| a.adopted.is_some_and(|(at, _)| time - at < 1.0)).map(|a| a.id));
    let any = w.probe.is_some() || w.held.is_some();
    let listed: Vec<(u64, bool)> = w.things.iter().map(|t| (t.id, t.item || t.container || t.body)).collect();
    // the prompt now, read only when it can matter: holstered, or given as no prompt last
    let saw = gate().saw;
    let need = w.hush_on || saw.is_some_and(|(_, quiet)| quiet);
    let owner = if need { offers().0 } else { None };
    let quiet = owner.is_some_and(|o| w.hush_on && !any && !allowed.contains(&o) && owner_hand_loot(&listed, o));
    {
        let mut g = gate();
        g.hush_on = w.hush_on;
        g.tick_at = Some(std::time::Instant::now());
        g.any = any;
        g.allowed = allowed;
        g.listed = listed;
    }
    let stale = need
        && match saw {
            None => quiet,
            Some((o, q)) => o == owner && q != quiet,
        };
    if stale && time - w.gate_at >= 0.1 {
        w.gate_at = time;
        GATE_SIGNAL.store(true, Ordering::Relaxed);
    }
}
/// UIInteractions.LootData signalled: its listeners (the loot list's OnUpdateData, the gate's hook on it) run at once,
/// so this runs only after the tick has let STATE go.
fn signal_loot() {
    let ok = (|| -> R<()> {
        let defs = super::boards::defs()?;
        let d = super::boards::definition(&defs, "UIInteractions")?;
        let board = super::boards::system_board(d)?;
        if board.is_null() {
            return Err("no board".into());
        }
        m::<()>(&board, "SignalVariant", &[Value::Ptr(super::boards::field(d, "LootData")?)])
    })();
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Ordering::Relaxed) {
        log!("[VRReach] the loot list's prompt given again (SignalVariant): {} (from Rust)\n", ok.err().unwrap_or_else(|| "signalled".into()));
    }
}

// ---- pointed at, for the log (ours: pointSay)

/// What is on a container or a body (r29): how many things (-1: not known), how many of them ammo, and whether the game
/// calls a body looted (None: not a body, or not known).
fn contents(e: &Handle) -> (i32, i32, Option<bool>) {
    let (mut n, mut ammo) = (-1, 0);
    let ts = super::game_system("GetTransactionSystem");
    if let Some((Some(ok), items)) = super::lobby_rtti::call_outs(&ts, "GetItemList", &[super::lobby_rtti::A::H(e)], 1) {
        if let (true, Some(items)) = (super::lobby_rtti::Val::of(&ok).bool(), items.first().map(super::lobby_rtti::Val::of)) {
            n = 0;
            let con_ammo = crate::script_call::enum_value("gamedataItemType", "Con_Ammo");
            for i in 0..items.len() {
                n += 1;
                let item = items.at(i).map_or_else(Handle::null, |v| v.handle());
                let ty = super::lobby_rtti::call(&item, "GetItemType", &[]).and_then(|o| super::lobby_rtti::Val::of(&o).num());
                if ty.zip(con_ammo).is_some_and(|(t, c)| t as i64 == c) {
                    ammo += 1;
                }
            }
        }
    }
    let looted = if is_a(e, "gamePuppet") { m::<bool>(e, "IsLooted", &[]).ok() } else { None };
    (n, ammo, looted)
}
fn kind_of(w: &World, id: u64) -> &'static str {
    match w.things.iter().find(|t| t.id == id) {
        None => "",
        Some(t) if t.body => "a body ",
        Some(t) if t.container => "a container ",
        Some(_) => "loot ",
    }
}
fn via_name(via: Option<Via>) -> &'static str {
    match via {
        Some(Via::Origin) => "origin",
        Some(Via::Extent) => "extent",
        Some(Via::Look) => "look",
        Some(Via::Body) => "body",
        Some(Via::Wide) => "wide",
        None => "nil",
    }
}
/// One line for a thing pointed at: offered (and after how long), or given up -- or, the laser on it, not given up
/// (`waiting`): where the game's prompt was meanwhile, how many of its points were tried, and why it may be (r29): how
/// far it is from where the player stands and from the eyes, what is on it, and what the game's look-at was on.
fn point_say(w: &mut World, t: &Target, offered: bool, waiting: bool) {
    w.point_says += 1;
    if w.point_says > 150 {
        return;
    }
    let th = &t.thing;
    let from = t.at.zip(w.hands[t.hand - 1].ray).map_or(-1.0, |(at, (o, _))| len(sub(at, o)));
    let head = format!(
        "[VRReach] pointed at {} {} ({} hand) from {from:.2} m ({})",
        if th.body { "a body" } else { "a container" },
        th.id,
        if t.hand == 1 { "left" } else { "right" },
        via_name(t.via)
    );
    if offered {
        cvr_host::vlog!(
            "{head}, the game offers it{} after {:.2} s{} (from Rust)\n",
            t.nudge.map(|n| format!(" at its point {}", n.k)).unwrap_or_default(),
            w.time - t.first,
            if t.waits > 0 { ", the laser waiting for it" } else { "" }
        );
    } else {
        let prompt = t.prompt.map_or_else(|| "no loot prompt up".to_string(), |p| format!("its prompt on {}{p}", kind_of(w, p)));
        let by_surface = matches!(t.via, Some(Via::Extent | Via::Look));
        let mut why = String::new();
        if let Some(at) = t.at.or(th.pos) {
            let pp = m::<[f32; 4]>(&player(), "GetWorldPosition", &[]).map_or(-1.0, |p| len(sub(at, v3_of(p))));
            let eo = eyes_ray().map_or(-1.0, |(o, _)| len(sub(at, o)));
            why = format!("; {pp:.2} m from where the player stands, {eo:.2} m from the eyes");
        }
        let (n, ammo, looted) = contents(&th.entity);
        if n < 0 {
            why += "; what is on it not known";
        } else {
            why += &format!("; {n} things on it{}", if n > 0 && ammo == n { ", all ammo" } else { "" });
        }
        why += match looted {
            None => "",
            Some(true) => ", looted",
            Some(false) => ", not looted",
        };
        why += &match t.looked {
            None => "; the look-at on nothing".to_string(),
            Some(l) if l == th.id => "; the look-at on it".to_string(),
            Some(l) => format!("; the look-at on {}{l}", kind_of(w, l)),
        };
        log!(
            "{head}: the game offered nothing for it in {:.2} s ({prompt}; nudged {} times){why}{} (from Rust)\n",
            if by_surface { CONFIRM_WITHIN } else { POINT_CONFIRM },
            t.nudge.map_or(0, |n| n.k),
            if waiting { "; the laser stays on it, yellow, its look-at going on over its points" } else { "" }
        );
    }
    if w.point_says == 150 {
        log!("[VRReach] (no more lines on pointing this session) (from Rust)\n");
    }
}
/// Pointed at and not offered (yet): from POINT_NUDGE on its look-at lets go a moment and comes back onto another of its
/// points, every NUDGE_EVERY s (found by the surface the ray meets, the game's word on that point is the answer, in
/// CONFIRM_WITHIN s). With the laser on it, it is never given up for the game's silence (r29); otherwise one the game
/// will not loot rests while a ray stays on it, and what the probe took into the list leaves it.
fn point_unoffered(w: &mut World, hand: usize, owner: Option<u64>, holstered: bool) {
    let time = w.time;
    let (trigger, hit) = (w.hands[hand - 1].trigger, w.hands[hand - 1].hit);
    let Some(t) = w.target.as_mut() else { return };
    let since = t.since.max(if t.held { t.offered_at.unwrap_or(-9.0) } else { -9.0 });
    let by_surface = matches!(t.via, Some(Via::Extent | Via::Look));
    if owner.is_some() {
        t.prompt = owner;
    }
    if (!by_surface || t.waits > 0) && time - since > POINT_NUDGE && t.nudge.is_none_or(|n| time >= n.next) {
        t.nudge = Some(Nudge { k: t.nudge.map_or(0, |n| n.k) + 1, gap_till: Some(time + NUDGE_GAP), next: time + NUDGE_GAP + NUDGE_EVERY });
    }
    let within = if by_surface { CONFIRM_WITHIN } else { POINT_CONFIRM };
    if time - since > within && holstered && trigger {
        t.waits += 1;
        t.since = time;
        if t.waits == 1 {
            let t = w.target.take().expect("set above");
            point_say(w, &t, false, true);
            w.target = Some(t);
        }
    } else if time - since > within {
        let (id, adopted) = (t.thing.id, t.thing.adopted.is_some());
        w.point_rest.insert(id, (time + if by_surface { SURFACE_REST } else { POINT_REST }, !by_surface));
        if by_surface && adopted {
            w.adopted.remove(&id);
            if let Some(x) = w.things.iter_mut().find(|x| x.id == id) {
                x.adopted = None;
            }
            refuse(w, hit);
        }
        let t = w.target.take().expect("set above");
        point_say(w, &t, false, false);
    }
}

// ---- the outline
fn outline(w: &mut World, t: &Thing, index: i32) {
    let on = |e: &Handle| -> bool {
        let ev = super::lobby_ink::new("entRenderHighlightEvent");
        if ev.is_null() {
            return false;
        }
        super::menu_rt::hset(&ev, "fillIndex", 0.0);
        super::menu_rt::hset(&ev, "outlineIndex", f64::from(index));
        super::menu_rt::hset(&ev, "seeThroughWalls", 0.0);
        super::menu_rt::hset(&ev, "opacity", 1.0);
        super::lobby_rtti::call(e, "QueueEvent", &[super::lobby_rtti::A::H(&ev)]).is_some()
    };
    let mut ok = on(&t.entity);
    // a drop is the thing it holds: that is what is drawn
    if is_a(&t.entity, "gameItemDropObject") {
        if let Ok(io) = h(&t.entity, "GetItemObject", &[]) {
            if !io.is_null() {
                ok &= on(&io);
            }
        }
    }
    // (ours: asked again and again now, so its failures are said five times at most)
    w.outline_fails += u32::from(!ok);
    if (!ok && w.outline_fails <= 5) || !w.said_outline {
        w.said_outline = true;
        log!("[VRReach] outline {index} on {}: {} (from Rust)\n", t.id, if ok { "asked" } else { "failed" });
    }
}
/// What is outlined follows what is chosen: the renderer asked only when that changes.
fn outline_frame(w: &mut World) {
    let mut want = if let Some(f) = w.flight.as_ref() {
        Some((f.thing.clone(), OUTLINE_LOCK))
    } else {
        w.target.as_ref().and_then(|t| t.offered.clone().map(|o| (o, if t.locked { OUTLINE_LOCK } else { OUTLINE_AIM })))
    };
    // ours (r28): a choice gone for less than OUTLINE_GRACE s keeps it
    if let Some((lit, index)) = w.lit.as_ref() {
        if want.as_ref().is_some_and(|(t, i)| t.id == lit.id && i == index) {
            w.lit_at[2] = w.time;
        } else if want.is_none() && w.time - w.lit_at[2] < OUTLINE_GRACE && alive(&lit.entity) {
            want = Some((lit.clone(), *index));
        }
    }
    if let Some((lit, index)) = w.lit.clone() {
        if want.as_ref().is_none_or(|(t, i)| t.id != lit.id || *i != index) {
            if alive(&lit.entity) {
                outline(w, &lit, 0);
            }
            w.lit = None;
        }
    }
    // ours (r28): asked again every frame for OUTLINE_SETTLE s after it goes on, then every OUTLINE_RENEW s -- the game's
    // HUD repaints what its loot prompt is on as that prompt moves, and the repaint took it off
    let Some((t, index)) = want.filter(|(t, _)| alive(&t.entity)) else { return };
    if w.lit.is_none() {
        outline(w, &t, index);
        w.lit = Some((t, index));
        w.lit_at = [w.time; 3];
    } else if w.time - w.lit_at[0] < OUTLINE_SETTLE || w.time - w.lit_at[1] >= OUTLINE_RENEW {
        outline(w, &t, index);
        w.lit_at[1] = w.time;
    }
}

// ---- the trigger's laser (ours: TRIG_*, LASER_* at the top)

/// Each holstered hand whose trigger is held: its pointer ray as a world line, from the controller to where it ends,
/// and a small cross there. The plugin draws the lines it was given at the last flush for 250 ms; with the collision
/// view on, that view's own flush carries these too, so this flushes only while the view is off -- and once more when
/// the laser goes, so it does not linger.
fn laser_frame(w: &mut World) {
    let mut drew = false;
    if w.laser_at == Some(w.time) {
        for hand in 1..=2 {
            let hd = &w.hands[hand - 1];
            let Some((o, d)) = hd.ray.filter(|_| hd.trigger && !hd.busy) else { continue };
            let e = hd.laser_end.unwrap_or_else(|| add(o, mul(d, POINT_REACH)));
            // green: offered; yellow: on a container or a body the game has not offered yet (r29); red: on nothing
            let c = match w.target.as_ref().filter(|t| t.hand == hand && t.how == Kind::Point) {
                Some(t) if t.confirmed => LASER_GREEN,
                Some(_) => LASER_WAIT,
                None => LASER_RED,
            };
            let (a, b) = (super::view::v4(o, 1.0), super::view::v4(e, 1.0));
            // SAFETY: the plugin's own natives; the points' storage outlives the calls.
            unsafe {
                crate::script_call::call_native::<bool>("VRDebugLine", &[Value::Ptr(a.as_ptr().cast()), Value::Ptr(b.as_ptr().cast()), Value::Int32(c)]);
                crate::script_call::call_native::<bool>("VRDebugPoint", &[Value::Ptr(b.as_ptr().cast()), Value::Float(LASER_DOT), Value::Int32(c)]);
            }
            drew = true;
        }
    }
    if drew || w.laser_drew {
        // SAFETY: as above.
        unsafe {
            if crate::script_call::call_native::<bool>("VRDebugOn", &[]) != Some(true) {
                crate::script_call::call_native::<bool>("VRDebugFlush", &[]);
            }
        }
    }
    if drew != w.laser_drew {
        w.lasers += u32::from(drew);
        if w.lasers <= 20 {
            if drew {
                cvr_host::vlog!("[VRReach] the trigger's laser on ({}) (from Rust)\n", w.lasers);
            } else {
                cvr_host::vlog!("[VRReach] the trigger's laser off (from Rust)\n");
            }
        }
    }
    w.laser_drew = drew;
}

fn world_update(w: &mut World, dt: f64, marks: &mut [Option<Mark>; 2]) {
    w.time += dt;
    // ours: whose look the look-at object is this frame (the eyes', a hand's, or none: turned away)
    w.look_was = w.look;
    w.hush_on = false;
    if let Some((point, till)) = w.held {
        if w.time < till {
            aim(w, Some(point));
            return;
        }
        w.held = None;
    }
    let pl = player();
    if !pl.is_null() {
        draw_taken(w, &pl);
        if w.swallow.is_some() {
            swallow_frame(w, &pl);
        }
    }
    if pl.is_null() || blocked_now(&pl).unwrap_or(false) {
        if w.eating.as_ref().is_some_and(|e|e.receipt.is_some()) {let_food_go(w,!pl.is_null());}
        aim(w, None);
        w.target = None;
        w.hush = None;
        return;
    }
    if w.time - w.list_at >= LIST_EVERY {
        refresh(w, &pl);
        w.list_at = w.time;
        if !w.reported && !w.things.is_empty() {
            w.reported = true;
            cvr_host::vlog!("[mechanics] reach: things round the player from Rust ({} of them)\n", w.things.len());
        }
    }
    for i in 0..w.things.len() {
        let p = where_of(&w.things[i]);
        w.things[i].pos = p;
    }
    if hands(w, &pl, dt).is_err() {
        return;
    }
    // ours: holstered (nothing in the weapon hand), what the game's look-at is on now (the eyes', or where this turned
    // it last frame), the surface each controller's ray rests on (pointer_hit), and for how long it has rested there
    let holstered = !w.hands[weapon_hand() - 1].busy;
    // SHD-03 (our r49, world.lua frame): the weapon hand a data shard is in (and nothing else) is not a gun drawn: the
    // loot stays the other hand's to choose
    let holstered = holstered || super::data_shard::only_in(weapon_hand());
    w.hush_on = holstered && !HUSH_OFF.load(Ordering::Relaxed);
    (w.looked, w.looked_id) = match looking(&pl).filter(|_| holstered) {
        Some((o, id)) => (o, Some(id)),
        None => (Handle::null(), None),
    };
    let time = w.time;
    if let Some(t) = w.looked_id.and_then(|id| w.things.iter_mut().find(|t| t.id == id)) {
        t.look_seen = time;
    }
    if !holstered {
        w.hush = None;
    } else {
        for t in w.things.iter_mut().filter(|t| t.body) {
            t.points = body_points(t);
        }
    }
    for hd in w.hands.iter_mut() {
        let was = hd.hit;
        let cast = holstered && !hd.busy && hd.ray.is_some_and(|(_, d)| d[2] >= -POINT_DOWN);
        let found = hd.ray.filter(|_| cast).and_then(|(o, d)| pointer_hit(o, d, POINT_REACH + 0.2));
        (hd.hit, hd.hit_group) = (found.map(|f| f.0), found.map(|f| f.2));
        match (hd.hit, was) {
            (Some(hit), Some(was)) if len(sub(hit, hd.still.unwrap_or(was))) < PROBE_STILL => {
                hd.steady_for += dt;
                hd.still = hd.still.or(Some(was));
            }
            _ => {
                hd.steady_for = 0.0;
                hd.still = None;
            }
        }
        // where the trigger's laser ends: that surface, or for a ray pointing down at the floor the floor (drawn only,
        // chooses nothing; a ray already cast is not cast again)
        hd.laser_end = hd.hit;
        if holstered && hd.trigger && !hd.busy && hd.hit.is_none() && !cast {
            hd.laser_end = hd.ray.and_then(|(o, d)| pointer_hit(o, d, POINT_REACH + 0.2)).map(|f| f.0);
        }
    }
    w.laser_at = holstered.then_some(w.time);
    if !holstered {
        w.probe = None;
    }
    if w.eating.is_some() {
        eat_frame(w, &pl);
        return;
    }
    if w.flight.is_some() {
        fly(w, &pl, marks);
        return;
    }
    // A hold keeps its hand and its thing while the grip is closed; otherwise each free hand chooses.
    let mut chosen: Option<(usize, Thing, Kind)> = None;
    // ours: where a controller's ray points at what it chose, and by what it found it
    let (mut point_at, mut point_via): (Option<V3>, Option<Via>) = (None, None);
    let held = w.target.as_ref().filter(|t| t.locked && w.hands[t.hand - 1].grip && !w.hands[t.hand - 1].busy);
    if let Some(t) = held {
        // The held thing as the list has it this frame (the mod held the list's own table, its position updated every
        // frame), else as it was last seen.
        let mut thing = w.things.iter().find(|x| x.id == t.thing.id).cloned().unwrap_or_else(|| t.thing.clone());
        if thing.pos.is_none() {
            thing.pos = where_of(&thing);
        }
        chosen = Some((t.hand, thing, Kind::Lock));
    } else {
        let mut score: Option<f64> = None;
        // ours (r28): holstered, a held trigger (the laser) makes its hand the one that points, before anything a palm is
        // near; between two hands each on a thing, the one on what the eyes are nearer to (GAZE_PICK a radian off them),
        // and the one choosing already by a little
        let laser = holstered && w.hands.iter().any(|hd| hd.trigger && !hd.busy && hd.ray.is_some());
        let eyes = if holstered { eyes_ray() } else { None };
        for hand in 1..=2 {
            let hd = &w.hands[hand - 1];
            if !(hd.grip && hd.grip_prev) && !super::door_panel::owns_hand(hand - 1) {
                if let Some((i, kind, by)) = choose(w, hd) {
                    let sc = if kind == Kind::Near { 0.0 } else { 10.0 } + by;
                    if score.is_none_or(|s| sc < s) {
                        chosen = Some((hand, w.things[i].clone(), kind));
                        score = Some(sc);
                        point_at = None;
                    }
                }
            }
            if holstered && (w.hands[hand - 1].trigger || !laser) {
                let keep = w.target.as_ref().filter(|t| t.how == Kind::Point && t.hand == hand).map(|t| (t.thing.id, t.via));
                if let Some((i, by, p, found)) = choose_pointed(w, hand, keep) {
                    let mut sc = if laser { -1.0 } else { 5.0 } + by;
                    if keep.is_some_and(|(id, _)| id == w.things[i].id) {
                        sc -= 0.01;
                    }
                    if let Some((eo, ed)) = eyes {
                        let v = sub(p, eo);
                        let l = len(v);
                        if l > 1e-3 {
                            sc += GAZE_PICK * (dot(v, ed) / l).clamp(-1.0, 1.0).acos();
                        }
                    }
                    if score.is_none_or(|s| sc < s) {
                        chosen = Some((hand, w.things[i].clone(), Kind::Point));
                        score = Some(sc);
                        (point_at, point_via) = (Some(p), Some(found));
                    }
                }
            }
        }
        // ours (r27): THE TRIGGER HOLDS IT -- what the laser chose, offered by the game, stays chosen while that hand's
        // trigger is held, wherever the hand goes, until that laser chooses another container or body (a held one is
        // let go once the game has offered nothing for it for CONFIRM_WITHIN: its prompt may miss a frame)
        if let Some(t) = w.target.as_mut() {
            let th = &w.hands[t.hand - 1];
            if t.held && !th.trigger {
                t.held = false;
            }
            let lately = t.confirmed || (t.held && time - t.offered_at.unwrap_or(-9.0) < CONFIRM_WITHIN);
            let here = chosen.as_ref().is_some_and(|(h, _, k)| *k == Kind::Point && *h == t.hand);
            if lately && t.how == Kind::Point && t.at.is_some() && holstered && !here && th.trigger && !th.busy && alive(&t.thing.entity) {
                // the held thing as the list has it this frame, else as it was last seen
                let thing = match w.things.iter().find(|x| x.id == t.thing.id) {
                    Some(x) => x.clone(),
                    None => Thing { points: if t.thing.body { body_points(&t.thing) } else { Vec::new() }, ..t.thing.clone() },
                };
                chosen = Some((t.hand, thing, Kind::Point));
                (point_at, point_via) = (t.at, t.via);
                if !t.held {
                    t.held = true;
                    log!("[VRReach] the trigger holds {}{} open (from Rust)\n", if t.thing.body { "a body " } else { "a container " }, t.thing.id);
                }
            }
        }
    }
    let Some((hand, thing, how)) = chosen else {
        // ours, holstered: the probe asks the game what a resting ray is on; and a look opens no loot (HUSH_*), the
        // look-at turned away while the eyes rest on a container, a body or loot
        let was = w.target.take();
        if holstered && (probe(w) || hush_frame(w, was.as_ref())) {
            return;
        }
        aim(w, None);
        return;
    };
    w.probe = None;
    w.hush = None;
    // a distant hover must not lock the very grip edge that takes a prop at the palm (Reach may run before the hands)
    // (ours: pointed at holstered, that grip edge loots what the controller points at)
    let hd = &w.hands[hand - 1];
    if how != Kind::Near && how != Kind::Point && hd.grip && !hd.grip_prev && super::hand_collision::can_grab_near(hand - 1) {
        w.target = None;
        aim(w, None);
        return;
    }
    if w.target.as_ref().is_none_or(|t| t.thing.id != thing.id || t.hand != hand) {
        w.target = Some(Target {
            hand,
            thing: thing.clone(),
            since: w.time,
            confirmed: false,
            locked: false,
            snatch: 0.0,
            how,
            offered: None,
            said: false,
            first: w.time,
            via: None,
            at: None,
            nudge: None,
            waits: 0,
            held: false,
            offered_at: None,
            prompt: None,
            looked: None,
        });
    } else if let Some(t) = w.target.as_mut() {
        t.thing = thing.clone();
        t.how = how;
    }
    if let Some(t) = w.target.as_mut() {
        t.via = point_via.filter(|_| how == Kind::Point);
    }
    if let (Some(e), Some(t)) = (thing.edible, w.target.as_mut()) {
        if how == Kind::Aim && !t.said {
            t.said = true;
            cvr_host::vlog!("[VRReach] pointed at {} {} (from Rust)\n", e.how(), thing.id);
        }
    }
    // ours (r28): pointed at and not offered yet, the look-at lets go a moment (NUDGE_GAP), then goes onto the next of its
    // points (POINT_NUDGE); the point the game offered it at is kept while it does
    let mut at = point_at.or(thing.pos);
    let mut gap = false;
    if let Some((t, n)) = w.target.as_ref().filter(|_| how == Kind::Point).and_then(|t| t.nudge.map(|n| (t, n))) {
        if n.gap_till.is_some_and(|till| w.time < till) {
            gap = true;
        } else {
            let pts = points_of(&thing, &w.hands[hand - 1], if t.waits > 0 { Some(Via::Wide) } else { t.via });
            if !pts.is_empty() {
                at = Some(pts[(n.k as usize - 1) % pts.len()]);
            }
        }
    }
    if let Some(t) = w.target.as_mut() {
        t.at = at;
    }
    if gap {
        look_away(w);
    } else {
        aim(w, at);
    }
    // The game's word on it, a frame after the ray is on it.
    let (owner, hub) = offers();
    let targeting_held = super::game_system("GetTargetingSystem");
    let targeting = targeting_held.instance;
    let looked = if targeting.is_null() {
        None
    } else {
        // SAFETY: the targeting system with the player held.
        unsafe { call_handle(targeting, "GetLookAtObject", &[Value::Handle(&pl), Value::Bool(false), Value::Bool(false)]) }
            .filter(|o| !o.is_null())
            .and_then(|o| entity_id(&o).ok())
    };
    // What the grip would take: this thing, or the one beside it the game keeps its loot prompt on.
    // (Ours: pointed at, never one beside it -- the list shown would be the other's, and the outline on it, r28.)
    let offered = if thing.edible.is_some() || owner == Some(thing.id) || (hub && looked == Some(thing.id)) {
        Some(thing.clone())
    } else if let Some(owner) = owner.filter(|_| how != Kind::Point) {
        w.things.iter().find(|t| t.id == owner).filter(|o| o.pos.zip(thing.pos).is_some_and(|(a, b)| len(sub(a, b)) <= BESIDE)).cloned()
    } else {
        None
    };
    // food and far loot: the game's word waits for the take
    let offered = offered.or_else(|| (thing.far && how != Kind::Near).then(|| thing.clone()));
    let t = w.target.as_mut().expect("set above");
    t.offered = offered.clone();
    t.confirmed = offered.is_some();
    // ours: what the look-at was on, and when the game last offered it (the nudge's gap over)
    t.looked = looked;
    if t.confirmed {
        t.offered_at = Some(w.time);
        if let Some(n) = t.nudge.as_mut() {
            n.gap_till = None;
        }
    }
    let Some(offered) = offered else {
        if how == Kind::Point {
            point_unoffered(w, hand, owner, holstered);
            return;
        }
        if w.time - t.since > CONFIRM_WITHIN {
            w.snubbed.insert(thing.id, w.time + SNUB);
            w.target = None;
        }
        return;
    };
    let hd_grip = w.hands[hand - 1].grip;
    let hd_prev = w.hands[hand - 1].grip_prev;
    if how == Kind::Point {
        // ours: pointed at holstered, the game's own button loots it, and so does the grip closing
        let t = w.target.as_mut().expect("set above");
        if !std::mem::replace(&mut t.said, true) {
            let t = w.target.take().expect("set above");
            point_say(w, &t, true, false);
            w.target = Some(t);
        }
        if hd_grip && !hd_prev {
            take(w, hand, &offered);
        }
    } else if how == Kind::Near {
        // In reach: the grip closing on it takes it.
        if hd_grip && !hd_prev {
            if offered.edible.is_some() {
                hold_food(w, &pl, hand, &offered, None);
                w.target = None;
                return;
            }
            take(w, hand, &offered);
        }
    } else {
        // Pointed at: the grip closing on it holds it from afar; held, the palm snatched away pulls loot to the hand and
        // uses a container or a device where it stands.
        let t = w.target.as_mut().expect("set above");
        if hd_grip && !hd_prev {
            t.locked = true;
        }
        if !hd_grip {
            t.locked = false;
        }
        let (pos, vel) = (w.hands[hand - 1].pos, w.hands[hand - 1].vel);
        if let (true, Some(vel), Some(pos), Some(op)) = (t.locked, vel, pos, offered.pos) {
            let away = sub(pos, op);
            let l = len(away);
            let speed = if l > 1e-3 { dot(vel, mul(away, 1.0 / l)) } else { 0.0 };
            t.snatch = t.snatch.max(speed);
            if speed >= FLICK {
                t.locked = false;
                w.target = None;
                if let Some(e) = offered.edible {
                    log!("[VRReach] pulled {} {} (from Rust)\n", e.how(), offered.id);
                }
                if !(offered.item && pull(w, hand, &offered)) && !offered.edible.is_some_and(|e|vr_food(e.item)) {
                    take(w, hand, &offered);
                }
                return;
            }
        }
    }
    let locked = w.target.as_ref().is_some_and(|t| t.locked);
    let kind = if how == Kind::Near { Kind::Near } else if locked { Kind::Lock } else { Kind::Aim };
    // (ours: the ring on the point it is pointed at)
    if let Some(pos) = if offered.id == thing.id { at.or(offered.pos) } else { offered.pos } {
        marks[hand - 1] = Some(Mark {
            pos,
            radius: Some(if offered.item { 0.05 } else { 0.07 }),
            kind,
            ready: true,
            from: w.hands[hand - 1].pos,
            lift: Some(if offered.item { 0.06 } else { 0.04 }),
        });
    }
}

/// The mod's onUpdate: the world's choice (marking its hands), then the markers.
pub(in crate::mechanics) fn tick(dt: f32) {
    let dt = f64::from(dt);
    gate_install();
    with(|s| {
        let mut marks = [None, None];
        world_update(&mut s.world, dt, &mut marks);
        outline_frame(&mut s.world);
        laser_frame(&mut s.world);
        gate_frame(&mut s.world);
        for (hand, mark) in marks.into_iter().enumerate() {
            if let Some(mark) = mark {
                s.marker.hands[hand].want = Some(mark);
            }
        }
        marker_update(&mut s.marker, dt);
    });
    // ours: the loot list's prompt given again only now, STATE let go (its listeners run inside the signal)
    if GATE_SIGNAL.swap(false, Ordering::Relaxed) {
        signal_loot();
    }
}
/// Drop cached world item/entity and marker handles before world teardown.
pub(in crate::mechanics) fn detach_session() {
    let old = STATE.lock().unwrap_or_else(|p| p.into_inner()).take();
    drop(old);
}
/// Another mod's mark (the Lua host's shim of M.mark): a hand's mark for this frame.
pub(in crate::mechanics) fn mark(hand: usize, mark: Mark) {
    if (1..=2).contains(&hand) {
        with(|s| s.marker.hands[hand - 1].want = Some(mark));
    }
}
/// M.pin (tests): a mark held every frame until pinned again with none.
pub(in crate::mechanics) fn pin(hand: usize, mark: Option<Mark>) {
    if (1..=2).contains(&hand) {
        with(|s| s.marker.pinned[hand - 1] = mark);
    }
}
/// M.hold (tests): the look-at ray kept on a point for that many seconds, no hand choosing.
pub(in crate::mechanics) fn hold(point: V3, seconds: f64) {
    with(|s| {
        s.world.held = Some((point, s.world.time + seconds));
        s.world.target = None;
    });
}
/// The hand collision's K.reachBusy (main's GetMod('CyberpunkVRPort_Reach').world()): this mechanic has something for
/// that hand (1 left, 2 right) -- a thing flying to it, or one it holds from afar or that the game offers it. A confirmed
/// distant hover has not taken the hand: a physical thing at the palm gets the first grip edge (`near_pickup`), ranged
/// physics pulls still yield.
pub(in crate::mechanics) fn hand_busy(hand: usize, near_pickup: bool) -> bool {
    with(|s| {
        let w = &s.world;
        if w.flight.as_ref().is_some_and(|f| f.hand == hand) || w.eating.as_ref().is_some_and(|e|e.hand==hand) {
            return true;
        }
        let Some(t) = w.target.as_ref().filter(|t| t.hand == hand) else { return false };
        if t.locked {
            return true;
        }
        t.confirmed && (!near_pickup || t.how != Kind::Aim)
    })
}
/// SHD-03 (our r29, world.lua S.lastTake): the hand that last took something and when.
static LAST_TAKE: Mutex<Option<(usize, std::time::Instant)>> = Mutex::new(None);
/// SHD-03: the hand (1 left, 2 right) that last took something, and how many seconds ago.
pub(in crate::mechanics) fn last_take() -> Option<(usize, f64)> {
    LAST_TAKE.lock().unwrap_or_else(|p| p.into_inner()).map(|(hand, at)| (hand, at.elapsed().as_secs_f64()))
}
/// The mod's onShutdown: both markers out of the world.
pub(in crate::mechanics) fn shutdown() {
    with(|s| marker_clear(&mut s.marker));
}
