//! mods/redscript/CyberpunkVRPort_Melee/vrport_physical_throw.reds: a throwable melee weapon let go of in a throwing
//! motion is thrown -- from where it is, along the hand's throw (aim-assisted: the enemy the head looks at within 20
//! degrees from the eye, else the one within 15 degrees of the throw or the stroke, in sight, 1..30 m), at the hand's
//! speed (4..45 m/s) on a near-straight line (gravity -1.5), curved onto the assisted target. The melee machine's throw
//! state takes the request (its targeting state left, no aim-assist record for it), spawns the projectile through the
//! game's ProjectileLaunchHelper from the request's origin and direction, the weapon hidden until the throw's reload
//! ends; the projectile claims the request as it is set up and launches by it. The request, the weapon's and the
//! projectile's references to it are maps here (the scripts' fields).
use super::lobby_rtti::{self as rt, Val, A};
use super::melee::{add, dist, dot, len, n, norm, real_time, sub, v4, world_pos, V3};
use super::menu_rt as r;
use crate::script_call::Value;
use crate::script_hooks::{Call, HookFn, Kind};
use red4ext_abi::cname::CName;
use red4ext_abi::handle::{Handle, WeakHandle};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

#[derive(Clone)]
struct Throw {
    id: u64,
    weapon: usize,
    origin: V3,
    direction: V3,
    stroke: V3,
    gaze: V3,
    eye: V3,
    speed: f64,
    gravity: f64,
    stamp: f64,
    launched: bool,
    claimed: bool,
    target: Option<WeakHandle>,
}
#[derive(Default)]
struct Throws {
    owner: usize,
    serial: u64,
    request: Option<Throw>,
    /// The weapon's request (by the weapon object) and the projectile's (by the projectile object).
    by_weapon: HashMap<usize, Throw>,
    by_projectile: HashMap<usize, Throw>,
    hidden: HashSet<usize>,
    shots: i32,
    hits: i32,
    /// MEL-20 (r80): what became of the last throw let go of, and how many were told
    trail: Option<Trail>,
    trails_told: u32,
    /// MEL-22 (r82): the throws that never launched, told (all of them, up to FAILS_TOLD a session)
    fails_told: u32,
    /// MEL-26 (r84): the knives in flight, followed from their launch (at most FLIGHTS at once)
    flights: Vec<Flight>,
}
struct Flight {
    id: u64,
    projectile: WeakHandle,
    addr: usize,
    at: f64,
    start: V3,
    last: V3,
    far: f64,
    speed: f64,
    path: String,
    hits: u32,
    first_hit: Option<(f64, f64, String)>,
    still_since: Option<f64>,
    end: Option<(f64, f64, &'static str)>,
    /// MEL-26: when the game first asked to take the knife back (TryToReleaseProjectile) while it was held, and whether
    /// it was given back since
    release_asked: Option<f64>,
    released: bool,
}
const FLIGHTS: usize = 6;
/// MEL-26 (r84): A THROWN KNIFE IS NOT TAKEN BACK IN FLIGHT. r82's play threw the knife again 0.3 to 1 s after a throw
/// (16:34:14 to 16:34:15, five throws): the knife comes back to the hand at once on this PC (the throw's reload ends at
/// once with "better throwing weapons"), and the game takes a thrown knife's projectile back as its knife comes back --
/// so the knife left the hand and was gone a moment later. The game's take-back (MeleeProjectile.TryToReleaseProjectile)
/// of a physical throw's knife is now held until it has hit something (and RELEASE_AFTER_HIT passed) or HOLD_SECS
/// passed, then given; the knife in the hand comes back as before.
const HOLD_SECS: f64 = 1.5;
const RELEASE_AFTER_HIT: f64 = 0.25;
static HELD_SAID: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
const FLIGHT_SECS: f64 = 2.0;
const FLIGHTS_TOLD: u32 = 16;
const SHORT_SECS: f64 = 0.40;
const SHORT_M: f64 = 4.0;
static FLIGHTS_SAID: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
static SHORT_SAID: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
#[derive(Clone, Default)]
struct Trail {
    id: u64,
    stamp: f64,
    states: Vec<i32>,
    exit_asked: u32,
    enter: Vec<String>,
    enter_asked: u32,
    entered: bool,
    spawned: bool,
    late: Vec<&'static str>,
}
const TRAILS_TOLD: u32 = 12;
const FAILS_TOLD: u32 = 60;
static FAILS: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
// SAFETY: the weak handles are used on the game's main thread only.
unsafe impl Send for Throws {}
static THROWS: Mutex<Option<Throws>> = Mutex::new(None);
fn with<T>(f: impl FnOnce(&mut Throws) -> T) -> T {
    let mut g = THROWS.lock().unwrap_or_else(|p| p.into_inner());
    let owner = super::belt::player().instance as usize;
    if g.as_ref().is_none_or(|t| t.owner != owner) {
        *g = Some(Throws { owner, ..Throws::default() });
    }
    f(g.as_mut().expect("the throws"))
}
fn enabled() -> bool {
    super::belt::native::<bool>("VRMeleeThrowEnabled", &[]) == Some(true)
}
fn throwable(weapon: &Handle) -> bool {
    !weapon.is_null() && r::b(weapon, "WeaponHasTag", &[n("Throwable")])
}
fn psm_int(pl: &Handle, field: &str) -> Option<f64> {
    let defs = super::boards::defs().ok()?;
    let def = super::boards::definition(&defs, "PlayerStateMachine").ok()?;
    let board = super::boards::local_board(super::melee::entity_id(pl), def).ok()?;
    let id = super::boards::field(def, field).ok()?;
    rt::num(&board, "GetInt", &[A::P(id)])
}

/// PlayerPuppet.VRMeleeThrowReady: a throwable weapon in the held hand's slot the machine can throw, in its throw-aim
/// state (MeleeWeapon 9).
pub(super) fn ready(pl: &Handle, weapon: &Handle) -> bool {
    if !enabled() || !throwable(weapon) || r::b(pl, "IsDead", &[]) || super::melee::holster_intent(pl) {
        return false;
    }
    let ts = super::belt::transactions();
    let held = rt::obj(&ts, "GetItemInSlot", &[A::H(pl), A::Name(super::left_handed::held_slot(pl))]);
    if held.instance != weapon.instance || !rt::static_call("MeleeTransition", "CanThrowWeaponObject", &[A::H(pl), A::H(weapon)]).is_some_and(|o| Val::of(&o).bool()) {
        return false;
    }
    psm_int(pl, "MeleeWeapon") == Some(9.0)
}
/// MEL-22 (r82): why the throw is not ready with `weapon` in hand -- None when it is, or when the weapon is not a
/// throwable one (nothing to tell).
pub(super) fn not_ready_why(pl: &Handle, weapon: &Handle) -> Option<String> {
    if pl.is_null() || !throwable(weapon) {
        return None;
    }
    if !enabled() {
        return Some("the physical throw is off (the controls' binding, or the head-aimed mode)".into());
    }
    if r::b(pl, "IsDead", &[]) {
        return Some("the player is dead".into());
    }
    if super::melee::holster_intent(pl) {
        return Some("a holster was asked less than a second ago".into());
    }
    let ts = super::belt::transactions();
    let slot = super::left_handed::held_slot(pl);
    let held = rt::obj(&ts, "GetItemInSlot", &[A::H(pl), A::Name(slot)]);
    if held.instance != weapon.instance {
        return Some(format!(
            "the knife is not the item in the {} hand's slot ({})",
            if slot == red4ext_abi::tweakdbid::from_name("AttachmentSlots.WeaponLeft") { "left" } else { "right" },
            if held.is_null() { "it is empty" } else { "another item is there" }
        ));
    }
    if !rt::static_call("MeleeTransition", "CanThrowWeaponObject", &[A::H(pl), A::H(weapon)]).is_some_and(|o| Val::of(&o).bool()) {
        return Some("the game says this weapon cannot be thrown now (MeleeTransition.CanThrowWeaponObject)".into());
    }
    if recovering(weapon) {
        return Some("the last throw's knife is still coming back".into());
    }
    match psm_int(pl, "MeleeWeapon") {
        Some(v) if v == 9.0 => None,
        Some(v) => Some(format!("the game's melee state is {v} (9 is the throw's aim, from holding the other hand's trigger)")),
        None => Some("the game's melee state could not be read (PlayerStateMachine.MeleeWeapon)".into()),
    }
}
/// MEL-22 (r82): the player was replaced (a load, a death's reload): the throws start over.
pub(super) fn player_changed() {
    *THROWS.lock().unwrap_or_else(|p| p.into_inner()) = None;
}
pub(super) fn pending(weapon: &Handle) -> bool {
    let (w, now) = (weapon.instance as usize, real_time());
    with(|t| t.request.as_ref().is_some_and(|q| !q.launched && q.weapon == w && now - q.stamp < 0.30))
}
/// MEL-20 (r80): the weapon (its object) of a throw let go of and not launched within its 0.30 s, if any.
fn pending_any() -> Option<usize> {
    let now = real_time();
    with(|t| t.request.as_ref().filter(|q| !q.launched && now - q.stamp < 0.30).map(|q| q.weapon))
}
pub(super) fn cancel() {
    with(|t| {
        if t.request.as_ref().is_some_and(|q| !q.launched) {
            t.request = None;
        }
    });
}
pub(super) fn recovering(weapon: &Handle) -> bool {
    !weapon.is_null() && with(|t| t.hidden.contains(&(weapon.instance as usize)))
}
/// VRMeleeThrowAssist: the enemy the head looks at, else the one nearest the throw, in sight.
fn assist(pl: &Handle, q: &mut Throw) {
    let (mut best, mut best_look) = (0.965926, 0.939693);
    let (mut best_dir, mut look_dir) = ([0.0; 3], [0.0; 3]);
    let (mut best_target, mut look_target): (Option<Handle>, Option<Handle>) = (None, None);
    let queries = super::game_system("GetSpatialQueriesSystem");
    let Some(mut qs) = r::new_struct("TargetSearchQuery") else { return };
    let qv = r::val(&qs);
    r::set(&qv, "testedSet", r::ev("TargetingSet", "Complete"));
    r::set(&qv, "maxDistance", 30.0);
    r::set(&qv, "filterObjectByDistance", 1.0);
    r::set(&qv, "ignoreInstigator", 1.0);
    if let (Some(filter), Some(sf)) = (rt::global_call("TSF_NPC", &[]), qv.f("searchFilter")) {
        // SAFETY: the filter field and the global's result of the same type.
        unsafe { sf.ty.assign(sf.ptr, filter.as_ptr().cast()) };
    }
    let targeting = super::game_system("GetTargetingSystem");
    let Some((_, outs)) = rt::call_outs(&targeting, "GetTargetParts", &[A::H(pl), A::P(qs.as_mut_ptr().cast_const().cast())], 1) else { return };
    let Some(parts) = outs.first() else { return };
    for part in r::items(&Val::of(parts)) {
        let comp = rt::static_call("TS_TargetPartInfo", "GetComponent", &[A::P(part.ptr.cast_const())]).map(|o| Val::of(&o).handle()).unwrap_or_else(Handle::null);
        let target = r::o(&comp, "GetEntity", &[]);
        if comp.is_null() || !r::is_a(&target, "ScriptedPuppet") || !r::b(&target, "IsActive", &[]) || r::b(&target, "IsDead", &[]) || r::b(&target, "IsCrowd", &[]) {
            continue;
        }
        if rt::static_call("GameObject", "IsFriendlyTowardsPlayer", &[A::H(&target)]).is_some_and(|o| Val::of(&o).bool()) {
            continue;
        }
        let Some(point) = rt::static_call("ProjectileTargetingHelper", "GetTargetingComponentsWorldPosition", &[A::H(&comp)]).map(|o| {
            // SAFETY: a Vector4 result.
            super::melee::f3(unsafe { *(o.as_ptr() as *const [f32; 4]) })
        }) else {
            continue;
        };
        let delta = sub(point, q.origin);
        if len(delta) < 1.0 || len(delta) > 30.0 {
            continue;
        }
        let dir = norm(delta);
        let score = dot(q.direction, dir).max(dot(q.stroke, dir));
        let look = dot(q.gaze, norm(sub(point, q.eye)));
        if look > best_look || (look_target.is_none() && score > best) {
            // in sight: nothing blocks the way, or what blocks it is at the target
            let blocked = match super::view::raycast(queries.instance, "SyncRaycastByQueryPreset", q.origin, point, "Sight Blocker", &[Value::Bool(true), Value::Bool(false)]) {
                Ok(Some(hit)) => dist(hit, point) >= 0.35,
                _ => false,
            };
            if !blocked {
                if look > best_look {
                    (best_look, look_dir, look_target) = (look, dir, Some(comp.clone()));
                }
                if score > best {
                    (best, best_dir, best_target) = (score, dir, Some(comp.clone()));
                }
            }
        }
    }
    if let Some(t) = look_target {
        q.direction = look_dir;
        q.target = Some(WeakHandle::from_handle(&t));
    } else if let Some(t) = best_target {
        q.direction = best_dir;
        q.target = Some(WeakHandle::from_handle(&t));
    }
}
/// PlayerPuppet.VRMeleeThrowRelease: the throw asked for (true when accepted).
pub(super) fn release(pl: &Handle, weapon: &Handle, direction: V3, speed: f64, hand_speed: f64, stroke: V3, gaze: V3, eye_offset: V3) -> bool {
    if !ready(pl, weapon) || pending(weapon) || len(direction) < 0.50 {
        return false;
    }
    let origin = world_pos(weapon).unwrap_or([0.0; 3]);
    let dir = norm(direction);
    let mut q = Throw {
        id: 0,
        weapon: weapon.instance as usize,
        origin,
        direction: dir,
        stroke: if len(stroke) > 0.50 { norm(stroke) } else { dir },
        gaze: if len(gaze) > 0.50 { norm(gaze) } else { dir },
        eye: add(origin, eye_offset),
        speed: speed.clamp(4.0, 45.0),
        gravity: -1.50,
        stamp: real_time(),
        launched: false,
        claimed: false,
        target: None,
    };
    if hand_speed >= 1.0 {
        assist(pl, &mut q);
    }
    with(|t| {
        t.serial += 1;
        q.id = t.serial;
        // MEL-20 (r80): this throw followed to its launch
        t.trail = Some(Trail { id: q.id, stamp: q.stamp, ..Trail::default() });
        t.request = Some(q);
    });
    true
}
/// MEL-20 (r80): the trail's note, while the throw it follows is not told yet.
fn note(f: impl FnOnce(&mut Trail)) {
    with(|t| {
        if let Some(tr) = t.trail.as_mut() {
            f(tr);
        }
    });
}
/// MEL-20 (r80): weapon_combat's throw_update, every frame: the machine's MeleeWeapon state noted while the throw let go
/// of is followed, and the throw told once it launched or its 0.30 s passed (the first 12).
pub(super) fn watch(pl: &Handle) {
    // MEL-26 (r84): the knives in flight followed
    follow();
    let now = real_time();
    let Some((id, launched, stamp)) = with(|t| {
        let tr = t.trail.as_ref()?;
        let launched = t.request.as_ref().is_some_and(|q| q.id == tr.id && q.launched) || tr.spawned;
        Some((tr.id, launched, tr.stamp))
    }) else {
        return;
    };
    let state = if pl.is_null() { None } else { psm_int(pl, "MeleeWeapon") };
    if let Some(v) = state {
        note(|tr| {
            if tr.states.last() != Some(&(v as i32)) && tr.states.len() < 12 {
                tr.states.push(v as i32);
            }
        });
    }
    let over = now - stamp >= 0.30 || now < stamp;
    if !launched && !over {
        return;
    }
    let Some((tr, tell)) = with(|t| {
        let tr = t.trail.take().filter(|tr| tr.id == id)?;
        t.trails_told += 1;
        // MEL-22 (r82): a launch told for the first 12 throws of a player, a throw that never launched always
        let fail = !launched && FAILS.fetch_add(1, core::sync::atomic::Ordering::Relaxed) < FAILS_TOLD;
        if !launched {
            t.fails_told += 1;
        }
        Some((tr, (launched && t.trails_told <= TRAILS_TOLD) || fail))
    }) else {
        return;
    };
    if !tell {
        return;
    }
    // LOG-02 (r101): a launched throw's line only with the launcher's DEBUG; one never launched always
    if launched && !cvr_host::log::verbose() {
        return;
    }
    let states = if tr.states.is_empty() { "none read".to_string() } else { tr.states.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" > ") };
    let enter = if tr.enter.is_empty() { "never asked".to_string() } else { format!("{} (asked {} time(s))", tr.enter.join(", then "), tr.enter_asked) };
    let late = if tr.late.is_empty() { String::new() } else { format!("; after its time: {}", tr.late.join(", ")) };
    if launched {
        cvr_host::log!(
            "[melee-throw] throw {id} launched {:.0} ms after it was let go: MeleeWeapon {states}; the aim asked to end {} time(s); the throw's enter condition {enter}; the throw state entered {} (MEL-20)\n",
            1000.0 * (now - stamp).max(0.0),
            tr.exit_asked,
            tr.entered
        );
    } else {
        cvr_host::log!(
            "[melee-throw] throw {id} was let go of and never launched in 0.30 s: MeleeWeapon {states} (9 the throw aim); the aim asked to end {} time(s); the throw's enter condition {enter}; the throw state entered {}; the projectile spawned {}{late} (MEL-20)\n",
            tr.exit_asked,
            tr.entered,
            tr.spawned
        );
    }
}

/// MEL-26 (r84): every frame, each knife in flight: still there (its object alive), how far out, and whether it stopped;
/// told once it is gone, has lain still for 0.25 s, or FLIGHT_SECS passed.
fn follow() {
    let live: Vec<(usize, WeakHandle)> = with(|t| t.flights.iter().filter(|f| f.end.is_none()).map(|f| (f.addr, f.projectile.clone())).collect());
    if live.is_empty() {
        return;
    }
    let now = real_time();
    let mut seen: Vec<(usize, Option<V3>)> = Vec::with_capacity(live.len());
    for (addr, weak) in &live {
        let h = weak.lock();
        seen.push((*addr, if h.is_null() { None } else { Some(world_pos(&h).unwrap_or([f64::NAN; 3])) }));
    }
    let done: Vec<Flight> = with(|t| {
        for (addr, pos) in &seen {
            let Some(f) = t.flights.iter_mut().find(|f| f.addr == *addr && f.end.is_none()) else { continue };
            let age = (now - f.at).max(0.0);
            match pos {
                None => f.end = Some((age, f.far, "gone (its object freed)")),
                // MEL-28 (r85): at the world's origin the projectile is not placed: not yet (its first frames), or no
                // more (put away after it was taken back) -- not a place it flew to
                Some(p) if len(*p) < 0.01 => {
                    if f.far > 0.0 {
                        f.end = Some((age, f.far, "put away (its projectile at the world's origin)"));
                    }
                }
                Some(p) if p.iter().all(|v| v.is_finite()) => {
                    let out = dist(*p, f.start);
                    f.far = f.far.max(out);
                    if dist(*p, f.last) < 0.01 {
                        let since = *f.still_since.get_or_insert(now);
                        if now - since >= 0.25 {
                            f.end = Some(((since - f.at).max(0.0), out, "stopped there"));
                        }
                    } else {
                        f.still_since = None;
                    }
                    f.last = *p;
                }
                Some(_) => {}
            }
            if f.end.is_none() && (age >= FLIGHT_SECS || now < f.at) {
                f.end = Some((age, dist(f.last, f.start), "still flying"));
            }
        }
        let (ended, going): (Vec<Flight>, Vec<Flight>) = t.flights.drain(..).partition(|f| f.end.is_some());
        t.flights = going;
        ended
    });
    // a take-back held (MEL-26) given now: the knife hit something a moment ago, its time is up, or it ended
    let give: Vec<WeakHandle> = with(|t| {
        let mut give = Vec::new();
        for f in t.flights.iter_mut() {
            if f.release_asked.is_some() && !f.released && !holds(f, now) {
                f.released = true;
                give.push(f.projectile.clone());
            }
        }
        give
    });
    let give: Vec<WeakHandle> = give.into_iter().chain(done.iter().filter(|f| f.release_asked.is_some() && !f.released).map(|f| f.projectile.clone())).collect();
    for w in give {
        let h = w.lock();
        if !h.is_null() {
            rt::call(&h, "TryToReleaseProjectile", &[]);
        }
    }
    for f in &done {
        tell_flight(f);
    }
}
/// MEL-26 (r84): the game's take-back of this knife is held now: in flight, not given back yet, and it has hit nothing
/// (or hit something less than RELEASE_AFTER_HIT ago), under HOLD_SECS from its launch.
fn holds(f: &Flight, now: f64) -> bool {
    if f.released || f.end.is_some() || now < f.at || now - f.at >= HOLD_SECS {
        return false;
    }
    match &f.first_hit {
        Some((ms, _, _)) => now - (f.at + ms / 1000.0) < RELEASE_AFTER_HIT,
        None => true,
    }
}
/// MeleeProjectile.TryToReleaseProjectile: a physical throw's knife in flight is not taken back yet (MEL-26).
fn hold_release(call: &mut Call) {
    let me = call.this().instance as usize;
    let now = real_time();
    let held = with(|t| {
        let f = t.flights.iter_mut().find(|f| f.addr == me)?;
        if !holds(f, now) {
            return None;
        }
        let first = f.release_asked.is_none();
        if first {
            f.release_asked = Some(now);
        }
        Some((first, f.id, 1000.0 * (now - f.at).max(0.0)))
    });
    let Some((first, id, ms)) = held else { return };
    if first && HELD_SAID.fetch_add(1, core::sync::atomic::Ordering::Relaxed) < 12 {
        cvr_host::vlog!(
            "[melee-throw] the game asked for throw {id}'s knife back {ms:.0} ms after its launch, in flight: it flies on until it hits something or {HOLD_SECS:.1} s pass (MEL-26)\n"
        );
    }
    let is_bool = call.result().is_some_and(|(_, ty)| ty.name().text() == "Bool");
    if is_bool {
        call.set_result_bool(false);
    } else {
        call.skip();
    }
}
fn tell_flight(f: &Flight) {
    use core::sync::atomic::Ordering::Relaxed;
    let Some((secs, out, how)) = f.end else { return };
    let short = how != "still flying" && (secs < SHORT_SECS || f.far < SHORT_M);
    let told = FLIGHTS_SAID.fetch_add(1, Relaxed) < FLIGHTS_TOLD;
    let short_told = short && SHORT_SAID.fetch_add(1, Relaxed) < FAILS_TOLD;
    if !(told || short_told) {
        return;
    }
    // LOG-02 (r101): a flight's line only with the launcher's DEBUG; one that ended short always
    if !short && !cvr_host::log::verbose() {
        return;
    }
    let hit = match &f.first_hit {
        Some((ms, d, what)) => format!("its first hit {ms:.0} ms after the launch, {d:.1} m from where it was let go, on {what} ({} hit event(s))", f.hits),
        None => "no hit".to_string(),
    };
    let hit = match f.release_asked {
        Some(at) => format!("{hit}; the game asked for it back {:.0} ms after the launch (held)", 1000.0 * (at - f.at).max(0.0)),
        None => hit,
    };
    cvr_host::log!(
        "[melee-throw] throw {}'s knife: launched {} at {:.1} m/s; {hit}; {how} {:.0} ms after the launch, {out:.1} m out, {:.1} m at the most{} (MEL-26)\n",
        f.id,
        f.path,
        f.speed,
        1000.0 * secs,
        f.far,
        if short { ": ENDED SHORT" } else { "" }
    );
}
/// MEL-26 (r84): what a projectile hit event's first hit is (its hit object's class; a person alive or dead; V).
fn hit_what(ev: &Handle) -> (String, u32) {
    let Some(list) = rt::field(ev, "hitInstances") else { return ("an unread hit".into(), 1) };
    let n = list.len() as u32;
    let Some(first) = list.at(0) else { return ("nothing listed".into(), 0) };
    let obj = first.f("hitObject").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if obj.is_null() {
        return ("no object (the world's geometry, or an object not an entity)".into(), n);
    }
    let class = first.f("hitObject").map(|v| v.class_name()).unwrap_or_default();
    let what = if r::is_a(&obj, "PlayerPuppet") {
        "V".to_string()
    } else if r::is_a(&obj, "ScriptedPuppet") {
        format!("{class} ({})", if r::b(&obj, "IsDead", &[]) { "dead" } else { "alive" })
    } else {
        class
    };
    (what, n)
}

// ---------------------------------------------------------------- the machine
fn owner(si: &Handle) -> Handle {
    rt::field(si, "executionOwner").map(|v| v.handle()).unwrap_or_else(Handle::null)
}
fn machine_weapon(si: &Handle) -> Handle {
    rt::static_obj("MeleeTransition", "GetWeaponObject", &[A::H(si)])
}
fn throw_enter(call: &mut Call) {
    let si = call.arg_handle(1);
    let (pl, weapon) = (owner(&si), machine_weapon(&si));
    if r::is_a(&pl, "PlayerPuppet") && enabled() && throwable(&weapon) {
        let ok = pending(&weapon)
            && r::b(&call.this(), "HasAttackRecord", &[A::H(&si)])
            && rt::static_call("MeleeTransition", "CanThrowWeaponObject", &[A::H(&pl), A::H(&weapon)]).is_some_and(|o| Val::of(&o).bool());
        // MEL-20 (r80): while a throw is followed, the answer and its parts noted (each change)
        if with(|t| t.trail.is_some()) {
            let mine = pending_any().is_some_and(|w| w == weapon.instance as usize);
            let record = r::b(&call.this(), "HasAttackRecord", &[A::H(&si)]);
            let can = rt::static_call("MeleeTransition", "CanThrowWeaponObject", &[A::H(&pl), A::H(&weapon)]).is_some_and(|o| Val::of(&o).bool());
            let part = format!(
                "{} (pending {}, this weapon {mine}, attack record {record}, can throw {can})",
                if ok { "true" } else { "false" },
                pending(&weapon)
            );
            note(|tr| {
                tr.enter_asked += 1;
                if tr.enter.last() != Some(&part) && tr.enter.len() < 4 {
                    tr.enter.push(part);
                }
            });
        }
        call.set_result_bool(ok);
    }
}
fn targeting_exit(call: &mut Call) {
    let si = call.arg_handle(1);
    if r::is_a(&owner(&si), "PlayerPuppet") && enabled() && pending(&machine_weapon(&si)) {
        note(|tr| tr.exit_asked += 1);
        call.set_result_bool(true);
    }
}
fn no_aim_assist(call: &mut Call) {
    let si = call.arg_handle(0);
    if enabled() && r::is_a(&owner(&si), "PlayerPuppet") && throwable(&machine_weapon(&si)) {
        let null = Handle::null();
        call.set_result_from((&null as *const Handle).cast());
    }
}
/// MeleeThrowAttackEvents.OnEnter: a physical throw spawns the projectile at once and hides the weapon.
fn throw_attack_enter(call: &mut Call) {
    let (sc, si) = (call.arg_handle(0), call.arg_handle(1));
    let (pl, weapon) = (owner(&si), machine_weapon(&si));
    let physical = r::is_a(&pl, "PlayerPuppet") && enabled() && pending(&weapon);
    call.original();
    if !physical {
        // MEL-20 (r80): the throw state entered for a throw followed, its request gone
        if r::is_a(&pl, "PlayerPuppet") && enabled() {
            note(|tr| {
                if tr.late.len() < 4 {
                    tr.late.push("the throw state entered with no pending request");
                }
            });
        }
        return;
    }
    note(|tr| tr.entered = true);
    let this = call.this();
    r::hset(&this, "m_projectileThrown", 1.0);
    rt::call(&this, "SetIsThrowReloading", &[A::H(&sc), A::B(true)]);
    rt::call(&this, "SendAnimFeatureData", &[A::H(&sc), A::H(&si)]);
    rt::call(&this, "SpawnMeleeWeaponProjectile", &[A::H(&si)]);
    rt::call(&this, "ApplyThrowableCooldown", &[A::H(&sc), A::H(&si)]);
    with(|t| t.hidden.insert(weapon.instance as usize));
    rt::call(&weapon, "SetVisible", &[A::B(false)]);
}
fn throw_reload_exit(call: &mut Call) {
    let w = machine_weapon(&call.arg_handle(1));
    with(|t| t.hidden.remove(&(w.instance as usize)));
}
fn queue_launch_event(owner_obj: &Handle, item: &Handle, template: u64, appearance: u64, q: &Throw) -> bool {
    let launch = super::lobby_ink::new("gameprojectileSpawnerLaunchEvent");
    let Some(lp) = rt::field(&launch, "launchParams") else { return false };
    let Some(wp) = r::new_struct("WorldPosition") else { return false };
    // SAFETY: the WorldPosition's three FixedPoint words (17 fractional bits).
    unsafe {
        let bits = r::ptr(&wp) as *mut i32;
        for (k, v) in q.origin.iter().enumerate() {
            *bits.add(k) = (v * 131072.0) as i32;
        }
    }
    let pos = r::so("IPositionProvider", "CreateStaticPositionProvider", &[A::P(r::ptr(&wp))]);
    let d = v4(q.direction, 0.0);
    let Some(rot) = rt::static_call("Quaternion", "BuildFromDirectionVector", &[A::P(d.as_ptr().cast())]) else { return false };
    let ori = r::so("IOrientationProvider", "CreateStaticOrientationProvider", &[A::P(rot.as_ptr().cast())]);
    for (f, h) in [("logicalPositionProvider", &pos), ("visualPositionProvider", &pos), ("logicalOrientationProvider", &ori), ("visualOrientationProvider", &ori)] {
        r::set_h(&lp, f, h);
    }
    for (f, v) in [("templateName", template), ("appearance", appearance)] {
        if let Some(x) = rt::field(&launch, f) {
            // SAFETY: a CName field.
            unsafe { *(x.ptr as *mut u64) = v };
        }
    }
    super::menu_main::set_handle_prop(&launch, "owner", owner_obj);
    if let Some(pp) = rt::field(&launch, "projectileParams") {
        r::set(&pp, "ignoreMountedVehicleCollision", 1.0);
        if let Some(target) = q.target.as_ref().map(WeakHandle::lock).filter(|h| !h.is_null()) {
            r::set_h(&pp, "trackedTargetComponent", &target);
            if let (Some(tp), Some(o)) = (pp.f("targetPosition"), rt::static_call("ProjectileTargetingHelper", "GetTargetingComponentsWorldPosition", &[A::H(&target)])) {
                // SAFETY: a Vector4 field assigned from a Vector4 result.
                unsafe { tp.ty.assign(tp.ptr, o.as_ptr().cast()) };
            }
        }
    }
    let wid = item.instance as usize;
    with(|t| {
        if let Some(r) = t.request.as_mut() {
            r.launched = true;
            let mut copy = r.clone();
            copy.launched = true;
            t.by_weapon.insert(wid, copy);
        }
    });
    rt::call(item, "QueueEvent", &[A::H(&launch)]);
    true
}

/// ProjectileLaunchHelper::SpawnProjectile (a scripted static): a pending physical throw launches from its own origin
/// and direction, tracking its assisted target.
fn spawn_projectile(call: &mut Call) {
    let (owner_obj, item) = (call.arg_handle(0), call.arg_handle(3));
    let (template, appearance) = (call.arg_u64(1), call.arg_u64(2));
    if !r::is_a(&owner_obj, "PlayerPuppet") || !r::is_a(&item, "WeaponObject") || !enabled() || !pending(&item) {
        return;
    }
    let Some(q) = with(|t| t.request.clone()) else { return };
    if queue_launch_event(&owner_obj, &item, template, appearance, &q) {
        call.set_result_bool(true);
    }
}
/// MeleeProjectile.OnProjectileInitialize: the projectile claims its weapon's launched request (within a second).
fn projectile_init(call: &mut Call) {
    let ev = call.arg_handle(0);
    let weapon = rt::field(&ev, "weapon").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let owner_obj = rt::field(&ev, "owner").map(|v| v.handle()).unwrap_or_else(Handle::null);
    call.original();
    let me = call.this().instance as usize;
    let now = real_time();
    let unclaimed = with(|t| {
        t.by_projectile.remove(&me);
        if !owner_obj.is_null() && super::menu_rt::is_a(&owner_obj, "PlayerPuppet") && !weapon.is_null() {
            if let Some(q) = t.by_weapon.remove(&(weapon.instance as usize)) {
                if q.launched && !q.claimed && now - q.stamp < 1.0 {
                    let mut q = q;
                    q.claimed = true;
                    if t.by_projectile.len() > 32 {
                        t.by_projectile.clear();
                    }
                    t.by_projectile.insert(me, q);
                    return None;
                }
                return Some(format!("its throw {} was {}", q.id, if q.claimed { "claimed already" } else { "more than a second old" }));
            }
            // MEL-26 (r84): the player's projectile with no throw of its weapon: said while a throw was let go of lately
            if t.request.as_ref().is_some_and(|q| now - q.stamp < 1.0) {
                return Some("no throw of its weapon waits for it".into());
            }
        }
        None
    });
    if let Some(why) = unclaimed {
        if UNCLAIMED_SAID.fetch_add(1, core::sync::atomic::Ordering::Relaxed) < 12 {
            cvr_host::log!("[melee-throw] a projectile of V's weapon was set up and took no throw ({why}): it flies the game's own launch (MEL-26)\n");
        }
    }
}
static UNCLAIMED_SAID: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
/// VRPhysicalLaunch: the projectile launched by its request -- curved onto the live target, else a parabola.
fn physical_launch(call: &mut Call) {
    let this = call.this();
    let Some(q) = with(|t| t.by_projectile.get(&(this.instance as usize)).cloned()) else { return };
    let ev = call.arg_handle(0);
    let target = q.target.as_ref().map(WeakHandle::lock).unwrap_or_else(Handle::null);
    let puppet = if target.is_null() { Handle::null() } else { r::o(&target, "GetEntity", &[]) };
    rt::call(&this, "GeneralLaunchSetup", &[A::H(&ev)]);
    r::hset(&this, "m_initialLaunchVelocity", q.speed);
    if r::is_a(&puppet, "ScriptedPuppet") && r::b(&puppet, "IsActive", &[]) && !r::b(&puppet, "IsDead", &[]) {
        rt::call(&this, "CurvedLaunchToTarget", &[A::H(&ev), A::H(&puppet), A::H(&target)]);
    } else {
        let name = super::menu_rt::Arg::new("energyLossFactorAfterCollision");
        let loss = rt::num(&this, "GetProjectileTweakDBFloatParameter", &[name.a()]).unwrap_or(0.0);
        rt::call(&this, "ParabolicLaunch", &[A::H(&ev), A::N(q.gravity), A::N(q.speed), A::N(loss)]);
    }
    if r::is_a(&rt::field(&this, "m_user").map(|v| v.handle()).unwrap_or_else(Handle::null), "PlayerPuppet") {
        with(|t| t.shots += 1);
    }
    // MEL-26 (r84): this knife followed in its flight
    let path = if r::is_a(&puppet, "ScriptedPuppet") && r::b(&puppet, "IsActive", &[]) && !r::b(&puppet, "IsDead", &[]) {
        let d = match (world_pos(&puppet), world_pos(&this)) {
            (Some(a), Some(b)) => format!("{:.1} m", dist(a, b)),
            _ => "?".into(),
        };
        format!("curved onto its target ({d} away)")
    } else {
        "on its own line (no live target)".to_string()
    };
    // MEL-28 (r85): the knife followed from where it was let go (the throw's own origin, the knife in the hand): the
    // projectile's place when its spawn is told is not set yet -- r84's play gave every knife 2634 to 2668 m out, its
    // distance from the world's origin, so no knife was ever short by distance
    let start = if q.origin.iter().all(|v| v.is_finite()) && len(q.origin) > 0.01 {
        q.origin
    } else {
        world_pos(&this).filter(|p| p.iter().all(|v| v.is_finite())).unwrap_or(q.origin)
    };
    let flight = Flight {
        id: q.id,
        projectile: WeakHandle::from_handle(&this),
        addr: this.instance as usize,
        at: real_time(),
        start,
        last: start,
        far: 0.0,
        speed: q.speed,
        path,
        hits: 0,
        first_hit: None,
        still_since: None,
        end: None,
        release_asked: None,
        released: false,
    };
    with(|t| {
        if t.flights.len() >= FLIGHTS {
            t.flights.remove(0);
        }
        t.flights.push(flight);
    });
    call.set_result_bool(true);
}
fn projectile_collision(call: &mut Call) {
    let this = call.this();
    let user = rt::field(&this, "m_user").map(|v| v.handle()).unwrap_or_else(Handle::null);
    if !r::is_a(&user, "PlayerPuppet") {
        return;
    }
    let weapon = rt::field(&this, "m_weapon").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let q_dir = with(|t| {
        if let Some(q) = t.by_projectile.get(&(this.instance as usize)) {
            t.hits += 1;
            Some([q.direction[0] as f32, q.direction[1] as f32, q.direction[2] as f32])
        } else {
            None
        }
    });
    // Forward real CP2077 `gameprojectileHitEvent` contact directly into our piercing/lodging engine!
    let ev = call.arg_handle(0);
    if ev.is_null() {
        return;
    }
    let Some(arr) = rt::field(&ev, "hitInstances") else { return };
    for inst in r::items(&arr) {
        if inst.f("isWaterSurfaceImpact").is_some_and(|v| v.bool()) {
            continue;
        }
        let hit_obj = inst.f("hitObject").map(|v| v.handle()).unwrap_or_else(Handle::null);
        let pos = inst
            .f("position")
            .map(|v| {
                // SAFETY: Vector4 field on gameprojectileHitInstance.
                let p = unsafe { *(v.ptr as *const [f32; 4]) };
                [p[0], p[1], p[2]]
            })
            .or_else(|| world_pos(&this).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32]))
            .unwrap_or([0.0; 3]);
        let fwd = inst
            .f("forward")
            .map(|v| {
                // SAFETY: Vector4 field on gameprojectileHitInstance.
                let f = unsafe { *(v.ptr as *const [f32; 4]) };
                [f[0], f[1], f[2]]
            })
            .filter(|f| f[0] * f[0] + f[1] * f[1] + f[2] * f[2] > 0.01)
            .or(q_dir)
            .or_else(|| {
                super::belt::m::<[f32; 4]>(&this, "GetWorldForward", &[])
                    .ok()
                    .map(|f| [f[0], f[1], f[2]])
            })
            .unwrap_or([0.0, 1.0, 0.0]);
        super::blade::pierce::on_thrown_blade_hit(&user, &this, &weapon, &hit_obj, pos, fwd);
        break;
    }
}
/// (shots launched, hits) -- the self-test's.
pub(super) fn counts() -> (i32, i32) {
    with(|t| (t.shots, t.hits))
}

/// Deterministically launch the currently held throwable knife/tanto/axe straight at `target_pos`
/// using CP2077's exact native `ProjectileLaunchHelper.SpawnProjectile` pipeline (`dev_cmd` testing).
pub(super) fn dev_launch_at(pl: &Handle, weapon: &Handle, target_pos: V3) -> bool {
    if pl.is_null() || !throwable(weapon) {
        return false;
    }
    let origin = world_pos(weapon).unwrap_or_else(|| {
        let p = world_pos(pl).unwrap_or([0.0; 3]);
        [p[0], p[1], p[2] + 1.38]
    });
    let delta = sub(target_pos, origin);
    if len(delta) < 0.25 {
        return false;
    }
    let dir = norm(delta);
    let tpl_id = red4ext_abi::tweakdbid::from_name(".projectileTemplateName");
    let tpl_name = rt::call(weapon, "GetNamePropertyFromWeaponDefinition", &[A::Name(tpl_id)])
        .map(|o| Val::of(&o).name_hash())
        .unwrap_or(0);
    if tpl_name == 0 {
        return false;
    }
    let use_app_id = red4ext_abi::tweakdbid::from_name(".useProjectileAppearance");
    let use_app = rt::call(weapon, "GetBoolPropertyFromWeaponDefinition", &[A::Name(use_app_id)])
        .is_some_and(|o| Val::of(&o).bool());
    let appearance = if use_app {
        rt::call(weapon, "GetAppearanceNameFromComponent", &[A::Name(CName::hashed("Grip").0)])
            .map(|o| Val::of(&o).name_hash())
            .unwrap_or(0)
    } else {
        0
    };
    let q = Throw {
        id: 0,
        weapon: weapon.instance as usize,
        origin,
        direction: dir,
        stroke: dir,
        gaze: dir,
        eye: origin,
        speed: 26.0,
        gravity: -0.5,
        stamp: real_time(),
        launched: false,
        claimed: false,
        target: None,
    };
    with(|t| {
        t.serial += 1;
        let mut req = q.clone();
        req.id = t.serial;
        t.request = Some(req);
    });
    queue_launch_event(pl, weapon, tpl_name, appearance, &q)
}
#[allow(dead_code)]
fn unused(_: Value, _: CName) {}

pub(super) const HOOKS: [(&str, &str, Kind, HookFn); 10] = [
    ("MeleeThrowAttackDecisions", "EnterCondition", Kind::Override, throw_enter),
    ("MeleeTargetingDecisions", "ExitCondition", Kind::Override, targeting_exit),
    ("MeleeThrowAttackEvents", "OnEnter", Kind::Override, throw_attack_enter),
    ("MeleeThrowReloadEvents", "OnExit", Kind::After, throw_reload_exit),
    ("MeleeThrowReloadEvents", "OnForcedExit", Kind::After, throw_reload_exit),
    ("MeleeProjectile", "OnProjectileInitialize", Kind::Override, projectile_init),
    ("MeleeProjectile", "OnShoot", Kind::Override, physical_launch),
    ("MeleeProjectile", "OnShootTarget", Kind::Override, physical_launch),
    ("MeleeProjectile", "OnCollision", Kind::Before, projectile_collision),
    // MEL-26 (r84)
    ("MeleeProjectile", "TryToReleaseProjectile", Kind::Override, hold_release),
];
pub(super) const STATIC_HOOKS: [(&str, &str, Kind, HookFn); 2] = [
    ("MeleeTransition", "GetAimAssistMeleeRecord", Kind::Override, no_aim_assist),
    ("ProjectileLaunchHelper", "SpawnProjectile", Kind::Override, spawn_projectile),
];
