//! mods/cet/CyberpunkVRPort_Weapon's tracked combat (the mod's combatFrame after the weapon frame, with cyberware.lua,
//! ordinary_melee.lua, physical_throw.lua and melee_tuning.lua), every frame:
//! - the iconic cyberware chord (VRCyberwareChordTake -> PlayerPuppet.VRActivateIconicCyberware);
//! - the arm implant in hand (PlayerPuppet.VRCyberwareKind per weapon entity: 1 Gorilla Arms, 2 Mantis Blades, 3
//!   Monowire, 4 Projectile Launcher; a plain melee weapon is the ordinary kind 5) to the plugin (VRCyberwareSelect),
//!   and which hands hold something other than fists or an implant (VRHandEquipment);
//! - the physical throw (VRMeleeThrowFrame): a grip press arms it, the release throws along the stroke's measured
//!   velocity (the best 20..65 ms segment ending within 100 ms of the release), its pitch mostly the head's and its
//!   heading leaning to the gaze the head had when the hand was last still (PlayerPuppet.VRMeleeThrowRelease);
//! - the implant's two swing histories (VRCyberwareFrame: the drawn geometry per hand, the controllers' poses): a
//!   swing begins at the hand's tracked speed past the threshold once re-armed by stillness or a reversal
//!   (VRCyberwareBeginSwing / UpdateSwing), the whoosh on the controllers' motion over 90 ms, the contacts swept
//!   between the frames' geometry (VRCyberwareContacts; the Monowire also collides its wire, VRCyberwareCollideWire);
//! - an ordinary melee weapon's swing from the grip's physical movement (VRMeleeInputFrame), the blade swept between
//!   frames (VRMeleeSweepHit).
#[path = "arm_stroke.rs"]
mod arm_stroke;
use crate::script_call::{call_native, method, Value};
use cvr_host::log;
use red4ext_abi::cname::CName;
use red4ext_abi::handle::Handle;
use std::sync::Mutex;

// melee_tuning.lua
const SWING_SPEED: f64 = 3.0;
const WHOOSH_SPEED: f64 = 3.5;
const GORILLA_SWING_SPEED: f64 = 2.0;
const GORILLA_WHOOSH_SPEED: f64 = 2.0;
const REARM_SPEED: f64 = 1.0;
const FAST_SPEED: f64 = 4.2;
const MIN_GAP: f64 = 0.25;
const WINDOW: f64 = 0.09;
const MIN_SPAN: f64 = 0.04;
const TELEPORT: f64 = 0.30;
const EQUIP_MUTE: f64 = 0.8;
const JUMP_MIN: f64 = 0.45;
const JUMP_SPEED: f64 = 30.0;
const POINT_JUMP_MIN: f64 = 1.2;
const POINT_JUMP_SPEED: f64 = 60.0;
const JUMP_MUTE: f64 = 0.05;
/// MEL-38: what happened, counted per launch -- 0 a fast move kept as a stroke (r112 dropped it), 1 a jump that started
/// the stroke over, 2 a hand's tracking lost mid-play; the first few of each told always, the rest with DEBUG
static FAST_TOLD: [std::sync::atomic::AtomicU32; 3] = [const { std::sync::atomic::AtomicU32::new(0) }; 3];
fn fast_told(which: usize) -> Option<u32> {
    let n = FAST_TOLD[which].fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    (n <= [4, 8, 8][which] || cvr_host::log::verbose()).then_some(n)
}
const FIREARM_BASH_COOLDOWN: f64 = 0.70;

type V3 = [f64; 3];
type V4 = [f32; 4];
/// The points as f64 vectors (the swings' geometry in mechanics/melee.rs).
fn d3(p: &[V4]) -> Vec<V3> {
    p.iter().map(|x| v3(*x)).collect()
}
fn v3(v: V4) -> V3 {
    [f64::from(v[0]), f64::from(v[1]), f64::from(v[2])]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn len(v: V3) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn scaled(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn v4w(v: V3, w: f32) -> V4 {
    [v[0] as f32, v[1] as f32, v[2] as f32, w]
}
/// The angle between two orientations (quaternions as x, y, z, w).
fn angle(a: V4, b: V4) -> f64 {
    let d = f64::from(a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]);
    2.0 * d.abs().min(1.0).acos()
}
/// The XR clock's milliseconds, modulo 2^24, as seconds between two stamps.
fn age(a: f32, b: f32) -> f64 {
    (f64::from(a) - f64::from(b)).rem_euclid(16_777_216.0) * 0.001
}

type R<T> = Result<T, String>;
fn m<T: crate::script_call::Ret>(o: &Handle, name: &str, values: &[Value]) -> R<T> {
    if o.is_null() {
        return Err(format!("{name}: no object"));
    }
    // SAFETY: the caller's live object, held.
    unsafe { method::<T>(o.instance, name, values) }.ok_or_else(|| format!("{name} failed"))
}
fn native<T: crate::script_call::Ret>(name: &str, values: &[Value]) -> Option<T> {
    // SAFETY: one of the plugin's own natives, called as the script VM calls it.
    unsafe { call_native::<T>(name, values) }
}
/// A native returning array<Vector4> (VRCyberwareFrame, VRMeleeInputFrame, VRMeleeThrowFrame).
fn native_frame(name: &str) -> Option<Vec<V4>> {
    let f = red4ext_abi::rtti::RttiSystem::get()?.get_function(CName::hashed(name))?;
    // SAFETY: a registered global function, no context; the array result kept while read.
    let owned = unsafe { crate::script_call::invoke_owned(core::ptr::null_mut(), &f.base, &[]) }?;
    // SAFETY: a DynArray of Vector4.
    let arr = unsafe { &*(owned.as_ptr() as *const red4ext_abi::dynarray::DynArray<V4>) };
    Some(arr.as_slice().to_vec())
}
fn shared(i: i32) -> f32 {
    // SAFETY: the shared block's read.
    unsafe { cvr_rig::vrik::provider::shared_slot(i) }
}
fn paused() -> bool {
    super::requests_handler().ok().filter(|r| !r.is_null()).is_some_and(|r| m::<bool>(&r, "IsGamePaused", &[]).unwrap_or(false))
}
/// A weapon's entity id: read once a frame per handle (mechanics.rs frame_entity_id; weapon::tick read the active
/// weapon's already), None for a null handle.
fn entity_hash(o: &Handle) -> Option<u64> {
    super::frame_entity_id(o)
}
fn is_of_type(id: &[u64; 2], ty: &str) -> bool {
    let Some(t) = crate::script_call::enum_value("gamedataItemType", ty) else { return false };
    // the overload the ItemID fits in place, not the first by name (IsOfType / IsMelee also take a record handle)
    let values = [Value::Ptr(id.as_ptr().cast()), Value::U64(t as u64)];
    crate::script_call::static_function_for("WeaponObject", "IsOfType", &values)
        // SAFETY: a static function (no context).
        .and_then(|f| unsafe { crate::script_call::invoke::<bool>(core::ptr::null_mut(), f, &values) })
        .unwrap_or(false)
}
fn is_melee(w: &Handle) -> bool {
    let Ok(id) = m::<[u64; 2]>(w, "GetItemID", &[]) else { return false };
    let values = [Value::Ptr(id.as_ptr().cast())];
    crate::script_call::static_function_for("WeaponObject", "IsMelee", &values)
        // SAFETY: as above.
        .and_then(|f| unsafe { crate::script_call::invoke::<bool>(core::ptr::null_mut(), f, &values) })
        .unwrap_or(false)
}


#[derive(Clone)]
struct Sample {
    time: f64,
    points: Vec<V3>,
    control: V4,
    rotation: V4,
}
struct Hand {
    history: Vec<Sample>,
    sound: Vec<Sample>,
    stroke: arm_stroke::Stroke,
    mute: f64,
    last_whoosh: f64,
    episode: bool,
    epoch: Option<f32>,
    time: Option<f64>,
    rel: Option<Vec<V3>>,
    points: Option<Vec<V4>>,
    origin: Option<V3>,
    control: Option<V4>,
    rotation: Option<V4>,
    track_origin: Option<f32>,
    strong: bool,
    whoosh: bool,
    began_on_hit: bool,
    peak: f64,
    /// MEL-38 (r113): the hand's tracking lost since its last sample (told once)
    lost: bool,
}
fn fresh(now: f64) -> Hand {
    Hand {
        history: Vec::new(),
        sound: Vec::new(),
        stroke: arm_stroke::Stroke::default(),
        mute: now + EQUIP_MUTE,
        last_whoosh: -10.0,
        episode: false,
        epoch: None,
        time: None,
        rel: None,
        points: None,
        origin: None,
        control: None,
        rotation: None,
        track_origin: None,
        strong: false,
        whoosh: false,
        began_on_hit: false,
        peak: 0.0,
        lost: false,
    }
}

/// ordinary_melee.lua's sample: the XR grip's sample and turn, the solved weapon's grip and tip, the player's origin.
#[derive(Clone)]
struct OSample {
    id: u64,
    control: V4,
    rotation: V4,
    position: V4,
    tip: V4,
    origin: V3,
    relative_grip: V3,
    relative_tip: V3,
    stamp: f32,
    epoch: f32,
    line: Option<V3>,
    hammer: Option<V4>,
    time: f64,
}
enum PendingCut {
    // A short leading displacement still needs actual follow-through.
    FollowThrough(OSample, Option<f32>),
    // The game saw the complete stroke before XR published its endpoint.
    // Only the next distinct sample may corroborate this same position.
    Endpoint(OSample),
}
struct Ordinary {
    pending_cut: Option<PendingCut>,
    sample: OSample,
    geometry: OSample,
    history: Vec<OSample>,
    mute: f64,
    armed: bool,
    sound_armed: bool,
    last_begin: f64,
    last_sound: f64,
    quiet: Option<f64>,
    direction: Option<V3>,
    strong: bool,
    episode: bool,
    began_on_hit: bool,
    peak: f64,
    live_until: f64,
    repeat_age: f64,
    /// MEL-38 (r113): the grip's tracking lost (or a long frame) since its last sample (told once)
    lost: bool,
}

/// physical_throw.lua's state.
struct ThrowAim {
    t: f32,
    gaze: Option<V4>,
    eye: Option<V4>,
}
struct Throw {
    key: u64,
    origin: f32,
    seq: f32,
    stamp: f32,
    p: V3,
    down: bool,
    held: bool,
    started: f32,
    history: Vec<(V3, f32)>,
    aims: Vec<ThrowAim>,
}

/// Firearm bash (Item #13: pistol whip / rifle buttstroke) state tracked per equipped ranged firearm.
struct FirearmBash {
    key: u64,
    min_y: f64,
    max_y: f64,
    prev_a: V3,
    prev_b: V3,
    history: Vec<(f64, V3, V3)>,
    mute_until: f64,
    armed: bool,
    quiet_since: Option<f64>,
    last_dir: Option<V3>,
    last_hit_npc: std::collections::HashMap<u64, f64>,
    clock: f64,
}

struct State {
    cached_id: Option<Option<u64>>,
    cached_kind: i32,
    cached_ordinary: bool,
    hands: [Option<Hand>; 2],
    previous_stamp: Option<f32>,
    real_clock: f64,
    ordinary: Option<Ordinary>,
    ordinary_clock: f64,
    firearm_bash: Option<FirearmBash>,
    sample_ids: u64,
    throw: Option<Throw>,
    errors: Vec<String>,
    reported: bool,
    classified: bool,
    /// MEL-22 (r82): the player last seen (its object; 0 none), the loads seen, and the throw tried and not ready: since
    /// when (real time), the reason last told, how many told for this player
    player: usize,
    loads: u32,
    trying_since: Option<f64>,
    not_ready_said: Option<String>,
    not_ready_told: u32,
}
// SAFETY: the mechanics tick on the game's main thread only.
unsafe impl Send for State {}
static STATE: Mutex<Option<State>> = Mutex::new(None);
/// CVR_MELEE_TRACE=1: the physical stroke's samples and sweeps logged (a melee hit followed from the controller's
/// motion to the blade's contact).
fn trace() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("CVR_MELEE_TRACE").is_ok_and(|v| v == "1"))
}

/// cyberware.lua's M.kind: the implant in hand, asked once per weapon entity.
fn kind(s: &mut State, weapon: &Handle, player: &Handle) -> i32 {
    let id = if weapon.is_null() { None } else { entity_hash(weapon) };
    if s.cached_id != Some(id) {
        if s.cached_kind == 3 {
            super::cyberware::wire_effect(player, &Handle::null(), false);
        }
        (s.cached_id, s.cached_kind, s.hands, s.previous_stamp, s.cached_ordinary) = (Some(id), 0, [None, None], None, false);
        s.ordinary = None;
        s.classified = false;
    }
    // an entity can enter its slot before its equipment record is ready (a restore): the same entity retried
    if !s.classified && !weapon.is_null() && !player.is_null() && super::blade::record_ready(weapon) {
        s.cached_kind = if super::melee::weapon_is_type(weapon, "Wea_Fists") {
            FISTS
        } else {
            super::melee::kind(weapon)
        };
        s.cached_ordinary = s.cached_kind == 0 && (is_melee(weapon) || super::blade::kind(weapon) > 0);
        s.classified = true;
    }
    s.cached_kind
}
fn input_kind(s: &State) -> i32 {
    if s.cached_ordinary {
        5
    } else {
        s.cached_kind
    }
}
/// cyberware.lua's M.handEquipment: which hands hold something other than fists or an implant.
fn hand_equipment(player: &Handle) {
    if player.is_null() {
        native::<()>("VRHandEquipment", &[Value::Int32(3)]);
        return;
    }
    let ts = super::game_system("GetTransactionSystem");
    let mut mask = 0;
    for (bit, slot) in [(1, "AttachmentSlots.WeaponLeft"), (2, "AttachmentSlots.WeaponRight")] {
        if ts.is_null() {
            break;
        }
        // SAFETY: the system, held.
        let item = unsafe {
            crate::script_call::call_handle(ts.instance, "GetItemInSlot", &[Value::Handle(player), Value::U64(red4ext_abi::tweakdbid::from_name(slot))])
        }
        .unwrap_or_else(Handle::null);
        if item.is_null() {
            continue;
        }
        let Ok(id) = m::<[u64; 2]>(&item, "GetItemID", &[]) else { continue };
        let free = ["Wea_Fists", "Cyb_StrongArms", "Cyb_MantisBlades", "Cyb_NanoWires"].iter().any(|t| is_of_type(&id, t));
        if !free {
            mask += bit;
        }
    }
    native::<()>("VRHandEquipment", &[Value::Int32(mask)]);
}

// Fists still select the ordinary melee input bindings. They need both
// solved hands even when the character has no implanted arm rig.
const FISTS: i32 = 5;
fn fist_frame(player: &Handle) -> Option<Vec<V4>> {
    let input = native_frame("VRMeleeInputFrame")?;
    if input.len() != 5 {
        return None;
    }
    let mut origin = m::<V4>(player, "GetWorldPosition", &[]).ok()?;
    origin[3] = input[0][0];
    let mut data = vec![[0.; 4]; 6];
    data[0] = [FISTS as f32, 0., 0., input[0][1]];
    data[1] = origin;
    for side in 0..2 {
        let Some(p) = cvr_rig::vrik::physhands::pose::script_hand_frame(side) else { continue };
        // Palm along is the wrist to middle knuckle axis from the avatar.
        let mut tip = p[0];
        for i in 0..3 {
            tip[i] += p[6][i] * 0.10;
        }
        data[0][side + 1] = 2.0;
        data[2 + side] = p[0];
        data[4 + side] = p[1];
        data.extend([p[0], tip]);
    }
    data.extend_from_slice(&input[1..]);
    Some(data)
}

fn cyber_update(s: &mut State, dt: f64, player: &Handle, weapon: &Handle, kind: i32) -> R<()> {
    let punch = matches!(kind, 1 | FISTS);
    let threshold = if punch { GORILLA_SWING_SPEED } else { SWING_SPEED };
    let sound_threshold = if punch { GORILLA_WHOOSH_SPEED } else { WHOOSH_SPEED };
    if kind == 4 {
        return Ok(());
    }
    if dt <= 0.0 || paused() {
        s.hands = [None, None];
        return Ok(());
    }
    // MEL-38 (r113): one long frame keeps the hands; their next sample goes on or starts over (the gap past 0.1 s)
    if dt > 0.1 {
        return Ok(());
    }
    let frame = if kind == FISTS { fist_frame(player) } else { native_frame("VRCyberwareFrame") };
    let Some(data) = frame else {
        s.hands = [None, None];
        return Ok(());
    };
    if data.len() < 6 || data[0][0] as i32 != kind {
        s.hands = [None, None];
        return Ok(());
    }
    let (header, origin4) = (data[0], data[1]);
    let (left_n, right_n) = (header[1].max(0.0) as usize, header[2].max(0.0) as usize);
    let tracking = 6 + left_n + right_n; // 0-based: Lua's 7 + y + z
    if data.len() < tracking + 4 {
        s.hands = [None, None];
        return Ok(());
    }
    if let Some(prev) = s.previous_stamp {
        s.real_clock += age(origin4[3], prev);
    }
    s.previous_stamp = Some(origin4[3]);
    let now = s.real_clock;
    if kind == 3 {
        super::cyberware::wire_effect(player, weapon, left_n + right_n > 0);
    }
    let origin = v3(origin4);
    // Measure the direction of recovery at the grip. The avatar can
    // still be extending on the frame where the physical hand reverses.
    let mut head = cvr_xr::tracking::HeadPose::EMPTY;
    // SAFETY: a writable, correctly sized HeadPose for the XR getter.
    let have_head = kind != 3 && unsafe { cvr_xr::tracking::cvr_xr_get_head_pose(&mut head) } && head.valid;
    let radial = |c: V4| [f64::from(c[0] - head.pos[0]), f64::from(c[2] - head.pos[2]), f64::from(c[1] - head.pos[1])];
    let mut offset = 6;
    for side in 0..2usize {
        let count = if side == 0 { left_n } else { right_n };
        let points = &data[offset..offset + count];
        offset += count;
        // A folded blade, or a hand committed to a prop, must lose its old stroke
        // before the next deployment. Never sweep the full deployment arc as an attack.
        let folded = kind == 2 && super::blade_protocol::mantis_deploy_for_hand(side) < 0.85;
        if folded || super::vr_perks::finisher_action_active() || cvr_rig::vrik::reach::hand_holds(side as i32) || cvr_rig::vrik::hand_claim::claimed(side) {
            s.hands[side] = None;
            continue;
        }
        if s.hands[side].is_none() {
            s.hands[side] = Some(fresh(now));
        }
        // MEL-38 (r113): a hand's tracking lost mid-play (a swing too fast for the cameras) keeps its stroke: the next
        // tracked sample goes on from it within 0.1 s, or starts over muted 0.05 s and armed
        if count >= 2 && data[tracking + side][3] <= 0.0 {
            if let Some(h) = s.hands[side].as_mut().filter(|h| h.time.is_some()) {
                if !h.lost {
                    h.lost = true;
                    if let Some(n) = fast_told(2) {
                        log!(
                            "[melee-swing] the {} hand's tracking was lost {}: its stroke kept, not muted 0.8 s (MEL-38; {n} this launch)\n",
                            if side == 0 { "left" } else { "right" },
                            if h.episode { "during a stroke" } else { "between strokes" }
                        );
                    }
                }
                continue;
            }
        }
        if count < 2 || data[tracking + side][3] <= 0.0 {
            s.hands[side] = Some(fresh(now));
            continue;
        }
        let mut h = s.hands[side].take().unwrap_or_else(|| fresh(now));
        h.lost = false;
        if h.epoch == Some(header[3]) || h.time.is_some_and(|t| now - t < 0.004) {
            s.hands[side] = Some(h);
            continue;
        }
        h.epoch = Some(header[3]);
        let points = points.to_vec();
        if kind == 3 {
            let prev = h.points.as_deref().unwrap_or_default();
            let span = h.time.map(|t| now - t).unwrap_or(dt);
            super::cyberware::collide_wire(player, side as i32, header[3] as i32, &d3(&points), &d3(prev), span);
        }
        let rel: Vec<V3> = points.iter().map(|p| sub(v3(*p), origin)).collect();
        let (control, rotation) = (data[tracking + side], data[tracking + 2 + side]);
        let leap_move = super::melee::is_leap_movement(player);
        let origin_jump = h.origin.is_some_and(|o| len(sub(origin, o)) > 0.6);
        let mut bad_track = false;
        if h.track_origin.is_some_and(|t| t != control[3]) {
            bad_track = true;
        }
        if h.time.is_some_and(|t| now - t > 0.1) {
            bad_track = true;
        }
        // MEL-38 (r113): the fastest move past r112's limit that this sample keeps as motion (m/s), 0 none
        let mut kept_fast = 0.0f64;
        if let (Some(c), Some(t)) = (h.control, h.time) {
            let moved = len(sub(v3(control), v3(c)));
            if moved > JUMP_MIN.max((now - t) * JUMP_SPEED) {
                bad_track = true;
            } else if moved > TELEPORT.max((now - t) * 20.0) {
                kept_fast = moved / (now - t).max(0.001);
            }
        }
        let mut teleport = origin_jump || bad_track;
        let mut instant = 0.0f64;
        if let (Some(prev), Some(t)) = (&h.rel, h.time) {
            if prev.len() == count {
                for i in 0..count {
                    let mv = sub(rel[i], prev[i]);
                    let d = len(mv);
                    if kind != 3 && d > POINT_JUMP_MIN.max((now - t) * POINT_JUMP_SPEED) {
                        bad_track = true;
                        teleport = true;
                    } else if kind != 3 && d > 0.65f64.max((now - t) * 25.0) {
                        kept_fast = kept_fast.max(d / (now - t).max(0.001));
                    }
                    let speed = d / (now - t).max(0.001);
                    if speed > instant {
                        instant = speed;
                    }
                }
            }
        }
        if teleport {
            let gap = h.time.map(|t| now - t).unwrap_or(0.0);
            h = fresh(now);
            if leap_move && origin_jump && !bad_track {
                h.mute = now;
            } else if bad_track && !origin_jump {
                // MEL-38 (r113): mid-play, not an equip
                h.mute = now + JUMP_MUTE;
                if let Some(n) = fast_told(1) {
                    log!(
                        "[melee-swing] the {} hand's tracking jumped or paused ({:.0} ms since its last sample): the stroke starts over, muted 0.05 s, armed (MEL-38; {n} this launch)\n",
                        if side == 0 { "left" } else { "right" },
                        gap * 1000.0
                    );
                }
            }
        } else if kept_fast > 0.0 {
            if let Some(n) = fast_told(0) {
                log!(
                    "[melee-swing] a {kept_fast:.1} m/s move of the {} hand kept as a stroke, past r112's jump limit (MEL-38; {n} this launch)\n",
                    if side == 0 { "left" } else { "right" }
                );
            }
        }
        let wire_motion = instant;
        let lever = match kind {
            2 => 0.65,
            3 => 0.35,
            _ => 0.10,
        };
        if let (Some(c), Some(r), Some(t)) = (h.control, h.rotation, h.time) {
            let span = (now - t).max(0.001);
            let tracked = len(sub(v3(control), v3(c))).max(angle(rotation, r) * lever) / span;
            instant = instant.min(tracked);
        }
        h.history.push(Sample { time: now, points: rel.clone(), control, rotation });
        let window = if kind == 3 { 0.06 } else { 0.035 };
        while h.history.len() > 2 && now - h.history[0].time > window {
            h.history.remove(0);
        }
        let mut speed = 0.0f64;
        if let Some(first) = h.history.first() {
            if now - first.time >= 0.008 && first.points.len() == count {
                for i in 0..count {
                    let mv = sub(rel[i], first.points[i]);
                    let value = len(mv) / (now - first.time);
                    if value > speed {
                        speed = value;
                    }
                }
                let tracked = len(sub(v3(control), v3(first.control))).max(angle(rotation, first.rotation) * lever) / (now - first.time);
                speed = speed.min(tracked);
            }
        }
        if instant > speed {
            speed = instant;
        }
        // the solved item over the audio window, with tracked motion too: a passive wire's oscillation stays silent
        if let Some(last) = h.history.last().cloned() {
            h.sound.push(last);
        }
        while h.sound.first().is_some_and(|e| now - e.time > WINDOW) {
            h.sound.remove(0);
        }
        let mut sound_speed = 0.0;
        if let Some(oldest) = h.sound.first() {
            if oldest.points.len() == count && now - oldest.time >= MIN_SPAN {
                let tracked = len(sub(v3(control), v3(oldest.control))).max(angle(rotation, oldest.rotation) * lever);
                let solved = (0..count).map(|i| len(sub(rel[i], oldest.points[i]))).fold(0.0, f64::max);
                sound_speed = instant.min(tracked.min(solved) / (now - oldest.time));
            }
        }
        // Use physical controller reversals. An oscillating wire and a
        // constrained blade can reverse even while the hand moves steadily.
        let mut step = arm_stroke::Step::default();
        if !teleport && now >= h.mute {
            if let (Some(c), Some(r), Some(t), Some(prev)) = (h.control, h.rotation, h.time, &h.rel) {
                let movement = arm_stroke::motion(sub(v3(control), v3(c)), r, rotation, lever);
                let recovery = if kind == 3 {
                    false
                } else if have_head && control[3] == ((head.origin_serial & 0xffffff) + 1) as f32 {
                    arm_stroke::withdrawing(radial(c), radial(control))
                } else {
                    arm_stroke::withdrawing(prev[0], rel[0])
                };
                step = h.stroke.step(now, now - t, movement, speed, threshold, kind == 3, recovery);
            }
        }
        h.episode = step.active;
        if step.begin {
            let trigger = shared(if side == 0 { 154 } else { 160 }) > 0.5;
            h.strong = (trigger && !(kind == 2 && super::blade_protocol::suppress_mantis_strong(side)))
                || super::melee::post_leap_strong(player)
                || super::vr_perks::velocity_strong_attack(speed, kind == 1, false);
            h.began_on_hit = false;
            h.whoosh = false;
            h.peak = speed;
        }
        if h.episode {
            h.peak = h.peak.max(speed);
        }
        if h.episode && sound_speed >= sound_threshold && !h.whoosh && now - h.last_whoosh >= MIN_GAP * super::vr_perks::melee_cooldown_mult() {
            super::melee::whoosh(weapon, sound_speed >= FAST_SPEED, h.strong);
            (h.whoosh, h.last_whoosh) = (true, now);
        }
        // MEL-18 (r80): the Mantis Blades stop on bodies as a melee weapon in hand does -- each forearm's blade asked to
        // meet the people, and its strike swept where the hand is while the blade is held at one (both blades at once,
        // each its own side)
        let points = if kind == 2 { super::melee_collide::implant_frame(side, &points, speed) } else { points };
        if let Some(prev) = h.points.as_deref().filter(|p| p.len() == count) {
            // The physical stroke was already qualified above. During the
            // short solver catch-up, let the hand finish reaching the target
            // even though it is decelerating. Wire oscillation still needs
            // the full speed threshold throughout its much longer tail.
            let active = step.active && wire_motion >= if kind == 3 { threshold } else { 0.10 };
            if (step.begin || active) && trace() {
                log!("[arm-trace] kind {kind} side {side} t {now:.3} begin {} active {active} speed {speed:.2} peak {:.2}\n", step.begin, h.peak);
            }
            let radius = if kind == 3 { 0.035 } else { 0.08 };
            let peak = if h.peak > 0.0 { h.peak } else { speed };
            let skin = match kind {
                1 => 0.067,     // Gorilla knuckles
                FISTS => 0.060, // clenched fist and thumb
                2 => 0.014,     // forearm blade
                // A flexible wire is reconstructed as chords between knots.
                // Allow the gap between a curved arc and its sampled chord,
                // bounded by the existing 35 mm trace. Still require a real
                // swing, a hostile trace and an anatomical shape crossing.
                3 => radius as f32,
                _ => 0.006,
            };
            let hit = super::melee::contacts(player, weapon, side as i32, &d3(&points), &d3(prev), radius, !active, !h.began_on_hit, h.strong, peak, skin);
            if hit > 0 {
                h.began_on_hit = true;
                // MEL-19 (r80): both blades striking at once, each its own stroke, said
                if kind == 2 {
                    super::melee_collide::implant_struck(side, hit);
                }
            }
        }
        (h.rel, h.points, h.origin, h.time) = (Some(rel), Some(points), Some(origin), Some(now));
        (h.control, h.rotation, h.track_origin) = (Some(control), Some(rotation), Some(control[3]));
        s.hands[side] = Some(h);
    }
    Ok(())
}

fn weapon_trigger() -> bool {
    shared(if native::<bool>("VRWeaponInLeftHand", &[]) == Some(true) { 154 } else { 160 }) > 0.5
}
fn grip_trail(tag: f32) -> [(f32, [f32; 3]); 6] {
    // Same active weapon hand as the last controller in VRMeleeInputFrame.
    let left = unsafe { cvr_rig::vrik::weapon_arm::cvr_anim_weapon_in_left_hand() };
    cvr_xr::tracking::recent_grips(left, tag)
}

/// controllerTravel: the grip's travel, the line's turn at the lever, the turn's chord at the item's end.
fn controller_travel(a: &OSample, b: &OSample, reach: f64) -> f64 {
    let mut travel = len(sub(v3(a.control), v3(b.control)));
    if let (Some(la), Some(lb)) = (a.line, b.line) {
        travel = travel.max(dot(la, lb).clamp(-1.0, 1.0).acos() * (reach * 0.5).max(0.10));
    }
    let (u, r) = (a.rotation, b.rotation);
    let cosine = f64::from(u[0] * r[0] + u[1] * r[1] + u[2] * r[2] + u[3] * r[3]).abs();
    // a stationary grip can still turn the prop: the world check rejects pure roll
    travel.max(2.0 * reach * (1.0 - cosine.min(1.0).powi(2)).max(0.0).sqrt())
}
/// The grip's physical travel: the controller's own movement, and with both hands on the weapon the turn of the line
/// between them at a lever of half the reach. A stroke is the arm's: a turn of the wrist alone (or a roll) gives the
/// blade's end a sword-length lever and was taken for a swing -- the air's whoosh and a full blow on every wrist flick.
fn grip_travel(a: &OSample, b: &OSample, lever: f64) -> f64 {
    let mut travel = len(sub(v3(a.control), v3(b.control)));
    if let (Some(la), Some(lb)) = (a.line, b.line) {
        travel = travel.max(dot(la, lb).clamp(-1.0, 1.0).acos() * lever);
    }
    travel
}
/// solvedMotion: the solved item's larger end motion relative to the player.
fn stroke_distance(a: &OSample, b: &OSample, lever: f64, katana: bool) -> f64 {
    let grip = grip_travel(a,b,lever);
    if a.hammer.is_some() && b.hammer.is_some() {
        // Use head motion, bounded by measured controller motion around the
        // lower grip. A stationary wrist with a moving arm animation does no work.
        let head = len(sub(a.relative_tip,b.relative_tip));
        return head.min(grip + 0.74 * angle(a.rotation,b.rotation));
    }
    if !katana { return grip; }
    super::blade::swipe::driven(grip, angle(a.rotation, b.rotation), len(solved_motion(a,b)))
}

fn solved_motion(a: &OSample, b: &OSample) -> V3 {
    let grip = sub(a.relative_grip, b.relative_grip);
    let tip = sub(a.relative_tip, b.relative_tip);
    if dot(tip, tip) > dot(grip, grip) {
        tip
    } else {
        grip
    }
}
/// contactMotion: a short stroke along the blade or across its edge, the controller moving too.
fn contact_motion(a: &OSample, b: &OSample, axis: V3, edge: Option<V3>, reach: f64, sword: bool) -> bool {
    if controller_travel(a, b, reach) < 0.022 {
        return false;
    }
    let d = solved_motion(a, b);
    let magnitude = len(d);
    if magnitude < 0.020 {
        return false;
    }
    let along = dot(d, axis);
    let across = edge.map_or(0.0, |e| dot(d, e) - along * dot(e, axis));
    super::blade::swipe::short_motion(along, across, magnitude, sword)
}
/// trackedWorldMotion: the XR grip's motion in the world by the tracking basis.
fn tracked_world_motion(a: &OSample, b: &OSample) -> V4 {
    tracking_vector(sub(v3(a.control), v3(b.control)))
}

fn tracking_vector(d: V3) -> V4 {
    let basis = crate::blade_natives::tracking_basis();
    if basis[3] < 0.5 {
        return [0.0; 4];
    }
    let (bx, by) = (f64::from(basis[0]), f64::from(basis[1]));
    [(bx * d[0] + by * d[2]) as f32, (by * d[0] - bx * d[2]) as f32, d[1] as f32, 0.0]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1]*b[2] - a[2]*b[1], a[2]*b[0] - a[0]*b[2], a[0]*b[1] - a[1]*b[0]]
}

// A physical catch can kick the rendered hammer back even though the
// controller never reversed. Measure reversals on the tracking side of
// the solver. Include wrist rotation about the lower grip and support-hand
// steering when both hands are attached.
fn hammer_drive(a: &OSample, b: &OSample) -> V3 {
    let mut d = v3(tracked_world_motion(a,b));
    let axis = sub(b.relative_tip,b.relative_grip);
    let turn = if let (Some(end),Some(start)) = (a.line,b.line) {
        v3(tracking_vector(scaled(sub(end,start),0.726)))
    } else {
        wrist_delta(a,b,scaled(axis,0.726 / len(axis).max(0.01)))
    };
    for i in 0..3 { d[i] += turn[i]; }
    d
}

/// Expected tip displacement from the XR wrist turn, without grip translation.
fn wrist_delta(a: &OSample, b: &OSample, axis: V3) -> V3 {
    // delta = a * conjugate(b). Express its imaginary part in the blade's basis.
    let (u, v) = (v3(a.rotation), v3(b.rotation));
    let (s, t) = (f64::from(a.rotation[3]), f64::from(b.rotation[3]));
    let q = v3(tracking_vector(sub(sub(scaled(u, t), scaled(v, s)), cross(u, v))));
    let w = s*t + dot(u, v);
    let r = cross(q, axis);
    scaled(sub(cross(q, r), scaled(r, -w)), 2.)
}
/// Match one late solved segment to the preceding XR interval. A fast cut
/// can start and finish at the controller before the model moves at all.
/// Do not spend the same travel twice, or turn a hit reaction into a swing.
fn delayed_cut(o: &Ordinary, sample: &OSample, old: &OSample, dt: f64, reach: f64, trailing: bool) -> Option<(super::blade::swipe::Motion, f64)> {
    use super::blade::swipe::Motion;
    if o.lost || !(0.004..=0.050).contains(&dt) || o.history.len() < 3 || o.history.last()?.id != sample.id {
        return None;
    }
    let before = &o.history[o.history.len() - 3];
    let seconds = old.time - before.time;
    if before.time < o.mute || !(0.004..=0.050).contains(&seconds)
        || o.history[o.history.len() - 2].id != old.id || before.line.is_some() != old.line.is_some()
    {
        return None;
    }
    let hand = tracked_world_motion(old, before);
    let displacement = v3(hand);
    let translation = len(displacement);
    let rotation = angle(old.rotation, before.rotation);
    let movement = solved_motion(sample, old);
    let travel = len(movement);
    let arm = translation >= 0.22 * rotation && translation >= 0.001;
    let (intent, spent) = if arm {
        // A backward kick of the solved blade cannot spend a forward swipe.
        if dot(displacement, movement) < 0.5 * translation * travel {
            return None;
        }
        // When each cut fits into one sample the solver can still be
        // completing the outbound stroke as the hand starts its return.
        let spent = dot(displacement, solved_motion(old, before)) / translation;
        (translation, spent.max(0.))
    } else {
        // A wrist-led cut needs an actual change of blade axis. Pure roll,
        // translation of V and hand recoil alone cannot supply this arc.
        let axis = |p: &OSample| sub(p.relative_tip, p.relative_grip);
        let arc = sub(axis(sample), axis(old));
        let expected = wrist_delta(old, before, axis(old));
        let length = len(expected);
        if length < 0.025 || dot(expected, arc) < 0.5 * length * travel || rotation > 1.6 {
            return None;
        }
        let spent = dot(expected, sub(axis(old), axis(before))) / length;
        ((rotation * (reach * 0.7).min(0.65)).min(length), spent.max(0.))
    };
    let remaining = intent - spent;
    let distance = remaining.min(travel);
    let speed = distance / seconds.max(dt);
    if distance >= 0.025 && speed >= SWING_SPEED {
        let turn = if arm {
            v4w(scaled(displacement, distance / translation), 0.)
        } else {
            v4w(scaled(movement, distance / travel), 0.)
        };
        Some((Motion { hand, turn, seconds: dt.max(seconds) }, speed))
    } else if trailing && intent >= 0.025 && travel >= 0.008 && travel / dt >= 1.0 && seconds + dt <= 0.060 {
        // Preserve the last segment of an ongoing pass, without rearming
        // a second strike on motion already spent by the previous pose.
        Some((Motion { hand: [0.; 4], turn: [0.; 4], seconds: dt }, 0.))
    } else {
        None
    }
}
/// Probe a live episode or a short tracked interval. A katana can be
/// driven by wrist rotation regardless of how the model is rolled.
#[allow(clippy::too_many_arguments)]
fn o_sweep(o: &mut Ordinary, player: &Handle, weapon: &Handle, sample: &OSample, forward: V3, reach: f64, active: bool, allow_short: bool, motion: V4, dt: f64, hand: f64) {
    let old = std::mem::replace(&mut o.geometry, sample.clone());
    let travel = len(solved_motion(sample, &old));
    let katana = super::blade::katana(weapon);
    let driven = stroke_distance(sample, &old, (reach * 0.5).max(0.10), katana);
    let delayed = if katana && travel >= 0.008 && (driven < 0.003 || dot(v3(motion), solved_motion(sample, &old)) < 0.) {
        delayed_cut(o, sample, &old, dt, reach, active && driven < 0.003)
    } else { None };
    let recovered_speed = delayed.map_or(0., |(_, speed)| speed);
    let short = if katana {
        allow_short && super::blade::swipe::moving(driven, dt)
    } else if allow_short && super::blade::kind(weapon) > 0 {
        let edge = m::<V4>(weapon, "GetWorldForward", &[]).ok().map(v3);
        let sword = super::blade::sword(weapon);
        // A return may already be back at the oldest sample in the history.
        // Test the recent path rather than the net offset of the entire pair.
        if sword {
            o.history.iter().rev().take_while(|p| sample.time - p.time <= 0.065)
                .any(|p| contact_motion(sample, p, forward, edge, reach, true))
        } else {
            o.history.first().is_some_and(|p| contact_motion(sample, p, forward, edge, reach, false))
        }
    } else { false };
    let probe = travel > 0.001 && (delayed.is_some() || ((active || short) && (!katana || driven > 0.001)));
    let strong = probe && ((active && o.strong) || (!active && (weapon_trigger() || super::melee::post_leap_strong(player))));
    let speed = if active {
        o.peak.max(recovered_speed)
    } else {
        cvr_settings::melee_force::short_stroke_speed(travel / dt.max(1e-6), hand.max(recovered_speed), cvr_settings::melee_force::arm_strike_on())
    };
    let tracked = if let Some((tracked, _)) = delayed {
        tracked
    } else if katana {
        // The turn uses player-relative motion. Keep the separate hand delta for thrust intent.
        let solved = solved_motion(sample, &old);
        // A contact can kick the solved blade backwards for a tick. For
        // arm swings take the direction from the actual tracked hand, not
        // that kick. Wrist-led cuts still follow the tip around the grip.
        let translation = len(v3(motion));
        let turn = if translation >= 0.001 && translation >= 0.22 * angle(sample.rotation, old.rotation) {
            super::blade::swipe::direction_sample(motion, translation, dt)
        } else if travel > 1e-6 {
            v4w(scaled(solved, driven / travel), 0.0)
        } else { [0.;4] };
        super::blade::swipe::Motion { hand: motion, turn, seconds: dt }
    } else { motion.into() };
    let hit = match (old.hammer, sample.hammer) {
        (Some(a), Some(b)) if active && probe => {
            if trace() {
                log!("[hammer] head {:?} -> {:?}, q {:?} -> {:?}, speed {speed:.2}\n", old.tip, sample.tip, a, b);
            }
            super::hammer::sweep(old.position, a, sample.position, b, |from, to| {
                super::melee::contacts(player, weapon, 1, to, from, 0.08, false, !o.began_on_hit, strong, speed, super::hammer::SKIN)
            })
        }
        (None, None) => super::melee::sweep_hit(player, weapon, sample.position, sample.tip, old.position, old.tip, 0.08, !probe, tracked, !(active && o.began_on_hit), strong, speed),
        _ => 0,
    };
    if trace() && (probe || hit != 0) {
        log!(
            "[melee-trace] sweep: travel {travel:.3} m, active {active}, short {short}, probe {probe}, strong {strong}, speed {speed:.2} -> {hit}\n"
        );
    }
    if hit > 0 && active {
        o.began_on_hit = true;
    }
}
/// A sparse pose can span the middle of a cut or almost an entire
/// backhand. Keep the normal jump rejection unless recent motion in the
/// same tracking space corroborates that specific path.
fn continuous_cut(o: &Ordinary, sample: &OSample, span: f64, moved: f64) -> bool {
    let previous = &o.sample;
    if o.lost || o.history.len() < 2 || !(0.004..=0.05).contains(&span)
        || moved > 0.95
        || sample.line.is_some() != previous.line.is_some()
    {
        return false;
    }
    let step = sub(v3(sample.control), v3(previous.control));
    for before in o.history.iter().rev().skip(1) {
        let dt = previous.time - before.time;
        if dt > 0.110 || before.time < o.mute || before.control[3] != previous.control[3] {
            break;
        }
        let lead = sub(v3(previous.control), v3(before.control));
        let length = len(lead);
        if dt < 0.004 || length < 0.018 || length / dt < 1.0 || length + moved > 39.0 * (dt + span) {
            continue;
        }
        let alignment = dot(lead, step) / (length * moved);
        if moved > super::blade::swipe::tracked_limit(span) {
            // An entire return can arrive in one game tick. Only allow
            // this larger excursion back to a recent, proven endpoint.
            if span >= 0.008 && dt <= 0.080 && alignment <= -0.96
                && len(sub(v3(sample.control), v3(before.control))) < 0.09
                && len(solved_motion(previous, before)) >= 0.5 * moved
            {
                return true;
            }
            continue;
        }
        if dt <= 0.050 && alignment >= 0.70 {
            return true;
        }
        // A short flick or unrelated motion cannot justify a large jump.
        // Require an actual outbound blade movement and a return along it.
        if alignment <= -0.80 && length >= 0.50 * moved && len(solved_motion(previous, before)) >= 0.15 {
            return true;
        }
    }
    false
}
#[derive(PartialEq)]
enum CutEvidence {
    Invalid,
    AwaitEndpoint,
    Confirmed,
}

/// The next distinct sample can supply a late endpoint. Do not use a
/// midpoint as permission to hit, or carry it across an unrelated motion.
fn late_midpoint(start: V3, delta: V3, end_stamp: f32, latest: (f32, [f32; 3])) -> bool {
    let (stamp, pos) = latest;
    if stamp < 0.0 || age(end_stamp, stamp) > 1.0 / 90.0 {
        return false;
    }
    let step = sub(pos.map(f64::from), start);
    let fraction = dot(step, delta) / dot(delta, delta);
    (0.12..=0.88).contains(&fraction)
        && len(sub(step, scaled(delta, fraction))) <= 0.035 + 0.08 * len(delta)
}

/// A game frame may skip an XR grip, especially with frame generation.
/// Never interpolate evidence, bridge a tracking reset or replay damage.
fn sampled_cut(old: &OSample, end: &OSample, span: f64, moved: f64) -> CutEvidence {
    if !(0.008..=0.050).contains(&span) || !(0.45..=0.95).contains(&moved)
        || old.line.is_some() != end.line.is_some()
    {
        return CutEvidence::Invalid;
    }
    let start = v3(old.control);
    let delta = sub(v3(end.control), start);
    let trail = grip_trail(end.control[3]);
    if trace() {
        log!("[melee-trace] intermediate grip check: {} to {}, from {start:?} along {delta:?}, XR {trail:?}\n", old.stamp, end.stamp);
    }
    if recorded_midpoint(start, delta, old.stamp, end.stamp, span, moved, trail) {
        CutEvidence::Confirmed
    } else if moved > super::blade::swipe::tracked_limit(span) && late_midpoint(start, delta, end.stamp, trail[0]) {
        CutEvidence::AwaitEndpoint
    } else {
        CutEvidence::Invalid
    }
}

fn recorded_midpoint(start: V3, delta: V3, old_stamp: f32, end_stamp: f32, span: f64, moved: f64, trail: [(f32, [f32; 3]); 6]) -> bool {
    // The game timestamps its input before reading the published grip.
    // Check the first matching endpoint in the current stationary run. A
    // later repeat must neither obscure it nor buy extra travel time.
    let end_stamp = trail.iter()
        .take_while(|(stamp, pos)| *stamp >= 0. && len(sub(sub(pos.map(f64::from), start), delta)) < 0.001)
        .map(|(stamp, _)| *stamp)
        .last()
        .filter(|stamp| age(*stamp, end_stamp) <= 1.0 / 90.0)
        .unwrap_or(end_stamp);
    let mut start_stamp = old_stamp;
    if span < 0.014 || moved > 39.0 * (span + 0.004) {
        let Some((initial, _)) = trail.iter().find(|(stamp, pos)| {
            *stamp >= 0.0 && age(old_stamp, *stamp) <= 0.014
                && age(end_stamp, *stamp) >= 0.014 && moved <= 39.0 * (age(end_stamp, *stamp) + 0.004)
                && len(sub(pos.map(f64::from), start)) <= 0.015
        }) else { return false };
        start_stamp = *initial;
    }
    let span = age(end_stamp, start_stamp);
    if span > 0.050 {
        return false;
    }
    let mut found = false;
    for (stamp, pos) in trail {
        if stamp < 0.0 { break; }
        let t = age(stamp, start_stamp);
        if t < 0.001 || t > span { continue; }
        let step = sub(pos.map(f64::from), start);
        let fraction = dot(step, delta) / (moved * moved);
        let offset = len(sub(step, scaled(delta, fraction)));
        if !(-0.08..=1.08).contains(&fraction) || offset > 0.035 + 0.08 * moved {
            return false;
        }
        if (0.12..=0.88).contains(&fraction)
            && len(step) <= super::blade::swipe::tracked_limit(t)
            && len(sub(delta, step)) <= super::blade::swipe::tracked_limit(span - t)
        {
            found = true;
        }
    }
    found
}
/// A cut starting from rest has no lead-in. Require a second, distinct
/// tracking update in the same direction before sweeping the combined path.
/// A tracking spike, a frozen controller or a snap back all fail closed.
fn follows_cut(old: &OSample, first: &OSample, end: &OSample, span: f64) -> bool {
    let dt = age(end.stamp, first.stamp);
    if !(0.004..=0.05).contains(&dt) || span > 0.080 || end.line.is_some() != first.line.is_some() {
        return false;
    }
    let lead = sub(v3(first.control), v3(old.control));
    let tail = sub(v3(end.control), v3(first.control));
    let total = len(lead) + len(tail);
    let along = v3(tracked_world_motion(end, old));
    let solved = solved_motion(end, old);
    // The game can publish two 90 Hz grip intervals only 18 ms apart.
    // Apply the same independent XR history check used for a skipped frame
    // if the game clock alone is too short. Keep all tracking, alignment,
    // solved-blade and total-travel checks, including the 39 m/s limit.
    (0.012..=0.55).contains(&len(tail)) && len(tail) <= super::blade::swipe::tracked_limit(dt)
        && total <= 1.0 && dot(lead, tail) >= 0.80 * len(lead) * len(tail)
        && dot(along, solved) >= 0.5 * total * len(solved) && len(solved) >= 0.12
        && (total <= (span + 0.004) * 39.0 || sampled_cut(old, end, span, len(sub(v3(end.control), v3(old.control)))) == CutEvidence::Confirmed)
}
/// ordinary_melee.lua's M.update: the solved item's swept points, the tracking confirming the player's motion;
/// the XR grip's sample for the blade's pose (before any virtual resistance).
fn ordinary_update(s: &mut State, dt: f64, player: &Handle, weapon: &Handle, position: V4, forward: V4, origin: V3) -> R<Option<V4>> {
    let input = native_frame("VRMeleeInputFrame");
    let shaped = input.as_ref().is_some_and(|i| i.len() == 5);
    let usable = input.as_ref().is_some_and(|i| i.len() == 5 && i[2][3] > 0.0 && dt > 0.0 && dt <= 0.25 && !paused());
    let Some(input) = input.filter(|_| usable) else {
        // MEL-38 (r113): the grip's tracking lost mid-play (a swing too fast for the cameras), or one long frame, keeps
        // the stroke: the next sample goes on from it within 0.1 s, or starts over muted 0.05 s and armed
        if shaped && dt > 0.0 && !paused() && s.ordinary.is_some() {
            if let Some(o) = s.ordinary.as_mut().filter(|o| !o.lost) {
                o.lost = true;
                if let Some(n) = fast_told(2) {
                    log!(
                        "[melee-swing] the weapon hand's tracking was lost or a frame ran long {}: its stroke kept, not muted 0.8 s (MEL-38; {n} this launch)\n",
                        if o.episode { "during a stroke" } else { "between strokes" }
                    );
                }
            }
        } else {
            s.ordinary = None;
        }
        return Ok(None);
    };
    let reach = super::melee::reach(weapon).min(1.25);
    let (p3, f3) = (v3(position), v3(forward));
    let tip = v4w([p3[0] + f3[0] * reach, p3[1] + f3[1] * reach, p3[2] + f3[2] * reach], 1.0);
    s.sample_ids += 1;
    let mut sample = OSample {
        id: s.sample_ids,
        control: input[2],
        rotation: input[4],
        position,
        tip,
        origin,
        relative_grip: sub(p3, origin),
        relative_tip: sub(v3(tip), origin),
        stamp: input[0][0],
        epoch: input[0][1],
        line: None,
        hammer: if super::blade::hammer(weapon) { Some(m::<V4>(weapon, "GetWorldOrientation", &[])?) } else { None },
        time: 0.0,
    };
    if input[0][2] > 0.5 && input[1][3] > 0.0 {
        let line = sub(v3(input[1]), v3(input[2]));
        let n = len(line);
        if n > 0.03 {
            sample.line = Some(scaled(line, 1.0 / n));
        }
    }
    let tracking = Some(input[2]);
    let mut previous = s.ordinary.as_ref().map(|o| o.sample.clone());
    let leap_move = super::melee::is_leap_movement(player);
    let katana = super::blade::katana(weapon);
    let repeated = previous.as_ref().is_some_and(|p| p.epoch == sample.epoch);
    let mut span = previous.as_ref().map(|p| age(sample.stamp, p.stamp)).unwrap_or(0.0);
    if repeated {
        span = 0.0;
        let o = s.ordinary.as_mut().ok_or("no ordinary state")?;
        o.repeat_age += dt;
        if len(sub(origin, o.geometry.origin)) > 0.6 {
            if leap_move {
                o.pending_cut = None;
                o.geometry = sample.clone();
                o.sample = sample.clone();
                o.history = vec![sample];
                o.armed = true;
                o.sound_armed = true;
                o.mute = o.mute.min(s.ordinary_clock);
            } else {
                s.ordinary = None;
            }
            return Ok(tracking);
        }
        if super::blade::swipe::duplicate(katana, o.sample.epoch, sample.epoch) {
            return Ok(tracking);
        }
        if o.repeat_age > 0.06 {
            // the passive contacts still polled; a stale input interval never replayed
            o_sweep(o, player, weapon, &sample, f3, reach, false, false, [0.0; 4], dt, 0.0);
            return Ok(tracking);
        }
    } else if previous.is_some() && span < 0.004 {
        return Ok(tracking);
    }
    let clock = s.ordinary_clock + span.min(0.25);
    sample.time = clock;
    let mut leap_reset = false;
    let mut settled_reset = false;
    // MEL-38 (r113): a jump, a long gap or lost tracking mid-play starts over muted 0.05 s and armed, not as an equip
    let mut jump_reset = false;
    if let Some(p) = &previous {
        let origin_jump = len(sub(origin, p.origin)) > 0.6;
        let moved = len(sub(v3(sample.control), v3(p.control)));
        let changed = p.control[3] != sample.control[3] || p.hammer.is_some() != sample.hammer.is_some();
        let mut jump = moved > JUMP_MIN.max(span * JUMP_SPEED);
        let mut continuous = false;
        if let Some(o) = s.ordinary.as_mut().filter(|_| katana && !origin_jump && !changed) {
            if let Some(PendingCut::Endpoint(first)) = &o.pending_cut {
                if first.epoch == sample.epoch {
                    return Ok(tracking);
                }
                jump = true;
                let initial = len(sub(v3(first.control), v3(p.control)));
                continuous = !o.lost && p.time >= o.mute && span <= 0.050
                    && first.line.is_some() == sample.line.is_some()
                    && len(sub(v3(sample.control), v3(first.control))) < 0.001
                    && angle(sample.rotation, first.rotation) < 0.025
                    && sampled_cut(p, first, age(first.stamp, p.stamp), initial) == CutEvidence::Confirmed;
                o.pending_cut = None;
            } else if let Some(PendingCut::FollowThrough(first, waited)) = o.pending_cut.as_mut() {
                if first.epoch == sample.epoch || *waited == Some(sample.epoch) {
                    return Ok(tracking);
                }
                let tail = len(sub(v3(sample.control), v3(first.control)));
                // Repeated stationary packets do not validate a jump.
                // Budget real time for follow-through on fast render loops.
                // Nothing hits until a distinct, aligned follow-through passes
                // follows_cut including its distance and tracking bounds.
                if !o.lost && tail < 0.001 && age(sample.stamp, first.stamp) <= 0.040
                    && span <= 0.060 && first.line.is_some() == sample.line.is_some()
                    && angle(sample.rotation, first.rotation) < 0.025
                {
                    *waited = Some(sample.epoch);
                    if trace() {
                        log!("[melee-trace] waiting through a repeated grip position\n");
                    }
                    return Ok(tracking);
                }
                jump = true;
                continuous = !o.lost && (waited.is_none() || tail >= 0.060) && follows_cut(p, first, &sample, span);
                if trace() {
                    log!("[melee-trace] follow-through: lead {:.3}, tail {:.3}, span {span:.3}, accepted {continuous}\n",
                        len(sub(v3(first.control), v3(p.control))), len(sub(v3(sample.control), v3(first.control))));
                }
                o.pending_cut = None;
            } else if jump {
                continuous = continuous_cut(o, &sample, span, moved);
                if !continuous && !o.lost && p.time >= o.mute {
                    match sampled_cut(p, &sample, span, moved) {
                        CutEvidence::Confirmed => {
                            continuous = true;
                            if trace() {
                                log!("[melee-trace] katana crossing verified by intermediate XR grip\n");
                            }
                        }
                        CutEvidence::AwaitEndpoint => {
                            o.pending_cut = Some(PendingCut::Endpoint(sample));
                            return Ok(tracking);
                        }
                        CutEvidence::Invalid => {}
                    }
                }
                if !continuous && !o.lost && p.time >= o.mute && span <= 0.05
                    && moved <= super::blade::swipe::tracked_limit(span)
                    && p.line.is_some() == sample.line.is_some()
                {
                    // Leave both geometry and clock at the last trusted sample.
                    o.pending_cut = Some(PendingCut::FollowThrough(sample, None));
                    return Ok(tracking);
                }
            }
        }
        let bad_track = span > 0.1 || changed || (jump && !continuous);
        if trace() && katana && jump {
            log!("[melee-trace] fast sample {moved:.3} m in {span:.3} s, continuous {continuous}, rejected {}\n", bad_track || origin_jump);
        }
        if bad_track || origin_jump {
            leap_reset = leap_move && origin_jump && !bad_track;
            // A first-impact hitch can leave the same resting grip in place
            // for more than 100 ms. Discard the whole gap in all cases. On
            // the same tracked origin and a stationary grip the next valid
            // stroke can start at this sample without a cascading jump mute.
            settled_reset = katana && !origin_jump && !changed && p.line.is_some() == sample.line.is_some()
                && s.ordinary.as_ref().is_some_and(|o| !o.lost && p.time >= o.mute)
                && super::blade::swipe::rest_after_hitch(span, moved, angle(sample.rotation, p.rotation));
            jump_reset = bad_track && !origin_jump && !settled_reset;
            if jump_reset {
                if let Some(n) = fast_told(1) {
                    log!(
                        "[melee-swing] the weapon hand's tracking jumped or paused ({:.0} ms since its last sample): the stroke starts over, muted 0.05 s, armed (MEL-38; {n} this launch)\n",
                        span * 1000.0
                    );
                }
            }
            s.ordinary = None;
            previous = None;
        } else if moved > TELEPORT.max(span * 15.0) {
            if let Some(n) = fast_told(0) {
                log!(
                    "[melee-swing] a {:.1} m/s move of the weapon hand kept as a stroke, past r112's jump limit (MEL-38; {n} this launch)\n",
                    moved / span.max(0.001)
                );
            }
        }
    }
    s.ordinary_clock = clock;
    let (Some(o), Some(mut previous)) = (s.ordinary.as_mut(), previous) else {
        s.ordinary = Some(Ordinary {
            pending_cut: None,
            sample: sample.clone(),
            geometry: sample.clone(),
            history: vec![sample],
            mute: if leap_reset || settled_reset {
                clock
            } else if jump_reset {
                clock + JUMP_MUTE
            } else {
                clock + EQUIP_MUTE
            },
            armed: leap_reset || settled_reset || jump_reset,
            sound_armed: leap_reset || settled_reset || jump_reset,
            last_begin: -10.0,
            last_sound: -10.0,
            quiet: None,
            direction: None,
            strong: false,
            episode: false,
            began_on_hit: false,
            peak: 0.0,
            live_until: -1.0,
            repeat_age: 0.0,
            lost: false,
        });
        return Ok(tracking);
    };
    if previous.line.is_some() != sample.line.is_some() {
        // a change of grip is not motion: the stroke and the mute kept
        o.history.clear();
        previous = sample.clone();
        o.geometry = sample.clone();
    }
    if repeated && !o.history.is_empty() {
        let last = o.history.len() - 1;
        o.history[last] = sample.clone();
    } else {
        o.history.push(sample.clone());
    }
    while o.history.len() > 1 && clock - o.history[0].time > 0.18 {
        o.history.remove(0);
    }
    // For katanas use the Mantis rotation contribution, bounded by the solved pose.
    let (mut speed, mut velocity) = (0.0f64, [0.0; 3]);
    let second_last = o.history.len().checked_sub(2).map(|i| o.history[i].id);
    let extra = if repeated { o.repeat_age } else { 0.0 };
    let lever = (reach * 0.5).max(0.10);
    let sword = super::blade::sword(weapon);
    let min_travel = if katana || sample.hammer.is_some() { 0.003 } else if sword { super::blade::swipe::HAND_SAMPLE } else { 0.05 };
    for old in &o.history {
        let seconds = clock - old.time;
        if seconds >= 0.004 && (seconds <= 0.05 || Some(old.id) == second_last) {
            let travel = stroke_distance(&sample, old, lever, katana);
            let value = travel / (seconds + extra);
            // a one-sample twitch rejected by its excursion, a short real stroke not averaged over standing still
            if travel >= min_travel && value > speed {
                speed = value;
                velocity = sub(v3(sample.control), v3(old.control));
                if sample.hammer.is_some() {
                    velocity = hammer_drive(&sample, old);
                } else if katana || (sample.line.is_some() && len(velocity) < 0.005) {
                    velocity = solved_motion(&sample, old);
                }
            }
        }
    }
    // A fast reversal can occur entirely inside the 50 ms velocity history.
    // Use the current hand direction for swords and during time dilation.
    let slowed = super::melee_slow::slowed().is_some();
    if (sword || slowed || sample.hammer.is_some()) && !repeated && span >= 0.004 {
        let travel = stroke_distance(&sample, &previous, lever, katana);
        if travel >= min_travel && travel / span >= SWING_SPEED {
            velocity = sub(v3(sample.control), v3(previous.control));
            if sample.hammer.is_some() {
                velocity = hammer_drive(&sample, &previous);
            } else if katana || (sample.line.is_some() && len(velocity) < 0.005) {
                velocity = solved_motion(&sample, &previous);
            }
            speed = speed.max(travel / span);
        }
    }
    let recovery = super::vr_perks::melee_cooldown_mult().clamp(0.1,1.0);
    let can_rearm = if sample.hammer.is_some() {
        let recent = o.history.iter().rev().take_while(|p| clock-p.time <= 0.05);
        !repeated && clock - o.last_begin >= super::blade::swipe::RETURN_SECONDS * recovery &&
            recent.filter(|p| p.time >= o.last_begin).any(|p| {
                let drive = hammer_drive(&sample,p);
                len(drive) >= 0.028 && dot(drive,velocity) > 0.5 * len(drive) * len(velocity)
            })
    } else if sword {
        clock - o.last_begin >= super::blade::swipe::RETURN_SECONDS
    } else {
        super::gesture_time::rearmed((clock - o.last_begin) / recovery, slowed)
    };
    if speed < REARM_SPEED {
        let q = *o.quiet.get_or_insert(clock);
        if clock - q >= 0.06 {
            (o.armed, o.sound_armed) = (true, true);
        }
    } else {
        o.quiet = None;
        if let Some(dir) = o.direction {
            if dot(velocity, dir) < -0.2 * len(velocity) * len(dir) && can_rearm {
                (o.armed, o.sound_armed) = (true, true);
            }
        }
    }
    if clock >= o.mute && speed >= SWING_SPEED && o.armed && can_rearm {
        let vel_strong = if speed >= 4.2 && super::vr_perks::any_velocity_strong_enabled() {
            let is_knife = super::lobby_rtti::call(weapon, "WeaponHasTag", &[super::lobby_rtti::A::Name(CName::hashed("Throwable").0)])
                .is_some_and(|o| super::lobby_rtti::Val::of(&o).bool());
            let is_blunt = !is_knife && super::blade::kind(weapon) == 0;
            super::vr_perks::velocity_strong_attack(speed, is_blunt, is_knife)
        } else {
            false
        };
        o.strong = weapon_trigger() || super::melee::post_leap_strong(player) || vel_strong || speed >= super::melee::MELEE_PUSHBACK_SPEED;
        (o.episode, o.began_on_hit, o.peak) = (true, false, speed);
        (o.armed, o.last_begin, o.direction) = (false, clock, Some(velocity));
    }
    if o.episode && speed >= SWING_SPEED {
        o.live_until = clock + 0.06;
        o.peak = o.peak.max(speed);
    }
    // the air's sound is the physical stroke's: one whoosh a stroke or reversal
    if clock >= o.mute && speed >= WHOOSH_SPEED && o.sound_armed && clock - o.last_sound >= 0.12 {
        super::melee::whoosh(weapon, speed >= FAST_SPEED, weapon_trigger());
        (o.sound_armed, o.last_sound) = (false, clock);
    }
    let active = o.episode && clock <= o.live_until && !super::vr_perks::finisher_action_active();
    if trace() && (speed >= REARM_SPEED || active) {
        log!("[melee-trace] stroke: speed {speed:.2} m/s, armed {}, episode {}, active {active}, peak {:.2}\n", o.armed, o.episode, o.peak);
    }
    if !active {
        o.episode = false;
    }
    if !repeated {
        o.repeat_age = 0.0;
    }
    let short = !repeated && clock >= o.mute && controller_travel(&sample, &previous, reach) > 0.0015;
    let motion = tracked_world_motion(&sample, &previous);
    // MEL-02 (r71): a blade moved tip first is a thrust (its boxes kept off people a moment, melee_collide.rs)
    if !repeated {
        super::melee_collide::note_motion(weapon, motion, span, f3);
    }
    o_sweep(o, player, weapon, &sample, f3, reach, active, short, motion, if repeated { dt } else { span }, speed);
    o.lost = false;
    o.sample = sample;
    Ok(tracking)
}

// physical_throw.lua
const AIM_PITCH_HAND: f64 = 0.2;
const AIM_YAW_HAND: f64 = 0.35;
const AIM_STILL: f64 = 1.0;
const LAUNCH_BASE: f64 = 10.0;
const LAUNCH_PER_HAND: f64 = 5.0;
const LAUNCH_MIN: f64 = 10.0;
const LAUNCH_MAX: f64 = 45.0;
fn heading(v: V3) -> f64 {
    v[0].atan2(-v[2])
}
fn pitch(v: V3) -> f64 {
    (v[1] / len(v).max(1e-6)).clamp(-1.0, 1.0).asin()
}
fn wrap(a: f64) -> f64 {
    (a + std::f64::consts::PI).rem_euclid(2.0 * std::f64::consts::PI) - std::f64::consts::PI
}
fn flat(v: V3) -> f64 {
    (v[0] * v[0] + v[2] * v[2]).sqrt() / len(v).max(1e-6)
}
fn along(yaw: f64, p: f64) -> V3 {
    [yaw.sin() * p.cos(), p.sin(), -yaw.cos() * p.cos()]
}
/// Tracking space (Y up, -Z forward) to the world by the body's heading `b` (x, y).
fn world(v: V3, b: V4) -> V4 {
    let (bx, by) = (f64::from(b[0]), f64::from(b[1]));
    v4w([bx * v[0] + by * v[2], by * v[0] - bx * v[2], v[1]], 0.0)
}
fn aimed(d: V3, gaze: Option<V3>) -> (V3, V3) {
    let Some(gaze) = gaze.filter(|g| len(*g) >= 0.5) else { return (d, d) };
    let gaze_yaw = if flat(gaze) > 0.2 { heading(gaze) } else { heading(d) };
    let own = if flat(d) > 0.35 { heading(d) } else { gaze_yaw };
    let off = wrap(own - gaze_yaw).abs();
    let (window, fade) = (30f64.to_radians(), 60f64.to_radians());
    let share = if off <= window { AIM_YAW_HAND } else { AIM_YAW_HAND + (1.0 - AIM_YAW_HAND) * ((off - window) / (fade - window)).min(1.0) };
    let p = pitch(gaze) + AIM_PITCH_HAND * (pitch(d) - pitch(gaze));
    (along(gaze_yaw + wrap(own - gaze_yaw) * share, p), along(own, p))
}
fn throw_reset(s: &mut State, player: &Handle) {
    s.throw = None;
    if !player.is_null() {
        super::melee_throw::cancel();
    }
}
/// physical_throw.lua's M.update; true while the throw owns the weapon (no melee swing then).
fn throw_update(s: &mut State, dt: f64, player: &Handle, weapon: &Handle) -> R<bool> {
    // MEL-20 (r80): the throw let go of followed to its launch (the log says where it stopped)
    super::melee_throw::watch(player);
    let ready = !player.is_null() && !weapon.is_null() && super::melee_throw::ready(player, weapon);
    // MEL-22 (r82): a throw tried (the other hand's trigger and this hand's grip held) with a throwable weapon in hand
    // that is not ready for 0.3 s: why, told when the reason changes (the first 12 of a player)
    if ready {
        (s.trying_since, s.not_ready_said) = (None, None);
    } else if !player.is_null() && !weapon.is_null() && !paused() {
        let trying = native_frame("VRMeleeThrowFrame").filter(|f| f.len() >= 4).map(|f| f[2][2] >= 0.5 && f[2][3] >= 0.65);
        match trying {
            Some(true) => {
                let now = super::melee::real_time();
                let since = *s.trying_since.get_or_insert(now);
                if now - since >= 0.3 {
                    if let Some(why) = super::melee_throw::not_ready_why(player, weapon) {
                        if s.not_ready_said.as_deref() != Some(&why) {
                            s.not_ready_told += 1;
                            if s.not_ready_told <= 12 {
                                log!("[melee-throw] a throw tried with the knife in hand (trigger and grip held) is not ready: {why} (MEL-22)\n");
                            }
                            s.not_ready_said = Some(why);
                        }
                    }
                }
            }
            Some(false) => s.trying_since = None,
            None => {
                // no frame from the throwing hand (a menu, the vehicle, the head-aimed mode, the hand's tracking) for 2 s
                // with a throwable weapon in hand: said once a player
                let now = super::melee::real_time();
                let since = *s.trying_since.get_or_insert(now);
                const NO_FRAME: &str = "no frame from the throwing hand (a menu, a vehicle, the head-aimed mode, or its tracking lost)";
                if now - since >= 2.0 && s.not_ready_said.as_deref() != Some(NO_FRAME) && super::melee_throw::not_ready_why(player, weapon).is_some() {
                    s.not_ready_told += 1;
                    if s.not_ready_told <= 12 {
                        log!("[melee-throw] the knife is in hand and the throw has {NO_FRAME} for 2 s (MEL-22)\n");
                    }
                    s.not_ready_said = Some(NO_FRAME.into());
                }
            }
        }
    }
    if !ready || dt <= 0.0 || dt > 0.1 || paused() {
        // MEL-20 (r80): a throw let go of and not launched yet is kept for its 0.30 s -- the machine leaving its aim
        // (MeleeWeapon 9) on the way to the throw no longer takes the throw back before the throw state reads it
        if !player.is_null() && !weapon.is_null() && super::melee_throw::pending(weapon) {
            s.throw = None;
            return Ok(true);
        }
        throw_reset(s, player);
        return Ok(!player.is_null() && super::melee_throw::recovering(weapon));
    }
    let Some(frame) = native_frame("VRMeleeThrowFrame").filter(|f| f.len() >= 4) else {
        throw_reset(s, player);
        return Ok(true);
    };
    let (hd, p, b) = (frame[0], v3(frame[1]), frame[2]);
    let (gaze_now, eye_now) = (frame.get(4).copied(), frame.get(5).copied());
    let key = entity_hash(weapon).unwrap_or(0);
    let new = s.throw.as_ref().is_none_or(|t| t.key != key || t.origin != hd[2]);
    if new {
        s.throw = Some(Throw { key, origin: hd[2], seq: hd[1], stamp: hd[0], p, down: b[3] > 0.35, held: false, started: hd[0], history: Vec::new(), aims: Vec::new() });
        return Ok(false);
    }
    let Some(t) = s.throw.as_mut() else { return Ok(true) };
    if hd[1] != t.seq {
        let span = age(hd[0], t.stamp);
        if span > 0.1 || len(sub(p, t.p)) > 0.45f64.max(span * 16.0) {
            throw_reset(s, player);
            return Ok(true);
        }
        let moved = if span > 0.0 { len(sub(p, t.p)) / span } else { 0.0 };
        (t.seq, t.stamp, t.p) = (hd[1], hd[0], p);
        if t.held {
            if moved < AIM_STILL {
                t.aims.push(ThrowAim { t: hd[0], gaze: gaze_now, eye: eye_now });
                if t.aims.len() > 128 {
                    t.aims.remove(0);
                }
            }
            t.history.push((p, hd[0]));
            while t.history.len() > 1 && age(hd[0], t.history[0].1) > 0.20 {
                t.history.remove(0);
            }
        }
    }
    let down = (t.down && b[3] > 0.35) || (!t.down && b[3] >= 0.65);
    let releasing = !down && t.down && t.held;
    if down && !t.down {
        (t.held, t.started) = (true, hd[0]);
        t.history = vec![(p, hd[0])];
        t.aims = vec![ThrowAim { t: hd[0], gaze: gaze_now, eye: eye_now }];
    } else if !down && t.down && t.held {
        t.held = false;
        let (mut best, mut velocity, mut began) = (0.0f64, None::<V3>, hd[0]);
        for (i, finish) in t.history.iter().enumerate() {
            let recency = age(hd[0], finish.1);
            if recency > 0.10 {
                continue;
            }
            for start in &t.history[i.saturating_sub(6)..i] {
                let seconds = age(finish.1, start.1);
                if (0.02..=0.065).contains(&seconds) {
                    let delta = sub(finish.0, start.0);
                    let travel = len(delta);
                    let speed = travel / seconds;
                    let score = speed * (1.0 - 0.25 * recency / 0.10);
                    if travel >= 0.035 && speed <= 16.0 && score > best {
                        (best, velocity, began) = (score, Some(scaled(delta, 1.0 / seconds)), start.1);
                    }
                }
            }
        }
        let speed = velocity.map(len).unwrap_or(0.0);
        let mut aim = t.aims.first();
        for a in &t.aims {
            if age(began, a.t) < 60.0 {
                aim = Some(a);
            }
        }
        let gaze = aim.and_then(|a| a.gaze).or(gaze_now).map(v3);
        let eye = aim.and_then(|a| a.eye).or(eye_now).map(v3);
        let base = if speed >= 0.7 { scaled(velocity.unwrap_or_default(), 1.0 / speed) } else { v3(frame[3]) };
        let (direction, own) = aimed(base, gaze);
        let look = match gaze.filter(|g| len(*g) > 0.5) {
            Some(g) => world(g, b),
            None => world(direction, b),
        };
        let eye_offset = eye.map(|e| world(sub(e, p), b)).unwrap_or([0.0; 4]);
        let launch = (LAUNCH_BASE + speed * LAUNCH_PER_HAND).clamp(LAUNCH_MIN, LAUNCH_MAX);
        if age(hd[0], t.started) >= 0.04 {
            let (dw, ow) = (world(direction, b), world(own, b));
            let accepted = super::melee_throw::release(player, weapon, v3(dw), f64::from(launch as f32), f64::from(speed as f32), v3(ow), v3(look), v3(eye_offset));
            // LOG-02 (r101): a released throw only with the launcher's DEBUG; a rejected one always
            if !accepted || cvr_host::log::verbose() {
                log!("[CyberpunkVRPort_Weapon] throw: {} (hand {speed:.2} m/s, launch {launch:.1} m/s) from Rust\n", if accepted { "released" } else { "rejected" });
            }
        }
        t.history.clear();
    }
    t.down = down;
    // aiming a throwable item is also a melee state: the input reserved only for an armed throw, its release frame or
    // a pending transition
    let held = t.held;
    Ok(held || releasing || super::melee_throw::pending(weapon))
}

static LEFT_THE_WORLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub(in crate::mechanics) fn let_go_of_the_world(after_load: bool) {
    let release = || {
        let strokes = super::melee::session_end();
        let blade = super::blade::session_end();
        let notes = super::melee_force::session_end();
        super::melee_nudge::reset();
        super::melee_flinch::reset();
        let cells = super::menu_wheel::session_end();
        super::reload::session_end();
        (strokes, blade, notes, cells)
    };
    if !after_load {
        let (strokes, blade, notes, cells) = release();
        LEFT_THE_WORLD.store(true, std::sync::atomic::Ordering::Relaxed);
        log!(
            "[mechanics] V leaves the world (a load, a death's reload or the main menu): the melee strokes, the blade's notes and the weapon wheel's items let go of while it still stands: strokes {}, blade entries {blade}, stroke notes {notes}, wheel cells {cells} (MEL-33)\n",
            if strokes { "held" } else { "none" }
        );
        return;
    }
    let ((strokes, blade, notes, cells), kept) = red4ext_abi::handle::keep_last_references(release);
    log!(
        "[mechanics] a new player with no leave of the old one seen: the old world's melee strokes, blade notes and weapon wheel items let go of now, {kept} of their objects kept, not deleted (strokes {}, blade entries {blade}, stroke notes {notes}, wheel cells {cells}) (MEL-33)\n",
        if strokes { "held" } else { "none" }
    );
}

fn combat_frame(s: &mut State, dt: f64) -> R<()> {
    let mut pl = Handle::null();
    // SAFETY: GetPlayer(GameInstance) into a handle of ours.
    unsafe { crate::anim_lookup::get_player(&mut pl) };
    if !pl.is_null() && s.player != pl.instance as usize {
        if s.player != 0 {
            s.loads += 1;
            // MEL-33 (r94): the old world's objects, if its leave was not seen (before the resets below let go of any)
            if !LEFT_THE_WORLD.swap(false, std::sync::atomic::Ordering::Relaxed) {
                let_go_of_the_world(true);
            }
            s.throw = None;
            s.hands = [None, None];
            s.previous_stamp = None;
            s.ordinary = None;
            s.cached_id = None;
            s.classified = false;
            (s.trying_since, s.not_ready_said, s.not_ready_told) = (None, None, 0);
            super::melee_collide::player_changed();
            super::melee_throw::player_changed();
            super::melee_nudge::reset();
            // CAM-04 (r86): the dead-body notes and lines, and the view's hold
            super::melee_force::player_changed();
            log!("[CyberpunkVRPort_Weapon] a new player (load {} of this launch): the swings and the throw start over (MEL-22)\n", s.loads);
        }
        LEFT_THE_WORLD.store(false, std::sync::atomic::Ordering::Relaxed);
        s.player = pl.instance as usize;
    }
    // the frame's one GetActiveWeapon (mechanics.rs frame_active_weapon: weapon::tick asked it already), the physical
    // blade put in its place below
    let wpn = if pl.is_null() { Handle::null() } else { super::frame_active_weapon(&pl).unwrap_or_else(|_| Handle::null()) };
    let mut wpn = wpn;
    if !pl.is_null() {
        let held = super::blade::physical_weapon(&pl);
        if !held.is_null() && super::blade::kind(&held) > 0 {
            wpn = held;
        }
    }
    if !pl.is_null() {
        super::melee::tick_post_leap(&pl);
    }
    // MEL-36 (r110): the deflect dot while blocking
    super::deflect_aim::tick(&pl, paused());
    if !pl.is_null() && !paused() && native::<bool>("VRCyberwareChordTake", &[]) == Some(true) {
        super::cyberware::activate_iconic(&pl);
    }
    let k = kind(s, &wpn, &pl);
    native::<()>("VRCyberwareSelect", &[Value::Int32(input_kind(s))]);
    hand_equipment(&pl);
    let throwing = throw_update(s, dt, &pl, &wpn)?;
    let mut blade_frame = false;
    if k != 0 {
        cyber_update(s, dt, &pl, &wpn, k)?;
    } else if input_kind(s) == 5 && !throwing {
        s.firearm_bash = None;
        let pos = m::<V4>(&wpn, "GetWorldPosition", &[])?;
        let fwd = super::melee::direction(&wpn);
        let origin = v3(m::<V4>(&pl, "GetWorldPosition", &[])?);
        // MEL-02 (r71): the weapon's boxes may meet people; while one holds it the strike sweeps where the hand is
        let (strike_pos, strike_fwd) = super::melee_collide::frame(&wpn, pos, fwd);
        // Both the hammer head and katana follow the rendered entity, including during a physical catch.
        let (strike_pos, strike_fwd) = if super::blade::katana(&wpn) || super::blade::hammer(&wpn) { (pos, fwd) } else { (strike_pos, strike_fwd) };
        let tracking = ordinary_update(s, dt, &pl, &wpn, strike_pos, strike_fwd, origin)?;
        blade_frame = true;
        super::blade::pose_update(dt, &pl, &wpn, pos, fwd, tracking);
    } else if s.classified && k == 0 && !wpn.is_null() && !throwing && !super::gun_flight::active_is_loose(&wpn) {
        firearm_bash_update(s, dt, &pl, &wpn);
    } else {
        s.firearm_bash = None;
    }
    if !blade_frame {
        super::blade::pose_reset();
    }
    // MEL-02 (r71): no ordinary melee weapon this frame: nothing asked of the physics hands
    if !blade_frame {
        super::melee_collide::idle();
    }
    if !s.reported && !pl.is_null() {
        s.reported = true;
        cvr_host::vlog!("[mechanics] weapon combat: from Rust (kind {k}, input kind {}, throwing {throwing})\n", input_kind(s));
    }
    Ok(())
}

/// Item #13 — Physical firearm melee strikes (pistol whip, revolver bash, rifle/shotgun buttstroke).
/// Uses the firearm's actual buttstock-to-muzzle segment swept against living non-friendly NPC hitshapes
/// (zero button emulation) and dispatches native `QuickMelee` `Attack_GameEffect` damage + guaranteed Stagger stun.
fn firearm_bash_update(s: &mut State, dt: f64, pl: &Handle, wpn: &Handle) {
    if dt <= 0.0 || dt > 0.1 || paused() || super::holster::holster_intent_active(0.35) {
        return;
    }
    let Some(key) = entity_hash(wpn) else { return };
    let Ok(wp4) = m::<V4>(wpn, "GetWorldPosition", &[]) else { return };
    let Ok(wq4) = m::<V4>(wpn, "GetWorldOrientation", &[]) else { return };
    let Ok(po4) = m::<V4>(pl, "GetWorldPosition", &[]) else { return };
    let wp = v3(wp4);
    let po = v3(po4);
    let wq = super::belt::f4(wq4);
    let need_init = s.firearm_bash.as_ref().is_none_or(|b| b.key != key);
    if need_init {
        let (min_y, max_y) = super::hand_collision::weapon_parts(wpn)
            .map(|(parts, _)| {
                let lo = parts.iter().map(|b| f64::from(b[2])).fold(f64::INFINITY, f64::min);
                let hi = parts.iter().map(|b| f64::from(b[3])).fold(f64::NEG_INFINITY, f64::max);
                if lo.is_finite() && hi.is_finite() && hi > lo {
                    (lo.min(-0.06), hi.max(0.22))
                } else {
                    (-0.08, 0.25)
                }
            })
            .unwrap_or((-0.08, 0.25));
        let a = add3(wp, super::belt::qrot(wq, [0.0, min_y, 0.01]));
        let b = add3(wp, super::belt::qrot(wq, [0.0, max_y, 0.02]));
        s.firearm_bash = Some(FirearmBash {
            key,
            min_y,
            max_y,
            prev_a: a,
            prev_b: b,
            history: vec![(0.0, sub(a, po), sub(b, po))],
            mute_until: 0.45,
            armed: true,
            quiet_since: None,
            last_dir: None,
            last_hit_npc: std::collections::HashMap::new(),
            clock: 0.0,
        });
        return;
    }
    let Some(b) = s.firearm_bash.as_mut() else { return };
    b.clock += dt;
    let cur_a = add3(wp, super::belt::qrot(wq, [0.0, b.min_y, 0.01]));
    let cur_b = add3(wp, super::belt::qrot(wq, [0.0, b.max_y, 0.02]));
    let rel_a = sub(cur_a, po);
    let rel_b = sub(cur_b, po);
    // Teleport / respawn guard
    if len(sub(cur_a, b.prev_a)) > 0.65 && len(sub(cur_b, b.prev_b)) > 0.65 {
        b.prev_a = cur_a;
        b.prev_b = cur_b;
        b.history.clear();
        b.history.push((b.clock, rel_a, rel_b));
        return;
    }
    b.history.push((b.clock, rel_a, rel_b));
    while b.history.len() > 2 && b.clock - b.history[0].0 > 0.09 {
        b.history.remove(0);
    }
    let (mut speed, mut vel) = (0.0f64, [0.0; 3]);
    for &(ot, oa, ob) in &b.history {
        let span = b.clock - ot;
        if span >= 0.012 && span <= 0.085 {
            let da = sub(rel_a, oa);
            let db = sub(rel_b, ob);
            let la = len(da);
            let lb = len(db);
            let (best_d, best_l) = if lb >= la { (db, lb) } else { (da, la) };
            let v = best_l / span;
            if best_l >= 0.045 && v > speed {
                speed = v;
                vel = scaled(best_d, 1.0 / span);
            }
        }
    }
    const BASH_SPEED: f64 = 2.0;
    const BASH_REARM: f64 = 0.85;
    let clock = b.clock;
    if speed < BASH_REARM {
        let q = *b.quiet_since.get_or_insert(clock);
        if clock - q >= 0.05 && clock >= b.mute_until {
            b.armed = true;
        }
    } else {
        b.quiet_since = None;
        if clock >= b.mute_until {
            if let Some(prev_dir) = b.last_dir {
                if dot(vel, prev_dir) < -0.25 * len(vel) * len(prev_dir) {
                    b.armed = true;
                }
            }
        }
    }
    b.last_hit_npc.retain(|_, &mut t| clock - t < 1.5);
    if clock >= b.mute_until && speed >= BASH_SPEED && b.armed {
        let prev_a = b.prev_a;
        let prev_b = b.prev_b;
        let hit = super::melee::sweep_npc_hit(pl, prev_a, prev_b, cur_a, cur_b, 0.045, 2.6, |id| {
            b.last_hit_npc.get(&id).is_some_and(|&t| clock - t < FIREARM_BASH_COOLDOWN)
        });
        if let Some((npc, npc_id, hit_pos, _hn, body_part, _is_leg)) = hit {
            b.armed = false;
            b.mute_until = clock + FIREARM_BASH_COOLDOWN;
            b.last_dir = Some(vel);
            b.last_hit_npc.insert(npc_id, clock);
            let two_hand = native::<bool>("GetVRTwoHandActive", &[]) == Some(true);
            let hit_hands = if two_hand {
                3
            // SAFETY: reads the active handedness flag.
            } else if unsafe { cvr_rig::vrik::weapon_arm::cvr_anim_weapon_in_left_hand() } {
                1
            } else {
                2
            };
            let ok = super::melee::firearm_impact_attack(pl, wpn, &npc, hit_pos, vel, body_part, true, false, hit_hands);
            cvr_host::vlog!(
                "[FirearmMelee] bash hit npc={npc_id} clock={clock:.3} mute_until={:.3} part={body_part} speed={speed:.2} m/s hands={hit_hands} started={ok}\n",
                b.mute_until
            );
        }
    }
    b.prev_a = cur_a;
    b.prev_b = cur_b;
}

fn add3(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// The mod's combatFrame after the weapon frame, every frame.
pub(in crate::mechanics) fn tick(dt: f32) {
    let mut guard = STATE.lock().unwrap_or_else(|p| p.into_inner());
    let s = guard.get_or_insert_with(|| State {
        cached_id: None,
        cached_kind: 0,
        cached_ordinary: false,
        hands: [None, None],
        previous_stamp: None,
        real_clock: 0.0,
        ordinary: None,
        ordinary_clock: 0.0,
        firearm_bash: None,
        sample_ids: 0,
        throw: None,
        errors: Vec::new(),
        reported: false,
        classified: false,
        player: 0,
        loads: 0,
        trying_since: None,
        not_ready_said: None,
        not_ready_told: 0,
    });
    crate::blade_mesh::poll();
    super::blade::tick();
    // MNT-04 (r75): the game's block, for the Mantis Blades' rig.
    super::cyberware::mantis_block_tick();
    if let Err(e) = combat_frame(s, f64::from(dt)) {
        super::blade::pose_reset();
        if !s.errors.contains(&e) {
            log!("[CyberpunkVRPort_Weapon] cyberware combat: {e} (from Rust)\n");
            s.errors.push(e);
        }
    }
}

#[cfg(test)]
mod fast_cut_tests {
    use super::*;

    // Relative timestamps and lateral grip coordinates from the 90 Hz
    // Sandevistan replay. Each slot is a real packet, newest first.
    fn corroborated(samples: &[(f32, [f32; 3])]) -> bool {
        let mut trail = [(-1.0, [0.0; 3]); 6];
        trail[..samples.len()].copy_from_slice(samples);
        recorded_midpoint([0.44, 0., 0.], [-0.88, 0., 0.], 57., 75., 0.018, 0.88, trail)
    }

    #[test]
    fn early_publication_needs_a_recent_start_and_real_midpoint() {
        let start = (48., [0.44, 0., 0.]);
        let middle = (70., [-0.05, 0., 0.]);
        let parked = (59., [0.44, 0., 0.]);
        assert!(corroborated(&[middle, parked, start]));
        assert!(!corroborated(&[parked, start]));
        assert!(!corroborated(&[middle, parked]));
        assert!(!corroborated(&[middle, (35., start.1)]));
    }

    #[test]
    fn game_stamp_preceding_the_xr_endpoint_needs_the_whole_tracked_arc() {
        // Kerenzikov replay. The game stamped frames at 31 and 39 ms,
        // but the controller traversed the arc between 23 and 45 ms.
        let start = (23., [-0.44, 0., 0.]);
        let middle = (34., [0.05, 0., 0.]);
        let end = (45., [0.44, 0., 0.]);
        let valid = |samples: &[(f32, [f32; 3])]| {
            let mut trail = [(-1.0, [0.0; 3]); 6];
            trail[..samples.len()].copy_from_slice(samples);
            recorded_midpoint([-0.44, 0., 0.], [0.88, 0., 0.], 31., 39., 0.008, 0.88, trail)
        };
        assert!(!valid(&[end, start]));
        assert!(!valid(&[end, middle]));
        assert!(!valid(&[middle, start]));
        assert!(!valid(&[(55., end.1), middle, start]));
        assert!(!valid(&[(45., [0.30, 0., 0.]), middle, start]));
        assert!(!valid(&[end, (34., [0.05, 0.3, 0.]), start]));
        assert!(!valid(&[end, (35., [0.05, 0.3, 0.]), middle, start]));
        assert!(!valid(&[end, (34., middle.1), (32., start.1)]));
        assert!(valid(&[end, middle, start]));
    }

    #[test]
    fn a_later_stationary_packet_does_not_hide_the_matching_endpoint() {
        // Kerenzikov capture. The game sampled the end at 45 ms, while
        // the newest XR history entry was still the midpoint at 41 ms.
        let valid = |trail| recorded_midpoint([0.44, 0., 0.], [-0.88, 0., 0.], 36., 45., 0.009, 0.88, trail);
        let start = (31., [0.44, 0., 0.]);
        let middle = (41., [-0.05, 0., 0.]);
        let end = (52., [-0.44, 0., 0.]);
        let repeat = (63., end.1);
        let blank = (-1., [0.; 3]);
        let may_wait = |pt| late_midpoint([0.44, 0., 0.], [-0.88, 0., 0.], 45., pt);
        assert!(may_wait(middle));
        assert!(!may_wait((20., middle.1)));
        assert!(!may_wait((41., [-0.05, 0.5, 0.])));
        assert!(!may_wait(start));
        assert!(!may_wait(end));
        assert!(!valid([middle, start, blank, blank, blank, blank]));
        assert!(!valid([repeat, start, blank, blank, blank, blank]));
        assert!(!valid([repeat, end, start, blank, blank, blank]));
        assert!(!valid([(63., start.1), end, middle, start, blank, blank]));
        assert!(valid([repeat, end, middle, start, blank, blank]));
    }

    #[test]
    fn off_axis_or_reversing_samples_cannot_validate_a_jump() {
        let start = (48., [0.44, 0., 0.]);
        assert!(!corroborated(&[(70., [-0.05, 0.3, 0.]), start]));
        assert!(!corroborated(&[(70., [-0.05, 0., 0.]), (61., [0.75, 0., 0.]), start]));
    }
}
