//! THE HUD IN THE ENGINE'S FRAME: the HUD channels' canvases (cvr-gpu hud_panel: the engine's own separate HUD windows,
//! styled) drawn as panels of the tracking space into the frame the engine renders -- no OpenXR layer carries any of it.
//!
//! * THE ENGINE'S LIST (engine stereo). The frame's last pass, the final 2D node, binds the swapchain's back buffer and
//!   draws the composed frame into it, in MAIN's view: the bind marks the list with the pose the frame was rendered
//!   from (target_bound), its barriers are followed (note_barriers), and at its end -- nothing of the engine's follows
//!   on it, no engine state needs restoring -- the panels are drawn into both eyes' halves through those eyes
//!   (before_close). What the capture copies out, what CAS sharpens, what the monitor shows: the frame with its HUD.
//!   (The Present node after it binds the back buffer too, but only on lists other code records there: an overlay's.)
//! * THE EYE'S IMAGE (frame generation, VRCAM, AFW, mono, a frame the list above did not draw into): the panels go into
//!   the picture on its way to the headset, after its copy (XrPlan), so a generated frame has its HUD drawn, not
//!   interpolated, and AFW does not warp it.
//!
//! Where a panel stands is cvr-body's hud_place; each captured frame carries whether the HUD is in it already
//! (xr_capture_state's `hud`).
use core::ffi::c_void;
use core::sync::atomic::{AtomicI32, AtomicU32, AtomicUsize, Ordering::*};
use std::sync::{Arc, Mutex, MutexGuard};

use cvr_body::hud_place::{self as place, Panel, Placer};
use cvr_body::vehicle_minimap::VehicleMinimapAnchor;
use cvr_body::xr::{Quat, Vec3};
use cvr_gpu::hud_panel::{self, Frame as CanvasFrame};
use cvr_gpu::space_quad::{self, Blend, SpaceQuad, SpaceQuads, Target};
use cvr_settings::lc;
use openxr_sys as xr;
use windows::core::Interface;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB};
use windows::Win32::Graphics::Dxgi::IDXGISwapChain;

use crate::xr_capture::{rebase_image_eye_pose, PoseIdentity};

/// The captured frame's HUD was decided by the engine's list (it may have had nothing to show).
pub const HANDLED: u32 = 1;
/// The main panel is in the picture.
pub const MAIN_SHOWN: u32 = 2;

/// The vehicle's map is projected over the hood or the bars (0: at its tile's place in the HUD, or not shown).
#[no_mangle]
pub static CyberpunkVR_VehicleMinimapProjected: AtomicU32 = AtomicU32::new(0);
/// Whose frames carry the HUD, for the log and the tests: 1 the engine's list, 2 the eye's image.
static SITE: AtomicI32 = AtomicI32::new(0);

/// cvr::hud::PoseDebug (the exported read-out).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PoseDebug {
    pub frames: u64,
    pub display_time: i64,
    pub head_yaw: f32,
    pub panel_yaw: f32,
    pub dt: f32,
    pub eye_error: f32,
    pub mode: i32,
    pub tracked: i32,
    /// How many views the panel has: 1 one place in space, 2 one direction from each eye.
    pub layers: i32,
    pub head: [f32; 3],
    pub left: [f32; 3],
    pub right: [f32; 3],
    pub source_serial: u64,
    pub source_tick: u64,
}
const _: () = assert!(core::mem::size_of::<PoseDebug>() == 96 && core::mem::offset_of!(PoseDebug, source_serial) == 80);

extern "C" {
    /// The body's follow offset (cvr-rig).
    fn cvr_body_yaw_follow_offset() -> f32;
    /// The wheel's anchor for the vehicle's map (cvr-rig): false when nothing is being driven or it is stale.
    fn cvr_anim_wheel_read_minimap_anchor(origin: u64, out: *mut VehicleMinimapAnchor) -> bool;
    fn cvr_pose_node_current(out: *mut c_void);
    fn cvr_capture_rtv_resource_lookup(handle: usize) -> *mut c_void;
    static CyberpunkVR_InteractionAnchor: i32;
    static CyberpunkVR_HudClearance: i32;
    static CyberpunkVR_HudClearanceGrow: f32;
    static CyberpunkVR_HudClearanceHands: i32;
    static CyberpunkVR_HudClearanceHandsScale: f32;
    static CyberpunkVR_RuntimeDiagnostics: i32;
    static CyberpunkVR_BindPoseToImage: i32;
}
fn read<T: Copy>(v: *const T) -> T {
    // SAFETY: an export of the plugin, read as it changes.
    unsafe { core::ptr::read_volatile(v) }
}
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}
fn q(o: xr::Quaternionf) -> Quat {
    Quat { x: o.x, y: o.y, z: o.z, w: o.w }
}
fn v(p: xr::Vector3f) -> Vec3 {
    Vec3 { x: p.x, y: p.y, z: p.z }
}

// ---- what a frame shows and where

/// A panel of one frame: where it stands and the canvas on it (held until the frame's commands are queued).
struct Shown {
    panel: Panel,
    canvas: Arc<CanvasFrame>,
    /// The part of the canvas on the panel (u0, v0, u1, v1): all of it, but SCN-01c's cut.
    uv: [f32; 4],
}
/// All of a canvas.
const FULL: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
/// One frame's HUD.
pub struct Plan {
    head: xr::Posef,
    shown: Vec<Shown>,
    main: bool,
}
impl Plan {
    /// The main panel is drawn with it.
    pub fn main_shown(&self) -> bool {
        self.main
    }
}

struct State {
    placer: Placer,
    /// The main channel's last canvas: the vehicle's map keeps its tile's place while the main channel shows nothing.
    main_size: (u32, u32),
}
static STATE: Mutex<State> = Mutex::new(State { placer: Placer::new(), main_size: (0, 0) });

fn settings() -> place::Settings {
    place::Settings {
        follow_mode: lc!(xrHudFollowMode),
        stereo_depth: lc!(xrHudStereoDepth) != 0,
        follow_deg: lc!(xrHudFollowDeg),
        interaction_follow_deg: lc!(xrInteractionFollowDeg),
        loot_follow_deg: lc!(xrLootFollowDeg),
        interaction_distance: lc!(xrInteractionDistance),
        interaction_fov: lc!(xrInteractionFov),
        fov: lc!(xrHudFov),
        distance: lc!(xrHudDistance),
        // HUD-01: the clean HUD always puts the prompt at its object's depth.
        interaction_anchor: read(&raw const CyberpunkVR_InteractionAnchor) != 0 || cvr_settings::hud_layout::hud_clean() != 0,
        clearance: read(&raw const CyberpunkVR_HudClearance) != 0,
        clearance_grow: read(&raw const CyberpunkVR_HudClearanceGrow),
        clearance_hands: !cvr_xr::hud_natives::hud_preview() && read(&raw const CyberpunkVR_HudClearanceHands) != 0,
        clearance_hands_scale: read(&raw const CyberpunkVR_HudClearanceHandsScale),
    }
}
/// Whether the channel's panel is switched on (xr_hud_panel; the prompts' xr_interaction_panel).
fn switched_on(channel: u32) -> bool {
    lc!(xrHudPanel) != 0 && (channel != place::INTERACTION || lc!(xrInteractionPanel) != 0)
}
fn tick_ms() -> u64 {
    // SAFETY: a plain Win32 query.
    unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() }
}
fn canvas_size(f: &CanvasFrame) -> (u32, u32) {
    f.canvas.as_ref().map_or((0, 0), |c| {
        // SAFETY: the frame's live canvas.
        let d = unsafe { c.GetDesc() };
        (d.Width as u32, d.Height)
    })
}

/// The frame's panels placed against `head` (the pose the picture is drawn for, or seen at), and each channel's game
/// slots told whether the panel carries it. `finished`: only canvases the game's queue is done with (a reader on
/// another queue).
fn plan(head: &xr::Posef, finished: bool) -> Plan {
    let mut out = Plan { head: *head, shown: Vec::new(), main: false };
    let origin = cvr_xr::tracking::origin_serial();
    let tick = tick_ms();
    let body_yaw = cvr_xr::tracking::base_and_origin().map_or(0.0, |(b, _)| {
        let q = b.orientation;
        cvr_body::cmath::atan2(2.0 * (q.w * q.y + q.x * q.z), 1.0 - 2.0 * (q.x * q.x + q.y * q.y))
        // SAFETY: cvr-rig's getter.
    }) + unsafe { cvr_body_yaw_follow_offset() };
    let frame = place::Frame {
        orientation: q(head.orientation),
        position: v(head.position),
        origin,
        time_ns: (cvr_xr::tracking::now_ms() * 1.0e6) as i64,
        body_yaw,
        gaze_y: cvr_xr::gaze::read().0,
        interaction_depth: cvr_xr::hud_natives::interaction_target_depth(tick),
        clearance: cvr_xr::hud_natives::clearance_published(tick),
        hands: core::array::from_fn(|h| {
            let mut hand = cvr_xr::tracking::HeadPose::EMPTY;
            // SAFETY: a local pose.
            unsafe { cvr_xr::tracking::cvr_xr_get_hand_pose(h as i32, &mut hand) }.then_some(hand.pos)
        }),
    };
    let s = settings();
    let mut state = lock(&STATE);
    let State { placer, main_size } = &mut *state;
    let mut main: Option<Panel> = None;
    let mut projected_map = 0;
    for channel in 0..place::CHANNELS as u32 {
        if !switched_on(channel) {
            // Switched off: the game's slots come back.
            hud_panel::cvr_hud_panel_drop_consumer(channel);
            placer.rest(channel);
            continue;
        }
        let Some(canvas) = hud_panel::latest(channel, finished) else {
            hud_panel::cvr_hud_panel_set_consumer_ready(false, channel);
            continue;
        };
        if channel == place::VEHICLE_MINIMAP {
            projected_map = map_panel(&mut out, &frame, canvas, main) as u32;
            continue;
        }
        // Nothing visible: nothing drawn, but the channel stays ready, so the game's slots stay masked.
        hud_panel::cvr_hud_panel_set_consumer_ready(true, channel);
        if channel == place::MAIN && !canvas.empty {
            *main_size = canvas_size(&canvas);
        }
        let (width, height) = if channel == place::MAIN { *main_size } else { canvas_size(&canvas) };
        if canvas.empty && channel != place::MAIN {
            continue;
        }
        let panel = placer.place(channel, &s, &frame, &place::Canvas { width, height, loot_visible: canvas.loot_visible });
        let Some(panel) = panel.filter(Panel::drawable) else { continue };
        if channel == place::MAIN {
            main = Some(panel);
            main_gaze(&frame, &panel); // HUD-01
        }
        if !canvas.empty && canvas.masked {
            if channel == place::MAIN {
                out.main = true;
                note_main(&out.head, &panel, placer, &canvas, &frame);
            }
            // SCN-01c: the scanner's pieces are placed in this panel's canvas units (reticle_ink_offset); the port's
            // circle, when it is up, is cut out of the panel and drawn at the target.
            if channel == place::SURVEILLANCE {
                scan::publish_canvas(height as f32);
                if let Some(crop) = reticle_crop(width, height) {
                    scanner_with_circle(&mut out, &s, &frame, panel, canvas, crop, (width, height));
                    continue;
                }
            }
            out.shown.push(Shown { panel, canvas, uv: FULL });
        }
    }
    CyberpunkVR_VehicleMinimapProjected.store(projected_map, Relaxed);
    drop(state);
    hand_panels(&mut out, &frame, finished); // HUD-02, HUD-03, HUD-05
    out
}
/// The vehicle's map, where its picture belongs: the windshield's on the anchor the wheel publishes, the HUD's at its
/// tile's place on the main panel (so it stays there on entry until the windshield's picture is made); whether it is
/// shown projected. Nowhere to show it: the channel is dropped, and the game's own map comes back.
fn map_panel(out: &mut Plan, frame: &place::Frame, canvas: Arc<CanvasFrame>, main: Option<Panel>) -> bool {
    let channel = place::VEHICLE_MINIMAP;
    if canvas.empty {
        hud_panel::cvr_hud_panel_set_consumer_ready(true, channel);
        return false;
    }
    let mut anchor = VehicleMinimapAnchor::default();
    let projected = canvas.windshield_map;
    // SAFETY: a local anchor.
    if projected && !unsafe { cvr_anim_wheel_read_minimap_anchor(frame.origin, &mut anchor) } {
        // Not the transparent windshield image in the HUD on exit: the channel kept ready while the HUD's reaches us.
        hud_panel::cvr_hud_panel_set_consumer_ready(true, channel);
        return false;
    }
    let panel = if projected {
        Some(place::projected_map(anchor.orientation, anchor.position, anchor.bike, canvas.windshield_split))
    } else {
        main.map(|m| m.part(canvas.hud_rect))
    };
    let Some(panel) = panel else {
        hud_panel::cvr_hud_panel_drop_consumer(channel);
        return false;
    };
    hud_panel::cvr_hud_panel_set_consumer_ready(panel.drawable(), channel);
    if !panel.drawable() || !canvas.masked {
        return false;
    }
    out.shown.push(Shown { panel, canvas, uv: FULL });
    projected
}
/// The main panel's read-out (CyberpunkVR_HudPoseDebug), with the runtime diagnostics on.
fn note_main(head: &xr::Posef, panel: &Panel, placer: &Placer, canvas: &CanvasFrame, frame: &place::Frame) {
    if read(&raw const CyberpunkVR_RuntimeDiagnostics) == 0 {
        return;
    }
    let offsets = eye_offsets(head);
    let eyes = offsets.map(|o| Vec3 { x: head.position.x + o.x, y: head.position.y + o.y, z: head.position.z + o.z });
    let seen = eyes.map(|e| panel.for_eye(e, v(head.position)).position);
    let seq = &crate::render_moved_exports::CyberpunkVR_HudPoseDebugSeq;
    seq.fetch_add(1, AcqRel);
    // SAFETY: the export's one writer (under STATE), its readers told by the sequence.
    let d = unsafe { &mut *(&raw mut crate::render_moved_exports::CyberpunkVR_HudPoseDebug) };
    d.frames += 1;
    d.dt = (frame.time_ns - d.display_time) as f32 * 1.0e-9;
    d.display_time = frame.time_ns;
    d.panel_yaw = placer.yaw(place::MAIN);
    let o = frame.orientation;
    d.head_yaw = cvr_body::hud::cvr_hud_head_yaw(o.x, o.y, o.z, o.w, d.panel_yaw);
    d.mode = placer.mode(place::MAIN);
    d.tracked = 1;
    d.layers = if panel.infinity { 2 } else { 1 };
    d.head = [head.position.x, head.position.y, head.position.z];
    d.left = [seen[0].x, seen[0].y, seen[0].z];
    d.right = [seen[1].x, seen[1].y, seen[1].z];
    d.eye_error = if panel.infinity {
        let (l, r) = (offsets[0], offsets[1]);
        let (x, y, z) = ((seen[0].x - l.x) - (seen[1].x - r.x), (seen[0].y - l.y) - (seen[1].y - r.y), (seen[0].z - l.z) - (seen[1].z - r.z));
        (x * x + y * y + z * z).sqrt()
    } else {
        0.0
    };
    d.source_serial = canvas.serial;
    d.source_tick = canvas.stamp;
    seq.fetch_add(1, Release);
}
/// A menu, a splash, a loading screen: no HUD. The channels pause (a switched off one is let go), their follow starts
/// afresh after it. `one_picture`: the game shows its own HUD in that picture, so its slots must not stay masked.
pub fn pause(one_picture: bool) {
    let mut state = lock(&STATE);
    // r90: every channel, the hands' (HUD-02, HUD-05, HUD-03) included.
    for channel in 0..hud_panel::CHANNELS as u32 {
        if one_picture || !switched_on(channel) {
            hud_panel::cvr_hud_panel_drop_consumer(channel);
        } else {
            hud_panel::cvr_hud_panel_set_consumer_ready(false, channel);
        }
        state.placer.rest(channel);
    }
    if let Some(o) = lock(&OURS).as_mut() {
        o.rest();
    }
    CyberpunkVR_VehicleMinimapProjected.store(0, Relaxed);
}
/// The headset still gets frames with their HUD in them while the game makes none (a hitch): the channels stay primed.
pub fn alive() {
    for channel in 0..hud_panel::CHANNELS as u32 {
        hud_panel::consumer_alive(channel);
    }
}

// ---- ours on 0.2.7's panels (r90): HUD-01's gaze on the main panel, SCN-01c's scanner circle, and the hands'
// channels -- HUD-02's ammo counter, HUD-05's phone, HUD-03's watch -- formerly OpenXR quads of cvr-xr's hud_quad.rs
// (gone in 0.2.7), drawn into the frame now as 0.2.7 draws its own panels. Where they stand is cvr-xr's hud_hands and
// hud_watch, as before.

use cvr_camera::scanner_gaze as scan;
use cvr_xr::hud_hands::{clean_gaze, on_hand, phone_place};
use cvr_xr::hud_watch;

extern "C" {
    /// HUD-02: cvr-rig weapon_arm.rs: the weapon is drawn in the left hand (the counter by the gun goes there).
    fn cvr_anim_weapon_in_left_hand() -> bool;
    /// HUD-03: whether the watch's hand is on the gun (our fork's HudQuad.cpp): the two-handed hold, a gun out (class
    /// 5 is a melee weapon).
    static CyberpunkVR_TwoHandActive: i32;
    static g_hasWeaponEquipped: bool;
    static CyberpunkVR_WeaponClass: i32;
}

/// What our panels keep from frame to frame.
struct Ours {
    /// HUD-02: the ammo counter's wrist face shown last frame (on_hand::wrist_shown).
    ammo_on_wrist: bool,
    /// HUD-03, MAP-01: when the watch shows, and when its last change was logged (ms).
    watch_reveal: hud_watch::Reveal,
    watch_logged_ms: u64,
    /// SCN-01c: the largest cut-out drawn so far (logged as it grows); frames the circle was shown since the last
    /// report, and when that was.
    reticle_side: u32,
    reticle_frames: u64,
    reticle_report_at: u64,
}
impl Ours {
    fn new() -> Ours {
        Ours { ammo_on_wrist: false, watch_reveal: hud_watch::Reveal::default(), watch_logged_ms: 0, reticle_side: 0, reticle_frames: 0, reticle_report_at: 0 }
    }
    /// A menu or a loading screen: the hands' panels start afresh.
    fn rest(&mut self) {
        self.ammo_on_wrist = false;
        self.watch_reveal.reset();
    }
}
static OURS: Mutex<Option<Ours>> = Mutex::new(None);

fn panel_at(position: Vec3, orientation: Quat, width: f32, height: f32) -> Panel {
    Panel { orientation, position, width, height, infinity: false }
}
fn hand_pose(side: i32) -> Option<cvr_xr::tracking::HeadPose> {
    let mut hand = cvr_xr::tracking::HeadPose::EMPTY;
    // SAFETY: a local pose.
    unsafe { cvr_xr::tracking::cvr_xr_get_hand_pose(side, &mut hand) }.then_some(hand)
}

/// HUD-01: the clean HUD: where the eyes meet the main panel, so an element fades in when they rest on it (FOV-01's
/// eye gaze while fresh, the head's otherwise).
fn main_gaze(frame: &place::Frame, panel: &Panel) {
    let gaze = if cvr_settings::hud_layout::hud_clean() != 0 { clean_gaze::view_direction() } else { None };
    match gaze.and_then(|view| clean_gaze::on_panel(frame.position, frame.orientation, view, panel.position, panel.orientation, panel.width, panel.height)) {
        Some((u, v)) => clean_gaze::publish(u, v, tick_ms()),
        None => clean_gaze::clear(),
    }
}

/// SCN-01c: the square to cut out of the scanner's canvas (crop_for): the game circle's measured half extent with a
/// margin, or a fallback before the scanner HUD has measured it, at the canvas's design scale times the player's size.
/// None with the key off, and none while the scanner is down: the same panel shows a camera's HUD (camera_hud) or a
/// sniper nest's briefing then, which keep their middle.
fn reticle_crop(canvas_w: u32, canvas_h: u32) -> Option<scan::Crop> {
    let keys = cvr_settings::scanner_gaze::keys();
    if keys.own_reticle == 0 || !scan::circle_up(tick_ms()) {
        return None;
    }
    let measured = scan::reticle_extent();
    let half = if measured > 40.0 && measured < 1500.0 { measured * 1.15 } else { 300.0 };
    let size = keys.reticle_size.clamp(50, 200) as f32 / 100.0;
    scan::crop_for(canvas_w, canvas_h, half, scan::canvas_design_scale(), size)
}
/// SCN-01c: THE PORT'S OWN SCANNER CIRCLE (formerly an OpenXR quad of its own, cut out of the scanner's window): the
/// scanner's panel drawn round a hole where the game's circle is, at home in the middle of its canvas, and that square
/// drawn on its own at the target, at its depth -- along its ray at its distance, the selected object's, else the last
/// one; or, "off-target: follow gaze" without a ray of its own, at home. Placed from the head the picture is drawn for,
/// so the circle stays on the target instead of swimming against it. Off-target and hidden: the hole alone.
#[allow(clippy::too_many_arguments)]
fn scanner_with_circle(out: &mut Plan, s: &place::Settings, frame: &place::Frame, panel: Panel, canvas: Arc<CanvasFrame>, c: scan::Crop, size: (u32, u32)) {
    let (w, h) = (size.0 as f32, size.1 as f32);
    let cut = [c.x as f32 / w, c.y as f32 / h, (c.x + c.width) as f32 / w, (c.y + c.height) as f32 / h];
    // The panel round the hole: above it, below it, left and right of it.
    for [u0, v0, u1, v1] in [[0.0, 0.0, 1.0, cut[1]], [0.0, cut[3], 1.0, 1.0], [0.0, cut[1], cut[0], cut[3]], [cut[2], cut[1], 1.0, cut[3]]] {
        if u1 > u0 && v1 > v0 {
            out.shown.push(Shown { panel: panel.part([u0, v0, u1 - u0, v1 - v0]), canvas: canvas.clone(), uv: [u0, v0, u1, v1] });
        }
    }
    let now = tick_ms();
    let keys = cvr_settings::scanner_gaze::keys();
    let (aim, distance) = scan::reticle_aim(now);
    let mut guard = lock(&OURS);
    let o = guard.get_or_insert_with(Ours::new);
    if c.width.max(c.height) > o.reticle_side {
        o.reticle_side = c.width.max(c.height);
        cvr_host::log!("[scanner-reticle] own circle layer ready {}x{} (drawn into the frame, 0.2.7)\n", c.width, c.height);
    }
    if now.saturating_sub(o.reticle_report_at) >= 60_000 {
        if o.reticle_report_at != 0 && o.reticle_frames != 0 {
            cvr_host::vlog!("[scanner-reticle] own circle: {} frames shown in the last minute; cut {}x{}\n", o.reticle_frames, c.width, c.height);
        }
        (o.reticle_report_at, o.reticle_frames) = (now, 0);
    }
    if aim.is_none() && keys.reticle_idle == 0 {
        return;
    }
    let ray = aim.unwrap_or(scan::GazeTangents { x: 0.0, y: frame.gaze_y });
    let fov = s.fov.clamp(30.0, 120.0);
    let Some(p) = scan::place(frame.position, frame.orientation, ray.x, ray.y, distance, c.width as f32, c.height as f32, h, fov) else {
        return;
    };
    let circle = panel_at(p.position, p.orientation, p.width, p.height);
    if circle.drawable() {
        out.shown.push(Shown { panel: circle, canvas, uv: cut });
        o.reticle_frames += 1;
    }
}

/// HUD-02, HUD-03, HUD-05: the hands' panels, over the others (in the old layers' order: the ammo counter, the watch,
/// the phone). One panel each at its real depth, none while it has nothing to show; the channel stays ready all the
/// while, so the game's own slots stay hidden. Off (the HUD's panels off; the ammo counter in the HUD; the phone where
/// the game shows it): the channel is dropped and the game's slots come back.
fn hand_panels(out: &mut Plan, frame: &place::Frame, finished: bool) {
    let mut guard = lock(&OURS);
    let o = guard.get_or_insert_with(Ours::new);
    for channel in [hud_panel::AMMO, hud_panel::WATCH, hud_panel::PHONE] {
        let off = !switched_on(channel)
            || (channel == hud_panel::AMMO && cvr_settings::hud_layout::ammo_place() == 0)
            || (channel == hud_panel::PHONE && cvr_settings::hud_layout::phone_hand() == 0);
        if off {
            hud_panel::cvr_hud_panel_drop_consumer(channel);
            if channel == hud_panel::AMMO {
                o.ammo_on_wrist = false;
            }
            continue;
        }
        let Some(canvas) = hud_panel::latest(channel, finished) else {
            hud_panel::cvr_hud_panel_set_consumer_ready(false, channel);
            continue;
        };
        hud_panel::cvr_hud_panel_set_consumer_ready(true, channel);
        if canvas.empty {
            continue;
        }
        let (width, height) = canvas_size(&canvas);
        if !canvas.masked || width == 0 || height == 0 {
            match channel {
                hud_panel::AMMO => o.ammo_on_wrist = false,
                hud_panel::WATCH => o.watch_reveal.reset(),
                _ => {}
            }
            continue;
        }
        let aspect = width as f32 / height as f32;
        let placed = match channel {
            hud_panel::AMMO => ammo_panel(o, frame, aspect),
            hud_panel::WATCH => watch_panel(o, frame, aspect),
            _ => phone_panel(frame, aspect),
        };
        if let Some(panel) = placed.filter(Panel::drawable) {
            out.shown.push(Shown { panel, canvas, uv: FULL });
        }
    }
}
/// HUD-02: the ammo counter. On the right wrist: flush on the back of the wrist (on the skin, as the left forearm's
/// readout is) while that side faces the eyes; by the gun: our old counter above the weapon hand, turned to the eyes
/// (the HUD natives show it only down the sights).
fn ammo_panel(o: &mut Ours, frame: &place::Frame, aspect: f32) -> Option<Panel> {
    let wrist = cvr_settings::hud_layout::ammo_place() == 1;
    // SAFETY: cvr-rig's own export.
    let side = if wrist || !unsafe { cvr_anim_weapon_in_left_hand() } { 1 } else { 0 };
    let Some(hand) = hand_pose(side) else {
        o.ammo_on_wrist = false;
        return None;
    };
    let at = Vec3 { x: hand.pos[0], y: hand.pos[1], z: hand.pos[2] };
    let placed = if wrist {
        let grip = Quat { x: hand.ori[0], y: hand.ori[1], z: hand.ori[2], w: hand.ori[3] };
        let p = on_hand::on_wrist(frame.position, frame.orientation, at, grip, false, true, on_hand::WRIST_AMMO_WIDTH, aspect);
        o.ammo_on_wrist = p.valid && on_hand::wrist_shown(o.ammo_on_wrist, p.facing);
        if !o.ammo_on_wrist {
            return None;
        }
        p
    } else {
        on_hand::by_the_gun(frame.position, frame.orientation, at, aspect)
    };
    placed.valid.then(|| panel_at(placed.position, placed.orientation, placed.width, placed.height))
}
/// HUD-03, MAP-01: THE WATCH (our fork's HudQuad.cpp, Channel::Watch): above the free hand while its wrist is raised,
/// turned to the face and the palm rolled up 45 degrees (closed under 35), or while the eyes rest on it (FOV-01's eye
/// gaze while fresh, the head's otherwise, as HUD-01's reveal); none on a hand that is on the gun.
fn watch_panel(o: &mut Ours, frame: &place::Frame, aspect: f32) -> Option<Panel> {
    // The free hand: the left, or the right while the gun is in the left.
    // SAFETY: cvr-rig's own export.
    let side = if unsafe { cvr_anim_weapon_in_left_hand() } { 1 } else { 0 };
    let Some(hand) = hand_pose(side) else {
        o.watch_reveal.reset();
        return None;
    };
    let apart = hand_pose(1 - side).map_or(-1.0, |gun_hand| {
        let d = [gun_hand.pos[0] - hand.pos[0], gun_hand.pos[1] - hand.pos[1], gun_hand.pos[2] - hand.pos[2]];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    });
    let two_hand = read(&raw const CyberpunkVR_TwoHandActive) != 0;
    let gun_out = read(&raw const g_hasWeaponEquipped) && read(&raw const CyberpunkVR_WeaponClass) != 5;
    let shared = cvr_xr::switches::SWITCHES.shared_hands.load(Relaxed);
    // SAFETY: the present's 256-float block; its grip slots, the right hand's 49 and the left's 155.
    let grip_closed = !shared.is_null() && unsafe { *shared.add(if side == 1 { 49 } else { 155 }) } > 0.5;
    if hud_watch::on_the_gun(two_hand, gun_out, grip_closed, apart) {
        o.watch_reveal.reset();
        return None;
    }
    let at = Vec3 { x: hand.pos[0], y: hand.pos[1], z: hand.pos[2] };
    let grip = Quat { x: hand.ori[0], y: hand.ori[1], z: hand.ori[2], w: hand.ori[3] };
    let p = hud_watch::above(frame.position, frame.orientation, at, grip, side == 0, clean_gaze::view_direction(), aspect);
    if !p.valid {
        o.watch_reveal.reset();
        return None;
    }
    let now = tick_ms();
    let was = o.watch_reveal.shown();
    let (shown, scale) = o.watch_reveal.step(p.facing, p.in_view, p.gaze_on, now, p.palm_up);
    if shown != was && now.wrapping_sub(o.watch_logged_ms) >= 500 {
        o.watch_logged_ms = now;
        cvr_host::vlog!( // LOG-02 (r101): only with the launcher's DEBUG
            "[hud-quad] watch {}: the palm rolled up {:.0} degrees (it opens from 45 and closes under 35), the wrist facing {:.2}, in view {:.2}, looked at {}\n",
            if shown { "shown" } else { "hidden" },
            p.palm_up,
            p.facing,
            p.in_view,
            p.gaze_on
        );
    }
    shown.then(|| panel_at(p.position, p.orientation, p.width * scale, p.height * scale))
}
/// HUD-05: the phone (our fork's HudQuad.cpp Channel::Phone): its screens in the right hand (phone_place::in_hand), in
/// front of the eyes while that hand is not tracked (phone_place::in_front). A list of the game's (the car list, the
/// radio list) is as high as what it holds; the phone's own screens are the phone's height.
fn phone_panel(frame: &place::Frame, aspect: f32) -> Option<Panel> {
    let list = phone_place::hand_list_height();
    let placed = match hand_pose(1) {
        Some(hand) => {
            let at = Vec3 { x: hand.pos[0], y: hand.pos[1], z: hand.pos[2] };
            phone_place::in_hand(frame.position, frame.orientation, at, aspect, if list > 0.0 { list } else { phone_place::HAND_HEIGHT })
        }
        None => phone_place::in_front(frame.position, frame.orientation, aspect),
    };
    placed.valid.then(|| panel_at(placed.position, placed.orientation, placed.width, placed.height))
}

// ---- the panels drawn

/// One eye of the picture: where it looks from and its rectangle in the target.
struct Eye {
    pose: xr::Posef,
    fov: xr::Fovf,
    rect: RECT,
}
fn space_pose(p: &xr::Posef) -> space_quad::Pose {
    let (o, t) = (p.orientation, p.position);
    space_quad::Pose {
        orientation: space_quad::Quat { x: o.x, y: o.y, z: o.z, w: o.w },
        position: space_quad::Vec3 { x: t.x, y: t.y, z: t.z },
    }
}
/// The plan's panels drawn into `target` (in RENDER_TARGET) as `eye` sees them. The canvases hold sRGB-coded
/// premultiplied colour: read as light, composed as light, as the compositor composed the layers.
fn draw(quads: &mut SpaceQuads, device: &ID3D12Device, list: &ID3D12GraphicsCommandList, target: *mut c_void, view: i32, eye: &Eye, plan: &Plan) {
    let pose = space_pose(&eye.pose);
    let fov = space_quad::Fov {
        angle_left: eye.fov.angle_left,
        angle_right: eye.fov.angle_right,
        angle_up: eye.fov.angle_up,
        angle_down: eye.fov.angle_down,
    };
    let target = Target { resource: target, view, rect: eye.rect, mip: 0 };
    for shown in &plan.shown {
        let panel = shown.panel.for_eye(v(eye.pose.position), v(plan.head.position));
        let quad = SpaceQuad {
            pose: space_quad::Pose {
                orientation: space_quad::Quat { x: panel.orientation.x, y: panel.orientation.y, z: panel.orientation.z, w: panel.orientation.w },
                position: space_quad::Vec3 { x: panel.position.x, y: panel.position.y, z: panel.position.z },
            },
            width: panel.width,
            height: panel.height,
            uv: shown.uv,
        };
        quads.draw(
            Some(device),
            Some(list),
            &target,
            &pose,
            &fov,
            shown.canvas.canvas.as_ref(),
            DXGI_FORMAT_R8G8B8A8_UNORM_SRGB.0,
            &quad,
            Blend::Panel,
            1.0,
            0.0,
        );
    }
}
fn note_site(site: i32) {
    if SITE.swap(site, Relaxed) != site {
        cvr_host::log!(
            "[hud-frame] the HUD is drawn {}\n",
            if site == 1 { "in the engine's frame, at the end of its last list" } else { "into the eyes' images" }
        );
    }
}

// ---- the engine's list

/// The frame's last render node, which draws the composed frame into the back buffer.
const FINAL_2D_NODE: u32 = 0x41_72C8;
const BUFFERS: usize = 4;
/// The swapchain's buffers as the last Present knew them, and what the frame in each was given (HANDLED | MAIN_SHOWN).
static BACK: [AtomicUsize; BUFFERS] = [const { AtomicUsize::new(0) }; BUFFERS];
static DRAWN: [AtomicU32; BUFFERS] = [const { AtomicU32::new(0) }; BUFFERS];

/// The eyes as the last Present located them: their poses and FOVs, the head they were located with.
#[derive(Clone, Copy)]
struct Located {
    poses: [xr::Posef; 2],
    heads: [xr::Posef; 2],
    fovs: [xr::Fovf; 2],
}
static LOCATED: Mutex<Option<Located>> = Mutex::new(None);
/// The eyes' offsets from the head, turned with `head`.
fn eye_offsets(head: &xr::Posef) -> [Vec3; 2] {
    let Some(l) = *lock(&LOCATED) else { return [Vec3::default(); 2] };
    [0, 1].map(|eye| {
        let e = rebase_image_eye_pose(&l.heads[eye], &l.poses[eye], head).position;
        Vec3 { x: e.x - head.position.x, y: e.y - head.position.y, z: e.z - head.position.z }
    })
}

/// The list the frame's back buffer was bound on, the pose it was rendered from, the buffer's state on that list.
struct Mark {
    buffer: usize,
    index: usize,
    label: PoseIdentity,
    state: D3D12_RESOURCE_STATES,
}
static MARKED: AtomicUsize = AtomicUsize::new(0);
static MARK: Mutex<Option<Mark>> = Mutex::new(None);

/// The game presents: its swapchain's buffers.
///
/// # Safety
/// `chain` is null or the game's swapchain.
pub unsafe fn present(chain: *mut c_void) {
    // SAFETY: the caller's swapchain.
    let Some(chain) = (unsafe { IDXGISwapChain::from_raw_borrowed(&chain) }) else { return };
    for (i, slot) in BACK.iter().enumerate() {
        // SAFETY: a live swapchain; the reference is dropped at once (a resize needs every one gone).
        let buffer = unsafe { chain.GetBuffer::<ID3D12Resource>(i as u32) }.map_or(0, |b| b.as_raw() as usize);
        slot.store(buffer, Relaxed);
    }
}
/// The frame's eyes as this Present located them, for the next frames' panels.
pub fn located(poses: &[xr::Posef; 2], heads: &[xr::Posef; 2], fovs: &[xr::Fovf; 2]) {
    *lock(&LOCATED) = Some(Located { poses: *poses, heads: *heads, fovs: *fovs });
}
/// What the presented buffer was given (HANDLED | MAIN_SHOWN), once.
pub fn take_drawn(back_buffer: *mut c_void) -> u32 {
    BACK.iter().position(|b| b.load(Relaxed) == back_buffer as usize).map_or(0, |i| DRAWN[i].swap(0, Relaxed))
}
/// A colour target bound by the engine (before the bind is recorded): the final 2D node's back buffer, in MAIN's view,
/// marks its list -- the bind the frame's own label is taken from (image_pose's).
///
/// # Safety
/// The bind's own list and handles.
pub unsafe fn target_bound(list: *mut c_void, count: u32, handles: *const usize, node: u32, side: i32) {
    if node != FINAL_2D_NODE || side != 0 || count != 1 || handles.is_null() {
        return;
    }
    // SAFETY: the bind's handle.
    let target = unsafe { cvr_capture_rtv_resource_lookup(*handles) } as usize;
    let Some(index) = BACK.iter().position(|b| target != 0 && b.load(Relaxed) == target) else { return };
    // SAFETY: all-zero is an empty identity; the getter fills it.
    let mut label: PoseIdentity = unsafe { core::mem::zeroed() };
    unsafe { cvr_pose_node_current((&raw mut label).cast()) };
    if !label.present() || label.view != 1 {
        return;
    }
    *lock(&MARK) = Some(Mark { buffer: target, index, label, state: D3D12_RESOURCE_STATE_RENDER_TARGET });
    MARKED.store(list as usize, Release);
}
/// The engine's barriers on a marked list: the back buffer's state followed.
///
/// # Safety
/// `barriers` holds `count` barriers.
pub unsafe fn note_barriers(list: *mut c_void, count: u32, barriers: *const D3D12_RESOURCE_BARRIER) {
    if MARKED.load(Acquire) != list as usize || barriers.is_null() || cvr_host::probe::internal() {
        return;
    }
    let mut guard = lock(&MARK);
    let Some(mark) = guard.as_mut() else { return };
    for i in 0..count as usize {
        // SAFETY: the caller's barriers; a transition's member and its pointer's bits.
        unsafe {
            let b = &*barriers.add(i);
            if b.Type != D3D12_RESOURCE_BARRIER_TYPE_TRANSITION {
                continue;
            }
            let t = &b.Anonymous.Transition;
            let resource: usize = core::mem::transmute_copy(&t.pResource);
            if resource == mark.buffer {
                mark.state = t.StateAfter;
            }
        }
    }
}
/// The engine draws both eyes into the back buffer and its frame goes to the headset as it is: not a menu's or a
/// loading screen's one picture, no generated frames in between.
fn engine_draws() -> bool {
    crate::engine_stereo::cvr_engine_stereo_enabled()
        && crate::engine_stereo::cvr_engine_stereo_rendering()
        && lc!(xrHudPanel) != 0
        && !cvr_gpu::framegen_core::cvr_framegen_enabled()
        && !crate::xr_capture::shared_menu_frame()
        && !crate::menu_lobby::cvr_menu_lobby_loading_in_space()
        && cvr_xr::published::bind_pose_to_image(read(&raw const CyberpunkVR_BindPoseToImage), || cvr_xr::published::external_reset_pending())
}
static QUADS: Mutex<Option<SpaceQuads>> = Mutex::new(None);
/// The canvases the last recorded list reads, and when it was recorded: held until the next is, when that one has long
/// been queued (the capture that refills a canvas runs on the same queue, after it).
static HELD: Mutex<(u64, Vec<Arc<CanvasFrame>>)> = Mutex::new((0, Vec::new()));

/// The engine closes a list: the marked one gets the panels at its end.
///
/// # Safety
/// `list` is the engine's live list, being recorded on this thread.
pub unsafe fn before_close(list: *mut c_void) {
    if list.is_null() || MARKED.load(Acquire) != list as usize || cvr_host::probe::internal() {
        return;
    }
    MARKED.store(0, Release);
    let Some(mark) = lock(&MARK).take() else { return };
    DRAWN[mark.index].store(0, Relaxed);
    if !engine_draws() {
        return;
    }
    let Some(located) = *lock(&LOCATED) else { return };
    // SAFETY (whole body): the engine's live list; the game's device; the swapchain's buffer, alive while it is bound.
    unsafe {
        let Some(l) = ID3D12GraphicsCommandList::from_raw_borrowed(&list) else { return };
        let device = *cvr_xr::submit_state::SUBMIT.device.get();
        let Some(device) = ID3D12Device::from_raw_borrowed(&device) else { return };
        let buffer = mark.buffer as *mut c_void;
        let Some(resource) = ID3D12Resource::from_raw_borrowed(&buffer) else { return };
        let desc = resource.GetDesc();
        if desc.Width < 2 || !(mark.state == D3D12_RESOURCE_STATE_PRESENT || mark.state == D3D12_RESOURCE_STATE_RENDER_TARGET) {
            return;
        }
        // The capture's own rule: the label of the pose the engine rendered from, in the tracking space of now (a frame
        // of another is not submitted with it; its eyes' images get the panels).
        if mark.label.head.origin_serial != cvr_xr::tracking::origin_serial() {
            return;
        }
        let head = mark.label.local_head;
        let plan = plan(&head, false);
        if !plan.shown.is_empty() {
            let held: Vec<Arc<CanvasFrame>> = plan.shown.iter().map(|s| s.canvas.clone()).collect();
            let canvases: Vec<*mut c_void> = held.iter().filter_map(|f| f.canvas.as_ref()).map(|c| c.as_raw()).collect();
            let half = (desc.Width / 2) as i32;
            let _internal = cvr_host::probe::Internal::new();
            let to = |before, after| crate::xr_capture::transition(resource, before, after);
            if mark.state == D3D12_RESOURCE_STATE_PRESENT {
                l.ResourceBarrier(&[to(D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_RENDER_TARGET)]);
            }
            let view = crate::lobby_intro::linear_view(desc.Format).0;
            let mut quads = lock(&QUADS);
            for eye in 0..2usize {
                let x = if eye == 0 { 0 } else { desc.Width as i32 - half };
                let eye = Eye {
                    pose: rebase_image_eye_pose(&located.heads[eye], &located.poses[eye], &head),
                    fov: located.fovs[eye],
                    rect: RECT { left: x, top: 0, right: x + half, bottom: desc.Height as i32 },
                };
                draw(quads.get_or_insert_with(SpaceQuads::default), device, l, buffer, view, &eye, &plan);
            }
            drop(quads);
            if mark.state == D3D12_RESOURCE_STATE_PRESENT {
                l.ResourceBarrier(&[to(D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_PRESENT)]);
            }
            cvr_gpu::command_resources::keep(l, &canvases);
            *lock(&HELD) = (tick_ms(), held);
        }
        DRAWN[mark.index].store(HANDLED | if plan.main { MAIN_SHOWN } else { 0 }, Relaxed);
        note_site(1);
    }
}

// ---- the eyes' images

const SUBMIT_RING: usize = cvr_gpu::SUBMIT_RING;
static XR_QUADS: Mutex<Option<SpaceQuads>> = Mutex::new(None);
/// What a submit allocator's list reads: the canvases' frames (a held one is not refilled: the capture has three a
/// channel) and their textures.
struct XrHeld {
    frames: Vec<Arc<CanvasFrame>>,
    textures: Vec<ID3D12Resource>,
    /// The submit fence value its list is done at.
    value: u64,
}
static XR_HELD: Mutex<[XrHeld; SUBMIT_RING]> =
    Mutex::new([const { XrHeld { frames: Vec::new(), textures: Vec::new(), value: 0 } }; SUBMIT_RING]);
/// A submit allocator taken for a cycle's list: the GPU is done with what its last one read, and with what every list
/// the submit fence's `completed` value has passed read (the capture's slots come free without waiting a whole ring).
pub fn xr_cycle(index: u32, completed: u64) {
    let mut held = lock(&XR_HELD);
    for (i, h) in held.iter_mut().enumerate() {
        if i == index as usize % SUBMIT_RING || (h.value != 0 && h.value <= completed) {
            h.frames.clear();
            h.textures.clear();
            h.value = 0;
        }
    }
}

/// The HUD of one cycle's images: the panels against the head located for the display, the views the pictures are
/// submitted with.
pub struct XrPlan {
    plan: Plan,
    device: *mut c_void,
    format: i32,
    pub poses: [xr::Posef; 2],
    pub fovs: [xr::Fovf; 2],
    size: [(i32, i32); 2],
}
impl XrPlan {
    /// `finished`: the copies run on another queue than the game's. `index` the submit allocator, `value` the submit
    /// fence value its list is done at.
    pub fn new(head: &xr::Posef, finished: bool, device: *mut c_void, format: i32, size: [(i32, i32); 2], index: u32, value: u64) -> XrPlan {
        let plan = plan(head, finished);
        {
            let mut held = lock(&XR_HELD);
            // On the game's queue the cycles before are queued already, ahead of any refill: only a reader on another
            // queue keeps its frames until the GPU is done with them.
            if !finished {
                for h in held.iter_mut() {
                    h.frames.clear();
                }
            }
            let h = &mut held[index as usize % SUBMIT_RING];
            h.frames = plan.shown.iter().map(|s| s.canvas.clone()).collect();
            h.textures = plan.shown.iter().filter_map(|s| s.canvas.canvas.clone()).collect();
            h.value = value;
        }
        {
            // the engine's lists do not draw now: the last one is long queued
            let mut held = lock(&HELD);
            if tick_ms().wrapping_sub(held.0) > 300 {
                held.1.clear();
            }
        }
        note_site(2);
        let none = xr::Posef { orientation: xr::Quaternionf { x: 0.0, y: 0.0, z: 0.0, w: 1.0 }, position: xr::Vector3f { x: 0.0, y: 0.0, z: 0.0 } };
        let fov = xr::Fovf { angle_left: 0.0, angle_right: 0.0, angle_up: 0.0, angle_down: 0.0 };
        XrPlan { plan, device, format, poses: [none; 2], fovs: [fov; 2], size }
    }
    pub fn main_shown(&self) -> bool {
        self.plan.main
    }
    /// The panels drawn into the eye's image (in RENDER_TARGET).
    ///
    /// # Safety
    /// The cycle's live recording list and image.
    pub unsafe fn record(&self, list: *mut c_void, target: *mut c_void, eye: u32) {
        let e = eye as usize & 1;
        // SAFETY: the caller's list and the game's device.
        let (Some(list), Some(device)) =
            (unsafe { ID3D12GraphicsCommandList::from_raw_borrowed(&list) }, unsafe { ID3D12Device::from_raw_borrowed(&self.device) })
        else {
            return;
        };
        let (width, height) = self.size[e];
        let eye = Eye { pose: self.poses[e], fov: self.fovs[e], rect: RECT { left: 0, top: 0, right: width, bottom: height } };
        let mut quads = lock(&XR_QUADS);
        draw(quads.get_or_insert_with(SpaceQuads::default), device, list, target, DXGI_FORMAT(self.format).0, &eye, &self.plan);
    }
}

/// The manager's shutdown (its GPU work drained): the channels let go, nothing drawn until the next Present locates.
pub fn shutdown() {
    *lock(&LOCATED) = None;
    for channel in 0..hud_panel::CHANNELS as u32 {
        hud_panel::cvr_hud_panel_drop_consumer(channel);
    }
    lock(&HELD).1.clear();
    for index in 0..SUBMIT_RING as u32 {
        xr_cycle(index, u64::MAX);
    }
    *lock(&XR_QUADS) = None;
    CyberpunkVR_VehicleMinimapProjected.store(0, Relaxed);
}
