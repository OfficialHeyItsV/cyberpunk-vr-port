//! Melee force for the 2.50 edition.
//!
//! The port already strikes where the weapon touches (the game's own melee effect at the contact). What a stroke did
//! did not depend on how hard it was: the record's full damage at any speed (x1.5 from 6 m/s), the stock reaction,
//! no push, one pulse for every hit. Here, each with its switch in F10 > Controls > PHYSICAL MELEE
//! (cvr_settings::melee_force, this session only):
//! - the damage follows the stroke's speed (melee.rs's multiplier, through cvr_settings::melee_force::swing_factor);
//! - the reaction follows its force -- speed x the weapon's weight, more with both hands: a flinch, the game's impact,
//!   a stagger, a knockdown -- asked of the game's own selector (HitReactionComponent.GetReactionType with the
//!   attack's severity min and max set for the call), so the game's immunities, cooldowns, bosses, big enemies, blocks
//!   and parries stay as the game has them;
//! - queued pushes wait for the game to hand its reaction to physics. VRFall coordinates
//!   combat deaths. Knockouts keep their own animation and physics rules;
//! - the hit's pulse in the hand grows with the force.
//! Each VR attack is noted when melee.rs starts it (note_attack); the hit finds its note by the attack (across the
//! effect's copy, blade::same_attack) and its person -- or, MEL-08 (r73), when the attack the game hands back is not
//! known as the stroke's, by the person alone: the newest stroke on them within 0.35 s.
//! MEL-09 (r73): the hit's vibration stronger (cvr_settings::melee_force::pulse), times F10's strength slider. MEL-10
//! (r73): the pushes at half of r71's by default (a quarter as far), and a blow's push given once: a stroke going on
//! through the body its blow just took down does not push it again. MEL-15 (r77): half of that again (r76's saved push
//! read halved). MEL-16 (r77): a downed person (defeated, unconscious, incapacitated, not dead) is struck (downed()).
//! MEL-17 (r78): a dead body is struck too (corpse()); the game takes the hit without damage, so its sound and pulse
//! are given here at the strike (struck_corpse()).
use super::lobby_rtti::{self as rt, Val, A};
use super::menu_rt as r;
use crate::script_call::Value;
use crate::script_hooks::Call;
use cvr_settings::melee_force as mf;
use red4ext_abi::cname::CName;
use red4ext_abi::handle::Handle;
use std::sync::Mutex;

type V3 = [f64; 3];
type V4 = [f32; 4];

/// A VR melee attack started (melee.rs attack()).
struct Note {
    attack: Handle,
    at: f64,
    target: u64,
    side: i32,
    point: V3,
    motion: V3,
    /// MEL-04: the contact's own travel (point to point + along), un-normalised
    along: V3,
    speed: f64,
    weapon: &'static str,
    weight: f64,
    two: bool,
    implant: bool,
}
/// A body to push once it is a ragdoll.
struct Push {
    target: u64,
    point: V3,
    dir: V3,
    impulse: f64,
    from: f64,
    until: f64,
    why: &'static str,
}
#[derive(Default)]
struct State {
    notes: Vec<Note>,
    pushes: Vec<Push>,
    touched: Vec<(u64, f64)>,
    /// Each weapon entity's item type, once.
    kinds: Vec<(u64, &'static str)>,
    said: bool,
    hit_lines: u32,
    push_lines: u32,
    missed_lines: u32,
    /// MEL-05: the touches too slow to strike, logged (the first few), and when the last was counted.
    slow_lines: u32,
    last_slow: f64,
    /// MEL-06: the stroke's real way, noted by the reaction's hook for the same hit's StoreHitData.
    turn: Option<Turn>,
    turn_lines: u32,
    turn_said: bool,
    /// MEL-08: hits whose note was found by the person, logged (the first few).
    person_lines: u32,
    /// MEL-10: the bodies a blow took down (a push queued for them) and when; each stroke-through push (the body, when,
    /// how much) for a moment, so a blow's own push is given once.
    blown: Vec<(u64, f64)>,
    touch_pushes: Vec<(u64, f64, f64)>,
    undoubled_lines: u32,
    /// MEL-08 / MEL-10: the session's counts as last logged, and when.
    summary: [u64; 5],
    summary_at: f64,
    /// MEL-16: the strikes on a downed person, logged (the first few).
    downed_lines: u32,
    /// MEL-17: the strikes on a dead body, and the strokes that met one but crossed none of its hit shapes, logged.
    corpse_lines: u32,
    corpse_missed_lines: u32,
    /// MEL-27 (r84): V's place followed for a moment after each push on a dead body, and the moves told
    v_watch: Vec<VWatch>,
    v_lines: u32,
    /// MEL-27 (r84): the pushes on a dead body at V's feet left out, logged (the first few)
    feet_lines: u32,
    /// CAM-03 (r85): V's place followed after each strike on a dead body, and the strikes told
    s_watch: Vec<SWatch>,
    s_lines: u32,
}
#[derive(Clone, Copy)]
struct VWatch {
    t0: f64,
    v0: V3,
    dir: V3,
    dist: f64,
    height: f64,
    impulse: f64,
    most: f64,
    along: f64,
    back: f64,
}
const V_WATCH_SECS: f64 = 0.6;
const V_MOVED_M: f64 = 0.03;
const V_LINES: u32 = 16;
#[derive(Clone, Copy)]
struct SWatch {
    t0: f64,
    v0: V3,
    dir: V3,
    dist: f64,
    height: f64,
    most: f64,
    along: f64,
    back: f64,
    up: f64,
    down: f64,
}
const S_LINES: u32 = 24;
/// MEL-06: a hit's stroke and its record's way, for the reaction's turn (store_hit_data).
struct Turn {
    hrc: usize,
    at: f64,
    record: i32,
    stroke: i32,
    zone: i32,
}
// SAFETY: the handles are made, used and dropped on the game's main thread (the hooks, the mechanics' tick).
unsafe impl Send for State {}
static STATE: Mutex<Option<State>> = Mutex::new(None);
fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut g = STATE.lock().unwrap_or_else(|p| p.into_inner());
    f(g.get_or_insert_with(State::default))
}
/// How many hit and push lines a session logs (the first ones; the panel shows the last hit always).
const HIT_LINES: u32 = 60;
const PUSH_LINES: u32 = 40;

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn len(a: V3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn norm(a: V3) -> V3 {
    let l = len(a);
    if l > 1e-6 {
        [a[0] / l, a[1] / l, a[2] / l]
    } else {
        [0.0; 3]
    }
}
fn d3(v: V4) -> V3 {
    [f64::from(v[0]), f64::from(v[1]), f64::from(v[2])]
}
fn now() -> f64 {
    super::melee::sim_time()
}
fn native<T: crate::script_call::Ret>(name: &str, values: &[Value]) -> Option<T> {
    super::belt::native::<T>(name, values)
}
fn b(o: &Handle, name: &str) -> bool {
    !o.is_null() && r::b(o, name, &[])
}
fn sb(class: &str, name: &str, o: &Handle) -> bool {
    !o.is_null() && rt::static_call(class, name, &[A::H(o)]).is_some_and(|v| Val::of(&v).bool())
}

// ---------------------------------------------------------------- MEL-16: a downed person
/// MEL-16 (r77): melee.rs contacts() and blade sweep(): with the switch on, how `npc` is down but not dead -- defeated,
/// unconscious or incapacitated, the states the game's ScriptedPuppet.IsActive leaves out -- so the stroke that meets
/// them strikes them as one standing (before, it only pushed the body, and a downed enemy could not be finished);
/// None for anyone else.
pub(super) fn downed(npc: &Handle) -> Option<&'static str> {
    if !mf::downed_on() || !r::is_a(npc, "NPCPuppet") || b(npc, "IsDead") {
        return None;
    }
    if sb("ScriptedPuppet", "IsDefeated", npc) {
        Some("defeated")
    } else if sb("ScriptedPuppet", "IsUnconscious", npc) {
        Some("unconscious")
    } else if b(npc, "IsIncapacitated") {
        Some("incapacitated")
    } else {
        None
    }
}
/// MEL-16: a stroke struck a person who was down (`how`, from downed()); the first few logged.
pub(super) fn note_downed(how: &str) {
    let line = with(|s| {
        s.downed_lines += 1;
        s.downed_lines <= 10
    });
    if line {
        cvr_host::vlog!("[melee-force] struck a downed person ({how}) (MEL-16)\n");
    }
}

pub(super) fn corpse(npc: &Handle) -> bool {
    mf::corpses_on() && r::is_a(npc, "NPCPuppet") && b(npc, "IsDead") && !sb("GameObject", "IsFriendlyTowardsPlayer", npc)
}
/// MEL-17: a stroke struck a dead body (corpse()). The game takes the hit -- its blood, and a blade's cut may take a
/// limb -- but deals a dead body no damage, so no damage event confirms it (melee.rs confirm_hit): the hit's sound and
/// pulse are given here, by the stroke's force (its attack's note, just made). The first few logged.
pub(super) fn struck_corpse(pl: &Handle, weapon: &Handle, npc: &Handle) {
    let id = super::melee::entity_id(npc);
    let t = now();
    let attack = with(|s| s.notes.iter().rev().find(|n| n.target == id && within(t, n.at, BY_PERSON_SECS)).map(|n| n.attack.clone()));
    let Some(attack) = attack else { return };
    let pulsed = confirmed(pl, &attack, npc, 0.0);
    super::melee_sound::hit(weapon, npc, hit_force(&attack, npc));
    // CAM-03 (r85): the view held through the strike as through a round (with MEL-21's switch, shot_camera_hold.rs), and
    // V's place followed after it
    if mf::corpse_steady_on() {
        cvr_rig::vrik::shot_camera_hold::note_melee_hit();
    }
    let stroke = with(|s| s.notes.iter().rev().find(|n| n.target == id && within(t, n.at, BY_PERSON_SECS)).map(|n| (n.point, n.motion)));
    if let Some((point, motion)) = stroke {
        watch_strike_from(point, motion);
    }
    let line = with(|s| {
        s.corpse_lines += 1;
        s.corpse_lines <= 10
    });
    if line {
        cvr_host::vlog!("[melee-force] struck a dead body (MEL-17): the game takes the hit without damage; its sound and pulse (pulse {pulsed}) are the port's\n");
    }
}
/// CAM-04 (r86): A NEW PLAYER (a load, a death's reload; weapon_combat.rs's MEL-22 point). The strokes' notes, the
/// pushes queued and the bodies touched were the old world's: they go. The dead-body lines (MEL-17's strikes and misses,
/// MEL-27's pushes and feet, CAM-03's watch after a strike) are told again for this load: r85's play reached their caps
/// before V's death, so its log said nothing of the strikes after the reload. The view's hold starts over too.
/// MEL-33 (r94): the player leaves the world (a load): the strokes' notes (each holds its attack, and the attack its
/// weapon) let go of while that world still stands, not after the load (player_changed). How many.
pub(super) fn session_end() -> usize {
    let old = with(|s| core::mem::take(&mut s.notes));
    old.len()
}
pub(super) fn player_changed() {
    with(|s| {
        s.notes.clear();
        s.pushes.clear();
        s.touched.clear();
        s.blown.clear();
        s.touch_pushes.clear();
        s.v_watch.clear();
        s.s_watch.clear();
        (s.corpse_lines, s.corpse_missed_lines, s.feet_lines, s.v_lines, s.s_lines) = (0, 0, 0, 0, 0);
    });
    cvr_rig::vrik::shot_camera_hold::player_changed();
    // SLO-01 (r103): the slow-motion melee lines told again, its strokes forgotten
    super::melee_slow::player_changed();
    cvr_host::vlog!("[melee-force] a new player (a load): the strokes' notes start over, and the dead-body lines are told again (CAM-04)\n");
}
/// MEL-17: a stroke met a dead body but crossed none of its hit shapes (so it was not struck); the first few logged.
pub(super) fn corpse_missed(why: &str) {
    // CAM-04 (r86): the view held through it all the same (with MEL-21's switch, shot_camera_hold.rs)
    if mf::corpse_steady_on() {
        cvr_rig::vrik::shot_camera_hold::note_melee_touch();
    }
    let line = with(|s| {
        s.corpse_missed_lines += 1;
        s.corpse_missed_lines <= 10
    });
    if line {
        cvr_host::vlog!("[melee-force] a stroke met a dead body but did not strike it: {why} (MEL-17)\n");
    }
}

// ---------------------------------------------------------------- the weapon
const KINDS: [&str; 16] = [
    "Wea_Knife", "Wea_ShortBlade", "Wea_Machete", "Wea_Katana", "Wea_Sword", "Wea_LongBlade", "Wea_Axe", "Wea_Chainsword",
    "Wea_OneHandedClub", "Wea_TwoHandedClub", "Wea_Hammer", "Wea_Melee", "Wea_Fists", "Cyb_StrongArms", "Cyb_MantisBlades",
    "Cyb_NanoWires",
];
/// The weapon's item type among the melee ones ("" for another), once per weapon entity.
pub(super) fn kind_of(weapon: &Handle) -> &'static str {
    if weapon.is_null() {
        return "";
    }
    let id = super::melee::entity_id(weapon);
    if let Some(k) = with(|s| s.kinds.iter().find(|(e, _)| *e == id).map(|(_, k)| *k)) {
        return k;
    }
    let k = KINDS.iter().copied().find(|t| super::melee::weapon_is_type(weapon, t)).unwrap_or("");
    with(|s| {
        if s.kinds.len() > 32 {
            s.kinds.clear();
        }
        s.kinds.push((id, k));
    });
    k
}
fn two_hand_kind(kind: &str) -> bool {
    matches!(kind, "Wea_Katana" | "Wea_OneHandedClub" | "Wea_TwoHandedClub")
}

// ---------------------------------------------------------------- the attack's note
/// melee.rs attack(): a VR melee attack started at `target_id`, the contact's motion `motion` (its point's travel
/// this frame; a blade impact's own sweep instead), the stroke's peak speed.
#[allow(clippy::too_many_arguments)]
pub(super) fn note_attack(att: &Handle, weapon: &Handle, side: i32, target_id: u64, contact: V3, motion: V3, speed: f64, impact: Option<&super::blade::Sh<super::blade::Impact>>) {
    if att.is_null() || weapon.is_null() {
        return;
    }
    let (mut point, mut motion) = (contact, motion);
    if let Some(im) = impact {
        // the blade's own sweep at the contact, else its tip's travel; the contact's when neither moved
        let i = im.borrow();
        let (at, travel) = if i.sweep_from[3] > 0.5 && super::blade::dist(&i.sweep_from, &i.sweep_to) >= 0.002 {
            (d3(i.sweep_to), sub(d3(i.sweep_to), d3(i.sweep_from)))
        } else {
            (d3(i.b), sub(d3(i.end_b), d3(i.previous_b)))
        };
        point = if i.contact_point[3] > 0.5 { d3(i.contact_point) } else { at };
        if len(travel) > 1e-4 {
            motion = travel;
        }
    }
    let kind = kind_of(weapon);
    let two = two_hand_kind(kind) && native::<bool>("VRMeleeTwoHandedActive", &[]) == Some(true);
    let implant = kind == "Wea_Fists" || (1..=3).contains(&super::melee::kind(weapon));
    let at = now();
    let first = with(|s| {
        s.notes.retain(|n| at >= n.at && at - n.at <= 2.0);
        if s.notes.len() >= 32 {
            s.notes.remove(0);
        }
        s.notes.push(Note {
            attack: att.clone(),
            at,
            target: target_id,
            side,
            point,
            motion: norm(motion),
            along: motion,
            speed: if speed.is_finite() { speed.clamp(0.0, 30.0) } else { 0.0 },
            weapon: kind,
            weight: mf::weight(kind),
            two,
            implant,
        });
        !std::mem::replace(&mut s.said, true)
    });
    if first {
        cvr_host::log!(
            "[melee-force] physical melee force is in (MEL-01): damage follows swing speed {}, reactions follow swing force {}, bodies pushed by the blow {}, hit pulse follows force {} (F10 > Controls > PHYSICAL MELEE)\n",
            mf::damage_on(),
            mf::reaction_on(),
            mf::push_on(),
            mf::pulse_on()
        );
    }
}
/// What a hit needs of its attack's note.
#[derive(Clone, Copy)]
struct Seen {
    side: i32,
    point: V3,
    motion: V3,
    speed: f64,
    weapon: &'static str,
    weight: f64,
    two: bool,
    implant: bool,
}
impl Seen {
    fn force(&self) -> f64 {
        mf::force(self.speed, self.weight, self.two)
    }
}
/// MEL-08 (r73): how recent a stroke on the person must be to be the one a hit came from when the hit's attack is not
/// known as any stroke's (the confirmed hit's ticket window, melee.rs confirm_hit).
const BY_PERSON_SECS: f64 = 0.35;
/// The note of the attack the hit came from (the effect may hand a copy of it), for this person. MEL-08 (r73): when no
/// note is that attack's, the newest stroke on the person within BY_PERSON_SECS (F10's switch).
fn seen(attack: &Handle, target: u64) -> Option<Seen> {
    if attack.is_null() || target == 0 {
        return None;
    }
    let at = now();
    let candidates: Vec<(usize, Handle, f64)> = with(|s| {
        s.notes
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, n)| n.target == target && at >= n.at && at - n.at <= 1.5)
            .map(|(i, n)| (i, n.attack.clone(), n.at))
            .collect()
    });
    // same_attack takes the blade's lock: outside ours
    let strict = candidates.iter().find(|(_, a, _)| super::blade::same_attack(a, attack)).map(|(i, _, _)| *i);
    let i = match strict {
        Some(i) => i,
        None if mf::by_person_on() => {
            let i = candidates.iter().find(|(_, _, t)| at - *t < BY_PERSON_SECS).map(|(i, _, _)| *i)?;
            let line = with(|s| {
                s.person_lines += 1;
                s.person_lines <= 10
            });
            if line {
                cvr_host::vlog!(
                    "[melee-feedback] a hit's stroke found by the person struck (MEL-08): the game handed the hit's attack back as an object not known as the stroke's ({} stroke(s) on them in 1.5 s)\n",
                    candidates.len()
                );
            }
            i
        }
        None => return None,
    };
    with(|s| {
        s.notes.get(i).map(|n| Seen { side: n.side, point: n.point, motion: n.motion, speed: n.speed, weapon: n.weapon, weight: n.weight, two: n.two, implant: n.implant })
    })
}

/// MEL-04 (r71): the stretch a contact stroke (not a blade's impact) swept on `target`, for its hit's shape
/// (blade/hooks.rs process_pipeline): from where it touched to where it went this frame.
pub(super) fn stroke(attack: &Handle, target: u64) -> Option<(V3, V3)> {
    if attack.is_null() || target == 0 {
        return None;
    }
    let at = now();
    let candidates: Vec<(usize, Handle)> = with(|s| {
        s.notes
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, n)| n.target == target && at >= n.at && at - n.at <= 1.5)
            .map(|(i, n)| (i, n.attack.clone()))
            .collect()
    });
    let i = candidates.into_iter().find(|(_, a)| super::blade::same_attack(a, attack)).map(|(i, _)| i)?;
    with(|s| {
        s.notes.get(i).and_then(|n| {
            let to = [n.point[0] + n.along[0], n.point[1] + n.along[1], n.point[2] + n.along[2]];
            (n.point.iter().chain(to.iter()).all(|v| v.is_finite()) && len(n.along) <= 2.0).then_some((n.point, to))
        })
    })
}

// ---------------------------------------------------------------- MEL-05: a touch is not a strike
/// melee.rs contacts() and blade sweep(), before a touch begins a stroke: whether a touch at `speed` m/s strikes (the
/// strike speed or faster, or MEL-05 off). A slower one is counted for the panel, once in 0.3 s, its first few logged.
pub(super) fn fast_enough(speed: f64) -> bool {
    let least = f64::from(mf::strike_speed());
    if !mf::strike_on() || mf::strikes(speed, least) {
        return true;
    }
    let at = now();
    let (counted, line) = with(|s| {
        if at >= s.last_slow && at - s.last_slow < 0.3 {
            return (false, false);
        }
        s.last_slow = at;
        s.slow_lines += 1;
        (true, s.slow_lines <= 10)
    });
    if counted {
        mf::publish_too_slow(if speed.is_finite() { speed as f32 } else { 0.0 });
    }
    if line {
        cvr_host::vlog!("[melee-force] a touch at {speed:.1} m/s, under the strike speed {least:.1} m/s: no attack (MEL-05)\n");
    }
    false
}

// ---------------------------------------------------------------- the reaction
fn reaction_level(reaction: f64) -> i32 {
    let is = |m: &str| reaction == r::ev("animHitReactionType", m);
    if is("Twitch") {
        0
    } else if is("Impact") {
        1
    } else if is("Stagger") {
        2
    } else if is("Knockdown") {
        3
    } else {
        -1
    }
}
/// blade/hooks.rs reaction_type (HitReactionComponent.GetReactionType's Override): a physical stroke's reaction asked
/// of the game's own selector by its force; true when this answered the call (the original ran). The struck part
/// pushed too (MEL-03, melee_flinch.rs; `zone`: the hit's EHitReactionZone, asked only then).
pub(super) fn reaction(call: &mut Call, hrc: &Handle, hit: &Handle, npc: &Handle, zone: &dyn Fn() -> f64) -> bool {
    if !(mf::reaction_on() || mf::flinch_on() || mf::along_on()) || hit.is_null() || npc.is_null() {
        return false;
    }
    if rt::field(hit, "projectionPipeline").is_some_and(|v| v.bool()) || rt::field(hit, "target").map(|v| v.handle()).is_none_or(|t| t.instance != npc.instance) {
        return false;
    }
    let data = rt::field(hit, "attackData").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if data.is_null() || !r::is_a(&r::o(&data, "GetInstigator", &[]), "PlayerPuppet") {
        return false;
    }
    let t = rt::call(&data, "GetAttackType", &[]).and_then(|o| Val::of(&o).num()).unwrap_or(-1.0);
    let sb = |f: &str| rt::static_call("AttackData", f, &[A::N(t)]).is_some_and(|o| Val::of(&o).bool());
    let (light, strong) = (sb("IsLightMelee"), sb("IsStrongMelee"));
    if !light && !strong {
        return false;
    }
    let attack = r::o(&data, "GetAttackDefinition", &[]);
    let alive = rt::field(hrc, "m_isAlive").is_some_and(|v| v.bool());
    let flag = |f: &str| rt::call(&data, "HasFlag", &[A::N(r::ev("hitFlag", f))]).is_some_and(|o| Val::of(&o).bool());
    if !alive
        || attack.is_null()
        || super::blade::attack_is_follow(&attack)
        || b(&data, "WasBlocked")
        || b(&data, "WasDeflectedAny")
        || ["WasDodged", "WasEvaded", "DealNoDamage", "DamageNullified", "FriendlyFireIgnored", "ImmortalTarget", "TargetWasAlreadyDeadNoStatPool"].iter().any(|f| flag(f))
        || flag("ForceKnockdown")
        || flag("HighSpeedMelee")
        || flag("StunApplied")
        || !b(npc, "IsActive")
        || b(npc, "IsAboutToBeDefeated")
        || b(npc, "IsIncapacitated")
        || b(npc, "IsRagdolling")
    {
        return false;
    }
    let Some(seen) = seen(&attack, super::melee::entity_id(npc)) else { return false };
    let force = seen.force();
    let struck_zone = zone();
    // MEL-06 (r72): the stroke's real way kept for this hit's reaction (StoreHitData, later in the same EvaluateHit)
    if mf::along_on() {
        note_turn(hrc, npc, &attack, &seen, struck_zone);
    }
    // MEL-03 (r71): the part the stroke struck pushed along it
    // Swept blade hits push once on the confirmed damage path instead.
    if mf::flinch_on() && !super::blade::attack_has_impact(&attack) {
        super::melee_flinch::struck(npc, seen.side, struck_zone, seen.point, seen.motion, force, mf::linear_melee(seen.weapon));
    }
    if !mf::reaction_on() {
        return false;
    }
    let asked = mf::level(force, f64::from(mf::stagger_force()));
    let stock_min = rt::num(&data, "GetHitReactionSeverityMin", &[]).unwrap_or(-1.0) as i32;
    let stock_max = rt::num(&data, "GetHitReactionSeverityMax", &[]).unwrap_or(-1.0) as i32;
    let (min, max) = mf::severity(asked, stock_min, stock_max, light);
    rt::call(&data, "SetHitReactionSeverityMin", &[A::N(f64::from(min))]);
    rt::call(&data, "SetHitReactionSeverityMax", &[A::N(f64::from(max))]);
    call.original();
    rt::call(&data, "SetHitReactionSeverityMin", &[A::N(f64::from(stock_min))]);
    rt::call(&data, "SetHitReactionSeverityMax", &[A::N(f64::from(stock_max))]);
    let reaction = call.result().and_then(|(p, ty)| Val { ptr: p, ty }.num()).unwrap_or(-1.0);
    let given = reaction_level(reaction);
    if given == 0 || given == 1 {
        // as the port's light stroke had it: an impact or a flinch is a light hit
        r::hset(hrc, "m_hitIntensity", r::ev("EAIHitIntensity", "Light"));
    }
    let damage = if mf::damage_on() { mf::swing_factor(seen.weapon, seen.speed, f64::from(mf::full_speed())) } else { 0.0 };
    mf::publish(mf::LastHit { weapon: seen.weapon, speed: seen.speed as f32, force: force as f32, two_hands: seen.two, damage: damage as f32, asked, given, push: 0.0 });
    let line = with(|s| {
        s.hit_lines += 1;
        s.hit_lines <= HIT_LINES
    });
    if line {
        cvr_host::vlog!(
            "[melee-force] hit with {} at {:.1} m/s{}: force {:.1}, damage x{:.2}, reaction asked {} (severity {}..{}, the record's {}..{}), the game gave {} (MEL-01)\n",
            if seen.weapon.is_empty() { "a melee weapon" } else { seen.weapon },
            seen.speed,
            if seen.two { " with both hands" } else { "" },
            force,
            if mf::damage_on() { damage } else { f64::NAN },
            mf::level_name(asked),
            min,
            max,
            stock_min,
            stock_max,
            if given >= 0 { mf::level_name(given) } else { "another reaction" }
        );
    }
    true
}

// ---------------------------------------------------------------- MEL-06: the stagger along the blow
/// A stroke mostly along the look at the person (this much of it) is a thrust: the game's Center.
const THRUST_SHARE: f64 = 0.8;
/// The attack record's swing (gamedataMeleeAttackDirection, 0..8), as the game reads it; None without one.
fn record_direction(attack: &Handle) -> Option<i32> {
    let record = r::o(attack, "GetRecord", &[]);
    let direction = r::o(&r::o(&record, "AttackDirection", &[]), "Direction", &[]);
    let value = rt::num(&direction, "Type", &[])?;
    mf::DIRECTIONS.iter().position(|n| r::ev("gamedataMeleeAttackDirection", n) == value).map(|i| i as i32)
}
/// reaction(): the hit's stroke noted for its reaction's turn -- the way it really went, as the player sees it looking at
/// the person, and the way its record swings (what the game turns the reaction by).
fn note_turn(hrc: &Handle, npc: &Handle, attack: &Handle, seen: &Seen, zone: f64) {
    let Some(record) = record_direction(attack) else { return };
    let pl = super::belt::player();
    let (Some(me), Some(them)) = (super::melee::world_pos(&pl), super::melee::world_pos(npc)) else { return };
    let Some(stroke) = mf::stroke_direction(seen.motion, sub(them, me), THRUST_SHARE) else { return };
    let at = now();
    let zone = if zone.is_finite() && zone >= 0.0 { zone as i32 } else { -1 };
    with(|s| s.turn = Some(Turn { hrc: hrc.instance as usize, at, record, stroke, zone }));
}
/// blade/hooks.rs store_hit_data (HitReactionComponent.StoreHitData, before): the reaction the game is about to store
/// for a VR stroke's hit, turned and given the band of the stroke's real way instead of its record's (the game's
/// SetAnimVariation rule, cvr_settings::melee_force::redirect). Its arguments: the quadrant, the intensity, the
/// reaction, the zone, the variation. Left as the game made it when the rule does not give back what the game gave.
pub(super) fn store_hit_data(call: &mut Call) {
    if !mf::along_on() {
        return;
    }
    let hrc = call.this().instance as usize;
    let at = now();
    let Some(t) = with(|s| {
        let mine = s.turn.as_ref().is_some_and(|t| t.hrc == hrc);
        if mine {
            s.turn.take()
        } else {
            None
        }
    }) else {
        return;
    };
    if !(at >= t.at && at - t.at < 0.05) {
        return;
    }
    let types: Vec<String> = (0..5).map(|i| call.arg_type_name(i)).collect();
    let args = [0, 1, 2, 3, 4].map(|i| call.arg_int(i));
    let [Some(quadrant), Some(intensity), Some(kind), Some(zone), Some(variation)] = args else {
        let say = with(|s| !std::mem::replace(&mut s.turn_said, true));
        if say {
            cvr_host::log!("[melee-turn] StoreHitData's arguments are not the ones known ({}): the reaction left as the game made it (MEL-06)\n", types.join(", "));
        }
        return;
    };
    let is = |m: &str| kind as f64 == r::ev("animHitReactionType", m);
    if is("Twitch") || is("Block") || is("GuardBreak") || is("Parry") {
        return;
    }
    let alive = !is("Death");
    let knockdown = is("Knockdown");
    let heavy = intensity as f64 == r::ev("EAIHitIntensity", "Heavy");
    let given = mf::Anim { quadrant: quadrant as i32, zone: zone as i32, variation: variation as i32 };
    let zone0 = (t.zone >= 0).then_some(t.zone);
    let turned = mf::redirect(t.record, t.stroke, given, zone0, alive, knockdown, heavy);
    let changed = turned.is_some_and(|a| a != given);
    if let Some(a) = turned.filter(|_| changed) {
        call.set_arg_int(0, i64::from(a.quadrant));
        call.set_arg_int(3, i64::from(a.zone));
        call.set_arg_int(4, i64::from(a.variation));
    }
    mf::publish_redirect(t.stroke, t.record, changed);
    let line = with(|s| {
        s.turn_lines += 1;
        s.turn_lines <= 20
    });
    if line {
        let what = match turned {
            Some(a) if changed => format!(
                "turned: quadrant {} -> {}, zone {} -> {}, variation {} -> {}",
                given.quadrant, a.quadrant, given.zone, a.zone, given.variation, a.variation
            ),
            Some(_) => String::from("the same way: as the game made it"),
            None => String::from("not the game's rule as known: left as the game made it"),
        };
        cvr_host::vlog!(
            "[melee-turn] the stagger follows the blow (MEL-06): the stroke went {}, its record swings {}; {} {what}\n",
            mf::direction_name(t.stroke),
            mf::direction_name(t.record),
            if alive { "a reaction" } else { "a death" }
        );
    }
}

// ---------------------------------------------------------------- the confirmed hit
/// MEL-07 (r72): the force of the stroke a confirmed hit came from (None when it is not a noted VR stroke).
pub(super) fn hit_force(attack: &Handle, npc: &Handle) -> Option<f64> {
    if npc.is_null() {
        return None;
    }
    seen(attack, super::melee::entity_id(npc)).map(|s| s.force())
}
/// melee.rs confirm_hit: the damage the stroke dealt is confirmed -- the pulse in the hand (true when it was given
/// here, the force's), and a body the blow killed or knocked out pushed along it once it is a ragdoll.
pub(super) fn confirmed(pl: &Handle, attack: &Handle, npc: &Handle, damage: f64) -> bool {
    if !(mf::pulse_on() || mf::push_on()) || npc.is_null() {
        return false;
    }
    let Some(seen) = seen(attack, super::melee::entity_id(npc)) else {
        // MEL-40 (r113): a hit whose stroke's note is gone or was never known (a fight's many strokes, the game's copy of
        // the attack) is felt all the same: the pulse of the force that staggers, in the weapon's hands
        if !mf::pulse_on() {
            return false;
        }
        let (amplitude, ms) = mf::pulse(f64::from(mf::stagger_force()), f64::from(mf::pulse_strength()));
        let mask = super::melee::guard_hands(pl);
        for (bit, hand) in [(1, 0), (2, 1)] {
            if mask & bit != 0 {
                native::<()>("SetVRHapticPulse", &[Value::Int32(hand), Value::Float(amplitude), Value::Int32(ms)]);
            }
        }
        super::melee::feedback_note(2);
        return true;
    };
    let force = seen.force();
    if std::env::var("CVR_MELEE_TRACE").is_ok_and(|v| v == "1") {
        cvr_host::log!("[swing-force] {} v {:.5} weight {:.4} two {} force {force:.5}\n", seen.weapon, seen.speed, seen.weight, seen.two);
    }
    if mf::push_on() && damage > 0.0 {
        // the death itself may still be queued: the health the blow left counts too
        let target = super::melee::entity_id(npc);
        let sid = [target, 0u64];
        let pools = super::game_system("GetStatPoolsSystem");
        let drained = !pools.is_null() && rt::num(&pools, "GetStatPoolValue", &[A::P(sid.as_ptr().cast()), A::N(r::ev("gamedataStatPoolType", "Health")), A::B(false)]).is_some_and(|h| h <= 0.0);
        let down = drained || b(npc, "IsDead") || b(npc, "IsAboutToBeDefeated") || b(npc, "IsIncapacitated") || rt::static_call("ScriptedPuppet", "IsDefeated", &[A::H(npc)]).is_some_and(|o| Val::of(&o).bool());
        if down {
            let impulse = mf::kill_impulse(force, f64::from(mf::push_scale()));
            if std::env::var("CVR_MELEE_TRACE").is_ok_and(|v| v == "1") {
                cvr_host::log!("[swing-impulse] {} v {:.5} weight {:.4} two {} force {force:.5} push {impulse:.5}\n", seen.weapon, seen.speed, seen.weight, seen.two);
            }
            let heavy = mf::level(force, f64::from(mf::stagger_force())) >= 3;
            // MEL-10 (r73): what the stroke already gave this body going on through it (it fell into ragdoll first)
            // counts toward the blow's push: the blow pushes once
            let t0 = now();
            let given = with(|s| {
                s.touch_pushes.retain(|(_, w, _)| within(t0, *w, 0.5));
                s.touch_pushes.iter().filter(|(e, _, _)| *e == target).map(|(_, _, j)| *j).sum::<f64>()
            });
            let impulse = if given > 0.0 {
                let left = (impulse - given).max(0.0);
                note_undoubled(&format!("the blow's push {impulse:.1} less the {given:.1} its stroke gave going through: {left:.1}"));
                left
            } else {
                impulse
            };
            with(|s| {
                s.blown.retain(|(e, w)| *e != target && within(t0, *w, mf::BLOWN_SECS));
                s.blown.push((target, t0));
            });
            if impulse > 0.0 {
                // Health can reach zero before the death task has sampled the
                // standing pose. Never queue a competing forced activation here.
                // The pending push below already waits for IsRagdolling().
                let dir = norm([seen.motion[0], seen.motion[1], seen.motion[2] + 0.2]);
                let at = now();
                with(|s| {
                    s.pushes.retain(|p| p.target != target);
                    if s.pushes.len() < 16 {
                        s.pushes.push(Push { target, point: seen.point, dir, impulse, from: at + 0.05, until: at + 0.8, why: if heavy { "a killing blow" } else { "a fall after the blow" } });
                    }
                });
            }
        }
    }
    if !mf::pulse_on() {
        return false;
    }
    let (amplitude, ms) = mf::pulse(force, f64::from(mf::pulse_strength()));
    // the hands that held the stroke: the striking fist or implant, else the weapon hand(s)
    let mut mask = if seen.implant {
        if seen.side == 0 {
            1
        } else {
            2
        }
    } else {
        super::melee::guard_hands(pl)
    };
    if seen.two {
        mask = 3;
    }
    for (bit, hand) in [(1, 0), (2, 1)] {
        if mask & bit != 0 {
            native::<()>("SetVRHapticPulse", &[Value::Int32(hand), Value::Float(amplitude), Value::Int32(ms)]);
        }
    }
    super::melee::feedback_note(1);
    true
}

// ---------------------------------------------------------------- a stroke through a ragdoll
/// melee.rs contacts() and blade sweep(): the stroke's trace met `body` (not a person it strikes): a ragdoll (a corpse,
/// a body knocked over) is pushed at the touch along the stroke, each body at most every 0.25 s.
pub(super) fn touch_body(body: &Handle, at: V4, motion: V4, speed: f64, weapon: &Handle) {
    if !mf::push_on() || body.is_null() || !(speed.is_finite() && speed >= 1.5) || !r::is_a(body, "NPCPuppet") || !b(body, "IsRagdolling") {
        return;
    }
    if !b(body, "IsDead") && rt::static_call("GameObject", "IsFriendlyTowardsPlayer", &[A::H(body)]).is_some_and(|o| Val::of(&o).bool()) {
        return;
    }
    let dir = norm(d3(motion));
    if len(dir) < 0.5 {
        return;
    }
    let id = super::melee::entity_id(body);
    let t = now();
    // MEL-10 (r73): a body its blow took down gets that blow's push, not this stroke's on top
    let blown = with(|s| {
        s.blown.retain(|(_, w)| within(t, *w, mf::BLOWN_SECS));
        s.blown.iter().any(|(e, _)| *e == id) || s.pushes.iter().any(|p| p.target == id)
    });
    if blown {
        note_undoubled("a stroke on through the body its blow took down: no second push");
        return;
    }
    let fresh = with(|s| {
        s.touched.retain(|(_, w)| t >= *w && t - *w < 0.25);
        if s.touched.iter().any(|(e, _)| *e == id) {
            false
        } else {
            s.touched.push((id, t));
            true
        }
    });
    if !fresh {
        return;
    }
    let weight = mf::weight(kind_of(weapon));
    let impulse = mf::touch_impulse(speed, weight, f64::from(mf::push_scale()));
    if impulse > 0.0 && push(body, d3(at), dir, impulse, TOUCH_RADIUS) {
        with(|s| {
            s.touch_pushes.retain(|(_, w, _)| within(t, *w, 0.5));
            s.touch_pushes.push((id, t, impulse));
        });
        mf::publish_push(impulse as f32, false);
        log_push(body, impulse, "a stroke through a ragdoll");
    }
}
/// The sim time `w` is within `secs` before `t` (a load or a time jump: not).
fn within(t: f64, w: f64, secs: f64) -> bool {
    t >= w && t - w < secs
}
/// MEL-10: a push not doubled, counted for the panel, the first few logged.
fn note_undoubled(what: &str) {
    mf::publish_undoubled();
    let line = with(|s| {
        s.undoubled_lines += 1;
        s.undoubled_lines <= 10
    });
    if line {
        cvr_host::vlog!("[melee-force] {what} (MEL-10)\n");
    }
}
/// The reach of a push around its point: a blow that took the body down moves its upper body (the game's own death
/// pushes reach 1 to 5 m); a stroke's touch the parts near it.
const BLOW_RADIUS: f64 = 1.0;
const TOUCH_RADIUS: f64 = 0.5;
fn push(body: &Handle, point: V3, dir: V3, impulse: f64, radius: f64) -> bool {
    // MEL-27 (r84): a dead body lying at V's feet is not pushed (the ragdoll mod on this PC scales pushes on bodies, and
    // a body pushed there moved V)
    if mf::corpse_steady_on() && b(body, "IsDead") {
        // CAM-04 (r86): a stroke on a dead body, pushed or left out at V's feet: the view held through it
        cvr_rig::vrik::shot_camera_hold::note_melee_touch();
        if let Some((d, up)) = at_feet(point) {
            let line = with(|s| {
                s.feet_lines += 1;
                s.feet_lines <= 10
            });
            if line {
                cvr_host::vlog!(
                    "[melee-force] a dead body at V's feet ({d:.2} m from them, {up:+.2} m up) is not pushed by the stroke (MEL-27)\n"
                );
            }
            return false;
        }
    }
    let p = [point[0] as f32, point[1] as f32, point[2] as f32, 1.0f32];
    let j = [(dir[0] * impulse) as f32, (dir[1] * impulse) as f32, (dir[2] * impulse) as f32, 0.0f32];
    let ev = rt::global_obj("CreateRagdollApplyImpulseEvent", &[A::P(p.as_ptr().cast()), A::P(j.as_ptr().cast()), A::N(radius)]);
    if ev.is_null() {
        return false;
    }
    rt::call(body, "QueueEvent", &[A::H(&ev)]);
    if b(body, "IsDead") {
        watch_v_from(point, dir, impulse);
    }
    true
}
/// MEL-27 (r84): the point is at V's feet -- within FEET_REACH of them along the floor and under FEET_HEIGHT above them:
/// (how far, how high).
const FEET_REACH: f64 = 1.2;
const FEET_HEIGHT: f64 = 0.7;
fn at_feet(point: V3) -> Option<(f64, f64)> {
    let pl = super::belt::player();
    let v = super::melee::world_pos(&pl).filter(|p| p.iter().all(|v| v.is_finite()))?;
    let d = ((point[0] - v[0]).powi(2) + (point[1] - v[1]).powi(2)).sqrt();
    let up = point[2] - v[2];
    (d < FEET_REACH && up < FEET_HEIGHT && up > -1.0).then_some((d, up))
}
/// MEL-27 (r84): V's feet noted at a push on a dead body, to be followed (watch_v).
fn watch_v_from(point: V3, dir: V3, impulse: f64) {
    let pl = super::belt::player();
    let Some(v0) = super::melee::world_pos(&pl).filter(|p| p.iter().all(|v| v.is_finite())) else { return };
    let dist = ((point[0] - v0[0]).powi(2) + (point[1] - v0[1]).powi(2)).sqrt();
    let t0 = now();
    with(|s| {
        if s.v_lines >= V_LINES || s.v_watch.len() >= 4 {
            return;
        }
        s.v_watch.push(VWatch { t0, v0, dir, dist, height: point[2] - v0[2], impulse, most: 0.0, along: 0.0, back: 0.0 });
    });
}
/// MEL-27 (r84): every frame, V's feet against where they were at each push on a dead body; a move told at the end.
fn watch_v() {
    if with(|s| s.v_watch.is_empty()) {
        return;
    }
    let pl = super::belt::player();
    let at = super::melee::world_pos(&pl).filter(|p| p.iter().all(|v| v.is_finite()));
    let t = now();
    let ended: Vec<VWatch> = with(|s| {
        let mut ended = Vec::new();
        let mut keep = Vec::new();
        for mut w in s.v_watch.drain(..) {
            if t < w.t0 {
                continue;
            }
            if let Some(p) = at {
                let d = [p[0] - w.v0[0], p[1] - w.v0[1]];
                let m = (d[0] * d[0] + d[1] * d[1]).sqrt();
                let h = (w.dir[0] * w.dir[0] + w.dir[1] * w.dir[1]).sqrt();
                let along = if h > 1e-3 { (d[0] * w.dir[0] + d[1] * w.dir[1]) / h } else { 0.0 };
                if m > w.most {
                    (w.most, w.along) = (m, along);
                }
                w.back = w.back.min(along);
            }
            if t - w.t0 >= V_WATCH_SECS {
                ended.push(w);
            } else {
                keep.push(w);
            }
        }
        s.v_watch = keep;
        ended
    });
    for w in ended {
        if w.most < V_MOVED_M {
            continue;
        }
        let line = with(|s| {
            s.v_lines += 1;
            s.v_lines <= V_LINES
        });
        if line {
            cvr_host::vlog!(
                "[melee-force] V moved {:.0} cm within {:.1} s of a push of {:.1} on a dead body {:.2} m from V's feet ({:+.2} m up): {:+.0} cm along the push at the most, {:.0} cm against it (MEL-27)\n",
                100.0 * w.most,
                V_WATCH_SECS,
                w.impulse,
                w.dist,
                w.height,
                100.0 * w.along,
                -100.0 * w.back
            );
        }
    }
}
/// CAM-03 (r85): V's feet noted at a strike on a dead body (`point` the strike's, `dir` the stroke's travel), to be
/// followed (watch_strikes).
fn watch_strike_from(point: V3, dir: V3) {
    let pl = super::belt::player();
    let Some(v0) = super::melee::world_pos(&pl).filter(|p| p.iter().all(|v| v.is_finite())) else { return };
    if !point.iter().all(|v| v.is_finite()) {
        return;
    }
    let dist = ((point[0] - v0[0]).powi(2) + (point[1] - v0[1]).powi(2)).sqrt();
    let t0 = now();
    with(|s| {
        if s.s_lines >= S_LINES || s.s_watch.len() >= 6 {
            return;
        }
        s.s_watch.push(SWatch { t0, v0, dir, dist, height: point[2] - v0[2], most: 0.0, along: 0.0, back: 0.0, up: 0.0, down: 0.0 });
    });
}
/// CAM-03 (r85): every frame, V's feet against where they were at each strike on a dead body; told at the end, moved
/// or not.
fn watch_strikes() {
    if with(|s| s.s_watch.is_empty()) {
        return;
    }
    let pl = super::belt::player();
    let at = super::melee::world_pos(&pl).filter(|p| p.iter().all(|v| v.is_finite()));
    let t = now();
    let ended: Vec<SWatch> = with(|s| {
        let mut ended = Vec::new();
        let mut keep = Vec::new();
        for mut w in s.s_watch.drain(..) {
            if t < w.t0 {
                continue;
            }
            if let Some(p) = at {
                let d = [p[0] - w.v0[0], p[1] - w.v0[1]];
                let m = (d[0] * d[0] + d[1] * d[1]).sqrt();
                let h = (w.dir[0] * w.dir[0] + w.dir[1] * w.dir[1]).sqrt();
                let along = if h > 1e-3 { (d[0] * w.dir[0] + d[1] * w.dir[1]) / h } else { 0.0 };
                if m > w.most {
                    (w.most, w.along) = (m, along);
                }
                w.back = w.back.min(along);
                let dz = p[2] - w.v0[2];
                w.up = w.up.max(dz);
                w.down = w.down.min(dz);
            }
            if t - w.t0 >= V_WATCH_SECS {
                ended.push(w);
            } else {
                keep.push(w);
            }
        }
        s.s_watch = keep;
        ended
    });
    for w in ended {
        let line = with(|s| {
            s.s_lines += 1;
            s.s_lines <= S_LINES
        });
        if line {
            cvr_host::vlog!(
                "[melee-force] after a strike on a dead body {:.2} m from V's feet ({:+.2} m up): V moved {:.0} cm within {:.1} s, {:+.0} cm along the stroke at the most, {:.0} cm against it, {:.0} cm up and {:.0} cm down (CAM-03)\n",
                w.dist,
                w.height,
                100.0 * w.most,
                V_WATCH_SECS,
                100.0 * w.along,
                -100.0 * w.back,
                100.0 * w.up,
                -100.0 * w.down
            );
        }
    }
}
fn log_push(body: &Handle, impulse: f64, why: &str) {
    let line = with(|s| {
        s.push_lines += 1;
        s.push_lines <= PUSH_LINES
    });
    if line {
        cvr_host::vlog!(
            "[melee-force] pushed {} by {impulse:.1} along the stroke ({why}) (MEL-01)\n",
            if b(body, "IsDead") { "a dead body" } else { "a body in ragdoll" }
        );
    }
}

/// MEL-08 / MEL-10: every SUMMARY_SECS of play with melee hits, one line of how the session's hits found their stroke.
const SUMMARY_SECS: f64 = 120.0;
fn summary() {
    let [own, other, person, none] = mf::feedback_counts();
    let counts = [own, other, person, none, mf::undoubled()];
    // nothing new since the last line: no clock read
    if with(|s| s.summary == counts) {
        return;
    }
    let t = now();
    let due = with(|s| {
        if within(t, s.summary_at, SUMMARY_SECS) {
            return false;
        }
        s.summary = counts;
        s.summary_at = t;
        true
    });
    if due {
        cvr_host::vlog!(
            "[melee-feedback] this session: {own} hit(s) matched to their stroke at once, {other} by the stroke's attack on another person it met, {person} by the person struck, {none} with no stroke (not heard or felt); {} push(es) not doubled (MEL-08, MEL-10)\n",
            counts[4]
        );
    }
}
struct Saved {
    loaded: bool,
    last: String,
    checked: Option<std::time::Instant>,
    told: u32,
}
static SAVED: Mutex<Saved> = Mutex::new(Saved { loaded: false, last: String::new(), checked: None, told: 0 });
/// Every frame: the file read at the first, and the section written again (at most once a second) when a value changed.
fn saved_tick() {
    let path = cvr_host::paths::file(cvr_host::paths::Folder::Config, mf::SAVED_FILE);
    let mut g = SAVED.lock().unwrap_or_else(|p| p.into_inner());
    if !g.loaded {
        g.loaded = true;
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let n = mf::apply_saved(&text);
                cvr_host::log!("[melee-save] PHYSICAL MELEE read from {}: {n} values (MEL-14)\n", path.display());
                if mf::r76_push_halved(&text) {
                    cvr_host::log!("[melee-save] the push strength r76 saved, halved: {:.2} (MEL-15)\n", mf::push_scale());
                }
            }
            Err(_) => cvr_host::log!("[melee-save] PHYSICAL MELEE: no {} yet, the defaults (MEL-14)\n", path.display()),
        }
        g.last = mf::saved_text();
        g.checked = Some(std::time::Instant::now());
        return;
    }
    if g.checked.is_some_and(|t| t.elapsed().as_secs_f64() < 1.0) {
        return;
    }
    g.checked = Some(std::time::Instant::now());
    let text = mf::saved_text();
    if text == g.last {
        return;
    }
    let written = path.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::write(&path, text.replace('\n', "\r\n")).is_ok();
    g.last = text;
    g.told += 1;
    if g.told <= 5 || !written {
        cvr_host::log!("[melee-save] PHYSICAL MELEE {} {} (MEL-14)\n", if written { "saved to" } else { "could not be saved to" }, path.display());
    }
}
/// Every frame: the pushes waiting for their body's ragdoll; the hit sounds' folder looked at (MEL-07); the hits'
/// summary now and then (MEL-08); the section saved when it changed (MEL-14).
pub(super) fn tick() {
    super::melee_sound::tick();
    saved_tick();
    summary();
    // MEL-27 (r84): V's place after a push on a dead body
    watch_v();
    // CAM-03 (r85): V's place after a strike on a dead body
    watch_strikes();
    let pending = with(|s| !s.pushes.is_empty());
    if !pending {
        return;
    }
    let t = now();
    let due: Vec<Push> = with(|s| {
        let mut due = Vec::new();
        let mut keep = Vec::new();
        for p in s.pushes.drain(..) {
            if t + 1.0 < p.from || t > p.until || t >= p.from {
                due.push(p);
            } else {
                keep.push(p);
            }
        }
        s.pushes = keep;
        due
    });
    for p in due {
        // a load or a time jump: dropped
        if t + 1.0 < p.from {
            continue;
        }
        let body = super::find_entity(p.target).unwrap_or_else(|_| Handle::null());
        if body.is_null() {
            continue;
        }
        if t > p.until {
            let line = with(|s| {
                s.missed_lines += 1;
                s.missed_lines <= 10
            });
            if line {
                cvr_host::log!("[melee-force] a body the blow took down was not a ragdoll within 0.8 s: not pushed (MEL-01)\n");
            }
            continue;
        }
        if !b(&body, "IsRagdolling") {
            with(|s| s.pushes.push(p));
            continue;
        }
        if push(&body, p.point, p.dir, p.impulse, BLOW_RADIUS) {
            mf::publish_push(p.impulse as f32, true);
            log_push(&body, p.impulse, p.why);
        }
    }
}

/// Release the additive displacement as soon as the NPC goes down.
pub(super) fn can_flinch(npc: &Handle) -> bool {
    !npc.is_null() && b(npc, "IsAttached") && b(npc, "IsActive") && !b(npc, "IsDead")
        && !b(npc, "IsAboutToBeDefeated") && !b(npc, "IsIncapacitated") && !b(npc, "IsRagdolling")
}

/// Use the actual hit shape and velocity at that station. A tip peak can be
/// much faster than the part of a rotating object which made contact.
pub(super) fn confirmed_blade(npc: &Handle, attack: &Handle, target: u64, zone: f64, enter: [f32; 4], i: &super::blade::Impact) {
    if !mf::flinch_on() || !can_flinch(npc) { return; }
    let Some(note) = seen(attack, target) else { return };
    let point = if enter[..3].iter().all(|x| x.is_finite()) && super::blade::dist(&enter, &i.contact_point) < 0.35 {
        d3(enter)
    } else { note.point };
    let (force, motion) = if i.contact_speed > 0.0 {
        (mf::force(i.contact_speed, note.weight, note.two), norm(sub(d3(i.sweep_to), d3(i.sweep_from))))
    } else { (note.force(), note.motion) };
    super::melee_flinch::struck(npc, note.side, zone, point, motion, force, mf::linear_melee(note.weapon));
}
