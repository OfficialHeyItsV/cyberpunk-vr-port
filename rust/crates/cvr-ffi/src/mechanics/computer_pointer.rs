//! Computer pointer for the 2.50 edition.
//!
//! While V uses a computer -- the player's state machine board says a device's screen is zoomed (IsUIZoomDevice,
//! UIZoomDeviceID), no game menu is over it, that device's camera zoom is active, its game controller takes input and
//! its class is Computer or built on it (the world's computers, smart windows, a mod's tablet) -- every frame:
//!  - CMP-01: the main hand's ray (the VR menu's pointer ray; the right hand, the left with the left-handed controls)
//!    goes through the game's own screen picker on the computer's screen (its WorldWidgetComponent "terminalui"), and
//!    the picker's record is reported to the hit tester's detour (cvr-rig's vrik/keypad.rs), which makes it the
//!    game's cursor: hover, press and drag stay the game's;
//!  - CMP-02: a white beam is laid from the ray's origin to where it meets the screen, 1.5 m along the ray beside it;
//!  - CMP-03: that report is what the controller merge reads for the trigger's click (vrik/xinput.rs: the pad's X, the
//!    pad's trigger then not the game's) and what Reach reads to leave the pointing hand's trigger alone (reach.rs);
//!  - CMP-04: the screen is kept painted at its finest level while a script asks for it (VRComputerScreenKeep(true),
//!    asked again within a second). The keep has three guards of its own -- the menu surface's hooks in, a Computer in
//!    use, the script's asking within the last second -- and does not depend on the pointer: not on its switch, a
//!    keypad, the hand's ray or the report's freshness.
//! The pointer (the report, the click, the beam) is off, and the port then does what r104 did, with a hook missing,
//! no computer in use, the switch off (VRComputerPointer(false)), a keypad panel on the stick's cursor, no hand ray,
//! or the report gone stale (150 ms without a tick). Between uses the computer is looked for every 50 ms, as the
//! keypad's panel is. No handle is kept across a world teardown (LOAD-01): the beam's are let go in `detach`.
use super::lobby_spawn as sp;
use crate::script_call::{call_handle, method, native_class_function, property_of_kind, Value};
use core::ffi::c_void;
use cvr_host::log;
use cvr_input::pointer::{picture_cursor, screen_map, ScreenMap};
use red4ext_abi::cname::CName;
use red4ext_abi::handle::Handle;
use red4ext_abi::rtti::{Class, IType, RttiKind};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

type R<T> = Result<T, String>;
type V3 = [f64; 3];

/// The beam's entities' tag (the lobby's and the shooting range's beams have lobby_spawn's own).
const BEAM_TAG: &str = "VRComputerBeam";
/// The beam: white, as long as the picker reaches (2.5 m), 1.5 m beside the screen.
const BEAM_LOOK: sp::BeamLook = sp::BeamLook { glow: [1.0, 1.0, 1.0], glow_op: 0.30, core: [1.0, 1.0, 1.0], core_op: 1.0 };
const BEAM_MAX: f64 = 2.5;
const BEAM_OFF: f64 = 1.5;
/// CMP-04: how long one asking of the script holds.
const KEEP_MS: u64 = 1000;

/// VRComputerPointer(on): the switch ("Point with the hand"); on until a script says otherwise.
static SWITCH: AtomicBool = AtomicBool::new(true);
/// Whether a script has set the switch yet, for its log line.
static SWITCH_SET: AtomicBool = AtomicBool::new(false);
/// VRComputerScreenKeep(true)'s clock (`now_ms`), 0: not asked, or taken back by VRComputerScreenKeep(false).
static KEEP_ASKED: AtomicU64 = AtomicU64::new(0);
/// The hand (1 left, 2 right) whose ray was reported at the last tick, 0 none; read with the report's freshness.
static LIVE_HAND: AtomicU8 = AtomicU8::new(0);
/// Whether this use's line on Reach was written (the first time Reach found the pointing hand live).
static REACH_SAID: AtomicBool = AtomicBool::new(false);
static REPORTED: super::PerPlayer = super::PerPlayer::new();

/// Milliseconds on a clock of this module's own, never 0.
fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1
}

/// A screen's authored rule for a ray from behind (worlduiSceneWidgetProperties).
#[derive(Clone, Copy)]
struct Face {
    custom: bool,
    behind_ok: bool,
    vector: V3,
}
/// CMP-07 (r106): one frame on the screen, for the lines.
#[derive(Clone, Copy)]
struct Sample {
    /// The ray is the controller's on the game's camera (CMP-05), not the arms'.
    scene: bool,
    /// The mesh picker made the pick (else the planar one), and the row applied to it (None: none).
    mesh: bool,
    map: Option<&'static ScreenMap>,
    origin: V3,
    dir: V3,
    /// The mesh picker's contact point (None: the planar picker's pick).
    contact: Option<V3>,
    /// The hit shape's uv at the contact, the window's size, the cursor as the picker made it and as written.
    uv: [f32; 2],
    size: [f32; 2],
    picked: [f32; 2],
    written: [f32; 2],
}
struct State {
    elapsed: f64,
    time: f64,
    error: Option<String>,
    point_error: Option<String>,
    /// The computer in use (its entity id), None between uses.
    device: Option<u64>,
    /// The screen's rule, read once a use: the component it was read from, and the rule.
    face: Option<(usize, Face)>,
    beams: sp::Beams,
    beam_open: bool,
    opened_at: f64,
    /// How far the last contact was from the ray's origin.
    reach: f64,
    /// CMP-04: the component kept painted now (0 none).
    kept: usize,
    // one use's counts and once-only lines
    uses: u32,
    lit: u64,
    on_screen: u64,
    cursor_said: bool,
    layer_said: bool,
    laser_said: bool,
    writes_then: u64,
    clicks_then: u64,
    kept_then: u64,
    hooks_said: bool,
    keep_said: bool,
    /// CMP-06 (r106): the screen's row of the table, read once a use, and the component it was read for.
    row: Option<(usize, Option<&'static ScreenMap>)>,
    // CMP-07 (r106): one use's first and last sample on the screen, its frames by the ray's source, its picks by
    // kind, the cursors moved and the largest move, and when DEBUG's line was last written
    first: Option<Sample>,
    last: Option<Sample>,
    from_arms: u64,
    from_camera: u64,
    mesh_picks: u64,
    plane_picks: u64,
    moved: u64,
    most_moved: f32,
    said_at: f64,
    /// CMP-07 (r106): the use's screen updates held painted (CMP-04), and the last refusal DEBUG's line read.
    held: u64,
    why: u64,
}
// SAFETY: made, used and dropped on the game's main thread, where the mechanics tick (the beam's handles).
unsafe impl Send for State {}
static STATE: Mutex<Option<State>> = Mutex::new(None);
fn new_state() -> State {
    State {
        elapsed: 0.0,
        time: 0.0,
        error: None,
        point_error: None,
        device: None,
        face: None,
        beams: sp::Beams::tagged(BEAM_TAG),
        beam_open: false,
        opened_at: 0.0,
        reach: BEAM_OFF,
        kept: 0,
        uses: 0,
        lit: 0,
        on_screen: 0,
        cursor_said: false,
        layer_said: false,
        laser_said: false,
        writes_then: 0,
        clicks_then: 0,
        kept_then: 0,
        hooks_said: false,
        keep_said: false,
        row: None,
        first: None,
        last: None,
        from_arms: 0,
        from_camera: 0,
        mesh_picks: 0,
        plane_picks: 0,
        moved: 0,
        most_moved: 0.0,
        said_at: -1.0,
        held: 0,
        why: 0,
    }
}

fn h(o: &Handle, name: &str, values: &[Value]) -> R<Handle> {
    // SAFETY: the caller's live object, held.
    unsafe { call_handle(o.instance, name, values) }.ok_or_else(|| format!("{name} failed"))
}
fn m<T: crate::script_call::Ret>(o: &Handle, name: &str, values: &[Value]) -> R<T> {
    // SAFETY: as above.
    unsafe { method::<T>(o.instance, name, values) }.ok_or_else(|| format!("{name} failed"))
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The computer in use: its entity id, the entity and its game controller.
struct Used {
    device: u64,
    owner: Handle,
    controller: Handle,
    /// CMP-07 (r106): V's scene tier on the state machine's board (-1: not read), for the use's start line.
    tier: i32,
}
/// The computer V uses now, None without one: keypad_input.rs's resolve, step for step, with the device's class
/// asked -- the VR menu closed, a player, no game menu (UI_System's IsInMenu), the state machine's IsUIZoomDevice, the
/// device of UIZoomDeviceID a Computer whose camera zoom is active and whose game controller takes input.
fn resolve() -> R<Option<Used>> {
    use super::boards::{definition, field, get, local_board, system_board};
    if super::hud_clearance::OVERLAY_ACTIVE.load(Ordering::Relaxed) {
        return Ok(None);
    }
    let mut player = Handle::null();
    // SAFETY: GetPlayer(GameInstance) into a handle of ours.
    unsafe { crate::anim_lookup::get_player(&mut player) };
    if player.is_null() {
        return Ok(None);
    }
    let defs = super::boards::defs()?;
    let ui = definition(&defs, "UI_System")?;
    let menu = system_board(ui)?;
    if !menu.is_null() && get::<bool>(&menu, "GetBool", field(ui, "IsInMenu")?)? {
        return Ok(None);
    }
    // SAFETY: the player, held.
    let id = unsafe { method::<u64>(player.instance, "GetEntityID", &[]) }.ok_or("GetEntityID failed")?;
    let psm_def = definition(&defs, "PlayerStateMachine")?;
    let psm = local_board(id, psm_def)?;
    if psm.is_null() || !get::<bool>(&psm, "GetBool", field(psm_def, "IsUIZoomDevice")?)? {
        return Ok(None);
    }
    let device = get::<u64>(&psm, "GetEntityID", field(psm_def, "UIZoomDeviceID")?)?;
    if device == 0 {
        return Ok(None);
    }
    let tier = field(psm_def, "SceneTier").and_then(|f| get::<i32>(&psm, "GetInt", f)).unwrap_or(-1);
    let find = native_class_function("ScriptGameInstance", "FindEntityByID").ok_or("no FindEntityByID")?;
    let game = crate::script_call::game_instance();
    // SAFETY: the game instance's static; each object held by its handle for the calls after it.
    unsafe {
        let owner = crate::script_call::invoke_handle(
            core::ptr::null_mut(),
            find,
            &[Value::Ptr((&game as *const crate::script_call::GameInstance).cast()), Value::U64(device)],
        )
        .ok_or("FindEntityByID failed")?;
        if owner.is_null() || !method::<bool>(owner.instance, "IsA", &[Value::U64(CName::hashed("Computer").0)]).ok_or("IsA failed")? {
            return Ok(None);
        }
        let zoom = property_of_kind(owner.instance, "cameraZoomActive", RttiKind::Fundamental as u8).ok_or("no cameraZoomActive")?;
        if !*(zoom as *const bool) {
            return Ok(None);
        }
        let controller = call_handle(owner.instance, "GetGameController", &[]).ok_or("GetGameController failed")?;
        if controller.is_null() || method::<bool>(controller.instance, "IsInteractivityBlocked", &[]).ok_or("IsInteractivityBlocked failed")? {
            return Ok(None);
        }
        Ok(Some(Used { device, owner, controller, tier }))
    }
}

/// The computer's screen: its entity's component "terminalui" (Terminal.OnRequestComponents), null when that is no
/// world widget component.
fn screen_of(owner: &Handle) -> Handle {
    let c = sp::find_comp(owner, "terminalui");
    // SAFETY: the component, held; its class.
    let world = !c.is_null() && unsafe { red4ext_abi::rtti::object_class(c.instance) }.is_some_and(|k| k.is_a(CName::hashed("WorldWidgetComponent")));
    if world {
        c
    } else {
        Handle::null()
    }
}

/// A struct's field inside a struct value (world_touch.rs's struct_field).
///
/// # Safety
/// `value` is a live value of the struct type `ty`.
unsafe fn struct_field(value: *mut c_void, ty: &IType, name: &str) -> R<*mut c_void> {
    if ty.kind() != RttiKind::Class as u8 {
        return Err("no struct".into());
    }
    // SAFETY: the caller's struct value; its own property.
    unsafe {
        let class = &*(ty as *const IType as *const Class);
        let p = class.property_named(name).ok_or_else(|| format!("no {name}"))?;
        Ok(p.value_ptr::<c_void>(value))
    }
}
/// The screen's sceneWidgetProperties: useCustomFaceVector, isInteractableFromBehind and faceVector.
fn face_of(screen: &Handle) -> R<Face> {
    // SAFETY: the component, held; its struct property and that struct's fields.
    unsafe {
        let class = red4ext_abi::rtti::object_class(screen.instance).ok_or("no class")?;
        let p = class.property(CName::hashed("sceneWidgetProperties")).ok_or("no sceneWidgetProperties")?;
        let ty = p.ty.as_ref().ok_or("no type")?;
        let value = p.value_ptr::<c_void>(screen.instance);
        let custom = *(struct_field(value, ty, "useCustomFaceVector")? as *const bool);
        let behind_ok = *(struct_field(value, ty, "isInteractableFromBehind")? as *const bool);
        let v = *(struct_field(value, ty, "faceVector")? as *const [f32; 3]);
        Ok(Face { custom, behind_ok, vector: [f64::from(v[0]), f64::from(v[1]), f64::from(v[2])] })
    }
}

/// The main hand (1 left, 2 right) and its ray in the world (origin, unit direction): the VR menu's pointer ray, as
/// Reach takes it (reach.rs's hands) -- asked with no plane (zero axes), so the second point is 2 m along the ray.
/// None without a ray (a controller asleep, the arms not solved).
///
/// CMP-05 (r106): while the view pose is not written (the body's pose suspended for a scene) that ray stays where
/// the scene began; the ray is then the controller's own on the game's active camera, begun at the knuckle as the
/// arms' ray is. The fourth answer is that camera's place then (the beam's eye), None for the arms' ray.
fn hand_ray() -> Option<(usize, V3, V3, Option<V3>)> {
    let hand = if super::belt::left_handed() { 1 } else { 2 };
    if sp::view_world().is_none() {
        let (at, q) = super::menu_bits::active_camera()?;
        let camera = ([at[0] as f32, at[1] as f32, at[2] as f32], q.map(|v| v as f32));
        // SAFETY: the controllers' poses and the skeleton's snapshot, read on the main thread.
        let (o, d) = unsafe { cvr_rig::vrik::vr_menu::scene_pointer_ray(&camera, hand - 1) }?;
        let o: V3 = [f64::from(o[0]), f64::from(o[1]), f64::from(o[2])];
        let d: V3 = [f64::from(d[0]), f64::from(d[1]), f64::from(d[2])];
        let l = dot(d, d).sqrt();
        if !l.is_finite() || l <= 1e-3 || !o.iter().all(|v| v.is_finite()) || !at.iter().all(|v| v.is_finite()) {
            return None;
        }
        return Some((hand, o, mul(d, 1.0 / l), Some(at)));
    }
    // SAFETY: the menu pointer's read, on the main thread.
    let hits = unsafe { cvr_rig::vrik::vr_menu::menu_pointer([0.0, 0.0, 0.0, 1.0], [0.0; 4], [0.0; 4], [1.0, 1.0, 0.0, 0.0]) };
    if hits.len() < 8 {
        return None;
    }
    let (o, e) = (hits[4 * hand - 2], hits[4 * hand - 1]);
    let o: V3 = [f64::from(o[0]), f64::from(o[1]), f64::from(o[2])];
    let d = sub([f64::from(e[0]), f64::from(e[1]), f64::from(e[2])], o);
    let l = dot(d, d).sqrt();
    if !l.is_finite() || l <= 1e-3 || !o.iter().all(|v| v.is_finite()) {
        return None;
    }
    Some((hand, o, mul(d, 1.0 / l), None))
}

/// CMP-01: where the ray meets the screen, by the game's own picker and the tester's own rule for a screen with a
/// face vector of its own (exe 0x24BD52C-0x24BD674): the ray comes from behind when it runs along the face vector
/// in the world; such a ray is refused unless the screen is interactable from behind, and picked mirrored if it is.
fn pick(screen: &Handle, origin: V3, dir: V3, face: &Face) -> R<Option<cvr_rig::vrik::world_touch::RayPick>> {
    let mut from_behind = false;
    if face.custom {
        let l2w = m::<[[f32; 4]; 4]>(screen, "GetLocalToWorld", &[])?;
        let f = face.vector;
        let n: V3 = core::array::from_fn(|k| f64::from(l2w[0][k]) * f[0] + f64::from(l2w[1][k]) * f[1] + f64::from(l2w[2][k]) * f[2]);
        from_behind = dot(n, dir) > 0.0;
        if from_behind && !face.behind_ok {
            return Ok(None);
        }
    }
    let (o, d) = (origin.map(|v| v as f32), dir.map(|v| v as f32));
    // SAFETY: the screen's component, held; the game's main thread.
    Ok(unsafe { cvr_rig::vrik::world_touch::ray_pick(screen, o, d, from_behind) })
}
/// Where the ray meets the screen's plane (through the component's origin, across its Y axis), for a pick the plane's
/// picker made (it records no contact point); None when the ray runs along the plane or meets it out of reach.
fn plane_end(screen: &Handle, origin: V3, dir: V3) -> Option<V3> {
    let l2w = m::<[[f32; 4]; 4]>(screen, "GetLocalToWorld", &[]).ok()?;
    let row = |i: usize| -> V3 { [f64::from(l2w[i][0]), f64::from(l2w[i][1]), f64::from(l2w[i][2])] };
    let (n, c) = (row(1), row(3));
    let into = dot(n, dir);
    if !into.is_finite() || into.abs() <= 1e-3 {
        return None;
    }
    let t = dot(sub(c, origin), n) / into;
    (t.is_finite() && t > 0.02 && t <= BEAM_MAX).then(|| add(origin, mul(dir, t)))
}

/// CMP-06 (r106): the screen's row of the table (the bound mesh's path and the hit shape's vertex count must both be
/// a row's), and what was read of the screen, for the start line.
fn read_row(screen: &Handle) -> (Option<&'static ScreenMap>, Option<cvr_rig::vrik::world_touch::ScreenShape>) {
    // SAFETY: the screen's component, held (or null); the game's main thread.
    let facts = unsafe { cvr_rig::vrik::world_touch::screen_shape(screen) };
    let (vertices, mesh) = facts.as_ref().map_or((0, 0), |f| (f.vertices, f.mesh));
    (screen_map(&cvr_input::screen_maps::SCREEN_MAPS, mesh, vertices), facts)
}
/// CMP-07 (r106): a row for the lines.
fn map_text(map: Option<&ScreenMap>) -> String {
    match map {
        None => "none (not in the table: the cursor as the game picks it)".to_string(),
        Some(m) if m.same() => format!("{} (the picture is where the hit shape says: the cursor as the game picks it)", m.name),
        Some(m) => format!(
            "{} (u {:.5} {:.5}, v {:.5} {:.5}: the cursor written at the drawn picture's place (CMP-06))",
            m.name, m.u[0], m.u[1], m.v[0], m.v[1]
        ),
    }
}
fn v3_text(a: V3) -> String {
    format!("({:.3}, {:.3}, {:.3})", a[0], a[1], a[2])
}
/// CMP-07 (r106): a sample for the lines.
fn sample_text(x: &Sample) -> String {
    format!(
        "{} pick, ray from {} at {} along {}, contact {}, hit uv ({:.4}, {:.4}), cursor picked ({:.1}, {:.1}) written ({:.1}, {:.1}) of {:.0} x {:.0}, map {}",
        if x.mesh { "mesh" } else { "plane" },
        if x.scene { "the game's camera" } else { "the arms" },
        v3_text(x.origin),
        v3_text(x.dir),
        x.contact.map_or_else(|| "on the plane (the planar picker)".to_string(), v3_text),
        x.uv[0],
        x.uv[1],
        x.picked[0],
        x.picked[1],
        x.written[0],
        x.written[1],
        x.size[0],
        x.size[1],
        x.map.map_or("none", |m| m.name)
    )
}
/// CMP-07 (r106): the cursor's detour's last refusal (keypad.rs's pointer_counts), for the lines.
fn refusal_text(why: u64) -> &'static str {
    match why {
        0 => "none",
        1 => "the tester had another device selected",
        2 => "the tester was not the screen's layer's",
        3 => "the window was gone or hidden",
        _ => "of another kind",
    }
}
/// CMP-07 (r106): the picture's corners in the world for DEBUG's line: the row's corners (the mesh's own axes) by
/// the bound mesh's visualScale and its place, as the mesh picker places the hit shape.
fn corners_text(screen: &Handle, map: Option<&ScreenMap>) -> String {
    let Some(map) = map else { return "no row".to_string() };
    // SAFETY: the screen's component, held; the game's main thread.
    let mesh = unsafe { cvr_rig::vrik::world_touch::bound_mesh(screen) };
    if mesh.is_null() {
        return "no bound mesh".to_string();
    }
    let Ok(l2w) = m::<[[f32; 4]; 4]>(&mesh, "GetLocalToWorld", &[]) else { return "the bound mesh's place not read".to_string() };
    // SAFETY: the bound component, held; its visualScale, a Vector3.
    let scale = unsafe { property_of_kind(mesh.instance, "visualScale", RttiKind::Class as u8).map_or([1.0f32; 3], |p| *(p as *const [f32; 3])) };
    let row = |i: usize| -> V3 { [f64::from(l2w[i][0]), f64::from(l2w[i][1]), f64::from(l2w[i][2])] };
    let world = |c: &[f32; 3]| -> V3 {
        let mut at = row(3);
        for k in 0..3 {
            at = add(at, mul(row(k), f64::from(c[k] * scale[k])));
        }
        at
    };
    let c = &map.corners;
    format!(
        "top left {}, top right {}, bottom left {}, bottom right {}",
        v3_text(world(&c[0])),
        v3_text(world(&c[1])),
        v3_text(world(&c[2])),
        v3_text(world(&c[3]))
    )
}

/// The pointer off: the report taken back at once (no record written, no X added, no trigger taken from the next
/// query and poll on), no hand live for Reach, the beam hidden.
fn pointer_off(s: &mut State) {
    cvr_rig::vrik::keypad::pointer_clear();
    LIVE_HAND.store(0, Ordering::Relaxed);
    if s.beam_open {
        s.beams.set(1, false, None, None, None);
        s.beams.set(2, false, None, None, None);
    }
}
/// CMP-04: the screen kept painted (0: none), told again every tick it is wanted (the surface's detour drops a keep
/// that was not told again for a second).
fn keep(s: &mut State, screen: &Handle) {
    let asked = KEEP_ASKED.load(Ordering::Relaxed);
    let want = if !screen.is_null() && asked != 0 && now_ms().saturating_sub(asked) <= KEEP_MS { screen.instance as usize } else { 0 };
    if want == 0 && s.kept == 0 {
        return;
    }
    let ready = cvr_rig::vrik::menu_surface::keep_painted(want);
    let now = if ready { want } else { 0 };
    if want != 0 && !ready && !s.keep_said {
        s.keep_said = true;
        log!("[VRComputerPointer] the menu surface's hooks are not in on this game build: the computer's screen is not kept painted (CMP-04) (from Rust)\n");
    }
    if now != s.kept {
        if now != 0 {
            s.kept_then = cvr_rig::vrik::menu_surface::kept_updates();
            cvr_host::vlog!("[VRComputerPointer] this computer's screen is kept painted at its finest level while the script asks (CMP-04) (from Rust)\n");
        } else {
            let held = cvr_rig::vrik::menu_surface::kept_updates().saturating_sub(s.kept_then);
            s.held += held;
            cvr_host::vlog!("[VRComputerPointer] the computer's screen is the game's to paint again: {held} update(s) were held (CMP-04) (from Rust)\n");
        }
        s.kept = now;
    }
}
/// A use begins: its counts from zero. CMP-07 (r106): its start line, written without DEBUG, for every use.
fn begin_use(s: &mut State, used: &Used) {
    s.device = Some(used.device);
    s.uses += 1;
    (s.lit, s.on_screen) = (0, 0);
    (s.cursor_said, s.layer_said, s.laser_said) = (false, false, false);
    REACH_SAID.store(s.uses > 20, Ordering::Relaxed);
    let (writes, _, clicks) = cvr_rig::vrik::keypad::pointer_counts();
    (s.writes_then, s.clicks_then) = (writes, clicks);
    s.reach = BEAM_OFF;
    (s.first, s.last) = (None, None);
    (s.from_arms, s.from_camera, s.mesh_picks, s.plane_picks, s.moved) = (0, 0, 0, 0, 0);
    (s.most_moved, s.said_at, s.held, s.why) = (0.0, -1.0, 0, 0);
    let screen = screen_of(&used.owner);
    let (row, facts) = read_row(&screen);
    s.row = Some((screen.instance as usize, row));
    // SAFETY: the device's entity, held; its class.
    let class = unsafe { red4ext_abi::rtti::object_class(used.owner.instance) }.map_or("", |k| k.class_name().text());
    let screen_said = match (&facts, screen.is_null()) {
        (_, true) => "none (no world widget component terminalui)".to_string(),
        (None, false) => "terminalui, not read (the screen picker's hook is not in)".to_string(),
        (Some(f), false) => format!(
            "terminalui, {}, bound to {} mesh {:#018X}{}, row {}, window {:.0} x {:.0}, maxInteractionDistance {:.2} with its override {}, picking limit {}",
            if f.shaped { format!("hit shape {} vertices", f.vertices) } else { "no mesh hit shape (the planar picker's)".to_string() },
            if f.bound.is_empty() { "nothing" } else { f.bound },
            f.mesh,
            if f.mesh == 0 && !f.mesh_type.is_empty() { format!(" (its mesh is a {}, not read)", f.mesh_type) } else { String::new() },
            map_text(row),
            f.window[0],
            f.window[1],
            f.max_distance,
            if f.max_override { "on" } else { "off" },
            if f.limit > 0.0 { format!("{:.2} m", f.limit) } else { "the picker's 2.5 m".to_string() }
        ),
    };
    let fresh = sp::view_world().is_some();
    log!(
        "[VRComputerPointer] a computer is in use ({}): the hand's ray is its pointer{}; device {} {}; screen {}; scene tier {}; view fresh {}, ray source: {}; menu mode {} (CMP-07) (from Rust)\n",
        s.uses,
        if SWITCH.load(Ordering::Relaxed) { "" } else { " -- switched off by the script, the head's cursor as before" },
        class,
        used.device,
        screen_said,
        used.tier,
        if fresh { "yes" } else { "no" },
        if fresh {
            "the view pose is written: the arms' ray"
        } else {
            "the view pose is not written (a scene): the controller's ray on the game's camera, from the knuckle (CMP-05)"
        },
        facts.as_ref().map_or(-1, |f| f.menu_mode)
    );
}
/// The use is over (or was none): the pointer off, the beam's entities deleted, nothing kept.
fn end_use(s: &mut State) {
    pointer_off(s);
    if s.beam_open {
        s.beams.close();
        s.beam_open = false;
    }
    if s.kept != 0 {
        keep(s, &Handle::null());
    }
    if s.device.take().is_some() {
        let (writes, why, clicks) = cvr_rig::vrik::keypad::pointer_counts();
        let why = if why != 0 { why } else { s.why };
        log!(
            "[VRComputerPointer] the computer's use ended: the laser was on for {} frame(s), {} on the screen; {} cursor answer(s) written{}; {} trigger click(s) (CMP-03); {} screen update(s) held painted (CMP-04); the ray {} frame(s) from the arms, {} from the game's camera (CMP-05); {} mesh pick(s), {} plane pick(s), {} cursor(s) moved to the drawn picture's place, the largest by {:.1} px, row {} (CMP-06); first on the screen: {}; last on the screen: {} (CMP-07) (from Rust)\n",
            s.lit,
            s.on_screen,
            writes.saturating_sub(s.writes_then),
            match why {
                1 => ", the last one refused: the tester had another device selected",
                2 => ", the last one refused: the tester was not the screen's layer's",
                3 => ", the last one refused: the window was gone or hidden",
                _ => "",
            },
            clicks.saturating_sub(s.clicks_then),
            s.held,
            s.from_arms,
            s.from_camera,
            s.mesh_picks,
            s.plane_picks,
            s.moved,
            s.most_moved,
            s.row.and_then(|(_, row)| row).map_or("none", |m| m.name),
            s.first.as_ref().map_or_else(|| "none".to_string(), sample_text),
            s.last.as_ref().map_or_else(|| "none".to_string(), sample_text)
        );
    }
    s.face = None;
    s.row = None;
    s.point_error = None;
}

/// CMP-01..03 for this frame: the report, the beam and the live hand, or the pointer off.
fn point(s: &mut State, used: &Used, screen: &Handle) -> R<()> {
    // the two hook chains the pointer stands on: the tester's query (the cursor) and the picker's contact (the pick)
    let ready = cvr_rig::vrik::keypad::pointer_ready() && cvr_rig::vrik::world_touch::ray_pick_ready();
    if !ready && !s.hooks_said {
        s.hooks_said = true;
        log!("[VRComputerPointer] the cursor's hook or the screen picker's is not in on this game build: no hand pointer, the head's cursor as before (CMP-01) (from Rust)\n");
    }
    let able = ready && SWITCH.load(Ordering::Relaxed) && !screen.is_null() && !cvr_rig::vrik::keypad::keypad_input_active();
    let Some((hand, origin, dir, camera)) = able.then(hand_ray).flatten() else {
        pointer_off(s);
        return Ok(());
    };
    let face = match s.face {
        Some((of, face)) if of == screen.instance as usize => face,
        _ => {
            let face = face_of(screen)?;
            s.face = Some((screen.instance as usize, face));
            face
        }
    };
    let mut pick = pick(screen, origin, dir, &face)?;
    // CMP-06 (r106): the cursor written is the drawn picture's place at the contact, by the row of the screen's mesh
    // (the mesh picker's picks only: the planar picker has no hit shape); the pick as it was, for the lines
    let row = match s.row {
        Some((of, row)) if of == screen.instance as usize => row,
        _ => {
            let row = read_row(screen).0;
            s.row = Some((screen.instance as usize, row));
            row
        }
    };
    let seen = pick.as_mut().map(|p| {
        let placed = picture_cursor(if p.mesh { row } else { None }, p.cursor, p.local, p.size, p.scale, p.mirrored);
        let picked = p.cursor;
        if placed.moved {
            (p.cursor, p.local) = (placed.cursor, placed.local);
        }
        (picked, placed, p.mesh, p.size, p.point)
    });
    let root = h(&used.controller, "GetRootWidget", &[])?;
    // SAFETY: the game's main thread; the root held for the call.
    let answer = unsafe { cvr_rig::vrik::keypad::pointer_report(used.device, &root, pick.as_ref()) };
    if answer == -2 {
        pointer_off(s);
        return Ok(());
    }
    // THE POINTER IS LIVE from here: reported (the merge's click and Reach go by that report), the beam shown.
    LIVE_HAND.store(hand as u8, Ordering::Relaxed);
    s.lit += 1;
    if camera.is_some() {
        s.from_camera += 1;
    } else {
        s.from_arms += 1;
    }
    let mut sample = None;
    if let Some((picked, placed, mesh, size, contact)) = seen {
        // CMP-07 (r106): this frame's pick, for DEBUG's line, and on the screen for the use's end line
        let x = Sample {
            scene: camera.is_some(),
            mesh,
            map: if mesh { row } else { None },
            origin,
            dir,
            contact: contact.map(|q| [f64::from(q[0]), f64::from(q[1]), f64::from(q[2])]),
            uv: placed.uv,
            size,
            picked,
            written: placed.cursor,
        };
        if answer == 1 {
            if mesh {
                s.mesh_picks += 1;
            } else {
                s.plane_picks += 1;
            }
            if placed.moved {
                s.moved += 1;
                let by = ((placed.cursor[0] - picked[0]).powi(2) + (placed.cursor[1] - picked[1]).powi(2)).sqrt();
                if by.is_finite() && by > s.most_moved {
                    s.most_moved = by;
                }
            }
            if s.first.is_none() {
                s.first = Some(x);
            }
            s.last = Some(x);
        }
        sample = Some(x);
    }
    if cvr_host::log::verbose() && s.time - s.said_at >= 1.0 {
        s.said_at = s.time;
        // the detour's last refusal since this line was last written (read and cleared; kept for the end line)
        let (_, why, _) = cvr_rig::vrik::keypad::pointer_counts();
        if why != 0 {
            s.why = why;
        }
        cvr_host::vlog!(
            "[VRComputerPointer] each second (DEBUG): answer {}, the refusal since the last line {}; {}; row {}; the picture's corners in the world: {} (CMP-07) (from Rust)\n",
            answer,
            refusal_text(why),
            sample.as_ref().map_or_else(
                || format!("no pick: ray from {} at {} along {}, beside the screen", if camera.is_some() { "the game's camera" } else { "the arms" }, v3_text(origin), v3_text(dir)),
                sample_text
            ),
            map_text(row),
            corners_text(screen, row)
        );
    }
    if answer == 1 {
        s.on_screen += 1;
        if !s.cursor_said && s.uses <= 20 {
            s.cursor_said = true;
            let at = pick.as_ref().map_or([0.0; 2], |p| p.cursor);
            cvr_host::vlog!(
                "[VRComputerPointer] the {} hand's ray is the cursor on this computer's screen, at {:.0}, {:.0} of its window (CMP-01) (from Rust)\n",
                if hand == 1 { "left" } else { "right" },
                at[0],
                at[1]
            );
        }
    } else if answer == -1 && !s.layer_said {
        s.layer_said = true;
        log!("[VRComputerPointer] the screen's window is on no world layer: the hand's ray cannot be its cursor here (CMP-01) (from Rust)\n");
    }
    let end = match &pick {
        Some(p) => match p.point {
            Some(q) => {
                let q: V3 = [f64::from(q[0]), f64::from(q[1]), f64::from(q[2])];
                let l = dot(sub(q, origin), sub(q, origin)).sqrt();
                if l.is_finite() {
                    s.reach = l.clamp(0.05, BEAM_MAX);
                }
                q
            }
            None => plane_end(screen, origin, dir).unwrap_or_else(|| add(origin, mul(dir, s.reach))),
        },
        None => add(origin, mul(dir, BEAM_OFF)),
    };
    if !s.beam_open || s.time - s.opened_at > 0.5 {
        if !s.beam_open {
            // a beam a load left behind (no handle is kept across a teardown, the spawner's entities outlive it)
            sp::clear(BEAM_TAG);
        }
        s.beams.open_long([origin[0], origin[1], origin[2] - 40.0], BEAM_MAX, Some(BEAM_LOOK));
        (s.beam_open, s.opened_at) = (true, s.time);
    }
    let eye = sp::view_world().map(|(at, _)| at).or(camera);
    s.beams.set(1, true, Some(origin), Some(end), eye);
    s.beams.set(2, false, None, None, None);
    if !s.laser_said && s.uses <= 20 {
        s.laser_said = true;
        cvr_host::vlog!("[VRComputerPointer] the white laser is on, from the {} hand (CMP-02) (from Rust)\n", if hand == 1 { "left" } else { "right" });
    }
    Ok(())
}

/// One tick's work: the computer in use, its screen kept if asked, the pointer.
fn frame(s: &mut State) -> R<()> {
    let Some(used) = resolve()? else {
        end_use(s);
        return Ok(());
    };
    if s.device != Some(used.device) {
        end_use(s);
        begin_use(s, &used);
    }
    let screen = screen_of(&used.owner);
    // CMP-04 first and by itself: the pointer's state, and a failure of the pointer, do not reach it
    keep(s, &screen);
    if let Err(e) = point(s, &used, &screen) {
        pointer_off(s);
        if s.point_error.as_deref() != Some(e.as_str()) {
            log!("[VRComputerPointer] {e}: no hand pointer on this computer until it answers (from Rust)\n");
        }
        s.point_error = Some(e);
    } else if s.point_error.take().is_some() {
        log!("[VRComputerPointer] pointing again (from Rust)\n");
    }
    Ok(())
}

/// Every frame in a use, every 50 ms between uses (a tick of no time counts as 50 ms).
pub(in crate::mechanics) fn tick(dt: f32) {
    let mut guard = STATE.lock().unwrap_or_else(|p| p.into_inner());
    let s = guard.get_or_insert_with(new_state);
    let step = f64::from(dt);
    let step = if step > 0.0 { step } else { 0.05 };
    s.time += step;
    s.elapsed += step;
    if s.device.is_none() && s.elapsed < 0.05 {
        return;
    }
    s.elapsed = 0.0;
    match frame(s) {
        Ok(()) => {
            if s.error.take().is_some() {
                log!("[VRComputerPointer] resolving again (from Rust)\n");
            }
            if REPORTED.first() {
                cvr_host::vlog!(
                    "[mechanics] computer pointer: resolved from Rust (in use={} switch={} hooks={})\n",
                    s.device.is_some(),
                    SWITCH.load(Ordering::Relaxed),
                    cvr_rig::vrik::keypad::pointer_ready() && cvr_rig::vrik::world_touch::ray_pick_ready()
                );
            }
        }
        Err(e) => {
            end_use(s);
            if s.error.as_deref() != Some(e.as_str()) {
                log!("[VRComputerPointer] {e}: no computer found in use until it resolves (from Rust)\n");
            }
            s.error = Some(e);
        }
    }
}

/// CMP-03: the hand (1 left, 2 right) whose ray is a computer's pointer now, 0 none: the tick's hand while the
/// pointer's own report is fresh (keypad.rs's pointer_state: what the merge's click goes by, made in the tick that
/// shows the beam). Reach reads it for the trigger of that hand.
pub(in crate::mechanics) fn live_hand() -> usize {
    let hand = if cvr_rig::vrik::keypad::pointer_state().0 { usize::from(LIVE_HAND.load(Ordering::Relaxed)) } else { 0 };
    if hand != 0 && !REACH_SAID.swap(true, Ordering::Relaxed) {
        cvr_host::vlog!("[VRComputerPointer] Reach reads the pointing hand's trigger as 0 while the laser is on: no loot laser from it, nothing chosen by it (CMP-03) (from Rust)\n");
    }
    hand
}

/// VRComputerPointer(on)'s work: the switch; true when the pointer is on and its hooks are in.
pub(in crate::mechanics) fn switch(on: bool) -> bool {
    let was = SWITCH.swap(on, Ordering::Relaxed);
    if !SWITCH_SET.swap(true, Ordering::Relaxed) || was != on {
        log!(
            "[VRComputerPointer] the script set the computer pointer {} (VRComputerPointer) (from Rust)\n",
            if on { "on: the hand's ray is the cursor, the trigger the click" } else { "off: the head's cursor, as before" }
        );
    }
    on && cvr_rig::vrik::keypad::pointer_ready() && cvr_rig::vrik::world_touch::ray_pick_ready()
}
/// VRComputerScreenKeep(on)'s work: the script asks for the screen of the computer in use to be kept painted (for
/// the next second), or takes the asking back; true when it asks and the menu surface's hooks are in.
pub(in crate::mechanics) fn ask_keep(on: bool) -> bool {
    KEEP_ASKED.store(if on { now_ms() } else { 0 }, Ordering::Relaxed);
    on && cvr_rig::vrik::menu_surface::keep_ready()
}

/// A world teardown (LOAD-01): the beam's handles dropped without a call into the game, the report and the keep
/// taken back. The beam's entities, if a use was cut off, are deleted when the next use opens its beam.
pub(in crate::mechanics) fn detach() {
    cvr_rig::vrik::keypad::pointer_clear();
    LIVE_HAND.store(0, Ordering::Relaxed);
    cvr_rig::vrik::menu_surface::keep_painted(0);
    let old = STATE.lock().unwrap_or_else(|p| p.into_inner()).take();
    drop(old);
}
/// The game's exit: as a teardown.
pub(in crate::mechanics) fn shutdown() {
    detach();
}
