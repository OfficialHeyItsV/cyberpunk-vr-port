//! The game thread owns the selected entity. Keep the scanner board, HUD manager, targeting cone,
//! reticle and outline on that same ID. A selection changes only on explicit input; a stale or
//! destroyed target cannot transfer the trigger to a bystander.
use super::belt::m;
use crate::script_call::Value;
use cvr_camera::scanner_gaze::selection::{self, Target};
use cvr_camera::scanner_gaze::{self as scan, CameraFrame, TriggerHold};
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
    source: u64,
    /// The outlined object.
    marked: Option<WeakHandle>,
    flip: bool,
    renew_in: f64,
    /// SCN-01f: the held object went (dead, despawned) while the targeting still holds: no other object is fed
    /// until that hold ends, so the ray cannot carry the hold over to whatever the game scans next.
    gone: bool,
    trigger: TriggerHold,
    down: bool,
    corrected: bool,
    last_check: u64,
    blocked_since: u64,
    last_pick_try: u64,
    preview: bool,
    had_eyes: bool,
    /// The outline's context on the marked object (HOLD_CONTEXT or PICK_CONTEXT).
    marked_context: i32,
    /// SCN-01d: the held object is a D-pad pick, made at this time, with the eyes' ray at the press (what moving away
    /// from lets it go); each pick has a new generation.
    pick: bool,
    pick_base: Option<[f32; 3]>,
    generation: u32,
}
// SAFETY: the handle is made, used and dropped on the game's main thread (the mechanics' tick).
unsafe impl Send for Feed {}
static FEED: Mutex<Feed> = Mutex::new(Feed {
    hold: None,
    source: 0,
    marked: None,
    flip: false,
    renew_in: 0.0,
    gone: false,
    trigger: TriggerHold::NEW,
    down: false,
    corrected: false,
    last_check: 0,
    blocked_since: 0,
    last_pick_try: 0,
    preview: false,
    had_eyes: false,
    marked_context: HOLD_CONTEXT,
    pick: false,
    pick_base: None,
    generation: 0,
});
/// UI_Scanner.ScannedObject: what the scanner has selected.
fn scanned_id() -> Option<u64> {
    use super::boards::{definition, defs, field, get, system_board};
    let all = defs().ok()?;
    let def = definition(&all, "UI_Scanner").ok()?;
    let board = system_board(def).ok()?;
    if board.is_null() {
        return None;
    }
    get::<u64>(&board, "GetEntityID", field(def, "ScannedObject").ok()?)
        .ok()
        .filter(|id| *id != 0)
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
    let Some(class) = crate::script_call::class_any("FocusForcedHighlightData") else {
        return Handle::null();
    };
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
        let _ = m::<()>(
            e,
            if on {
                "ForceVisionAppearance"
            } else {
                "CancelForcedVisionAppearance"
            },
            &[Value::Handle(&d)],
        );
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
    f.pick = false;
    f.pick_base = None;
    f.preview = false;
    f.last_check = 0;
    f.blocked_since = 0;
    f.corrected = false;
    f.last_pick_try = 0;
}

// The blackboard has both immediate (HUDManager) and delayed (INK) listeners. Never take FEED
// inside the synchronous callback: SetEntityID can re-enter it. No object handles cross threads.
// The last bit prevents an upload on an automatically acquired bystander after despawn.
static ROUTE: Mutex<(u64, u64, bool)> = Mutex::new((0, 0, false));
pub(super) fn scanner_changed(call: &mut crate::script_hooks::Call) {
    let (id, at, _) = *ROUTE.lock().unwrap_or_else(|p| p.into_inner());
    // SAFETY: a monotonic OS clock.
    let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
    if id != 0 && now.saturating_sub(at) <= scan::FRESH_MS && selection::trigger(now).is_some() && call.arg_u64(0) != id {
        call.set_arg_from(0, (&id as *const u64).cast());
    }
}

pub(super) fn stale_reveal(owner: u64) -> bool {
    // SAFETY: a monotonic OS clock.
    let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
    if owner == 0 || selection::trigger(now).is_none() {
        return false;
    }
    let (id, at, lost) = *ROUTE.lock().unwrap_or_else(|p| p.into_inner());
    owner == selection::remote_source()
        || (now.saturating_sub(at) <= scan::FRESH_MS && (lost || (id != 0 && owner != id)))
}

// Reject an old list row during the interval between target selection and the asynchronous menu rebuild.
pub(super) fn can_upload(owner: u64) -> bool {
    let (id, at, lost) = *ROUTE.lock().unwrap_or_else(|p| p.into_inner());
    // SAFETY: a monotonic OS clock.
    let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
    if selection::trigger(now).is_none() || now.saturating_sub(at) > scan::FRESH_MS {
        return true;
    }
    if lost || (owner != 0 && owner == selection::remote_source()) {
        return false;
    }
    if id == 0 {
        return scanned_id().is_some_and(|target| target == owner);
    }
    id == owner && alive(id).is_some()
}

fn set_scanned(id: u64, signal_only: bool) -> Option<()> {
    use super::boards::{definition, defs, field, system_board};
    let all = defs().ok()?;
    let def = definition(&all, "UI_Scanner").ok()?;
    let board = system_board(def).ok()?;
    let key = field(def, "ScannedObject").ok()?;
    if signal_only {
        return m::<()>(&board, "SignalEntityID", &[Value::Ptr(key)]).ok();
    }
    m::<()>(&board, "SetEntityID", &[Value::Ptr(key), Value::U64(id), Value::Bool(true)]).ok()
}

fn route(id: u64, now: u64) -> bool {
    let mut r = ROUTE.lock().unwrap_or_else(|p| p.into_inner());
    let changed = id != r.0;
    *r = (id, now, false);
    changed
}

fn clear(f: &mut Feed, now: u64, why: &str) {
    route(0, now);
    // Only withdraw a synthetic selection we still own. Let native updates win on release.
    if f.hold.is_some() {
        let raw = scanned_id();
        if f.corrected && raw == f.hold {
            let _ = set_scanned(0, false);
        } else if raw != f.hold {
            let _ = set_scanned(0, true);
        }
    }
    release(f, why);
}

fn candidate_list(pl: &Handle, origin: [f64; 3], source: u64) -> Vec<Target> {
    let hud = super::belt::h(pl, "GetHudManager", &[]);
    let mut out = Vec::new();
    // The native query is centred on V even when the lens is across the room. Expand
    // the broad phase on explicit switches only. Range and occlusion still start at the lens.
    let extra = if source == 0 {
        0.0
    } else {
        m::<[f32; 4]>(pl, "GetWorldPosition", &[])
            .map(|p| super::belt::dist(origin, super::belt::f3(p)) as f32)
            .unwrap_or(0.0)
    };
    for e in super::hand_collision::targets_near(pl, scan::PICK_RANGE + extra.min(200.0)) {
        if e.instance == pl.instance {
            continue;
        }
        let person = super::menu_rt::is_a(&e, "ScriptedPuppet");
        if !(person || super::menu_rt::is_a(&e, "Device") || super::menu_rt::is_a(&e, "VehicleObject")) {
            continue;
        }
        if person && matches!(m::<bool>(&e, "IsDead", &[]), Ok(true)) {
            continue;
        }
        let Ok(id) = m::<u64>(&e, "GetEntityID", &[]) else { continue };
        let Some(point) = aim_point(&e) else { continue };
        if id == 0 || id == source || super::belt::dist(origin, point.map(f64::from)) > f64::from(scan::PICK_RANGE) {
            continue;
        }
        if !matches!(m::<bool>(&e, "ShouldShowScanner", &[]), Ok(true))
            || !matches!(m::<bool>(&hud, "IsRegistered", &[Value::U64(id)]), Ok(true))
        {
            continue;
        }
        out.push(Target { id, point });
    }
    out
}

/// Allow the surface of the target itself, with a fixed tolerance, even at long range.
fn in_sight(origin: [f64; 3], point: [f32; 3]) -> bool {
    let sq = super::game_system("GetSpatialQueriesSystem");
    if sq.instance.is_null() {
        return true;
    }
    let p = [f64::from(point[0]), f64::from(point[1]), f64::from(point[2])];
    match super::view::raycast(
        sq.instance,
        "SyncRaycastByCollisionGroup",
        origin,
        p,
        "Static",
        &[Value::Bool(false), Value::Bool(false)],
    ) {
        Ok(Some(hit)) => {
            let d2 = |a: [f64; 3]| (a[0] - origin[0]).powi(2) + (a[1] - origin[1]).powi(2) + (a[2] - origin[2]).powi(2);
            d2(hit).sqrt() + 0.25 >= d2(p).sqrt()
        }
        _ => true,
    }
}

fn active_frame() -> Option<CameraFrame> {
    let (origin, forward, up) = super::view::camera_axes().ok()??;
    let right = super::view::norm(super::view::cross(forward, up))?;
    Some(CameraFrame {
        origin: origin.map(|x| x as f32),
        forward: forward.map(|x| x as f32),
        right: right.map(|x| x as f32),
        up: up.map(|x| x as f32),
    })
}

fn choose(f: &mut Feed, steps: i32, now: u64) {
    let pl = super::menu_rt::player();
    if pl.is_null() {
        return;
    }
    let Some(frame) = active_frame() else { return };
    let eyes = selection::eye_ray(&frame, now);
    let base = eyes.or_else(|| (f.source == 0).then(|| scan::base_ray(now)).flatten()).unwrap_or(frame.forward);
    pick(f, &pl, now, frame, base, Pick::Input(steps));
}

// Never let a close automatic correction displace the native target for a marginal win.
// A stick step always uses the complete ordered list, even for two enemies in one column.
enum Pick {
    Input(i32),
    Preview(Option<f32>),
    HeadReturn,
}

fn pick(f: &mut Feed, pl: &Handle, now: u64, frame: CameraFrame, base: [f32; 3], intent: Pick) {
    let (steps, incumbent) = match intent {
        Pick::Input(n) => (n, None),
        Pick::Preview(error) => (0, error),
        Pick::HeadReturn => (0, None),
    };
    let origin = frame.origin.map(f64::from);
    let all = candidate_list(pl, origin, f.source);
    let mut current = if steps == 0 { None } else { f.hold.or_else(scanned_id) };
    let mut chosen = None;
    for _ in 0..steps.abs().max(1) {
        let order = if matches!(intent, Pick::HeadReturn) {
            frame.head_return_order(&all)
        } else {
            frame.scan_order(&all, current, base, steps.signum())
        };
        let next = order.into_iter()
            .map(|i| all[i])
            .find(|t| {
                incumbent.is_none_or(|old| frame.scan_error(base, t.point)
                    .is_some_and(|new| selection::prefer_neighbour(old, new)))
                    && in_sight(origin, t.point)
            });
        let Some(t) = next else { break };
        current = Some(t.id);
        chosen = current;
    }
    if let Some(id) = chosen {
        let same = f.hold == Some(id);
        f.hold = Some(id);
        f.pick = !f.down;
        f.preview = !f.down && steps == 0;
        f.pick_base = Some(base);
        f.gone = false;
        f.corrected &= same;
        f.last_check = now;
        f.blocked_since = 0;
        f.generation = f.generation.wrapping_add(1).max(1);
    }
    if steps != 0 || chosen.is_some() || f.down {
        cvr_host::vlog!("[scanner-gaze] step {steps}, {} candidates, result {:?}\n", all.len(), chosen);
    }
}

fn blocked(f: &mut Feed, point: [f32; 3], now: u64) -> bool {
    if now.saturating_sub(f.last_check) < 120 {
        return false;
    }
    f.last_check = now;
    let Ok(Some((origin, _))) = super::view::camera() else {
        return false;
    };
    if in_sight(origin, point) {
        f.blocked_since = 0;
        return false;
    }
    if f.blocked_since == 0 {
        f.blocked_since = now;
    }
    now.saturating_sub(f.blocked_since) >= 240
}

pub(super) fn tick(dt: f64) {
    // SAFETY: a monotonic OS clock.
    let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
    let mut f = FEED.lock().unwrap_or_else(|p| p.into_inner());
    let open = cvr_rig::vrik::xinput::cvr_input_scanner_vision() == 1;
    let input = selection::trigger(now).filter(|_| open);
    let remote = selection::remote_source();
    let source = if open && remote == 0 {
        let vehicle = super::menu_data::mounted();
        super::belt::entity_hash(&vehicle).unwrap_or(0)
    } else {
        remote
    };
    let mut steps = scan::take_switches();
    if source != f.source {
        clear(&mut f, now, "viewpoint changed");
        f.source = source;
        f.had_eyes = false;
        f.trigger = TriggerHold::NEW;
        steps = 0;
    }
    scan::publish_quickhack_panel(if open { quickhack_panel_open() } else { None }, now);
    let (down, kept) = f.trigger.step(
        input.is_some() && cvr_settings::scanner_gaze::keys().lock != 0,
        input.unwrap_or_default(),
        now,
    );
    if input.is_none() || (f.down && !down) {
        if f.hold.is_some() || f.gone {
            clear(&mut f, now, "released");
        }
        f.last_pick_try = 0;
    }
    let pressed = down && !f.down;
    if pressed {
        f.last_pick_try = 0;
    }
    f.down = down;
    if !open {
        f.had_eyes = false;
        scan::publish_target(None, now);
        return;
    }
    if steps != 0 && input.is_some() {
        choose(&mut f, steps, now);
    }
    let lens = (input.is_some() && (f.pick || !down || pressed)).then(active_frame).flatten();
    let eyes = lens.as_ref().and_then(|frame| selection::eye_ray(frame, now));
    let handoff = f.had_eyes && eyes.is_none() && lens.is_some() && !down;
    f.had_eyes = eyes.is_some();
    let base = eyes.or_else(|| lens.map(|frame| frame.forward));
    // On loss of eye tracking, choose along the head ray before withdrawing the eye
    // preview. This hands the HUD directly to its successor without publishing an empty ID.
    if handoff && !f.gone && (f.preview || f.hold.is_none()) {
        if let Some(frame) = lens {
            let pl = super::menu_rt::player();
            if !pl.is_null() {
                pick(&mut f, &pl, now, frame, frame.forward, Pick::HeadReturn);
                f.last_pick_try = now;
            }
        }
    }
    if f.pick {
        let ray = if f.preview || source != 0 || eyes.is_some() { base } else { scan::base_ray(now) };
        // A moving car can leave an enemy behind even if the player never turns.
        let passed = f.preview && !lens.as_ref().is_some_and(|frame| {
            f.hold.and_then(alive).and_then(|e| aim_point(&e))
                .and_then(|p| frame.scan_error(ray.unwrap_or(frame.forward), p))
                .is_some_and(|error| error < 7.0)
        });
        let release = if f.preview { 1.0 } else { scan::PICK_RELEASE_DEG };
        let moved = ray.zip(f.pick_base).is_some_and(|(b, at)| scan::degrees_between(b, at) > release);
        if passed || ((f.preview || !down) && moved) {
            clear(&mut f, now, "looked away");
        }
    }
    let native = scanned_id();
    let raw = native.filter(|&id| id != source);
    let self_hit = selection::remote_driving() && native == Some(source);
    let seated = source != 0 && remote == 0;
    // A preview chosen mid-turn can remain within its release tolerance even
    // after the ray settles directly on a neighbour. Recheck the projected
    // error of that preview too, including on the first trigger sample.
    // Explicit stick picks and established locks always take priority.
    if input.is_some() && (!down || pressed) && !f.gone && (f.hold.is_none() || f.preview)
        && (pressed || now.saturating_sub(f.last_pick_try) >= 110)
        && (eyes.is_some() || seated || self_hit)
    {
        if let (Some(frame), Some(ray)) = (lens, base) {
            let current = f.hold.or(raw);
            let error = current.and_then(alive).and_then(|e| aim_point(&e))
                .and_then(|p| frame.scan_error(ray, p));
            let gap = !f.preview && (self_hit || (seated && raw.is_none())
                || (eyes.is_some() && error.is_none_or(|d| d >= 5.0)));
            let close = error.is_some_and(|d| (1.0..5.0).contains(&d));
            if gap || close {
                let pl = super::menu_rt::player();
                if !pl.is_null() {
                    pick(&mut f, &pl, now, frame, ray, Pick::Preview(if gap { None } else { error }));
                }
                if !pressed || f.hold.is_some() {
                    f.last_pick_try = now;
                }
            }
        }
    }
    if down && f.pick {
        f.pick = false;
        f.preview = false;
    }
    if down && f.hold.is_none() && !f.gone {
        if let Some(id) = raw {
            f.hold = Some(id);
            f.generation = f.generation.wrapping_add(1).max(1);
        } else if kept && f.last_pick_try == 0 {
            // One tightly bounded acquisition attempt in the gap between native targets.
            f.last_pick_try = now;
            choose(&mut f, 0, now);
        }
    }
    let mut point = None;
    if let Some(id) = f.hold {
        let target = alive(id).and_then(|e| aim_point(&e).map(|p| (e, p)));
        if let Some((e, p)) = target.filter(|(_, p)| !blocked(&mut f, *p, now)) {
            point = Some(p);
            let changed = route(id, now);
            // If gaze is already on the new object the engine won't send a change callback.
            // The HUD can still be on our previous lock. Signal once even for a matching ID.
            if changed && raw == Some(id) {
                let _ = set_scanned(id, true);
            }
            if raw != Some(id) && set_scanned(id, false).is_some() {
                if !f.corrected {
                    cvr_host::vlog!("[scanner-gaze] restored scanner board to {id}\n");
                }
                f.corrected = true;
            }
            if kept {
                mark(&mut f, &e, HOLD_CONTEXT, dt);
            } else if f.pick {
                mark(&mut f, &e, PICK_CONTEXT, dt);
            }
        } else {
            clear(&mut f, now, "target gone or behind cover");
            f.gone = down;
            if down {
                *ROUTE.lock().unwrap_or_else(|p| p.into_inner()) = (0, now, true);
            }
        }
    } else if f.gone {
        *ROUTE.lock().unwrap_or_else(|p| p.into_inner()) = (0, now, true);
    } else {
        point = raw.and_then(alive).and_then(|e| aim_point(&e));
    }
    scan::publish_feed(
        scan::TargetFeed {
            position: point,
            recentre: f.hold.is_some(),
            pinned: f.hold.is_some(),
            generation: f.generation,
        },
        now,
    );
}
