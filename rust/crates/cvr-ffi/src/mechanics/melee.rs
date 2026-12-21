//! mods/redscript/CyberpunkVRPort_Melee and the combat half of CyberpunkVRPort_Cyberware: VR motion melee.
//!
//! A swing is the weapon's real motion: the blade (grip to tip, a hit zone around it) or the arm cyberware's points are
//! swept from the last frame to this one against the NPCs the targeting system finds (each body an axis from 0.25 m to
//! 1.65 m), and a touch fires the game's own melee Attack_GameEffect at the touched body -- its reactions, blood, sound,
//! impulse and damage. A swing is begun on the stroke (its record: the combo chain's next light stroke, a strong one,
//! the weapon's own), each target hit once a stroke, the stamina its record costs spent, the strong arms' and mantis
//! blades' muscles pulsed for its duration. Enhanced melee multiplies the native damage of the player's own hits by
//! the combo (1..10 hits on one target within 5 s: x1..x2), two hands on a katana or a club (x2) and a fast stroke
//! (x1.5), matched in CalculateDamageVariants to the attack the swing registered and confirmed by the damage events.
//! The whoosh and the draw sound are the audio configs' events; the melee machine's light and strong attack inputs are
//! refused while physical melee is on; a melee weapon never idle-unequips; a deflected blow on the player counts toward
//! the deflect tutorial.
//!
//! The PlayerPuppet fields of the scripts are [`Combat`], per player; the gameHitEvent's ticket a map by the event.
use super::lobby_rtti::{self as rt, Val, A};
use super::menu_rt as r;
use crate::script_call::{Owned, Value};
use crate::script_hooks::{Call, HookFn, Kind};
use cvr_settings::melee_force as mf;
use red4ext_abi::cname::CName;
use red4ext_abi::handle::{Handle, WeakHandle};
use std::collections::HashMap;
use std::sync::Mutex;

pub(super) mod flight;

pub(super) type V3 = [f64; 3];
pub(super) type Item = [u64; 2];

#[inline]
pub(super) fn melee_trace_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("CVR_MELEE_TRACE").is_ok_and(|v| v == "1"))
}

#[inline]
pub(super) fn blade_combat_test_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("CVR_BLADE_COMBAT_TEST").is_ok_and(|v| v == "1"))
}

pub(super) fn n(s: &str) -> A<'static> {
    A::Name(CName::hashed(s).0)
}
pub(super) fn v4(v: V3, w: f64) -> [f32; 4] {
    [v[0] as f32, v[1] as f32, v[2] as f32, w as f32]
}
pub(super) fn f3(v: [f32; 4]) -> V3 {
    [f64::from(v[0]), f64::from(v[1]), f64::from(v[2])]
}
pub(super) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub(super) fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub(super) fn mul(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub(super) fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(super) fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
pub(super) fn dist(a: V3, b: V3) -> f64 {
    len(sub(a, b))
}
pub(super) fn norm(a: V3) -> V3 {
    let l = len(a);
    if l > 1e-9 {
        mul(a, 1.0 / l)
    } else {
        [0.0; 3]
    }
}
fn item_of(o: &Owned) -> Item {
    // SAFETY: an ItemID result (16 bytes).
    unsafe { *(o.as_ptr() as *const Item) }
}
pub(super) fn same_item(a: &Item, b: &Item) -> bool {
    a[0] == b[0] && (a[1] & 0xFFFF_FFFF_FFFF) == (b[1] & 0xFFFF_FFFF_FFFF)
}
pub(super) fn item_id(o: &Handle) -> Item {
    rt::call(o, "GetItemID", &[]).map_or([0, 0], |x| item_of(&x))
}
pub(super) fn entity_id(o: &Handle) -> u64 {
    super::belt::entity_hash(o).unwrap_or(0)
}
fn name_of(o: Option<Owned>) -> u64 {
    // SAFETY: a CName / TweakDBID result (8 bytes).
    o.map_or(0, |o| unsafe { *(o.as_ptr() as *const u64) })
}
pub(super) fn world_pos(o: &Handle) -> Option<V3> {
    super::belt::m::<[f32; 4]>(o, "GetWorldPosition", &[]).ok().map(f3)
}
fn native<T: crate::script_call::Ret>(name: &str, values: &[Value]) -> Option<T> {
    super::belt::native::<T>(name, values)
}
pub(super) fn real_time() -> f64 {
    f64::from(cvr_rig::vrik::cyberware_natives::melee_real_time())
}
/// EngineTime.ToFloat(GameInstance.GetSimTime()).
pub(super) fn sim_time() -> f64 {
    r::static_gi("GameInstance", "GetSimTime", &[])
        .and_then(|t| rt::static_num("EngineTime", "ToFloat", &[A::P(t.as_ptr().cast())]))
        .unwrap_or(0.0)
}
pub(super) fn holster_intent(_pl: &Handle) -> bool {
    super::holster::holster_intent_active(1.0)
}
/// VRPortGuardHands (formerly CyberpunkVRPort_Engine's vrport_haptics_shared.reds): which hands a guard or block
/// shakes -- 3 both for fists and arm implants in the right hand, 2 the right for another right weapon, 1 the left for
/// a left weapon alone that is not an implant, else 2.
pub(super) fn guard_hands(pl: &Handle) -> i32 {
    let weapon = super::belt::in_slot(pl, "AttachmentSlots.WeaponRight");
    if r::is_a(&weapon, "WeaponObject") {
        let id = item_id(&weapon);
        return if is_type(&id, "Wea_Fists") || is_type(&id, "Cyb_StrongArms") || is_type(&id, "Cyb_MantisBlades") { 3 } else { 2 };
    }
    let left = super::belt::in_slot(pl, "AttachmentSlots.WeaponLeft");
    if r::is_a(&left, "WeaponObject") {
        let id = item_id(&left);
        if !rt::static_call("WeaponObject", "IsCyberwareWeapon", &[A::P(id.as_ptr().cast())]).is_some_and(|o| Val::of(&o).bool()) {
            return 1;
        }
    }
    2
}
/// The weapon's item is of the type (gamedataItemType member), for the damage self-test.
pub(super) fn weapon_is_type(weapon: &Handle, t: &str) -> bool {
    !weapon.is_null() && is_type(&item_id(weapon), t)
}
fn is_type(item: &Item, t: &str) -> bool {
    rt::static_call("WeaponObject", "IsOfType", &[A::P(item.as_ptr().cast()), A::N(rt::enum_value("gamedataItemType", t))]).is_some_and(|o| Val::of(&o).bool())
}
/// The stat of an object (StatsSystem.GetStatValue(Cast<StatsObjectID>(id), stat)).
pub(super) fn stat(id: u64, s: &str) -> f64 {
    let stats = super::game_system("GetStatsSystem");
    let sid = [id, 0u64];
    rt::num(&stats, "GetStatValue", &[A::P(sid.as_ptr().cast()), A::N(rt::enum_value("gamedataStatType", s))]).unwrap_or(0.0)
}

/// The NPCs (alive, each once) the targeting system finds within `max` of the player.
pub(super) fn npcs(pl: &Handle, max: f64) -> Vec<Handle> {
    let Some(mut q) = r::new_struct("TargetSearchQuery") else { return Vec::new() };
    let qv = r::val(&q);
    r::set(&qv, "testedSet", r::ev("TargetingSet", "Complete"));
    r::set(&qv, "maxDistance", max);
    r::set(&qv, "filterObjectByDistance", 1.0);
    r::set(&qv, "ignoreInstigator", 1.0);
    if let (Some(filter), Some(sf)) = (rt::global_call("TSF_NPC", &[]), qv.f("searchFilter")) {
        // SAFETY: the filter field and the global's result of the same type.
        unsafe { sf.ty.assign(sf.ptr, filter.as_ptr().cast()) };
    }
    let targeting = super::game_system("GetTargetingSystem");
    let Some((_, outs)) = rt::call_outs(&targeting, "GetTargetParts", &[A::H(pl), A::P(q.as_mut_ptr().cast_const().cast())], 1) else { return Vec::new() };
    let Some(parts) = outs.first() else { return Vec::new() };
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for part in r::items(&Val::of(parts)) {
        let comp = rt::static_call("TS_TargetPartInfo", "GetComponent", &[A::P(part.ptr.cast_const())]).map(|o| Val::of(&o).handle()).unwrap_or_else(Handle::null);
        let e = r::o(&comp, "GetEntity", &[]);
        if e.is_null() || !r::is_a(&e, "GameObject") || r::b(&e, "IsDead", &[]) {
            continue;
        }
        let id = entity_id(&e);
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        out.push(e);
    }
    out
}

// ---------------------------------------------------------------- the state
/// The enhanced melee's ticket of an attack the player started (VrMeleeEnhancedTicket).
struct Enhanced {
    side: usize,
    attack: Handle,
    weapon: Item,
    target: u64,
    created: f64,
    created_sim: f64,
    speed: f64,
    swing_dir: V3,
    finisher_armed: bool,
    finisher_eligible: bool,
    in_execution: bool,
    two_handed: bool,
    claimed: bool,
    confirmed: bool,
    combo: i32,
    multiplier: f64,
    native_damage: f64,
    serial: u64,
}
/// A stroke of the arm cyberware or the melee weapon (VrCyberwareSwing).
#[derive(Clone)]
pub(super) struct Swing {
    pub weapon: Handle,
    pub record: Handle,
    pub targets: Vec<u64>,
    pub number: i32,
    pub peak_speed: f64,
    pub chain: bool,
    pub landed: bool,
    /// The stroke's number among the player's swings (its identity).
    pub id: i32,
}
/// An attack a swing started (VrCyberwareAttackTicket).
struct AttackTicket {
    attack: Handle,
    time: f64,
    targets: Vec<u64>,
    intended: u64,
    weapon: Item,
}
#[derive(Default)]
pub(super) struct Combat {
    owner: usize,
    enhanced: Vec<Enhanced>,
    serial: u64,
    pub enhanced_disabled: bool,
    combo_target: u64,
    combo_count: i32,
    combo_last: f64,
    pub confirmed_hits: i32,
    pub last_base: f64,
    pub last_multiplier: f64,
    pub last_dealt: f64,
    pub last_speed: f64,
    pub last_two_handed: bool,
    /// The gameHitEvent's claimed ticket (`hit_ptr -> (serial, real_time)`).
    /// Retained briefly after `confirm_enhanced` so `HitReactionComponent::GetReactionType`
    /// (invoked via queued `HitReactionRequest` after `SendDamageEvents`) can still inspect the
    /// confirmed ticket's swing speed.
    hit_ticket: HashMap<usize, (u64, f64)>,
    event_identity: HashMap<usize, WeakHandle>,
    /// Thrown-weapon (`gamedataAttackType::Thrown`) `gameHitEvent` pointers eligible for `#50 Act of Mercy`.
    thrown_finisher_hits: Vec<(usize, f64)>,
    pub swings: [Option<Swing>; 2],
    tickets: Vec<AttackTicket>,
    pub swing_count: i32,
    pub attack_count: i32,
    pub hit_count: i32,
    pub last_native_damage: f64,
    pub last_hit_delay: f64,
    pub damage_events: i32,
    pub last_geometry: Vec<[f32; 4]>,
    chain_number: i32,
    chain_time: f64,
    chain_weapon: Item,
    pub chain_finals: i32,
    /// MEL-08: hits matched otherwise than by their stroke's own attack, and hits matched to none, logged (the first few).
    rematched_lines: u32,
    unmatched_lines: u32,
    leap_active: bool,
    leap_started: f64,
    leap_ended: f64,
    post_leap_active: bool,
    post_leap_until: f64,
    last_leaped_distance: f64,
    leap_count: i32,
}
// SAFETY: the handles are made, used and dropped on the game's main thread (the hooks, the mechanics' tick).
unsafe impl Send for Combat {}
static COMBAT: Mutex<Option<Combat>> = Mutex::new(None);
/// PlayerPuppet.OnDetach: drop all cached melee weapon/attack handles before the old world tears down.
pub(in crate::mechanics) fn detach() {
    flight::clear();
    flash::reset();
    cvr_rig::vrik::cyberware::set_fists_equipped(false);
    let old = COMBAT.lock().unwrap_or_else(|p| p.into_inner()).take();
    drop(old);
}
/// The state of `pl` (made anew for another player), the lock released before `f`'s engine calls only when `f` takes
/// care: the closures here read and write fields, the engine calls happen outside.
pub(super) fn with<T>(pl: &Handle, f: impl FnOnce(&mut Combat) -> T) -> T {
    let mut g = COMBAT.lock().unwrap_or_else(|p| p.into_inner());
    let owner = pl.instance as usize;
    if g.as_ref().is_none_or(|c| c.owner != owner) {
        *g = Some(Combat { owner, combo_last: -10.0, chain_time: -10.0, ..Combat::default() });
    }
    f(g.as_mut().expect("the combat state"))
}
/// MEL-33 (r94): the player leaves the world (a load): the strokes' state let go of while that world still stands --
/// the swings (each holds its weapon), the attacks' tickets and the enhanced tickets -- not when the next stroke after
/// the load makes the state anew for the new player. Whether there was one.
pub(super) fn session_end() -> bool {
    let old = COMBAT.lock().unwrap_or_else(|p| p.into_inner()).take();
    // dropped with the lock released
    old.is_some()
}

// ---------------------------------------------------------------- the weapon's attacks
fn melee_record(a: &Handle) -> bool {
    !a.is_null() && r::is_a(a, "Attack_GameEffect") && r::is_a(&r::o(a, "GetRecord", &[]), "Attack_Melee_Record")
}
fn attack_named(weapon: &Handle, name: &str) -> Handle {
    let a = rt::obj(weapon, "GetAttack", &[n(name)]);
    if r::is_a(&a, "Attack_GameEffect") {
        a
    } else {
        Handle::null()
    }
}
/// WeaponObject.VRGetMeleeAttack: a native melee record (strong, the combo's first, the current, any).
pub(super) fn melee_attack(weapon: &Handle, strong: bool) -> Handle {
    let mut a = Handle::null();
    if strong {
        a = attack_named(weapon, "MeleeStrongAttack0");
    }
    if a.is_null() {
        a = attack_named(weapon, "MeleeComboAttack0");
    }
    if melee_record(&a) {
        return a;
    }
    let cur = rt::obj(weapon, "GetCurrentAttack", &[]);
    if melee_record(&cur) {
        return cur;
    }
    if let Some(all) = rt::call(weapon, "GetAttacks", &[]) {
        for x in r::items(&Val::of(&all)) {
            let h = x.handle();
            if melee_record(&h) {
                return h;
            }
        }
    }
    Handle::null()
}
/// WeaponObject.VRMeleeReach: the Impact marker's physical reach for clubs and blades (VRBladeLocalEnd); a fist's
/// knuckle segment (10 cm), even when its record has a lunge.
pub(super) fn reach(weapon: &Handle) -> f64 {
    if is_type(&item_id(weapon), "Wea_Fists") {
        return 0.10;
    }
    let e = super::blade::local_end(weapon);
    f64::from((e[0] * e[0] + e[1] * e[1] + e[2] * e[2]).sqrt())
}
/// WeaponObject.VRMeleeDirection: along the blade to its Impact marker (the item's turn), a fist's forward.
pub(super) fn direction(weapon: &Handle) -> [f32; 4] {
    if is_type(&item_id(weapon), "Wea_Fists") {
        return super::belt::m::<[f32; 4]>(weapon, "GetWorldForward", &[]).unwrap_or([0.0, 1.0, 0.0, 0.0]);
    }
    let q = super::belt::m::<[f32; 4]>(weapon, "GetWorldOrientation", &[]).unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let d = super::blade::rotate(&q, &super::blade::local_end(weapon));
    super::blade::norm(&d)
}
/// Unified VR melee velocity threshold (m/s) for pushback reactions (`Impact` / `Stagger` / `Knockdown`):
/// below this, ordinary melee swings across all melee weapons route to native `animHitReactionType::Twitch`
/// (in-place flinch, zero step-back); at or above this, swings upgrade to `StrongAttack` with full native reactions.
pub(super) const MELEE_PUSHBACK_SPEED: f64 = 7.0;
/// Fast-swing (`x1.5` damage) velocity threshold (m/s) for Gorilla Arms and Fists.
pub(super) const FIST_FAST_SPEED: f64 = MELEE_PUSHBACK_SPEED;
/// Slight radial fist inflation (3.5 cm) applied strictly to Gorilla Arms and Fists hit-capsule sweeps.
const FIST_CONTACT_RADIUS_PAD: f32 = 0.035;

/// PlayerPuppet.VRCyberwareKind: 1 strong arms, 2 mantis blades, 3 monowire, 4 launcher, 0 anything else.
pub(super) fn kind(weapon: &Handle) -> i32 {
    if weapon.is_null() {
        return 0;
    }
    let id = item_id(weapon);
    for (k, t) in [(1, "Cyb_StrongArms"), (2, "Cyb_MantisBlades"), (3, "Cyb_NanoWires"), (4, "Cyb_Launcher")] {
        if is_type(&id, t) {
            return k;
        }
    }
    0
}
/// True strictly for Gorilla Arms (`Cyb_StrongArms`) and plain Fists (`Wea_Fists`).
pub(super) fn is_fist_or_gorilla(weapon: &Handle) -> bool {
    if weapon.is_null() {
        return false;
    }
    let id = item_id(weapon);
    is_type(&id, "Cyb_StrongArms") || is_type(&id, "Wea_Fists")
}

// ---------------------------------------------------------------- the combo chain
const CHAIN_WINDOW: f64 = 1.50;
/// VRMeleeChainLength: the weapon's AttacksNumber, and whether weapon and player combo infinitely.
fn chain_length(pl: &Handle, weapon: &Handle) -> (i32, bool) {
    let w = entity_id(weapon);
    let infinite = stat(w, "CanWeaponInfinitlyCombo") > 0.0 && stat(entity_id(pl), "CanMeleeInfinitelyCombo") > 0.0;
    (stat(w, "AttacksNumber") as i32, infinite)
}
/// VRMeleeChainAttack: the chain's next light stroke (the final one at its end), its number.
fn chain_attack(pl: &Handle, weapon: &Handle) -> (Handle, i32) {
    let now = sim_time();
    let (attacks, infinite) = chain_length(pl, weapon);
    let wid = item_id(weapon);
    let mut number = with(pl, |c| {
        if !same_item(&c.chain_weapon, &wid) || now < c.chain_time || now - c.chain_time > CHAIN_WINDOW {
            c.chain_number = 0;
        }
        c.chain_number
    });
    let mut attack = Handle::null();
    if !infinite && attacks > 1 && number + 1 >= attacks {
        attack = attack_named(weapon, "MeleeFinalAttack0");
    }
    if attack.is_null() {
        attack = attack_named(weapon, &format!("MeleeComboAttack{number}"));
    }
    if attack.is_null() {
        number = 0;
        attack = attack_named(weapon, "MeleeComboAttack0");
    }
    (attack, number)
}
/// VRMeleeChainLanded: the chain moves on once per stroke (a finisher ends it).
fn chain_landed(pl: &Handle, swing: &Swing) {
    let (attacks, infinite) = chain_length(pl, &swing.weapon);
    let subtype = r::o(&swing.record, "AttackSubtype", &[]);
    let mut next = swing.number + 1;
    let final_ = !subtype.is_null() && rt::num(&subtype, "Type", &[]) == Some(rt::enum_value("gamedataAttackSubtype", "FinalAttack"));
    if final_ {
        next = attacks;
    }
    if next >= attacks {
        next = i32::from(infinite);
    }
    let (now, wid) = (sim_time(), item_id(&swing.weapon));
    with(pl, |c| {
        if final_ {
            c.chain_finals += 1;
        }
        c.chain_number = next;
        c.chain_time = now;
        c.chain_weapon = wid;
    });
}

// ---------------------------------------------------------------- swings
fn held_item(pl: &Handle) -> Handle {
    let ts = super::belt::transactions();
    rt::obj(&ts, "GetItemInSlot", &[A::H(pl), A::Name(super::left_handed::held_slot(pl))])
}
/// PlayerPuppet.VRCyberwareBeginSwing: a stroke begun (its record, stamina, the muscles' pulse); false when refused.
pub(super) fn begin_swing(pl: &Handle, weapon: &Handle, side: i32, strong: bool, speed: f64) -> bool {
    if !(0..=1).contains(&side) || weapon.is_null() || holster_intent(pl) {
        return false;
    }
    if super::blade::kind(weapon) > 0 && !super::blade::allowed(pl, weapon) {
        return false;
    }
    let item = held_item(pl);
    if item.is_null() || !same_item(&item_id(&item), &item_id(weapon)) {
        return false;
    }
    let k = kind(weapon);
    let fist_dual = k == 1 || weapon_is_type(weapon, "Wea_Fists");
    let chained = k == 0 && !fist_dual && !strong;
    let mut number = if side == 0 { 1 } else { 0 };
    let mut attack = Handle::null();
    if k == 0 && !fist_dual {
        if strong {
            with(pl, |c| {
                c.chain_number = 0;
                c.chain_time = -10.0;
            });
        } else {
            (attack, number) = chain_attack(pl, weapon);
        }
    }
    if strong {
        attack = attack_named(weapon, &format!("MeleeStrongAttack{number}"));
        if attack.is_null() {
            attack = attack_named(weapon, "MeleeStrongAttack0");
        }
    }
    if attack.is_null() {
        attack = attack_named(weapon, &format!("MeleeComboAttack{number}"));
    }
    if attack.is_null() {
        attack = attack_named(weapon, "MeleeComboAttack0");
    }
    if attack.is_null() {
        attack = melee_attack(weapon, strong);
    }
    if attack.is_null() {
        return false;
    }
    let record = r::o(&attack, "GetRecord", &[]);
    if !r::is_a(&record, "Attack_Melee_Record") {
        return false;
    }
    let mut swing = Swing { weapon: weapon.clone(), record: record.clone(), targets: Vec::new(), number, peak_speed: speed.clamp(0.0, 30.0), chain: chained, landed: false, id: 0 };
    // Each hand starts a fresh target list on a verified controller
    // stroke. Keep the list across all segments and frames of that stroke.
    with(pl, |c| {
        c.swing_count += 1;
        swing.id = c.swing_count;
        c.swings[side as usize] = Some(swing);
    });
    // the stamina the record costs
    if let Some((_, outs)) = rt::call_outs(&record, "StaminaCost", &[], 1) {
        if let Some(costs) = outs.first() {
            let sid = [entity_id(weapon), 0u64];
            let cost = r::static_gi("RPGManager", "CalculateStatModifiers", &[A::P(costs.as_ptr().cast()), A::H(weapon), A::P(sid.as_ptr().cast())])
                .and_then(|o| Val::of(&o).num())
                .unwrap_or(0.0);
            if cost > 0.0 {
                rt::static_call("PlayerStaminaHelpers", "ModifyStamina", &[A::H(pl), A::N(-cost)]);
            }
        }
    }
    true
}
// ---------------------------------------------------------------- the attack
fn effect_defs() -> Option<Handle> {
    let defs = super::boards::defs().ok()?;
    super::boards::definition(&defs, "EffectSharedData").ok().cloned()
}
/// EffectData.Set<kind>(effect's shared data, EffectSharedData.<field>, value).
fn set_effect(data: &Owned, defs: &Handle, field: &str, setter: &str, value: A) {
    let Ok(id) = super::boards::field(defs, field) else { return };
    rt::static_call("EffectData", setter, &[A::P(data.as_ptr().cast()), A::P(id), value]);
}
/// VRCyberwareAttack: the swing's record as an Attack_GameEffect, a box from the contact along the blow (a blade
/// impact: along its own real segment, or the edge cut's chord from outside), started; its ticket and the enhanced
/// melee's registered, the attack's person and impact noted for the damage pipeline.
/// The half of the attack's box against a target whose hit shapes are boxes (a mech): measured on the Minotaur, 0.08
/// finds no shape, 0.3 does.
pub(super) const WIDE_HALF: f64 = 0.30;
pub(super) fn recent_blade_contact(pl: &Handle, weapon: &Handle, target: u64, side: usize, now: f64) -> bool {
    if weapon.is_null() {
        return false;
    }
    let id = item_id(weapon);
    with(pl, |c| {
        c.enhanced.iter().rev().any(|t| {
            t.target == target && t.side == side && (t.confirmed || t.claimed) && same_item(&t.weapon, &id) && t.created >= now - 0.14
        })
    })
}

// A sustained press can seat without ever crossing the swing speed threshold.
// Submit a single ordinary light strike at the verified contact. The engine
// still resolves armour, resistances, health, hit reactions and finishers.
pub(super) fn pressure_strike(pl: &Handle, weapon: &Handle, npc: &Handle, side: usize, point: [f32; 3], axis: [f32; 3]) -> bool {
    let _g = super::blade::lock();
    let id = entity_id(npc);
    if id == 0
        || !r::is_a(npc, "NPCPuppet")
        || r::b(npc, "IsDead", &[])
        || super::blade::sb("GameObject", "IsFriendlyTowardsPlayer", &[A::H(npc)])
        || super::vr_perks::is_execution_target(id)
        || super::vr_perks::finisher_action_active()
    {
        return false;
    }
    // If the normal sweep missed its damage shapes, preserve the
    // original speed for linear damage and local impulse scaling.
    let wid = item_id(weapon);
    let now = real_time();
    let speed = with(pl, |c| {
        c.enhanced
            .iter()
            .rev()
            .filter(|t| t.side == side && t.target == id && same_item(&t.weapon, &wid) && (0.0..0.22).contains(&(now - t.created)))
            .map(|t| t.speed)
            .fold(f64::from(cvr_settings::melee_force::strike_speed()), f64::max)
    });
    let idx = if kind(weapon) == 2 { side as i32 } else { 1 };
    if !begin_swing(pl, weapon, idx, false, speed) {
        return false;
    }
    let centre = point.map(f64::from);
    let dir = axis.map(f64::from);
    attack(pl, idx, sub(centre, mul(dir, 0.12)), add(centre, mul(dir, 0.25)), id, 0.09, None)
}

fn attack(pl: &Handle, side: i32, contact: V3, target: V3, target_id: u64, radius: f64, impact: Option<super::blade::Sh<super::blade::Impact>>) -> bool {
    let _g = super::blade::lock();
    let Some(swing) = with(pl, |c| c.swings.get(side as usize).and_then(|s| s.clone())) else { return false };
    deliver(pl, side, contact, target, target_id, radius, impact, swing, None)
}

/// The off-hand blade needs the same attack context, target ticket, effect data
/// and hit callback as a drawn implant. Never displace the weapon hand's swing.
pub(super) fn hybrid_strike(pl: &Handle, hit: &super::blade_protocol::hybrid::HybridHitEvent) -> bool {
    let _g = super::blade::lock();
    let weapon = held_item(pl);
    if weapon.is_null() || hit.npc.is_null() || r::b(&hit.npc, "IsDead", &[]) { return false; }
    let rec = if hit.strong { "MantisBladesAttacks.MantisBladesStrongAttack1" } else { "MantisBladesAttacks.MantisBladesComboAttack1" };
    let record = rt::static_obj("TweakDBInterface", "GetAttackRecord", &[A::Name(red4ext_abi::tweakdbid::from_name(rec))]);
    if record.is_null() { return false; }
    let centre = hit.hit_pos.map(f64::from);
    let dir = norm(sub(hit.tip.map(f64::from), hit.base.map(f64::from)));
    let swing = Swing { weapon, record, targets: Vec::new(), number: 0, peak_speed: f64::from(hit.speed).min(30.0), chain: false, landed: false, id: 0 };
    // The game can build the damage shapes one simulation step after the blade ray,
    // particularly on an outstretched arm. Carry the query through that same NPC.
    // Neither the blade mesh nor the ray deciding eligibility gets any extra reach.
    // The ticket below admits just this contact and rejects collateral targets.
    let id = entity_id(&hit.npc);
    if id == 0 { return false; }
    deliver(pl, hit.side as i32, sub(centre, mul(dir, 0.32)), add(centre, mul(dir, 0.56)),
        id, 0.215, None, swing, Some(hit))
}

fn deliver(pl: &Handle, side: i32, contact: V3, target: V3, target_id: u64, radius: f64,
    impact: Option<super::blade::Sh<super::blade::Impact>>, swing: Swing, hybrid: Option<&super::blade_protocol::hybrid::HybridHitEvent>) -> bool {
    let now = super::gesture_time::now();
    let hand = if hybrid.is_none() && side == 1 && super::weapon_in_left_hand() && kind(&swing.weapon) != 2 {
        0
    } else {
        side as usize
    };
    let eid = if hybrid.is_none() && super::blade::pierce::is_piercing(hand) {
        entity_id(&swing.weapon)
    } else {
        0
    };
    if eid != 0 && super::blade::pierce::seated_contact(hand, eid, target_id, false) {
        return false;
    }
    let slow = super::melee_slow::slowed();
    with(pl, |c| c.tickets.retain(|t| now - t.time <= 2.0));
    let Some(ctx) = r::new_struct("AttackInitContext") else { return false };
    let cv = r::val(&ctx);
    r::set_h(&cv, "record", &swing.record);
    r::set_h(&cv, "instigator", pl);
    // the attacking puppet is the source, as in the flat game: hit reactions read its weapon type from it
    r::set_h(&cv, "source", pl);
    r::set_h(&cv, "weapon", &swing.weapon);
    let att = r::so("IAttack", "Create", &[A::P(r::ptr(&ctx))]);
    if !r::is_a(&att, "Attack_GameEffect") {
        return false;
    }
    let effect = rt::obj(&att, "PrepareAttack", &[A::H(pl)]);
    if effect.is_null() {
        return false;
    }
    let mut target = target;
    let mut dir = norm(sub(target, contact));
    if dist(contact, target) < 0.01 {
        dir = if weapon_is_type(&swing.weapon, "Wea_Fists") {
            match (
                cvr_rig::vrik::cyberware::fist_point(side, 0),
                cvr_rig::vrik::cyberware::fist_point(side, 1),
            ) {
                (Some(a), Some(b)) => norm(sub(
                    [f64::from(b[0]), f64::from(b[1]), f64::from(b[2])],
                    [f64::from(a[0]), f64::from(a[1]), f64::from(a[2])],
                )),
                _ => norm(f3(direction(&swing.weapon))),
            }
        } else if kind(&swing.weapon) == 0 {
            norm(f3(direction(&swing.weapon)))
        } else {
            let p = |i: i32| native::<[f32; 4]>("VRCyberwarePoint", &[Value::Int32(side), Value::Int32(i)]).map_or([0.0; 3], f3);
            norm(sub(p(1), p(0)))
        };
    }
    // MEL-01 (r71): the contact's travel this frame, the stroke's direction for a push
    let stroke_motion = if dist(contact, target) >= 0.001 { sub(target, contact) } else { dir };
    // the sweep begins outside the touched body, even when the segment crossed its centre between samples
    let mut start = contact;
    let mut radius = radius;
    if let Some(im) = &impact {
        // the real segment in its own direction: a box down the broad proxy normal returns hits away from the blade
        let mut i = im.borrow_mut();
        start = f3(i.a);
        target = f3(i.b);
        if i.edge_stroke != 0 {
            // the clipped chord kept for damage; the hit representation acquired along the shaft from outside
            let Some(cut) = i.cut_shape.clone() else { return false };
            if cut.reverse_query {
                (start, target) = (f3(i.b), f3(i.a));
            }
        } else if i.sweep_from[3] > 0.5 && super::blade::dist(&i.sweep_from, &i.sweep_to) >= 0.02 {
            start = f3(i.sweep_from);
            target = f3(i.sweep_to);
        }
        dir = norm(sub(target, start));
        radius = f64::from(super::blade::box_half_extent());
        if i.edge_stroke == 0 && i.parent_serial == 0 && !i.thrust {
            // Start outside a grazing contact, even if a fast return began
            // inside the target. Only the validated target and its original
            // segment can claim this query in the damage hook.
            start = sub(start, mul(dir, 0.045));
            target = add(target, mul(dir, 0.045));
            radius = radius.max(f64::from(super::blade::swipe::CONTACT_SKIN) + 0.012);
        }
        i.swing = Some((side, swing.clone()));
    }
    // The rig has already verified the swept contact against this NPC's
    // hit representation. Give the native effect room to intersect that
    // same shape at grazing entry, including a very short contact chord.
    // The pipeline still rejects every other target and repeated callbacks.
    if impact.is_none() {
        // A club can traverse just 2-3 cm before first contact. The game
        // effect can miss that entry even though the NPC shape was crossed.
        // Pad the delivery box only, never the eligibility sweep above it.
        let club = ["Wea_OneHandedClub", "Wea_TwoHandedClub", "Wea_Melee"]
            .iter().any(|kind| weapon_is_type(&swing.weapon, kind));
        let pad = if club { 0.10 } else { 0.05 };
        start = sub(start, mul(dir, pad));
        target = add(target, mul(dir, pad));
        radius = radius.max(if club { 0.10 } else { 0.085 });
    }
    // A MECH'S HIT SHAPES ARE BOXES lying deeper than its armour's surface: a sweep with the blade's few centimetres
    // of box that touches the body finds none of them (the effect hands no hit at all); with a box of WIDE_HALF it
    // reaches them, as the flat game's wide melee box does. Only for a target with box shapes.
    let wide = super::find_entity(target_id).ok().is_some_and(|e| {
        let comp = super::blade::hit_representation(&e);
        !comp.is_null() && crate::blade_natives::has_box_shapes(comp.instance.cast())
    });
    if wide {
        radius = radius.max(WIDE_HALF);
        if let Some(im) = &impact {
            im.borrow_mut().wide = true;
        }
    }
    // tests: the sweep begun CVR_MELEE_EFFECT_BACK metres further back, its box's half CVR_MELEE_EFFECT_HALF
    static EFFECT_OVERRIDES: std::sync::OnceLock<(Option<f64>, Option<f64>)> = std::sync::OnceLock::new();
    let &(env_back, env_half) = EFFECT_OVERRIDES.get_or_init(|| {
        let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
        (env("CVR_MELEE_EFFECT_BACK"), env("CVR_MELEE_EFFECT_HALF"))
    });
    if let Some(back) = env_back.filter(|b| (0.0..=2.0).contains(b)) {
        start = sub(start, mul(dir, back));
    }
    if let Some(half) = env_half.filter(|h| (0.01..=1.0).contains(h)) {
        radius = half;
    }
    let range = dist(start, target);
    if melee_trace_on() {
        cvr_host::log!("[melee-trace] the attack's sweep: from {start:?} along {dir:?}, {range:.3} m, box half {radius:.3} (box-shaped target {wide})\n");
    }
    let Some(data) = rt::call(&effect, "GetSharedData", &[]) else { return false };
    if let Some(defs) = effect_defs() {
        // ToVariant(attack) of main's ref<Attack_GameEffect>: the Variant typed by the variable's class (the native
        // name of Attack_GameEffect), not by IAttack -- the effect reads the attack out of it by its type
        let rtti = red4ext_abi::rtti::RttiSystem::get();
        let attack_type = rtti
            .and_then(|r| r.get_type(CName::hashed("handle:gameAttack_GameEffect")))
            .or_else(|| rtti.and_then(|r| r.get_type(CName::hashed("handle:IAttack"))));
        if let Some(ty) = attack_type {
            if let Some(mut h) = Owned::of_type(ty) {
                // SAFETY: a handle value of its own type, assigned from ours.
                unsafe { ty.assign(h.as_mut_ptr().cast(), (&att as *const Handle).cast()) };
                if let Some(var) = super::menu_rt::variant_of(&h) {
                    set_effect(&data, &defs, "attack", "SetVariant", A::P(var.as_ptr().cast()));
                }
            }
        }
        let bx = v4([radius * 2.0; 3], 0.0);
        let pos = v4(start, 1.0);
        let fwd = v4(dir, 0.0);
        set_effect(&data, &defs, "box", "SetVector", A::P(bx.as_ptr().cast()));
        // Give a verified off-hand contact several simulation updates to resolve
        // under frame generation. This is one attack with one claim, never a retry.
        let lifetime = if hybrid.is_some() { 0.12 } else { 0.05 };
        set_effect(&data, &defs, "duration", "SetFloat", A::N(super::melee_slow::world_secs(lifetime, slow)));
        set_effect(&data, &defs, "position", "SetVector", A::P(pos.as_ptr().cast()));
        if let Some(q) = rt::static_call("Quaternion", "BuildFromDirectionVector", &[A::P(fwd.as_ptr().cast())]) {
            set_effect(&data, &defs, "rotation", "SetQuat", A::P(q.as_ptr().cast()));
        }
        set_effect(&data, &defs, "forward", "SetVector", A::P(fwd.as_ptr().cast()));
        set_effect(&data, &defs, "range", "SetFloat", A::N(range));
        set_effect(&data, &defs, "attackNumber", "SetInt", A::N(f64::from(swing.number)));
        set_effect(&data, &defs, "impactOrientationSlot", "SetName", A::Name(name_of(rt::call(&swing.record, "ImpactFxSlot", &[]))));
        let charge = rt::static_num("WeaponObject", "GetWeaponChargeNormalized", &[A::H(&swing.weapon)]).unwrap_or(0.0);
        set_effect(&data, &defs, "charge", "SetFloat", A::N(charge));
        let monowire_cleave = super::vr_perks::monowire_cleave_active() && kind(&swing.weapon) == 3;
        set_effect(&data, &defs, "meleeCleave", "SetBool", A::B(monowire_cleave));
        // ToVariant(swing.weapon.GetFxPackage()): the Variant typed by the function's declared result
        let fx = rt::call(&swing.weapon, "GetFxPackage", &[]);
        let fx_set = match fx.as_ref().and_then(super::menu_rt::variant_of) {
            Some(var) => {
                set_effect(&data, &defs, "fxPackage", "SetVariant", A::P(var.as_ptr().cast()));
                true
            }
            None => false,
        };
        if melee_trace_on() {
            cvr_host::log!(
                "[melee-trace] the attack's effect: fxPackage {} (GetFxPackage {}), a blade impact {}\n",
                if fx_set { "set" } else { "NOT set" },
                if fx.is_some() { "answered" } else { "failed" },
                impact.is_some()
            );
        }
        set_effect(&data, &defs, "playerOwnedWeapon", "SetBool", A::B(true));
    }
    if let Some(h) = hybrid {
        super::blade_protocol::hybrid::register_hybrid_attack(att.instance as usize, target_id, real_time(), h);
    }
    super::blade::note_attack(&att, target_id, impact.clone(), swing.chain, side as usize);
    let geometry = vec![v4(contact, 1.0), v4(target, 1.0), v4(start, 1.0), v4(dir, range)];
    let wid = item_id(&swing.weapon);
    with(pl, |c| {
        c.last_geometry = geometry;
        c.tickets.push(AttackTicket { attack: att.clone(), time: now, targets: Vec::new(), intended: target_id, weapon: wid });
    });
    let serial = register_attack(pl, &att, &swing.weapon, target_id, swing.peak_speed, dir, hand);
    // MEL-01 (r71): the attack's stroke noted for its hit's reaction, push and pulse
    super::melee_force::note_attack(&att, &swing.weapon, side, target_id, contact, stroke_motion, swing.peak_speed, impact.as_ref());
    let started = r::b(&att, "StartAttack", &[]);
    if started && eid != 0 {
        super::blade::pierce::seated_contact(hand, eid, target_id, true);
    }
    // SLO-01 (r103): a strike in slow motion holds the view (CAM-05) and is told
    if let Some(scale) = slow {
        super::melee_slow::strike(scale, side, &swing.weapon, &att, swing.number, swing.peak_speed, target_id, started, super::melee_slow::world_secs(0.05, slow));
    }
    if impact.is_some() && std::env::var("CVR_BLADE_COMBAT_TEST").is_ok_and(|v| v == "1") {
        cvr_host::log!(
            "[blade-combat] the blade's attack {:#x}: the box from {start:?} to {target:?} (half {radius:.3}, range {range:.3}), started {started}\n",
            att.instance as usize
        );
    }
    if !started {
        let a = att.instance as usize;
        with(pl, |c| c.tickets.retain(|t| t.attack.instance as usize != a));
        cancel_attack(pl, serial);
        return false;
    }
    if impact.is_none() && swing.chain && !swing.landed {
        chain_landed_once(pl, side, &swing);
    }
    with(pl, |c| c.attack_count += 1);
    true
}
/// A chained stroke reached a body: marked landed once, the chain moved on (VRMeleeChainLanded).
pub(super) fn chain_landed_once(pl: &Handle, side: i32, swing: &Swing) {
    if !swing.chain {
        return;
    }
    let first = with(pl, |c| match c.swings.get_mut(side as usize).and_then(|s| s.as_mut()) {
        Some(s) if s.id == swing.id && !s.landed => {
            s.landed = true;
            true
        }
        _ => false,
    });
    if first {
        chain_landed(pl, swing);
    }
}
fn mark_target(pl: &Handle, side: i32, id: u64) {
    with(pl, |c| {
        if let Some(s) = c.swings.get_mut(side as usize).and_then(|s| s.as_mut()) {
            s.targets.push(id);
        }
    });
}
/// VRCyberwareOrdinaryContact: a melee weapon's touch -- the right hand's stroke, a target once a deliberate stroke
/// (a blade impact may cut again on a new reversal); the hand feels it, a blade only on its damage event.
pub(super) fn ordinary_contact(pl: &Handle, weapon: &Handle, target: &Handle, contact: &[f32; 4], hit: &[f32; 4], passive: bool, impact: Option<super::blade::Sh<super::blade::Impact>>) -> i32 {
    if weapon.is_null() || holster_intent(pl) {
        return 0;
    }
    let w = weapon.instance as usize;
    if target.is_null() {
        return 0;
    }
    let tid = entity_id(target);
    let touched = with(pl, |c| c.swings[1].as_ref().filter(|s| s.weapon.instance as usize == w).map(|s| s.targets.contains(&tid)));
    let Some(touched) = touched else { return 0 };
    if passive || (touched && impact.is_none()) {
        return 0;
    }
    let local = impact.is_some();
    if attack(pl, 1, f3(*contact), f3(*hit), tid, 0.175, impact) {
        if !local {
            mark_target(pl, 1, tid);
            native::<()>("VRHapticEvent", &[Value::Int32(14), Value::Int32(guard_hands(pl))]);
        }
        return 1;
    }
    0
}
/// PlayerPuppet.VRMeleeSweepHit: a blade's sweep (VRBladeSweep); another weapon's segment as the arm's contacts.
#[allow(clippy::too_many_arguments)]
pub(super) fn sweep_hit(pl: &Handle, weapon: &Handle, start: [f32; 4], end: [f32; 4], prev_start: [f32; 4], prev_end: [f32; 4], radius: f64, passive: bool, tracked: impl Into<super::blade::swipe::Motion>, begin_on_contact: bool, strong: bool, speed: f64) -> i32 {
    if weapon.is_null() || holster_intent(pl) {
        return 0;
    }
    if super::blade::kind(weapon) > 0 {
        return super::blade::sweep(pl, weapon, &prev_start, &prev_end, &start, &end, passive, begin_on_contact, tracked, strong, speed);
    }
    // Blunt weapons share a claim for the whole physical stroke. A gap
    // between a shoulder and chest must not authorize a second impact.
    contacts(pl, weapon, 1, &[f3(start), f3(end)], &[f3(prev_start), f3(prev_end)], radius, passive, begin_on_contact, strong, speed, 0.0)
}
/// PlayerPuppet.VRCyberwareContacts: each segment of the arm's (or the weapon's) points swept from the last check by
/// "Melee" rays; a hostile person's hit shape crossed (VRBladeSweptContact) is struck once per stroke --
/// beginning the stroke on that contact when asked.
#[allow(clippy::too_many_arguments)]
pub(super) fn contacts(pl: &Handle, weapon: &Handle, side: i32, points: &[V3], previous: &[V3], radius: f64, passive: bool, mut begin_on_contact: bool, strong: bool, speed: f64, skin: f32) -> i32 {
    if passive { return 0; }
    let rails = points.len() == super::hammer::POINTS && !weapon.is_null() && super::blade::hammer(weapon);
    let sq = super::game_system("GetSpatialQueriesSystem");
    if weapon.is_null() || !(0..=1).contains(&side) || points.len() < 2 || points.len() > 46 || previous.len() != points.len() || holster_intent(pl) || sq.is_null() {
        return 0;
    }
    let w = weapon.instance as usize;
    let has_swing = |pl: &Handle| with(pl, |c| c.swings[side as usize].as_ref().is_some_and(|s| s.weapon.instance as usize == w));
    let item = held_item(pl);
    if item.is_null() || item.instance != weapon.instance {
        return 0;
    }
    let p4 = |v: V3| [v[0] as f32, v[1] as f32, v[2] as f32, 1.0f32];
    let mut count = 0;
    // A hammer supplies independent pairs, never sweep between rails.
    for i in (0..points.len() - 1).step_by(if rails { 2 } else { 1 }) {
        let (old_a, old_b, a, b) = (p4(previous[i]), p4(previous[i + 1]), p4(points[i]), p4(points[i + 1]));
        let moving = super::blade::dist(&old_a, &a) > 0.001 || super::blade::dist(&old_b, &b) > 0.001;
        let mut trace = super::blade::Trace::zeroed();
        if super::blade::swept_trace(&sq, &old_a, &old_b, &a, &b, !moving, true, &mut trace).is_none() {
            continue;
        }
        let npc = trace.entity();
        let trace_on = !passive && std::env::var("CVR_MELEE_TRACE").is_ok_and(|v| v == "1");
        // MEL-16 (r77): a downed person (defeated, unconscious, incapacitated, not dead) is struck as well
        let active = r::is_a(&npc, "NPCPuppet") && r::b(&npc, "IsActive", &[]);
        let down = if active { None } else { super::melee_force::downed(&npc) };
        // MEL-17 (r78): a dead body is struck as well (the game takes the hit without damage: its blood, a blade's cut)
        let dead = !active && down.is_none() && super::melee_force::corpse(&npc);
        let strike = r::is_a(&npc, "NPCPuppet") && (active || down.is_some() || dead) && (dead || !r::b(&npc, "IsDead", &[])) && !super::blade::sb("GameObject", "IsFriendlyTowardsPlayer", &[A::H(&npc)]);
        // MEL-01 (r71): a ragdoll the stroke goes through (a corpse, a body knocked over) is pushed along it; MEL-17: a
        // dead body it strikes as well, as before
        if !strike || dead {
            if moving && !passive && !npc.is_null() {
                let end = if super::blade::dist(&old_b, &b) >= super::blade::dist(&old_a, &a) { (old_b, b) } else { (old_a, a) };
                let travel = [end.1[0] - end.0[0], end.1[1] - end.0[1], end.1[2] - end.0[2], 0.0];
                super::melee_force::touch_body(&npc, trace.position(), travel, speed, weapon);
            }
        }
        if !strike {
            if trace_on {
                let class = if npc.is_null() { String::from("nothing") } else { super::belt::class_name(&npc) };
                cvr_host::log!("[melee-trace] contacts: segment {i} traced {class}: not a hostile active person\n");
            }
            continue;
        }
        let id = entity_id(&npc);
        let shapes = super::blade::hit_representation(&npc);
        let ends = [old_a, old_b, a, b].map(|p| super::blade::p3(&p));
        let mut overlap = crate::blade_natives::swept_contact(shapes.instance.cast(), &ends, Some(&ends[2]));
        // Retain the anatomical contact if the centre line caught it.
        // Otherwise sweep the knuckle or blade thickness against this
        // same hostile NPC's hit shapes. A ray alone never awards a hit.
        if skin > 0. && overlap[3] < 0.5 {
            overlap = crate::blade_natives::blade_contact(shapes.instance.cast(), &ends, Some(&ends[2]), skin);
        }
        if trace_on {
            cvr_host::log!("[melee-trace] contacts: segment {i} traced a person (hit shapes {}): overlap {overlap:?}\n", !shapes.is_null());
        }
        // All tracked strokes retain a claim through brief gaps in contact.
        if overlap[3] <= 0.5 && dead && moving && !passive {
            super::melee_force::corpse_missed("its trace crossed none of the body's hit shapes");
        }
        let already = !begin_on_contact && with(pl, |c| c.swings[side as usize].as_ref().filter(|s| s.weapon.instance as usize == w).is_some_and(|s| s.targets.contains(&id)));
        // SLO-01 (r103): in slow motion, an active stroke that crossed a person and did not strike is told
        if moving && !passive && (overlap[3] <= 0.5 || already) && super::melee_slow::slowed().is_some() {
            super::melee_slow::passed(
                side,
                &npc,
                if overlap[3] > 0.5 { "this stroke struck them already (once while it stays in touch)" } else { "its trace met the body but crossed none of its hit shapes" },
            );
        }
        if overlap[3] > 0.5 && moving && !passive && !already {
            let mut from = super::blade::lerp(&old_a, &old_b, overlap[1]);
            let mut to = super::blade::lerp(&a, &b, overlap[1]);
            if super::blade::dist(&from, &to) < 0.001 {
                from = super::blade::lerp(&old_a, &a, overlap[0]);
                to = super::blade::lerp(&old_b, &b, overlap[0]);
            }
            if begin_on_contact {
                // MEL-05 (r72): a touch slower than the strike speed only touches
                if !super::melee_force::fast_enough(speed) {
                    return count;
                }
                if !begin_swing(pl, weapon, side, strong, speed) {
                    return count;
                }
                begin_on_contact = false;
            }
            if has_swing(pl) && attack(pl, side, f3(from), f3(to), id, radius.clamp(0.02, 0.10), None) {
                mark_target(pl, side, id);
                count += 1;
                if let Some(how) = down {
                    super::melee_force::note_downed(how);
                }
                if dead {
                    super::melee_force::struck_corpse(pl, weapon, &npc);
                }
                if rails { return count; }
            }
        }
    }
    count
}

// ---------------------------------------------------------------- enhanced melee
fn two_hand_eligible(weapon: &Handle) -> bool {
    let id = item_id(weapon);
    !weapon.is_null() && ["Wea_Katana", "Wea_OneHandedClub", "Wea_TwoHandedClub"].iter().any(|t| is_type(&id, t))
}
fn multiplier(hit: i32, speed: f64, fast: f64, two_handed: bool, weapon_kind: &str) -> f64 {
    let combo = 1.0 + f64::from(hit.clamp(1, 10) - 1) / 9.0;
    if cvr_settings::melee_force::damage_on() {
        let full = f64::from(cvr_settings::melee_force::full_speed());
        return combo * if two_handed { 2.0 } else { 1.0 } * cvr_settings::melee_force::swing_factor(weapon_kind, speed, full);
    }
    combo * if two_handed { 2.0 } else { 1.0 } * if speed >= fast { 1.5 } else { 1.0 }
}
/// VRMeleeRegisterAttack: the ticket the hit will be matched to (its serial; 0 for none).
fn register_attack(pl: &Handle, att: &Handle, weapon: &Handle, target: u64, speed: f64, swing_dir: V3, side: usize) -> u64 {
    let (now, sim) = (real_time(), sim_time());
    let two = two_hand_eligible(weapon) && native::<bool>("VRMeleeTwoHandedActive", &[]) == Some(true);
    let finisher_armed = super::vr_perks::is_finisher_trigger_held();
    let wid = item_id(weapon);
    with(pl, |c| {
        c.enhanced.retain(|t| {
            if t.confirmed {
                now >= t.created && now - t.created <= 2.0
            } else {
                now >= t.created && now - t.created <= 10.0 && sim >= t.created_sim && sim - t.created_sim <= 0.50
            }
        });
        c.hit_ticket.retain(|_, &mut (serial, ts)| {
            now >= ts && now - ts <= 2.0 && c.enhanced.iter().any(|t| t.serial == serial)
        });
        if att.is_null() || weapon.is_null() {
            return 0;
        }
        c.serial += 1;
        let serial = c.serial;
        c.enhanced.push(Enhanced {
            side,
            attack: att.clone(),
            weapon: wid,
            target,
            created: now,
            created_sim: sim,
            speed: speed.clamp(0.0, 30.0),
            swing_dir,
            finisher_armed,
            finisher_eligible: false,
            in_execution: false,
            two_handed: two,
            claimed: false,
            confirmed: false,
            combo: 0,
            multiplier: 1.0,
            native_damage: 0.0,
            serial,
        });
        serial
    })
}
fn cancel_attack(pl: &Handle, serial: u64) {
    with(pl, |c| c.enhanced.retain(|t| t.serial != serial));
}
fn record_id(att: &Handle) -> u64 {
    name_of(rt::call(&r::o(att, "GetRecord", &[]), "GetID", &[]))
}
fn is_melee_attack(attack_data: &Handle) -> bool {
    let t = rt::call(attack_data, "GetAttackType", &[]).and_then(|o| Val::of(&o).num()).unwrap_or(-1.0);
    rt::static_call("AttackData", "IsMelee", &[A::N(t)]).is_some_and(|o| Val::of(&o).bool())
}
/// VRMeleeApplyEnhancedHit: a hit matched to the attack it came from gets the combo, two-hand and speed multiplier.
fn apply_enhanced(pl: &Handle, hit: &Handle) {
    // hitEvent.attackData: a field (there is no method of the name: a call of one only missed first)
    let data = rt::field(hit, "attackData").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let computed = rt::field(hit, "attackComputed").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let target = rt::field(hit, "target").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if rt::field(hit, "projectionPipeline").is_some_and(|v| v.bool()) || data.is_null() || computed.is_null() || target.is_null() {
        return;
    }
    let key = hit.instance as usize;
    if !is_melee_attack(&data) {
        return;
    }
    let already_pending = with(pl, |c| {
        c.event_identity.get(&key).is_some_and(|ev| ev.ref_count == hit.ref_count) && c.hit_ticket.get(&key).is_some_and(|&(serial, _)| {
            c.enhanced.iter().any(|t| t.serial == serial && !t.confirmed)
        })
    });
    if already_pending {
        return;
    }
    let weapon = r::o(&data, "GetWeapon", &[]);
    let definition = r::o(&data, "GetAttackDefinition", &[]);
    if weapon.is_null() || definition.is_null() {
        return;
    }
    let (now, sim) = (real_time(), sim_time());
    let (tid, wid, rid) = (entity_id(&target), item_id(&weapon), record_id(&definition));
    // the candidate tickets' records, read outside the lock
    let candidates: Vec<(u64, u64)> = with(pl, |c| {
        c.enhanced
            .iter()
            .rev()
            .filter(|t| !t.claimed && t.target == tid && same_item(&t.weapon, &wid) && now >= t.created && now - t.created <= 10.0 && sim >= t.created_sim && sim - t.created_sim <= 0.35)
            .map(|t| (t.serial, t.attack.instance as usize as u64))
            .collect()
    });
    let attacks: Vec<(u64, Handle)> = with(pl, |c| c.enhanced.iter().filter(|t| candidates.iter().any(|x| x.0 == t.serial)).map(|t| (t.serial, t.attack.clone())).collect());
    let Some(serial) = candidates.iter().map(|x| x.0).find(|s| attacks.iter().any(|(a, h)| a == s && super::blade::same_attack(h, &definition) && record_id(h) == rid)) else { return };
    let follow = super::blade::attack_is_follow(&definition);
    let native_damage = rt::num(&computed, "GetTotalAttackValue", &[A::N(rt::enum_value("gamedataStatPoolType", "Health"))]).unwrap_or(0.0);
    let fast = if is_fist_or_gorilla(&weapon) { FIST_FAST_SPEED } else { 6.0 };
    let weapon_kind = super::melee_force::kind_of(&weapon);
    let (mult, check_finisher) = with(pl, |c| {
        let (combo_target, combo_count, combo_last, disabled) = (c.combo_target, c.combo_count, c.combo_last, c.enhanced_disabled);
        let Some(t) = c.enhanced.iter_mut().find(|t| t.serial == serial) else { return (None, false) };
        t.claimed = true;
        t.native_damage = native_damage;
        t.combo = 1;
        if t.target == combo_target && now >= combo_last && now - combo_last <= 5.0 {
            t.combo = (combo_count + 1).min(10);
        }
        t.multiplier = if disabled || follow {
            1.0
        } else {
            let base = multiplier(t.combo, t.speed, fast, t.two_handed, weapon_kind);
            if t.speed >= 3.2 { base * super::vr_perks::melee_speed_damage_mult() } else { base }
        };
        let (m, speed, two) = (t.multiplier, t.speed, t.two_handed);
        let chain = t.combo;
        let want_fin = (t.finisher_armed || super::vr_perks::is_finisher_trigger_held())
            && speed >= super::vr_perks::MIN_STRIKE_FINISHER_SPEED;
        c.hit_ticket.retain(|_, &mut (s, ts)| {
            now >= ts && now - ts <= 2.0 && c.enhanced.iter().any(|t| t.serial == s)
        });
        c.event_identity.retain(|p,_| c.hit_ticket.contains_key(p));
        c.event_identity.insert(key, WeakHandle::from_handle(hit));
        c.hit_ticket.insert(key, (serial, now));
        c.last_base = native_damage;
        c.last_multiplier = m;
        c.last_speed = speed;
        c.last_two_handed = two;
        (Some((m,speed,two,chain)), want_fin)
    });
    let exec_target = super::vr_perks::is_execution_target(tid);
    let mut is_finisher_start = false;
    if exec_target {
        with(pl, |c| {
            if let Some(t) = c.enhanced.iter_mut().find(|t| t.serial == serial) {
                t.in_execution = true;
            }
        });
    } else if check_finisher && super::vr_perks::check_native_finisher_candidate(pl, &weapon, &target, false) {
        is_finisher_start = true;
        with(pl, |c| {
            if let Some(t) = c.enhanced.iter_mut().find(|t| t.serial == serial) {
                t.finisher_eligible = true;
            }
        });
    }
    if let Some((m,speed,two,chain)) = mult {
        rt::call(&computed, "MultAttackValue", &[A::N(m)]);
        if std::env::var("CVR_MELEE_TRACE").is_ok_and(|v| v == "1") {
            let result = rt::num(&computed, "GetTotalAttackValue", &[A::N(rt::enum_value("gamedataStatPoolType", "Health"))]).unwrap_or(0.0);
            cvr_host::log!("[swing-scale] {weapon_kind} v {speed:.5} two {two} chain {chain} follow {follow} factor {m:.6} base {native_damage:.4} after {result:.4}\n");
        }
    }
    if is_finisher_start || exec_target {
        // Strip instant-kill / knockdown / dismember flags BEFORE ModifyHitData -> ProcessInstantKill runs;
        // final post-crit damage clamping & HP floor run in `deal_damages` right before StatPoolsManager::ApplyDamage.
        sanitize_execution_attack_data(&data, &target);
    }
}
/// Strip all engine knockdown / instant-kill / auto-dismember triggers from an attack entering or inside
/// the 4.0 s VR finisher execution window, and grant temporary `KnockdownImmunity` on `HitReactionComponent`
/// so `HitReactionComponent::GetReactionType` (line 2954) can NEVER choose `Knockdown` or `TumbleStagger`.
pub(super) fn set_npc_knockdown_immunity(target: &Handle, immune: bool) {
    if target.is_null() {
        return;
    }
    let hrc = r::o(target, "GetHitReactionComponent", &[]);
    if !hrc.is_null() {
        rt::call(&hrc, "UpdateOwnerKnockdownImmunityData", &[A::N(if immune { 1.0 } else { 0.0 })]);
    }
}
fn sanitize_execution_attack_data(data: &Handle, target: &Handle) {
    if !data.is_null() {
        // Cap native EvaluateHit reaction to Twitch (0): additive in-place directional flinch with ZERO
        // backward root-motion stepping (blocks Impact=1, Stagger=2, and Knockdown=3!).
        rt::call(data, "SetHitReactionSeverityMax", &[A::N(0.0)]);
        rt::call(data, "SetHitReactionSeverityMin", &[A::N(0.0)]);
        rt::call(data, "SetMinimumHealthPercent", &[A::N(20.0)]);
        for flag_name in ["Kill", "ForceKnockdown", "HighSpeedMelee", "ForceDismember", "WasKillingBlow"] {
            let f = r::ev("hitFlag", flag_name);
            if f >= 0.0 {
                rt::call(data, "RemoveFlag", &[A::N(f)]);
            }
        }
    }
    set_npc_knockdown_immunity(target, true);
}
/// DamageSystem.DealDamages (before): runs AFTER all crits, headshots, ProcessInstantKill, and source/target/global
/// modifiers, and RIGHT BEFORE `StatPoolsManager::ApplyDamage` drains Health.
/// Protects both the opening finisher strike AND every hit (melee, follow-through, DoT) on an active execution target
/// so HP never reaches 0, `WasKillingBlow` / `Defeated` / `Death` never trigger, and the enemy stays upright.
fn deal_damages(call: &mut Call) {
    let hit = call.arg_handle(0);
    if hit.is_null() || rt::field(&hit, "projectionPipeline").is_some_and(|v| v.bool()) {
        return;
    }
    // Blade Protocol 1.5.1 thermal friction bonus damage & Burning ignition (applied BEFORE the execution
    // HP floor clamp below and strictly skipped on active VR finisher execution targets).
    super::blade_protocol::effects::apply_friction_heat_damage(&hit);
    let target = rt::field(&hit, "target").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if target.is_null() {
        return;
    }
    let tid = entity_id(&target);
    if tid == 0 {
        return;
    }
    // Protect against scripted damage that bypasses ProcessPipeline as well.
    if super::vr_perks::gesture_target(tid) {
        if let Some(d) = rt::field(&hit, "attackComputed").map(|v|v.handle()).filter(|c|!c.is_null()) {
            rt::call(&d, "MultAttackValue", &[A::N(0.)]);
        }
        return;
    }
    let exec_target = super::vr_perks::is_execution_target(tid);
    let data = rt::field(&hit, "attackData").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let pl = if !data.is_null() { instigator_player(&data) } else { Handle::null() };
    let key = hit.instance as usize;
    let is_finisher_ticket = if !pl.is_null() {
        with(&pl, |c| {
            c.event_identity.get(&key).is_some_and(|ev| ev.ref_count == hit.ref_count) && c.hit_ticket
                .get(&key)
                .and_then(|&(serial, _)| c.enhanced.iter().find(|t| t.serial == serial && !t.confirmed))
                .is_some_and(|t| t.finisher_eligible || t.in_execution)
        })
    } else {
        false
    };
    if !exec_target && !is_finisher_ticket {
        return;
    }
    sanitize_execution_attack_data(&data, &target);
    let computed = rt::field(&hit, "attackComputed").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if computed.is_null() {
        return;
    }
    // Non-melee ticks (e.g. Bleeding / Burning / Shock DoTs) on an active execution target must not steal the kill
    // or disrupt the standing execution reactions while the player is slashing.
    if exec_target && !is_finisher_ticket {
        if !data.is_null() && !is_melee_attack(&data) {
            rt::call(&computed, "MultAttackValue", &[A::N(0.0)]);
            rt::call(&data, "AddFlag", &[A::N(r::ev("hitFlag", "DealNoDamage")), n("VRFinisherExec")]);
            return;
        }
    }
    let pools = super::game_system("GetStatPoolsSystem");
    if pools.is_null() {
        return;
    }
    let health_enum = r::ev("gamedataStatPoolType", "Health");
    let sid = [tid, 0u64];
    let hp_pct = rt::num(&pools, "GetStatPoolValue", &[A::P(sid.as_ptr().cast()), A::N(health_enum), A::B(true)]).unwrap_or(0.0);
    let hp_pts = rt::num(&pools, "GetStatPoolValue", &[A::P(sid.as_ptr().cast()), A::N(health_enum), A::B(false)]).unwrap_or(0.0);
    let max_hp = rt::num(&pools, "GetStatPoolMaxPointValue", &[A::P(sid.as_ptr().cast()), A::N(health_enum)])
        .filter(|&v| v > 1.0)
        .unwrap_or_else(|| if hp_pct > 0.5 && hp_pts > 0.0 { hp_pts / (hp_pct * 0.01) } else { 250.0 });
    let instigator = if !pl.is_null() { pl } else { super::belt::player() };
    let hp_eff = if hp_pct < 38.0 || hp_pts < 60.0 {
        let target_pct = (60.0 / max_hp * 100.0).clamp(45.0, 90.0);
        rt::call(
            &pools,
            "RequestSettingStatPoolValue",
            &[A::P(sid.as_ptr().cast()), A::N(health_enum), A::N(target_pct), A::H(&instigator), A::B(true), A::B(true)],
        );
        (max_hp * target_pct * 0.01).max(hp_pts)
    } else {
        hp_pts
    };
    // Final post-crit clamp: small positive damage so blood VFX, cut marks, audio, and `blade::publish_hit` all fire,
    // while keeping `initialDamageValue << currentHealthValue` so `WasKillingBlow` / `Defeated` NEVER fire!
    let total_final = rt::num(&computed, "GetTotalAttackValue", &[A::N(health_enum)]).unwrap_or(0.0);
    let cap = (hp_eff * 0.06).clamp(2.0, 14.0).min((hp_eff - 20.0).max(1.0));
    if total_final > cap && total_final > 1e-3 {
        rt::call(&computed, "MultAttackValue", &[A::N(cap / total_final)]);
    }
}
/// Read exact engine `hitShapeName`, `hitPosition` (or `shape.enter()`), and `hitDirection` from a real `gameHitEvent`.
fn extract_native_hit_impact(hit: &Handle, fallback_dir: V3) -> (Option<String>, Option<V3>, V3) {
    let (shape_name, shape_enter) = super::blade::hit_primary_shape(hit);
    let hit_pos = shape_enter.or_else(|| {
        let f = rt::field(hit, "hitPosition")?;
        // SAFETY: gameHitEvent.hitPosition is a Vector4 ([f32; 4]).
        let p = unsafe { *(f.ptr as *const [f32; 4]) };
        if p[0].is_finite() && p[1].is_finite() && p[2].is_finite() && (p[0].abs() + p[1].abs() + p[2].abs()) > 1e-3 {
            Some([f64::from(p[0]), f64::from(p[1]), f64::from(p[2])])
        } else {
            None
        }
    });
    let hit_dir = rt::field(hit, "hitDirection")
        .and_then(|f| {
            // SAFETY: gameHitEvent.hitDirection is a Vector4 ([f32; 4]).
            let d = unsafe { *(f.ptr as *const [f32; 4]) };
            let v = [f64::from(d[0]), f64::from(d[1]), f64::from(d[2])];
            (d[0].is_finite() && d[1].is_finite() && d[2].is_finite() && len(v) > 0.05).then(|| norm(v))
        })
        .unwrap_or(fallback_dir);
    (shape_name, hit_pos, hit_dir)
}
fn try_queue_native_finisher(pl: &Handle, hit: &Handle, speed: f64, fallback_dir: V3, thrown: bool) {
    let data = rt::field(hit, "attackData").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let target = rt::field(hit, "target").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if data.is_null() || target.is_null() || super::blade::hit_rejected(&data) {
        return;
    }
    let already_flagged = rt::call(&data, "HasFlag", &[A::N(r::ev("hitFlag", "FinisherTriggered"))])
        .is_some_and(|o| Val::of(&o).bool());
    if already_flagged {
        return;
    }
    let weapon = r::o(&data, "GetWeapon", &[]);
    let (shape_name, hit_pos, hit_dir) = extract_native_hit_impact(hit, fallback_dir);
    if super::vr_perks::queue_native_finisher_hit(pl, &weapon, &target, hit_pos, hit_dir, shape_name, speed, thrown) {
        // Stamp the REAL native gameHitEvent BEFORE SendDamageEvents broadcasts it so native listeners
        // (HitReactionComponent, perks, telemetry, quests) see FinisherTriggered on the authentic hit!
        rt::call(&data, "AddFlag", &[A::N(r::ev("hitFlag", "FinisherTriggered")), n("Finisher")]);
    }
}
fn try_queue_execution_followup(pl: &Handle, hit: &Handle, speed: f64, fallback_dir: V3) {
    let data = rt::field(hit, "attackData").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let target = rt::field(hit, "target").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if data.is_null() || target.is_null() || super::blade::hit_rejected(&data) {
        return;
    }
    let weapon = r::o(&data, "GetWeapon", &[]);
    let (shape_name, hit_pos, hit_dir) = extract_native_hit_impact(hit, fallback_dir);
    super::vr_perks::queue_execution_followup_hit(pl, &weapon, &target, hit_pos, hit_dir, shape_name, speed);
}
/// VRMeleeConfirmEnhancedHit: the damage dealt confirms the ticket (a blade's only once its receipt is published)
/// and carries the combo on (not a follow-through's).
fn confirm_enhanced(pl: &Handle, hit: &Handle, damage: f64) {
    let key = hit.instance as usize;
    let now = real_time();
    if !(damage > 0.0) || rt::field(hit, "projectionPipeline").is_some_and(|v| v.bool()) {
        return;
    }
    let Some(view) = ticket_view(hit) else { return };
    if view.confirmed {
        return;
    }
    if super::blade::attack_has_impact(&view.attack) && !super::blade::publish_hit(pl, hit, damage, &view) {
        return;
    }
    let follow = super::blade::attack_is_follow(&view.attack);
    let (consumed_leap, finisher_info, exec_followup_info) = with(pl, |c| {
        let disabled = c.enhanced_disabled;
        let Some(t) = c.enhanced.iter_mut().find(|t| t.serial == view.serial && !t.confirmed) else { return (false, None, None) };
        t.confirmed = true;
        // Keep `hit_ticket[key]` alive past `SendDamageEvents` so `HitReactionComponent::GetReactionType`
        // (queued afterwards via `HitReactionRequest`) can still read this confirmed ticket and cap
        // ordinary swings (< MELEE_PUSHBACK_SPEED) to `Twitch`.
        c.event_identity.retain(|p,_| c.hit_ticket.contains_key(p));
        c.event_identity.insert(key, WeakHandle::from_handle(hit));
        c.hit_ticket.insert(key, (view.serial, now));
        let (target, combo) = (t.target, t.combo);
        let fin = t.finisher_eligible.then_some((t.speed, t.swing_dir));
        let followup = (!t.finisher_eligible && t.in_execution).then_some((t.speed, t.swing_dir));
        c.confirmed_hits += 1;
        c.last_dealt = damage;
        if !disabled && !follow {
            c.combo_target = target;
            c.combo_count = combo;
            c.combo_last = now;
        }
        let leap = if c.post_leap_active {
            c.post_leap_active = false;
            c.post_leap_until = 0.0;
            true
        } else {
            false
        };
        (leap, fin, followup)
    });
    // Feed Goal 3 living-NPC cut/pierce VFX, blade arterial blood coating, and aligned impact-thrust rail seating!
    if let Some(data) = rt::field(hit, "attackData").map(|v| v.handle()).filter(|h| !h.is_null()) {
        let w = r::o(&data, "GetWeapon", &[]);
        let target = rt::field(hit, "target").map(|v| v.handle()).unwrap_or_else(Handle::null);
        let side = if kind(&w) == 2 {
            view.side
        } else if super::weapon_in_left_hand() {
            0
        } else {
            1
        };
        if !w.is_null()
            && !target.is_null()
            && r::is_a(&target, "NPCPuppet")
            && !(view.finisher_eligible && super::vr_perks::is_strike_combo_weapon(&w))
            && super::blade_protocol::hybrid::lookup_hybrid_target(view.attack.instance as usize).is_none()
        {
            let hp = rt::field(hit, "hitPosition")
                .map(|v| [v.f("X").and_then(|x| x.num()).unwrap_or(0.0) as f32,
                          v.f("Y").and_then(|x| x.num()).unwrap_or(0.0) as f32,
                          v.f("Z").and_then(|x| x.num()).unwrap_or(0.0) as f32])
                .filter(|p| p[0].abs() + p[1].abs() + p[2].abs() > 0.01)
                .unwrap_or_else(|| {
                    world_pos(&target).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32 + 1.2]).unwrap_or([0.0; 3])
                });
            let hd = rt::field(hit, "hitDirection")
                .map(|v| [v.f("X").and_then(|x| x.num()).unwrap_or(0.0) as f32,
                          v.f("Y").and_then(|x| x.num()).unwrap_or(1.0) as f32,
                          v.f("Z").and_then(|x| x.num()).unwrap_or(0.0) as f32])
                .unwrap_or([0.0, 1.0, 0.0]);
            super::blade::pierce::on_confirmed_blade_hit(pl, &w, &target, side, hp, hd, None, view.speed as f32);
        }
    }
    if let Some((speed, swing_dir)) = finisher_info {
        try_queue_native_finisher(pl, hit, speed, swing_dir, false);
    } else if let Some((speed, swing_dir)) = exec_followup_info {
        try_queue_execution_followup(pl, hit, speed, swing_dir);
    }
    if consumed_leap {
        clear_perk_leaped_distance();
        // #56 Spatial Mapping (Relic Mantis Blades): apply Cripple + boosted dismemberment on post-leap follow-up strike.
        if super::vr_perks::spatial_mapping_active() {
            let target = rt::field(hit, "target").map(|v| v.handle()).unwrap_or_else(Handle::null);
            if !target.is_null() && !r::b(&target, "IsDead", &[]) {
                rt::static_call(
                    "StatusEffectHelper",
                    "ApplyStatusEffect",
                    &[A::H(&target), A::Name(red4ext_abi::tweakdbid::from_name("BaseStatusEffect.Crippled"))],
                );
            }
        }
    }
}
/// gameHitEvent.vrMeleeEnhancedTicket as the blade reads it.
pub(super) struct TicketView {
    side: usize,
    pub serial: u64,
    pub attack: Handle,
    pub weapon: Item,
    pub target: u64,
    pub speed: f64,
    pub confirmed: bool,
    pub finisher_eligible: bool,
}
/// The enhanced ticket the hit claimed (its instigator's).
pub(super) fn ticket_view(hit: &Handle) -> Option<TicketView> {
    let data = rt::field(hit, "attackData").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let pl = instigator_player(&data);
    if pl.is_null() {
        return None;
    }
    let key = hit.instance as usize;
    if let Some(view) = with(&pl, |c| {
        if c.event_identity.get(&key)?.ref_count != hit.ref_count { return None; }
        let &(serial, _) = c.hit_ticket.get(&key)?;
        let t = c.enhanced.iter().find(|t| t.serial == serial)?;
        Some(TicketView {
            side: t.side,
            serial,
            attack: t.attack.clone(),
            weapon: t.weapon,
            target: t.target,
            speed: t.speed,
            confirmed: t.confirmed,
            finisher_eligible: t.finisher_eligible,
        })
    }) {
        return Some(view);
    }
    // Fallback if the engine ever cloned/re-wrapped `gameHitEvent` before `HitReactionRequest`:
    // match the newest claimed enhanced ticket for this target, weapon, and attack definition.
    let target = rt::field(hit, "target").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let weapon = r::o(&data, "GetWeapon", &[]);
    let definition = r::o(&data, "GetAttackDefinition", &[]);
    if target.is_null() || weapon.is_null() || definition.is_null() {
        return None;
    }
    let (tid, wid) = (entity_id(&target), item_id(&weapon));
    let candidates: Vec<TicketView> = with(&pl, |c| {
        c.enhanced
            .iter()
            .rev()
            .filter(|t| t.claimed && t.target == tid && same_item(&t.weapon, &wid))
            .map(|t| TicketView {
                side: t.side,
                serial: t.serial,
                attack: t.attack.clone(),
                weapon: t.weapon,
                target: t.target,
                speed: t.speed,
                confirmed: t.confirmed,
                finisher_eligible: t.finisher_eligible,
            })
            .collect()
    });
    candidates.into_iter().find(|t| super::blade::same_attack(&t.attack, &definition))
}
fn instigator_player(data: &Handle) -> Handle {
    let i = r::o(data, "GetInstigator", &[]);
    if r::is_a(&i, "PlayerPuppet") {
        i
    } else {
        Handle::null()
    }
}
/// DamageSystem.CalculateDamageVariants (before): the player's melee hit enhanced.
fn calculate_damage(call: &mut Call) {
    let hit = call.arg_handle(0);
    let data = rt::field(&hit, "attackData").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let computed = rt::field(&hit, "attackComputed").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if data.is_null() || computed.is_null() || rt::field(&hit, "projectionPipeline").is_some_and(|v| v.bool()) {
        return;
    }
    let pl = instigator_player(&data);
    if !pl.is_null() {
        if is_melee_attack(&data) {
            // #4 Skullcracker: stamina-scaled damage boost on physical QuickMelee / firearm bash hits.
            let skull = super::vr_perks::skullcracker_quickmelee_mult();
            if skull > 1.01 {
                let att_type = rt::call(&data, "GetAttackType", &[]).and_then(|o| Val::of(&o).num()).unwrap_or(-1.0);
                if att_type == rt::enum_value("gamedataAttackType", "QuickMelee") {
                    rt::call(&computed, "MultAttackValue", &[A::N(skull)]);
                }
            }
            apply_enhanced(&pl, &hit);
        } else {
            // #50 Act of Mercy: native thrown knife / axe hit on a finisher-eligible target.
            let att_type = rt::call(&data, "GetAttackType", &[]).and_then(|o| Val::of(&o).num()).unwrap_or(-1.0);
            if att_type == rt::enum_value("gamedataAttackType", "Thrown") {
                let target = rt::field(&hit, "target").map(|v| v.handle()).unwrap_or_else(Handle::null);
                let weapon = r::o(&data, "GetWeapon", &[]);
                if !target.is_null() && super::vr_perks::check_native_finisher_candidate(&pl, &weapon, &target, true) {
                    let now = real_time();
                    let key = hit.instance as usize;
                    with(&pl, |c| {
                        c.thrown_finisher_hits.retain(|&(_, t)| now - t <= 2.0);
                        if !c.thrown_finisher_hits.iter().any(|&(k, _)| k == key) {
                            c.thrown_finisher_hits.push((key, now));
                        }
                    });
                }
            }
        }
    }
}
/// DamageSystem.SendDamageEvents (before): the health the enhanced hit took confirms it.
fn send_damage(call: &mut Call) {
    let hit = call.arg_handle(0);
    let key = hit.instance as usize;
    let data = rt::field(&hit, "attackData").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let pl = instigator_player(&data);
    if pl.is_null() {
        return;
    }
    let (has_ticket, has_thrown) = with(&pl, |c| {
        let tk = c.event_identity.get(&key).is_some_and(|ev| ev.ref_count == hit.ref_count) && c.hit_ticket.get(&key).is_some_and(|&(serial, _)| {
            c.enhanced.iter().any(|t| t.serial == serial && !t.confirmed)
        });
        let th = if !c.thrown_finisher_hits.is_empty() {
            if let Some(pos) = c.thrown_finisher_hits.iter().position(|&(k, _)| k == key) {
                c.thrown_finisher_hits.swap_remove(pos);
                true
            } else {
                false
            }
        } else {
            false
        };
        (tk, th)
    });
    if !has_ticket && !has_thrown {
        return;
    }
    // resourcesLost: a script_ref to an array of SDamageDealt
    let Some((p, ty)) = call.arg(1) else { return };
    let (arr, arr_ty) = if ty.name().text().starts_with("script_ref:") {
        // SAFETY: a ScriptRef's inner type and value pointer.
        unsafe {
            let w = p as *const usize;
            (*w.add(3) as *mut core::ffi::c_void, (*w.add(2) as *const red4ext_abi::rtti::IType).as_ref())
        }
    } else {
        (p, Some(ty))
    };
    let Some(arr_ty) = arr_ty else { return };
    let health = rt::enum_value("gamedataStatPoolType", "Health");
    let mut damage = 0.0;
    for e in r::items(&Val { ptr: arr, ty: arr_ty }) {
        if e.f("affectedStatPool").and_then(|v| v.num()) == Some(health) {
            damage += e.f("value").and_then(|v| v.num()).unwrap_or(0.0);
        }
    }
    if has_ticket {
        confirm_enhanced(&pl, &hit, damage);
    }
    if has_thrown && damage > 0.0 && !rt::field(&hit, "projectionPipeline").is_some_and(|v| v.bool()) {
        try_queue_native_finisher(&pl, &hit, 8.0, [0.0; 3], true);
    }
}
/// DamageSystem.ModifyHitData (after): a melee blow the player deflected (not while blocking) counts toward the
/// deflect tutorial.
fn deflect_tutorial(call: &mut Call) {
    let hit = call.arg_handle(0);
    let data = rt::field(&hit, "attackData").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if rt::field(&hit, "projectionPipeline").is_some_and(|v| v.bool()) || data.is_null() || !r::b(&data, "WasDeflected", &[]) || !is_melee_attack(&data) {
        return;
    }
    let pl = rt::field(&hit, "target").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if !r::is_a(&pl, "PlayerPuppet") {
        return;
    }
    let mut state = None;
    if let Ok(defs) = super::boards::defs() {
        if let Ok(def) = super::boards::definition(&defs, "PlayerStateMachine") {
            if let (Ok(board), Ok(id)) = (super::boards::local_board(entity_id(&pl), def), super::boards::field(def, "Melee")) {
                if !board.is_null() {
                    state = rt::num(&board, "GetInt", &[A::P(id)]);
                }
            }
        }
    }
    deflect_seen(&pl, &data, state);
    if state == Some(2.0) {
        return;
    }
    let quests = super::game_system("GetQuestsSystem");
    if rt::num(&quests, "GetFact", &[n("disable_tutorials")]) == Some(0.0) {
        let count = rt::num(&quests, "GetFact", &[n("melee_deflect_tutorial")]).unwrap_or(0.0);
        rt::call(&quests, "SetFact", &[n("melee_deflect_tutorial"), A::N(count + 1.0)]);
    }
}
/// ScriptedPuppet.OnDamageReceived (after): an NPC's damage counted, the player's own swing's hit confirmed.
fn damage_received(call: &mut Call) {
    let npc = call.this();
    let ev = call.arg_handle(0);
    let total = rt::field(&ev, "totalDamageReceived").and_then(|v| v.num()).unwrap_or(0.0);
    let hit = rt::field(&ev, "hitEvent").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let data = rt::field(&hit, "attackData").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if r::b(&npc, "IsPlayer", &[]) || total <= 0.0 || data.is_null() {
        return;
    }
    let pl = super::belt::player();
    if pl.is_null() {
        return;
    }
    deflected_hurt(&pl, &npc, &data, total);
    with(&pl, |c| c.damage_events += 1);
    let instigator = r::o(&data, "GetInstigator", &[]);
    if !instigator.is_null() && entity_id(&instigator) == entity_id(&pl) {
        confirm_hit(&pl, &data, &npc, total);
        super::vr_perks::flush_native_finisher_on_damage(&pl, &npc, &hit, total);
    }
}
/// MEL-40 (r113): this launch's melee hits on people and how they were felt and heard -- 0 hits matched to their
/// stroke, 1 felt by the force pulse, 2 felt by a fixed pulse (no note of the stroke, or the force pulse off), 3 hits
/// matched to no stroke, 4 hit sounds due and not played (no free voice).
static FEEDBACK: [std::sync::atomic::AtomicU32; 5] = [const { std::sync::atomic::AtomicU32::new(0) }; 5];
/// MEL-40: the person and the time (sim) of the last hit felt (matched to its stroke or not).
static UNMATCHED_FELT: Mutex<(u64, f64)> = Mutex::new((0, -1.0));
/// MEL-40: one more of FEEDBACK's counts; at the 25th, 100th, then every 250th hit (to 2,000) a summary -- always when
/// a hit went unheard or a pulse was held back or lost, else only with the launcher's DEBUG.
pub(super) fn feedback_note(which: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    let n = FEEDBACK[which.min(4)].fetch_add(1, Relaxed) + 1;
    if which != 0 || !(n == 25 || n == 100 || (n % 250 == 0 && n <= 2000)) {
        return;
    }
    let [hits, force, fixed, unmatched, silent] = [0, 1, 2, 3, 4].map(|i| FEEDBACK[i].load(Relaxed));
    let (held, lost) = cvr_rig::vrik::haptics::pulse_counts();
    let line = format!(
        "[melee-feedback] {hits} melee hits matched to their stroke this launch: {force} felt by the force pulse, {fixed} by a fixed pulse; {unmatched} hit(s) matched to no stroke (felt and heard all the same); {silent} hit sound(s) not played; hand pulses held behind a block's buzz {held}, lost {lost} (MEL-40)\n"
    );
    if silent > 0 || lost > 0 || cvr_host::log::verbose() {
        cvr_host::log!("{line}");
    }
}
/// VRCyberwareConfirmHit: the hit matched to a swing's attack on its intended target, counted once a target. MEL-08
/// (r73): every hit that lands is heard and felt -- when the game hands the hit's attack back as an object not known as
/// the stroke's (blade::same_attack: the effect's copy), the hit is matched by its person (the newest stroke on them
/// within the ticket's 0.35 s), and a stroke's hit on another person it met (one sweep, two people) by the stroke's
/// attack; r72 dropped both, and with them the hit's sound and pulse.
fn confirm_hit(pl: &Handle, data: &Handle, receiver: &Handle, damage: f64) {
    let weapon = r::o(data, "GetWeapon", &[]);
    let definition = r::o(data, "GetAttackDefinition", &[]);
    if weapon.is_null() || definition.is_null() || !is_melee_attack(data) {
        if std::env::var("CVR_MELEE_TRACE").is_ok_and(|v| v == "1") {
            cvr_host::log!(
                "[melee-trace] the player's hit is not a melee attack (weapon {}, definition {}, melee {})\n",
                !weapon.is_null(),
                !definition.is_null(),
                is_melee_attack(data)
            );
        }
        return;
    }
    let (now, rid, wid, tid) = (super::gesture_time::now(), record_id(&definition), item_id(&weapon)[0], entity_id(receiver));
    // the weapon's open tickets, newest first, whether each is for this person
    let open_tickets: Vec<(usize, Handle, bool)> = with(pl, |c| {
        c.tickets
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, t)| t.weapon[0] == wid && now >= t.time && now - t.time < 0.35 && !t.targets.contains(&tid))
            .map(|(i, t)| (i, t.attack.clone(), t.intended == tid))
            .collect()
    });
    let trace = std::env::var("CVR_MELEE_TRACE").is_ok_and(|v| v == "1");
    let open = open_tickets.iter().filter(|(_, _, mine)| *mine).count();
    let same = |a: &Handle| super::blade::same_attack(a, &definition) && record_id(a) == rid;
    // 0 the stroke's own attack, 1 the stroke's attack on another person it met, 2 the person's newest stroke
    let found = open_tickets
        .iter()
        .find(|(_, a, mine)| *mine && same(a))
        .map(|(i, a, _)| (*i, a.clone(), 0usize))
        .or_else(|| {
            if !mf::by_person_on() {
                return None;
            }
            open_tickets
                .iter()
                .find(|(_, a, mine)| !*mine && same(a))
                .map(|(i, a, _)| (*i, a.clone(), 1usize))
                // MEL-19 (r80): of the person's strokes, the newest with the hit's own record first -- the Mantis
                // Blades' two arms strike with their own records where the weapon has both (begin_swing: the left's
                // ...1, the right's ...0), so with both blades in one person at once each hit is matched to its own
                // arm's stroke and its pulse goes to that hand
                .or_else(|| open_tickets.iter().find(|(_, a, mine)| *mine && record_id(a) == rid).map(|(i, a, _)| (*i, a.clone(), 2usize)))
                .or_else(|| open_tickets.iter().find(|(_, _, mine)| *mine).map(|(i, a, _)| (*i, a.clone(), 2usize)))
        });
    let Some((i, attack, how)) = found else {
        mf::publish_feedback(3);
        // MEL-40 (r113): a hit of a melee weapon in V's hands that no stroke claims is heard and felt all the same (the
        // hit's sound, the fixed hit pulse), once a person in 0.1 s; r112 gave it neither
        let melee_weapon = ITEM_TYPES[..16].contains(&weapon_type(&weapon).as_str());
        let fresh = melee_weapon && {
            let mut last = UNMATCHED_FELT.lock().unwrap_or_else(|p| p.into_inner());
            let fresh = last.0 != tid || !(now >= last.1 && now - last.1 < 0.1);
            if fresh {
                *last = (tid, now);
            }
            fresh
        };
        let sounded = !fresh || super::melee_sound::hit(&weapon, receiver, None);
        if fresh {
            native::<()>("VRHapticEvent", &[Value::Int32(14), Value::Int32(guard_hands(pl))]);
        }
        feedback_note(3);
        if !sounded {
            feedback_note(4);
        }
        let line = with(pl, |c| {
            c.unmatched_lines += 1;
            c.unmatched_lines <= 10
        });
        if line || trace {
            cvr_host::log!(
                "[melee-feedback] a melee hit on a person matched to no stroke: {} ({open} open stroke(s) on them, {} on others with this weapon) (MEL-08, MEL-40)\n",
                if fresh { "heard and felt all the same" } else if melee_weapon { "its person's hit felt a moment ago" } else { "not a melee weapon in V's hands: not heard or felt" },
                open_tickets.len() - open
            );
        }
        return;
    };
    mf::publish_feedback(how);
    if how != 0 {
        let line = with(pl, |c| {
            c.rematched_lines += 1;
            c.rematched_lines <= 10
        });
        // LOG-02 (r101): a hit matched late only with the launcher's DEBUG (or the trace)
        if (line && cvr_host::log::verbose()) || trace {
            cvr_host::log!(
                "[melee-feedback] a hit matched {} (MEL-08): heard and felt ({open} open stroke(s) on them)\n",
                if how == 1 { "by its stroke's attack on another person it met" } else { "by the person struck: the game handed its attack back as an object not known as the stroke's" }
            );
        }
    }
    // MEL-40 (r113): this person's hit felt now (a second damage event of it, matched to no stroke, is not felt again)
    *UNMATCHED_FELT.lock().unwrap_or_else(|p| p.into_inner()) = (tid, now);
    with(pl, |c| {
        if let Some(t) = c.tickets.get_mut(i) {
            t.targets.push(tid);
            c.hit_count += 1;
            c.last_native_damage = damage;
            c.last_hit_delay = now - t.time;
        }
    });
    if damage > 0.0 {
        super::blade_protocol::hybrid::confirm(attack.instance as usize, tid, real_time());
    }
    let impact = super::blade::attack_has_impact(&attack);
    if trace {
        cvr_host::log!("[melee-trace] hit confirmed: {damage:.1} damage, {}\n", if impact { "a blade impact (the haptic pulse and the sound)" } else { "the sound" });
    }
    // MEL-01 (r71): the pulse by the blow's force (every weapon's hit, in place of a blade's fixed pulse), a body
    // the blow took down pushed along the stroke
    let pulsed = super::melee_force::confirmed(pl, &attack, receiver, damage);
    // MEL-07 (r72): the hit's own sound, blade or blunt on flesh or metal, by the blow's force
    let sounded = super::melee_sound::hit(&weapon, receiver, super::melee_force::hit_force(&attack, receiver));
    // MEL-40 (r113): with the force pulse on, melee_force::confirmed now pulses every confirmed hit (a fixed force when
    // its stroke's note is gone); a blade's impact without it the fixed hit pulse, as before
    if impact && !pulsed {
        native::<()>("VRHapticEvent", &[Value::Int32(14), Value::Int32(guard_hands(pl))]);
        feedback_note(2);
    }
    feedback_note(0);
    if !sounded {
        feedback_note(4);
    }
    // The hit's sound for every confirmed stroke, a blade's physical contact as well: main gave a blade impact only the
    // haptic pulse, so a katana's hits were silent while a fist's were heard.
    let played = rt::static_call("GameObject", "PlaySoundEvent", &[A::H(receiver), n("w_feedback_hit_npc")]).is_some();
    if mf::game_sound_loud_on() {
        rt::static_call("GameObject", "PlaySoundEvent", &[A::H(pl), n("w_feedback_hit_npc")]);
    }
    if trace {
        cvr_host::log!("[melee-trace] GameObject.PlaySoundEvent(w_feedback_hit_npc) sent (a result value: {played})\n");
    }
}

// ---------------------------------------------------------------- sounds
/// PlayerPuppet.VRMeleeWhoosh: the audio configs' whoosh (and its detail layer) by the weapon family, fast or not.
pub(super) fn whoosh(weapon: &Handle, fast: bool, strong: bool) {
    let t = weapon_type(weapon);
    let pick = |f: &'static str, s: &'static str| if fast { f } else { s };
    let (a, b): (&str, &str) = match t.as_str() {
        "Wea_Katana" | "Wea_Sword" | "Wea_LongBlade" => ("w_melee_katana_whoosh", ""),
        "Wea_ShortBlade" | "Wea_Knife" | "Wea_Machete" => (pick("w_melee_blade_whoosh_fast", "w_melee_blade_whoosh_normal"), "w_melee_detail_knife_ring"),
        "Wea_Axe" => (pick("w_melee_blade_whoosh_fast", "w_melee_blade_whoosh_normal"), "w_melee_detail_tomahawk"),
        "Wea_Chainsword" => (pick("w_melee_blade_whoosh_fast", "w_melee_blade_whoosh_normal"), pick("w_melee_cut_o_matic_whoosh_fast", "w_melee_cut_o_matic_whoosh")),
        "Wea_Hammer" => (pick("w_melee_sledgehammer_whoosh_fast", "w_melee_sledgehammer_whoosh"), pick("w_melee_sledgehammer_detail_ring", "w_melee_sledgehammer_detail_ring_sharp")),
        "Wea_OneHandedClub" | "Wea_TwoHandedClub" | "Wea_Melee" => (if strong { "w_melee_blunt_whoosh_heavy" } else { pick("w_melee_blunt_whoosh_fast", "w_melee_blunt_whoosh_low") }, ""),
        "Cyb_MantisBlades" => (if strong { "w_cyb_mantis_whoosh_heavy" } else { pick("w_cyb_mantis_whoosh_fast", "w_cyb_mantis_whoosh") }, "w_cyb_mantis_whoosh_ring"),
        "Cyb_NanoWires" => (pick("w_cyb_nano_wire_whoosh_swirl", "w_cyb_nano_wire_whoosh"), ""),
        "" => return,
        _ => (pick("w_melee_fist_whoosh_fast", "w_melee_fist_whoosh_heavy"), ""),
    };
    for e in [a, b] {
        if e.is_empty() {
            continue;
        }
        // MEL-13 (r76): the game's whoosh from its file, at F10's swing volume; without its file, through the game
        if super::melee_sound::play_game(e, cvr_settings::melee_force::swing_volume(), false).is_none() {
            rt::static_call("GameObject", "PlaySoundEvent", &[A::H(weapon), n(e)]);
        }
    }
}
/// The weapon record's item type's name ("" without a record).
fn weapon_type(weapon: &Handle) -> String {
    if weapon.is_null() {
        return String::new();
    }
    let rec = r::o(weapon, "GetWeaponRecord", &[]);
    if rec.is_null() {
        return String::new();
    }
    let t = rt::num(&r::o(&rec, "ItemType", &[]), "Type", &[]).unwrap_or(-1.0);
    ITEM_TYPES.iter().find(|n| rt::enum_value("gamedataItemType", n) == t).map_or_else(|| "?".to_string(), |s| (*s).to_string())
}
const ITEM_TYPES: [&str; 26] = [
    "Wea_Katana", "Wea_Sword", "Wea_LongBlade", "Wea_ShortBlade", "Wea_Knife", "Wea_Machete", "Wea_Axe", "Wea_Chainsword", "Wea_Hammer",
    "Wea_OneHandedClub", "Wea_TwoHandedClub", "Wea_Melee", "Cyb_MantisBlades", "Cyb_NanoWires", "Cyb_StrongArms", "Wea_Fists", "Wea_Handgun",
    "Wea_Revolver", "Wea_SubmachineGun", "Wea_SniperRifle", "Wea_LightMachineGun", "Wea_HeavyMachineGun", "Wea_Rifle", "Wea_AssaultRifle",
    "Wea_Shotgun", "Wea_ShotgunDual",
];
const GUN_EQUIPS: [&str; 53] = [
    "w_gun_pistol_power_lexington_equip", "w_gun_pistol_power_liberty_equip", "w_gun_pistol_power_unity_equip", "w_gun_pistol_power_nue_equip",
    "w_gun_pistol_power_slaughtomatic_equip", "w_gun_pistol_power_silverhand_equip", "w_gun_pistol_tech_omaha_equip", "w_gun_pistol_tech_kenshin_equip",
    "w_gun_grit_equip", "w_gun_ticon_equip", "w_gun_pistol_toygun_equip", "w_gun_pistol_smart_chao_equip", "w_gun_pistol_smart_kappa_equip",
    "w_gun_pistol_smart_yukimura_equip", "w_gun_revol_power_overture_equip", "w_gun_revol_power_crusher_equip", "w_gun_revol_power_nova_equip",
    "w_gun_metel_equip", "w_gun_revol_tech_burya_equip", "w_gun_revol_tech_quasar_equip", "w_gun_smg_power_saratoga_equip",
    "w_gun_smg_power_guillotine_equip", "w_gun_smg_power_pulsar_equip", "w_gun_borg4a_equip", "w_gun_warden_equip", "w_gun_smg_tech_senkoh_equip",
    "w_gun_smg_smart_shingen_equip", "w_gun_smg_smart_sidewinder_equip", "w_gun_smg_smart_dian_equip", "w_gun_rifle_power_ajax_equip",
    "w_gun_rifle_power_copperhead_equip", "w_gun_rifle_power_masamune_equip", "w_gun_rifle_power_nowaki_equip", "w_gun_rifle_power_pozhar_equip",
    "w_gun_rifle_power_sor22_equip", "w_gun_rifle_power_kolac_equip", "w_gun_rifle_tech_achilles_equip", "w_gun_shotgun_power_carnage_equip",
    "w_gun_shotgun_power_tactician_equip", "w_gun_shotgun_power_igla_equip", "w_gun_shotgun_power_testera_equip", "w_gun_shotgun_tech_satara_equip",
    "w_gun_shotgun_smart_zhuo_equip", "w_gun_shotgun_smart_palica_equip", "w_gun_sniper_power_grad_equip", "w_gun_osprey_equip",
    "w_gun_sniper_tech_rasetsu_equip", "w_gun_sniper_tech_nekomata_equip", "w_gun_sniper_smart_ashura_equip", "w_gun_lmg_power_ma70_equip",
    "w_gun_lmg_power_defender_equip", "w_gun_hmg_militech_equip", "w_gun_hercules3ax_equip",
];
/// PlayerPuppet.VREquipSound: the draw sound -- melee by family, guns by the record's name token, else by weight.
pub(super) fn equip_sound(weapon: &Handle) {
    let t = weapon_type(weapon);
    if t.is_empty() {
        return;
    }
    let (a, b): (&str, &str) = match t.as_str() {
        "Wea_Katana" | "Wea_Sword" | "Wea_LongBlade" => ("w_melee_katana_equip", ""),
        "Wea_ShortBlade" | "Wea_Knife" => ("w_melee_knife_additional_equip", "w_melee_detail_knife_ring"),
        "Wea_Machete" => ("w_melee_knife_additional_equip", ""),
        "Wea_Axe" => ("w_melee_detail_tomahawk", "w_melee_knife_additional_equip"),
        "Wea_Chainsword" => ("w_melee_cut_o_matic_equip", ""),
        "Wea_Hammer" => return,
        "Wea_OneHandedClub" | "Wea_TwoHandedClub" | "Wea_Melee" => ("w_melee_detail_bat_equip", ""),
        "Wea_Fists" => ("lcm_mvs_leather_jacket_fast_light", ""),
        "Cyb_MantisBlades" => ("w_cyb_mantis_equip", ""),
        "Cyb_StrongArms" => ("w_cyb_strongarms_equip", ""),
        "Cyb_NanoWires" => ("w_cyb_nano_wire_out", ""),
        _ => ("", ""),
    };
    let play = |e: &str| {
        rt::static_call("GameObject", "PlaySoundEvent", &[A::H(weapon), n(e)]);
    };
    if !a.is_empty() || !b.is_empty() {
        for e in [a, b] {
            if !e.is_empty() {
                play(e);
            }
        }
        return;
    }
    // guns: the record name's token ("Items.Preset_Lexington_Wilson" -> "lexington") against the banks' equips
    let rid = item_id(weapon)[0];
    let text = rt::static_call("TDBID", "ToStringDEBUG", &[A::Name(rid)]).map(|o| Val::of(&o).text()).unwrap_or_default().to_lowercase();
    if let Some(token) = text.split('_').nth(1) {
        let want = format!("_{token}");
        if let Some(e) = GUN_EQUIPS.iter().find(|e| e.contains(&want)) {
            play(e);
            return;
        }
    }
    play(match t.as_str() {
        "Wea_Handgun" | "Wea_Revolver" | "Wea_SubmachineGun" => "w_gun_npc_equip_light",
        "Wea_SniperRifle" | "Wea_LightMachineGun" | "Wea_HeavyMachineGun" => "w_gun_npc_equip_heavy",
        _ => "w_gun_npc_equip_medium",
    });
}

// ---------------------------------------------------------------- the machine's guards

// Flash and Thunderclap. The decision and the leap event ask for a target
// separately. Keep the same NPC for just those calls so the flat crosshair
// cannot silently switch the player to an adjacent enemy at release.
pub(super) mod flash {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Press {
        player: u64,
        weapon: u64,
        side: usize,
        charged: bool,
        blocked: bool,
        id: u64,
        last: f64,
        until: f64,
        next_scan: f64,
        began: f64,
        cue: super::super::vr_perks::LeapCue,
        missed_at: Option<f64>,
    }
    thread_local! {
        static PRESS: RefCell<Press> = RefCell::new(Press::default());
        static OVERRIDE: RefCell<Option<Handle>> = const { RefCell::new(None) };
    }

    // Player-state decisions can run on an engine job thread. Publish only
    // IDs and a short deadline. All live rig/marker handles stay on the game
    // thread, and the temporary target override stays on the calling thread.
    use std::time::Instant;
    #[derive(Clone, Copy)]
    struct Selection {
        player: u64,
        id: u64,
        blocked: bool,
        stamp: Instant,
    }
    // Same distance at acquisition, state-machine validation and execution.
    const REACH: f64 = 40.;
    static SELECTION: Mutex<Option<Selection>> = Mutex::new(None);
    static PENDING: Mutex<Option<Selection>> = Mutex::new(None);
    // Only a scripted transition immediately following a confirmed VR leap
    // can arm the heading guard. Unrelated scenes keep their native behavior.
    static LANDING: Mutex<Option<(u64,Instant,bool)>> = Mutex::new(None);

    pub(in crate::mechanics) fn workspot(player:&Handle, entering:bool) {
        let id=entity_id(player);
        let mut landing=LANDING.lock().unwrap_or_else(|p|p.into_inner());
        let Some((owner,stamp,started))=*landing else {return};
        if owner!=id {return;}
        let age=stamp.elapsed().as_secs_f32();
        // A vault can precede the authored takedown by over two seconds.
        if entering && !started && age < 3.25 {
            cvr_rig::vrik::body_heading::leap_scene_started();
            if melee_trace_on() { cvr_host::log!("[flash] scripted landing started after {age:.3}s\n"); }
            *landing=Some((id,Instant::now(),true));
        } else {
            *landing=None;
            if !entering && started && age<8.0 {
                cvr_rig::vrik::body_heading::leap_scene_ended();
                if melee_trace_on() { cvr_host::log!("[flash] scripted landing ended after {age:.3}s\n"); }
            }
        }
    }
    fn store(slot: &Mutex<Option<Selection>>, value: Option<Selection>) {
        *slot.lock().unwrap_or_else(|p| p.into_inner()) = value;
    }
    fn selected(slot: &Mutex<Option<Selection>>, consume: bool) -> Option<Selection> {
        let mut s = slot.lock().unwrap_or_else(|p| p.into_inner());
        let selection = if consume { s.take() } else { *s };
        selection.filter(|t| t.stamp.elapsed().as_secs_f32() < 0.22)
    }

    pub(in crate::mechanics) fn reset() {
        PRESS.with_borrow_mut(|s| {
            s.cue.clear();
            *s = Press::default();
        });
        store(&SELECTION, None);
        store(&PENDING, None);
    }

    pub(in crate::mechanics) fn locked(side: usize) -> bool {
        PRESS.with_borrow(|p| p.id != 0 && p.side == side)
    }

    pub(in crate::mechanics) fn tick(player: &Handle, weapon: u64, side: usize, held: bool, allowed: bool, now: f64) {
        PRESS.with_borrow_mut(|p| {
            // The state-machine selection expires in 220 ms. Revalidate the
            // same press after a render stall, without chiming a second time.
            // Menus, loss of tracking and world changes still interrupt it.
            if p.weapon != 0 && (weapon != p.weapon || side != p.side || now < p.last || now - p.last > 1.50 || now > p.until) {
                p.cue.clear();
                *p = Press::default();
            }
            if !held {
                // The input manager and state machine can see the same
                // release one tick apart. Don't discard the target early.
                if p.weapon != 0 && p.until.is_infinite() {
                    if p.id != 0 && (!allowed || p.cue.pick(player, p.id, 2., REACH, None).is_none()) {
                        p.blocked = true;
                        p.id = 0;
                    }
                    p.missed_at = None;
                    if p.id != 0 && p.charged && !p.blocked {
                        cvr_rig::vrik::haptics::play_envelope(1 << side, 9, [(1., 98.), (0., 0.), (0., 0.)]);
                    }
                    p.until = now + 0.12;
                    p.cue.clear();
                }
                return;
            }
            if weapon == 0 {
                return;
            }
            if p.weapon == 0 || !p.until.is_infinite() {
                p.cue.clear();
                *p = Press {
                    player: entity_id(player),
                    weapon,
                    side,
                    began: now,
                    until: f64::INFINITY,
                    ..Default::default()
                };
            }
            p.last = now;
            if !allowed || p.blocked {
                // A trigger pressed during the last frames of deployment
                // can still charge. Never switch an established target.
                p.blocked |= p.id != 0;
                p.cue.clear();
                p.id = 0;
                return;
            }
            if now < p.next_scan {
                return;
            }
            p.next_scan = now + if p.id == 0 { 0.024 } else { 0.016 };
            p.charged = p.id != 0 || psm_int(player, "MeleeWeapon") == r::ev("gamePSMMeleeWeapon", "ChargedHold") as i32;
            if !p.charged
                || stat(p.player, "CanMeleeLeap") <= 0.
                || psm_entity(player, "FinisherTarget") != 0
                || super::super::vr_perks::finisher_action_active()
            {
                p.cue.clear();
                if p.id != 0 {
                    p.blocked = true;
                    p.id = 0;
                }
                return;
            }
            let Some(npc) = p.cue.pick(player, p.id, 2., REACH, Some(now)) else {
                if p.id != 0 {
                    // Hide a single missed scan from the visual state only.
                    // Release still validates range, cover and facing afresh.
                    if now - *p.missed_at.get_or_insert(now) < 0.20 { return; }
                    p.blocked = true;
                    p.id = 0;
                }
                p.cue.clear();
                return;
            };
            p.missed_at = None;
            if p.id == 0 {
                p.id = entity_id(&npc);
                use cvr_rig::vrik::haptics;
                haptics::play_envelope(1 << side, 8, [(1., 68.), (0., 42.), (0.88, 54.)]);
                let chime = "w_cyb_mantis_spy_perk_charged";
                super::super::blade_protocol::play_sound(player, chime);
                if melee_trace_on() {
                    cvr_host::log!("[flash] charged lock {} hand={} chime={} held_ms={:.0}\n",
                        p.id, side, chime, (now-p.began)*1000.);
                }
            }
        });
        PRESS.with_borrow(|p| {
            if p.weapon != 0 && (p.blocked || p.id != 0) {
                store(
                    &SELECTION,
                    Some(Selection {
                        player: p.player,
                        id: p.id,
                        blocked: p.blocked || p.missed_at.is_some(),
                        stamp: Instant::now(),
                    }),
                );
            } else if selected(&SELECTION, false).is_some() {
                store(&SELECTION, None);
            }
        });
    }

    pub(super) fn adjusting(npc: &Handle) -> bool {
        OVERRIDE.with_borrow(|h| !npc.is_null() && h.as_ref().is_some_and(|x| x.instance == npc.instance))
    }

    pub(super) fn diagnostic() -> String {
        PRESS.with_borrow(|p| {
            format!(
                "lock={} ready={} cancel={} blade={} filter={}",
                p.id, p.charged, p.blocked, p.weapon, p.cue.1
            )
        })
    }

    fn with_target(call: &mut Call, npc: Handle) {
        struct Restore(Option<Handle>);
        impl Drop for Restore {
            fn drop(&mut self) {
                OVERRIDE.replace(self.0.take());
            }
        }
        let _restore = Restore(OVERRIDE.replace(Some(npc)));
        call.original();
    }
    pub(super) fn reach(call: &mut Call) {
        if !OVERRIDE.with_borrow(Option::is_some) { return; }
        // Either overload can be registered. Never widen the minimum-distance
        // exclusion query or unrelated attacks, finishers and AI lookups.
        let i = if call.arg_type_name(1) == "Float" { 1 } else { 2 };
        if call.arg_type_name(i) == "Float" && call.arg_number(i).is_some_and(|d| (5.0..REACH).contains(&d)) {
            call.set_arg_float(i, REACH as f32);
        }
    }

    pub(super) fn target(call: &mut Call) {
        OVERRIDE.with_borrow(|o| {
            let Some(npc) = o else { return };
            if call
                .result()
                .is_some_and(|(_, t)| t.kind() == red4ext_abi::rtti::RttiKind::Handle as u8)
            {
                // GetTargetObject performs its own distance, validity and
                // attitude checks on this handle, including minimum range.
                if melee_trace_on() {
                    cvr_host::log!("[flash] resolving {}\n", entity_id(npc));
                }
                call.set_result_from(std::ptr::from_ref(npc).cast());
            }
        });
    }

    pub(super) fn decide(call: &mut Call) {
        let Some(sel) = selected(&SELECTION, false) else { return };
        let si = call.arg_handle(1);
        let player = si_owner(&si);
        if entity_id(&player) != sel.player || psm_entity(&player, "FinisherTarget") != 0 || !is_player_physical_melee(&si) {
            return;
        }
        if sel.blocked {
            call.set_result_bool(false);
            return;
        }
        let Ok(npc) = super::super::find_entity(sel.id) else {
            call.set_result_bool(false);
            return;
        };
        if !super::super::vr_perks::leap_combatant(&player, &npc) {
            call.set_result_bool(false);
            return;
        }
        with_target(call, npc);
        if call.result_bool() {
            if melee_trace_on() {
                cvr_host::log!("[flash] confirmed target {} at release\n", sel.id);
            }
            store(
                &PENDING,
                Some(Selection {
                    stamp: Instant::now(),
                    ..sel
                }),
            );
        }
    }

    pub(super) fn start(call: &mut Call) {
        if let Some(sel) = selected(&PENDING, true) {
            let owner = si_owner(&call.arg_handle(1));
            if entity_id(&owner) == sel.player && psm_entity(&owner, "FinisherTarget") == 0
                && !r::b(&call.arg_handle(0), "GetBoolParameter", &[n("bossFinisherAttack"), A::B(true)])
                && !super::super::vr_perks::finisher_action_active()
            {
                if let Ok(npc) = super::super::find_entity(sel.id) {
                    if !super::super::vr_perks::leap_combatant(&owner, &npc) {return;}
                    if melee_trace_on() {
                        cvr_host::log!("[flash] entering leap on {}\n", sel.id);
                    }
                    cvr_rig::vrik::body_heading::remember_leap_view();
                    *LANDING.lock().unwrap_or_else(|p|p.into_inner())=Some((sel.player,Instant::now(),false));
                    with_target(call, npc);
                    if psm_bool(&owner, "MeleeLeap") {
                        flight::start(sel.player);
                    }
                }
            }
        }
    }
}

const POST_LEAP_WINDOW: f64 = 1.50;
const LEAP_MOVE_TAIL: f64 = 0.45;

fn si_owner(si: &Handle) -> Handle {
    rt::field(si, "executionOwner").map(|v| v.handle()).unwrap_or_else(Handle::null)
}
fn is_player_physical_melee(si: &Handle) -> bool {
    r::is_a(&si_owner(si), "PlayerPuppet") && native::<bool>("VRPhysicalMelee", &[]) == Some(true)
}
fn psm_board(pl: &Handle) -> Option<(Handle, Handle)> {
    let defs = super::boards::defs().ok()?;
    let def = super::boards::definition(&defs, "PlayerStateMachine").ok()?.clone();
    let board = super::boards::local_board(entity_id(pl), &def).ok()?;
    if board.is_null() {
        return None;
    }
    Some((def, board))
}
fn psm_bool(pl: &Handle, field: &str) -> bool {
    let Some((def, board)) = psm_board(pl) else { return false };
    let Ok(id) = super::boards::field(&def, field) else { return false };
    rt::call(&board, "GetBool", &[A::P(id)]).is_some_and(|o| Val::of(&o).bool())
}
fn psm_entity(pl: &Handle, field: &str) -> u64 {
    let Some((def, board)) = psm_board(pl) else { return 0 };
    let Ok(id) = super::boards::field(&def, field) else { return 0 };
    // SAFETY: an EntityID result (8 bytes).
    rt::call(&board, "GetEntityID", &[A::P(id)]).map_or(0, |o| unsafe { *(o.as_ptr() as *const u64) })
}
fn psm_int(pl: &Handle, field: &str) -> i32 {
    let Some((def, board)) = psm_board(pl) else { return -1 };
    let Ok(id) = super::boards::field(&def, field) else { return -1 };
    rt::num(&board, "GetInt", &[A::P(id)]).map_or(-1, |x| x as i32)
}
fn perk_leaped_distance() -> f64 {
    let Ok(defs) = super::boards::defs() else { return 0.0 };
    let Ok(def) = super::boards::definition(&defs, "PlayerPerkData") else { return 0.0 };
    let Ok(board) = super::boards::system_board(def) else { return 0.0 };
    if board.is_null() {
        return 0.0;
    }
    let Ok(id) = super::boards::field(def, "LeapedDistance") else { return 0.0 };
    rt::num(&board, "GetFloat", &[A::P(id)]).unwrap_or(0.0)
}
fn clear_perk_leaped_distance() {
    let Ok(defs) = super::boards::defs() else { return };
    let Ok(def) = super::boards::definition(&defs, "PlayerPerkData") else { return };
    let Ok(board) = super::boards::system_board(def) else { return };
    if board.is_null() {
        return;
    }
    let Ok(id) = super::boards::field(def, "LeapedDistance") else { return };
    rt::call(&board, "SetFloat", &[A::P(id), A::N(0.0), A::B(true)]);
}
/// True while Flash and Thunderclap / Mantis Blades MeleeLeap (or its short deceleration tail) is moving the player,
/// so weapon_combat resets swept geometry without imposing the 0.8 s EQUIP_MUTE.
pub(super) fn is_leap_movement(pl: &Handle) -> bool {
    if pl.is_null() {
        return false;
    }
    let now = real_time();
    with(pl, |c| c.leap_active || (c.leap_ended > 0.0 && now >= c.leap_ended && now - c.leap_ended <= LEAP_MOVE_TAIL))
}
/// True during the post-leap VR swing window so the player's physical swing after releasing RT dispatches
/// `MeleeStrongAttack0` and receives `ModifyDamageWithLeapedDistance`.
pub(super) fn post_leap_strong(pl: &Handle) -> bool {
    if pl.is_null() {
        return false;
    }
    let now = real_time();
    with(pl, |c| c.post_leap_active && now < c.post_leap_until)
}
/// Expire the post-leap strong-swing window and clear `PlayerPerkData.LeapedDistance` if no hit consumed it.
pub(super) fn tick_post_leap(pl: &Handle) {
    if pl.is_null() {
        return;
    }
    flight::tick(pl);
    let now = real_time();
    let expired = with(pl, |c| {
        if c.post_leap_active && now >= c.post_leap_until {
            c.post_leap_active = false;
            c.post_leap_until = 0.0;
            true
        } else {
            false
        }
    });
    if expired {
        clear_perk_leaped_distance();
    }
}
/// Diagnostic snapshot for the `melee_leap` dev command.
pub(super) fn dev_leap_status() -> String {
    let pl = super::belt::player();
    if pl.is_null() {
        return "no player".into();
    }
    let mw = psm_int(&pl, "MeleeWeapon");
    let ml = psm_bool(&pl, "MeleeLeap");
    let fin = psm_entity(&pl, "FinisherTarget");
    let can_leap = stat(entity_id(&pl), "CanMeleeLeap");
    let can_air = stat(entity_id(&pl), "CanMeleeLeapInAir");
    let bb_dist = perk_leaped_distance();
    let pos = world_pos(&pl).unwrap_or([0.0; 3]);
    let (leaps, active, post, last_d, hits, base, dealt) = with(&pl, |c| {
        (c.leap_count, c.leap_active, c.post_leap_active, c.last_leaped_distance, c.confirmed_hits, c.last_base, c.last_dealt)
    });
    format!(
        "{} mw={mw} meleeLeap={ml} canLeap={can_leap:.0} canAir={can_air:.0} bbDist={bb_dist:.2} leaps={leaps} active={active} post={post} lastDist={last_d:.2} fin={fin} hits={hits} base={base:.1} dealt={dealt:.1} pos=({:.2},{:.2},{:.2})",
        flash::diagnostic(),
        pos[0],
        pos[1],
        pos[2]
    )
}

/// MeleeTransition::WantsToLightAttack / WantsToStrongAttack (scripted statics): refused for the player while physical
/// melee is on (the swing is the attack).
fn wants_attack(call: &mut Call) {
    let si = call.arg_handle(1);
    if is_player_physical_melee(&si) {
        call.set_result_bool(false);
    }
}
fn no_deflect_attack(call: &mut Call) {
    let si = call.arg_handle(1);
    let owner = rt::field(&si, "executionOwner").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if r::is_a(&owner, "PlayerPuppet") {
        deflect_refuse(call, "the counter attack state's enter condition");
    }
}
/// MEL-31: MeleeDeflectDecisions.ToMeleeDeflectAttack, Override: the deflect state's own way into the counter attack
/// (true once a deflect landed: the temporary successfulDeflect), asked before the counter attack state's enter
/// condition, refused for the player the same way (the slow motion set up from here when it would have gone).
fn no_deflect_way(call: &mut Call) {
    let si = call.arg_handle(1);
    let owner = rt::field(&si, "executionOwner").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if r::is_a(&owner, "PlayerPuppet") {
        deflect_refuse(call, "the deflect state's way into it (ToMeleeDeflectAttack)");
    }
}
/// MEL-31: MeleeDeflectAttackEvents.OnEnter (before): the game's counter attack state entered for V after all -- a way
/// in that neither refusal covers; told each time (the first 20, every 50th) with what physical melee said, so a play
/// shows it at once.
fn counter_entered(call: &mut Call) {
    let si = call.arg_handle(1);
    let owner = rt::field(&si, "executionOwner").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if !r::is_a(&owner, "PlayerPuppet") || !deflect_log() {
        return;
    }
    let n = COUNTERS_ENTERED.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    if n <= 20 || n % 50 == 0 {
        cvr_host::log!(
            "[melee] the game's counter attack state was entered for V anyway ({n} this launch): physical melee {}; a way in neither refusal covers (MEL-31)\n",
            on_off(native::<bool>("VRPhysicalMelee", &[]))
        );
    }
}
/// MEL-31: the counter attack states entered for V this launch (none, with both refusals).
static COUNTERS_ENTERED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// MEL-29, MEL-30, MEL-31: the game's answer taken, the counter attack refused for the player, the slow motion set up
/// when the game would have gone into it.
fn deflect_refuse(call: &mut Call, at: &str) {
    let log = deflect_log();
    let physical = if log { native::<bool>("VRPhysicalMelee", &[]) } else { None };
    let ran = call.original();
    let would = ran && call.result_bool();
    call.set_result_bool(false);
    if would {
        deflect_slow_note(&call.this());
    }
    if log && (would || !ran) {
        let n = DEFLECT_ATTACKS_LEFT_OUT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        if n <= 10 || n % 50 == 0 {
            cvr_host::log!("[melee] a deflect's automatic counter attack left out ({n} this launch): the swing is the attack (MEL-29)\n");
            cvr_host::log!(
                "[melee] refused at {at}: the game {}; physical melee {} (refused for V whatever it says, MEL-31)\n",
                if ran { "would have gone into it" } else { "was not asked" },
                on_off(physical)
            );
        }
    }
}
/// MEL-31: a yes-or-no native's answer for the log.
fn on_off(v: Option<bool>) -> &'static str {
    match v {
        Some(true) => "on",
        Some(false) => "off",
        None => "not answered",
    }
}
/// MEL-32: whether the deflect's and counter attack's lines are written (the launcher's DEBUG, or CVR_LOG_VERBOSE=1);
/// the first time they are, a line says so.
fn deflect_log() -> bool {
    if !cvr_host::log::verbose() {
        return false;
    }
    static TOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !TOLD.swap(true, std::sync::atomic::Ordering::Relaxed) {
        cvr_host::log!("[melee] the launcher's DEBUG is on: deflects, the counter attack's refusals, its slow motion and damage after a deflect are logged (MEL-32)\n");
    }
    true
}
/// MEL-29: the deflect attacks refused this launch.
static DEFLECT_ATTACKS_LEFT_OUT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// MEL-31: the last melee blow V deflected (its attacker's entity, deflect_clock), the deflects seen and the hits on a
/// deflected attacker told this launch; how long after a deflect a hit on its attacker is told.
static DEFLECT_LAST: Mutex<(u64, f64)> = Mutex::new((0, -1.0));
static DEFLECTS_SEEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static DEFLECTED_HURT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
const DEFLECT_AFTER: f64 = 2.0;
/// An object's class name for the log.
fn class_of(o: &Handle) -> String {
    if o.is_null() {
        return "nobody".to_string();
    }
    // SAFETY: a live object's class (RTTI up: a hook of the running game).
    red4ext_abi::rtti::RttiSystem::get().and(unsafe { red4ext_abi::rtti::object_class(o.instance) }).map(|c| c.class_name().text().to_string()).unwrap_or_default()
}
/// MEL-31, DamageSystem.ModifyHitData (after): a melee blow V deflected, its attacker kept for deflected_hurt; the
/// first 20 and every 50th told with what physical melee said, the hands' kind and the melee state (MEL-32: only with
/// the launcher's DEBUG).
fn deflect_seen(pl: &Handle, data: &Handle, state: Option<f64>) {
    if !deflect_log() {
        return;
    }
    let attacker = r::o(data, "GetInstigator", &[]);
    if let Ok(mut g) = DEFLECT_LAST.lock() {
        *g = (entity_id(&attacker), deflect_clock());
    }
    let n = DEFLECTS_SEEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    if n <= 20 || n % 50 == 0 {
        let physical = native::<bool>("VRPhysicalMelee", &[]);
        // SAFETY: an atomic read of the kind the combat frame published.
        let kind = unsafe { cvr_rig::vrik::cyberware::cvr_cyberware_selected_kind() };
        let state = state.map_or_else(|| "unknown".to_string(), |v| format!("{v:.0}"));
        let weapon_state = psm_text(pl, "MeleeWeapon");
        cvr_host::log!(
            "[melee] V deflected a melee blow from a {} ({n} this launch): physical melee {}, the hands' kind {kind}, the melee state {state}, MeleeWeapon {weapon_state} (MEL-31)\n",
            class_of(&attacker),
            on_off(physical)
        );
    }
}
/// MEL-31, ScriptedPuppet.OnDamageReceived (after): damage on the attacker V last deflected, within DEFLECT_AFTER of
/// the deflect: told with the attack's record and kind, whether it is V's, and V's strokes on them in the last half
/// second (the first 20 and every 50th), so a play shows what struck them.
fn deflected_hurt(pl: &Handle, npc: &Handle, data: &Handle, total: f64) {
    // MEL-32: deflect_seen keeps no attacker without the launcher's DEBUG
    if !cvr_host::log::verbose() {
        return;
    }
    let (id, at) = DEFLECT_LAST.lock().map(|g| *g).unwrap_or((0, -1.0));
    let ago = deflect_clock() - at;
    if id == 0 || at < 0.0 || !(0.0..=DEFLECT_AFTER).contains(&ago) || entity_id(npc) != id {
        return;
    }
    let n = DEFLECTED_HURT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    if n > 20 && n % 50 != 0 {
        return;
    }
    let instigator = r::o(data, "GetInstigator", &[]);
    let by_v = !instigator.is_null() && entity_id(&instigator) == entity_id(pl);
    let definition = r::o(data, "GetAttackDefinition", &[]);
    let rid = if definition.is_null() { 0 } else { record_id(&definition) };
    let record = crate::tdb_names::name_of(rid).unwrap_or_else(|| format!("{rid:#x}"));
    let kind = rt::call(data, "GetAttackType", &[]).and_then(|o| Val::of(&o).num()).unwrap_or(-1.0);
    let now = super::gesture_time::now();
    let strokes = with(pl, |c| c.tickets.iter().filter(|t| t.intended == id && now >= t.time && now - t.time < 0.5).count());
    let weapon_state = psm_text(pl, "MeleeWeapon");
    cvr_host::log!(
        "[melee] the attacker V deflected took {total:.1} damage {ago:.2} s after the deflect: attack {record} (attack type {kind:.0}), {}, V's strokes on them in the last 0.5 s: {strokes}, MeleeWeapon {weapon_state} (MEL-31)\n",
        if by_v { "V's" } else { "not V's" }
    );
}
/// MEL-31: the player's PlayerStateMachine int `field` for the log ("unknown" when it cannot be read). MeleeWeapon
/// (gamePSMMeleeWeapon): 10 the deflect, 20 the game's counter attack, 15 a block attack, 8 the block, 2 idle.
fn psm_text(pl: &Handle, field: &str) -> String {
    let v = (|| {
        let defs = super::boards::defs().ok()?;
        let def = super::boards::definition(&defs, "PlayerStateMachine").ok()?;
        let (board, id) = (super::boards::local_board(entity_id(pl), def).ok()?, super::boards::field(def, field).ok()?);
        if board.is_null() {
            return None;
        }
        rt::num(&board, "GetInt", &[A::P(id)])
    })();
    v.map_or_else(|| "unknown".to_string(), |v| format!("{v:.0}"))
}
/// MEL-30: a deflect's slow motion waiting for its start (the state's slowMoStart after the deflect).
struct DeflectSlow {
    at: f64,
    until: f64,
    amount: f64,
    duration: f64,
    ease_in: u64,
    ease_out: u64,
}
/// MEL-30: when the condition last said a deflect would start the counter attack (it is asked again each frame while
/// the deflect state lasts: one deflect, one slow motion), and the slow motion waiting.
static DEFLECT_SLOW: Mutex<(f64, Option<DeflectSlow>)> = Mutex::new((-1.0, None));
/// MEL-30: the slow motions played this launch, and whether the parameters' line was told.
static DEFLECT_SLOWS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static DEFLECT_SLOW_TOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// MEL-30: seconds since the first ask, a steady clock of the process (the slow motion's own start is real time: no
/// dilation runs when it is due, or it is not played).
fn deflect_clock() -> f64 {
    static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    T0.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
}
/// MEL-30: a deflect that would have started the counter attack: its slow motion set up from the state's parameters
/// (the script's defaults where the state has none), once per deflect.
fn deflect_slow_note(this: &Handle) {
    let now = deflect_clock();
    let Ok(mut g) = DEFLECT_SLOW.lock() else { return };
    let fresh = g.0 < 0.0 || now - g.0 > 0.25;
    g.0 = now;
    if !fresh || g.1.is_some() {
        return;
    }
    // MEL-31 (r88): asked from the deflect state's own way into the counter attack (no_deflect_way), `this` is the
    // deflect state's, whose parameters are not the counter attack state's: those are read from the TweakDB, where
    // the counter attack state keeps them (COUNTER_STATE)
    let own = r::is_a(this, "MeleeDeflectAttackDecisions");
    let float = |name: &str, default: f64| -> (f64, bool) {
        let a = r::Arg::new(name);
        let v = if own { rt::num(this, "GetStaticFloatParameterDefault", &[a.a(), A::N(-1.0)]) } else { counter_float(name) };
        match v {
            Some(v) if v >= 0.0 => (v, true),
            _ => (default, false),
        }
    };
    // the curve as the state's own getter answers it, None included (the game passes it on as it is: the counter attack
    // state's ease-in is None, its ease-out DiveEaseOut); Linear only where nothing answers (r87 made a None Linear)
    let linear = r::cname("Linear");
    let curve = |name: &str| -> u64 {
        let a = r::Arg::new(name);
        let v = if own {
            rt::call(this, "GetStaticCNameParameterDefault", &[a.a(), A::Name(linear)]).map(|o| Val::of(&o).name_hash())
        } else {
            counter_name(name, linear)
        };
        v.unwrap_or(linear)
    };
    let (amount, a_ok) = float("slowMoAmount", 0.10);
    let (duration, d_ok) = float("slowDuration", 0.10);
    let (start, s_ok) = float("slowMoStart", 0.10);
    let (amount, duration, start) = (amount.clamp(0.01, 1.0), duration.clamp(0.01, 2.0), start.clamp(0.0, 1.0));
    if deflect_log() && !DEFLECT_SLOW_TOLD.swap(true, std::sync::atomic::Ordering::Relaxed) {
        let from = match (a_ok && d_ok && s_ok, own) {
            (true, true) => "the counter attack state's parameters",
            (true, false) => "the counter attack state's TweakDB values, MEL-31",
            _ => "the script's defaults where the state gave none",
        };
        cvr_host::log!("[melee] the deflect's slow motion: time at {amount:.2} for {duration:.2} s, {start:.2} s after the deflect ({from}) (MEL-30)\n");
    }
    g.1 = Some(DeflectSlow { at: now + start, until: now + start + 0.5, amount, duration, ease_in: curve("slowMoEaseIn"), ease_out: curve("slowMoEaseOut") });
}
/// MEL-31: the counter attack state's static parameters in the TweakDB (the state machine's record, then the state's).
const COUNTER_STATE: &str = "playerStateMachineMelee.meleeDeflectAttack.";
fn counter_float(name: &str) -> Option<f64> {
    let id = red4ext_abi::tweakdbid::from_name(&format!("{COUNTER_STATE}{name}"));
    rt::static_call("TweakDBInterface", "GetFloat", &[A::Name(id), A::N(-1.0)]).and_then(|o| Val::of(&o).num())
}
fn counter_name(name: &str, default: u64) -> Option<u64> {
    let id = red4ext_abi::tweakdbid::from_name(&format!("{COUNTER_STATE}{name}"));
    rt::static_call("TweakDBInterface", "GetCName", &[A::Name(id), A::Name(default)]).map(|o| Val::of(&o).name_hash())
}
/// MEL-30, each frame: the deflect's slow motion once its start is due, as the counter attack state played it (reason
/// "deflect", only while no other time dilation runs; it waits up to half a second for one to end, then is let go).
pub(super) fn deflect_slow_tick() {
    let now = deflect_clock();
    let s = {
        let Ok(mut g) = DEFLECT_SLOW.lock() else { return };
        match &g.1 {
            Some(s) if now >= s.at => g.1.take(),
            _ => return,
        }
    };
    let Some(s) = s else { return };
    let ts = super::game_system("GetTimeSystem");
    if ts.is_null() {
        return;
    }
    if rt::call(&ts, "IsTimeDilationActive", &[A::Name(0)]).is_some_and(|o| Val::of(&o).bool()) {
        if now <= s.until {
            if let Ok(mut g) = DEFLECT_SLOW.lock() {
                g.1.get_or_insert(s);
            }
        } else if deflect_log() {
            cvr_host::log!("[melee] a deflect's slow motion not played: another slow motion ran until it was too late (MEL-30)\n");
        }
        return;
    }
    let set = rt::call(&ts, "SetTimeDilation", &[A::Name(r::cname("deflect")), A::N(s.amount), A::N(s.duration), A::Name(s.ease_in), A::Name(s.ease_out)]).is_some();
    let n = DEFLECT_SLOWS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    if (n <= 10 || n % 50 == 0) && deflect_log() {
        let how = if set { "played" } else { "NOT taken by the time system" };
        cvr_host::log!("[melee] a deflect's slow motion {how}, with no counter attack ({n} this launch) (MEL-30)\n");
    }
}
/// MeleeTransition::AnyMeleeAttackPressed (scripted static, 1 arg): refused for the player while physical melee is on
/// so RT never triggers MeleeBlockAttack, MeleeDash->SprintAttack, or drops MeleeBlock/MeleeDeflect.
fn any_melee_attack_pressed(call: &mut Call) {
    let si = call.arg_handle(0);
    if is_player_physical_melee(&si) {
        call.set_result_bool(false);
    }
}
/// MeleeEquippingDecisions.ToMeleeEquipAttack / MeleeChargedHoldDecisions.ToMeleeStrongAttack: refused while physical
/// melee is on so holding/releasing RT enters MeleeLeap when a target is in range, or returns to MeleeIdle with no
/// flat-screen attack.
fn block_melee_transition(call: &mut Call) {
    let si = call.arg_handle(1);
    if is_player_physical_melee(&si) {
        call.set_result_bool(false);
    }
}
/// MeleeLeapDecisions.ToMeleeStrongAttack: after Flash & Thunderclap / Relic leap arrives, exit cleanly to MeleeIdle
/// instead of firing a flat-screen MeleeStrongAttack — unless a finisher (`FinisherTarget` / `bossFinisherAttack`) owns
/// the leap.
fn leap_to_strong_attack(call: &mut Call) {
    let (sc, si) = (call.arg_handle(0), call.arg_handle(1));
    if !is_player_physical_melee(&si) {
        return;
    }
    let owner = si_owner(&si);
    let is_finisher = psm_entity(&owner, "FinisherTarget") != 0 || r::b(&sc, "GetBoolParameter", &[n("bossFinisherAttack"), A::B(true)]);
    if !is_finisher {
        call.set_result_bool(false);
    }
}
/// MeleeLeapEvents.OnEnter (after): record active leap movement and arm the strong-swing window when LeapToTarget
/// succeeded so the player's physical swing is never muted by EQUIP_MUTE and gets Flash & Thunderclap's bonus damage.
fn melee_leap_enter(call: &mut Call) {
    let si = call.arg_handle(1);
    if !is_player_physical_melee(&si) {
        return;
    }
    let owner = si_owner(&si);
    if !psm_bool(&owner, "MeleeLeap") {
        return;
    }
    let dist = perk_leaped_distance();
    let now = real_time();
    with(&owner, |c| {
        c.leap_active = true;
        c.leap_started = now;
        c.leap_count += 1;
        if dist > 0.0 {
            c.post_leap_active = true;
            c.post_leap_until = now + 2.0;
            c.last_leaped_distance = dist;
        }
    });
    cvr_host::vlog!("[melee] leap entered: dist={dist:.2} m\n");
}
/// MeleeLeapEvents.OnExit / OnForcedExit (after): clear `IsInMeleeLeapState` (which vanilla only clears in
/// `MeleeAttackGenericEvents.OnExit`, otherwise healing stays blocked) and keep the post-leap strong-swing window live.
fn melee_leap_exit(call: &mut Call) {
    let (sc, si) = (call.arg_handle(0), call.arg_handle(1));
    if !is_player_physical_melee(&si) {
        return;
    }
    let this = call.this();
    let to_strong = rt::field(&this, "m_exitingToMeleeStrongAttack").is_some_and(|v| v.bool());
    if to_strong {
        return;
    }
    rt::call(&sc, "SetPermanentBoolParameter", &[n("IsInMeleeLeapState"), A::B(false), A::B(true)]);
    let owner = si_owner(&si);
    let dist = perk_leaped_distance();
    let now = real_time();
    with(&owner, |c| {
        c.leap_active = false;
        c.leap_ended = now;
        if dist > 0.0 {
            c.post_leap_active = true;
            c.post_leap_until = now + POST_LEAP_WINDOW;
            c.last_leaped_distance = dist;
        }
    });
    cvr_host::vlog!("[melee] leap exited to idle: dist={dist:.2} m\n");
}
const LEAP_LAND_SHORT_M: f64 = 0.35;

// A fast locked leap needs room for both character capsules. Ease back to
// the native radius at range. Ordinary melee and close dashes retain reach.
fn landing_radius(delta: V3, locked: bool) -> f64 {
    if !locked { return LEAP_LAND_SHORT_M; }
    let horizontal = delta[0].hypot(delta[1]);
    let clearance = LEAP_LAND_SHORT_M + (0.90 - LEAP_LAND_SHORT_M) * ((horizontal - 3.) / 5.).clamp(0., 1.);
    // At 21 m the last simulated step can cover 0.8 m. Reserve a fraction
    // of that overrun while keeping the target in a follow-up swing's reach.
    clearance + ((horizontal - 14.) * 0.04).clamp(0., 0.28)
}

#[test]
fn locked_leap_leaves_space_for_both_capsules_at_range() {
    let p = [0.;3];
    for t in [[8.,0.,0.], [0.,21.,0.], [12.,9.,2.]] {
        let radius = landing_radius(t,true);
        assert!((0.9..=1.18_f64 + 1e-6).contains(&radius));
        let (end,_) = leap_landing(t,p,[0.,0.,t[2]],radius).unwrap();
        if t[1] == 21. {
            let (reserved, _) = leap_landing(t, p, [0.,20.,0.], radius).unwrap();
            assert!((reserved[1] - 19.82).abs() < 1e-6);
            assert!(leap_landing(t, p, [0.,22.,0.], radius).is_none());
        }
        assert_eq!(t[2],end[2]);
        assert!((t[0]-end[0]).hypot(t[1]-end[1])>0.85);
        assert_eq!(landing_radius(t,false),LEAP_LAND_SHORT_M);
    }
    assert_eq!(landing_radius([2.,0.,1.],true),LEAP_LAND_SHORT_M);
    assert!(leap_landing([0.,0.,9.],p,p,0.9).is_none());
}

// AdjustPlayerPosition already selects parabolic motion. The stock
// CompensateTargetPos only supplies gravity beyond five metres, outside
// short hops. Preserve its duration and
// destination and choose gravity from the rise above the landing chord.
fn hop_gravity(height: f64, duration: f64) -> Option<f64> {
    if !(0.06..=3.0).contains(&duration) || !(0.01..=10.0).contains(&height) {
        return None;
    }
    Some(-8. * height / (duration * duration))
}

fn hop_clearance(start: V3, end: V3, mut blocked: impl FnMut(V3,V3)->bool) -> f64 {
    let delta = sub(end, start);
    let horizontal = [delta[0],delta[1],0.];
    let run = len(horizontal);
    if !(0.7..=41.).contains(&run) || !(-40.0..=40.0).contains(&delta[2]) { return 0.; }
    let right = norm([-horizontal[1],horizontal[0],0.]);
    let rise = (0.16 * run + 0.62 * delta[2].max(0.)).clamp(0.27,9.0);
    // Bound arc-to-chord error even at long range. Test the body and
    // crown, and keep the native fallback under a low ceiling.
    let steps = ((run/1.8).ceil() as usize).clamp(4,24);
    for h in [rise, rise * 0.5] {
        let clear = [0., -0.20, 0.20].into_iter().all(|side| {
            let point = |t:f64,z:f64| add(add(start,mul(delta,t)), add(mul(right,side),
                [0.,0.,z + h*4.*t*(1.-t)]));
            [1.96+h/(steps*steps) as f64,0.94,0.15].into_iter().all(|z|
                (0..steps).all(|i| !blocked(point(i as f64/steps as f64,z),point((i+1) as f64/steps as f64,z))))
        });
        if clear { return h; }
    }
    0.
}

fn flash_hop(this: &Handle, request: &Handle, target: &Handle, player: V3, landing: V3) {
    if request.is_null() || !flash::adjusting(target) { return; }
    let Some(at) = world_pos(target) else { return };
    let distance = dist(at, player);
    let Some(duration) = rt::num(this, "CalculateAdjustmentDuration", &[A::N(distance)]) else { return };
    let sq = super::game_system("GetSpatialQueriesSystem");
    if sq.is_null() { return; }
    let height = hop_clearance(player,landing,|a,b| {
        let mut hit = super::blade_protocol::TraceHit::default();
        super::blade_protocol::raycast_method(&sq,a.map(|x| x as f32),b.map(|x| x as f32),
            "Static",false,false,&mut hit,"SyncRaycastByCollisionGroup")
    });
    let Some(gravity) = hop_gravity(height,duration) else { return };
    rt::call(request,"SetGravity",&[A::N(gravity)]);
    if melee_trace_on() {
        cvr_host::log!("[flash] hop distance={distance:.3} duration={duration:.3} rise={height:.3} gravity={gravity:.3} end_z={:.3} start_z={:.3}\n",landing[2],player[2]);
    }
}

#[test]
fn flash_hop_lands_on_a_slope_and_respects_low_ceiling() {
    for run in [1.7,3.3,4.65,8.,15.,29.,39.5] {
        let h = hop_clearance([0.;3],[run,0.,0.],|_,_| false);
        assert!(h > 0.25);
        assert!(hop_clearance([0.;3],[run,0.,3.],|_,_|false) > h + 1.5);
        assert_eq!(hop_clearance([0.;3],[run,0.,0.],|_,_| true),0.);
        assert_eq!(hop_clearance([0.;3],[run,0.,0.],|a,b| a[2].max(b[2]) > 1.96+0.8*h),h/2.);
        for t in [0.17,0.33,0.49] {
            let g=hop_gravity(h,t).unwrap();
            for dz in [-0.3,0.,0.5] {
                let z = |u:f64| (dz/t-0.5*g*t)*u + 0.5*g*u*u;
                assert!((z(t)-dz).abs()<1e-8);
                assert!((z(0.5*t)-0.5*dz-h).abs()<1e-8);
            }
        }
    }
    assert!(hop_gravity(0.3,0.).is_none());
    assert!(hop_gravity(f64::NAN,0.32).is_none());
}

/// MEL-35: the leaps moved onto their target this launch.
static LEAPS_LANDED_ON: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// MEL-35: the leap's new end `short_m` from the target's centre `t` on the line from the player `p`, the height the game
/// gave its end `l` kept; with how far short of the centre the game stopped (along that line on the ground). None when
/// the game adds displacement, already stops closer (except long-leap braking), or the leap is too short or
/// straight up or down.
fn leap_landing(t: V3, p: V3, l: V3, short_m: f64) -> Option<(V3, f64)> {
    let along = norm(sub(t, p));
    let ground = (along[0] * along[0] + along[1] * along[1]).sqrt();
    let short = (t[0] - l[0]) * along[0] + (t[1] - l[1]) * along[1];
    // Only the longest locked lunges can extend a normal safety offset.
    // Preserve steep targets, custom endpoints and additive displacements.
    let reserve = short_m > 0.90 && (0.94..=1.01).contains(&short) && ground >= 0.97;
    if ground < 0.1 || len(sub(t, p)) < 0.5 || (short <= short_m && !reserve) {
        return None;
    }
    Some(([t[0] - along[0] * short_m, t[1] - along[1] * short_m, l[2]], short))
}
/// MEL-35: DefaultTransition.CompensateTargetPos (after), for MeleeLeapEvents only: (adjustRequest, target,
/// targetPosition, distanceRadius, playerPosition) -> the point the leap slides to.
fn leap_lands_on_target(call: &mut Call) {
    if native::<bool>("VRPhysicalMelee", &[]) != Some(true) {
        return;
    }
    let this = call.this();
    if rt::field(&this, "m_isFinisher").is_some_and(|v| v.bool()) {
        return;
    }
    let vector = |i: usize| -> Option<[f32; 4]> {
        let (p, ty) = call.arg(i)?;
        // SAFETY: a Vector4 argument's storage.
        (ty.name().text() == "Vector4" && !p.is_null()).then(|| unsafe { *(p as *const [f32; 4]) })
    };
    let (Some(target_at), Some(player_at)) = (vector(2), vector(4)) else { return };
    let Some((rp, rty)) = call.result() else { return };
    if rty.name().text() != "Vector4" || rp.is_null() {
        return;
    }
    // SAFETY: the Vector4 result the original wrote.
    let landing = unsafe { *(rp as *const [f32; 4]) };
    let (t, p, l) = (f3(target_at), f3(player_at), f3(landing));
    if len(t) < 1e-3 {
        // no slot's point: the game's request follows the target itself and stops distanceRadius (0.9 m) from it
        let request = call.arg_handle(0);
        if request.is_null() {
            return;
        }
        let target = call.arg_handle(1);
        let at = world_pos(&target);
        let radius = at.map_or(LEAP_LAND_SHORT_M, |v| landing_radius(sub(v, p), flash::adjusting(&target)));
        if let Some(at) = at {
            let landing = sub(at, mul(norm(sub(at, p)), radius));
            flash_hop(&this, &request, &target, p, landing);
        }
        rt::call(&request, "SetDistanceRadius", &[A::N(radius)]);
        cvr_host::vlog!("[melee] leap with no slot point: radius {radius:.2} m (MEL-35)\n");
        return;
    }
    let target = call.arg_handle(1);
    let radius = landing_radius(sub(t, p), flash::adjusting(&target));
    let endpoint = leap_landing(t, p, l, radius);
    flash_hop(&this,&call.arg_handle(0),&target,p,endpoint.map_or(l,|v|v.0));
    let Some((to, short)) = endpoint else { return };
    let leap = len(sub(t, p));
    // SAFETY: as above; the result's w is kept.
    unsafe { *(rp as *mut [f32; 4]) = [to[0] as f32, to[1] as f32, to[2] as f32, landing[3]] };
    let n = LEAPS_LANDED_ON.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    if n == 1 {
        cvr_host::log!(
            "[melee] leap endpoint changed from {short:.2} to {radius:.2} m clearance (MEL-35)\n"
        );
    }
    cvr_host::vlog!("[melee] leap {leap:.1} m lands on the target: the game stopped {short:.2} m short, now {radius:.2} m ({n} this launch) (MEL-35)\n");
}
/// MeleePublicSafeEvents.OnTick (before): no idle auto-unequip of a melee weapon.
fn no_idle_unequip(call: &mut Call) {
    r::hset(&call.this(), "m_unequipTime", -1.0);
}

/// The hooks on members, in reds_hooks' table.
pub(super) const HOOKS: [(&str, &str, Kind, HookFn); 19] = [
    ("ScriptedPuppetPS", "PushAerialTakedownActionEventToPSM", Kind::Override, flight::auto_drop),
    ("MeleeLeapDecisions", "EnterCondition", Kind::Override, flash::decide),
    ("MeleeLeapEvents", "OnEnter", Kind::Override, flash::start),
    ("DamageSystem", "CalculateDamageVariants", Kind::Before, calculate_damage),
    ("DamageSystem", "DealDamages", Kind::Before, deal_damages),
    ("DamageSystem", "SendDamageEvents", Kind::Before, send_damage),
    ("DamageSystem", "ModifyHitData", Kind::After, deflect_tutorial),
    ("ScriptedPuppet", "OnDamageReceived", Kind::After, damage_received),
    ("MeleePublicSafeEvents", "OnTick", Kind::Before, no_idle_unequip),
    ("MeleeDeflectAttackDecisions", "EnterCondition", Kind::Override, no_deflect_attack),
    // MEL-31 (r88)
    ("MeleeDeflectDecisions", "ToMeleeDeflectAttack", Kind::Override, no_deflect_way),
    ("MeleeDeflectAttackEvents", "OnEnter", Kind::Before, counter_entered),
    ("MeleeEquippingDecisions", "ToMeleeEquipAttack", Kind::Override, block_melee_transition),
    ("MeleeChargedHoldDecisions", "ToMeleeStrongAttack", Kind::Override, block_melee_transition),
    ("MeleeLeapDecisions", "ToMeleeStrongAttack", Kind::Override, leap_to_strong_attack),
    ("MeleeLeapEvents", "OnEnter", Kind::After, melee_leap_enter),
    ("MeleeLeapEvents", "OnExit", Kind::After, melee_leap_exit),
    ("MeleeLeapEvents", "OnForcedExit", Kind::After, melee_leap_exit),
    // MEL-35 (r110)
    ("MeleeLeapEvents", "CompensateTargetPos", Kind::After, leap_lands_on_target),
];
/// The hooks on scripted statics.
pub(super) const STATIC_HOOKS: [(&str, &str, Kind, HookFn); 5] = [
    ("DefaultTransition", "GetTargetObject", Kind::Before, flash::reach),
    ("DefaultTransition", "GetLeapableObject", Kind::Override, flash::target),
    ("MeleeTransition", "WantsToLightAttack", Kind::Override, wants_attack),
    ("MeleeTransition", "WantsToStrongAttack", Kind::Override, wants_attack),
    ("MeleeTransition", "AnyMeleeAttackPressed", Kind::Override, any_melee_attack_pressed),
];

/// A development check (CVR_MELEE_TEST, inherited by the game from the probe session): 45 s into the loaded save the
/// first melee weapon is drawn; at 52 s the weapon's kind, reach and blade, a stroke begun and the blade swept across
/// the player's front are logged, and the weapon put away.
pub(super) fn self_test(dt: f64) {
    thread_local! {
        static T: std::cell::Cell<(f64, u32, usize)> = const { std::cell::Cell::new((0.0, 0, 0)) };
    }
    // the switch read once, at the first tick (it is inherited at launch: set it before the game starts); this runs
    // every frame, and each read took the environment's lock and scanned its block for nothing
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*ON.get_or_init(|| std::env::var_os("CVR_MELEE_TEST").is_some()) {
        return;
    }
    let pl = super::belt::player();
    let (t, step, first) = T.with(|c| c.get());
    if pl.is_null() || step >= 3 {
        return;
    }
    let p = pl.instance as usize;
    let first = if first == 0 { p } else { first };
    if p == first || native::<bool>("VRLobbyActive", &[]) == Some(true) {
        T.with(|c| c.set((t, step, first)));
        return;
    }
    let t = t + dt;
    let mut next = step;
    if step == 0 && t > 45.0 {
        super::holster::equip_request(&pl, "RequestFirstMeleeWeapon");
        cvr_host::log!("[melee] self-test: the first melee weapon requested (from Rust)\n");
        next = 1;
    } else if step == 1 && t > 52.0 {
        let w = held_item(&pl);
        let is_weapon = r::is_a(&w, "WeaponObject");
        let d = direction(&w);
        let base = world_pos(&pl).unwrap_or([0.0; 3]);
        let fwd = super::belt::m::<[f32; 4]>(&pl, "GetWorldForward", &[]).map(f3).unwrap_or([0.0, 1.0, 0.0]);
        let start = add(base, [0.0, 0.0, 1.2]);
        let end = add(start, mul(fwd, 1.0));
        let began = is_weapon && begin_swing(&pl, &w, 1, false, 8.0);
        let near_list = npcs(&pl, 30.0);
        let near = near_list.len();
        // through the nearest NPC's chest when there is one (the whole attack path), else across the player's front
        let (s0, e0) = match near_list.first().and_then(world_pos) {
            Some(b) => (add(b, [-0.5, 0.0, 1.1]), add(b, [0.5, 0.0, 1.1])),
            None => (start, end),
        };
        let hits = if began { sweep_hit(&pl, &w, v4(s0, 1.0), v4(e0, 1.0), v4(add(s0, [0.0, 0.3, 0.0]), 1.0), v4(add(e0, [0.0, 0.3, 0.0]), 1.0), 0.08, false, [0.0; 4], false, false, 4.0) } else { 0 };
        if let Some(npc) = near_list.first() {
            let friendly = rt::static_call("GameObject", "IsFriendlyTowardsPlayer", &[A::H(npc)]).is_some_and(|o| Val::of(&o).bool());
            let god = super::game_system("GetGodModeSystem");
            let id = [entity_id(npc), 0u64];
            let mode = |m: &str| rt::call(&god, "HasGodMode", &[A::P(id.as_ptr().cast()), A::N(rt::enum_value("gameGodModeType", m))]).is_some_and(|o| Val::of(&o).bool());
            let class = red4ext_abi::rtti::RttiSystem::get().and(unsafe { red4ext_abi::rtti::object_class(npc.instance) }).map(|c| c.class_name().text().to_string()).unwrap_or_default();
            cvr_host::log!(
                "[melee] self-test: the NPC is a {class}, friendly {friendly}, invulnerable {}, immortal {} (from Rust)\n",
                mode("Invulnerable"),
                mode("Immortal")
            );
        }
        let (swings, attacks) = with(&pl, |c| (c.swing_count, c.attack_count));
        let throws = super::melee_throw::counts();
        cvr_host::log!(
            "[melee] self-test: weapon {is_weapon} kind {} reach {:.2} blade ({:.2},{:.2},{:.2}) melee attack {} ; stroke begun {began}, hits {hits}, NPCs within 30 m {near}, swings {swings} attacks {attacks}, throws {:?} (from Rust)\n",
            kind(&w), reach(&w), d[0], d[1], d[2], !melee_attack(&w, false).is_null(), throws
        );
        super::holster::equip_request(&pl, "UnequipWeapon");
        next = 2;
    } else if step == 2 && t > 55.0 {
        let c = with(&pl, |c| (c.attack_count, c.hit_count, c.confirmed_hits, c.last_multiplier, c.damage_events, c.last_native_damage));
        cvr_host::log!(
            "[melee] self-test 3 s later: attacks {} hits {} enhanced confirmed {} last multiplier {:.2} NPC damage events {} last native damage {:.1} (from Rust)\n",
            c.0, c.1, c.2, c.3, c.4, c.5
        );
        cvr_host::log!("[melee] self-test done (from Rust)\n");
        next = 3;
    }
    T.with(|c| c.set((t, next, first)));
}

// ---------------------------------------------------------------- firearm melee & thrown-firearm impacts (Items #13 & #14)

/// Resolve a firearm's own `QuickMelee` attack record (`weapon.GetAttacks()` where `AttackType == QuickMelee`),
/// falling back to TweakDB `Attacks.QuickMelee` so both equipped bash strikes and thrown weapons whose `WeaponObject`
/// was unequipped mid-flight deal native QuickMelee damage.
pub(super) fn quick_melee_record(weapon: &Handle) -> Handle {
    if !weapon.is_null() && r::is_a(weapon, "WeaponObject") {
        if let Some(all) = rt::call(weapon, "GetAttacks", &[]) {
            for x in r::items(&Val::of(&all)) {
                let h = x.handle();
                if !h.is_null() && r::is_a(&h, "Attack_GameEffect") {
                    let rec = r::o(&h, "GetRecord", &[]);
                    let at = r::o(&rec, "AttackType", &[]);
                    let name = rt::call(&at, "Name", &[])
                        .map(|o| Val::of(&o).text())
                        .unwrap_or_default();
                    if name == "QuickMelee" {
                        return rec;
                    }
                }
            }
        }
    }
    let tid = red4ext_abi::tweakdbid::from_name("Attacks.QuickMelee");
    let rec = rt::static_obj("TweakDBInterface", "GetAttackRecord", &[A::Name(tid)]);
    if !rec.is_null() {
        return rec;
    }
    rt::static_obj("TweakDBInterface", "GetRecord", &[A::Name(tid)])
}

/// Map a world impact travel direction against an NPC's world forward vector to Cyberpunk's `AnimFeature_HitReactionsData`
/// `hitDirection` integer convention (`1=Left, 2=Back, 3=Right, 4=Front`).
pub(super) fn hit_direction_int(travel: V3, npc_fwd: V3) -> i32 {
    let fl = (npc_fwd[0] * npc_fwd[0] + npc_fwd[1] * npc_fwd[1]).sqrt();
    let (fx, fy) = if fl > 1e-5 { (npc_fwd[0] / fl, npc_fwd[1] / fl) } else { (0.0, 1.0) };
    // Cyberpunk +X right, +Y fwd, +Z up -> right = (fy, -fx).
    let (rx, ry) = (fy, -fx);
    let df = travel[0] * fx + travel[1] * fy;
    let dr = travel[0] * rx + travel[1] * ry;
    if df.abs() >= dr.abs() {
        if df <= 0.0 { 4 /* Front */ } else { 2 /* Back */ }
    } else if dr >= 0.0 {
        1 /* Left (hit flying toward NPC's right came from their left) */
    } else {
        3 /* Right (hit flying toward NPC's left came from their right) */
    }
}

/// Classify a hit on an NPC into `(EAIHitBodyPart id 1..6, is_leg)` using `HitShapeUserDataBase.GetHitReactionZone`
/// when available, with a live feet-height fallback (`z < hips +0.90m` -> leg, `>= 1.48m` -> head, else torso).
pub(super) fn classify_hit_zone(hit_shape_ud: &Handle, hit_pos: V3, npc: &Handle) -> (i32, bool) {
    if !hit_shape_ud.is_null() && r::is_a(hit_shape_ud, "HitShapeUserDataBase") {
        let zone = rt::static_num("HitShapeUserDataBase", "GetHitReactionZone", &[A::H(hit_shape_ud)]).unwrap_or(-1.0) as i32;
        match zone {
            0 => return (1, false),          // Head
            1 | 2 | 3 => return (2, false),  // ChestLeft / ArmLeft / HandLeft -> LeftTorso
            4 | 5 | 6 => return (3, false),  // ChestRight / ArmRight / HandRight -> RightTorso
            7 => return (4, false),          // Abdomen -> Belly
            8 => return (5, true),           // LegLeft
            9 => return (6, true),           // LegRight
            _ => {}
        }
    }
    let npc_z = world_pos(npc).map_or(hit_pos[2] - 1.1, |p| p[2]);
    let rel_z = hit_pos[2] - npc_z;
    if rel_z >= 1.48 {
        (1, false)
    } else if rel_z >= 0.90 {
        (4, false)
    } else {
        (5, true)
    }
}

/// Queue a native `ForcedHitReactionEvent` on `npc` so firearm melee strikes and upper-body thrown firearm hits
/// reliably play directional Stagger reactions (bypassing vanilla `GetReactionType`'s QuickMelee cooldown quirk).
pub(super) fn queue_forced_reaction(npc: &Handle, hit_type: i32, intensity: i32, hit_source: i32, body_part: i32, hit_dir: i32) {
    if npc.is_null() || r::b(npc, "IsDead", &[]) {
        return;
    }
    let ev = super::lobby_ink::new("ForcedHitReactionEvent");
    if ev.is_null() {
        return;
    }
    r::hset(&ev, "hitIntensity", f64::from(intensity));
    r::hset(&ev, "hitSource", f64::from(hit_source));
    r::hset(&ev, "hitType", f64::from(hit_type));
    r::hset(&ev, "hitBodyPart", f64::from(body_part));
    r::hset(&ev, "hitDirection", f64::from(hit_dir));
    r::hset(&ev, "hitNpcMovementSpeed", -1.0);
    r::hset(&ev, "hitNpcMovementDirection", -1.0);
    rt::call(npc, "QueueEvent", &[A::H(&ev)]);
}

/// Trigger an in-place additive directional hit flinch (`animHitReactionType.Twitch`) directly on the
/// NPC's animation graph — ZERO root-motion step-back, ZERO stagger walking away, ZERO knockdown/tumble!
/// Matches native `HitReactionComponent::SendTwitchDataToAnimationGraph` (`hitReactionComponent.script:4277`).
pub(super) fn queue_inplace_twitch_reaction(
    npc: &Handle,
    intensity: i32,
    hit_source: i32,
    body_part: i32,
    hit_dir: i32,
    anim_variation: i32,
) {
    if npc.is_null() || r::b(npc, "IsDead", &[]) {
        return;
    }
    let feat = super::lobby_ink::new("AnimFeature_HitReactionsData");
    if feat.is_null() {
        return;
    }
    r::hset(&feat, "hitDirection", f64::from(hit_dir));
    r::hset(&feat, "hitIntensity", f64::from(intensity));
    r::hset(&feat, "hitType", 1.0); // animHitReactionType.Twitch (additive in-place flinch, 0 root motion)
    r::hset(&feat, "hitBodyPart", f64::from(body_part));
    r::hset(&feat, "npcMovementSpeed", 0.0);
    r::hset(&feat, "npcMovementDirection", 0.0);
    r::hset(&feat, "stance", 0.0);
    r::hset(&feat, "animVariation", f64::from(anim_variation.rem_euclid(3)));
    r::hset(&feat, "hitSource", f64::from(hit_source));
    if let Some(f) = rt::field(&feat, "useInitialRotation") {
        // SAFETY: useInitialRotation is a Bool field on AnimFeature_HitReactionsData.
        unsafe { *(f.ptr as *mut bool) = false };
    }
    rt::static_call("AnimationControllerComponent", "ApplyFeature", &[A::H(npc), n("hit"), A::H(&feat)]);
    rt::static_call("AnimationControllerComponent", "PushEvent", &[A::H(npc), n("hit")]);
}

/// Check if an NPC is a valid living non-friendly target for firearm melee / thrown-weapon hits.
fn eligible_npc(e: &Handle) -> bool {
    !e.is_null()
        && r::is_a(e, "NPCPuppet")
        && r::b(e, "IsActive", &[])
        && !r::b(e, "IsDead", &[])
        && !r::b(e, "IsDefeated", &[])
        && !rt::static_call("GameObject", "IsFriendlyTowardsPlayer", &[A::H(e)]).is_some_and(|o| Val::of(&o).bool())
}

/// Sweep segment `(prev_a..prev_b) -> (cur_a..cur_b)` against nearby living non-friendly `NPCPuppet` hitshapes
/// (`gameHitRepresentationComponent` via `blade_natives::visit_sweep_contacts`, with a body-cylinder + `"Melee"`
/// raycast fallback). Returns `(npc, npc_id, hit_pos, hit_normal, body_part_id, is_leg)`.
pub(super) fn sweep_npc_hit(
    pl: &Handle,
    prev_a: V3,
    prev_b: V3,
    cur_a: V3,
    cur_b: V3,
    pad: f32,
    max_player_dist: f64,
    ignore_id: impl Fn(u64) -> bool,
) -> Option<(Handle, u64, V3, V3, i32, bool)> {
    let mid = mul(add(cur_a, cur_b), 0.5);
    let half_seg = dist(cur_a, cur_b) * 0.5 + dist(prev_a, cur_a).max(dist(prev_b, cur_b)) + f64::from(pad) + 1.4;
    let mut best: Option<(f64, Handle, u64, V3, V3, i32, bool)> = None;

    let ends: [[f32; 3]; 4] = [
        [prev_a[0] as f32, prev_a[1] as f32, prev_a[2] as f32],
        [prev_b[0] as f32, prev_b[1] as f32, prev_b[2] as f32],
        [cur_a[0] as f32, cur_a[1] as f32, cur_a[2] as f32],
        [cur_b[0] as f32, cur_b[1] as f32, cur_b[2] as f32],
    ];

    for npc in npcs(pl, max_player_dist) {
        if !eligible_npc(&npc) {
            continue;
        }
        let id = entity_id(&npc);
        if id == 0 || ignore_id(id) {
            continue;
        }
        let Some(np) = world_pos(&npc) else { continue };
        let npc_mid = add(np, [0.0, 0.0, 1.0]);
        if dist(npc_mid, mid) > half_seg {
            continue;
        }
        let comp = super::blade::hit_representation(&npc);
        let mut hit_here = false;
        if !comp.is_null() {
            let mut local_best: Option<(f64, V3, V3, Handle)> = None;
            crate::blade_natives::visit_sweep_contacts(
                comp.instance.cast(),
                &ends,
                |obs| {
                    if obs.hit.depth <= 0.0 {
                        return;
                    }
                    let t = f64::from(obs.hit.time).clamp(0.0, 1.0);
                    let u = f64::from(obs.hit.fraction).clamp(0.0, 1.0);
                    let score = t - f64::from(obs.hit.depth) * 0.05;
                    if local_best.as_ref().is_none_or(|b| score < b.0) {
                        let p0 = add(prev_a, mul(sub(cur_a, prev_a), t));
                        let p1 = add(prev_b, mul(sub(cur_b, prev_b), t));
                        let hp = add(p0, mul(sub(p1, p0), u));
                        let cen = [f64::from(obs.center[0]), f64::from(obs.center[1]), f64::from(obs.center[2])];
                        let hn = norm(sub(hp, cen));
                        let ud = obs.item.user_data_handle();
                        local_best = Some((score, hp, hn, ud));
                    }
                },
                None,
                None,
            );
            if let Some((score, hp, hn, ud)) = local_best {
                hit_here = true;
                let (part, is_leg) = classify_hit_zone(&ud, hp, &npc);
                let dist_key = dist(prev_a, hp) + score.max(0.0) * 0.01;
                if best.as_ref().is_none_or(|b| dist_key < b.0) {
                    best = Some((dist_key, npc.clone(), id, hp, hn, part, is_leg));
                }
            }
        }
        // Fallback cylinder sweep (legs 0.10..0.90, upper body 0.90..1.72, radius 0.24 + pad) if HitRepresentation had no shapes loaded yet.
        if !hit_here {
            let r = 0.24 + f64::from(pad);
            let mut best_u = f64::MAX;
            let mut best_hp = [0.0; 3];
            for step in 0..=4 {
                let s = f64::from(step) * 0.25;
                let p0 = add(prev_a, mul(sub(cur_a, prev_a), s));
                let p1 = add(prev_b, mul(sub(cur_b, prev_b), s));
                for seg_step in 0..=3 {
                    let u = f64::from(seg_step) / 3.0;
                    let q = add(p0, mul(sub(p1, p0), u));
                    if q[2] >= np[2] + 0.05 && q[2] <= np[2] + 1.75 {
                        let dxy = ((q[0] - np[0]).powi(2) + (q[1] - np[1]).powi(2)).sqrt();
                        if dxy <= r && s < best_u {
                            best_u = s;
                            best_hp = q;
                        }
                    }
                }
            }
            if best_u < f64::MAX {
                let n = norm([best_hp[0] - np[0], best_hp[1] - np[1], 0.0]);
                let (part, is_leg) = classify_hit_zone(&Handle::null(), best_hp, &npc);
                let dist_key = dist(prev_a, best_hp);
                if best.as_ref().is_none_or(|b| dist_key < b.0) {
                    best = Some((dist_key, npc.clone(), id, best_hp, n, part, is_leg));
                }
            }
        }
    }
    best.map(|(_, npc, id, hp, hn, part, is_leg)| (npc, id, hp, hn, part, is_leg))
}

/// Dispatch a native QuickMelee `Attack_GameEffect` (dealing game QuickMelee damage, blood/impact FX, and melee stim)
/// plus guaranteed directional `ForcedHitReactionEvent` Stagger when `stun` is true (always for Item #13 firearm bash,
/// and for Item #14 thrown firearms hitting upper-body/head — NEVER for leg hits!).
pub(super) fn firearm_impact_attack(
    pl: &Handle,
    weapon: &Handle,
    npc: &Handle,
    hit_pos: V3,
    travel_dir: V3,
    body_part: i32,
    stun: bool,
    is_throw: bool,
    hit_hands: i32,
) -> bool {
    if pl.is_null() || npc.is_null() || r::b(npc, "IsDead", &[]) {
        return false;
    }
    let rec = quick_melee_record(weapon);
    if rec.is_null() {
        return false;
    }
    let dir = {
        let n = norm(travel_dir);
        if len(n) > 0.5 {
            n
        } else {
            super::belt::m::<[f32; 4]>(pl, "GetWorldForward", &[]).map(f3).unwrap_or([0.0, 1.0, 0.0])
        }
    };
    let attack_weapon = if !weapon.is_null() && r::is_a(weapon, "WeaponObject") {
        weapon.clone()
    } else {
        held_item(pl)
    };
    let Some(ctx) = r::new_struct("AttackInitContext") else { return false };
    let cv = r::val(&ctx);
    r::set_h(&cv, "record", &rec);
    r::set_h(&cv, "instigator", pl);
    r::set_h(&cv, "source", pl);
    if !attack_weapon.is_null() {
        r::set_h(&cv, "weapon", &attack_weapon);
    }
    let att = r::so("IAttack", "Create", &[A::P(r::ptr(&ctx))]);
    if !r::is_a(&att, "Attack_GameEffect") {
        return false;
    }
    let effect = rt::obj(&att, "PrepareAttack", &[A::H(pl)]);
    if effect.is_null() {
        return false;
    }
    let start = sub(hit_pos, mul(dir, 0.30));
    let range = 0.65;
    if let (Some(data), Some(defs)) = (rt::call(&effect, "GetSharedData", &[]), effect_defs()) {
        let rtti = red4ext_abi::rtti::RttiSystem::get();
        let attack_type = rtti
            .and_then(|rt| rt.get_type(CName::hashed("handle:gameAttack_GameEffect")))
            .or_else(|| rtti.and_then(|rt| rt.get_type(CName::hashed("handle:IAttack"))));
        if let Some(ty) = attack_type {
            if let Some(mut h) = Owned::of_type(ty) {
                // SAFETY: handle value of its own type, assigned from `att`.
                unsafe { ty.assign(h.as_mut_ptr().cast(), (&att as *const Handle).cast()) };
                if let Some(var) = super::menu_rt::variant_of(&h) {
                    set_effect(&data, &defs, "attack", "SetVariant", A::P(var.as_ptr().cast()));
                }
            }
        }
        let bx = v4([0.36, 0.36, 0.36], 0.0);
        let pos = v4(start, 1.0);
        let fwd = v4(dir, 0.0);
        set_effect(&data, &defs, "box", "SetVector", A::P(bx.as_ptr().cast()));
        set_effect(&data, &defs, "duration", "SetFloat", A::N(0.06));
        set_effect(&data, &defs, "position", "SetVector", A::P(pos.as_ptr().cast()));
        if let Some(q) = rt::static_call("Quaternion", "BuildFromDirectionVector", &[A::P(fwd.as_ptr().cast())]) {
            set_effect(&data, &defs, "rotation", "SetQuat", A::P(q.as_ptr().cast()));
        }
        set_effect(&data, &defs, "forward", "SetVector", A::P(fwd.as_ptr().cast()));
        set_effect(&data, &defs, "range", "SetFloat", A::N(range));
        set_effect(&data, &defs, "meleeCleave", "SetBool", A::B(false));
        if !attack_weapon.is_null() {
            let fx = rt::call(&attack_weapon, "GetFxPackageQuickMelee", &[])
                .or_else(|| rt::call(&attack_weapon, "GetFxPackage", &[]));
            if let Some(var) = fx.as_ref().and_then(super::menu_rt::variant_of) {
                set_effect(&data, &defs, "fxPackage", "SetVariant", A::P(var.as_ptr().cast()));
            }
        }
        set_effect(&data, &defs, "playerOwnedWeapon", "SetBool", A::B(true));
    }
    let started = r::b(&att, "StartAttack", &[]);
    // Native melee combat audio & haptics.
    let sound_ev = if is_throw { "w_feedback_hit_npc" } else { "Quickmelee_guns" };
    let sound_on = if !is_throw && !attack_weapon.is_null() { &attack_weapon } else { npc };
    rt::static_call("GameObject", "PlaySound", &[A::H(sound_on), n(sound_ev)]);
    if hit_hands != 0 {
        native::<()>("VRHapticEvent", &[Value::Int32(14), Value::Int32(hit_hands)]);
    }
    // Guaranteed directional stagger/stun for firearm bash (always) & upper-body/head thrown gun hits (NEVER on legs!).
    if stun {
        let npc_fwd = super::belt::m::<[f32; 4]>(npc, "GetWorldForward", &[]).map(f3).unwrap_or([0.0, 1.0, 0.0]);
        let hit_dir = hit_direction_int(dir, npc_fwd);
        let hit_source = if is_throw { 0 /* EAIHitSource.Ranged: uses travel vector */ } else { 3 /* EAIHitSource.QuickMelee */ };
        queue_forced_reaction(npc, 3 /* animHitReactionType.Stagger */, 2 /* Heavy */, hit_source, body_part, hit_dir);
    }
    started
}

#[cfg(test)]
mod firearm_impact_tests {
    use super::*;

    #[test]
    fn hit_direction_maps_front_back_left_right_cleanly() {
        let npc_fwd = [0.0, 1.0, 0.0]; // facing +Y (right is +X)
        assert_eq!(hit_direction_int([0.0, -1.0, 0.0], npc_fwd), 4, "into face = Front");
        assert_eq!(hit_direction_int([0.0, 1.0, 0.0], npc_fwd), 2, "into back = Back");
        assert_eq!(hit_direction_int([1.0, 0.0, 0.0], npc_fwd), 1, "moving +X = hit from NPC Left");
        assert_eq!(hit_direction_int([-1.0, 0.0, 0.0], npc_fwd), 3, "moving -X = hit from NPC Right");
    }

    #[test]
    fn confirmed_hit_ticket_survives_for_reaction_hook_and_allows_address_reuse() {
        let mut c = Combat::default();
        let hit_ptr: usize = 0x1234_5678;
        c.enhanced.push(Enhanced {
            side: 1,
            attack: Handle::null(),
            weapon: [1, 2],
            target: 99,
            created: 10.0,
            created_sim: 10.0,
            speed: 3.4,
            swing_dir: [0.0, 1.0, 0.0],
            finisher_armed: false,
            finisher_eligible: false,
            in_execution: false,
            two_handed: false,
            claimed: true,
            confirmed: false,
            combo: 1,
            multiplier: 1.0,
            native_damage: 25.0,
            serial: 1,
        });
        c.hit_ticket.insert(hit_ptr, (1, 10.0));
        // Before confirm: pending in send_damage and blocks duplicate apply_enhanced.
        assert!(c.hit_ticket.get(&hit_ptr).is_some_and(|&(s, _)| c.enhanced.iter().any(|t| t.serial == s && !t.confirmed)));
        // Confirm (SendDamageEvents): marks confirmed WITHOUT deleting hit_ticket.
        c.enhanced[0].confirmed = true;
        c.hit_ticket.insert(hit_ptr, (1, 10.02));
        // Downstream HitReactionComponent::GetReactionType still finds the confirmed ticket & speed!
        let found = c.hit_ticket.get(&hit_ptr).and_then(|&(s, _)| c.enhanced.iter().find(|t| t.serial == s));
        assert!(found.is_some_and(|t| t.confirmed && (t.speed - 3.4).abs() < 1e-6));
        // Second confirm on same hit_ptr is blocked because ticket is already confirmed.
        assert!(!c.hit_ticket.get(&hit_ptr).is_some_and(|&(s, _)| c.enhanced.iter().any(|t| t.serial == s && !t.confirmed)));
        // Registering another attack 0.1 s later must NOT purge the confirmed ticket yet.
        let now = 10.12;
        let sim = 10.12;
        c.enhanced.retain(|t| {
            if t.confirmed {
                now >= t.created && now - t.created <= 2.0
            } else {
                now >= t.created && now - t.created <= 10.0 && sim >= t.created_sim && sim - t.created_sim <= 0.50
            }
        });
        assert_eq!(c.enhanced.len(), 1, "confirmed ticket must survive brief window for queued HitReactionRequest");
        // If engine later reuses `hit_ptr` for a new hit, `already_pending` is false so it can be claimed cleanly.
        let already_pending = c.hit_ticket.get(&hit_ptr).is_some_and(|&(s, _)| c.enhanced.iter().any(|t| t.serial == s && !t.confirmed));
        assert!(!already_pending);
    }
}
