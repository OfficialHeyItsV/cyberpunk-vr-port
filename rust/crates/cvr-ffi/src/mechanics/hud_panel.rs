//! mods/cet/CyberpunkVRPort_Stereo/modules/hud_panel.lua (the live HUD layer's roots for the HUD panels): every frame
//! the HUD layer (inkHUDLayer) goes to the panels' update (VRHudPanelUpdate's work) with its virtual window. Once a
//! second its game controllers are scanned: the persistent dot's and the braindance HUD's roots are moved onto the gaze,
//! the subtitles' root keeps its crop (inkHudEntryInfo) and mainPanel, and the phone, interaction hub, vehicle, briefing,
//! scanner, camera, sniper nest, custom animation (a story identity root only) and hit marker roots -- a root named
//! "Root" (or the hit marker's) in a virtual window -- get a crop (an inkHudEntryInfo made when they have none), with
//! the padding, scanner and window-origin rules. When the plugin does the per-frame upkeep (VRHudPanelRootsNative's
//! answer) every root is handed over to it (a refused one hands over nothing); otherwise the upkeep below runs every
//! frame: a hidden root's image cleared once, the visible ones' crops measured (the scanner's real overlay bounds, the
//! window origin, the padding), the window sized to the root, both invalidated, and the subtitles' crops grown around
//! their mainPanel; the loot plate's visibility is reported with the update. A failing scan drops the roots (reported
//! once until it changes). The math is in f64, as Lua's numbers were.
use crate::script_call::{call_handle, method, method_owned, method_typed, Value};
use core::ffi::c_void;
use cvr_host::log;
use red4ext_abi::cname::CName;
use red4ext_abi::handle::{Handle, WeakHandle};
use red4ext_abi::rtti::{IType, RttiKind};
use std::sync::Mutex;
// HUD-07: the scanner's contexts (below)
use super::lobby_rtti::{self as rt, Val, A};
use std::time::Instant;

struct Phone {
    root: Handle,
    window: Handle,
    info: Handle,
    padding: f64,
    scanner: bool,
    window_origin: bool,
    interaction: bool,
    left_pad: bool,
    was_active: Option<bool>,
    /// HUD-05: one of the phone's two roots (hud_panel.lua's phone; handed over with 32, the HUD natives' ROOT_PHONE; 16 until r102).
    phone: bool,
}
struct Subtitle {
    root: Handle,
    window: Handle,
    info: Handle,
    panel: Handle,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    was_active: Option<bool>,
}
struct State {
    phones: Vec<Phone>,
    subtitles: Vec<Subtitle>,
    gaze: Vec<Handle>,
    last_layer: usize,
    cached_window: WeakHandle,
    scan_second: i64,
    native: bool,
    phone_error: Option<String>,
    error: Option<String>,
}
// SAFETY: the handles are made, used and dropped on the game's main thread, where the mechanics tick.
unsafe impl Send for State {}
static STATE: Mutex<State> = Mutex::new(State {
    phones: Vec::new(),
    subtitles: Vec::new(),
    gaze: Vec::new(),
    last_layer: 0,
    cached_window: WeakHandle::null(),
    scan_second: -1,
    native: false,
    phone_error: None,
    error: None,
});
static REPORTED: super::PerPlayer = super::PerPlayer::new();
/// The first scan that found roots (the HUD's controllers spawn a little after its layer).
static FOUND: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// That scan's counts, reported with the panels' first update after it.
static FOUND_PENDING: Mutex<Option<String>> = Mutex::new(None);

/// The HUD controllers whose roots get a crop of their own (pre-hashed CNames for O(1) scan match).
const PHONE_CLASSES: [(CName, &str); 13] = [
    (CName::hashed("NewHudPhoneGameController"), "NewHudPhoneGameController"),
    (CName::hashed("HudPhoneGameController"), "HudPhoneGameController"),
    (CName::hashed("HotkeysWidgetController"), "HotkeysWidgetController"),
    (CName::hashed("HotkeyConsumableWidgetController"), "HotkeyConsumableWidgetController"),
    (CName::hashed("gameuiInteractionsHubGameController"), "gameuiInteractionsHubGameController"),
    (CName::hashed("gameuiPanzerHUDGameController"), "gameuiPanzerHUDGameController"),
    (CName::hashed("gameuiBriefingGameController"), "gameuiBriefingGameController"),
    (CName::hashed("scannerDetailsGameController"), "scannerDetailsGameController"),
    (CName::hashed("hudCameraController"), "hudCameraController"),
    (CName::hashed("hudSniperNestController"), "hudSniperNestController"),
    (CName::hashed("gameuiScannerGameController"), "gameuiScannerGameController"),
    (CName::hashed("CustomAnimationsHudGameController"), "CustomAnimationsHudGameController"),
    (CName::hashed("TargetHitIndicatorGameController"), "TargetHitIndicatorGameController"),
];
const CLASS_VIRTUAL_WINDOW: CName = CName::hashed("inkVirtualWindow");

type R<T> = Result<T, String>;

fn h(object: &Handle, name: &str, values: &[Value]) -> R<Handle> {
    // SAFETY: the caller's live object, held.
    unsafe { call_handle(object.instance, name, values) }.ok_or_else(|| format!("{name} failed"))
}
fn m<T: crate::script_call::Ret>(object: &Handle, name: &str, values: &[Value]) -> R<T> {
    // SAFETY: as above.
    unsafe { method::<T>(object.instance, name, values) }.ok_or_else(|| format!("{name} failed"))
}
fn name_of(w: &Handle) -> R<CName> {
    m::<u64>(w, "GetName", &[]).map(CName)
}
fn is_a_fast(object: &Handle, wanted: CName) -> bool {
    if object.is_null() {
        return false;
    }
    // SAFETY: the caller's live object, held.
    let mut cur = unsafe { red4ext_abi::rtti::object_class(object.instance) };
    while let Some(c) = cur {
        if c.class_name() == wanted {
            return true;
        }
        cur = c.parent();
    }
    false
}
fn by_path(w: &Handle, name: &str) -> R<Handle> {
    h(w, "GetWidgetByPathName", &[Value::U64(CName::hashed(name).0)])
}
fn shown(w: &Handle) -> R<bool> {
    Ok(m::<bool>(w, "IsVisible", &[])? && m::<f32>(w, "GetOpacity", &[])? > 0.0)
}
fn invalidate(w: &Handle) -> R<()> {
    m::<()>(w, "FlagForVisualInvalidation", &[])
}
fn v2(v: [f32; 2]) -> [f64; 2] {
    [v[0] as f64, v[1] as f64]
}
fn child_position(parent: &Handle, child: &Handle) -> R<[f64; 2]> {
    m::<[f32; 2]>(parent, "GetChildPosition", &[Value::Handle(child)]).map(v2)
}
fn child_size(parent: &Handle, child: &Handle) -> R<[f64; 2]> {
    m::<[f32; 2]>(parent, "GetChildSize", &[Value::Handle(child)]).map(v2)
}
/// An inkHudEntryInfo's Vector2 field (offset, size), in place.
fn info_field(info: &Handle, name: &str) -> R<*mut [f32; 2]> {
    // SAFETY: the info, held; its native struct property.
    unsafe { crate::script_call::property_of_kind(info.instance, name, RttiKind::Class as u8) }
        .map(|p| p as *mut [f32; 2])
        .ok_or_else(|| format!("no inkHudEntryInfo {name}"))
}
fn read_field(info: &Handle, name: &str) -> R<[f64; 2]> {
    // SAFETY: the field just found.
    Ok(v2(unsafe { *info_field(info, name)? }))
}
fn write_field(info: &Handle, name: &str, value: [f64; 2]) -> R<()> {
    // SAFETY: as above.
    unsafe { *info_field(info, name)? = [value[0] as f32, value[1] as f32] };
    Ok(())
}

/// The mod's exactPath(): each name a child of the one before, its name checked (a failed lookup can return the root).
fn exact_path(root: &Handle, names: &[&str]) -> R<Option<Handle>> {
    let mut widget = root.clone();
    for name in names {
        widget = by_path(&widget, name)?;
        if widget.is_null() || name_of(&widget)? != CName::hashed(name) {
            return Ok(None);
        }
    }
    Ok(Some(widget))
}
/// The mod's identityRoot(): a story identity card's root.
fn identity_root(root: &Handle) -> R<bool> {
    Ok(exact_path(root, &["SC_01", "CARD_00_info"])?.is_some()
        || exact_path(root, &["Main", "Pane1", "right", "right_panel", "text_up", "imprint_text"])?.is_some())
}

/// `layer:GetGameControllers()`: the weak references locked.
pub(super) fn game_controllers(layer: &Handle) -> R<Vec<Handle>> {
    // SAFETY: the layer's wrapper, held; the array result owned until it is read, its elements by their own type.
    unsafe {
        let array = method_owned(layer.instance, "GetGameControllers", &[]).ok_or("GetGameControllers failed")?;
        let class = red4ext_abi::rtti::object_class(layer.instance).ok_or("the layer has no class")?;
        let f = class.function(CName::hashed("GetGameControllers")).ok_or("no GetGameControllers")?;
        let ty: &IType = &*f.return_type.as_ref().ok_or("no result")?.ty;
        let inner = ty.array_inner().as_ref().ok_or("no element type")?;
        let weak = inner.kind() == RttiKind::WeakHandle as u8;
        if !weak && inner.kind() != RttiKind::Handle as u8 {
            return Err("the controllers are no references".into());
        }
        let storage = array.as_ptr() as *mut c_void;
        let mut out = Vec::new();
        for i in 0..ty.array_length(storage) {
            let element = ty.array_element(storage, i);
            if element.is_null() {
                continue;
            }
            out.push(if weak { (*(element as *const WeakHandle)).lock() } else { (*(element as *const Handle)).clone() });
        }
        Ok(out)
    }
}

/// The mod's handOver(): every root to the plugin; true when it took them all (else it is handed nothing).
fn hand_over(s: &State) -> R<bool> {
    use crate::hud_natives::{panel_root, panel_roots_begin, panel_subtitle};
    panel_roots_begin();
    let mut all = true;
    for root in &s.gaze {
        let parent = h(root, "GetParentWidget", &[])?;
        if parent.is_null() {
            continue;
        }
        all = panel_root(root.clone(), parent, Handle::null(), 8, 0.0) && all;
    }
    for phone in &s.phones {
        let flags = phone.scanner as i32
            + 2 * phone.window_origin as i32
            + 4 * phone.interaction as i32
            + 16 * phone.left_pad as i32;
        let flags = flags + 32 * phone.phone as i32; // HUD-05: the phone's roots (hud_panel.lua's handOver); r102: 32, 16 is 0.2.8.5's left pad
        all = panel_root(phone.root.clone(), phone.window.clone(), phone.info.clone(), flags, phone.padding as f32) && all;
    }
    for subtitle in &s.subtitles {
        all = panel_subtitle(subtitle.root.clone(), subtitle.window.clone(), subtitle.info.clone(), subtitle.panel.clone()) && all;
    }
    if !all {
        panel_roots_begin();
    }
    Ok(all)
}

/// The once-a-second scan of the layer's controllers.
fn scan(s: &mut State, layer: &Handle) -> R<()> {
    s.phones.clear();
    s.gaze.clear();
    s.subtitles.clear();
    let mut phone_window = Handle::null(); // HUD-05
    // Refresh cached virtual window once a second in case the HUD layer swapped it.
    s.last_layer = 0;
    for controller in game_controllers(layer)? {
        if controller.is_null() {
            continue;
        }
        // SAFETY: `controller` is a live held handle; reading its RTTI class directly avoids ~80 VM calls/sec.
        let class = match unsafe { red4ext_abi::rtti::object_class(controller.instance) } {
            Some(c) => c.class_name(),
            None => CName(m::<u64>(&controller, "GetClassName", &[])?),
        };
        super::hud_hints::found(class, &controller);
        // HUD-05: the phone's controller (hud_panel.lua's phoneController): its window takes the lists, its button is
        // hidden with the clean HUD.
        if class == CName::hashed("NewHudPhoneGameController") {
            phone_window = controller.clone();
        }
        if class == CName::hashed("CrosshairGameControllerPersistentDot") || class == CName::hashed("BraindanceGameController") {
            // Laid out about the screen's middle, as the dot is: both are moved onto the gaze (a missing or detached
            // root is skipped so an inactive Braindance/dot controller never aborts native hand_over).
            let root = h(&controller, "GetRootWidget", &[])?;
            if !root.is_null() && !h(&root, "GetParentWidget", &[])?.is_null() {
                s.gaze.push(root);
            }
        } else if class == CName::hashed("SubtitlesGameController") {
            let root = h(&controller, "GetRootWidget", &[])?;
            if root.is_null() {
                continue;
            }
            let window = h(&root, "GetParentWidget", &[])?;
            let info = h(&root, "GetUserData", &[Value::U64(CName::hashed("inkHudEntryInfo").0)])?;
            let panel = by_path(&root, "mainPanel")?;
            if !info.is_null() && !panel.is_null() && !window.is_null() && is_a_fast(&window, CLASS_VIRTUAL_WINDOW) {
                // The crop as the info holds it now. (The mod meant to keep a known root's earlier bounds, but CET's
                // references have no equality -- each call hands out a new wrapper -- so its `old.root == root` never
                // held: the info's current crop is what it always used.)
                let (offset, size) = (read_field(&info, "offset")?, read_field(&info, "size")?);
                let b = [offset[0], offset[1], size[0], size[1]];
                s.subtitles.push(Subtitle { root, window, info, panel, x: b[0], y: b[1], width: b[2], height: b[3], was_active: None });
            }
        } else if let Some(&(_, name)) = PHONE_CLASSES.iter().find(|&&(h, _)| h == class) {
            let mut root = h(&controller, "GetRootWidget", &[])?;
            let mut window = if root.is_null() { Handle::null() } else { h(&root, "GetParentWidget", &[])? };
            // The sniper HUD is a child of the shared briefing entry's root: that existing window is captured.
            if name == "hudSniperNestController" && !window.is_null() && name_of(&window)? == CName::hashed("Root") {
                root = window;
                window = h(&root, "GetParentWidget", &[])?;
            }
            // Hit and kill markers: a 1x1 root centred with anchorPoint (0,0), the markers spawned around it.
            let hit_marker = name == "TargetHitIndicatorGameController";
            // Vertical quick-slot / phone HUD groups: expand only the left edge of the separate-window crop so VR
            // button hints drawn to the left of each element render unclipped while every icon stays at its exact position.
            let left_pad = matches!(
                name,
                "NewHudPhoneGameController"
                    | "HudPhoneGameController"
                    | "HotkeysWidgetController"
                    | "HotkeyConsumableWidgetController"
            );
            if !root.is_null()
                && (hit_marker || left_pad || name_of(&root)? == CName::hashed("Root"))
                && !window.is_null()
                && is_a_fast(&window, CLASS_VIRTUAL_WINDOW)
                && (name != "CustomAnimationsHudGameController" || identity_root(&root)?)
            {
                let mut info = h(&root, "GetUserData", &[Value::U64(CName::hashed("inkHudEntryInfo").0)])?;
                if info.is_null() {
                    let class = red4ext_abi::rtti::RttiSystem::get()
                        .and_then(|r| r.get_class(CName::hashed("inkHudEntryInfo")))
                        .ok_or("no inkHudEntryInfo class")?;
                    // SAFETY: a new instance owned by the handle made for it.
                    info = unsafe { Handle::from_instance(class.create_instance()) };
                    write_field(&info, "offset", [0.0, 0.0])?;
                    m::<()>(&root, "SetUserData", &[Value::Handle(&info)])?;
                }
                s.phones.push(Phone {
                    root,
                    window,
                    info,
                    padding: if name == "CustomAnimationsHudGameController" {
                        32.0
                    } else if hit_marker {
                        160.0
                    } else if left_pad {
                        180.0
                    } else {
                        0.0
                    },
                    scanner: name == "gameuiScannerGameController",
                    window_origin: name == "scannerDetailsGameController" || name == "hudSniperNestController" || hit_marker,
                    interaction: name == "gameuiInteractionsHubGameController",
                    left_pad,
                    was_active: None,
                    phone: name == "NewHudPhoneGameController" || name == "HudPhoneGameController", // HUD-05
                });
            }
        }
    }
    list_window(&phone_window); // HUD-05
    let was_native = s.native;
    s.native = crate::hud_natives::panel_roots_native();
    if s.native {
        s.native = hand_over(s).unwrap_or(false);
    } else if was_native {
        crate::hud_natives::panel_roots_begin();
    }
    let found = s.gaze.len() + s.phones.len() + s.subtitles.len();
    if found > 0 && !FOUND.swap(true, std::sync::atomic::Ordering::Relaxed) {
        *FOUND_PENDING.lock().unwrap_or_else(|p| p.into_inner()) = Some(format!(
            "gaze={} phones={} subtitles={} native={}",
            s.gaze.len(),
            s.phones.len(),
            s.subtitles.len(),
            s.native
        ));
    }
    if REPORTED.first() {
        cvr_host::vlog!(
            "[mechanics] hud panel: scanned from Rust (gaze={} phones={} subtitles={} native={})\n",
            s.gaze.len(),
            s.phones.len(),
            s.subtitles.len(),
            s.native
        );
    }
    Ok(())
}

/// The script's upkeep of one phone root (the plugin's when it does it); true when its loot plate shows.
fn upkeep_phone(phone: &mut Phone) -> R<bool> {
    let active = shown(&phone.root)?;
    if !active && phone.was_active != Some(false) {
        // The last visible image cleared once on hide, a new source's included.
        invalidate(&phone.root)?;
        invalidate(&phone.window)?;
    }
    phone.was_active = Some(active);
    if !active {
        return Ok(false);
    }
    let mut loot_visible = false;
    if phone.interaction {
        // The loot plate and tooltip stay together in their native window; the two single-name children resolved
        // explicitly (a slash path can return the root).
        let top = by_path(&phone.root, "topWidgets")?;
        if !top.is_null() && name_of(&top)? == CName::hashed("topWidgets") {
            let loot = by_path(&top, "looting")?;
            loot_visible = !loot.is_null() && name_of(&loot)? == CName::hashed("looting") && shown(&loot)? && shown(&top)?;
        }
    }
    let size = m::<[f32; 2]>(&phone.root, "GetSize", &[]).map(v2)?;
    if size[0] > 0.0 && size[1] > 0.0 && size[0] <= 16384.0 && size[1] <= 16384.0 {
        let bounds = read_field(&phone.info, "size")?;
        let padding = phone.padding;
        let (mut x, mut y, mut width, mut height) = if phone.left_pad {
            (-padding, 0.0, size[0] + padding, size[1])
        } else {
            (-padding, -padding, size[0] + padding * 2.0, size[1] + padding * 2.0)
        };
        if phone.window_origin {
            // The root's offset within its source window is part of the crop.
            let origin = child_position(&phone.window, &phone.root)?;
            if origin[0].abs() < 16384.0 && origin[1].abs() < 16384.0 {
                (x, y) = (origin[0] - padding, origin[1] - padding);
            } else {
                [x, y] = read_field(&phone.info, "offset")?;
            }
        }
        if phone.scanner {
            // The scanner's 1920x1080 root holds a 3840x2160 overlay at (-960,-540): its real bounds captured.
            let border = exact_path(&phone.root, &["border"])?;
            let panel = exact_path(&phone.root, &["border", "scanner_overlay"])?;
            let measured = match (&border, &panel) {
                (Some(border), Some(panel)) => Some((
                    child_position(&phone.root, border)?,
                    child_position(border, panel)?,
                    child_size(border, panel)?,
                )),
                _ => None,
            };
            let origin = child_position(&phone.window, &phone.root)?;
            match measured {
                Some((a, b, sz))
                    if sz[0] > 0.0
                        && sz[1] > 0.0
                        && sz[0] < 16384.0
                        && sz[1] < 16384.0
                        && (origin[0] + a[0] + b[0]).abs() < 16384.0
                        && (origin[1] + a[1] + b[1]).abs() < 16384.0 =>
                {
                    let (px, py) = (origin[0] + a[0] + b[0], origin[1] + a[1] + b[1]);
                    let cx = (px + sz[0] * 0.5).floor();
                    let cy = (py + sz[1] * 0.5).floor();
                    let mut half_w = (sz[0] * 0.5 + 32.0).max(cx - origin[0]).max(origin[0] + size[0] - cx);
                    let mut half_h = (sz[1] * 0.5 + 32.0).max(cy - origin[1]).max(origin[1] + size[1] - cy);
                    if bounds[0] > 0.0 && bounds[1] > 0.0 && bounds[0] < 16384.0 && bounds[1] < 16384.0 {
                        half_w = half_w.max(bounds[0] * 0.5);
                        half_h = half_h.max(bounds[1] * 0.5);
                    }
                    half_w = half_w.ceil();
                    half_h = half_h.ceil();
                    x = cx - half_w;
                    y = cy - half_h;
                    width = 2.0 * half_w;
                    height = 2.0 * half_h;
                }
                _ if bounds[0] > 0.0 && bounds[1] > 0.0 => {
                    [x, y] = read_field(&phone.info, "offset")?;
                    (width, height) = (bounds[0], bounds[1]);
                }
                _ => {}
            }
        }
        if bounds[0] != width || bounds[1] != height {
            write_field(&phone.info, "size", [width, height])?;
            invalidate(&phone.root)?;
        }
        let offset = read_field(&phone.info, "offset")?;
        if (padding > 0.0 || phone.scanner || phone.window_origin) && (offset[0] != x || offset[1] != y) {
            write_field(&phone.info, "offset", [x, y])?;
            invalidate(&phone.root)?;
        }
        let window_size = m::<[f32; 2]>(&phone.window, "GetSize", &[]).map(v2)?;
        if window_size[0] != size[0] || window_size[1] != size[1] {
            let v = [size[0] as f32, size[1] as f32];
            // SAFETY: the window, held.
            unsafe { method_typed::<()>(phone.window.instance, "SetSize", &["Vector2"], &[Value::Ptr(v.as_ptr().cast())]) }
                .ok_or("SetSize failed")?;
        }
        // Fullscreen controllers cache their draw data differently from authored HUD tiles.
        invalidate(&phone.root)?;
        invalidate(&phone.window)?;
    }
    Ok(loot_visible)
}

/// The script's upkeep of one subtitle root: its crop grown around mainPanel (laid out above the 100px root).
fn upkeep_subtitle(subtitle: &mut Subtitle) -> R<()> {
    let active = shown(&subtitle.root)?;
    if !active && subtitle.was_active != Some(false) {
        invalidate(&subtitle.root)?;
        invalidate(&subtitle.window)?;
    }
    subtitle.was_active = Some(active);
    if !active {
        return Ok(());
    }
    let p = child_position(&subtitle.root, &subtitle.panel)?;
    let sz = child_size(&subtitle.root, &subtitle.panel)?;
    if sz[0] > 0.0 && sz[1] > 0.0 && sz[0] < 16384.0 && sz[1] < 16384.0 && p[0].abs() < 16384.0 && p[1].abs() < 16384.0 {
        let x = subtitle.x.min((p[0] - 32.0).floor());
        let y = subtitle.y.min((p[1] - 32.0).floor());
        let width = subtitle.width.max((p[0] + sz[0] + 32.0 - x).ceil());
        let height = subtitle.height.max((p[1] + sz[1] + 32.0 - y).ceil());
        let (offset, bounds) = (read_field(&subtitle.info, "offset")?, read_field(&subtitle.info, "size")?);
        if offset[0] != x || offset[1] != y || bounds[0] != width || bounds[1] != height {
            write_field(&subtitle.info, "offset", [x, y])?;
            write_field(&subtitle.info, "size", [width, height])?;
        }
        invalidate(&subtitle.root)?;
        invalidate(&subtitle.window)?;
    }
    Ok(())
}

/// The mod's updatePhoneBounds(): the scan once a second, the script's upkeep when the plugin does not do it; the loot
/// plate's visibility.
fn update_phone_bounds(s: &mut State, layer: &Handle) -> R<bool> {
    if layer.is_null() {
        s.phones.clear();
        s.subtitles.clear();
        s.gaze.clear();
        super::hud_hints::reset();
        s.scan_second = -1;
        if s.native {
            let _ = hand_over(s);
        }
        return Ok(false);
    }
    let second = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    if second != s.scan_second {
        s.scan_second = second;
        scan(s, layer)?;
    }
    phone_tick(); // HUD-05: the phone's report and the lists in the hand (hud_panel.lua's pcall(updatePhone, layer))
    if s.native {
        return Ok(false);
    }
    let mut loot_visible = false;
    for phone in &mut s.phones {
        loot_visible = upkeep_phone(phone)? || loot_visible;
    }
    for subtitle in &mut s.subtitles {
        upkeep_subtitle(subtitle)?;
    }
    Ok(loot_visible)
}

/// The mod's tickHud(): the scan and upkeep, then the panels' update; the number of sprites.
fn tick_hud(s: &mut State) -> R<i32> {
    let layer = crate::engine_objects::layer_wrapper(CName::hashed("inkHUDLayer").0);
    let loot_visible = match update_phone_bounds(s, &layer) {
        Ok(visible) => {
            s.phone_error = None;
            visible
        }
        Err(e) => {
            if s.phone_error.as_deref() != Some(e.as_str()) {
                log!("[Stereo.HUD phone] {e}\n");
                s.phone_error = Some(e);
            }
            s.phones.clear();
            s.subtitles.clear();
            s.scan_second = -1;
            false
        }
    };
    let window = if layer.is_null() {
        s.last_layer = 0;
        s.cached_window = WeakHandle::null();
        Handle::null()
    } else {
        let layer_ptr = layer.instance as usize;
        let locked = if s.last_layer == layer_ptr {
            s.cached_window.lock()
        } else {
            Handle::null()
        };
        if !locked.is_null() {
            locked
        } else {
            let w = h(&layer, "GetVirtualWindow", &[])?;
            s.last_layer = layer_ptr;
            s.cached_window = if w.is_null() { WeakHandle::null() } else { WeakHandle::from_handle(&w) };
            w
        }
    };
    // SAFETY: the window held for the call, on the main thread.
    let sprites = unsafe { crate::hud_natives::panel_update(window, loot_visible) };
    if let Some(found) = FOUND_PENDING.lock().unwrap_or_else(|p| p.into_inner()).take() {
        cvr_host::vlog!("[mechanics] hud panel: first roots found from Rust ({found}), the panels' update answered {sprites}\n");
    }
    Ok(sprites)
}

/// The mod's tick: every frame.
pub(in crate::mechanics) fn tick() {
    // HUD-07 (our r35): before the panels, as hud_panel.lua M.tick ran hudFixTick before tickHud
    fix_tick();
    let mut s = STATE.lock().unwrap_or_else(|p| p.into_inner());
    match tick_hud(&mut s) {
        Ok(_) => s.error = None,
        Err(e) => {
            if s.error.as_deref() != Some(e.as_str()) {
                log!("[Stereo.HUD] {e}\n");
                s.error = Some(e);
            }
        }
    }
}

/// The mod's shutdown: the panels' update with nothing.
pub(in crate::mechanics) fn shutdown() {
    // SAFETY: a null window.
    unsafe { crate::hud_natives::panel_update(Handle::null(), false) };
}

/// Drop cached HUD panel widget handles without script calls before world teardown.
pub(in crate::mechanics) fn detach() {
    let old = {
        let mut s = STATE.lock().unwrap_or_else(|p| p.into_inner());
        s.scan_second = -1;
        s.last_layer = 0;
        (
            std::mem::take(&mut s.phones),
            std::mem::take(&mut s.subtitles),
            std::mem::take(&mut s.gaze),
            std::mem::replace(&mut s.cached_window, WeakHandle::null()),
        )
    };
    drop(old);
}


/// Looked at so often; the scanner closed so long first; the late pass; the mends' gap and count; passes said.
const FIX_EVERY: f64 = 0.25;
const FIX_SETTLE: f64 = 1.0;
const FIX_AGAIN: f64 = 2.0;
const FIX_GAP: f64 = 3.0;
const FIX_TRIES: u32 = 3;
const FIX_TOLD: u32 = 5;
const FIX_OFF: &str = "CyberpunkVRPort_Stereo\\hud_context_fix_off.txt";

/// hud_panel.lua hudFixTick's `F`: on (None until the switch is read), the next look, the vision state and the car
/// last seen, since when all is quiet, when the scanner closed, the late pass, the mends tried and when, given up,
/// the passes made, the reads refused (said once each), the last failure said.
struct Fix {
    start: Instant,
    on: Option<bool>,
    next: f64,
    vision: i32,
    mounted: bool,
    quiet_since: Option<f64>,
    closed_at: Option<f64>,
    again: Option<f64>,
    tries: u32,
    last_at: f64,
    gave_up: bool,
    passes: u32,
    failed: Vec<&'static str>,
    error: Option<String>,
}
static FIX: Mutex<Option<Fix>> = Mutex::new(None);
/// Why the scanner's contexts are to be popped next (hud_panel.lua hudFixArm): its own lock, never held across a call
/// into the game, so a shard closing inside one can arm it.
static FIX_ARM: Mutex<Option<&'static str>> = Mutex::new(None);

/// HUD-07: the scanner's contexts popped once all is quiet, for `why`; the first reason armed is kept.
pub(in crate::mechanics) fn hud_fix_arm(why: &'static str) {
    let mut arm = FIX_ARM.lock().unwrap_or_else(|p| p.into_inner());
    if arm.is_none() {
        *arm = Some(why);
    }
}
fn fix_log(text: &str) {
    log!("[VRHudPanel] HUD: {text} (from Rust)\n");
}
/// A read or a write the game refused: said once each, and None (not known).
fn fix_call<T>(f: &mut Fix, what: &'static str, run: impl FnOnce() -> R<T>) -> Option<T> {
    match run() {
        Ok(v) => Some(v),
        Err(e) => {
            if !f.failed.contains(&what) {
                f.failed.push(what);
                fix_log(&format!("{what} could not be used: {e}"));
            }
            None
        }
    }
}
fn yes(v: Option<bool>) -> bool {
    v == Some(true)
}
fn fix_bool(o: &Handle, name: &str) -> R<bool> {
    rt::call(o, name, &[]).map(|r| Val::of(&r).bool()).ok_or_else(|| format!("{name} failed"))
}
/// `Game.GetBlackboardSystem():Get(def)` and the field's id in the definition.
fn fix_board(defs: &Handle, def: &str, field: &str) -> R<(Handle, *mut c_void)> {
    let d = super::boards::definition(defs, def)?;
    let board = super::boards::system_board(d)?;
    if board.is_null() {
        return Err(format!("no {def} board"));
    }
    Ok((board, super::boards::field(d, field)?))
}
fn fix_flag(defs: &Handle, def: &str, field: &str) -> R<bool> {
    let (board, id) = fix_board(defs, def, field)?;
    super::boards::get::<bool>(&board, "GetBool", id)
}
/// The flag set false with its listeners told (SetBool's forceFire), as the game closes it.
fn fix_clear(defs: &Handle, def: &str, field: &str) -> R<()> {
    let (board, id) = fix_board(defs, def, field)?;
    rt::call(&board, "SetBool", &[A::P(id.cast_const()), A::B(false), A::B(true)]).map(|_| ()).ok_or_else(|| "SetBool failed".into())
}
fn fix_field(hm: &Handle, field: &str) -> R<bool> {
    rt::field(hm, field).map(|v| v.bool()).ok_or_else(|| format!("no {field}"))
}
fn fix_forget(hm: &Handle, field: &str) -> R<()> {
    let v = rt::field(hm, field).ok_or_else(|| format!("no {field}"))?;
    super::menu_rt::write(&v, 0.0);
    Ok(())
}
fn scriptable(name: &str) -> Handle {
    rt::obj(&super::game_system("GetScriptableSystemsContainer"), "Get", &[A::Name(CName::hashed(name).0)])
}
/// What is up (hud_panel.lua hudFixTick's read): None where the game would not say.
struct Seen {
    scanner: Option<bool>,
    quickhack: Option<bool>,
    overclock: Option<bool>,
    menu: Option<bool>,
    popup: Option<bool>,
    braindance: Option<bool>,
    photo: Option<bool>,
    paused: Option<bool>,
    takeover: Option<bool>,
    hm: Handle,
    breach: Option<bool>,
    hm_scanner: Option<bool>,
    hm_quickhack: Option<bool>,
    hm_overclock: Option<bool>,
}
fn fix_read(f: &mut Fix, defs: &Handle) -> Seen {
    let mut flag = |what: &'static str, def: &str, field: &str| fix_call(f, what, || fix_flag(defs, def, field));
    let scanner = flag("UI_Scanner.UIVisible", "UI_Scanner", "UIVisible");
    let quickhack = flag("UI_QuickSlotsData.quickhackPanelOpen", "UI_QuickSlotsData", "quickhackPanelOpen");
    let overclock = flag("UI_QuickSlotsData.quickhackPanelKeepContext", "UI_QuickSlotsData", "quickhackPanelKeepContext");
    let menu = flag("UI_System.IsInMenu", "UI_System", "IsInMenu");
    let popup = flag("UIGameData.Popup_IsShown", "UIGameData", "Popup_IsShown");
    let braindance = flag("Braindance.IsActive", "Braindance", "IsActive");
    let photo = flag("PhotoMode.IsActive", "PhotoMode", "IsActive");
    let paused = fix_call(f, "the game's pause", || {
        let requests = super::requests_handler()?;
        if requests.is_null() {
            return Err("no system requests handler".into());
        }
        Ok(fix_bool(&requests, "IsPreGame")? || fix_bool(&requests, "IsGamePaused")?)
    });
    let takeover = fix_call(f, "TakeOverControlSystem", || {
        let system = scriptable("TakeOverControlSystem");
        let object = rt::call(&system, "GetControlledObject", &[]).ok_or("GetControlledObject failed")?;
        Ok(!Val::of(&object).handle().is_null())
    });
    let hm = scriptable("HUDManager");
    let (mut breach, mut hm_scanner, mut hm_quickhack, mut hm_overclock) = (None, None, None, None);
    if !hm.is_null() {
        breach = fix_call(f, "HUDManager.IsHackingMinigameActive", || fix_bool(&hm, "IsHackingMinigameActive"));
        hm_scanner = fix_call(f, "HUDManager.m_uiScannerVisible", || fix_field(&hm, "m_uiScannerVisible"));
        hm_quickhack = fix_call(f, "HUDManager.m_uiQuickHackVisible", || fix_field(&hm, "m_uiQuickHackVisible"));
        hm_overclock = fix_call(f, "HUDManager.m_uiQuickHackKeepContext", || fix_field(&hm, "m_uiQuickHackKeepContext"));
    }
    Seen { scanner, quickhack, overclock, menu, popup, braindance, photo, paused, takeover, hm, breach, hm_scanner, hm_quickhack, hm_overclock }
}
/// QuickHack and Scanning popped, twice over.
fn pops() -> R<()> {
    let ui = super::game_system("GetUISystem");
    if ui.is_null() {
        return Err("no UI system".into());
    }
    // (by the enum's own values, none taken for Default should one not be found)
    let context = |c: &str| crate::script_call::enum_value("UIGameContext", c).ok_or_else(|| format!("no UIGameContext.{c}"));
    let (quickhack, scanning) = (context("QuickHack")?, context("Scanning")?);
    for c in [quickhack, scanning, quickhack, scanning] {
        rt::call(&ui, "PopGameContext", &[A::N(c as f64)]).ok_or("PopGameContext failed")?;
    }
    Ok(())
}
/// The flags the game left open closed as it closes them, its memory of them forgotten, and the two popped.
fn mend(f: &mut Fix, defs: &Handle, s: &Seen, open: &[&str], now: f64) {
    if yes(s.scanner) || yes(s.hm_scanner) {
        fix_call(f, "UI_Scanner.UIVisible, set", || fix_clear(defs, "UI_Scanner", "UIVisible"));
    }
    if yes(s.quickhack) || yes(s.hm_quickhack) {
        fix_call(f, "UI_QuickSlotsData.quickhackPanelOpen, set", || fix_clear(defs, "UI_QuickSlotsData", "quickhackPanelOpen"));
    }
    if !s.hm.is_null() {
        // (looked at again: the flag's listeners may have reached it)
        if yes(fix_call(f, "HUDManager.m_uiScannerVisible", || fix_field(&s.hm, "m_uiScannerVisible"))) {
            fix_call(f, "HUDManager.m_uiScannerVisible, set", || fix_forget(&s.hm, "m_uiScannerVisible"));
        }
        if yes(fix_call(f, "HUDManager.m_uiQuickHackVisible", || fix_field(&s.hm, "m_uiQuickHackVisible"))) {
            fix_call(f, "HUDManager.m_uiQuickHackVisible, set", || fix_forget(&s.hm, "m_uiQuickHackVisible"));
        }
    }
    fix_call(f, "UISystem.PopGameContext", pops);
    fix_log(&format!(
        "{} after the scanner closed the game still had {} open: closed as the game closes it, and the scanner's two contexts popped (try {} of {FIX_TRIES})",
        f.closed_at.map_or_else(|| "long".to_string(), |at| format!("{:.1} s", now - at)),
        open.join(" and "),
        f.tries
    ));
}
fn fix_frame(f: &mut Fix, now: f64) -> R<()> {
    if f.on == Some(false) {
        return Ok(());
    }
    let player = super::belt::player();
    if player.is_null() {
        (f.vision, f.mounted, f.quiet_since, f.again) = (0, false, None, None);
        *FIX_ARM.lock().unwrap_or_else(|p| p.into_inner()) = None;
        return Ok(());
    }
    let defs = super::boards::defs()?;
    if f.on.is_none() {
        let on = std::fs::File::open(cvr_host::paths::file(cvr_host::paths::Folder::Lua, FIX_OFF)).is_err();
        f.on = Some(on);
        fix_log(if on {
            "watching for a scanner context the game leaves standing (hud_context_fix_off.txt turns it off)"
        } else {
            "a scanner context the game leaves standing is left to it: hud_context_fix_off.txt is there"
        });
        if !on {
            return Ok(());
        }
    }
    // every frame, so that a quick tap of the scanner is seen
    let psm = rt::obj(&player, "GetPlayerStateMachineBlackboard", &[]);
    let vision = if psm.is_null() {
        0
    } else {
        let d = super::boards::definition(&defs, "PlayerStateMachine")?;
        super::boards::get::<i32>(&psm, "GetInt", super::boards::field(d, "Vision")?)?
    };
    if vision != 0 {
        (f.quiet_since, f.again) = (None, None);
    } else if f.vision != 0 {
        hud_fix_arm("the scanner closed");
        f.closed_at = Some(now);
    }
    f.vision = vision;
    if now < f.next {
        return Ok(());
    }
    f.next = now + FIX_EVERY;
    let mounted = !rt::global_obj("GetMountedVehicle", &[A::H(&player)]).is_null();
    if f.mounted && !mounted {
        hud_fix_arm("V got out of a car");
    }
    f.mounted = mounted;
    let s = fix_read(f, &defs);
    if vision != 0
        || s.paused != Some(false)
        || s.menu != Some(false)
        || yes(s.popup)
        || yes(s.braindance)
        || yes(s.photo)
        || yes(s.takeover)
        || yes(s.breach)
        || yes(s.overclock)
        || yes(s.hm_overclock)
        || super::data_shard::busy()
        || list_in_hand() // HUD-05: a list in the hand (hud_panel.lua's car.root)
    {
        f.quiet_since = None;
        return Ok(());
    }
    if now - *f.quiet_since.get_or_insert(now) < FIX_SETTLE {
        return Ok(());
    }
    let mut open = Vec::new();
    if yes(s.scanner) {
        open.push("the scanner (UI_Scanner.UIVisible)");
    }
    if yes(s.quickhack) {
        open.push("the quickhack panel (quickhackPanelOpen)");
    }
    if yes(s.hm_scanner) && !yes(s.scanner) {
        open.push("the scanner in HUDManager's memory");
    }
    if yes(s.hm_quickhack) && !yes(s.quickhack) {
        open.push("the quickhack panel in HUDManager's memory");
    }
    if !open.is_empty() {
        if mounted || f.gave_up || now - f.last_at < FIX_GAP {
            return Ok(());
        }
        if f.tries >= FIX_TRIES {
            f.gave_up = true;
            fix_log(&format!("the game still has {} open after {FIX_TRIES} tries: left to it until it closes", open.join(" and ")));
            return Ok(());
        }
        (f.tries, f.last_at) = (f.tries + 1, now);
        mend(f, &defs, &s, &open, now);
        *FIX_ARM.lock().unwrap_or_else(|p| p.into_inner()) = None;
        f.again = Some(now + FIX_AGAIN);
        return Ok(());
    }
    (f.tries, f.gave_up) = (0, false);
    let armed = FIX_ARM.lock().unwrap_or_else(|p| p.into_inner()).take();
    let why = if let Some(why) = armed {
        f.again = Some(now + FIX_AGAIN);
        format!("all quiet a second after {why}")
    } else if f.again.is_some_and(|t| now >= t) {
        f.again = None;
        "again two seconds on, for a late one".to_string()
    } else {
        return Ok(());
    };
    if fix_call(f, "UISystem.PopGameContext", pops).is_none() {
        return Ok(());
    }
    f.passes += 1;
    // LOG-02 (r101): the pops only with the launcher's DEBUG
    if f.passes <= FIX_TOLD && cvr_host::log::verbose() {
        fix_log(&format!(
            "the scanner's two contexts popped, {why} ({}{})",
            f.passes,
            if f.passes == FIX_TOLD { "; not logged again this session" } else { "" }
        ));
    }
    Ok(())
}
/// HUD-07, every frame: a failure said once until another comes (hud_panel.lua M.tick's hudFixError).
fn fix_tick() {
    let mut g = FIX.lock().unwrap_or_else(|p| p.into_inner());
    let f = g.get_or_insert_with(|| Fix {
        start: Instant::now(),
        on: None,
        next: 0.0,
        vision: 0,
        mounted: false,
        quiet_since: None,
        closed_at: None,
        again: None,
        tries: 0,
        last_at: -100.0,
        gave_up: false,
        passes: 0,
        failed: Vec::new(),
        error: None,
    });
    let now = f.start.elapsed().as_secs_f64();
    if let Err(e) = fix_frame(f, now) {
        if f.error.as_deref() != Some(e.as_str()) {
            fix_log(&e);
            f.error = Some(e);
        }
    }
}

// ---------------------------------------------------------------- HUD-05: the phone's report, and the car and radio
// lists in the hand (our hud_panel.lua updatePhone, carInstall, carTake, carWatch, carBack, carGone; 2026-11-19).
//
// WHAT THE PHONE IS DOING, ten times a second: the game's active phone elements (UI_ComDevice.ActivatePhoneElements,
// with ContactsActive), and a list in the hand as one more of the phone's screens (hud_natives/phone.rs CAR_LIST),
// reported to the HUD natives: contacts, messages and a list go to the right hand, a call keeps its projection. While
// the clean HUD is on, the phone's tiny button (its phoneIconElement) is not drawn; it is again once the clean HUD goes
// off.
//
// THE CAR LIST AND THE RADIO LIST IN THE HAND, AS THE PHONE'S SCREENS ARE. The list a vehicle is called from and the
// list of radio stations are popups of their own (VehiclesManagerPopupGameController, VehicleRadioPopupGameController,
// both a BaseModalListPopupGameController) in the game's notifications layer, which is drawn straight into each eye:
// they have no picture of their own to put in the hand. So while the clean HUD is on and the phone is set to the right
// hand, a list's widget is moved into the phone's window as it opens and handed to the HUD natives, which take it for
// one more of the phone's screens: cropped to itself, in the right hand, as high as what it holds (the car list 22 cm
// for its 870 units; the radio list 44 cm for its 1600: "twice as big, it's currently a little small").
//   * A MARKER IS LEFT WHERE THE LIST WAS: an empty widget named as the list's own (vehicleIconContainer,
//     RadioportTitle), which force_fpp.rs looks for under a visible slot of the notifications to let B through to the
//     game. With the list moved out it would find nothing, and the list would stay open, unseen, taking A.
//   * THE RED WASH IS TAKEN OUT: each popup's root holds a `vignette`, the red wash over the whole view ("the giant red
//     background still appears"), hidden by visibility, which no animation of the game's writes, while the list is in
//     the hand.
//   * THE LIST CLOSES IN THE HAND ("when I leave, the entire UI pops up in front of me like in vanilla", when it was
//     put back as the game closed it): it is taken out of the phone's window once the game is done with it -- its
//     place in the notifications hidden or gone, time (which a list slows while it is up) run again for a second and a
//     half, or two and a half seconds after the game said it was closing it (Close), whichever comes first.
//   * AND A LIST IS NEVER LEFT UNSEEN: not drawn by the hand within a second of opening, or no longer drawn while it is
//     up and not closing, it goes back to where the game shows it, red wash and all; twice not drawn, and that list is
//     left to the game for the rest of the session. A step that fails leaves the list where the game put it, and the
//     log says which.
// "In front" and the clean HUD off leave the lists where the game shows them. The switch:
// CyberpunkVRPort_Stereo\car_list_off.txt (read once) leaves them to the game.
const LIST_OFF: &str = "CyberpunkVRPort_Stereo\\car_list_off.txt";
/// The class both lists come from (its OnPlayerAttach, OnInitialize and Close).
const LIST_BASE: &str = "BaseModalListPopupGameController";
/// Looked at so often (updatePhone's phoneNext); a list seen by its OnInitialize taken within LIST_PENDING; the hand's
/// first draw waited for LIST_DRAWN, and a pause in it as long; a list the game is closing waited out LIST_CLOSING;
/// time run again LIST_FAST after a list slowed it; seconds.
const LIST_EVERY: f64 = 0.1;
const LIST_PENDING: f64 = 1.0;
const LIST_DRAWN: f64 = 1.0;
const LIST_CLOSING: f64 = 2.5;
const LIST_FAST: f64 = 1.5;
/// Lists of a kind the hand did not draw before that kind is left to the game for the session.
const LIST_FAILS: u32 = 2;
/// SHD-01: the data shard's kind (LIST_KINDS), its own switch (data_shard.rs reads the same file), and how long a page
/// waits behind a list or another page still closing in the hand (2.5 s at most, list_watch).
const SHARD: usize = 2;
const SHARD_OFF: &str = "CyberpunkVRPort_Stereo\\shard_off.txt";
const SHARD_BEHIND: f64 = 3.0;

/// A list's popup (hud_panel.lua CAR_LISTS): its class, the marker it is known by, its name in the log, and metres for
/// one of its units in the hand (hud_natives/phone.rs hand_list_height).
struct ListKind {
    class: &'static str,
    marker: &'static core::ffi::CStr,
    name: &'static str,
    scale: f32,
}
const LIST_KINDS: [ListKind; 3] = [
    ListKind { class: "VehiclesManagerPopupGameController", marker: c"vehicleIconContainer", name: "car list", scale: 0.22 / 870.0 },
    ListKind { class: "VehicleRadioPopupGameController", marker: c"RadioportTitle", name: "radio list", scale: 0.44 / 1600.0 },
    // SHD-01: a data shard's page (hud_panel.lua SHARD): its marker a name the game's own scripts use (the shard's
    // popup data), as the page has none of its own a check could look for; 22 cm for a thousand of its units, a page
    // held to read (r30: at 32 cm its corners were 40-45 degrees off its face)
    ListKind { class: "ShardNotificationController", marker: c"ShardReadPopupData", name: "data shard", scale: 0.22 / 1000.0 },
];
fn marker_name(kind: &ListKind) -> CName {
    CName::hashed(kind.marker.to_str().unwrap_or(""))
}
/// The list in the hand (hud_panel.lua's car): its root, the slot and the container it was in, the marker left there,
/// the red washes hidden, its kind; when it was taken and last drawn, whether it has been drawn, time seen slowed and
/// since when it runs again, when the game said it was closing it.
struct InHand {
    root: Handle,
    slot: Handle,
    cont: Handle,
    marker: Handle,
    washes: Vec<Handle>,
    kind: usize,
    since: Instant,
    last: Instant,
    drawn: bool,
    slow_seen: bool,
    fast_since: Option<Instant>,
    closing: Option<Instant>,
    /// SHD-01: the shard being read when a page was taken (data_shard.rs current; 0 for a list, or a page taken as it
    /// opened, before its pause said so)
    wait: u32,
}
/// A list seen by its OnInitialize, taken at the next look should its OnPlayerAttach not have taken it.
struct Pending {
    this: WeakHandle,
    kind: usize,
    at: Instant,
    /// SHD-01: a page waiting behind what is in the hand (its root): the shard it is (0 for none)
    wait: u32,
    behind: usize,
}
/// The hooks put in, each kind's lists not drawn, the list in the hand, one pending, the next look; the phone's
/// controller (the scan's) and its button while the clean HUD hides it; the last failure said.
struct Lists {
    installed: bool,
    fails: [u32; 3],
    car: Option<InHand>,
    pending: Option<Pending>,
    next: Option<Instant>,
    window: WeakHandle,
    icon: WeakHandle,
    error: Option<String>,
}
// SAFETY: the handles are made, used and dropped on the game's main thread (the mechanics' tick, the popups' hooks).
unsafe impl Send for Lists {}
static LISTS: Mutex<Lists> = Mutex::new(Lists {
    installed: false,
    fails: [0; 3],
    car: None,
    pending: None,
    next: None,
    window: WeakHandle::null(),
    icon: WeakHandle::null(),
    error: None,
});
/// A list is in the hand (read by HUD-07's quiet test without the lock).
static LIST_UP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn lists() -> std::sync::MutexGuard<'static, Lists> {
    LISTS.lock().unwrap_or_else(|p| p.into_inner())
}
/// For the popups' hooks: never waiting (a hook run from inside a look is let go).
fn lists_try() -> Option<std::sync::MutexGuard<'static, Lists>> {
    match LISTS.try_lock() {
        Ok(l) => Some(l),
        Err(std::sync::TryLockError::Poisoned(p)) => Some(p.into_inner()),
        Err(std::sync::TryLockError::WouldBlock) => None,
    }
}
fn list_in_hand() -> bool {
    LIST_UP.load(std::sync::atomic::Ordering::Relaxed)
}
/// The scan's phone controller (null with none).
fn list_window(controller: &Handle) {
    lists().window = if controller.is_null() { WeakHandle::null() } else { WeakHandle::from_handle(controller) };
}
fn list_log(kind: Option<usize>, text: &str) {
    log!("[VRHudPanel] {}: {text} (from Rust)\n", kind.map_or("list", |k| LIST_KINDS[k].name));
}
/// The hand takes lists: the clean HUD on, the phone set to the right hand.
fn hand_on() -> bool {
    cvr_settings::hud_layout::hud_clean() != 0 && cvr_settings::hud_layout::phone_hand() != 0
}
fn named(w: &Handle) -> String {
    match name_of(w).map(|n| n.text()) {
        Ok(t) if !t.is_empty() => t.to_string(),
        _ => "?".to_string(),
    }
}
/// A compound's children (a leaf widget has no GetNumChildren: none, and no call made).
fn kids(w: &Handle) -> i32 {
    // SAFETY: the widget, held.
    if w.is_null() || unsafe { crate::script_call::find_function(w.instance, "GetNumChildren", 0) }.is_none() {
        return 0;
    }
    m::<i32>(w, "GetNumChildren", &[]).unwrap_or(0)
}
fn kid(w: &Handle, i: i32) -> Handle {
    h(w, "GetWidgetByIndex", &[Value::Int32(i)]).unwrap_or_else(|_| Handle::null())
}
/// carHas: a widget of that name under `w`, six deep at most.
fn has_named(w: &Handle, want: CName, depth: u32) -> bool {
    depth <= 6
        && (0..kids(w)).any(|i| {
            let c = kid(w, i);
            !c.is_null() && (name_of(&c).is_ok_and(|n| n == want) || has_named(&c, want, depth + 1))
        })
}

/// OnPlayerAttach, After: a list is taken as it opens -- each class by its own name, and the radio's by the class both
/// come from too (a class with no OnPlayerAttach of its own hooks its parent's; the instance is asked what it is).
fn list_attach(call: &mut crate::script_hooks::Call, kind: usize) {
    let this = call.this();
    if let Some(mut l) = lists_try() {
        list_take(&mut l, &this, kind);
    }
}
fn list_attach_car(call: &mut crate::script_hooks::Call) {
    list_attach(call, 0);
}
fn list_attach_radio(call: &mut crate::script_hooks::Call) {
    list_attach(call, 1);
}
/// OnInitialize, After: a list not taken as it opened is taken at the next look, before it has been up for a second.
fn list_init(call: &mut crate::script_hooks::Call) {
    let this = call.this();
    let Some(mut l) = lists_try() else { return };
    if l.car.is_some() {
        return;
    }
    if let Some(kind) = (0..LIST_KINDS.len()).find(|&k| is_a_fast(&this, CName::hashed(LIST_KINDS[k].class))) {
        l.pending = Some(Pending { this: WeakHandle::from_handle(&this), kind, at: Instant::now(), wait: 0, behind: 0 });
        l.next = None;
    }
}
/// SHD-01: the shard's OnPlayerAttach, After: its page taken as it opens (once it is shown: data_shard.rs keeps it out
/// of sight for the neck first, and shard_shown takes it then).
fn shard_attach(call: &mut crate::script_hooks::Call) {
    list_attach(call, SHARD);
}
/// Close, Before: the game's own word that it is closing the list in the hand; from then on it is only waited out,
/// never put back.
fn list_close(call: &mut crate::script_hooks::Call) {
    let this = call.this();
    let Some(mut l) = lists_try() else { return };
    let Some(car) = l.car.as_mut() else { return };
    if car.closing.is_none() && is_a_fast(&this, CName::hashed(LIST_KINDS[car.kind].class)) {
        car.closing = Some(Instant::now());
        list_log(Some(car.kind), "the game is closing it");
    }
}
/// carInstall, once, at the first look the port's hooks may go in: the switch read, the popups' functions hooked.
fn list_install(l: &mut Lists) {
    use crate::script_hooks::{install, HookFn, Kind};
    if l.installed || !super::coop_gate::hooks_may_install() {
        return;
    }
    l.installed = true;
    // SHD-01: a data shard's page, its own switch first (hud_panel.lua shardInstall): car_list_off.txt leaves the
    // shards in the hand
    if std::fs::File::open(cvr_host::paths::file(cvr_host::paths::Folder::Lua, SHARD_OFF)).is_ok() {
        l.fails[SHARD] = LIST_FAILS;
    } else {
        let said = |on: bool| if on { "on" } else { "not hooked" };
        let class = LIST_KINDS[SHARD].class;
        let attach = install(class, "OnPlayerAttach", Kind::After, shard_attach);
        let init = install(class, "OnInitialize", Kind::After, list_init);
        let close = install(class, "Close", Kind::Before, list_close);
        list_log(
            Some(SHARD),
            &format!(
                "its page goes to the right hand like the phone's screens once it is shown, while the clean HUD is on and the phone is set there (OnPlayerAttach {}, OnInitialize {}, Close {})",
                said(attach),
                said(init),
                said(close)
            ),
        );
    }
    if std::fs::File::open(cvr_host::paths::file(cvr_host::paths::Folder::Lua, LIST_OFF)).is_ok() {
        l.fails[..SHARD].fill(LIST_FAILS);
        list_log(None, "left to the game: car_list_off.txt is there");
        return;
    }
    let attach: [HookFn; 2] = [list_attach_car, list_attach_radio];
    for (k, kind) in LIST_KINDS[..SHARD].iter().enumerate() {
        if !install(kind.class, "OnPlayerAttach", Kind::After, attach[k]) {
            list_log(Some(k), "not watched by its own class");
        }
    }
    let said = |on: bool| if on { "on" } else { "not hooked" };
    let base = install(LIST_BASE, "OnPlayerAttach", Kind::After, list_attach_radio);
    let init = install(LIST_BASE, "OnInitialize", Kind::After, list_init);
    let close = install(LIST_BASE, "Close", Kind::Before, list_close);
    list_log(
        None,
        &format!(
            "the car and radio lists go to the right hand while the clean HUD is on and the phone is set there (OnPlayerAttach {}, OnInitialize {}, Close {})",
            said(base),
            said(init),
            said(close)
        ),
    );
}
/// carTake: the list's popup moved into the phone's window and handed to the hand.
fn list_take(l: &mut Lists, this: &Handle, kind: usize) {
    // SHD-01: never a page kept out of sight for the neck (it is taken as it is shown)
    if kind == SHARD && super::data_shard::waiting() {
        return;
    }
    if l.car.is_some() || !hand_on() || l.fails[kind] >= LIST_FAILS || !is_a_fast(this, CName::hashed(LIST_KINDS[kind].class)) {
        return;
    }
    let k = &LIST_KINDS[kind];
    let window = l.window.lock();
    let (mut slot, mut marker) = (Handle::null(), Handle::null());
    let taken = (|| -> R<InHand> {
        if window.is_null() {
            return Err("no phone window".into());
        }
        let host = h(&window, "GetRootCompoundWidget", &[])?;
        let root = h(this, "GetRootWidget", &[])?;
        if host.is_null() || root.is_null() {
            return Err("no widget".into());
        }
        slot = h(&root, "GetParentWidget", &[])?;
        if slot.is_null() {
            return Err("the list has no parent".into());
        }
        let cont = h(&slot, "GetParentWidget", &[])?;
        if cont.is_null() || name_of(&cont)? != CName::hashed("NotificationsContainer") {
            let under = if cont.is_null() { "nothing".to_string() } else { named(&cont) };
            return Err(format!("not where it was expected: under {}, under {under}", named(&slot)));
        }
        // (SHD-01: a page is not looked for: its marker is no name of its own)
        if kind != SHARD && !has_named(&slot, marker_name(k), 0) {
            return Err(format!("no {} in it", k.marker.to_str().unwrap_or("?")));
        }
        marker = super::lobby_ink::new("inkCanvas");
        if marker.is_null() {
            return Err("no inkCanvas".into());
        }
        m::<()>(&marker, "SetName", &[Value::U64(CName::add(k.marker).0)])?;
        m::<()>(&marker, "Reparent", &[Value::Handle(&slot)])?;
        if !crate::hud_natives::phone::set_car_list(Some(&root)) {
            return Err("the plugin is not showing the phone in the hand".into());
        }
        crate::hud_natives::phone::set_hand_list_scale(k.scale);
        m::<()>(&root, "Reparent", &[Value::Handle(&host)])?;
        // the red wash: the root's own children of that name, out of the picture while the list is in the hand
        let wash = CName::hashed("vignette");
        let mut washes = Vec::new();
        for i in 0..kids(&root) {
            let c = kid(&root, i);
            if !c.is_null() && name_of(&c).is_ok_and(|n| n == wash) && m::<()>(&c, "SetVisible", &[Value::Bool(false)]).is_ok() {
                washes.push(c);
            }
        }
        let now = Instant::now();
        Ok(InHand {
            root,
            slot: slot.clone(),
            cont,
            marker: marker.clone(),
            washes,
            kind,
            since: now,
            last: now,
            drawn: false,
            slow_seen: false,
            fast_since: None,
            closing: None,
            wait: if kind == SHARD { super::data_shard::current() } else { 0 },
        })
    })();
    match taken {
        Ok(car) => {
            list_log(Some(kind), &format!("moved into the phone's window (it was under {}); red wash hidden: {}", named(&car.slot), car.washes.len()));
            l.car = Some(car);
            LIST_UP.store(true, std::sync::atomic::Ordering::Relaxed);
            l.next = None;
        }
        Err(why) => {
            crate::hud_natives::phone::set_car_list(None);
            if !slot.is_null() && !marker.is_null() {
                let _ = m::<()>(&slot, "RemoveChild", &[Value::Handle(&marker)]);
            }
            list_log(Some(kind), &format!("left where the game shows it: {why}"));
        }
    }
}
/// carForget: the hand lets the list go.
fn list_forget(l: &mut Lists) -> Option<InHand> {
    let car = l.car.take();
    LIST_UP.store(false, std::sync::atomic::Ordering::Relaxed);
    crate::hud_natives::phone::set_car_list(None);
    car
}
/// carBack: the list is up and stays up, but not in the hand -- back where the game shows it, as the game shows it
/// (SHD-01: `hidden`, a page kept out of sight for the neck, stays so).
fn list_back(l: &mut Lists, why: &str, hidden: bool) {
    let Some(car) = list_forget(l) else { return };
    for w in &car.washes {
        let _ = m::<()>(w, "SetVisible", &[Value::Bool(true)]);
    }
    if !hidden {
        let _ = m::<()>(&car.root, "SetVisible", &[Value::Bool(true)]);
    }
    let moved = m::<()>(&car.root, "Reparent", &[Value::Handle(&car.slot), Value::Int32(0)]);
    let _ = m::<()>(&car.slot, "RemoveChild", &[Value::Handle(&car.marker)]);
    let failed = moved.err().map_or(String::new(), |e| format!(": the move back failed, {e}"));
    list_log(Some(car.kind), &format!("back where the game shows it ({why}){failed}"));
    // SHD-01: a page over the world again gets the game's blur back (carBack's shardBlur(true))
    if car.kind == SHARD && !hidden {
        super::data_shard::page_back();
    }
}
/// carGone: the game has closed the list -- out of the phone's window.
fn list_gone(l: &mut Lists, why: &str) {
    let Some(car) = list_forget(l) else { return };
    if let Ok(parent) = h(&car.root, "GetParentWidget", &[]) {
        if !parent.is_null() {
            let _ = m::<()>(&parent, "RemoveChild", &[Value::Handle(&car.root)]);
        }
    }
    let _ = m::<()>(&car.slot, "RemoveChild", &[Value::Handle(&car.marker)]);
    list_log(Some(car.kind), &format!("closed, taken out of the phone's window ({why})"));
}
/// carOpen: the game still has the list up -- its place in the notifications there and visible (with the list in the
/// hand, what is found in that place is the marker).
fn list_open(car: &InHand) -> bool {
    let want = marker_name(&LIST_KINDS[car.kind]);
    (0..kids(&car.cont)).any(|i| {
        let slot = kid(&car.cont, i);
        !slot.is_null() && m::<bool>(&slot, "IsVisible", &[]).unwrap_or(false) && has_named(&slot, want, 0)
    })
}
/// Game.GetTimeSystem():IsTimeDilationActive(); None when the game would not say.
fn time_slowed() -> Option<bool> {
    rt::call(&super::game_system("GetTimeSystem"), "IsTimeDilationActive", &[A::Name(0)]).map(|o| Val::of(&o).bool())
}
/// carWatch, ten times a second with the phone's report: whether the list is still up, and whether the hand draws it.
fn list_watch(l: &mut Lists, now: Instant) {
    enum Then {
        Stay,
        Gone(&'static str),
        Back(String),
    }
    let secs = |t: Instant| now.saturating_duration_since(t).as_secs_f64();
    let then = {
        let Some(car) = l.car.as_mut() else { return };
        if !list_open(car) {
            Then::Gone("its place in the notifications is hidden or gone")
        } else if car.closing.is_some_and(|t| secs(t) > LIST_CLOSING) {
            Then::Gone("the game closed it two and a half seconds ago")
        } else {
            // A list slows time while it is up: once that has been seen, time running again for a second and a half is
            // the list closed, whatever its place in the notifications says.
            let slow = if car.kind == SHARD { None } else { time_slowed() }; // SHD-01: a page holds the world, it does not slow it
            let mut then = Then::Stay;
            if slow == Some(true) {
                if !car.slow_seen {
                    list_log(Some(car.kind), "time is slowed while it is up");
                }
                (car.slow_seen, car.fast_since) = (true, None);
            } else if slow == Some(false) && car.slow_seen && secs(*car.fast_since.get_or_insert(now)) > LIST_FAST {
                then = Then::Gone("time runs again");
            }
            let closing = car.closing.is_some() || (car.slow_seen && slow == Some(false));
            if matches!(then, Then::Stay) {
                if crate::hud_natives::phone::car_list_state() == 2 {
                    if !car.drawn {
                        list_log(Some(car.kind), &format!("in the hand {:.2} s after it opened", secs(car.since)));
                    }
                    (car.drawn, car.last) = (true, now);
                } else if !closing && !car.drawn && secs(car.since) > LIST_DRAWN {
                    l.fails[car.kind] += 1;
                    let left = l.fails[car.kind] >= LIST_FAILS;
                    then = Then::Back(format!(
                        "the hand did not draw it within a second{}",
                        match (left, car.kind == SHARD) {
                            (true, true) => "; shards are left to the game for the rest of the session",
                            (true, false) => "; this list is left to the game for the rest of the session",
                            _ => "",
                        }
                    ));
                } else if !closing && car.drawn && secs(car.last) > LIST_DRAWN {
                    then = Then::Back("the hand stopped drawing it".to_string());
                }
            }
            then
        }
    };
    match then {
        Then::Stay => {}
        Then::Gone(why) => list_gone(l, why),
        Then::Back(why) => list_back(l, &why, false),
    }
}
/// HUD-01b (r63): the widget an ink reference held in `o` points to, read by the reference's own property `widget`
/// (hud_panel.lua's `phoneController.phoneIconElement.widget`), with no call into the game. The phone's
/// phoneIconElement is an inkCompoundRef (inkCompoundWidgetReference: its vtable first, then the widget's handle), and
/// inkWidgetRef.Get, given that reference in place, handed back its vtable as the widget: GetOpacity on it crashed the
/// game each time the clean HUD was on (2026-11-28, 9:34 and 9:36 AM: both dumps' stacks end in phone_button's
/// GetOpacity, the instance Cyberpunk2077.exe's inkCompoundWidgetReference vtable). Only a property whose type is an
/// inkWidgetReference (or one of its kinds) is read, and only its widget handle (a wref, or a ref); anything else is an
/// error and nothing is touched.
fn ref_widget(o: &Handle, name: &str) -> R<Handle> {
    // SAFETY: the object, held; its property by RTTI, read only when its type is an ink widget reference; the
    // reference's own property, read as its own kind.
    unsafe {
        let class = red4ext_abi::rtti::object_class(o.instance).ok_or("no class")?;
        let p = class.property_named(name).ok_or_else(|| format!("no {name}"))?;
        let ty = p.ty.as_ref().ok_or_else(|| format!("{name} has no type"))?;
        if ty.kind() != RttiKind::Class as u8 {
            return Err(format!("{name} is no widget reference"));
        }
        let reference = &*(ty as *const IType as *const red4ext_abi::rtti::Class);
        if !reference.is_a(CName::hashed("inkWidgetReference")) {
            return Err(format!("{name} is a {}, no widget reference", reference.class_name().text()));
        }
        let w = reference.property_named("widget").ok_or("no inkWidgetReference.widget")?;
        let kind = w.ty.as_ref().ok_or("inkWidgetReference.widget has no type")?.kind();
        let at = w.value_ptr::<c_void>(p.value_ptr::<c_void>(o.instance));
        if kind == RttiKind::WeakHandle as u8 {
            Ok((*(at as *const WeakHandle)).lock())
        } else if kind == RttiKind::Handle as u8 {
            Ok((*(at as *const Handle)).clone())
        } else {
            Err("inkWidgetReference.widget is no handle".into())
        }
    }
}
/// HUD-01b: what the phone's button read gave, said once each time it changes (0 not yet, 1 the widget, 2 none, 3 an
/// error).
static PHONE_BUTTON_SAID: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
fn phone_button_say(now: u8, text: &str) {
    if PHONE_BUTTON_SAID.swap(now, std::sync::atomic::Ordering::Relaxed) != now {
        log!("[hud-panel] phone button: {text} (HUD-01b, from Rust)\n");
    }
}
/// The phone's tiny button (its phoneIconElement) not drawn while the clean HUD is on, and drawn again once it goes off.
fn phone_button(l: &mut Lists, clean: bool) {
    if !clean {
        let icon = l.icon.lock();
        if !icon.is_null() {
            l.icon = WeakHandle::null();
            let _ = m::<()>(&icon, "SetOpacity", &[Value::Float(1.0)]);
        }
        return;
    }
    let window = l.window.lock();
    if window.is_null() {
        return;
    }
    // HUD-01b (r63): read by the reference's own property, not by inkWidgetRef.Get (see ref_widget)
    let icon = match ref_widget(&window, "phoneIconElement") {
        Ok(icon) => icon,
        Err(e) => {
            phone_button_say(3, &format!("left as the game draws it: {e}"));
            return;
        }
    };
    if icon.is_null() {
        phone_button_say(2, "its phoneIconElement holds no widget yet");
        return;
    }
    phone_button_say(1, "its phoneIconElement's widget read from the reference itself; hidden while the clean HUD is on");
    if m::<f32>(&icon, "GetOpacity", &[]).is_ok_and(|o| o != 0.0) {
        let _ = m::<()>(&icon, "SetOpacity", &[Value::Float(0.0)]);
    }
    l.icon = WeakHandle::from_handle(&icon);
}
/// hud_panel.lua updatePhone's look: the phone's elements read and reported, the lists watched and taken, the button.
fn phone_look(l: &mut Lists, now: Instant) -> R<()> {
    let defs = super::boards::defs()?;
    let d = super::boards::definition(&defs, "UI_ComDevice")?;
    let board = super::boards::system_board(d)?;
    if board.is_null() {
        return Ok(());
    }
    let mut elements = super::boards::get::<u32>(&board, "GetUint", super::boards::field(d, "ActivatePhoneElements")?)?;
    if super::boards::get::<bool>(&board, "GetBool", super::boards::field(d, "ContactsActive")?)? && elements % 8 < 4 {
        elements += 4;
    }
    list_install(l);
    // (the one up is looked at first)
    list_watch(l, now);
    if let Some(p) = l.pending.take() {
        let this = p.this.lock();
        let age = now.saturating_duration_since(p.at).as_secs_f64();
        // SHD-01: (one for a page that has closed since is let go)
        let current = p.wait == 0 || p.wait == super::data_shard::current();
        if current && l.car.is_none() && !this.is_null() && (p.wait != 0 || age < LIST_PENDING) {
            list_take(l, &this, p.kind);
        } else if current && p.behind != 0 && l.car.as_ref().is_some_and(|c| c.root.instance as usize == p.behind) && age < SHARD_BEHIND {
            l.pending = Some(p); // a page behind one still closing: looked at again
        }
    }
    if l.car.is_some() {
        elements |= crate::hud_natives::phone::CAR_LIST;
    }
    crate::hud_natives::phone::report(elements);
    let clean = cvr_settings::hud_layout::hud_clean() != 0;
    if l.car.as_ref().is_some_and(|c| c.closing.is_none()) && !hand_on() {
        list_back(l, if clean { "the phone was set to show in front" } else { "the clean HUD was switched off" }, false);
    }
    phone_button(l, clean);
    Ok(())
}
/// HUD-05, each frame the panels' roots are looked after (hud_panel.lua's pcall(updatePhone, layer)): ten times a
/// second; a failure said once until another comes.
fn phone_tick() {
    let mut g = lists();
    let l = &mut *g;
    let now = Instant::now();
    if l.next.is_some_and(|t| now < t) {
        return;
    }
    l.next = Some(now + std::time::Duration::from_secs_f64(LIST_EVERY));
    if let Err(e) = phone_look(l, now) {
        if l.error.as_deref() != Some(e.as_str()) {
            log!("[VRHudPanel] phone: {e} (from Rust)\n");
            l.error = Some(e);
        }
    }
}


/// hud_panel.lua shardBehind: another list or page still in the hand, closing -- this page waits behind it and is
/// taken once it is gone (phone_look), SHARD_BEHIND at most.
fn shard_behind(l: &mut Lists, this: &Handle, wait: u32) {
    let Some(behind) = l.car.as_ref().map(|c| c.root.instance as usize) else { return };
    if !hand_on() {
        return;
    }
    l.pending = Some(Pending { this: WeakHandle::from_handle(this), kind: SHARD, at: Instant::now(), wait, behind });
    l.next = None;
}
/// data_shard.rs shard_pause, as the shard opens (hud_panel.lua shardPause): kept out of sight for the neck, a page
/// taken as it opened (before its pause said so: shardEarly) goes back where the game put it, out of sight; shown at
/// once, it waits behind a list or another page still in the hand. `wait`: the shard's number this session.
pub(in crate::mechanics) fn shard_opened(this: &Handle, wait: u32, insert: bool) {
    let Some(mut g) = lists_try() else { return };
    let l = &mut *g;
    let early = l.car.as_ref().is_some_and(|c| c.kind == SHARD && c.wait == 0);
    if insert {
        if early {
            list_back(l, "it waits for the ear's port where the game put it, out of sight", true);
        }
    } else if l.car.is_some() && !early {
        shard_behind(l, this, wait);
    }
}
/// data_shard.rs reveal (hud_panel.lua shardReveal): the page shown is taken into the hand; with another still in the
/// hand, it waits behind it.
pub(in crate::mechanics) fn shard_shown(this: &Handle, wait: u32) {
    let Some(mut g) = lists_try() else { return };
    let l = &mut *g;
    let before = l.car.as_ref().map(|c| c.root.instance as usize);
    list_take(l, this, SHARD);
    if before.is_some() && l.car.as_ref().map(|c| c.root.instance as usize) == before {
        shard_behind(l, this, wait);
    }
}
