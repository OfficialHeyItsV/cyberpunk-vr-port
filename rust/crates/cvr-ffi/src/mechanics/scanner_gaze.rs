//! SCN-01: the scanner's target feed and the held object's outline (formerly CyberpunkVRPort_Stereo/modules/
//! scanner_gaze.lua, its steps 1 and 3; the installed copy and the scanner-target-switch branch's are byte-identical).
//! Each frame while the scanner is open, the scanned object's aim point -- or the held one's, while the targeting holds
//! the ray on it -- goes to cvr_camera::scanner_gaze, where the targeting update (cvr-rig weapon_aim.rs) takes it: held,
//! the right trigger keeps the ray on that object. Once the trigger has been held past a tag's quick pull, the held
//! object carries the game's own outline, renewed the way the tactical belt renews its props (alternating claim names:
//! one claim is dropped when the HUD reviews the actor, and repeating one name is a no-op). A dead or despawned object
//! ends the hold.
//!
//! SCN-01f (r64): while the targeting holds, a held object that went is never replaced by the scanned one (the hold
//! takes no other), and the game's own scan is watched against the held object: a move to another object is logged,
//! and after DRIFT_RECENTRE_MS the hold aims at the held object's own point.
use super::belt::m;
use crate::script_call::Value;
use cvr_camera::scanner_gaze::{self as scan, Hold};
use red4ext_abi::cname::CName;
use red4ext_abi::handle::{Handle, WeakHandle};
use std::sync::Mutex;

/// The outline: outlineType 6 QUEST (yellow-orange; 8 DISTRACTION is white, the port's own marker, and red is the
/// scanner's hostile), highlightType 6 WEAKSPOT (no glitch intro), context 3 the line and the fill.
const LOCK_OUTLINE: i32 = 6;
const LOCK_FILL: i32 = 6;
const HOLD_CONTEXT: i32 = 3;
/// SCN-01d: a D-pad pick's outline, the line alone.
const PICK_CONTEXT: i32 = 1;
/// Seconds between renewals.
const LOCK_RENEW: f64 = 0.35;
const CLAIMS: [&str; 2] = ["VRPortScanLock_a", "VRPortScanLock_b"];
/// Where the hold aims: the torso of a person, the body of a vehicle, a device itself.
const NPC_AIM_HEIGHT: f32 = 1.15;
const VEHICLE_AIM_HEIGHT: f32 = 0.8;

struct Feed {
    /// The held object's EntityID, from the frame the targeting first held the ray.
    hold: Option<u64>,
    /// The outlined object.
    marked: Option<WeakHandle>,
    flip: bool,
    renew_in: f64,
    /// SCN-01f: the held object went (dead, despawned) while the targeting still holds: no other object is fed
    /// until that hold ends, so the ray cannot carry the hold over to whatever the game scans next.
    gone: bool,
    /// SCN-01f: since when the game's own scan (UI_Scanner.ScannedObject) has been another object than the held one
    /// (0: it is the held one), and whether the hold now aims at the held object's own point (recentre).
    drift_since: u64,
    recentre: bool,
    /// The last other object logged, and when (the log line is at most once a second).
    drift_said: u64,
    drift_said_at: u64,
    /// The outline's context on the marked object (HOLD_CONTEXT or PICK_CONTEXT).
    marked_context: i32,
    /// SCN-01d: the held object is a D-pad pick, made at this time, with the eyes' ray at the press (what moving away
    /// from lets it go); each pick has a new generation.
    pick: bool,
    pick_at: u64,
    pick_base: Option<[f32; 3]>,
    generation: u32,
}
// SAFETY: the handle is made, used and dropped on the game's main thread (the mechanics' tick).
unsafe impl Send for Feed {}
static FEED: Mutex<Feed> = Mutex::new(Feed {
    hold: None,
    marked: None,
    flip: false,
    renew_in: 0.0,
    gone: false,
    drift_since: 0,
    recentre: false,
    drift_said: 0,
    drift_said_at: 0,
    marked_context: HOLD_CONTEXT,
    pick: false,
    pick_at: 0,
    pick_base: None,
    generation: 0,
});
/// SCN-01f: how long the game's scan may sit on another object during a hold before the ray goes to the held object's
/// own aim point (the torso of a person, the body of a vehicle) to bring the game's targeting back to it.
const DRIFT_RECENTRE_MS: u64 = 150;

/// UI_Scanner.ScannedObject: what the scanner has selected.
fn scanned_id() -> Option<u64> {
    use super::boards::{definition, defs, field, get, system_board};
    let all = defs().ok()?;
    let def = definition(&all, "UI_Scanner").ok()?;
    let board = system_board(def).ok()?;
    if board.is_null() {
        return None;
    }
    get::<u64>(&board, "GetEntityID", field(def, "ScannedObject").ok()?).ok().filter(|id| *id != 0)
}
/// SCN-01e: UI_QuickSlotsData.quickhackPanelOpen (the quickhack list is up), None where the game would not say.
fn quickhack_panel_open() -> Option<bool> {
    use super::boards::{definition, defs, field, get, system_board};
    let all = defs().ok()?;
    let def = definition(&all, "UI_QuickSlotsData").ok()?;
    let board = system_board(def).ok()?;
    if board.is_null() {
        return None;
    }
    get::<bool>(&board, "GetBool", field(def, "quickhackPanelOpen").ok()?).ok()
}
/// The object, unless it is dead (an object without IsDead counts as alive).
fn alive(id: u64) -> Option<Handle> {
    let e = super::find_entity(id).ok().filter(|e| !e.is_null())?;
    (!matches!(m::<bool>(&e, "IsDead", &[]), Ok(true))).then_some(e)
}
fn aim_point(e: &Handle) -> Option<[f32; 3]> {
    let p = m::<[f32; 4]>(e, "GetWorldPosition", &[]).ok()?;
    let lift = if super::menu_rt::is_a(e, "ScriptedPuppet") {
        NPC_AIM_HEIGHT
    } else if super::menu_rt::is_a(e, "VehicleObject") {
        VEHICLE_AIM_HEIGHT
    } else {
        0.0
    };
    let p = [p[0], p[1], p[2] + lift];
    p.iter().all(|v| v.is_finite()).then_some(p)
}

/// A FocusForcedHighlightData for one of the hold's claims (the engine's outline), as the belt builds its props'.
fn claim(name: &str, context: i32) -> Handle {
    let Some(class) = crate::script_call::class_any("FocusForcedHighlightData") else { return Handle::null() };
    // SAFETY: a new instance owned by the handle made for it; its fields written in place through the RTTI.
    let d = unsafe { Handle::from_instance(class.create_instance()) };
    let hud_class = crate::script_call::class_any("HighlightInstance");
    let set = |prop_name: &str, write: &dyn Fn(*mut u8)| {
        // SAFETY: the instance's own property.
        if let Some(p) = unsafe { crate::script_call::property(d.instance, prop_name) } {
            write(p as *mut u8);
        }
    };
    // SAFETY: plain values of the properties' own types.
    unsafe {
        set("isSavable", &|p| *(p as *mut bool) = false);
        if let Some(hc) = hud_class {
            let hud = Handle::from_instance(hc.create_instance());
            if let Some(hp) = crate::script_call::property(hud.instance, "context") {
                *(hp as *mut i32) = context;
            }
            if let Some(hp) = crate::script_call::property(hud.instance, "instant") {
                *(hp as *mut bool) = true;
            }
            set("hudData", &|p| {
                let old = std::ptr::replace(p as *mut Handle, hud.clone());
                drop(old);
            });
        }
        set("highlightType", &|p| *(p as *mut i32) = LOCK_FILL);
        set("outlineType", &|p| *(p as *mut i32) = LOCK_OUTLINE);
        set("inTransitionTime", &|p| *(p as *mut f32) = 0.0);
        set("outTransitionTime", &|p| *(p as *mut f32) = 0.0);
        let abs = crate::script_call::enum_value("EPriority", "Absolute").unwrap_or(0) as i32;
        set("priority", &|p| *(p as *mut i32) = abs);
        set("sourceName", &|p| *(p as *mut u64) = CName::hashed(name).0);
        set("isRevealed", &|p| *(p as *mut bool) = true);
    }
    d
}
fn appearance(e: &Handle, name: &str, context: i32, on: bool) {
    let d = claim(name, context);
    if !d.is_null() {
        let _ = m::<()>(e, if on { "ForceVisionAppearance" } else { "CancelForcedVisionAppearance" }, &[Value::Handle(&d)]);
    }
}
fn unmark(f: &mut Feed) {
    if let Some(w) = f.marked.take() {
        let e = w.lock();
        if !e.is_null() {
            for name in CLAIMS {
                appearance(&e, name, f.marked_context, false);
            }
        }
    }
    f.renew_in = 0.0;
}
fn mark(f: &mut Feed, e: &Handle, context: i32, dt: f64) {
    if !f.marked.as_ref().is_some_and(|w| w.lock().instance == e.instance) || f.marked_context != context {
        unmark(f);
        f.marked = Some(WeakHandle::from_handle(e));
        f.marked_context = context;
    }
    f.renew_in -= dt;
    if f.renew_in > 0.0 {
        return;
    }
    f.renew_in = LOCK_RENEW;
    f.flip = !f.flip;
    let (live, dead) = if f.flip { (CLAIMS[0], CLAIMS[1]) } else { (CLAIMS[1], CLAIMS[0]) };
    appearance(e, dead, context, false);
    appearance(e, live, context, true);
}
fn release(f: &mut Feed, why: &str) {
    // only a hold that showed is logged: a tag's quick pull holds the ray too
    if f.marked.is_some() || f.gone {
        cvr_host::vlog!("[scanner-gaze] released ({why}) (from Rust)\n");
    }
    unmark(f);
    f.hold = None;
    f.gone = false;
    f.drift_since = 0;
    f.recentre = false;
    f.drift_said = 0;
    f.pick = false;
    f.pick_base = None;
}
/// SCN-01f: the game's own scan against the held object, while the targeting holds the ray: logged when it moves to
/// another object, and after DRIFT_RECENTRE_MS the hold aims at the held object's own point.
fn watch_drift(f: &mut Feed, held: u64, state: Hold, now: u64) {
    let scanned = scanned_id();
    match scanned {
        Some(other) if other != held => {
            if f.drift_since == 0 {
                f.drift_since = now.max(1);
            }
            if !f.recentre && state == Hold::Kept && now.saturating_sub(f.drift_since) >= DRIFT_RECENTRE_MS {
                f.recentre = true;
            }
            if other != f.drift_said && now.saturating_sub(f.drift_said_at) >= 1000 {
                f.drift_said = other;
                f.drift_said_at = now;
                cvr_host::vlog!(
                    "[scanner-gaze] during the hold the game's scan moved to another object: held {held:016x}, scanned {other:016x} ({}); {} (from Rust)\n",
                    match state {
                        Hold::Kept => "the trigger keeps it",
                        Hold::Pinned => "the trigger's first 300 ms",
                        Hold::Picked => "a D-pad pick",
                        Hold::None => "no hold",
                    },
                    if f.recentre { "the ray now goes to the held object's own point" } else { "the ray stays on the held object" }
                );
            }
        }
        _ => f.drift_since = 0,
    }
}

// ---- SCN-01d: the D-pad picks ----
struct Candidate {
    id: u64,
    point: [f32; 3],
    direction: [f32; 3],
}
fn unit(v: [f32; 3]) -> Option<[f32; 3]> {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (n > 1e-4 && n.is_finite()).then(|| [v[0] / n, v[1] / n, v[2] / n])
}
fn from(origin: [f64; 3], p: [f32; 3]) -> [f32; 3] {
    [p[0] - origin[0] as f32, p[1] - origin[1] as f32, p[2] - origin[2] as f32]
}
/// What the targeting system knows within PICK_RANGE (TSQ_ALL, the Complete set: hand_collision's query), kept: people
/// alive, devices, vehicles.
fn candidates(pl: &Handle, origin: [f64; 3]) -> Vec<Candidate> {
    let mut out = Vec::new();
    for e in super::hand_collision::targets_near(pl, scan::PICK_RANGE) {
        let person = super::menu_rt::is_a(&e, "ScriptedPuppet");
        if person {
            if matches!(m::<bool>(&e, "IsDead", &[]), Ok(true)) {
                continue;
            }
        } else if !super::menu_rt::is_a(&e, "Device") && !super::menu_rt::is_a(&e, "VehicleObject") {
            continue;
        }
        let Ok(id) = m::<u64>(&e, "GetEntityID", &[]) else { continue };
        let Some(point) = aim_point(&e) else { continue };
        if id == 0 {
            continue;
        }
        if let Some(direction) = unit(from(origin, point)) {
            out.push(Candidate { id, point, direction });
        }
    }
    out
}
/// Nothing static clearly short of the object (scanner_gaze.lua's lineOfSight: a first static hit before 85% of the
/// squared distance blocks it); a failed query counts as clear.
fn in_sight(origin: [f64; 3], point: [f32; 3]) -> bool {
    let sq = super::game_system("GetSpatialQueriesSystem");
    if sq.instance.is_null() {
        return true;
    }
    let p = [f64::from(point[0]), f64::from(point[1]), f64::from(point[2])];
    match super::view::raycast(sq.instance, "SyncRaycastByCollisionGroup", origin, p, "Static", &[Value::Bool(false), Value::Bool(false)]) {
        Ok(Some(hit)) => {
            let d2 = |a: [f64; 3]| (a[0] - origin[0]).powi(2) + (a[1] - origin[1]).powi(2) + (a[2] - origin[2]).powi(2);
            d2(hit) >= d2(p) * 0.85
        }
        _ => true,
    }
}
/// The presses taken since the last frame: each picks the next object on its side of the reference -- the held or
/// picked object, else the scanned one, else the eyes' ray.
fn switch_targets(f: &mut Feed, presses: i32, now: u64) {
    let pl = super::menu_rt::player();
    if pl.is_null() {
        return;
    }
    let Ok(Some((origin, _))) = super::view::camera() else { return };
    let base = scan::base_ray(now);
    let all = candidates(&pl, origin);
    let directions: Vec<[f32; 3]> = all.iter().map(|c| c.direction).collect();
    let mut presses = presses;
    while presses != 0 {
        let dir = presses.signum();
        presses -= dir;
        let reference_id = f.hold.or_else(scanned_id);
        let reference = reference_id.and_then(alive).and_then(|e| aim_point(&e)).and_then(|p| unit(from(origin, p))).or(base);
        let Some(reference) = reference else { return };
        let side = if dir < 0 { "left" } else { "right" };
        let chosen = scan::rank_side(reference, &directions, dir)
            .into_iter()
            .map(|i| &all[i])
            .filter(|c| Some(c.id) != reference_id)
            .find(|c| in_sight(origin, c.point));
        match chosen {
            Some(c) => {
                f.generation = f.generation.wrapping_add(1).max(1);
                f.hold = Some(c.id);
                f.pick = true;
                f.pick_at = now.max(1);
                if base.is_some() {
                    f.pick_base = base;
                }
                f.gone = false;
                f.drift_since = 0;
                f.recentre = false;
                cvr_host::vlog!(
                    "[scanner-gaze] switched {side} (generation {}): {:016x}, {} candidates within {:.0} m (from Rust)\n",
                    f.generation,
                    c.id,
                    all.len(),
                    scan::PICK_RANGE
                );
            }
            None => cvr_host::vlog!("[scanner-gaze] no target to the {side} ({} candidates within {:.0} m) (from Rust)\n", all.len(), scan::PICK_RANGE),
        }
    }
}

/// Every frame.
pub(super) fn tick(dt: f64) {
    // SAFETY: a plain OS call.
    let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
    let mut f = FEED.lock().unwrap_or_else(|p| p.into_inner());
    // the targeting holds only with the key on and the scanner open
    // SCN-01c: the feed runs whenever the scanner is open, the hold's key on or off: the circle centres on the scanned
    // object (the targeting turns its point into the circle's ray). The hold stays the key's (TriggerHold, weapon_aim.rs).
    if cvr_rig::vrik::xinput::cvr_input_scanner_vision() != 1 {
        // SCN-01d: presses queued while it closed are dropped
        let _ = scan::take_switches();
        scan::publish_quickhack_panel(None, now);
        scan::publish_target(None, now);
        release(&mut f, "scanner closed");
        return;
    }
    // SCN-01d: the D-pad's picks, then a pick goes back to the eyes once they move clearly away from where they were at
    // the press -- not while the trigger keeps it.
    // SCN-01e: whether the quickhack list is up (D-pad up / down page it then; otherwise the game does not get them)
    scan::publish_quickhack_panel(quickhack_panel_open(), now);
    let presses = scan::take_switches();
    if presses != 0 {
        switch_targets(&mut f, presses, now);
    }
    if f.pick && scan::hold(now) != Hold::Kept {
        if let (Some(base), Some(at)) = (scan::base_ray(now), f.pick_base) {
            if scan::degrees_between(base, at) > scan::PICK_RELEASE_DEG {
                release(&mut f, "looked away");
            }
        }
    }
    let id = f.hold.or_else(scanned_id);
    // SCN-01f: a held object that went is not replaced by the scanned one while the targeting still holds
    let held = if f.gone { None } else { id.and_then(|id| alive(id).and_then(|e| aim_point(&e).map(|p| (id, e, p)))) };
    scan::publish_feed(
        scan::TargetFeed {
            position: held.as_ref().map(|h| h.2),
            recentre: f.recentre && held.is_some(),
            pinned: f.pick && held.is_some(),
            generation: f.generation,
        },
        now,
    );
    let state = scan::hold(now);
    // SCN-01d: the targeting takes a new pick on its next update: a fresh pick is not dropped for the state before it
    let fresh_pick = f.pick && now.saturating_sub(f.pick_at) < scan::PICK_FRESH_MS;
    match held {
        Some((_, e, _)) if fresh_pick && state == Hold::None => mark(&mut f, &e, PICK_CONTEXT, dt),
        Some((id, e, _)) if state != Hold::None => {
            f.hold = Some(id);
            // the game's scan follows a new pick a few frames late: not a drift
            if !fresh_pick {
                watch_drift(&mut f, id, state, now);
            }
            match state {
                Hold::Kept => {
                    if f.marked.is_none() {
                        cvr_host::vlog!("[scanner-gaze] hold started (from Rust)\n");
                    }
                    mark(&mut f, &e, HOLD_CONTEXT, dt);
                }
                Hold::Picked => mark(&mut f, &e, PICK_CONTEXT, dt),
                Hold::Pinned | Hold::None => {}
            }
        }
        // SCN-01f: the held object went; the targeting keeps its hold a moment (ScannerTargetLock::LOST_GRACE_MS),
        // then spends it. Until the hold ends nothing else is fed.
        None if f.hold.is_some() && state != Hold::None => {
            if !f.gone {
                f.gone = true;
                unmark(&mut f);
                cvr_host::vlog!("[scanner-gaze] the held object is gone (dead or despawned); the hold ends with it (from Rust)\n");
            }
        }
        _ if f.hold.is_some() => {
            let why = if f.gone || held.is_none() { "target gone" } else { "hold ended" };
            release(&mut f, why)
        }
        _ => {}
    }
}
