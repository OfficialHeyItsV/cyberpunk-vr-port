//! SHD-03, SHD-04, SHD-05 (our r29-r32, 2026-11-21): a data shard goes in at the neck before it is read. Our two Lua
//! halves, one module now: the HUD half of CyberpunkVRPort_Stereo modules/hud_panel.lua (THE SHARD GOES IN AT THE NECK
//! BEFORE IT IS READ, AND ONLY THEN IS THE WORLD HELD) and the hand half of CyberpunkVRPort_Reach modules/world.lua (A
//! DATA SHARD IS SLOTTED BEFORE IT IS READ; THE HAND HOLDS IT; IN ON A PRESS AT THE PORT). They talked through M.hold's
//! ask table ("shard", "shard-reading", "shard-done"); here they share this module's state.
//!
//! The hand a shard is in is claimed (cvr-rig hand_claim: reach.rs and the physics hands leave it alone), and while the
//! page is read both are. A claim is a lease shared by everything that claims a hand, so it is never given back here: it
//! lapses LEASE_MS after the last frame that renewed it.
//!
//! SHD-02 (our r28): no blur. The shard's own pause asks for the game's background blur (PopupStateUtils.
//! SetBackgroundBlur, UI_System.CircularBlurEnabled), which sets a popup off from the world behind it on a screen; in
//! the headset it blurs the world itself ("when reading a data shard, the whole world goes fuzzy"). While our shard's
//! flow runs the blur is put off, looked at ten times a second should the game put it back on; the game's own close
//! puts it off, as it always does.
//!
//! Switch files, as before beside the mods' init.lua, now in the plugin's lua\ folder (where cet_migration.rs moves a
//! CET install's; the old port's own lua\ folder is not read), read once: CyberpunkVRPort_Stereo\shard_off.txt (the
//! shards left to the game), shard_insert_off.txt (no shard in the hand: opened at once, the world held),
//! shard_game_pause.txt (the game's own pause instead of the hold).
use super::belt::{qmul, qrot, Q};
use super::lobby_rtti::{self as rt, Val, A};
use super::lobby_spawn::{self as sp, add, dot, mul, sub, V3};
use crate::script_call::Value;
use crate::script_classes::{ClassDef, Method, CB};
use crate::script_hooks::{Call, Kind, Sig};
use cvr_host::log;
use red4ext_abi::cname::CName;
use red4ext_abi::handle::{Handle, WeakHandle};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

const CLASS: &str = "ShardNotificationController";
const SWITCH_OFF: &str = "CyberpunkVRPort_Stereo\\shard_off.txt";
const SWITCH_INSERT_OFF: &str = "CyberpunkVRPort_Stereo\\shard_insert_off.txt";
const SWITCH_GAME_PAUSE: &str = "CyberpunkVRPort_Stereo\\shard_game_pause.txt";
/// SHD-07: weapons left drawn, as before r40 (world.lua's own switch, beside the Reach mod's init.lua).
const SWITCH_HOLSTER_OFF: &str = "CyberpunkVRPort_Reach\\shard_holster_off.txt";
const HOLSTER_AGAIN: f64 = 1.0;
const HOLSTER_WAIT: f64 = 2.5;
/// The hold (hud_panel.lua HOLD_PROFILE, HOLD_REASON): the car list's TweakDB profile, under this module's own reason;
/// looked at HOLD_FIRST s after it is put on, then every HOLD_EVERY s, and put on again should it have gone.
const HOLD_PROFILE: &str = "timeSystem.radialMenu.";
const HOLD_REASON: &std::ffi::CStr = c"VRShardRead";
const HOLD_FIRST: f64 = 0.25;
const HOLD_EVERY: f64 = 0.1;
const MODAL_STATE: &str = "inkModalPopupState";
/// THE SOUND OF A SHARD GOING IN (r30): the car list's as it sends for the car, else the VR menu's open sound.
const SUMMON_WIDGET: &str = "Holocall";
const SUMMON_EVENT: &str = "OnHangUp";
const OPEN_WAV: &str = "CyberpunkVRPort_Menu/sounds/open.wav";
/// The shard in the hand (world.lua SHARD_*): the lobby's engrams, in turn.
const ENT: &str = "vrport\\engram\\vr_engram_";
const LOOKS: [&str; 4] = ["default", "b", "c", "d"];
const TAG: &str = "VRReachShard";
const HALF: V3 = [0.011, 0.0232, 0.002];
/// The ports (r32: 2 cm lower and 2 cm wider than r30's), not before the face; at one within PORT_NEAR (BY_HAND more
/// with no shard in the hand), armed once away from both by PORT_LEAVE.
const EAR_SIDE: f64 = 0.075;
const EAR_BACK: f64 = 0.07;
const EAR_DROP: f64 = 0.06;
const FACE: f64 = 0.03;
const PORT_NEAR: f64 = 0.14;
const PORT_LEAVE: f64 = 0.18;
const BY_HAND: f64 = 0.03;
const MIN_HOLD: f64 = 0.35;
const SPAWN_WAIT: f64 = 1.5;
const TOOK: f64 = 3.0;
const GRASP_IN: f64 = 0.12;
const GRASP_OUT: f64 = 0.18;
/// The pulses (VRHapticEvent kinds): at a port the bullet block's knock, the press there the bullet deflect's ping, its
/// release -- the shard going in -- a grenade pin's snap.
const PULSE: i32 = 12;
const PRESS: i32 = 13;
const CLICK: i32 = 2;
/// s after the take: the body's collisions and queries asked off once more, on the slot by then.
const QUIET_AGAIN: f64 = 0.25;
/// s after the take within which a port hold that came with the fingers is the grasp counted as one.
const GRASP_HOLDS_WITHIN: f64 = 0.5;
const SAYS: u32 = 80;
/// The controller's buttons as reach.rs reads them (VRMenuPointer's origin w the trigger, its end w the grip).
const GRIP_ON: f64 = 0.65;
const GRIP_OFF: f64 = 0.35;
const TRIG_ON: f64 = 0.6;
const TRIG_OFF: f64 = 0.3;
const ITEM: &str = "item";
const SLOTS: &str = "ItemAttachmentSlots";
const HAND_SLOT: [&str; 2] = ["WeaponLeft", "WeaponRight"];
const POPUP_WENT: &str = "the shard's popup went without closing";
/// SHD-06: the presses listened for while a page is read, their way (-1 up, 1 down) and what they are.
const SWITCH_SCROLL_OFF: &str = "CyberpunkVRPort_Stereo\\shard_scroll_off.txt";
const SCROLL_NAMES: [(&str, f64, &str); 6] = [
    ("popup_moveUp", -1.0, "the D-pad up"),
    ("popup_moveDown", 1.0, "the D-pad down"),
    ("popup_moveUp_left_stick_up", -1.0, "the left stick up"),
    ("popup_moveUp_left_stick_down", 1.0, "the left stick down"),
    ("UI_MoveUp", -1.0, "the D-pad up"),
    ("UI_MoveDown", 1.0, "the D-pad down"),
];
/// A press's step (of the box), the held repeats' speed (boxes a second), the ease, two names for one push, when the
/// controller's work is looked at, when a box not found is looked for again; the step's fraction of the text when the
/// box does not say how high the text is (as if three and a half boxes high); the presses heard said at most so often.
const SCROLL_STEP: f64 = 0.2;
const SCROLL_SPEED: f64 = 0.7;
const SCROLL_EASE: f64 = 0.1;
const SCROLL_SAME: f64 = 0.05;
const SCROLL_CHECK: f64 = 0.3;
const SCROLL_RETRY: f64 = 0.5;
const SCROLL_GUESS: f64 = 0.4;
const SCROLL_SEEN: usize = 16;
const LISTENER: &str = "VRShardScrollListener";
/// SHD-02: how often the blur is looked at while a shard's flow runs (hud_panel.lua carWatch, ten times a second).
const BLUR_EVERY: f64 = 0.1;

/// What of ours is up, for the hooks that must not wait on STATE: 0 nothing, 1 a shard kept out of sight, 2 one shown
/// or the world held for one.
static OURS: AtomicU8 = AtomicU8::new(0);
/// A close the hooks could not do because the tick held STATE (a call of ours into the game that closed the popup):
/// its pause let go, or the controller (its address) uninitialized; done at the next tick.
static CLOSE_PENDING: AtomicBool = AtomicBool::new(false);
static GONE_PENDING: AtomicUsize = AtomicUsize::new(0);
/// The hand (1 left, 2 right) a shard is in with nothing in its weapon slot, 0 for none: reach.rs does not count it as
/// a gun drawn (world.lua frame, r49).
static ONLY_IN: AtomicUsize = AtomicUsize::new(0);
static INSTALLED: AtomicBool = AtomicBool::new(false);
/// SHD-01: the shard waiting or being read (its number this session, 0 for none), for hud_panel.rs's page in the hand;
/// and that page gone back where the game shows it, over the world (its blur given back at the next look).
static WAIT_N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static BLUR_BACK: AtomicBool = AtomicBool::new(false);

struct Mode {
    insert: bool,
    hold: bool,
    holster: bool,
    scroll: bool,
}
/// The popup waiting for the neck or being read (hud_panel.lua `wait`).
struct Wait {
    this: WeakHandle,
    since: f64,
    revealed: bool,
    /// SHD-06: which shard of the session it is (its scroll is its own)
    n: u32,
}
/// The hold on the world for it (hud_panel.lua `held`): the time held, else the game paused through `requests`.
struct Held {
    reason: u64,
    dil: f64,
    pdil: f64,
    dur: f64,
    ease_in: u64,
    ease_out: u64,
    time: bool,
    requests: Option<Handle>,
    context: bool,
    visual: bool,
    check_at: f64,
    again: u32,
}
#[derive(Clone, Copy, PartialEq)]
enum St {
    Asked,
    /// SHD-07: a weapon drawn in the weapon hand being put away first
    Holstering,
    Holding,
    Inserted,
    Skipped,
    Reading,
}
/// The spawned shard (world.lua Z.prop).
struct Prop {
    id: u64,
    since: f64,
    entity: Handle,
    body: Handle,
    held: bool,
    held_at: f64,
    port_before: bool,
    seated: bool,
    attached: bool,
    why: Option<&'static str>,
    lp: V3,
    lq: Q,
    masked: bool,
    hidden: bool,
    quiet_again: bool,
}
/// The shard asked for (world.lua S.shard).
struct Shard {
    state: St,
    hand: usize,
    since: f64,
    armed: bool,
    nearest: Option<f64>,
    reach: f64,
    at_port: bool,
    port_at: f64,
    port_side: &'static str,
    press: Option<&'static str>,
    press_at: f64,
    prop: Option<Prop>,
    /// SHD-07: put away tried, when and from which hand, a blade's ("melee") or a gun's ("ranged"), asked again; the
    /// hand it was put away from
    holster_tried: bool,
    holster_at: f64,
    holster_hand: usize,
    holster_kind: &'static str,
    holster_again: bool,
    holstered: Option<usize>,
}
impl Shard {
    fn new(state: St, time: f64) -> Shard {
        Shard {
            state,
            hand: 0,
            since: time,
            armed: false,
            nearest: None,
            reach: PORT_NEAR,
            at_port: false,
            port_at: time,
            port_side: "?",
            press: None,
            press_at: time,
            prop: None,
            holster_tried: false,
            holster_at: time,
            holster_hand: 0,
            holster_kind: "",
            holster_again: false,
            holstered: None,
        }
    }
}
/// A hand as world.lua's hands() read it: the palm, the buttons with this frame's and the last, and what it holds.
#[derive(Clone, Copy, Default)]
struct Hand {
    pos: Option<V3>,
    grip: bool,
    grip_prev: bool,
    trigger: bool,
    trigger_prev: bool,
    busy: bool,
    port: bool,
    slot: bool,
}
/// The fingers on the shard (world.lua S.grasp).
struct Grasp {
    hand: usize,
    blend: f64,
    target: f64,
    at: f64,
}
struct State {
    time: f64,
    mode: Mode,
    wait: Option<Wait>,
    held: Option<Held>,
    shard: Option<Shard>,
    hands: [Hand; 2],
    grasp: Option<Grasp>,
    shards: u32,
    says: u32,
    /// The plugin counted the fingers on the shard as the hand holding something: only an item in the slot moves it.
    grasp_holds: bool,
    /// When this module last claimed each hand: a claim within the lease is ours, not another's.
    claimed: [Option<Instant>; 2],
    /// SHD-02: when the blur is next looked at, whether that is this shard's first look, how often the game put it back
    /// on for this shard, and whether it could not be changed (said once).
    blur_at: f64,
    blur_first: bool,
    blur_again: u32,
    blur_failed: bool,
    /// SHD-06: the page's scroll, and the presses already said (name, kind)
    scroll: Option<Scroll>,
    scroll_seen: Vec<(u64, i64)>,
    /// SHD-01: this shard's flow put the blur off (it was on), and its page went back over the world: the blur given
    /// back, and left to the game for this shard.
    blur_changed: bool,
    blur_given: bool,
}
/// SHD-06: the page being read (hud_panel.lua `scroll`): its scroll box and controller (and the widgets they are on),
/// our listener and the player it listens to, the last step each way, the steps by what moved them, where the text is,
/// is going and began, and the looks still to come.
struct Scroll {
    wait: u32,
    ctrl: Handle,
    ctrl_at: String,
    area: Handle,
    area_at: String,
    listener: Handle,
    player: Handle,
    listened: u32,
    last: [Option<(f64, u64)>; 2],
    by: Vec<(&'static str, u32)>,
    steps: u32,
    pos: f64,
    target: f64,
    from: f64,
    at: f64,
    retry_at: Option<f64>,
    check_at: Option<f64>,
    checked: bool,
    box_only: bool,
    fits: bool,
    guessed: bool,
    ended: bool,
}
impl State {
    fn new() -> State {
        State {
            time: 0.0,
            mode: Mode { insert: true, hold: true, holster: true, scroll: true },
            wait: None,
            held: None,
            shard: None,
            hands: [Hand::default(); 2],
            grasp: None,
            shards: 0,
            says: 0,
            grasp_holds: false,
            claimed: [None, None],
            blur_at: 0.0,
            blur_first: false,
            blur_again: 0,
            blur_failed: false,
            scroll: None,
            scroll_seen: Vec::new(),
            blur_changed: false,
            blur_given: false,
        }
    }
}
// SAFETY: the handles are made, used and dropped on the game's main thread, where the mechanics tick and the hooked
// script functions run.
unsafe impl Send for State {}
static STATE: Mutex<Option<State>> = Mutex::new(None);

fn hud_log(text: &str) {
    log!("[VRHudPanel] data shard: {text} (from Rust)\n");
}
fn say(s: &mut State, text: &str) {
    s.says += 1;
    if s.says <= SAYS {
        log!("[VRReach] data shard: {text}{} (from Rust)\n", if s.says == SAYS { " (no more lines on shards this session)" } else { "" });
    }
}
fn side(hand: usize) -> &'static str {
    if hand == 1 {
        "left"
    } else {
        "right"
    }
}
fn switch(name: &str) -> bool {
    std::fs::File::open(cvr_host::paths::file(cvr_host::paths::Folder::Lua, name)).is_ok()
}
fn len(v: V3) -> f64 {
    dot(v, v).sqrt()
}
fn name(text: &str) -> A<'static> {
    A::Name(CName::hashed(text).0)
}
fn modal() -> A<'static> {
    A::N(super::menu_rt::ev("UIGameContext", "ModalPopup"))
}
fn weapon_hand() -> usize {
    if super::belt::left_handed() {
        1
    } else {
        2
    }
}

// ---------------------------------------------------------------- the hold on the world (hud_panel.lua worldHold)
/// A flat of the hold's profile: a Float as a number, a CName as its value.
fn flat_float(key: &str) -> Option<f64> {
    let db = red4ext_abi::tweakdb::get();
    let (ty, value) = (!db.is_null()).then(|| crate::tweak_records::flat(db, red4ext_abi::tweakdbid::from_name(&format!("{HOLD_PROFILE}{key}")))).flatten()?;
    // SAFETY: a Float flat's value.
    (crate::tweak_records::type_name(ty) == "Float").then(|| f64::from(unsafe { *(value as *const f32) }))
}
fn flat_name(key: &str) -> Option<u64> {
    let db = red4ext_abi::tweakdb::get();
    let (ty, value) = (!db.is_null()).then(|| crate::tweak_records::flat(db, red4ext_abi::tweakdbid::from_name(&format!("{HOLD_PROFILE}{key}")))).flatten()?;
    // SAFETY: a CName flat's value.
    (crate::tweak_records::type_name(ty) == "CName").then(|| unsafe { *(value as *const u64) })
}
/// The time held as TimeDilationHelper.SetTimeDilationWithProfile holds it; false when the time system did not take it.
fn hold_time(h: &Held) -> bool {
    let ts = super::game_system("GetTimeSystem");
    let set = rt::call(&ts, "SetTimeDilation", &[A::Name(h.reason), A::N(h.dil), A::N(h.dur), A::Name(h.ease_in), A::Name(h.ease_out)]).is_some();
    if set {
        rt::call(&ts, "SetIgnoreTimeDilationOnLocalPlayerZero", &[A::B(false)]);
        rt::call(&ts, "SetTimeDilationOnLocalPlayerZero", &[A::Name(h.reason), A::N(h.pdil), A::N(h.dur), A::Name(h.ease_in), A::Name(h.ease_out)]);
    }
    set
}
fn time_held(reason: u64) -> bool {
    rt::call(&super::game_system("GetTimeSystem"), "IsTimeDilationActive", &[A::Name(reason)]).is_some_and(|o| Val::of(&o).bool())
}
fn world_hold(s: &mut State, this: &Handle) {
    if s.held.is_some() {
        return;
    }
    let mut h = Held {
        reason: 0,
        dil: 0.0,
        pdil: 0.0,
        dur: 0.0,
        ease_in: 0,
        ease_out: 0,
        time: false,
        requests: None,
        context: false,
        visual: false,
        check_at: s.time + HOLD_FIRST,
        again: 0,
    };
    let (mut profile, mut active) = (false, false);
    if s.mode.hold {
        h.reason = CName::add(HOLD_REASON).0;
        let dil = flat_float("timeDilation");
        profile = dil.is_some();
        h.dil = dil.unwrap_or(0.0);
        h.pdil = flat_float("playerTimeDilation").unwrap_or(0.0);
        h.dur = flat_float("duration").unwrap_or(0.0);
        h.ease_in = flat_name("easeInCurve").unwrap_or(0);
        h.ease_out = flat_name("easeOutCurve").unwrap_or(0);
        h.time = hold_time(&h);
        active = h.time && time_held(h.reason);
    }
    if !h.time {
        let requests = rt::obj(this, "GetSystemRequestsHandler", &[]);
        if rt::call(&requests, "PauseGame", &[]).is_some() {
            h.requests = Some(requests);
        }
    }
    let ui = super::game_system("GetUISystem");
    h.context = rt::call(&ui, "PushGameContext", &[modal()]).is_some();
    h.visual = h.context && rt::call(&ui, "RequestNewVisualState", &[name(MODAL_STATE)]).is_some();
    if h.time {
        hud_log(&format!(
            "the world held as the car list holds it ({}: time x{:.3}, the player x{:.3}, for {}; active {active})",
            if profile { "timeSystem.radialMenu" } else { "no profile found, held still" },
            h.dil,
            h.pdil,
            if h.dur > 0.0 { format!("{:.1} s", h.dur) } else { "as long as it is up".into() }
        ));
    } else if h.requests.is_some() {
        hud_log(if s.mode.hold {
            "the game paused, as it pauses it itself (the time system would not hold it: SetTimeDilation did not run)"
        } else {
            "the game paused, as it pauses it itself (shard_game_pause.txt)"
        });
    } else {
        hud_log("the world neither held nor paused: the time system and the popup's requests handler did not answer");
    }
    s.held = Some(h);
}
/// hud_panel.lua worldRelease: the hold let go in the order it was put on.
fn world_release(s: &mut State, why: &str) {
    let Some(h) = s.held.take() else { return };
    if h.time {
        let ts = super::game_system("GetTimeSystem");
        rt::call(&ts, "UnsetTimeDilation", &[A::Name(h.reason), A::Name(h.ease_out)]);
        if rt::call(&ts, "UnsetTimeDilationOnLocalPlayerZero", &[A::Name(h.reason), A::Name(h.ease_out)]).is_none() {
            rt::call(&ts, "UnsetTimeDilationOnLocalPlayerZero", &[A::Name(h.ease_out)]);
        }
        rt::call(&ts, "RestorePreviousIgnoreTimeDilationOnLocalPlayerZero", &[]);
    }
    let ui = super::game_system("GetUISystem");
    if h.context {
        rt::call(&ui, "PopGameContext", &[modal()]);
    }
    if h.visual {
        rt::call(&ui, "RestorePreviousVisualState", &[name(MODAL_STATE)]);
    }
    if let Some(requests) = h.requests {
        rt::call(&requests, "UnpauseGame", &[]);
    }
    hud_log(&format!("the world runs again ({why})"));
    // HUD-07: the scanner's contexts the game may have left standing popped once all is quiet
    super::hud_panel::hud_fix_arm("a shard was closed");
}

// ---------------------------------------------------------------- the blur (SHD-02, hud_panel.lua shardBlur)
/// The game's background blur put off unless it is so already; true when it was on.
fn blur_off() -> Result<bool, String> {
    let defs = super::boards::defs()?;
    let def = super::boards::definition(&defs, "UI_System")?;
    let id = super::boards::field(def, "CircularBlurEnabled")?;
    let board = super::boards::system_board(def)?;
    if board.is_null() {
        return Err("no UI_System board".into());
    }
    if !super::boards::get::<bool>(&board, "GetBool", id)? {
        return Ok(false);
    }
    rt::call(&board, "SetBool", &[A::P(id.cast_const()), A::B(false)]).ok_or("SetBool failed")?;
    Ok(true)
}
/// While a shard's flow runs: the blur looked at, put off as the shard opens and again should the game put it back.
fn blur_frame(s: &mut State) {
    if s.time < s.blur_at {
        return;
    }
    s.blur_at = s.time + BLUR_EVERY;
    // SHD-01: the page gone back where the game shows it, over the world (hud_panel.lua carBack): the blur this flow
    // put off given back, and the game's for the rest of this shard
    if BLUR_BACK.swap(false, Relaxed) && !s.blur_given {
        s.blur_given = true;
        if s.blur_changed {
            match blur_on() {
                Ok(()) => hud_log("the game's background blur on again (it is over the world again)"),
                Err(e) => hud_log(&format!("the game's background blur could not be given back: {e}")),
            }
        }
    }
    if s.blur_given {
        return;
    }
    let first = std::mem::replace(&mut s.blur_first, false);
    let off = blur_off();
    s.blur_changed |= matches!(off, Ok(true)); // SHD-01
    match off {
        Ok(true) if first => hud_log("the game's background blur off (it would blur the world behind the page)"),
        Ok(true) => {
            s.blur_again += 1;
            if s.blur_again == 1 {
                hud_log("the game put its background blur back on: off again");
            }
        }
        Ok(false) => {}
        Err(e) => {
            if !s.blur_failed {
                s.blur_failed = true;
                hud_log(&format!("the game's background blur could not be changed: {e}"));
            }
        }
    }
}

/// SHD-01 (hud_panel.lua shardBlur(true)): the game's background blur on again.
fn blur_on() -> Result<(), String> {
    let defs = super::boards::defs()?;
    let def = super::boards::definition(&defs, "UI_System")?;
    let id = super::boards::field(def, "CircularBlurEnabled")?;
    let board = super::boards::system_board(def)?;
    if board.is_null() {
        return Err("no UI_System board".into());
    }
    rt::call(&board, "SetBool", &[A::P(id.cast_const()), A::B(true)]).ok_or("SetBool failed")?;
    Ok(())
}

// ---------------------------------------------------------------- the popup (hud_panel.lua shardPause, shardReveal)
/// The widget of that name under `w` (hud_panel.lua shardWidget), null for none.
fn widget_named(w: &Handle, wanted: u64, depth: u32) -> Handle {
    if depth > 8 || !super::belt::has(w, "GetNumChildren") {
        return Handle::null();
    }
    let n = rt::num(w, "GetNumChildren", &[]).unwrap_or(0.0) as i64;
    for k in 0..n.max(0) {
        let child = rt::obj(w, "GetWidgetByIndex", &[A::N(k as f64)]);
        if child.is_null() {
            continue;
        }
        if rt::call(&child, "GetName", &[]).is_some_and(|o| Val::of(&o).name_hash() == wanted) {
            return child;
        }
        let found = widget_named(&child, wanted, depth + 1);
        if !found.is_null() {
            return found;
        }
    }
    Handle::null()
}
/// What the shard shows, for the log: its title and how its text begins.
fn shard_text(this: &Handle) {
    let root = rt::obj(this, "GetRootWidget", &[]);
    let text = |n: &str| {
        let w = widget_named(&root, CName::hashed(n).0, 0);
        (!w.is_null()).then(|| rt::call(&w, "GetText", &[]).map(|o| Val::of(&o).text())).flatten()
    };
    let title = text("Title");
    let body = text("text2").or_else(|| text("text")).map(|b| b.split_whitespace().collect::<Vec<_>>().join(" "));
    hud_log(&format!(
        "its title {}; its text {}",
        title.map_or("not found".into(), |t| format!("\"{t}\"")),
        body.map_or("not found".into(), |b| format!("begins \"{}\" ({} characters)", b.chars().take(200).collect::<String>(), b.chars().count()))
    ));
}
fn summon_sound(this: &Handle) {
    if rt::call(this, "PlaySound", &[name(SUMMON_WIDGET), name(SUMMON_EVENT)]).is_some() {
        hud_log(&format!("the car-summon sound ({SUMMON_WIDGET} {SUMMON_EVENT})"));
        return;
    }
    let f = sp::Str::new(OPEN_WAV);
    sp::native::<bool>("VRMenuPlayWav", &[f.v(), Value::Float(0.9)]);
    hud_log("the car-summon sound failed (PlaySound did not run): the menu's open sound");
}
/// The page shown: its intro again, the world held, the hand half told it is being read. `inserted`: it went in at a
/// port, with the car-summon sound.
fn reveal(s: &mut State, why: &str, inserted: bool) {
    let Some(w) = s.wait.as_mut().filter(|w| !w.revealed) else { return };
    w.revealed = true;
    let (this, since) = (w.this.lock(), w.since);
    publish(s);
    if inserted {
        summon_sound(&this);
    }
    super::lobby_ink::visible(&rt::obj(&this, "GetRootWidget", &[]), true);
    world_hold(s, &this);
    rt::call(&this, "PlayAnim", &[name("intro"), name("OnIntroComplete")]);
    hud_log(&format!("shown {:.2} s after it opened: {why}", s.time - since));
    shard_text(&this);
    // SHD-01: the page in the right hand, like the phone's screens (hud_panel.lua shardReveal's carTake)
    super::hud_panel::shard_shown(&this, s.wait.as_ref().map_or(0, |w| w.n));
    if let Some(mut z) = s.shard.take() {
        if z.state != St::Reading {
            if matches!(z.state, St::Asked | St::Holstering | St::Holding) {
                say(s, "opened before it went in");
            }
            shard_drop(s, &mut z);
            z.state = St::Reading;
        }
        s.shard = Some(z);
    }
}
/// The shard's PauseGameState, replaced: true when it was done here, false to let the game's own run. Its pause
/// (`enable`), as the shard opens: kept out of sight for the neck, or the world held now. Its unpause, as it closes: the
/// hold let go, the shard in the hand gone.
fn shard_pause(s: &mut State, this: &Handle, enable: bool) -> bool {
    if enable {
        if s.wait.as_ref().is_some_and(|w| !w.revealed) {
            return true;
        }
        s.shards += 1;
        shard_end(s, "another shard opened");
        s.wait = Some(Wait { this: WeakHandle::from_handle(this), since: s.time, revealed: !s.mode.insert, n: s.shards });
        // SHD-02: the blur looked at from the next frame, this shard's own count
        (s.blur_at, s.blur_first, s.blur_again) = (s.time, true, 0);
        (s.blur_changed, s.blur_given) = (false, false); // SHD-01
        BLUR_BACK.store(false, Relaxed);
        if s.mode.insert {
            super::lobby_ink::visible(&rt::obj(this, "GetRootWidget", &[]), false);
            s.shard = Some(Shard::new(St::Asked, s.time));
            say(s, &format!("asked for ({} this session)", s.shards));
            hud_log(&format!("opened ({}): out of sight until it goes in at an ear's port", s.shards));
        } else {
            world_hold(s, this);
            s.shard = Some(Shard::new(St::Reading, s.time));
            hud_log(&format!("opened ({}), at once: shard_insert_off.txt", s.shards));
        }
        // SHD-01: a page taken as it opened goes back out of sight for the neck; one shown at once waits behind a list
        // or a page still in the hand
        super::hud_panel::shard_opened(this, s.shards, s.mode.insert);
        return true;
    }
    let Some(w) = s.wait.take() else {
        if s.held.is_some() {
            world_release(s, "the shard closed");
            return true;
        }
        return false;
    };
    shard_end(s, if w.revealed { "the shard was read and closed" } else { "the shard was closed before it went in" });
    world_release(s, "the shard closed");
    hud_log(if w.revealed { "closed" } else { "closed before it went in" });
    true
}
/// The popup gone without its unpause (its OnUninitialize, or its controller dead): the shard ended, the hold let go.
/// Another shard's controller going leaves this one's alone.
fn gone(s: &mut State, this: *mut core::ffi::c_void, why: &str) {
    if let Some(w) = &s.wait {
        let alive = w.this.alive_instance();
        if !alive.is_null() && alive != this {
            return;
        }
    }
    if s.wait.take().is_some() {
        shard_end(s, why);
    }
    world_release(s, why);
}
fn publish(s: &State) {
    let ours = match (&s.wait, &s.held) {
        (Some(w), _) if !w.revealed => 1,
        (None, None) => 0,
        _ => 2,
    };
    OURS.store(ours, Relaxed);
    WAIT_N.store(s.wait.as_ref().map_or(0, |w| w.n), Relaxed); // SHD-01
}
/// hud_panel.lua shardTick: a popup gone ends it; one being read keeps the hold; one waiting is shown once the shard
/// is in, or cannot be.
fn hud_frame(s: &mut State) {
    // SHD-06: a scroll whose page is no longer the one read let go
    let current = s.wait.as_ref().filter(|w| w.revealed).map(|w| w.n);
    if s.scroll.as_ref().is_some_and(|sc| Some(sc.wait) != current) {
        scroll_stop(s, if s.wait.is_none() { "the shard closed" } else { "another shard opened" });
    }
    let Some(w) = s.wait.as_ref() else { return };
    if w.this.alive_instance().is_null() {
        s.wait = None;
        scroll_stop(s, "the shard's popup is gone");
        shard_end(s, "the shard's popup is gone");
        world_release(s, "the shard's popup is gone");
        return;
    }
    let revealed = w.revealed;
    blur_frame(s);
    if revealed {
        if s.mode.scroll {
            scroll_frame(s);
        }
        let time = s.time;
        if let Some(h) = s.held.as_mut().filter(|h| h.time && time >= h.check_at) {
            h.check_at = time + HOLD_EVERY;
            if !time_held(h.reason) {
                hold_time(h);
                h.again += 1;
                if h.again == 1 {
                    hud_log("the hold on time had gone while the shard was up: held again");
                }
            }
        }
        return;
    }
    match s.shard.as_ref().map(|z| z.state) {
        Some(St::Inserted) => reveal(s, "it went in at an ear's port", true),
        Some(St::Skipped) => reveal(s, "the hands could not take it", false),
        Some(St::Reading) | None => reveal(s, "the hands let it go", false),
        // (SHD-07: a weapon being put away first is waited on as the shard in a hand is)
        Some(St::Asked | St::Holstering | St::Holding) => {}
    }
}

// ---------------------------------------------------------------- the text scrolled (SHD-06, hud_panel.lua scroll*)
/// What our listener heard (the action's name, its kind, when), read at the next tick: the listener does not wait on
/// STATE.
static SCROLL_HEARD: Mutex<Vec<(u64, f64, Instant)>> = Mutex::new(Vec::new());
fn on_scroll_action(call: &mut Call) {
    // ListenerAction and ListenerActionConsumer are native structs passed in place (arm_b.rs)
    let action = rt::listener_arg(call, 0);
    let heard = (rt::listener_name(action), rt::listener_static(false, "GetType", action).and_then(|o| Val::of(&o).num()).unwrap_or(-1.0), Instant::now());
    let mut list = SCROLL_HEARD.lock().unwrap_or_else(|p| p.into_inner());
    if list.len() < 64 {
        list.push(heard);
    }
    call.set_result_bool(false);
}
const ACTION: Sig = Sig::Of(&[("action", "gameinputScriptListenerAction"), ("consumer", "gameinputScriptListenerActionConsumer")], "Bool");
/// SHD-06: the presses' listener (script_classes.rs).
pub(crate) const CLASSES: [ClassDef; 1] = [ClassDef { name: LISTENER, parent: "IScriptable", methods: &[Method { name: "OnAction", sig: ACTION, flags: CB, hook: on_scroll_action }] }];
fn widget_name(w: &Handle) -> String {
    rt::call(w, "GetName", &[]).map_or_else(|| "?".to_string(), |o| Val::of(&o).text())
}
fn is_a(w: &Handle, class: &str) -> bool {
    rt::call(w, "IsA", &[name(class)]).is_some_and(|o| Val::of(&o).bool())
}
/// The scroll box and its controller under the page's root, by kind: the first of each.
fn scroll_find(sc: &mut Scroll, w: &Handle, depth: u32) {
    if depth > 12 || (!sc.ctrl.is_null() && !sc.area.is_null()) {
        return;
    }
    if sc.ctrl.is_null() {
        let c = rt::obj(w, "GetControllerByType", &[name("inkScrollController")]);
        if !c.is_null() {
            (sc.ctrl, sc.ctrl_at) = (c, widget_name(w));
        }
    }
    // (by either of its names: inkScrollArea to the scripts, inkScrollAreaWidget to the engine)
    if sc.area.is_null() && (is_a(w, "inkScrollArea") || is_a(w, "inkScrollAreaWidget")) {
        (sc.area, sc.area_at) = (w.clone(), widget_name(w));
    }
    if !super::belt::has(w, "GetNumChildren") {
        return;
    }
    let n = rt::num(w, "GetNumChildren", &[]).unwrap_or(0.0) as i64;
    for k in 0..n.max(0) {
        let child = rt::obj(w, "GetWidgetByIndex", &[A::N(k as f64)]);
        if !child.is_null() {
            scroll_find(sc, &child, depth + 1);
        }
    }
}
fn y_of(o: Option<crate::script_call::Owned>) -> Option<f64> {
    o.and_then(|o| Val::of(&o).f("Y").and_then(|v| v.num()))
}
fn field_y(o: &Handle, field: &str) -> Option<f64> {
    rt::field(o, field).and_then(|v| v.f("Y")).and_then(|v| v.num())
}
/// The text's height and its box's, in the page's units; None where the box cannot say.
fn scroll_sizes(sc: &Scroll) -> (Option<f64>, Option<f64>) {
    let good = |v: Option<f64>| v.filter(|v| *v > 0.0);
    let (mut content, mut view) = (None, None);
    if !sc.area.is_null() {
        content = good(y_of(rt::call(&sc.area, "GetContentSize", &[])));
        view = good(y_of(rt::call(&sc.area, "GetViewportSize", &[])));
    }
    // (the controller keeps both as well: its contentSize and viewportSize)
    if !sc.ctrl.is_null() {
        content = content.or_else(|| good(field_y(&sc.ctrl, "contentSize")));
        view = view.or_else(|| good(y_of(rt::call(&sc.ctrl, "GetViewportSize", &[])))).or_else(|| good(field_y(&sc.ctrl, "viewportSize")));
    }
    (content, view)
}
/// Where the box is, 0 at the top to 1 at the bottom; None where it cannot say.
fn scroll_where(sc: &Scroll) -> Option<f64> {
    let mut p = if sc.area.is_null() { None } else { rt::num(&sc.area, "GetVerticalScrollPosition", &[]) };
    if p.is_none_or(f64::is_nan) && !sc.ctrl.is_null() && !sc.box_only {
        p = rt::num(&sc.ctrl, "GetScrollPosition", &[]);
    }
    p.filter(|p| !p.is_nan()).map(|p| p.clamp(0.0, 1.0))
}
fn scroll_put(sc: &mut Scroll, p: f64) {
    if !sc.ctrl.is_null() && !sc.box_only {
        if rt::call(&sc.ctrl, "SetScrollPosition", &[A::N(p)]).is_some() {
            return;
        }
        sc.box_only = true;
        hud_log("its scroll controller would not take a place (SetScrollPosition did not run): its box is moved itself");
    }
    if !sc.area.is_null() {
        rt::call(&sc.area, "ScrollVertical", &[A::N(p)]);
    }
}
fn opt_units(v: Option<f64>) -> String {
    v.map_or_else(|| "nil".to_string(), |v| format!("{v:.0}"))
}
/// A press (or its repeat) toward `dir`, -1 up and 1 down, heard at `now`.
fn scroll_step(sc: &mut Scroll, dir: f64, heard: u64, what: &'static str, repeat: bool, now: f64) {
    let way = usize::from(dir > 0.0);
    let last = sc.last[way];
    if last.is_some_and(|(at, n)| n != heard && now - at < SCROLL_SAME) {
        return;
    }
    sc.last[way] = Some((now, heard));
    let (content, view) = scroll_sizes(sc);
    let mut span = None;
    match (content, view) {
        (Some(c), Some(v)) => {
            if c - v <= 1.0 {
                if !sc.fits {
                    sc.fits = true;
                    hud_log(&format!("its text fits its box ({c:.0} units high in {v:.0}): nothing to scroll"));
                }
                return;
            }
            span = Some(v / (c - v));
        }
        _ if !sc.guessed => {
            sc.guessed = true;
            hud_log(&format!(
                "its box did not say how high its text is ({} in {}): moved by guess, as if the text were three and a half boxes high",
                opt_units(content),
                opt_units(view)
            ));
        }
        _ => {}
    }
    // held: as far as the time since the last step allows, at SCROLL_SPEED boxes a second
    let amount = match last {
        Some((at, n)) if repeat && n == heard => SCROLL_SPEED * (now - at).clamp(0.04, 0.25),
        _ => SCROLL_STEP,
    };
    // at rest, and the box since moved by something else (the game's own wheel): from where it is now
    if (sc.target - sc.pos).abs() < 0.001 {
        if let Some(p) = scroll_where(sc).filter(|p| (p - sc.pos).abs() > 0.01) {
            (sc.pos, sc.target) = (p, p);
        }
    }
    let before = sc.target;
    sc.target = (sc.target + dir * amount * span.unwrap_or(SCROLL_GUESS)).clamp(0.0, 1.0);
    sc.steps += 1;
    match sc.by.iter_mut().find(|(w, _)| *w == what) {
        Some((_, n)) => *n += 1,
        None => sc.by.push((what, 1)),
    }
    if (sc.target - before).abs() < 0.001 {
        if !sc.ended {
            sc.ended = true;
            hud_log(&format!("its text is at its {}: it holds there", if dir < 0.0 { "start" } else { "end" }));
        }
    } else {
        sc.ended = false;
    }
}
/// The box looked for and the presses listened for; looked for once more half a second later when it is not found at
/// first.
fn scroll_setup(sc: &mut Scroll, this: &Handle, now: f64, first: bool) {
    let root = rt::obj(this, "GetRootWidget", &[]);
    if !root.is_null() {
        scroll_find(sc, &root, 0);
    }
    if sc.ctrl.is_null() && sc.area.is_null() {
        if first {
            sc.retry_at = Some(now + SCROLL_RETRY);
        } else {
            hud_log("no scroll box found in it: its text cannot be scrolled");
        }
        return;
    }
    sc.pos = scroll_where(sc).unwrap_or(0.0);
    (sc.target, sc.from) = (sc.pos, sc.pos);
    let (listener, player) = (super::lobby_ink::new(LISTENER), super::belt::player());
    if listener.is_null() || player.is_null() {
        hud_log("its text cannot be scrolled: the presses' listener could not be made");
        return;
    }
    for (n, _, _) in SCROLL_NAMES {
        if rt::call(&player, "RegisterInputListener", &[A::H(&listener), name(n)]).is_some() {
            sc.listened += 1;
        }
    }
    (sc.listener, sc.player) = (listener, player);
    let (content, view) = scroll_sizes(sc);
    hud_log(&format!(
        "its text scrolls with the left stick and the D-pad, up and down: {}{}; {}; listening for {} of {} presses",
        if sc.area.is_null() { "no box".to_string() } else { format!("its box {}", sc.area_at) },
        if sc.ctrl.is_null() { ", no controller".to_string() } else { format!(", its controller on {}", sc.ctrl_at) },
        match (content, view) {
            (Some(c), Some(v)) => format!("{c:.0} units of text in {v:.0}"),
            _ => "its size not known yet".to_string(),
        },
        sc.listened,
        SCROLL_NAMES.len()
    ));
}
fn scroll_stop(s: &mut State, why: &str) {
    let Some(sc) = s.scroll.take() else { return };
    SCROLL_HEARD.lock().unwrap_or_else(|p| p.into_inner()).clear();
    let let_go = if !sc.listener.is_null() && rt::call(&sc.player, "UnregisterInputListener", &[A::H(&sc.listener)]).is_some() { sc.listened } else { 0 };
    if (sc.ctrl.is_null() && sc.area.is_null()) || (sc.steps == 0 && sc.listened == 0) {
        return;
    }
    let mut by: Vec<String> = sc.by.iter().map(|(what, n)| format!("{what} {n}")).collect();
    by.sort();
    hud_log(&format!(
        "its text moved {} time{}{}, left at {} of its height ({why}); the presses let go: {let_go} of {}",
        sc.steps,
        if sc.steps == 1 { "" } else { "s" },
        if by.is_empty() { String::new() } else { format!(" ({})", by.join(", ")) },
        scroll_where(&sc).map_or_else(|| "?".to_string(), |p| format!("{p:.2}")),
        sc.listened
    ));
}
/// Every frame while the page is read: the presses heard, the text eased toward where they sent it, and once,
/// SCROLL_CHECK s after it first moved, the box asked whether the controller moved it.
fn scroll_frame(s: &mut State) {
    let Some(w) = s.wait.as_ref() else { return };
    let (n, this, now) = (w.n, w.this.lock(), s.time);
    let heard = std::mem::take(&mut *SCROLL_HEARD.lock().unwrap_or_else(|p| p.into_inner()));
    let Some(mut sc) = s.scroll.take() else {
        let mut sc = Scroll {
            wait: n,
            ctrl: Handle::null(),
            ctrl_at: String::new(),
            area: Handle::null(),
            area_at: String::new(),
            listener: Handle::null(),
            player: Handle::null(),
            listened: 0,
            last: [None, None],
            by: Vec::new(),
            steps: 0,
            pos: 0.0,
            target: 0.0,
            from: 0.0,
            at: now,
            retry_at: None,
            check_at: None,
            checked: false,
            box_only: false,
            fits: false,
            guessed: false,
            ended: false,
        };
        scroll_setup(&mut sc, &this, now, true);
        s.scroll = Some(sc);
        return;
    };
    for (heard_name, kind, at) in heard {
        let Some(&(text, dir, what)) = SCROLL_NAMES.iter().find(|e| CName::hashed(e.0).0 == heard_name) else { continue };
        let kind_name = Some(super::menu_rt::enum_name("gameinputActionType", kind)).filter(|k| !k.is_empty()).unwrap_or_else(|| "?".to_string());
        let press = kind_name == "BUTTON_PRESSED" || kind_name == "REPEAT";
        if s.scroll_seen.len() < SCROLL_SEEN && !s.scroll_seen.contains(&(heard_name, kind as i64)) {
            s.scroll_seen.push((heard_name, kind as i64));
            hud_log(&format!("heard {what} ({text}, {kind_name}){}", if press { "" } else { ": not a press, nothing done" }));
        }
        if press {
            scroll_step(&mut sc, dir, heard_name, what, kind_name == "REPEAT", now - at.elapsed().as_secs_f64());
        }
    }
    let dt = (now - sc.at).clamp(0.0, 0.1);
    sc.at = now;
    if sc.retry_at.is_some_and(|t| now >= t) {
        sc.retry_at = None;
        scroll_setup(&mut sc, &this, now, false);
    }
    if sc.check_at.is_some_and(|t| now >= t) {
        sc.check_at = None;
        let p = if sc.area.is_null() { None } else { rt::num(&sc.area, "GetVerticalScrollPosition", &[]) };
        if let Some(p) = p.filter(|p| (p - sc.pos).abs() > 0.02) {
            sc.box_only = true;
            hud_log(&format!("its controller did not move its box (at {p:.2}, sent to {:.2}): its box is moved itself", sc.pos));
            let at = sc.pos;
            scroll_put(&mut sc, at);
        }
    }
    let gap = sc.target - sc.pos;
    if gap != 0.0 {
        sc.pos = if gap.abs() < 0.002 { sc.target } else { sc.pos + gap * (1.0 - (-dt / SCROLL_EASE).exp()) };
        let at = sc.pos;
        scroll_put(&mut sc, at);
        if sc.check_at.is_none() && !sc.checked && !sc.ctrl.is_null() && !sc.area.is_null() && !sc.box_only && (sc.pos - sc.from).abs() > 0.02 {
            sc.checked = true;
            sc.check_at = Some(now + SCROLL_CHECK);
        }
    }
    s.scroll = Some(sc);
}

// ---------------------------------------------------------------- the hooks
fn locked() -> Option<MutexGuard<'static, Option<State>>> {
    match STATE.try_lock() {
        Ok(g) => Some(g),
        Err(TryLockError::Poisoned(p)) => Some(p.into_inner()),
        Err(TryLockError::WouldBlock) => None,
    }
}
fn pause_hook(call: &mut Call) {
    let enable = call.arg_bool(0);
    let Some(mut g) = locked() else {
        if !enable && OURS.load(Relaxed) != 0 {
            CLOSE_PENDING.store(true, Relaxed);
            call.skip();
        }
        return;
    };
    let s = g.get_or_insert_with(State::new);
    if shard_pause(s, &call.this(), enable) {
        call.skip();
    }
    publish(s);
}
/// Its intro's end held back while it is unseen (the intro is played again as it is shown).
fn intro_hook(call: &mut Call) {
    if OURS.load(Relaxed) == 1 {
        call.set_result_bool(true);
    }
}
/// Its crack (one_click_confirm) not taken while it is unseen.
fn release_hook(call: &mut Call) {
    if OURS.load(Relaxed) == 1 && rt::call(&call.arg_handle(0), "IsAction", &[name("one_click_confirm")]).is_some_and(|o| Val::of(&o).bool()) {
        call.set_result_bool(true);
    }
}
fn uninit_hook(call: &mut Call) {
    if OURS.load(Relaxed) == 0 {
        return;
    }
    let this = call.this().instance;
    let Some(mut g) = locked() else {
        GONE_PENDING.store(this as usize, Relaxed);
        return;
    };
    let s = g.get_or_insert_with(State::new);
    gone(s, this, POPUP_WENT);
    publish(s);
}
/// Once, at the first tick the port's hooks may go in: the switches read, the popup's functions hooked.
fn install(s: &mut State) {
    if INSTALLED.load(Relaxed) || !super::coop_gate::hooks_may_install() {
        return;
    }
    INSTALLED.store(true, Relaxed);
    if switch(SWITCH_OFF) {
        hud_log("left to the game: shard_off.txt is there");
        return;
    }
    s.mode = Mode {
        insert: !switch(SWITCH_INSERT_OFF),
        hold: !switch(SWITCH_GAME_PAUSE),
        holster: !switch(SWITCH_HOLSTER_OFF),
        scroll: !switch(SWITCH_SCROLL_OFF),
    };
    if !s.mode.scroll {
        hud_log("its text is left as it is: shard_scroll_off.txt is there");
    }
    if !crate::script_hooks::install(CLASS, "PauseGameState", Kind::Override, pause_hook) {
        hud_log("its pause left to the game: ShardNotificationController.PauseGameState not hooked");
        return;
    }
    crate::script_hooks::install(CLASS, "OnIntroComplete", Kind::Override, intro_hook);
    crate::script_hooks::install(CLASS, "OnRelease", Kind::Override, release_hook);
    crate::script_hooks::install(CLASS, "OnUninitialize", Kind::After, uninit_hook);
    hud_log(&format!(
        "its pause replaced: {}{}",
        if s.mode.insert { "an ear's port first, " } else { "no port (shard_insert_off.txt), " },
        if s.mode.hold { "then the world held" } else { "then the game's pause (shard_game_pause.txt)" }
    ));
}

// ---------------------------------------------------------------- the fingers (world.lua graspOn, graspFrame)
fn grasp_clear(hand: usize) {
    sp::native::<bool>("VRGraspClear", &[Value::Int32(hand as i32 - 1)]);
}
fn grasp_on(s: &mut State, hand: usize, lp: V3, lq: Q) {
    if let Some(other) = s.grasp.as_ref().map(|g| g.hand).filter(|&h| h != hand) {
        grasp_clear(other);
        s.grasp = None;
    }
    let blend = s.grasp.as_ref().map_or(0.0, |g| g.blend);
    let (pv, qv) = (super::belt::v4(lp, 1.0), super::belt::q4(lq));
    let at = Value::Int32(hand as i32 - 1);
    let set = sp::native::<bool>("VRGraspBlend", &[at, Value::Float(blend as f32)]).is_some()
        && sp::native::<bool>(
            "VRGraspSet",
            &[at, Value::Int32(0), Value::Float(HALF[0] as f32), Value::Float(HALF[1] as f32), Value::Float(HALF[2] as f32), Value::Ptr(pv.as_ptr().cast()), Value::Ptr(qv.as_ptr().cast())],
        )
        .is_some();
    if !set {
        grasp_clear(hand);
        s.grasp = None;
        return;
    }
    s.grasp = Some(Grasp { hand, blend, target: 1.0, at: s.time });
}
fn grasp_off(s: &mut State) {
    if let Some(g) = s.grasp.as_mut() {
        g.target = 0.0;
    }
}
/// Eased on over GRASP_IN s and off over GRASP_OUT s, then given back to tracking (the clock's own steps: the world may
/// be held meanwhile).
fn grasp_frame(s: &mut State) {
    let time = s.time;
    let Some(g) = s.grasp.as_mut() else { return };
    let dt = (time - g.at).clamp(0.0, 0.1);
    g.at = time;
    let rate = if g.target > g.blend { 1.0 / GRASP_IN } else { 1.0 / GRASP_OUT };
    g.blend = if g.blend < g.target { g.target.min(g.blend + rate * dt) } else { g.target.max(g.blend - rate * dt) };
    let (hand, blend, done) = (g.hand, g.blend, g.blend <= 0.001 && g.target == 0.0);
    if done {
        grasp_clear(hand);
        s.grasp = None;
    } else {
        sp::native::<bool>("VRGraspBlend", &[Value::Int32(hand as i32 - 1), Value::Float(blend as f32)]);
    }
}

// ---------------------------------------------------------------- the shard in the hand (world.lua shard*)
fn slots(pl: &Handle) -> Handle {
    sp::find_comp(pl, SLOTS)
}
/// The hand's slot in the world: the player's ItemAttachmentSlots by its name, each time (SHD-05).
fn slot_pose(pl: &Handle, hand: usize) -> Option<(V3, Q)> {
    super::reload_core::slot_world(&slots(pl), HAND_SLOT[hand - 1])
}
fn is_type(id: &[u64; 2], ty: &str) -> bool {
    rt::static_call("WeaponObject", "IsOfType", &[A::P(id.as_ptr().cast()), A::N(super::menu_rt::ev("gamedataItemType", ty))]).is_some_and(|o| Val::of(&o).bool())
}
/// An item in the hand's weapon slot (bare fists and Gorilla Arms are a free hand).
fn slot_busy(pl: &Handle, hand: usize) -> bool {
    let item = super::belt::in_slot(pl, if hand == 1 { "AttachmentSlots.WeaponLeft" } else { "AttachmentSlots.WeaponRight" });
    if item.is_null() {
        return false;
    }
    super::belt::item_id(&item).is_none_or(|id| !(is_type(&id, "Wea_Fists") || is_type(&id, "Cyb_StrongArms")))
}
fn ours_recent(s: &State, side: usize) -> bool {
    s.claimed[side].is_some_and(|t| t.elapsed() < Duration::from_millis(cvr_rig::vrik::hand_claim::LEASE_MS + 50))
}
/// world.lua hands(): each palm in the world, the grip and the trigger with their hysteresis, and what each hand holds
/// -- what the port put there (VRHandHolds), an item in its slot, another's claim.
fn read_hands(s: &mut State, pl: &Handle) -> Result<(), String> {
    let wp = super::belt::m::<[f32; 4]>(pl, "GetWorldPosition", &[])?;
    let pq = super::belt::f4(super::belt::m::<[f32; 4]>(pl, "GetWorldOrientation", &[])?);
    let pp = super::belt::f3(wp);
    // SAFETY: the menu pointer's read.
    let hits = unsafe { cvr_rig::vrik::vr_menu::menu_pointer([wp[0], wp[1], wp[2], 1.0], [1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [1.0, 1.0, 0.0, 0.0]) };
    for hand in 1..=2 {
        let side = hand - 1;
        let others = cvr_rig::vrik::hand_claim::claimed(side) && !ours_recent(s, side);
        let slot = slot_busy(pl, hand);
        let hd = &mut s.hands[side];
        // SAFETY: the palm's read.
        let mp = unsafe { cvr_rig::vrik::hand_body::palm_model_pos(hand == 2) };
        hd.pos = (mp[3] > 0.5).then(|| add(pp, qrot(pq, super::belt::f3(mp))));
        let (grip, trig) = if hits.len() >= 8 { (f64::from(hits[4 * hand - 1][3]), f64::from(hits[4 * hand - 2][3])) } else { (0.0, 0.0) };
        hd.grip_prev = hd.grip;
        hd.trigger_prev = hd.trigger;
        hd.grip = grip >= GRIP_ON || (hd.grip && grip > GRIP_OFF);
        hd.trigger = trig >= TRIG_ON || (hd.trigger && trig > TRIG_OFF);
        hd.port = cvr_rig::vrik::reach::hand_holds(side as i32);
        hd.slot = slot;
        hd.busy = hd.port || slot || others;
    }
    Ok(())
}
/// Where the head is (the headset's place through the player's transform, else the game's camera) and the way the face
/// looks, level (the body's way when the eyes look straight up or down).
fn shard_head(pl: &Handle) -> Option<(V3, V3)> {
    let pp = super::belt::m::<[f32; 4]>(pl, "GetWorldPosition", &[]).ok().map(super::belt::f3);
    let pq = super::belt::m::<[f32; 4]>(pl, "GetWorldOrientation", &[]).ok().map(super::belt::f4);
    let cam = sp::native::<[f32; 4]>("VRCamModelPos", &[]).filter(|c| c[3] >= 0.5);
    let eyes = super::view::camera().ok().flatten().filter(|(o, _)| !o[0].is_nan());
    let head = match (pp, pq, cam) {
        (Some(p), Some(q), Some(c)) => Some(add(p, qrot(q, super::belt::f3(c)))),
        _ => eyes.map(|(o, _)| o),
    }?;
    let mut f = eyes.and_then(|(_, d)| {
        let d = super::belt::f3(d);
        let l = len(d);
        (l >= 1e-3).then(|| [d[0] / l, d[1] / l, 0.0])
    });
    if f.is_none_or(|f| len(f) < 0.2) {
        f = super::belt::m::<[f32; 4]>(pl, "GetWorldForward", &[]).ok().map(|w| [f64::from(w[0]), f64::from(w[1]), 0.0]);
    }
    let f = f?;
    let l = len(f);
    (l >= 1e-3).then(|| (head, mul(f, 1.0 / l)))
}
/// The ports, under and behind each ear (left, right): `f` is level, so the head's right is `f` turned a quarter
/// clockwise.
fn ports(head: V3, f: V3) -> (V3, V3) {
    let r = [f[1], -f[0], 0.0];
    let at = |k: f64| [head[0] + r[0] * k * EAR_SIDE - f[0] * EAR_BACK, head[1] + r[1] * k * EAR_SIDE - f[1] * EAR_BACK, head[2] - EAR_DROP];
    (at(-1.0), at(1.0))
}
/// The hand a shard appears in, free and tracked: the one its weapon was put away from (SHD-07), the one that took
/// something within TOOK s (most often the shard itself), else the hand the game draws weapons into, else the other.
fn shard_hand(s: &State, z: &Shard) -> Option<(usize, &'static str)> {
    let free = |h: usize| !s.hands[h - 1].busy && s.hands[h - 1].pos.is_some();
    if let Some(h) = z.holstered.filter(|&h| free(h)) {
        return Some((h, "the hand its weapon was put away from"));
    }
    if let Some((hand, _)) = super::reach::last_take().filter(|&(h, ago)| ago <= TOOK && free(h)) {
        return Some((hand, "the hand that took it"));
    }
    let w = weapon_hand();
    if free(w) {
        return Some((w, "the weapon hand, free"));
    }
    if free(3 - w) {
        return Some((3 - w, "the free hand"));
    }
    None
}
/// The game's own data shard (the lobby's engram), spawned at the hand's slot.
fn shard_spawn(s: &State, z: &mut Shard, pl: &Handle) -> Result<&'static str, &'static str> {
    let slot = slot_pose(pl, z.hand);
    let at = slot.map(|t| t.0).or(s.hands[z.hand - 1].pos);
    let q = slot.map(|t| t.1).or_else(|| super::belt::m::<[f32; 4]>(pl, "GetWorldOrientation", &[]).ok().map(super::belt::f4));
    let (Some(at), Some(q)) = (at, q) else { return Err("no place for it") };
    let look = LOOKS[(s.shards.max(1) as usize - 1) % LOOKS.len()];
    let id = sp::spawn_tagged(&format!("{ENT}{look}.ent"), "", at, q, &[TAG]).ok_or("the spawn system made nothing")?;
    z.prop = Some(Prop {
        id,
        since: s.time,
        entity: Handle::null(),
        body: Handle::null(),
        held: false,
        held_at: s.time,
        port_before: false,
        seated: false,
        attached: false,
        why: None,
        lp: [0.0; 3],
        lq: [0.0, 0.0, 0.0, 1.0],
        masked: false,
        hidden: false,
        quiet_again: false,
    });
    Ok(look)
}
fn alive(e: &Handle) -> bool {
    !e.is_null() && super::belt::m::<bool>(e, "IsAttached", &[]).unwrap_or(false)
}
/// The spawned shard once it is in the world, None while it loads.
fn shard_entity(p: &mut Prop) -> Option<Handle> {
    if !p.entity.is_null() {
        if alive(&p.entity) {
            return Some(p.entity.clone());
        }
        p.entity = Handle::null();
    }
    let mut e = sp::native_handle("VRSpawnedEntity", &[Value::U64(p.id)]);
    if e.is_null() {
        e = sp::find_entity(Some(p.id));
    }
    alive(&e).then(|| {
        p.entity = e.clone();
        e
    })
}
/// The held shard's body out of everything: no collision (both simulation masks 0, as a held ball's) and no scene
/// query; each answer kept for the log.
fn quiet(p: &mut Prop) {
    if p.body.is_null() {
        return;
    }
    p.masked = sp::native::<bool>("VRBodySetSimMasks", &[Value::Handle(&p.body), Value::U64(0), Value::U64(0)]) == Some(true);
    p.hidden = sp::native::<bool>("VRBodySetQueryable", &[Value::Handle(&p.body), Value::Bool(false)]) == Some(true);
}
fn body_to(body: &Handle, p: V3, q: Q) {
    let (pv, qv) = (super::belt::v4(p, 1.0), super::belt::q4(q));
    sp::native::<bool>("VRBodySetPos", &[Value::Handle(body), Value::Ptr(pv.as_ptr().cast()), Value::Ptr(qv.as_ptr().cast())]);
}
/// Where the grasp seats a thing of HALF in the hand's slot (None: the palm is not measured yet).
fn seat(hand: usize) -> Option<(V3, Q)> {
    let (at, q) = ([0.0f32, 0.0, 0.0, 1.0], [0.0f32, 0.0, 0.0, 1.0]);
    let t = sp::native_owned(
        "VRGraspSeat",
        &[
            Value::Int32(hand as i32 - 1),
            Value::Int32(0),
            Value::Float(HALF[0] as f32),
            Value::Float(HALF[1] as f32),
            Value::Float(HALF[2] as f32),
            Value::Ptr(at.as_ptr().cast()),
            Value::Ptr(q.as_ptr().cast()),
        ],
    )?;
    // SAFETY: a Transform: position Vector4, orientation Quaternion.
    let tr = unsafe { *(t.as_ptr() as *const [[f32; 4]; 2]) };
    (tr[0][3] >= 0.5).then(|| (super::belt::f3(tr[0]), super::belt::f4(tr[1])))
}
/// The shard into the hand, as the lobby's hand takes one (lobby_items.rs hold): its body out of scene queries, seated
/// where the grasp seats it, the body moved there while it is still dynamic (a teleport, not a sweep), then kinematic
/// and the shard on the hand's slot, and the fingers closed on it. Not on the slot after all, it is kept kinematic and
/// placed where the slot carries it each frame. False when the hand's slot cannot be read.
fn shard_take(s: &mut State, z: &mut Shard, pl: &Handle, e: Handle) -> bool {
    let hand = z.hand;
    let comp = sp::find_comp(&e, ITEM);
    let body = super::lobby_ink::child(&comp, "CreatePhysicalBodyInterface", &[Value::Int32(0)]);
    let Some(p) = z.prop.as_mut() else { return false };
    (p.entity, p.body) = (e.clone(), body.clone());
    if !body.is_null() {
        super::lobby_ink::call(&body, "SetIsQueryable", &[Value::Bool(false)]);
    }
    let Some((spos, sq)) = slot_pose(pl, hand) else { return false };
    let (mut lp, mut lq) = ([0.0; 3], [0.0, 0.0, 0.0, 1.0]);
    if let Some(t) = seat(hand) {
        (lp, lq) = t;
        p.seated = true;
    }
    (p.lp, p.lq) = (lp, lq);
    let (wp, wq) = (add(spos, qrot(sq, lp)), qmul(sq, lq));
    if !body.is_null() {
        body_to(&body, wp, wq);
    }
    // (a body left dynamic must not hang from a slot: "of Dynamic type ... cannot have a connected parentTransform")
    let mut why = body.is_null().then_some(if comp.is_null() { "no item component" } else { "no physical body" });
    let attached = !body.is_null() && {
        let hang = slots(pl);
        if hang.is_null() {
            why = Some("no slot component");
            false
        } else {
            super::lobby_ink::call(&body, "SetIsKinematic", &[Value::Bool(true)]);
            sp::native::<bool>("VRAttachToSlot", &[Value::Handle(&e), Value::Handle(&hang), sp::cn(HAND_SLOT[hand - 1])]) == Some(true)
        }
    };
    p.attached = attached;
    p.why = why.or((!attached).then_some("the plugin refused the attach"));
    if attached {
        if !comp.is_null() {
            super::reload_core::set_local(&comp, lp, lq);
        }
    } else {
        if !body.is_null() {
            super::lobby_ink::call(&body, "SetIsKinematic", &[Value::Bool(true)]);
        }
        sp::set_world(&e, wp, wq);
    }
    quiet(p);
    (p.held, p.held_at, p.port_before) = (true, s.time, s.hands[hand - 1].port);
    grasp_on(s, hand, lp, lq);
    true
}
/// A frame of the shard in the hand: where the slot carries it, its kinematic body driven there (left alone it stays
/// where the hand took it, colliding there unseen), and, not on the slot, the shard itself.
fn shard_carry(s: &mut State, z: &mut Shard, pl: &Handle) -> Option<V3> {
    let time = s.time;
    let p = z.prop.as_mut()?;
    if !p.quiet_again && !p.body.is_null() && time - p.held_at >= QUIET_AGAIN {
        p.quiet_again = true;
        quiet(p);
        let text = format!(
            "its body {}, {} (asked again {:.2} s after the take)",
            if p.masked { "out of every collision" } else { "still colliding (VRBodySetSimMasks refused)" },
            if p.hidden { "out of scene queries" } else { "still in scene queries" },
            time - p.held_at
        );
        say(s, &text);
    }
    let (spos, sq) = slot_pose(pl, z.hand)?;
    let (wp, wq) = (add(spos, qrot(sq, p.lp)), qmul(sq, p.lq));
    if !p.attached && !p.entity.is_null() {
        sp::set_world(&p.entity, wp, wq);
    }
    if !p.body.is_null() {
        body_to(&p.body, wp, wq);
    }
    Some(wp)
}
/// The shard out of the hand and out of the world, the fingers let go.
fn shard_drop(s: &mut State, z: &mut Shard) {
    grasp_off(s);
    let Some(p) = z.prop.take() else { return };
    if !p.entity.is_null() && p.attached {
        sp::native::<bool>("VRDetachFromSlot", &[Value::Handle(&p.entity)]);
    }
    sp::delete(Some(p.id));
}
fn shard_end(s: &mut State, why: &str) {
    let Some(mut z) = s.shard.take() else { return };
    shard_drop(s, &mut z);
    let near = match (z.state, z.nearest) {
        (St::Holding, Some(n)) => format!("; it came within {n:.2} m of a port, {:.2} m it is at one from", z.reach),
        _ => String::new(),
    };
    say(s, &format!("over ({why}){near}"));
}
fn shard_skip(s: &mut State, z: &mut Shard, why: &str) {
    shard_drop(s, z);
    z.state = St::Skipped;
    say(s, &format!("opened at once: {why}"));
}
/// In: the shard gone from the hand, that hand's click; the page is shown, with the car list's summon sound.
fn shard_insert(s: &mut State, z: &mut Shard, d: f64, how: &str) {
    shard_drop(s, z);
    z.state = St::Inserted;
    sp::haptic(z.hand, CLICK);
    let text = format!(
        "in at the {} ear's port ({} hand, {d:.3} m from it, {how}, {:.2} s after it appeared, {:.2} s at the port)",
        z.port_side,
        side(z.hand),
        s.time - z.since,
        s.time - z.port_at
    );
    say(s, &text);
}
fn flag(o: &Handle, name: &str) -> bool {
    rt::call(o, name, &[]).is_some_and(|v| Val::of(&v).bool())
}
/// SHD-07 (world.lua shardHolster): the weapon in the hand the game draws into put away, as the holster's grip puts it
/// away; "melee" or "ranged" once asked, else why there is nothing to put away here.
fn shard_holster(s: &State, pl: &Handle) -> Result<&'static str, &'static str> {
    if !s.mode.holster {
        return Err("shard_holster_off.txt");
    }
    let w = rt::static_obj("ScriptedPuppet", "GetActiveWeapon", &[A::H(pl)]);
    if !w.is_null() && flag(&w, "IsMelee") {
        super::holster::holster_melee(pl);
        return Ok("melee");
    }
    if !w.is_null() && flag(&w, "IsRanged") {
        super::holster::equip_request(pl, "UnequipWeapon");
        return Ok("ranged");
    }
    Err("not a gun or a blade")
}
fn weapon_word(kind: &str) -> &'static str {
    if kind == "melee" {
        "blade"
    } else {
        "gun"
    }
}
/// world.lua shardFrame: a hand chosen and the shard spawned in it, then carried, and armed (away from the ports by
/// PORT_LEAVE once); at a port, not before the face, the pulse; once in the hand MIN_HOLD s, a press there of the
/// trigger or the grip, its pulse, and in as that one is let go there.
fn shard_frame(s: &mut State, z: &mut Shard, pl: &Handle) {
    if z.state == St::Holding {
        let h0 = s.hands[z.hand - 1];
        // The fingers on the shard are the plugin's grasp, not one of the port's holds: should it count them as one
        // all the same -- the hand holding something from the moment they closed -- only an item in the hand's slot
        // moves the shard, for the rest of the session.
        let fresh = z.prop.as_ref().is_some_and(|p| p.held && !p.port_before && s.time - p.held_at <= GRASP_HOLDS_WITHIN);
        if h0.port && !h0.slot && !s.grasp_holds && fresh {
            s.grasp_holds = true;
            say(s, "the plugin counts the fingers on the shard as the hand holding something: from now on only a weapon drawn into the hand moves the shard");
        }
        if h0.slot || (h0.port && !s.grasp_holds) {
            // the game put something in that hand (a weapon drawn into it), or the port did: the other, if it is free
            say(s, &format!("the {} hand took something else", side(z.hand)));
            shard_drop(s, z);
            z.state = St::Asked;
        }
    }
    // SHD-07: a weapon drawn in the weapon hand put away first, the shard waiting for that hand
    if z.state == St::Asked && !z.holster_tried {
        z.holster_tried = true;
        let w = weapon_hand();
        if s.hands[w - 1].slot {
            match shard_holster(s, pl) {
                Ok(kind) => {
                    (z.state, z.holster_at, z.holster_hand, z.holster_kind, z.holster_again) = (St::Holstering, s.time, w, kind, false);
                    say(s, &format!("a {} drawn in the {} hand: put away first, the shard goes into that hand once it is empty", weapon_word(kind), side(w)));
                }
                Err(why) => say(s, &format!("a weapon in the {} hand left drawn ({why})", side(w))),
            }
        }
    }
    if z.state == St::Holstering {
        let w = z.holster_hand;
        if !s.hands[w - 1].slot {
            (z.state, z.holstered) = (St::Asked, Some(w));
            say(s, &format!("the {} put away {:.2} s after it was asked", weapon_word(z.holster_kind), s.time - z.holster_at));
        } else if s.time - z.holster_at > HOLSTER_WAIT {
            z.state = St::Asked;
            say(s, &format!("the weapon still drawn {HOLSTER_WAIT:.1} s after it was asked away: the shard goes where it can"));
        } else {
            if !z.holster_again && s.time - z.holster_at > HOLSTER_AGAIN {
                z.holster_again = true;
                let again = shard_holster(s, pl);
                say(s, &format!("the weapon still drawn after {HOLSTER_AGAIN:.1} s: asked away again{}", if again.is_ok() { "" } else { " (it could not be)" }));
            }
            return;
        }
    }
    if z.state == St::Asked {
        let Some((hand, why)) = shard_hand(s, z) else {
            let why = if s.hands.iter().all(|h| h.pos.is_none()) { "the hands are not tracked" } else { "both hands hold something" };
            shard_skip(s, z, why);
            return;
        };
        (z.hand, z.state, z.since, z.armed, z.nearest, z.at_port) = (hand, St::Holding, s.time, false, None, false);
        let text = match shard_spawn(s, z, pl) {
            Ok(look) => format!("in the {} hand ({why}); the shard {look} spawned", side(hand)),
            Err(e) => format!("in the {} hand ({why}); no shard to hold ({e}): the hand alone goes to the ear", side(hand)),
        };
        say(s, &text);
    }
    if z.state != St::Holding {
        return;
    }
    if z.prop.as_ref().is_some_and(|p| !p.held) {
        match z.prop.as_mut().and_then(shard_entity) {
            Some(e) => {
                if shard_take(s, z, pl, e) {
                    if let Some(p) = z.prop.as_ref() {
                        let text = format!(
                            "the shard in the hand {:.2} s after it was spawned ({}, {}, {})",
                            s.time - p.since,
                            if p.attached { "on the hand's slot".to_string() } else { format!("placed each frame: {}", p.why.unwrap_or("?")) },
                            if p.seated { "seated for the grasp" } else { "at the slot" },
                            if p.body.is_null() {
                                "no body to keep out of collisions"
                            } else if p.masked {
                                "out of collisions"
                            } else {
                                "its collisions as they were"
                            }
                        );
                        say(s, &text);
                    }
                }
            }
            None if z.prop.as_ref().is_some_and(|p| s.time - p.since > SPAWN_WAIT) => {
                say(s, &format!("the shard did not appear in {SPAWN_WAIT} s: the hand alone goes to the ear"));
                shard_drop(s, z);
            }
            None => {}
        }
    }
    let carried = if z.prop.as_ref().is_some_and(|p| p.held) { shard_carry(s, z, pl) } else { None };
    let by_hand = carried.is_none();
    let h = s.hands[z.hand - 1];
    let (Some(at), Some((head, f))) = (carried.or(h.pos), shard_head(pl)) else { return };
    let (left, right) = ports(head, f);
    let (dl, dr) = (len(sub(at, left)), len(sub(at, right)));
    let d = dl.min(dr);
    let front = dot(sub(at, head), f);
    z.reach = PORT_NEAR + if by_hand { BY_HAND } else { 0.0 };
    if !z.armed && d > PORT_LEAVE {
        z.armed = true;
    }
    if z.armed && front <= FACE {
        z.nearest = Some(z.nearest.unwrap_or(9.0).min(d));
    }
    let there = z.armed && front <= FACE && d <= if z.at_port { PORT_LEAVE.max(z.reach) } else { z.reach };
    if there && !z.at_port {
        (z.at_port, z.port_at, z.port_side, z.press) = (true, s.time, if dl <= dr { "left" } else { "right" }, None);
        sp::haptic(z.hand, PULSE);
        let (trig_down, grip_down) = (h.trigger && h.trigger_prev, h.grip && h.grip_prev);
        let how = if trig_down || grip_down {
            format!(", the {} already down: a new press there counts", if trig_down { "trigger" } else { "grip" })
        } else {
            ": a press of the trigger or the grip there, let go there, puts it in".to_string()
        };
        say(s, &format!("at the {} ear's port ({d:.3} m from it){how}", z.port_side));
    } else if !there && z.at_port {
        if let Some(press) = z.press {
            say(s, &format!("off the port before the {press} was let go: not in"));
        }
        (z.at_port, z.press) = (false, None);
    }
    if !z.at_port || s.time - z.since < MIN_HOLD {
        return;
    }
    let Some(press) = z.press else {
        // a press at the port: the trigger or the grip going down there (the first of them down is the one whose
        // release counts)
        let pressed = if h.trigger && !h.trigger_prev {
            Some("trigger")
        } else if h.grip && !h.grip_prev {
            Some("grip")
        } else {
            None
        };
        if let Some(pressed) = pressed {
            (z.press, z.press_at) = (Some(pressed), s.time);
            sp::haptic(z.hand, PRESS);
            say(s, &format!("the {pressed} pressed at the port ({d:.3} m from it): in as it is let go there"));
        }
        return;
    };
    if (press == "trigger" && h.trigger) || (press == "grip" && h.grip) {
        return;
    }
    let how = format!("the {press} pressed there and let go {:.2} s later", s.time - z.press_at);
    shard_insert(s, z, d, &how);
}
/// The shard parts of world.lua's frame: while a shard is asked for or in a hand, the hands read and the shard's frame
/// run; the hands unable to take it now (a vehicle, the scanner, a menu, no player), one only asked for opens at once.
fn hand_frame(s: &mut State) {
    let Some(mut z) = s.shard.take() else { return };
    if matches!(z.state, St::Asked | St::Holstering | St::Holding) {
        let pl = super::belt::player();
        if pl.is_null() || super::reach::blocked_now(&pl).unwrap_or(false) {
            if matches!(z.state, St::Asked | St::Holstering) {
                shard_skip(s, &mut z, "the hands cannot take it now (a vehicle, the scanner, a menu, no tracking)");
            }
        } else if let Err(e) = read_hands(s, &pl) {
            shard_skip(s, &mut z, &format!("the hands could not be read: {e}"));
        } else {
            shard_frame(s, &mut z, &pl);
        }
    }
    s.shard = Some(z);
}
/// The claims (cvr-rig hand_claim): the hand a shard is in, both while the page is read; and reach.rs's word on the
/// weapon hand.
fn claims(s: &mut State) {
    let (hands, only): (&[usize], usize) = match s.shard.as_ref() {
        Some(z) if z.state == St::Holding && z.hand == 1 => (&[1], if s.hands[0].slot { 0 } else { 1 }),
        Some(z) if z.state == St::Holding && z.hand == 2 => (&[2], if s.hands[1].slot { 0 } else { 2 }),
        Some(z) if z.state == St::Reading => (&[1, 2], 0),
        _ => (&[], 0),
    };
    for &hand in hands {
        cvr_rig::vrik::hand_claim::claim(hand as i32 - 1, true);
        s.claimed[hand - 1] = Some(Instant::now());
    }
    ONLY_IN.store(only, Relaxed);
}

/// reach.rs: the hand (1 left, 2 right) has a shard in it and nothing in its slot -- not a gun drawn.
pub(in crate::mechanics) fn only_in(hand: usize) -> bool {
    hand != 0 && ONLY_IN.load(Relaxed) == hand
}
/// HUD-07 (hud_panel.lua hudFixTick's `held ~= nil or wait ~= nil`): a shard waiting for the neck or read, or the
/// world still held for one.
pub(in crate::mechanics) fn busy() -> bool {
    OURS.load(Relaxed) != 0
}
/// SHD-01 (hud_panel.lua carTake's `wait ~= nil and not wait.revealed`): a shard kept out of sight for the neck, whose
/// page is not taken into the hand until it is shown.
pub(in crate::mechanics) fn waiting() -> bool {
    OURS.load(Relaxed) == 1
}
/// SHD-01: the shard waiting or being read, its number this session (0 for none).
pub(in crate::mechanics) fn current() -> u32 {
    WAIT_N.load(Relaxed)
}
/// SHD-01: the page went back where the game shows it, over the world: the blur this flow put off is given back.
pub(in crate::mechanics) fn page_back() {
    BLUR_BACK.store(true, Relaxed);
}
/// SHD-06 (hud_panel.lua M.shutdown): the Running state's exit lets the scroll's listener go.
pub(in crate::mechanics) fn shutdown() {
    let mut g = STATE.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(s) = g.as_mut() {
        scroll_stop(s, "the mod was shut down");
    }
}
/// Every frame (before reach.rs): the hooks once, the closes the hooks left, the fingers, the shard in the hand, the
/// popup, the claims.
pub(in crate::mechanics) fn tick(dt: f32) {
    let mut g = STATE.lock().unwrap_or_else(|p| p.into_inner());
    let s = g.get_or_insert_with(State::new);
    install(s);
    s.time += f64::from(dt);
    if CLOSE_PENDING.swap(false, Relaxed) {
        shard_pause(s, &Handle::null(), false);
    }
    let gone_at = GONE_PENDING.swap(0, Relaxed);
    if gone_at != 0 {
        gone(s, gone_at as *mut core::ffi::c_void, POPUP_WENT);
    }
    grasp_frame(s);
    hand_frame(s);
    hud_frame(s);
    claims(s);
    publish(s);
}
