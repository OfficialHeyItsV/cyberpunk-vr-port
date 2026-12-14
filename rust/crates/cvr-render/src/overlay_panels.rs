//! THE SETTINGS PANELS (formerly src/Overlay/OverlayPanels.cpp), written against the panels' widgets (`ui`): ImGui
//! in the overlay, the recorder in the VR menu's pages. So far: the VR hands panel -- hand tracking and the diagnostic
//! dump, the body settings persisted through the live controls' snapshot (hands only, roomscale, the body rotation
//! mode, VRIK's cutscene suspension on foot and in a vehicle, the scene camera's smoothing, the free-look cones, the
//! body's free zone), the arm IK calibration kept two-way with the manager's (sliders follow the loaded or
//! auto-calibrated values whenever nothing is being dragged, edits applied at once and saved when released), the
//! T-pose auto-calibration, the camera mount and its trims.
use core::sync::atomic::{AtomicPtr, Ordering::*};
use std::sync::Mutex;

use cvr_crt::Arg;
use cvr_settings::live_controls_ui_state::LiveControlsUiState;

use crate::ui;

/// What the hands panel asks of the C++ half (OpenXRManager's calibration).
#[repr(C)]
pub struct HandsRuntime {
    set_vr_hand_tracking_mode: extern "C" fn(i32),
    request_vr_diag: extern "C" fn(),
    get_vr_hand_calib: extern "C" fn(*mut f32),
    set_vr_hand_calib: extern "C" fn(*const f32),
    get_calibration_state: extern "C" fn() -> i32,
    get_calibration_progress: extern "C" fn() -> f32,
    start_auto_calibration: extern "C" fn(f32),
    get_camera_offset: extern "C" fn(*mut f32),
    bake_camera_offset: extern "C" fn(),
    clear_camera_offset: extern "C" fn(),
    save_calibration: extern "C" fn(),
    load_calibration: extern "C" fn(),
    set_shoulder_anatomical: extern "C" fn(f32, f32, f32, f32, f32, f32),
}
// SAFETY: the table holds plain functions.
unsafe impl Sync for HandsRuntime {}
/// The table, built here: the manager's calibration is cvr-xr's (switches.rs, calibration.rs; formerly a C++ table of
/// OpenXRManager calls).
static HANDS_RT: HandsRuntime = HandsRuntime {
    set_vr_hand_tracking_mode: xr::set_vr_hand_tracking_mode,
    request_vr_diag: xr::request_vr_diag,
    get_vr_hand_calib: xr::get_vr_hand_calib,
    set_vr_hand_calib: xr::set_vr_hand_calib,
    get_calibration_state: xr::get_calibration_state,
    get_calibration_progress: xr::get_calibration_progress,
    start_auto_calibration: xr::start_auto_calibration,
    get_camera_offset: xr::get_camera_offset,
    bake_camera_offset: xr::bake_camera_offset,
    clear_camera_offset: xr::clear_camera_offset,
    save_calibration: xr::save_calibration,
    load_calibration: xr::load_calibration,
    set_shoulder_anatomical: xr::set_shoulder_anatomical,
};
fn hands_rt() -> &'static HandsRuntime {
    &HANDS_RT
}

/// OpenXRManager's calibration and switches, as its inline members did them (include/Runtimes/OpenXRManager.hpp,
/// src/Runtimes/OpenXRCalibration.cpp): the state is cvr-xr's.
pub(crate) mod xr {
    use core::sync::atomic::Ordering::Relaxed;
    use cvr_camera::anchor::AnchorVector;
    use cvr_settings::live_controls_ui_state::LiveControlsUiState;
    use cvr_xr::calibration::{
        cvr_xr_calibration, cvr_xr_load_calibration, cvr_xr_save_calibration, cvr_xr_start_auto_calibration,
        CalibrationShared,
    };
    use cvr_xr::switches::SWITCHES;

    extern "C" {
        /// cvr::camera::ReadNeckCameraMount (cvr-rig's rig.rs).
        fn cvr_vrik_read_neck_camera_mount(offset: *mut AnchorVector) -> bool;
        /// cvr-ffi's host.rs: the plugin's main log.
        fn cvr_log_write(text: *const core::ffi::c_char, len: usize);
    }
    fn cal() -> &'static CalibrationShared {
        // SAFETY: a static block, alive for the process.
        unsafe { &*cvr_xr_calibration() }
    }
    pub extern "C" fn set_vr_hand_tracking_mode(mode: i32) {
        SWITCHES.hand_tracking_mode.store(mode, Relaxed);
    }
    pub extern "C" fn request_vr_diag() {
        SWITCHES.log_diag_request.fetch_add(1, Relaxed);
    }
    pub extern "C" fn get_vr_hand_calib(out: *mut f32) {
        for (i, v) in cal().calib.iter().enumerate() {
            // SAFETY: the caller's 14 floats.
            unsafe { *out.add(i) = v.load() };
        }
    }
    /// SetVRHandCalib: the 14 values in the [33..47] slots' order, then valid.
    pub extern "C" fn set_vr_hand_calib(values: *const f32) {
        for (i, v) in cal().calib.iter().enumerate() {
            // SAFETY: the caller's 14 floats.
            v.store(unsafe { *values.add(i) });
        }
        cal().calib_valid.store(1, Relaxed);
    }
    pub extern "C" fn get_calibration_state() -> i32 {
        cal().calib_state.load(Relaxed)
    }
    pub extern "C" fn get_calibration_progress() -> f32 {
        cal().calib_progress.load()
    }
    pub extern "C" fn start_auto_calibration(seconds: f32) {
        cvr_xr_start_auto_calibration(seconds);
    }
    /// The effective offset: the neutral-neck mount plus the stored camera trim.
    pub extern "C" fn get_camera_offset(out: *mut f32) {
        let mut mount = AnchorVector::default();
        // SAFETY: a mount to fill.
        unsafe { cvr_vrik_read_neck_camera_mount(&mut mount) };
        let trim = &cal().cam_bake_offset;
        // SAFETY: the caller's three floats.
        unsafe {
            *out = mount.x + trim[0].load();
            *out.add(1) = mount.y + trim[1].load();
            *out.add(2) = mount.z + trim[2].load();
        }
    }
    pub extern "C" fn clear_camera_offset() {
        for v in &cal().cam_bake_offset {
            v.store(0.0);
        }
    }
    /// BakeCameraOffset: reset to the rig's neutral neck mount, never sample an animated stance.
    pub extern "C" fn bake_camera_offset() {
        clear_camera_offset();
        // SAFETY: plain numbers and flags, assigned whole by the getter.
        let mut controls: LiveControlsUiState = unsafe { core::mem::zeroed() };
        // SAFETY: a snapshot to fill, then applied and saved whole.
        unsafe {
            super::GetLiveControlsUiState(&mut controls);
            controls.xrHeadOffsetX = 0.0;
            controls.xrHeadOffsetY = 0.0;
            controls.xrHeadOffsetZ = 0.0;
            crate::live_controls_ui::SetLiveControlsUiState(&controls, 1);
        }
        cvr_xr_save_calibration();
        let line = "Camera mount reset: neutral neck + 12cm forward (a woman's body 10cm), reference eyes + 10cm up.\n";
        // SAFETY: the text and its length.
        unsafe { cvr_log_write(line.as_ptr().cast(), line.len()) };
    }
    pub extern "C" fn save_calibration() {
        cvr_xr_save_calibration();
    }
    pub extern "C" fn load_calibration() {
        cvr_xr_load_calibration();
    }
    /// SetShoulderAnatomical: the anatomical HMD -> shoulder offsets, then valid.
    pub extern "C" fn set_shoulder_anatomical(rx: f32, ry: f32, rz: f32, lx: f32, ly: f32, lz: f32) {
        for (v, x) in cal().calib_ext.iter().zip([rx, ry, rz, lx, ly, lz]) {
            v.store(x);
        }
        cal().calib_ext_valid.store(1, Relaxed);
    }
    /// GetSharedSlot: the shared slots' block the present keeps, 0 outside it.
    pub extern "C" fn shared_slot(i: i32) -> f32 {
        let p = SWITCHES.shared_hands.load(Relaxed);
        if p.is_null() || !(0..256).contains(&i) {
            return 0.0;
        }
        // SAFETY: the present's 256-slot block.
        unsafe { *p.add(i as usize) }
    }
    pub extern "C" fn set_weapon_aim_enable(enable: i32) {
        SWITCHES.weapon_aim_enable.store(enable, Relaxed);
    }
}

// The overlay's own state and the C++ half's services the panels' tables hand on.
#[allow(non_upper_case_globals)]
extern "C" {
    /// ImGuiOverlay.cpp's: the compact ADS telemetry panel's switch and place, the hand gizmos' switches and scale.
    #[link_name = "?g_showCompactAdsTelemetry@overlay@@3_NA"]
    static mut g_showCompactAdsTelemetry: bool;
    #[link_name = "?g_compactAdsTelemetryX@overlay@@3MA"]
    static mut g_compactAdsTelemetryX: f32;
    #[link_name = "?g_compactAdsTelemetryY@overlay@@3MA"]
    static mut g_compactAdsTelemetryY: f32;
    #[link_name = "?g_drawHandLocator@overlay@@3_NA"]
    static mut g_drawHandLocator: bool;
    #[link_name = "?g_drawHandProxy3D@overlay@@3_NA"]
    static mut g_drawHandProxy3D: bool;
    #[link_name = "?g_drawHandDebugAxes@overlay@@3_NA"]
    static mut g_drawHandDebugAxes: bool;
    #[link_name = "?g_handLocatorScale@overlay@@3MA"]
    static mut g_handLocatorScale: f32;
    /// VrCore.cpp's: the verbose channel, the vehicle's state.
    #[link_name = "?g_verboseLog@@3HC"]
    static mut g_verboseLog: i32;
    #[link_name = "?g_isDriving@@3U?$atomic@_N@std@@A"]
    static g_isDriving: core::sync::atomic::AtomicBool;
    #[link_name = "?g_vehicleState@@3U?$atomic@H@std@@A"]
    static g_vehicleState: core::sync::atomic::AtomicI32;
}
unsafe extern "C" {
    /// The game upscaler's CAS block (xr_manager_services.rs).
    safe fn cvr_cpp_blocks_cas() -> bool;
}

extern "C" {
    /// cvr-rig wheel_grab.rs: the vehicle driven is a motorcycle.
    fn cvr_anim_wheel_mounted_bike() -> bool;
    /// cvr-rig haptics.rs: a haptic event (1 the belt touch) for a hand mask (1 left, 2 right).
    fn cvr_haptics_play(event: i32, hand_mask: i32);
    fn GetLiveControlsUiState(out: *mut LiveControlsUiState);
    fn cvr_rotation_mode_from_flags(physical: i32, tracked: i32, hybrid: i32, head_led: i32) -> i32;
    static CyberpunkVR_RuntimeDiagnostics: i32;
    static CyberpunkVR_BodyYawFollowDeadDeg: f32;
    static CyberpunkVR_DebugBodyFollowOffsetDeg: f32;
    static CyberpunkVR_DebugBodyFollowErrDeg: f32;
}
macro_rules! g {
    ($name:ident) => {{
        // SAFETY: an export of the C++ half, alive for the process.
        #[allow(unused_unsafe)]
        let value = unsafe { core::ptr::read_volatile(&raw const $name) };
        value
    }};
}

/// The overlay's snapshot of the live controls, taken now.
fn ui_state() -> LiveControlsUiState {
    // SAFETY: plain numbers and flags; the C++ half assigns the whole snapshot.
    let mut st: LiveControlsUiState = unsafe { core::mem::zeroed() };
    // SAFETY: a snapshot to fill.
    unsafe { GetLiveControlsUiState(&mut st) };
    st
}
/// Applied and saved, as the panel saves.
fn persist(st: &LiveControlsUiState) {
    // SAFETY: a whole snapshot.
    unsafe { crate::live_controls_ui::SetLiveControlsUiState(st, 1) };
}

/// The baked wrist euler base (Runtimes/WristBase.hpp): the calibration's wrist sliders are offsets from it.
const WRIST_BASE: [f32; 6] = [0.0, -90.0, -21.0, -180.0, -90.0, -15.0];

/// The hands panel's own state (statics of the C++ panel): the tracking switch and the calibration sliders.
struct Hands {
    tracking: bool,
    scale_r: f32,
    scale_l: f32,
    height_r: f32,
    height_l: f32,
    swing_r: f32,
    swing_l: f32,
    pole_r: f32,
    pole_l: f32,
    w_rp: f32,
    w_ry: f32,
    w_rr: f32,
    w_lp: f32,
    w_ly: f32,
    w_lr: f32,
    cal_dirty: bool,
}
static HANDS: Mutex<Hands> = Mutex::new(Hands {
    tracking: true, // default ON -- the backend's hand tracking mode also starts at 4
    scale_r: 1.05,
    scale_l: 1.06,
    height_r: 0.0,
    height_l: 0.0,
    swing_r: 1.0,
    swing_l: 1.0,
    pole_r: 0.0,
    pole_l: 0.0,
    w_rp: 0.0,
    w_ry: 0.0,
    w_rr: 0.0,
    w_lp: 0.0,
    w_ly: 0.0,
    w_lr: 0.0,
    cal_dirty: false,
});

/// Combo index -> stored minimum tier: Never (-1), Tier 2+ (1), Tier 3+ (2), Tier 4+ (3), Tier 5 (4).
const TIER_VALUES: [i32; 5] = [-1, 1, 2, 3, 4];

/// One cutscene-suspension combo; `vehicle` picks the field.
fn scene_suspend_control(
    st: &mut LiveControlsUiState,
    vehicle: bool,
    label: &str,
    id: &str,
    labels: &[&core::ffi::CStr],
    fallback: i32,
    help: &core::ffi::CStr,
) {
    let tier = if vehicle {
        st.xrVehicleCutsceneSuspendTier
    } else {
        st.xrCutsceneSuspendTier
    };
    let mut idx = TIER_VALUES
        .iter()
        .position(|&v| v == tier)
        .map_or(fallback, |i| i as i32);
    if ui::combo_str(&format!("{label}{id}"), &mut idx, labels) {
        let value = TIER_VALUES[idx as usize];
        if vehicle {
            st.xrVehicleCutsceneSuspendTier = value;
        } else {
            st.xrCutsceneSuspendTier = value;
        }
        persist(st);
    }
    if ui::is_item_hovered() {
        ui::set_tooltip(c"%s", &[Arg::S(help.as_ptr())]);
    }
}

/// DrawVRHandsControls: everything that used to live only in the desktop CET window; values reach the arm IK through
/// the manager. The defaults mirror the plugin's baked calibration, so the rig behaves the same before anything is
/// touched.
#[no_mangle]
pub extern "C" fn cvr_draw_vr_hands_controls() {
    let rt = hands_rt();
    let mut h = HANDS.lock().unwrap_or_else(|p| p.into_inner());
    // Must be 4 = full-arm IK (what the CET "Start VR Tracking" button uses).
    if ui::checkbox(c"Start VR hand tracking", &mut h.tracking) {
        (rt.set_vr_hand_tracking_mode)(if h.tracking { 4 } else { 0 });
    }
    ui::same_line();
    if ui::button(c"Log VR Diag") {
        (rt.request_vr_diag)();
    }
    ui::tooltip(c"Dumps gizmo vs. bone poses to vrik_diag.txt (next to dxgi.dll)\nfor tuning the arm IK. Same as the CET 'Log VR Diag' button.");

    ui::separator();
    // One body-yaw policy; the compatible ini flags persisted together.
    {
        let mut st = ui_state();
        let mut hands_only = st.xrBodyHandsOnly != 0;
        if ui::checkbox(c"Hands only (hide the body)", &mut hands_only) {
            st.xrBodyHandsOnly = hands_only as i32;
            persist(&st);
        }
        ui::tooltip(c"Draw only your hands: the rest of the body and all clothing are hidden,\nthe arms are cut at the wrists. The tactical belt and the weapons\nhanging in their holsters stay visible.");
        // main's 0.2.4: the physical hands' switches (the VR menu has them too)
        let mut collision = st.xrHandCollision != 0;
        if ui::checkbox(c"Hand collision", &mut collision) {
            st.xrHandCollision = collision as i32;
            persist(&st);
        }
        ui::tooltip(c"Hands and arms stop at the body and at each other.\nEmpty hands also stop at walls and furniture (static world geometry).\nOnly the drawn arm stops; your real hand does not.");
        let mut collision_vehicle = st.xrHandCollisionVehicle != 0;
        if ui::checkbox(c"Hand collision in vehicles", &mut collision_vehicle) {
            st.xrHandCollisionVehicle = collision_vehicle as i32;
            persist(&st);
        }
        ui::tooltip(c"Seated, hands stop at the car's cabin, the body and each other.\nA hand on the wheel is never stopped.");
        let mut hand_push = st.xrHandPush != 0;
        if ui::checkbox(c"Hands push loose objects", &mut hand_push) {
            st.xrHandPush = hand_push as i32;
            persist(&st);
        }
        ui::tooltip(c"An empty hand clear of the body shoves bottles, crates and the like, and a hand pressed\nagainst a light prop knocks that one prop loose. Never in a vehicle.\nExperimental: turn it off if the player is ever thrown about.");
        let mut prop_grab = st.xrPropGrab != 0;
        if ui::checkbox(c"Pick up small objects", &mut prop_grab) {
            st.xrPropGrab = prop_grab as i32;
            persist(&st);
        }
        ui::tooltip(c"Squeeze the grip at a loose object to carry it, let go to drop or throw it. One hand lifts\nabout 6 kg, two about 30, and the other hand can take it over.\nExperimental: turn it off if the player is ever thrown about.");
        let mut debug_view = st.xrDebugView != 0;
        if ui::checkbox(c"Show collision shapes and rays", &mut debug_view) {
            st.xrDebugView = debug_view as i32;
            persist(&st);
        }
        ui::tooltip(c"For finding faults, and it costs frame rate. Stays off after a restart.\nBlue the hands, cyan the fingers, magenta people. From PhysX within 2 m: grey the world, yellow what moves.\nRays: green free, red up to what they hit. In a carried thing: orange the place taken, white the palm.");
        let mut carry_picture = st.xrCarryPicture != 0;
        if ui::checkbox(c"Carried objects stick to the hand", &mut carry_picture) {
            st.xrCarryPicture = carry_picture as i32;
            persist(&st);
        }
        ui::tooltip(c"Draws a carried thing on the hand in the same frame, while its body follows in the physics.\nAgainst a wall the picture goes back to the body. Off: the picture is on the body, and trails a swing.");
        let mut lead_ms = st.xrCarryLead * 1000.0;
        if ui::slider_float(c"Carried objects lead the hand (ms)", &mut lead_ms, 0.0, 100.0, c"%.0f") {
            st.xrCarryLead = lead_ms * 0.001;
            persist(&st);
        }
        ui::tooltip(c"Physics reaches the screen after the hand does. Raise it until a thing swung fast stops trailing the hand,\nlower it if it runs ahead when the hand stops.");
        let mut contact_cm = st.xrContactMargin * 100.0;
        if ui::slider_float(c"Distance kept from surfaces (cm)", &mut contact_cm, 0.0, 5.0, c"%.1f") {
            st.xrContactMargin = contact_cm * 0.01;
            persist(&st);
        }
        ui::tooltip(c"The game's collision is simpler and often smaller than what is drawn. More distance keeps\nhands and fingers out of the mesh, and makes them stop a little before they touch.");
        let mut roomscale = st.xrRoomscaleMovement != 0;
        if ui::checkbox(c"Roomscale movement", &mut roomscale) {
            st.xrRoomscaleMovement = roomscale as i32;
            persist(&st);
        }
        ui::tooltip(c"Move the player capsule with physical horizontal head movement.\nUses native collision/steps and preserves stick or WASD movement.\nSuspended in menus, vehicles and scripted movement.");
        // cvr::body::RotationMode: Off, HeadCone, Tracked, Hybrid, HeadLed.
        // SAFETY: Rust's own function under its C name.
        let mut mode = unsafe {
            cvr_rotation_mode_from_flags(
                st.xrPhysicalBodyRotation,
                st.xrTrackedBodyRotation,
                st.xrHybridBodyRotation,
                st.xrHeadLedBodyRotation,
            )
        };
        ui::set_next_item_width(410.0);
        if ui::combo(
            c"Body rotation",
            &mut mode,
            &[
                c"Stick / snap only",
                c"Head + free-look cone",
                c"HMD + controllers",
                c"Hybrid",
                c"Head-led (default)",
            ],
        ) {
            st.xrPhysicalBodyRotation = (mode == 1) as i32;
            st.xrTrackedBodyRotation = (mode == 2) as i32;
            st.xrHybridBodyRotation = (mode == 3) as i32;
            st.xrHeadLedBodyRotation = (mode == 4) as i32;
            persist(&st);
        }
        ui::tooltip(c"Head-led: the body stays while the head looks within 10 degrees, then turns\nto the head at 300 deg/s; looking down (past 30 degrees) it stays until 70 degrees. No controllers.\nHybrid: the head cone upright, HMD + controllers looking down or bent.\nHMD + controllers always disables the body cones. Missing tracking holds heading.");
        let tracked_body = mode == 2;
        let hybrid_body = mode == 3;
        let body_rot = mode != 0;
        // VRIK's cutscene suspension: each combo marks its own default (on foot Tier 3+, in a vehicle Tier 4+).
        scene_suspend_control(
            &mut st,
            false,
            "Suspend VRIK in cutscenes (on foot)",
            "##cutsceneSuspend",
            &[
                c"Never (VRIK always on)",
                c"Staged scenes and up (Tier 2+)",
                c"Tier 3 and up  [default]",
                c"Cinematics (Tier 4+)",
                c"Full cinematics only (Tier 5)",
            ],
            2,
            c"Applies only on foot. VRIK yields to the scene animation at or above this tier.\nThe vehicle threshold is configured separately below.",
        );
        scene_suspend_control(
            &mut st,
            true,
            "Suspend VRIK in cutscenes (vehicle)",
            "##cutsceneSuspendVehicle",
            &[
                c"Never (VRIK always on)",
                c"Staged scenes and up (Tier 2+)",
                c"Tier 3 and up",
                c"Cinematics (Tier 4+)  [default]",
                c"Full cinematics only (Tier 5)",
            ],
            3,
            c"Applies in vehicles, including passenger window combat.\nVRIK yields to the scene animation at or above this tier. Never keeps VRIK enabled.",
        );
        {
            let mut comfort = st.xrSceneCamComfortDeg;
            if ui::slider_float(
                c"Scene camera smoothing",
                &mut comfort,
                0.0,
                45.0,
                c"%.0f deg",
            ) {
                st.xrSceneCamComfortDeg = comfort;
                persist(&st);
            }
            ui::tooltip(c"While a scene drives the camera, its turning within this angle does not\nturn the view; past it the view eases after the scene camera. Cuts still switch at once.\n0 = the scene camera exactly as the game moves it. Default: 30 degrees.");
        }
        ui::begin_disabled(!body_rot || tracked_body);
        let mut cone = st.xrBodyFreeLookDeg;
        if ui::slider_float(c"Free-look cone", &mut cone, 0.0, 60.0, c"%.0f deg") {
            st.xrBodyFreeLookDeg = cone;
            persist(&st);
        }
        ui::tooltip(c"How far your head may turn before the body starts coming around.\nThe body settles toward the centre, then restores the full free-look zone.\nDefault: 10 degrees. Hybrid uses this value while looking ahead.");
        ui::end_disabled();
        ui::begin_disabled(mode != 1);
        let mut down_cone = st.xrBodyFreeLookDownDeg;
        if ui::slider_float(
            c"Free-look cone when looking down",
            &mut down_cone,
            0.0,
            90.0,
            c"%.0f deg",
        ) {
            st.xrBodyFreeLookDownDeg = down_cone;
            persist(&st);
        }
        ui::tooltip(c"Extra room to reach chest-mounted items.\nBlends in from 10 to 30 degrees of downward head tilt.\nNever narrows the normal cone; set the same value to disable widening.");
        let mut swim_cone = st.xrBodyFreeLookSwimDeg;
        if ui::slider_float(
            c"Free-look cone in water",
            &mut swim_cone,
            0.0,
            90.0,
            c"%.0f deg",
        ) {
            st.xrBodyFreeLookSwimDeg = swim_cone;
            persist(&st);
        }
        ui::tooltip(c"One fixed cone on the surface and underwater.\nLooking down and physical bending do not widen it. Default: 5 degrees.");
        ui::end_disabled();
        if tracked_body {
            ui::text_disabled(
                c"Body free-look cones are disabled in HMD + controllers mode.",
                &[],
            );
        }
        if hybrid_body {
            ui::text_disabled(
                c"Hybrid: head cone upright; HMD + controllers when looking down or bending.",
                &[],
            );
        }
        let mut radius_cm = st.xrBodyMoveRadius * 100.0;
        if ui::slider_float(
            c"Body movement free zone",
            &mut radius_cm,
            0.0,
            15.0,
            c"%.1f cm",
        ) {
            st.xrBodyMoveRadius = radius_cm * 0.01;
            persist(&st);
        }
        ui::tooltip(c"Small physical head movements leave the body in place.\nOutside this zone the body follows smoothly; camera tracking remains immediate.");
        if body_rot && !tracked_body && g!(CyberpunkVR_RuntimeDiagnostics) != 0 {
            ui::text(
                c"active cone %.1f deg | realign %+.1f deg | head-vs-body %+.1f deg",
                &[
                    Arg::F(g!(CyberpunkVR_BodyYawFollowDeadDeg) as f64),
                    Arg::F(g!(CyberpunkVR_DebugBodyFollowOffsetDeg) as f64),
                    Arg::F(g!(CyberpunkVR_DebugBodyFollowErrDeg) as f64),
                ],
            );
        }
    }

    ui::separator();
    ui::text_unformatted(c"Hand IK Calibration (per hand: R = right, L = left)");

    // TWO-WAY SYNC: the sliders follow the manager's live values (loaded from vrik_calibration.ini or auto-calibrated)
    // whenever nothing is being dragged -- one-way, the first touch pushed the defaults over the real calibration.
    let wb = WRIST_BASE;
    if !ui::is_any_item_active() {
        let mut c = [0.0f32; 14];
        (rt.get_vr_hand_calib)(c.as_mut_ptr());
        (h.scale_r, h.scale_l, h.height_r, h.height_l) = (c[0], c[1], c[2], c[3]);
        (h.swing_r, h.swing_l, h.pole_r, h.pole_l) = (c[4], c[5], c[6], c[7]);
        (h.w_rp, h.w_ry, h.w_rr) = (c[8] - wb[0], c[9] - wb[1], c[10] - wb[2]);
        (h.w_lp, h.w_ly, h.w_lr) = (c[11] - wb[3], c[12] - wb[4], c[13] - wb[5]);
    }

    let mut cal_changed = false;
    cal_changed |= ui::slider_float(c"Reach scale R", &mut h.scale_r, 0.80, 1.30, c"%.3f");
    cal_changed |= ui::slider_float(c"Reach scale L", &mut h.scale_l, 0.80, 1.30, c"%.3f");
    cal_changed |= ui::slider_float(c"Height R", &mut h.height_r, -0.20, 0.50, c"%.3f m");
    cal_changed |= ui::slider_float(c"Height L", &mut h.height_l, -0.20, 0.50, c"%.3f m");
    cal_changed |= ui::slider_float(c"Elbow swing R", &mut h.swing_r, -3.0, 3.0, c"%.2f");
    cal_changed |= ui::slider_float(c"Elbow swing L", &mut h.swing_l, -3.0, 3.0, c"%.2f");
    cal_changed |= ui::slider_float(c"Elbow pole R", &mut h.pole_r, -180.0, 180.0, c"%.1f deg");
    cal_changed |= ui::slider_float(c"Elbow pole L", &mut h.pole_l, -180.0, 180.0, c"%.1f deg");

    ui::separator();
    ui::text_unformatted(c"Wrist rotation offset (palm/finger alignment, deg)");
    cal_changed |= ui::slider_float(c"Wrist R pitch", &mut h.w_rp, -180.0, 180.0, c"%.1f");
    cal_changed |= ui::slider_float(c"Wrist R yaw", &mut h.w_ry, -180.0, 180.0, c"%.1f");
    cal_changed |= ui::slider_float(c"Wrist R roll", &mut h.w_rr, -180.0, 180.0, c"%.1f");
    cal_changed |= ui::slider_float(c"Wrist L pitch", &mut h.w_lp, -180.0, 180.0, c"%.1f");
    cal_changed |= ui::slider_float(c"Wrist L yaw", &mut h.w_ly, -180.0, 180.0, c"%.1f");
    cal_changed |= ui::slider_float(c"Wrist L roll", &mut h.w_lr, -180.0, 180.0, c"%.1f");

    ui::separator();
    // Auto-calibration: a T-pose sampled from the same controller poses that draw the gizmo hands.
    let c_state = (rt.get_calibration_state)();
    if c_state == 1 {
        let prog = (rt.get_calibration_progress)();
        ui::text_colored(
            [1.0, 0.9, 0.3, 1.0],
            c"AUTO-CALIBRATING: stretch arms STRAIGHT OUT to the sides,",
            &[],
        );
        ui::text_colored(
            [1.0, 0.9, 0.3, 1.0],
            c"stand straight facing forward. Hold for %.1fs (%.0f%%).",
            &[
                Arg::F(((1.0 - prog) * 4.0) as f64),
                Arg::F((prog * 100.0) as f64),
            ],
        );
        ui::progress_bar(prog, 280.0, 0.0);
    } else {
        if ui::button_sized(c"Start Auto-Calibration (T-pose, 4s)", 280.0, 0.0) {
            (rt.start_auto_calibration)(4.0);
        }
        ui::tooltip(c"Press once, then stretch BOTH gizmo hands OUT to the sides at shoulder height\nand stand straight facing forward. The mod measures the visible controller\npositions, computes shoulder pivots + arm scale, and saves the result\nto vrik_calibration.ini.");
        if c_state == 2 {
            ui::same_line();
            ui::text_colored([0.4, 1.0, 0.4, 1.0], c"Saved.", &[]);
        }
    }

    ui::separator();
    // Neutral rig alignment is automatic; this button only clears optional trims.
    {
        let mut cb = [0.0f32; 3];
        (rt.get_camera_offset)(cb.as_mut_ptr());
        ui::text_unformatted(c"Camera: neck + 12/10 cm forward, eyes + 10 cm up");
        if ui::button_sized(c"Reset camera to neck", 180.0, 0.0) {
            (rt.bake_camera_offset)();
        }
        ui::tooltip(c"Uses the neutral neck, 12 cm forward (10 for a woman's body) and 10 cm above reference eyes.\nResets camera trims; no stance, head direction or Bake measurement is needed.");
        ui::same_line();
        if ui::button_sized(c"Clear trim##cambake", 90.0, 0.0) {
            (rt.clear_camera_offset)();
            (rt.save_calibration)();
        }
        ui::text(
            c"camera mount: R %.3f  Fwd %.3f  Up %.3f",
            &[
                Arg::F(cb[0] as f64),
                Arg::F(cb[1] as f64),
                Arg::F(cb[2] as f64),
            ],
        );
    }

    ui::separator();
    let apply = ui::button(c"Apply Calibration");
    ui::same_line();
    let save = ui::button(c"Save");
    ui::same_line();
    let load = ui::button(c"Load");
    ui::same_line();
    if ui::button(c"Reset Defaults") {
        (h.scale_r, h.scale_l, h.height_r, h.height_l) = (1.05, 1.06, 0.0, 0.0);
        (h.swing_r, h.swing_l, h.pole_r, h.pole_l) = (1.0, 1.0, 0.0, 0.0);
        (h.w_rp, h.w_ry, h.w_rr, h.w_lp, h.w_ly, h.w_lr) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        (rt.set_shoulder_anatomical)(0.14, -0.17, 0.05, -0.14, -0.17, 0.05);
        cal_changed = true;
    }

    if cal_changed || apply {
        let calib = [
            h.scale_r,
            h.scale_l,
            h.height_r,
            h.height_l,
            h.swing_r,
            h.swing_l,
            h.pole_r,
            h.pole_l,
            wb[0] + h.w_rp,
            wb[1] + h.w_ry,
            wb[2] + h.w_rr,
            wb[3] + h.w_lp,
            wb[4] + h.w_ly,
            wb[5] + h.w_lr,
        ];
        (rt.set_vr_hand_calib)(calib.as_ptr());
    }
    // AUTOSAVE: edits persisted once the drag or press is released.
    if cal_changed {
        h.cal_dirty = true;
    }
    if h.cal_dirty && !ui::is_any_item_active() {
        (rt.save_calibration)();
        h.cal_dirty = false;
    }
    if save {
        (rt.save_calibration)();
    }
    if load {
        // The two-way sync above pulls the loaded values into the sliders next frame.
        (rt.load_calibration)();
    }

    draw_weapon_grip_section();
}

#[cfg(not(test))]
extern "C" {
    fn cvr_weapon_grip_ui_get(
        out_name: *mut core::ffi::c_char,
        name_cap: usize,
        out_weapon: *mut f32,
        out_global: *mut f32,
        out_live_err: *mut f32,
        out_flags: *mut i32,
    );
    fn cvr_weapon_grip_ui_set_weapon(
        gun_pitch: f32,
        gun_yaw: f32,
        gun_roll: f32,
        side_mm: f32,
        fwd_mm: f32,
        up_mm: f32,
    );
    fn cvr_weapon_grip_ui_set_global(
        pitch: f32,
        yaw: f32,
        roll: f32,
        side_mm: f32,
        fwd_mm: f32,
        up_mm: f32,
    );
    fn cvr_weapon_grip_ui_action(action: i32);
}

#[cfg(test)]
unsafe fn cvr_weapon_grip_ui_get(
    _: *mut core::ffi::c_char,
    _: usize,
    _: *mut f32,
    _: *mut f32,
    _: *mut f32,
    _: *mut i32,
) {}
#[cfg(test)]
unsafe fn cvr_weapon_grip_ui_set_weapon(_: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {}
#[cfg(test)]
unsafe fn cvr_weapon_grip_ui_set_global(_: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {}
#[cfg(test)]
unsafe fn cvr_weapon_grip_ui_action(_: i32) {}

fn controller_profile_label(id: i32) -> &'static core::ffi::CStr {
    match id {
        1 => c"Oculus / Meta Touch",
        2 => c"Valve Index",
        3 => c"HTC Vive",
        4 => c"WMR Motion",
        5 => c"Pico",
        6 => c"Steam Frame",
        7 => c"OpenXR Simple",
        _ => c"Default / Simulator",
    }
}

/// In-headset VR Weapon Grip Adjustment panel: per-weapon 6-DOF gun-local alignment
/// (Gun Pitch/Yaw/Roll + 3D Grip Pivot Offset Side/Forward/Up mm), live hardware-independent barrel
/// angle readout + one-click Auto-Align Barrel, and symmetric Global Firearm Grip Trim.
fn draw_weapon_grip_section() {
    ui::separator();
    ui::text_unformatted(c"Weapon Grip Adjustment (Gun-local 6-DOF, per weapon & global)");

    let mut name_buf = [0 as core::ffi::c_char; 96];
    let mut w = [0.0f32; 6];
    let mut g = [0.0f32; 6];
    let mut err = [0.0f32; 3];
    let mut flags = [0i32; 4];
    // SAFETY: calls exported FFI snapshot function in cvr-ffi with valid stack buffers.
    unsafe {
        cvr_weapon_grip_ui_get(
            name_buf.as_mut_ptr(),
            name_buf.len(),
            w.as_mut_ptr(),
            g.as_mut_ptr(),
            err.as_mut_ptr(),
            flags.as_mut_ptr(),
        );
    }
    let has_weapon = flags[0] != 0;
    let has_both = (flags[1] & 2) != 0;
    let editing_left = (flags[1] & 4) != 0;
    let live_err_ok = flags[2] != 0;
    let ctrl_id = flags[3];

    ui::text(
        c"Controller profile: %s",
        &[Arg::S(controller_profile_label(ctrl_id).as_ptr())],
    );

    if has_weapon {
        ui::text(c"Held weapon: %s", &[Arg::S(name_buf.as_ptr())]);
        if has_both {
            ui::same_line();
            let switch_lbl = if editing_left { c"Right Hand##wg_hand" } else { c"Left Hand##wg_hand" };
            if ui::button(switch_lbl) {
                // SAFETY: switches dual-wield active hand in cvr-ffi.
                unsafe { cvr_weapon_grip_ui_action(5) };
            }
        }
        if live_err_ok {
            ui::text(
                c"Barrel vs bare hand: pitch %+.1f  yaw %+.1f  roll %+.1f deg",
                &[Arg::F(err[0] as f64), Arg::F(err[1] as f64), Arg::F(err[2] as f64)],
            );
        }
        let mut w_changed = false;
        w_changed |= ui::slider_float(c"Gun Pitch (up/down)##wg_p", &mut w[0], -60.0, 60.0, c"%.1f deg");
        w_changed |= ui::slider_float(c"Gun Yaw (left/right)##wg_y", &mut w[1], -60.0, 60.0, c"%.1f deg");
        w_changed |= ui::slider_float(c"Gun Roll (cant)##wg_r", &mut w[2], -60.0, 60.0, c"%.1f deg");
        w_changed |= ui::slider_float(c"Grip Side##wg_sx", &mut w[3], -80.0, 80.0, c"%.0f mm");
        w_changed |= ui::slider_float(c"Grip Forward##wg_fy", &mut w[4], -80.0, 80.0, c"%.0f mm");
        w_changed |= ui::slider_float(c"Grip Up##wg_uz", &mut w[5], -80.0, 80.0, c"%.0f mm");
        if w_changed {
            // SAFETY: updates mutex-guarded state in cvr-ffi.
            unsafe { cvr_weapon_grip_ui_set_weapon(w[0], w[1], w[2], w[3], w[4], w[5]) };
        }
        if live_err_ok && ui::button(c"Auto-Align Barrel##wg_auto") {
            // SAFETY: queues auto-align action in cvr-ffi.
            unsafe { cvr_weapon_grip_ui_action(1) };
        }
        if live_err_ok {
            ui::same_line();
        }
        if ui::button(c"Reset Weapon##wg_rst") {
            // SAFETY: resets current weapon grip in cvr-ffi.
            unsafe { cvr_weapon_grip_ui_action(2) };
        }
        ui::same_line();
        if ui::button(c"Save Grip##wg_save") {
            // SAFETY: flushes grip config to disk in cvr-ffi.
            unsafe { cvr_weapon_grip_ui_action(4) };
        }
    } else {
        ui::text_unformatted(c"Draw a weapon to tune its per-weapon 6-DOF grip alignment.");
    }

    ui::separator();
    ui::text_unformatted(c"Global Firearm Grip Trim (all firearms, L/R symmetric, leaves bare hands intact)");
    let mut g_changed = false;
    g_changed |= ui::slider_float(c"Global Gun Pitch##gg_p", &mut g[0], -45.0, 45.0, c"%.1f deg");
    g_changed |= ui::slider_float(c"Global Gun Yaw##gg_y", &mut g[1], -45.0, 45.0, c"%.1f deg");
    g_changed |= ui::slider_float(c"Global Gun Roll##gg_r", &mut g[2], -45.0, 45.0, c"%.1f deg");
    g_changed |= ui::slider_float(c"Global Grip Side##gg_sx", &mut g[3], -80.0, 80.0, c"%.0f mm");
    g_changed |= ui::slider_float(c"Global Grip Forward##gg_fy", &mut g[4], -80.0, 80.0, c"%.0f mm");
    g_changed |= ui::slider_float(c"Global Grip Up##gg_uz", &mut g[5], -80.0, 80.0, c"%.0f mm");
    if g_changed {
        // SAFETY: updates global firearm trim in cvr-ffi.
        unsafe { cvr_weapon_grip_ui_set_global(g[0], g[1], g[2], g[3], g[4], g[5]) };
    }
    if ui::button(c"Reset Global Trim##gg_rst") {
        // SAFETY: resets global firearm trim in cvr-ffi.
        unsafe { cvr_weapon_grip_ui_action(3) };
    }
}

// ---- the stereo panel ----------------------------------------------------------------------------------------------

/// What the stereo panel keeps of the overlay's own (the compact ADS telemetry panel's switch and place).
#[repr(C)]
pub struct StereoRuntime {
    show_compact_ads_telemetry: *mut bool,
    compact_ads_telemetry_x: *mut f32,
    compact_ads_telemetry_y: *mut f32,
}
// SAFETY: the table holds addresses of the overlay's statics.
unsafe impl Sync for StereoRuntime {}
static STEREO_RT: StereoRuntime = StereoRuntime {
    show_compact_ads_telemetry: &raw mut g_showCompactAdsTelemetry,
    compact_ads_telemetry_x: &raw mut g_compactAdsTelemetryX,
    compact_ads_telemetry_y: &raw mut g_compactAdsTelemetryY,
};

#[allow(non_upper_case_globals)]
extern "C" {
    static CyberpunkVR_StereoModuleLoaded: i32;
    static mut CyberpunkVR_StereoLog: i32;
    static mut CyberpunkVR_StereoSubmit: i32;
    static mut CyberpunkVR_StereoEyeMaxAgeMs: u32;
    static CyberpunkVR_DebugVrcamEyeAgeMs: u32;
    static CyberpunkVR_DebugStereoEyeSubmits: u64;
    static mut CyberpunkVR_StableCopy: i32;
    static mut CyberpunkVR_StableFromTonemap: i32;
    static CyberpunkVR_DebugStableCopies: u64;
    static CyberpunkVR_DebugStableSkips: u64;
    static CyberpunkVR_VrcamDlss: i32;
    static mut CyberpunkVR_ForceVrcamCam: u32;
    static CyberpunkVR_VrcamEnabled: u32;
    static mut CyberpunkVR_MirrorOutput: u32;
    static CyberpunkVR_DebugVrcamNodeHits: u64;
    static CyberpunkVR_DebugMirrorRtvHits: u64;
    static CyberpunkVR_MainIsRightEye: i32;
    static CyberpunkVR_DebugMainProjYY: f32;
    static CyberpunkVR_DebugMainCamFov: f32;
    static CyberpunkVR_MainAdsZoomFactor: f32;
    static CyberpunkVR_DebugVrcamWantFov: f32;
    static CyberpunkVR_DebugVrcamBaseFov: f32;
    static mut CyberpunkVR_ProfEnable: i32;
    static CyberpunkVR_ProfFrameMs: f64;
    static CyberpunkVR_ProfDispMainMs: f64;
    static CyberpunkVR_ProfDispVrcamMs: f64;
    static CyberpunkVR_ProfDispMainNodes: u32;
    static CyberpunkVR_ProfDispVrcamNodes: u32;
    static CyberpunkVR_DebugViewKeyMainNodes: u64;
    static CyberpunkVR_DebugViewKeyOtherNodes: u64;
    fn CyberpunkVR_SetVrcamEnabled(on: u32);
    fn CyberpunkVR_VrcamComponentName() -> *const core::ffi::c_char;
    fn CyberpunkVR_VrcamCameraName() -> *const core::ffi::c_char;
    fn CyberpunkVR_ProfDumpNodes();
    fn CyberpunkVR_ProfSnapshotNodes(
        rva: *mut u32,
        msv: *mut f64,
        msm: *mut f64,
        cv: *mut u32,
        cm: *mut u32,
        maxn: i32,
    ) -> i32;
    fn CyberpunkVR_ProfNodeName(rva: u32) -> *const core::ffi::c_char;
}
macro_rules! s {
    ($name:ident, $value:expr) => {{
        let value = $value;
        // SAFETY: as g!.
        #[allow(unused_unsafe)]
        unsafe {
            core::ptr::write_volatile(&raw mut $name, value)
        }
    }};
}
fn diagnostics() -> bool {
    g!(CyberpunkVR_RuntimeDiagnostics) != 0
}

/// DrawStereoControls: three questions reported separately, because each fails on its own -- is the second view
/// rendering, did a colour frame come from it, did it reach the headset; then the switches.
#[no_mangle]
pub extern "C" fn cvr_draw_stereo_controls() {
    if g!(CyberpunkVR_StereoModuleLoaded) == 0 {
        ui::text_colored([1.0, 0.55, 0.35, 1.0], c"Stereo module not installed.", &[]);
        ui::text_wrapped(
            c"The engine hooks did not load, so everything below is inert and the headset is on the plain mono path. Either CyberpunkVR_StereoModuleEnable is 0, or bin\\x64\\vrport_nostereo.txt exists. See the \"Stereo:\" line in cyberpunkvrport.log.",
            &[],
        );
        return;
    }
    let eye_age = g!(CyberpunkVR_DebugVrcamEyeAgeMs);
    let eye_ever_produced = eye_age != 0xFFFF_FFFF;
    let eye_fresh = eye_ever_produced && eye_age <= g!(CyberpunkVR_StereoEyeMaxAgeMs);
    let submit_on = g!(CyberpunkVR_StereoSubmit) != 0;
    // Which eye VRCAM lands in is CyberpunkVR_MainIsRightEye's to decide, so the wording is derived.
    let (vrcam_eye, main_eye) = if g!(CyberpunkVR_MainIsRightEye) != 0 {
        (c"LEFT", c"RIGHT")
    } else {
        (c"RIGHT", c"LEFT")
    };

    // Under engine stereo the engine renders both eyes: the VRCAM eye's freshness says nothing about the headset (it
    // read "no second eye" in gameplay with both eyes rendered).
    let engine = crate::engine_stereo::enabled();
    if engine {
        ui::text_colored([0.45, 0.9, 0.5, 1.0], c"Stereo active  (engine stereo: the engine renders both eyes)", &[]);
    } else if submit_on && eye_fresh {
        ui::text_colored(
            [0.45, 0.9, 0.5, 1.0],
            c"Stereo active  (%s = VRCAM, %s = MAIN)",
            &[Arg::S(vrcam_eye.as_ptr()), Arg::S(main_eye.as_ptr())],
        );
    } else if submit_on {
        ui::text_colored(
            [1.0, 0.8, 0.35, 1.0],
            c"No second eye right now -> both eyes get MAIN (mono)",
            &[],
        );
        ui::text_disabled(c"Expected in menus and while loading. If it stays here in gameplay: the VRCAM component is off, or vrcam.json names a camera the player entity does not carry.", &[]);
    } else {
        ui::text_disabled(c"Stereo submit off -> both eyes get MAIN (mono)", &[]);
    }
    if !engine && diagnostics() {
        if eye_ever_produced {
            ui::text_disabled(
                c"vrcam eye age %u ms  (stale over %u)   eye submits %llu",
                &[
                    Arg::U(eye_age as u64),
                    Arg::U(g!(CyberpunkVR_StereoEyeMaxAgeMs) as u64),
                    Arg::U(g!(CyberpunkVR_DebugStereoEyeSubmits)),
                ],
            );
        } else {
            ui::text_disabled(c"vrcam eye: never produced a frame", &[]);
        }
    }
    ui::separator();

    let mut submit = submit_on;
    let submit_label = cvr_crt::format(c"Send VRCAM to the %s EYE", &[Arg::S(vrcam_eye.as_ptr())]);
    if ui::checkbox(&submit_label, &mut submit) {
        s!(CyberpunkVR_StereoSubmit, submit as i32);
    }
    if ui::is_item_hovered() {
        ui::set_tooltip(
            c"Off = the old behaviour, MAIN duplicated into both eyes.\nOn = the %s eye gets the VRCAM view's own final colour --\nthe same image the desktop mirror shows -- re-encoded to the\nswapchain's sRGB format and scaled to the eye size.",
            &[Arg::S(vrcam_eye.as_ptr())],
        );
    }
    // No separate capture switch: the submit path drives the eye capture from the checkbox above.
    if diagnostics() {
        ui::text_disabled(
            c"snapshot copies %llu   skips %llu   vrcam RTV hits %llu",
            &[
                Arg::U(g!(CyberpunkVR_DebugStableCopies)),
                Arg::U(g!(CyberpunkVR_DebugStableSkips)),
                Arg::U(g!(CyberpunkVR_DebugMirrorRtvHits)),
            ],
        );
    }

    let mut max_age = g!(CyberpunkVR_StereoEyeMaxAgeMs) as i32;
    if ui::slider_int(c"Eye staleness limit (ms)", &mut max_age, 33, 1000) {
        s!(CyberpunkVR_StereoEyeMaxAgeMs, max_age as u32);
    }
    if ui::is_item_hovered() {
        ui::set_tooltip(
            c"How long the last VRCAM frame stays usable. Past this the %s\neye falls back to MAIN -- one eye frozen while the other moves\nis far worse to look at than mono.",
            &[Arg::S(vrcam_eye.as_ptr())],
        );
    }

    ui::separator();
    // Read-only on purpose: VRCAM's upscaler mirrors MAIN's, decided at graph build from MAIN's own flags.
    ui::text_disabled(
        c"VRCAM DLSS: %s  (follows MAIN's upscaler, no switch)",
        &[Arg::S(if g!(CyberpunkVR_VrcamDlss) != 0 {
            c"ON".as_ptr()
        } else {
            c"off".as_ptr()
        })],
    );
    ui::tooltip(c"On whenever MAIN is upscaling with DLSS: vrcam gets its own\nStreamline viewport and renders below its target.\nOff for DLAA / TAA / no upscaler. Change it in the game's\ngraphics settings, not here.");
    let mut force_cam = g!(CyberpunkVR_ForceVrcamCam) != 0;
    if ui::checkbox(
        c"Match VRCAM projection to MAIN  (fov / zoom / near / far)",
        &mut force_cam,
    ) {
        s!(CyberpunkVR_ForceVrcamCam, force_cam as u32);
    }

    ui::separator();
    // The RTT component's isEnabled through the game's RTTI: off stops the engine rendering the second view at all.
    let mut vrcam_on = g!(CyberpunkVR_VrcamEnabled) != 0;
    if ui::checkbox(
        c"VRCAM component  (RTTI Toggle: force ON/OFF)",
        &mut vrcam_on,
    ) {
        // SAFETY: the C++ half's switch.
        unsafe { CyberpunkVR_SetVrcamEnabled(vrcam_on as u32) };
    }
    // SAFETY: names kept for the process.
    let (component, camera) = unsafe {
        (
            CyberpunkVR_VrcamComponentName(),
            CyberpunkVR_VrcamCameraName(),
        )
    };
    ui::text_disabled(
        c"component %s   camera %s",
        &[Arg::S(component), Arg::S(camera)],
    );
    if diagnostics() {
        ui::text_disabled(
            c"view nodes: main %llu   other %llu   vrcam %llu",
            &[
                Arg::U(g!(CyberpunkVR_DebugViewKeyMainNodes)),
                Arg::U(g!(CyberpunkVR_DebugViewKeyOtherNodes)),
                Arg::U(g!(CyberpunkVR_DebugVrcamNodeHits)),
            ],
        );
    }

    // A second swapchain and window mirroring the VRCAM eye (for OBS / desktop preview); a copy per frame.
    let mut mirror_on = g!(CyberpunkVR_MirrorOutput) != 0;
    if ui::checkbox(
        c"VRCAM Mirror  (separate window, for capture)",
        &mut mirror_on,
    ) {
        s!(CyberpunkVR_MirrorOutput, mirror_on as u32);
    }

    // Weapon ADS is not a toggle: the vrcam eye always follows MAIN's vertical fov, narrowed by the aim zoom.
    ui::text_disabled(
        c"vrcam fov %.2f  (asset %.2f)   main yy %.5f  fov %.2f   ADS x%.3f",
        &[
            Arg::F(g!(CyberpunkVR_DebugVrcamWantFov) as f64),
            Arg::F(g!(CyberpunkVR_DebugVrcamBaseFov) as f64),
            Arg::F(g!(CyberpunkVR_DebugMainProjYY) as f64),
            Arg::F(g!(CyberpunkVR_DebugMainCamFov) as f64),
            Arg::F(g!(CyberpunkVR_MainAdsZoomFactor) as f64),
        ],
    );

    if ui::collapsing_header(c"Diagnostics", 0) {
        // SAFETY: attached at the C++ half's static initialisation; the overlay's own globals.
        let r = &STEREO_RT;
        // SAFETY: as above.
        unsafe {
            ui::checkbox(
                c"Compact ADS camera telemetry (in-headset)",
                &mut *r.show_compact_ads_telemetry,
            );
        }
        ui::tooltip(c"A small panel that stays up after F10 is closed, reporting what the ENGINE did to the camera when the sights came up:\ndelta and peak in centimetres, right/forward/up in the heading's own basis, against a baseline captured while hip firing.\nStereo submission is unaffected.");
        // SAFETY: as above.
        if unsafe { *r.show_compact_ads_telemetry } {
            ui::indent();
            // SAFETY: as above.
            unsafe {
                ui::slider_float(
                    c"Telemetry X",
                    &mut *r.compact_ads_telemetry_x,
                    0.10,
                    0.90,
                    c"%.2f",
                );
                ui::slider_float(
                    c"Telemetry Y",
                    &mut *r.compact_ads_telemetry_y,
                    0.10,
                    0.90,
                    c"%.2f",
                );
            }
            ui::text_disabled(c"Normalised position in the eye image", &[]);
            ui::unindent();
        }
        ui::separator();

        let mut slog = g!(CyberpunkVR_StereoLog) != 0;
        if ui::checkbox(c"Stereo logging -> cyberpunkvrport.log", &mut slog) {
            s!(CyberpunkVR_StereoLog, slog as i32);
        }
        let mut stable = g!(CyberpunkVR_StableCopy) != 0;
        if ui::checkbox(c"Committed snapshot of the VRCAM final", &mut stable) {
            s!(CyberpunkVR_StableCopy, stable as i32);
        }
        ui::tooltip(c"Off = read the engine's transient directly. That target is a\nframe-graph allocation which a later pass aliases, which is what\nmade the image alternate bright/dark. Leave on.");
        let mut from_tonemap = g!(CyberpunkVR_StableFromTonemap) != 0;
        if ui::checkbox(
            c"Snapshot at the tonemap node instead of RenderFinal2D",
            &mut from_tonemap,
        ) {
            s!(CyberpunkVR_StableFromTonemap, from_tonemap as i32);
        }

        let mut prof = g!(CyberpunkVR_ProfEnable) != 0;
        if ui::checkbox(c"Node CPU profiler  (per-node self+incl ms)", &mut prof) {
            s!(CyberpunkVR_ProfEnable, prof as i32);
        }
        ui::text_disabled(
            c"frame %.2f ms   dispatch: main %.2f (%u)  vrcam %.2f (%u)",
            &[
                Arg::F(g!(CyberpunkVR_ProfFrameMs)),
                Arg::F(g!(CyberpunkVR_ProfDispMainMs)),
                Arg::U(g!(CyberpunkVR_ProfDispMainNodes) as u64),
                Arg::F(g!(CyberpunkVR_ProfDispVrcamMs)),
                Arg::U(g!(CyberpunkVR_ProfDispVrcamNodes) as u64),
            ],
        );
        if ui::button(c"Dump node audit -> log  (resets window)") {
            // SAFETY: the C++ half's dump.
            unsafe { CyberpunkVR_ProfDumpNodes() };
        }
        if prof {
            // Top 15 by SELF time: inclusive double-counts, SceneDrv contains every scene pass it dispatches.
            let (mut rva, mut msv, mut msm, mut cv, mut cm) =
                ([0u32; 15], [0f64; 15], [0f64; 15], [0u32; 15], [0u32; 15]);
            // SAFETY: arrays of 15.
            let n = unsafe {
                CyberpunkVR_ProfSnapshotNodes(
                    rva.as_mut_ptr(),
                    msv.as_mut_ptr(),
                    msm.as_mut_ptr(),
                    cv.as_mut_ptr(),
                    cm.as_mut_ptr(),
                    15,
                )
            };
            ui::text_disabled(c"top %d by self ms/frame   (main | vrcam)", &[Arg::I(n)]);
            for i in 0..n.clamp(0, 15) as usize {
                // SAFETY: a name kept for the process, or null.
                let nm = unsafe { CyberpunkVR_ProfNodeName(rva[i]) };
                // SAFETY: as above.
                let named = !nm.is_null() && unsafe { *nm } != 0;
                ui::text(
                    c"%-30s %6.3f | %6.3f",
                    &[
                        Arg::S(if named { nm } else { c"?".as_ptr() }),
                        Arg::F(msm[i]),
                        Arg::F(msv[i]),
                    ],
                );
            }
        }
    }
}

// ---- the driving panel ---------------------------------------------------------------------------------------------

/// What the driving panel reads of the C++ half (the live state under diagnostics, the seat).
#[repr(C)]
pub struct DrivingRuntime {
    /// OpenXRManager::GetSharedSlot.
    shared_slot: extern "C" fn(i32) -> f32,
    is_driving: *const core::sync::atomic::AtomicBool,
    vehicle_state: *const core::sync::atomic::AtomicI32,
}
// SAFETY: the table holds a plain function and addresses of statics.
unsafe impl Sync for DrivingRuntime {}
static DRIVING_RT: DrivingRuntime = DrivingRuntime {
    shared_slot: xr::shared_slot,
    is_driving: &raw const g_isDriving,
    vehicle_state: &raw const g_vehicleState,
};

#[allow(non_upper_case_globals)]
extern "C" {
    static g_wheelBlendRight: core::sync::atomic::AtomicU32;
    static g_wheelBlendLeft: core::sync::atomic::AtomicU32;
    static g_wheelSteer: core::sync::atomic::AtomicU32;
    static g_wheelSteerDeg: core::sync::atomic::AtomicU32;
    static g_wheelHornMask: core::sync::atomic::AtomicI32;
    static g_isInVehicle: bool;
}
/// vrshared::kWheelArmedMask and its bits.
const WHEEL_ARMED_MASK_SLOT: i32 = 163;
const WHEEL_ARMED_RIGHT_BIT: i32 = 1;
const WHEEL_ARMED_LEFT_BIT: i32 = 2;
/// RED4ext::game::PSMVehicle::Combat: a passenger's window combat (cvr::anim::IsPassengerWindowCombat).
const PSM_VEHICLE_COMBAT: i32 = 2;

/// CheckboxInt.
fn checkbox_int(label: &core::ffi::CStr, value: &mut i32) -> bool {
    let mut checked = *value != 0;
    let changed = ui::checkbox(label, &mut checked);
    if changed {
        *value = checked as i32;
    }
    changed
}
fn atomic_f32(a: &core::sync::atomic::AtomicU32) -> f32 {
    f32::from_bits(a.load(core::sync::atomic::Ordering::Relaxed))
}

/// DrawDrivingControls: the hands on the wheel, the horn on its hub, the gun in the driver's seat, the seated camera
/// offset.
///
/// # Safety
/// `state` is the panel's LiveControlsUiState.
#[no_mangle]
pub unsafe extern "C" fn cvr_draw_driving_controls(state: *mut LiveControlsUiState) -> bool {
    // SAFETY: the caller's snapshot.
    let Some(st) = (unsafe { state.as_mut() }) else {
        return false;
    };
    let mut changed = false;
    ui::separator();
    ui::text_unformatted(c"Driving -- hands on the wheel");
    changed |= checkbox_int(c"Grab the wheel with the grips", &mut st.xrWheelGrab);
    ui::tooltip(c"While DRIVING, bring a hand to where the driving animation holds the\nwheel (or the handlebars) and squeeze that grip: the arm is handed back\nto the game's own animation -- hand on the wheel, fingers wrapped around\nit -- instead of following the controller. Release the grip and it goes\nback to your hand.\n\nEach hand is independent: hold the wheel with one and keep the other on\na gun. While a hand is at the wheel that grip does nothing else (no\nholster equip, no magazine grab).");
    changed |= checkbox_int(c"Hold a car's wheel anywhere on the rim", &mut st.xrWheelAnywhere);
    ui::tooltip(c"Your hand stays where you took hold and slides round the rim with your own hand, so\nyou can steer one-handed from the top and change grip in a hard turn.\nOff: a grab puts the hand where the driving animation holds it. Bikes always do.");
    {
        let mut r = if st.xrWheelRadius > 0.0 {
            st.xrWheelRadius
        } else {
            0.13
        };
        if ui::slider_float(c"Grab radius (m)", &mut r, 0.05, 0.60, c"%.2f") {
            st.xrWheelRadius = r;
            changed = true;
        }
        ui::tooltip(c"How close your hand has to be to the animated hand before the\ngrip counts as grabbing the wheel. Bigger = easier to catch a\nwheel you cannot see; too big and every grip in a car grabs.");
        use cvr_settings::wheel_range::{bike_bar_lock_degrees, bike_body_lean_share, BIKE_BAR_LOCK_MAX, BIKE_BAR_LOCK_MIN};
        let mut m = bike_bar_lock_degrees(st.xrBikeBarLockDeg);
        if ui::slider_float(c"Bike full lock at (deg)", &mut m, BIKE_BAR_LOCK_MIN, BIKE_BAR_LOCK_MAX, c"%.0f") {
            st.xrBikeBarLockDeg = m;
            changed = true;
        }
        ui::tooltip(c"Motorcycle handlebars: push one hand forward and pull the other back.\nThis is how far the bars turn, seen from above, to reach full lock. Lower = more sensitive.\nTwo hands use the line between them; one hand turns about a point half the bars' width to its side.\nAdding or releasing a hand keeps the current turn.");
        let mut lean = bike_body_lean_share(st.xrBikeBodyLean);
        if ui::slider_float(c"Bike body lean", &mut lean, 0.0, 1.0, c"%.2f") {
            st.xrBikeBodyLean = lean;
            changed = true;
        }
        ui::tooltip(c"Lean your body sideways to steer a motorcycle, added to your arms while holding the bars.\nThe value is the share of full lock from a 15 cm lean; 0 turns it off.\nCentre is where your body was when you grabbed the bars.");
        let mut d = if st.xrWheelSteerDeadDeg >= 0.0 {
            st.xrWheelSteerDeadDeg
        } else {
            0.0
        };
        if ui::slider_float(c"Steering deadzone (deg)", &mut d, 0.0, 20.0, c"%.1f") {
            st.xrWheelSteerDeadDeg = d;
            changed = true;
        }
        ui::tooltip(c"Tilt around centre that steers nothing at all.\nRaise it if the car drifts while you hold the wheel straight;\nevery degree here is a degree of dead wheel off centre.\nThe full range still ends at 'Full lock at', so widening the\ndeadzone does not make the steering jump.");

        changed |= checkbox_int(c"Steering prediction", &mut st.xrWheelPrediction);
        ui::tooltip(c"Gently anticipate a continuing turn from recent hand movement.\nLimited to 8 ms and 0.5 degrees; neutral stays unchanged.\nPrediction stops on a pause, reversal or grip change.\nOff by default. It cannot anticipate the start of a turn.");
        if st.xrWheelPrediction != 0 {
            changed |= ui::slider_float(
                c"Prediction horizon (ms)",
                &mut st.xrWheelPredictionMs,
                0.0,
                8.0,
                c"%.1f",
            );
        }
        changed |= checkbox_int(c"Horn -- press or hit wheel hub", &mut st.xrWheelHorn);
        ui::tooltip(c"While DRIVING, push your hand into the MIDDLE of the wheel or slap/hit\nthe horn pad to honk. Simply holding a hand near the wheel does not honk;\na hand that is GRABBING the wheel never honks.");
        let mut hr = if st.xrWheelHornRadius > 0.0 {
            st.xrWheelHornRadius
        } else {
            0.12
        };
        if ui::slider_float(c"Horn hub radius (m)", &mut hr, 0.04, 0.30, c"%.2f") {
            st.xrWheelHornRadius = hr;
            changed = true;
        }
        ui::tooltip(c"How near the wheel centre the hand counts as on the hub.\nBigger = easier to find the horn without seeing it; too big\nand it reaches the rim, so every grab honks.");

        ui::spacing();
        changed |= checkbox_int(
            c"Trigger fires the gun while driving",
            &mut st.xrVehicleGunTrigger,
        );
        // main's fc750f1ed: the latched throttle and its trim slider gone, the left stick drives while the gun is out
        ui::tooltip(c"Draw a weapon in the driver seat and the RIGHT TRIGGER stops being the\nthrottle and becomes the gun: drive with the left hand on the wheel and\nshoot with the right.\n\nThe LEFT STICK drives meanwhile: forward = throttle, back = brake and\nreverse, sideways = steering. With a hand on the wheel the wheel steers\nand the stick only goes forward and back. Holster the weapon and the\ntrigger is the throttle again.\n\nWhile the weapon is out the left stick's forward/back is the throttle:\nno lean / rock until you holster.");

        // LIVE STATE: the armed mask raised by proximity, the blends by the grab itself, the angle the stick is driven
        // from -- so "it did not grab" and "it steers the wrong way" are answerable without a log.
        if diagnostics() {
            // SAFETY: attached at the C++ half's static initialisation; its atomics and the Rust half's under C names.
            unsafe {
                let r = &DRIVING_RT;
                let mask = (r.shared_slot)(WHEEL_ARMED_MASK_SLOT) as i32;
                let horn = g_wheelHornMask.load(core::sync::atomic::Ordering::Relaxed);
                ui::text(
                    c"driving %d   at wheel  L %d R %d   hold  L %.2f R %.2f",
                    &[
                        Arg::I((*r.is_driving).load(core::sync::atomic::Ordering::Relaxed) as i32),
                        Arg::I((mask & WHEEL_ARMED_LEFT_BIT != 0) as i32),
                        Arg::I((mask & WHEEL_ARMED_RIGHT_BIT != 0) as i32),
                        Arg::F(atomic_f32(&g_wheelBlendLeft) as f64),
                        Arg::F(atomic_f32(&g_wheelBlendRight) as f64),
                    ],
                );
                ui::text(
                    c"steer  %+.1f deg  ->  stick %+.2f     horn  L %d R %d",
                    &[
                        Arg::F(atomic_f32(&g_wheelSteerDeg) as f64),
                        Arg::F(atomic_f32(&g_wheelSteer) as f64),
                        Arg::I((horn & WHEEL_ARMED_LEFT_BIT != 0) as i32),
                        Arg::I((horn & WHEEL_ARMED_RIGHT_BIT != 0) as i32),
                    ],
                );
            }
        }
    }

    ui::separator();
    ui::text_unformatted(c"SEATED CAMERA OFFSET");
    ui::tooltip(c"Head offsets in GENERAL are a standing calibration. Seated, the game's own\nvehicle camera is already where it should be -- which is why the port drops\nits two automatic bakes in a vehicle -- so a standing offset carries the view\noff the seat instead of correcting it.\n\nThese three are added to the Head sliders while you are in a vehicle and\nignored the moment you step out, so the car and the street can be tuned\nseparately. Zero = the car keeps exactly the offset it has today.");
    // SAFETY: attached at the C++ half's static initialisation; its atomic and its C-linkage bool.
    let (in_vehicle, vehicle_state) = unsafe {
        let r = &DRIVING_RT;
        (
            core::ptr::read_volatile(&raw const g_isInVehicle),
            (*r.vehicle_state).load(core::sync::atomic::Ordering::Relaxed),
        )
    };
    let passenger_combat = in_vehicle && vehicle_state == PSM_VEHICLE_COMBAT;
    ui::begin_disabled(passenger_combat);
    changed |= ui::slider_float(
        c"Car Head X right",
        &mut st.xrVehHeadOffsetX,
        -0.50,
        0.50,
        c"%.3f m",
    );
    changed |= ui::slider_float(
        c"Car Head Y forward",
        &mut st.xrVehHeadOffsetY,
        -0.50,
        0.50,
        c"%.3f m",
    );
    changed |= ui::slider_float(
        c"Car Head Z up",
        &mut st.xrVehHeadOffsetZ,
        -0.50,
        0.50,
        c"%.3f m",
    );
    ui::end_disabled();
    // SAFETY: cvr-rig's flag under its C name.
    let on_bike = in_vehicle && unsafe { cvr_anim_wheel_mounted_bike() };
    // Live, so a slider that is doing nothing says so instead of being blamed.
    ui::text_disabled(
        if passenger_combat {
            c"   (window combat: use GENERAL > Head offsets)"
        } else if on_bike {
            c"   (on a motorcycle: these are ignored)"
        } else if in_vehicle {
            c"   (in a vehicle: these are live)"
        } else {
            c"   (on foot: these are ignored)"
        },
        &[],
    );
    // A motorcycle's own three, used instead of the car's while one is ridden (main's 0.2.4).
    changed |= ui::slider_float(c"Bike Head X right", &mut st.xrBikeHeadOffsetX, -0.50, 0.50, c"%.3f m");
    ui::tooltip(c"A motorcycle's own seated offset, used instead of the Car Head sliders\nwhile you ride one and ignored everywhere else. Zero = no offset.");
    changed |= ui::slider_float(c"Bike Head Y forward", &mut st.xrBikeHeadOffsetY, -0.50, 0.50, c"%.3f m");
    changed |= ui::slider_float(c"Bike Head Z up", &mut st.xrBikeHeadOffsetZ, -0.50, 0.50, c"%.3f m");
    ui::text_disabled(
        if on_bike {
            c"   (on a motorcycle: these are live)"
        } else {
            c"   (not on a motorcycle: these are ignored)"
        },
        &[],
    );
    changed
}

// ---- the FOV control and the FPS overlay panel ------------------------------------------------------------------

/// cvr::framegen::Settings (include/Framegen/Framegen.hpp), as MSVC lays it out inside the snapshot.
#[repr(C)]
pub struct FramegenSettings {
    pub enabled: bool,
    pub overlay: bool,
    pub auto_pace: bool,
    /// The switches (cvr_gpu::framegen_core::FSR3_NO_OPTICAL_FLOW, FSR3_HIDE, CADENCE_LOCK).
    pub flags: u8,
    pub backend: i32,
    pub quality: i32,
    pub flow_scale: i32,
    pub overlay_corner: i32,
    pub overlay_layout: i32,
    pub overlay_follow: i32,
    pub history_seconds: i32,
    pub overlay_cone: f32,
    pub overlay_scale: f32,
    pub overlay_distance: f32,
    pub overlay_x: f32,
    pub overlay_y: f32,
}
const _: () = {
    assert!(core::mem::size_of::<FramegenSettings>() == 52);
    assert!(core::mem::offset_of!(FramegenSettings, backend) == 4);
    assert!(core::mem::offset_of!(FramegenSettings, overlay_corner) == 16);
    assert!(core::mem::offset_of!(FramegenSettings, history_seconds) == 28);
    assert!(core::mem::offset_of!(FramegenSettings, overlay_y) == 48);
};
fn framegen_settings(st: &mut LiveControlsUiState) -> &mut FramegenSettings {
    // SAFETY: the snapshot's framegen member is a cvr::framegen::Settings of this layout (52 bytes, 4-aligned).
    unsafe { &mut *(st.framegen.as_mut_ptr() as *mut FramegenSettings) }
}

/// cvr::framegen::GetStatistics, the fields the panel shows, flattened by the C++ half.
#[repr(C)]
pub struct FpsStats {
    real_fps: f64,
    generated_fps: f64,
    output_fps: f64,
    average_fps: f64,
    minimum_fps: f64,
    maximum_fps: f64,
    low1_fps: f64,
    low01_fps: f64,
    budget_ms: f64,
    cpu_ms: f64,
    cpu_peak_ms: f64,
    gpu_ms: f64,
    gpu_peak_ms: f64,
    generation_ms: f64,
    cpu_usage: f64,
    core_maximum: f64,
    gpu_usage: f64,
    gpu_temperature: f64,
    vram_bytes: u64,
    skipped: u64,
    ram_used: u64,
    ram_total: u64,
    app_working_set: u64,
    gpu_memory_used: u64,
    gpu_memory_total: u64,
    gpu_process_used: u64,
    gpu_process_budget: u64,
    cpu_graph: *const f32,
    gpu_graph: *const f32,
    graph_count: i32,
    gpu_valid: bool,
    inputs_ready: bool,
    gpu_memory_valid: bool,
    gpu_process_memory_valid: bool,
    cpu_name: *const core::ffi::c_char,
    gpu_name: *const core::ffi::c_char,
}

/// What these panels ask of the C++ half.
#[repr(C)]
pub struct FpsRuntime {
    is_runtime_psvr2: extern "C" fn() -> bool,
    reset_statistics: extern "C" fn(),
    /// The statistics into `out`; the graphs and names stay valid until the next call (render thread).
    statistics: extern "C" fn(*mut FpsStats),
}
/// The FPS panel's table, built here (formerly src/Overlay/OverlayPanels.cpp's).
mod fps_table {
    use super::{FpsRuntime, FpsStats};
    use cvr_gpu::framegen_core::{cvr_framegen_reset_statistics, cvr_framegen_statistics, Statistics, GRAPH_POINTS};
    unsafe extern "C" {
        /// OpenXRManager::IsRuntimePsvr2 (src/Overlay/OverlayPanels.cpp).
        safe fn cvr_cpp_xr_runtime_psvr2() -> bool;
    }
    /// The last statistics (render thread): the graphs and names the panel reads stay valid until the next call.
    static mut STATS: Statistics = unsafe { core::mem::zeroed() };
    extern "C" fn statistics(o: *mut FpsStats) {
        // SAFETY: the render thread's statistics and the caller's output.
        unsafe {
            let s = &mut *(&raw mut STATS);
            cvr_framegen_statistics(s);
            let hw = &s.hardware;
            *o = FpsStats {
                real_fps: s.real_fps, generated_fps: s.generated_fps, output_fps: s.output_fps,
                average_fps: s.average_fps, minimum_fps: s.minimum_fps, maximum_fps: s.maximum_fps,
                low1_fps: s.low1_fps, low01_fps: s.low01_fps, budget_ms: s.budget_ms, cpu_ms: s.cpu_ms,
                cpu_peak_ms: s.cpu_peak_ms, gpu_ms: s.gpu_ms, gpu_peak_ms: s.gpu_peak_ms,
                generation_ms: s.generation_ms, cpu_usage: hw.cpu_usage, core_maximum: hw.core_maximum,
                gpu_usage: hw.gpu_usage, gpu_temperature: hw.gpu_temperature, vram_bytes: s.vram_bytes,
                skipped: s.skipped, ram_used: hw.ram_used, ram_total: hw.ram_total,
                app_working_set: hw.app_working_set, gpu_memory_used: hw.gpu_memory_used,
                gpu_memory_total: hw.gpu_memory_total, gpu_process_used: hw.gpu_process_used,
                gpu_process_budget: hw.gpu_process_budget, cpu_graph: s.cpu_graph.as_ptr(),
                gpu_graph: s.gpu_graph.as_ptr(), graph_count: GRAPH_POINTS as i32, gpu_valid: s.gpu_valid,
                inputs_ready: s.inputs_ready, gpu_memory_valid: hw.gpu_memory_valid,
                gpu_process_memory_valid: hw.gpu_process_memory_valid, cpu_name: hw.cpu_name.as_ptr().cast(),
                gpu_name: hw.gpu_name.as_ptr().cast(),
            };
        }
    }
    pub(super) static RT: FpsRuntime = FpsRuntime {
        is_runtime_psvr2: cvr_cpp_xr_runtime_psvr2,
        reset_statistics: cvr_framegen_reset_statistics,
        statistics,
    };
}
static FPS_RUNTIME: AtomicPtr<FpsRuntime> = AtomicPtr::new((&raw const fps_table::RT).cast_mut());
#[no_mangle]
pub extern "C" fn cvr_overlay_fps_attach(runtime: *const FpsRuntime) {
    FPS_RUNTIME.store(runtime as *mut FpsRuntime, Release);
}
fn fps_rt() -> &'static FpsRuntime {
    // SAFETY: attached at the C++ half's static initialisation.
    unsafe { &*FPS_RUNTIME.load(Acquire) }
}

extern "C" {
    fn GetGameRenderFovDeg() -> f32;
    fn GetGameRenderVerticalFovDeg() -> f32;
}

/// DrawFovControl: the override, its presets and the render / projection fov, and what the camera renders now.
///
/// # Safety
/// `state` is the panel's LiveControlsUiState.
#[no_mangle]
pub unsafe extern "C" fn cvr_draw_fov_control(state: *mut LiveControlsUiState) -> bool {
    // SAFETY: the caller's snapshot.
    let Some(st) = (unsafe { state.as_mut() }) else {
        return false;
    };
    let mut changed = false;
    let psvr2 = (fps_rt().is_runtime_psvr2)();
    let default_fov = if psvr2 { 104.5 } else { 112.0 };
    let mut override_enabled = st.xrForceFov > 0.0;
    if ui::checkbox(c"Enable FOV override", &mut override_enabled) {
        st.xrForceFov = if override_enabled { default_fov } else { 0.0 };
        changed = true;
    }
    if !override_enabled {
        ui::begin_disabled(true);
    }
    let mut preset = 0;
    if (st.xrForceFov - 104.5).abs() < 0.01 {
        preset = 1;
    } else if (st.xrForceFov - 94.0).abs() < 0.01 {
        preset = 2;
    } else if (st.xrForceFov - 104.0).abs() < 0.01 {
        preset = 3;
    }
    if ui::combo_z(
        c"FOV preset",
        &mut preset,
        b"Custom\0PSVR2 - 104.5 deg\0Quest 3 legacy - 94 deg (test)\0Pico 4 - 104 deg\0\0",
    ) && preset > 0
    {
        st.xrForceFov = [0.0, 104.5, 94.0, 104.0][preset as usize];
        changed = true;
    }
    let mut fov = if override_enabled {
        st.xrForceFov
    } else {
        default_fov
    };
    if ui::slider_float(
        c"Horizontal render / projection FOV",
        &mut fov,
        80.0,
        140.0,
        c"%.1f deg",
    ) {
        st.xrForceFov = fov;
        changed = true;
    }
    if !override_enabled {
        ui::end_disabled();
    }
    ui::text_wrapped(c"Override changes BOTH the game VR camera and OpenXR projection. Off uses automatic panel-edge coverage, which can be wider than the per-eye FOV span.", &[]);
    if psvr2 {
        ui::text_wrapped(c"PSVR2: 104.5 deg restores the previous override. Automatic coverage measured 123 deg on this setup.", &[]);
    }
    ui::text_wrapped(c"Narrower coverage can improve central detail at the same resolution, but may reveal black borders. Quest 3 legacy is an optional comparison, not a universal correction; keep the matching headset resolution preset.", &[]);
    // SAFETY: Rust's own functions under their C names.
    let (actual, vertical) = unsafe { (GetGameRenderFovDeg(), GetGameRenderVerticalFovDeg()) };
    if actual > 1.0 && vertical > 1.0 {
        ui::text(
            c"Camera render FOV: %.1f H / %.1f V deg",
            &[Arg::F(actual as f64), Arg::F(vertical as f64)],
        );
    }
    changed
}

/// DrawFpsOverlayControls: the FPS overlay's switch, layout, place and free look, the statistics' window, and the
/// statistics themselves while it is on.
///
/// # Safety
/// `state` is the panel's LiveControlsUiState.
#[no_mangle]
pub unsafe extern "C" fn cvr_draw_fps_overlay_controls(state: *mut LiveControlsUiState) -> bool {
    // SAFETY: the caller's snapshot.
    let Some(st) = (unsafe { state.as_mut() }) else {
        return false;
    };
    let fg = framegen_settings(st);
    let mut changed = false;
    changed |= ui::checkbox(c"FPS overlay", &mut fg.overlay);
    changed |= ui::combo_z(
        c"Overlay layout",
        &mut fg.overlay_layout,
        b"Detailed\0Compact\0Minimal\0\0",
    );
    changed |= ui::combo_z(
        c"Overlay position",
        &mut fg.overlay_corner,
        b"Top left\0Top right\0Bottom left\0Bottom right\0Top center\0Bottom center\0Left center\0Right center\0Center\0\0",
    );
    changed |= ui::slider_float(c"Overlay size", &mut fg.overlay_scale, 0.5, 2.0, c"%.2fx");
    changed |= ui::slider_float(
        c"Overlay distance",
        &mut fg.overlay_distance,
        0.5,
        5.0,
        c"%.2f m",
    );
    changed |= ui::slider_float(
        c"Overlay horizontal offset",
        &mut fg.overlay_x,
        -60.0,
        60.0,
        c"%.1f deg",
    );
    changed |= ui::slider_float(
        c"Overlay vertical offset",
        &mut fg.overlay_y,
        -45.0,
        45.0,
        c"%.1f deg",
    );
    changed |= checkbox_int(c"Overlay free look", &mut fg.overlay_follow);
    ui::begin_disabled(fg.overlay_follow == 0);
    changed |= ui::slider_float(
        c"Overlay free-look cone",
        &mut fg.overlay_cone,
        5.0,
        90.0,
        c"%.1f deg",
    );
    ui::tooltip(c"Hold the panel heading inside this yaw range; catch up beyond it.");
    ui::end_disabled();
    let mut history = match fg.history_seconds {
        10 => 0,
        60 => 2,
        120 => 3,
        _ => 1,
    };
    if ui::combo_z(
        c"History window",
        &mut history,
        b"10 seconds\0 30 seconds\0 60 seconds\0 120 seconds\0\0",
    ) {
        fg.history_seconds = [10, 30, 60, 120][history as usize];
        changed = true;
    }
    if !fg.overlay {
        ui::text_disabled(c"FPS overlay and statistics are off.", &[]);
        return changed;
    }
    let rt = fps_rt();
    if ui::button(c"Reset statistics") {
        (rt.reset_statistics)();
    }
    // SAFETY: plain numbers and pointers, all written by the C++ half.
    let mut s: FpsStats = unsafe { core::mem::zeroed() };
    (rt.statistics)(&mut s);
    ui::text(
        c"Real %.1f FPS   Framegen %.1f FPS   Output %.1f FPS",
        &[
            Arg::F(s.real_fps),
            Arg::F(s.generated_fps),
            Arg::F(s.output_fps),
        ],
    );
    ui::text(
        c"Average %.1f FPS   Min %.1f   Max %.1f",
        &[
            Arg::F(s.average_fps),
            Arg::F(s.minimum_fps),
            Arg::F(s.maximum_fps),
        ],
    );
    if s.low1_fps > 0.0 {
        ui::text(c"1%% low %.1f FPS", &[Arg::F(s.low1_fps)]);
    } else {
        ui::text_disabled(c"1%% low: collecting 100 real frame intervals", &[]);
    }
    if s.low01_fps > 0.0 {
        ui::text(c"0.1%% low %.1f FPS", &[Arg::F(s.low01_fps)]);
    } else {
        ui::text_disabled(c"0.1%% low: collecting 1000 real frame intervals", &[]);
    }
    let graph_max = 33.34f64.max(s.budget_ms * 2.0) as f32;
    ui::plot_lines(
        c"CPU history (ms)",
        s.cpu_graph,
        s.graph_count,
        0.0,
        graph_max,
        0.0,
        55.0,
    );
    ui::plot_lines(
        c"GPU history (ms)",
        s.gpu_graph,
        s.graph_count,
        0.0,
        graph_max,
        0.0,
        55.0,
    );
    ui::text(
        c"CPU frame %.2f ms   Peak %.2f ms",
        &[Arg::F(s.cpu_ms), Arg::F(s.cpu_peak_ms)],
    );
    if s.gpu_valid {
        ui::text(
            c"GPU frame %.2f ms   Peak %.2f ms",
            &[Arg::F(s.gpu_ms), Arg::F(s.gpu_peak_ms)],
        );
    } else {
        ui::text_disabled(c"GPU frame timing: waiting for completed queries", &[]);
    }
    ui::text(
        c"Generation %.2f ms   Tracked VRAM %.1f MiB",
        &[
            Arg::F(s.generation_ms),
            Arg::F(s.vram_bytes as f64 / (1024.0 * 1024.0)),
        ],
    );
    let gib = 1024.0f64 * 1024.0 * 1024.0;
    // SAFETY: NUL-terminated names the C++ half keeps until the next call.
    let named = |p: *const core::ffi::c_char| {
        if !p.is_null() && unsafe { *p } != 0 {
            p
        } else {
            c"--".as_ptr()
        }
    };
    ui::text(c"CPU: %s", &[Arg::S(named(s.cpu_name))]);
    ui::text(c"GPU: %s", &[Arg::S(named(s.gpu_name))]);
    if s.cpu_usage >= 0.0 {
        ui::text(
            c"CPU load %.1f%%   Busiest logical core %.1f%%",
            &[Arg::F(s.cpu_usage), Arg::F(s.core_maximum)],
        );
    }
    if s.gpu_usage >= 0.0 {
        ui::text(
            c"GPU load %.1f%%   Temperature %.0f C",
            &[Arg::F(s.gpu_usage), Arg::F(s.gpu_temperature)],
        );
    }
    if s.gpu_memory_valid {
        ui::text(
            c"GPU memory %.2f / %.2f GiB",
            &[
                Arg::F(s.gpu_memory_used as f64 / gib),
                Arg::F(s.gpu_memory_total as f64 / gib),
            ],
        );
    }
    if s.gpu_process_memory_valid {
        ui::text(
            c"Game GPU memory %.2f GiB   Budget %.2f GiB",
            &[
                Arg::F(s.gpu_process_used as f64 / gib),
                Arg::F(s.gpu_process_budget as f64 / gib),
            ],
        );
    }
    ui::text(
        c"RAM %.2f / %.2f GiB   Game working set %.2f GiB",
        &[
            Arg::F(s.ram_used as f64 / gib),
            Arg::F(s.ram_total as f64 / gib),
            Arg::F(s.app_working_set as f64 / gib),
        ],
    );
    ui::text(
        c"Depth + motion: %s   Skipped %llu",
        &[
            Arg::S(if s.inputs_ready {
                c"both eyes observed".as_ptr()
            } else {
                c"waiting".as_ptr()
            }),
            Arg::U(s.skipped),
        ],
    );
    ui::text_disabled(
        c"CPU: captured frame cadence. GPU: graphics-queue frame interval. Peaks: last 2 seconds.",
        &[],
    );
    ui::text_disabled(
        c"Output FPS excludes repeated frames; it is not a headset scanout measurement.",
        &[],
    );
    ui::text_disabled(c"Lows use the mean of the slowest 1%% / 0.1%% of real-frame intervals. Hardware polling: 1 Hz.", &[]);
    changed
}

// ---- the live controls: GENERAL ------------------------------------------------------------------------------------

/// What the GENERAL section asks of the C++ half: the game upscaler's CAS block, the hidden area's status, the
/// overlay's gizmo switches and the verbose channel.
#[repr(C)]
pub struct GeneralRuntime {
    blocks_cas: extern "C" fn() -> bool,
    /// cvr::hidden_area::GetStatus into a HiddenAreaStatus.
    hidden_area_status: extern "C" fn(*mut HiddenAreaStatus),
    draw_hand_locator: *mut bool,
    draw_hand_proxy_3d: *mut bool,
    draw_hand_debug_axes: *mut bool,
    hand_locator_scale: *mut f32,
    verbose_log: *mut i32,
}
// SAFETY: the table holds plain functions and addresses of statics.
unsafe impl Sync for GeneralRuntime {}
static GENERAL_RT: GeneralRuntime = GeneralRuntime {
    blocks_cas: cvr_cpp_blocks_cas,
    hidden_area_status,
    draw_hand_locator: &raw mut g_drawHandLocator,
    draw_hand_proxy_3d: &raw mut g_drawHandProxy3D,
    draw_hand_debug_axes: &raw mut g_drawHandDebugAxes,
    hand_locator_scale: &raw mut g_handLocatorScale,
    verbose_log: &raw mut g_verboseLog,
};

/// cvr::hidden_area::Status.
/// hidden_area::GetStatus (formerly OverlayPanels.cpp's service over HiddenArea.cpp's): the last masked clear's
/// rectangles, covered share and size per view, and each view's masked clears.
extern "C" fn hidden_area_status(out: *mut HiddenAreaStatus) {
    let mut s = HiddenAreaStatus::default();
    // SAFETY: room for two of each.
    unsafe {
        crate::hidden_area_runtime::cvr_hidden_area_last(
            s.rects.as_mut_ptr(),
            s.hidden_percent.as_mut_ptr(),
            s.width.as_mut_ptr(),
            s.height.as_mut_ptr(),
        )
    };
    for (m, v) in s.masked.iter_mut().zip(&crate::used_moved_exports_rest::CyberpunkVR_HiddenAreaMasked) {
        *m = v.load(core::sync::atomic::Ordering::Relaxed);
    }
    // SAFETY: the caller's output.
    unsafe { *out = s };
}
#[repr(C)]
#[derive(Default)]
pub struct HiddenAreaStatus {
    masked: [u64; 2],
    rects: [u32; 2],
    hidden_percent: [f32; 2],
    width: [u32; 2],
    height: [u32; 2],
}
const _: () = {
    assert!(core::mem::size_of::<crate::foveated::Settings>() == 28);
    assert!(core::mem::size_of::<crate::vrs::Settings>() == 20);
    assert!(core::mem::size_of::<crate::hidden_area::Settings>() == 8);
    assert!(core::mem::size_of::<HiddenAreaStatus>() == 48);
};
/// ImGuiTreeNodeFlags_DefaultOpen.
const DEFAULT_OPEN: i32 = 1 << 5;
/// ImGuiHoveredFlags_AllowWhenDisabled.
const ALLOW_WHEN_DISABLED: i32 = 1 << 10;

fn eye_gaze_status_text(state: crate::eye_gaze::TrackingState) -> &'static core::ffi::CStr {
    match state {
        crate::eye_gaze::TrackingState::Active => c"Eye gaze: Active (OpenXR)",
        crate::eye_gaze::TrackingState::HoldingBlink => c"Eye gaze: Holding blink",
        crate::eye_gaze::TrackingState::Unbound => c"Eye gaze: Unbound (check OpenXR bindings)",
        crate::eye_gaze::TrackingState::Inactive => c"Eye gaze: Inactive",
        crate::eye_gaze::TrackingState::Unavailable => c"Eye gaze: Unavailable",
    }
}

/// DrawLiveControls' GENERAL section: CAS sharpening, fixed foveated rendering, shared sun shadows, the scope lens's
/// stabilisation, variable rate shading, the hidden area mask, the game menus' quad, tracking and camera offsets, the
/// debug gizmos, the verbose log.
///
/// # Safety
/// `state` is the panel's LiveControlsUiState; `foveated_editing` is null or a writable bool.
#[no_mangle]
pub unsafe extern "C" fn cvr_draw_live_controls_general(
    state: *mut LiveControlsUiState,
    foveated_editing: *mut bool,
) -> bool {
    // SAFETY: the caller's snapshot.
    let Some(st) = (unsafe { state.as_mut() }) else {
        return false;
    };
    // SAFETY: attached at the C++ half's static initialisation.
    let rt = &GENERAL_RT;
    let mut changed = false;
    let cas_blocked = (rt.blocks_cas)();
    let mut cas_amount = if cas_blocked { 0.0 } else { st.xrSharpmix };
    ui::begin_disabled(cas_blocked);
    if ui::slider_float(c"CAS Sharpening", &mut cas_amount, 0.0, 1.0, c"%.3f") && !cas_blocked {
        st.xrSharpmix = cas_amount;
        changed = true;
    }
    if ui::is_item_hovered_flags(ALLOW_WHEN_DISABLED) {
        ui::set_tooltip(c"Contrast-adaptive sharpening for both eyes. 0 = off, 1 = full strength. Disabled automatically with game DLAA.", &[]);
    }
    ui::end_disabled();
    if ui::collapsing_header(c"FOVEATED RENDERING", DEFAULT_OPEN) {
        // SAFETY: the snapshot's foveated member is a cvr::foveated::Settings (28 bytes, 4-aligned).
        let foveated =
            unsafe { &mut *(st.foveated.as_mut_ptr() as *mut crate::foveated::Settings) };
        changed |= ui::combo_z(
            c"Peripheral quality",
            &mut foveated.mode,
            b"Off\0Quality\0Balanced\0Performance\0Ultra performance\0Extreme\0\0",
        );
        // FOV-01 part b: the far periphery's five levels, the two lowest meant with rings.
        ui::tooltip(c"The center follows game DLSS/DLAA. The far periphery's DLAA uses 100%% / 75%% / 50%% / 33%% / 25%% of the game's render resolution.\nThis is the outermost zone. The two lowest are meant with rings (Zones 3 or 4), which soften the step.");
        let mut fsr_mode = crate::foveated_fsr::mode();
        if ui::combo_z(
            c"FSR peripheral quality",
            &mut fsr_mode,
            b"Off\0Quality\0Balanced\0Performance\0\0",
        ) {
            crate::foveated_fsr::set_mode(fsr_mode);
            changed = true;
        }
        ui::tooltip(c"For AMD FSR 3/4 (FidelityFX). The center uses full FSR quality; the periphery uses 100%% / 75%% / 50%% of the game's render resolution. Shares the region controls below. If started Off, toggle FSR in Video settings or restart to activate.");
        let any_foveated = foveated.mode != 0 || fsr_mode != 0;
        ui::begin_disabled(!any_foveated);
        let mut region_tracking = i32::from(crate::eye_gaze::get_settings().enabled != 0);
        if ui::combo_z(
            c"Region tracking",
            &mut region_tracking,
            b"Fixed\0Eye-tracked\0\0",
        ) {
            crate::eye_gaze::set_enabled(region_tracking != 0);
            changed = true;
        }
        ui::tooltip(c"Fixed uses Center offset X/Y. Eye-tracked follows your OpenXR gaze and falls back smoothly to Center offset X/Y when tracking is unavailable.");
        changed |= ui::slider_float(
            c"Center width",
            &mut foveated.width_percent,
            20.0,
            100.0,
            c"%.1f %%",
        );
        let mut editing = ui::is_item_active();
        ui::tooltip(c"Full-quality region width as a percentage of each eye image.");
        changed |= ui::slider_float(
            c"Center height",
            &mut foveated.height_percent,
            20.0,
            100.0,
            c"%.1f %%",
        );
        editing |= ui::is_item_active();
        ui::tooltip(c"Full-quality region height as a percentage of each eye image.");
        *foveated = crate::foveated::cvr_foveated_normalize(*foveated);
        let range = crate::foveated::OFFSET_RANGE;
        let gaze_status = crate::eye_gaze::get_status();
        let gaze_driving = region_tracking != 0 && gaze_status.state.is_driving();
        ui::begin_disabled(foveated.width_percent >= 100.0 || gaze_driving);
        changed |= ui::slider_float(
            c"Center offset X",
            &mut foveated.offset_x_percent,
            -range,
            range,
            c"%.1f %%",
        );
        ui::tooltip(c"From the lens centre (where the eye looks straight ahead), in percent of eye-image width. Negative = left, positive = right. The region always stays inside the image.");
        ui::end_disabled();
        ui::begin_disabled(foveated.height_percent >= 100.0 || gaze_driving);
        changed |= ui::slider_float(
            c"Center offset Y",
            &mut foveated.offset_y_percent,
            -range,
            range,
            c"%.1f %%",
        );
        ui::tooltip(
            c"From the lens centre, in percent of eye-image height. Negative = up, positive = down toward the hands.",
        );
        ui::end_disabled();
        if !foveated_editing.is_null() {
            // SAFETY: the caller's bool.
            unsafe { *foveated_editing = editing };
        }
        // FOV-01 on 0.2.7: Region tracking above (0.2.7's own) moves the centre; ours is the eye-tracking offset
        // (every gaze user's, 0.2.7's centre included) and its calibration.
        // SAFETY: the snapshot's foveatedExtras member is a foveated::Extras (44 bytes, 4-aligned).
        let gaze = unsafe { &mut *(st.foveatedExtras.as_mut_ptr() as *mut crate::foveated::Extras) };
        changed |= ui::slider_float(c"Eye tracking offset X", &mut gaze.gaze_offset_deg[0], -15.0, 15.0, c"%.1f deg");
        ui::tooltip(c"Turns the tracked gaze left (negative) or right (positive) before anything uses it: the eye-tracked center\n(Region tracking: Eye-tracked), the foveated circles, peripheral shading's circles and the scanner (what it\nscans and its circle). Applies at once.\nEasiest: Calibrate eye tracking below. By hand: Show zones on, look at one point, slide until the circles are centred on it.");
        changed |= ui::slider_float(c"Eye tracking offset Y", &mut gaze.gaze_offset_deg[1], -15.0, 15.0, c"%.1f deg");
        ui::tooltip(c"Turns the tracked gaze down (negative) or up (positive). If your focus sits low in the circle, move this negative.");
        ui::begin_disabled(crate::foveated_gaze::calibration_running());
        if ui::button(crate::foveated_gaze::calibrate_label()) {
            crate::foveated_gaze::start_calibration();
        }
        ui::end_disabled();
        ui::tooltip(c"Press, close this panel, and look at the dot that appears straight ahead until it goes (about 2 seconds).\nThe offsets above are then set so the center sits where you look.");
        let said = crate::foveated_gaze::calibration_text();
        if !said.is_empty() {
            ui::text_disabled(c"%s", &[Arg::S(said.as_ptr())]);
        }
        // FOV-01 part b: the round centre, the zones with their rings, and each zone's edge drawn.
        let mut round = gaze.round_center != 0;
        if ui::checkbox(c"Round full-quality area", &mut round) {
            gaze.round_center = round as i32;
            changed = true;
        }
        ui::tooltip(c"The sharp centre is a circle instead of a rectangle (inside the same area, so its corners are left out: raise the size a little to keep as much sharp). Costs the same.");
        changed |= ui::slider_int(c"Zones", &mut gaze.zones, 2, 4);
        editing |= ui::is_item_active();
        ui::tooltip(c"2: the sharp centre and the periphery (as before). 3 or 4: one or two rings between them, each at its own\nresolution, so the image steps down from the centre outward and the far periphery can go much lower.\nAll zones are circles round where you look. Each ring costs one more, smaller DLSS pass.");
        const RING_SIZE: [&core::ffi::CStr; 2] = [c"Ring 1 size", c"Ring 2 size"];
        const RING_RESOLUTION: [&core::ffi::CStr; 2] = [c"Ring 1 resolution", c"Ring 2 resolution"];
        for ring in 0..(gaze.zones - 2).clamp(0, 2) as usize {
            ui::push_id_int(ring as i32);
            changed |= ui::slider_float(RING_SIZE[ring], &mut gaze.ring_size_percent[ring], 20.0, 100.0, c"%.0f %%");
            editing |= ui::is_item_active();
            ui::tooltip(c"The ring's diameter as a share of each eye image. Always a little wider than the zone inside it.");
            changed |= ui::slider_float(RING_RESOLUTION[ring], &mut gaze.ring_scale_percent[ring], 20.0, 100.0, c"%.0f %%");
            editing |= ui::is_item_active();
            ui::tooltip(c"The ring's share of the game's render resolution, per axis. Between the zone inside it and the one outside.");
            ui::pop_id();
        }
        if !foveated_editing.is_null() {
            // SAFETY: the caller's bool.
            unsafe { *foveated_editing = editing };
        }
        changed |= ui::checkbox(c"Show zones", &mut foveated.show_boundary);
        ui::tooltip(c"Draws each zone's edge: red the sharp centre, yellow ring 1, cyan ring 2. Beyond them: the far periphery.");
        ui::end_disabled();
        let fsr_status = crate::foveated_fsr::status();
        // SAFETY: plain numbers and a C string, all written by the call.
        let mut status: crate::foveated_dlss::Status = unsafe { core::mem::zeroed() };
        // SAFETY: a status to fill.
        unsafe { crate::foveated_dlss::cvr_foveated_dlss_status(&mut status) };
        if foveated.mode != 0 || !fsr_status.engine_present {
            ui::text_disabled(
                c"%s",
                &[Arg::S(status.text.as_ptr() as *const core::ffi::c_char)],
            );
        }
        if fsr_mode != 0 || fsr_status.engine_present {
            ui::text_disabled(c"%s", &[Arg::S(fsr_status.text.as_ptr())]);
        }
        if any_foveated && region_tracking != 0 {
            ui::text_disabled(eye_gaze_status_text(gaze_status.state), &[]);
        }
        if foveated.mode != 0 && status.evaluations != 0 {
            ui::text(
                c"DLSS GPU: native %.2f ms / foveated %.2f ms",
                &[
                    Arg::F(status.native_ms as f64),
                    Arg::F(status.total_ms as f64),
                ],
            );
        }
    }
    changed |= checkbox_int(c"Shared sun shadows", &mut st.monoCascades);
    ui::tooltip(c"Render sun cascades once for both eyes. Shadow quality and distance remain controlled by the game.");
    changed |= slider_int_clamped(c"Scope lens stabilization", &mut st.scopeStabilize, 0, 100);
    ui::tooltip(c"Magnifying scope lenses while the view moves: share of the stabilised image (percent). Higher: no blinking of lights and grates, softer. 0 = off. Standing still the lens is untouched.");
    if ui::collapsing_header(c"VARIABLE RATE SHADING", DEFAULT_OPEN) {
        ui::push_id(c"fixedVrs");
        // SAFETY: the snapshot's vrs member is a cvr::vrs::Settings (20 bytes, 4-aligned).
        let v = unsafe { &mut *(st.vrs.as_mut_ptr() as *mut crate::vrs::Settings) };
        changed |= ui::combo_z(
            c"Peripheral shading",
            &mut v.mode,
            b"Off\0 2 x 2\0 4 x 4\0\0",
        );
        ui::tooltip(c"Opaque scene materials in both eyes. The center stays 1 x 1. Unsupported 4 x 4 falls back to 2 x 2.");
        let stereo_vrs = crate::engine_stereo::enabled();
        ui::begin_disabled(v.mode == 0);
        // The port's (0.2.8.5): its rate foveation's region follows the eyes under engine stereo -- the same switch as
        // FOVEATED RENDERING > Region tracking. Ours (FOV-02, below) stands beside it: while Follow eye tracking is on,
        // its map shades the frame and the port's rate foveation stands aside (FOV-02c).
        let region_tracking = if stereo_vrs {
            let mut rt_val = i32::from(crate::eye_gaze::get_settings().enabled != 0);
            if ui::combo_z(
                c"Region tracking",
                &mut rt_val,
                b"Fixed\0Eye-tracked\0\0",
            ) {
                crate::eye_gaze::set_enabled(rt_val != 0);
                changed = true;
            }
            ui::tooltip(c"Fixed uses Center offset X/Y. Eye-tracked follows your OpenXR gaze and falls back smoothly to Center offset X/Y when tracking is unavailable.");
            rt_val
        } else {
            0
        };
        // FOV-02: following the eyes (also what runs VRS under engine stereo), the far periphery's rate, and the
        // centre taken from the foveated zones while those are on.
        // SAFETY: the snapshot's vrsExtras member is a vrs::Extras (16 bytes, 4-aligned).
        let ve = unsafe { &mut *(st.vrsExtras.as_mut_ptr() as *mut crate::vrs::Extras) };
        // SAFETY: its foveated member is a cvr::foveated::Settings (28 bytes, 4-aligned).
        let foveated_mode = unsafe { (*(st.foveated.as_ptr() as *const crate::foveated::Settings)).mode };
        let mut vrs_follow = ve.follow != 0;
        if ui::checkbox(c"Follow eye tracking", &mut vrs_follow) {
            ve.follow = vrs_follow as i32;
            changed = true;
        }
        ui::tooltip(c"The full-rate area follows your eyes, as circles: the foveated zones' own (centre, rings, far periphery)\nwhen foveated DLSS is on, else a circle of the size below. Needed for engine stereo (both eyes in one frame),\nwhere the fixed mode stays off. Without a tracked gaze it rests at the fixed placement. The mode above is the coarsest rate.");
        let from_foveated = vrs_follow && foveated_mode != 0;
        if vrs_follow {
            // FOV-01 part b: each ring's own rate while the zones are the foveated ones.
            // SAFETY: the snapshot's foveatedExtras member is a foveated::Extras (44 bytes, 4-aligned).
            let foveated_zones = unsafe { (*(st.foveatedExtras.as_ptr() as *const crate::foveated::Extras)).zones };
            let rings = if from_foveated { (foveated_zones - 2).clamp(0, 2) as usize } else { 0 };
            const RING_SHADING: [&core::ffi::CStr; 2] = [c"Ring 1 shading", c"Ring 2 shading"];
            for ring in 0..rings {
                ui::push_id_int(100 + ring as i32);
                changed |= ui::combo_z(RING_SHADING[ring], &mut ve.zone_rate[ring], b"Auto\0 1 x 1\0 2 x 2\0 4 x 4\0\0");
                ui::tooltip(c"Auto: from the ring's resolution (75 %% or more 1 x 1, 40 %% or more 2 x 2, below 4 x 4).");
                ui::pop_id();
            }
            changed |= ui::combo_z(c"Far periphery shading", &mut ve.zone_rate[2], b"Auto\0 1 x 1\0 2 x 2\0 4 x 4\0\0");
            ui::tooltip(if from_foveated {
                c"Auto: from Peripheral quality (Quality/Balanced 1 x 1, Performance 2 x 2, Ultra performance/Extreme 4 x 4)."
            } else {
                c"Auto: the mode above (4 x 4 with a 2 x 2 band before it)."
            });
        }
        ui::begin_disabled(from_foveated);
        changed |= ui::slider_float(c"Center width", &mut v.width, 20.0, 100.0, c"%.1f %%");
        changed |= ui::slider_float(c"Center height", &mut v.height, 20.0, 100.0, c"%.1f %%");
        // FOV-02: why the centre's sliders are off.
        if from_foveated && ui::is_item_hovered_flags(ALLOW_WHEN_DISABLED) {
            ui::set_tooltip(c"Following the foveated zones: their center and offsets are used.", &[]);
        }
        *v = crate::vrs::cvr_vrs_normalize(*v);
        let x = (100.0 - v.width) * 0.5;
        let y = (100.0 - v.height) * 0.5;
        let gaze_status = stereo_vrs.then(crate::eye_gaze::get_status);
        let gaze_driving = stereo_vrs
            && region_tracking != 0
            && gaze_status.is_some_and(|gs| gs.state.is_driving());
        ui::begin_disabled(x == 0.0 || gaze_driving);
        changed |= ui::slider_float(c"Center offset X", &mut v.offset_x, -x, x, c"%.1f %%");
        ui::end_disabled();
        ui::begin_disabled(y == 0.0 || gaze_driving);
        changed |= ui::slider_float(c"Center offset Y", &mut v.offset_y, -y, y, c"%.1f %%");
        ui::end_disabled();
        // FOV-02: the end of the centre's own sliders.
        ui::end_disabled();
        ui::end_disabled();
        // FOV-02: the follow mode's status in place of the fixed mode's line (r102: under engine stereo without it the
        // port's own rate foveation shades, and its line stands: 0.2.8.5's rate_foveation::ui_status).
        // SAFETY: plain numbers and flags, written by the call.
        let mut fs: crate::fixed_vrs::Status = unsafe { core::mem::zeroed() };
        // SAFETY: a status to fill.
        unsafe { crate::fixed_vrs::cvr_vrs_get_status(&mut fs) };
        let follow_lines = if v.mode != 0 { crate::fixed_vrs::follow_status_lines(&fs, vrs_follow) } else { None };
        for line in follow_lines.iter().flatten() {
            ui::text_disabled(c"%s", &[Arg::S(line.as_ptr())]);
        }
        if v.mode != 0 && follow_lines.is_none() {
            let (vrs_state, tile_size, additional_rates) = if stereo_vrs {
                crate::rate_foveation::ui_status()
            } else {
                // SAFETY: plain numbers and flags, written by the call.
                let mut s: crate::fixed_vrs::Status = unsafe { core::mem::zeroed() };
                // SAFETY: a status to fill.
                unsafe { crate::fixed_vrs::cvr_vrs_get_status(&mut s) };
                let state = if s.failed {
                    3
                } else if s.checked && !s.supported {
                    2
                } else if s.ready_maps == 0 {
                    0
                } else {
                    1
                };
                (state, s.tile_size, s.additional_rates)
            };
            match vrs_state {
                3 => ui::text_disabled(c"Unavailable: GPU resource error", &[]),
                2 => ui::text_disabled(c"VRS Tier 2 unavailable", &[]),
                1 => ui::text_disabled(
                    c"%s | %u px tiles",
                    &[
                        Arg::S(if v.mode == 2 && additional_rates {
                            c"4 x 4".as_ptr()
                        } else {
                            c"2 x 2".as_ptr()
                        }),
                        Arg::U(tile_size as u64),
                    ],
                ),
                _ => ui::text_disabled(c"Preparing", &[]),
            }
            if let Some(gs) = gaze_status.filter(|_| region_tracking != 0) {
                ui::text_disabled(eye_gaze_status_text(gs.state), &[]);
            }
        }
        ui::pop_id();
    }
    if ui::collapsing_header(c"HIDDEN AREA MASK", DEFAULT_OPEN) {
        ui::push_id(c"hiddenArea");
        // SAFETY: the snapshot's hiddenArea member is a cvr::hidden_area::Settings (8 bytes, 4-aligned).
        let h = unsafe { &mut *(st.hiddenArea.as_mut_ptr() as *mut crate::hidden_area::Settings) };
        changed |= checkbox_int(c"Mask lens edges", &mut h.enabled);
        ui::tooltip(c"Skips shading the parts of each eye image the lens never shows. The visible area is unchanged.");
        ui::begin_disabled(h.enabled == 0);
        // The headset's own lens shape (XR_KHR_visibility_mask) when the runtime gives one; the ellipse otherwise.
        let outlines = crate::hidden_area_runtime::lens_outlines();
        let mut lens = h.enabled != crate::hidden_area::ELLIPSE;
        if ui::checkbox(c"Headset lens shape", &mut lens) && h.enabled != 0 {
            h.enabled = if lens { crate::hidden_area::LENS } else { crate::hidden_area::ELLIPSE };
            changed = true;
        }
        ui::tooltip(c"Use the exact visible area the VR runtime reports for each lens. Off: an ellipse sized by the slider below.");
        let lens_used = h.enabled == crate::hidden_area::LENS && outlines.is_some();
        match &outlines {
            Some((left, right)) => ui::text_disabled(
                c"Runtime lens shape: %d / %d points",
                &[Arg::I(*left as i32), Arg::I(*right as i32)],
            ),
            None => ui::text_disabled(c"The runtime gives no lens shape: ellipse", &[]),
        }
        ui::begin_disabled(lens_used);
        changed |= ui::slider_float(
            c"Visible radius",
            &mut h.radius,
            crate::hidden_area::MIN_RADIUS,
            crate::hidden_area::MAX_RADIUS,
            c"%.0f %%",
        );
        ui::tooltip(c"The ellipse's size as a percentage of the eye's field of view: 100%% touches its edges, 141%% masks nothing inside it.\nLower it until a dark border appears at the edge of the lens, then raise it until the border is gone.");
        ui::end_disabled();
        ui::end_disabled();
        *h = crate::hidden_area::cvr_hidden_area_normalize(*h);
        if h.enabled != 0 {
            let mut s = HiddenAreaStatus::default();
            (rt.hidden_area_status)(&mut s);
            if s.masked[0] == 0 && s.masked[1] == 0 {
                ui::text_disabled(c"Waiting for the scene depth", &[]);
            } else if crate::engine_stereo::enabled() {
                ui::text_disabled(c"Masked %.1f %% of pixels (both eyes)", &[Arg::F(s.hidden_percent[0] as f64)]);
            } else {
                ui::text_disabled(
                    c"Masked %.1f %% / %.1f %% of pixels (MAIN / VRCAM)",
                    &[
                        Arg::F(s.hidden_percent[0] as f64),
                        Arg::F(s.hidden_percent[1] as f64),
                    ],
                );
            }
        }
        ui::pop_id();
    }
    if ui::collapsing_header(c"GAME MENUS", DEFAULT_OPEN) {
        changed |= checkbox_int(c"VR menu quad", &mut st.xrMenuRect);
        changed |= ui::slider_float(c"VR menu FOV", &mut st.xrMenuFov, 30.0, 120.0, c"%.1f deg");
    }

    if ui::collapsing_header(c"Tracking / Camera", 0) {
        ui::text_unformatted(c"Locomotion direction is set in the Controls tab.");
        changed |= checkbox_int(c"Disable Mouse Y (Pitch)", &mut st.xrDisableMouseY);
        ui::tooltip(c"Suppress mouse/right-stick pitch so only the HMD controls\nvertical look. Applied by the CET VRIK mod and the\nXInput merge. On by default.");
        // The offsets are always live and reach BOTH eyes ("Fix Head", which dropped them, is gone).
        changed |= ui::slider_float(
            c"Head X right",
            &mut st.xrHeadOffsetX,
            -0.50,
            0.50,
            c"%.3f m",
        );
        changed |= ui::slider_float(
            c"Head Y forward",
            &mut st.xrHeadOffsetY,
            -0.50,
            0.50,
            c"%.3f m",
        );
        changed |= ui::slider_float(c"Head Z up", &mut st.xrHeadOffsetZ, -0.50, 0.50, c"%.3f m");
    }

    if ui::collapsing_header(c"Debug Gizmos", 0) {
        ui::text_unformatted(c"Raw hand overlay / debug gizmos:");
        // SAFETY: the overlay's own globals, render thread.
        unsafe {
            ui::checkbox(c"Enable hand overlay", &mut *rt.draw_hand_locator);
            ui::checkbox(c"Draw 3D hand proxy", &mut *rt.draw_hand_proxy_3d);
            ui::checkbox(c"Draw debug wire/axes", &mut *rt.draw_hand_debug_axes);
            ui::slider_float(
                c"Locator scale",
                &mut *rt.hand_locator_scale,
                0.50,
                2.00,
                c"%.2f",
            );
        }
    }

    if ui::collapsing_header(c"Diagnostics", 0) {
        // SAFETY: the C++ half's volatile int.
        let mut vl = unsafe { core::ptr::read_volatile(rt.verbose_log) };
        if checkbox_int(c"Verbose log (spammy diag)", &mut vl) {
            // SAFETY: as above.
            unsafe { core::ptr::write_volatile(rt.verbose_log, vl) };
        }
        ui::tooltip(c"Off by default for a clean cyberpunkvrport.log. Enable only\nwhen capturing ClipCursor / depth / hook diagnostics.");
    }
    changed
}

/// SliderIntClamped: widgets::SliderInt on a copy, clamped back.
/// The PSVR2 Toolkit audio companion's settings (plugins/cyber_engine_tweaks/mods/PSVR2 Haptics/settings.ini beside the
/// game's exe): read once a second, written through a temporary file replaced in one move (main's 0.2.4).
fn toolkit_audio_settings() {
    struct Audio {
        enabled: bool,
        valid: bool,
        strength: i32,
        last_read: u64,
        error: bool,
    }
    static AUDIO: Mutex<Audio> = Mutex::new(Audio { enabled: false, valid: false, strength: 35, last_read: 0, error: false });
    let mut a = AUDIO.lock().unwrap_or_else(|e| e.into_inner());
    let Some(path) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|d| d.join("plugins/cyber_engine_tweaks/mods/PSVR2 Haptics/settings.ini")))
    else {
        return;
    };
    // SAFETY: a plain Win32 call.
    let now = unsafe { windows::Win32::System::SystemInformation::GetTickCount64() };
    if now.wrapping_sub(a.last_read) > 1000 {
        a.last_read = now;
        let (mut version, mut enabled, mut strength) = (-1i32, -1i32, -1i32);
        if let Ok(text) = std::fs::read_to_string(&path) {
            for line in text.lines() {
                let number = |key: &str| line.strip_prefix(key).and_then(leading_int);
                if let Some(n) = number("Version=") {
                    version = n;
                }
                if let Some(n) = number("AudioEnabled=") {
                    enabled = n;
                }
                if let Some(n) = number("AudioStrength=") {
                    strength = n;
                }
            }
        }
        a.valid = version == 1 && (enabled == 0 || enabled == 1) && (0..=300).contains(&strength);
        if a.valid {
            a.enabled = enabled != 0;
            a.strength = strength;
        }
    }
    ui::begin_disabled(!a.valid);
    let mut edited = ui::checkbox(c"Toolkit audio haptics", &mut a.enabled);
    edited |= slider_int_clamped(c"Toolkit audio strength (%)", &mut a.strength, 0, 300);
    ui::end_disabled();
    if edited {
        let mut temporary = path.clone().into_os_string();
        temporary.push(".f10.tmp");
        let text = format!("Version=1\nAudioEnabled={}\nAudioStrength={}\n", a.enabled as i32, a.strength);
        let written = std::fs::write(&temporary, text).is_ok()
            // std's rename is MoveFileExW(MOVEFILE_REPLACE_EXISTING)
            && std::fs::rename(&temporary, &path).is_ok();
        a.error = !written;
        a.last_read = 0;
    }
    if !a.valid {
        ui::text_wrapped(c"Toolkit audio companion settings missing or invalid. Install the PSVR2Toolkit audio settings companion.", &[]);
    }
    if a.error {
        ui::text_wrapped(c"%s", &[Arg::S(c"Unable to save Toolkit audio settings.".as_ptr())]);
    }
    ui::text_wrapped(c"Applies live through the updated Toolkit bridge. Captures default playback audio; weapon effects and adaptive triggers are separate. The driving-only channel and grip controls below apply to the separate port road/engine effect.", &[]);
}
/// sscanf's %d: blanks, a sign and the digits that follow; None without a digit.
fn leading_int(v: &str) -> Option<i32> {
    let t = v.trim_start();
    let (sign, digits) = match t.as_bytes().first() {
        Some(b'-') => (-1i64, &t[1..]),
        Some(b'+') => (1, &t[1..]),
        _ => (1, t),
    };
    let end = digits.bytes().take_while(u8::is_ascii_digit).count();
    if end == 0 {
        return None;
    }
    digits[..end].parse::<i64>().ok().map(|n| (sign * n).clamp(i32::MIN as i64, i32::MAX as i64) as i32)
}
fn slider_int_clamped(label: &core::ffi::CStr, value: &mut i32, min: i32, max: i32) -> bool {
    let mut temp = *value;
    let changed = ui::slider_int(label, &mut temp, min, max);
    if changed {
        *value = temp.clamp(min, max);
    }
    changed
}

// ---- the live controls: FRAMEGEN -----------------------------------------------------------------------------------

/// What the FRAMEGEN section asks of the C++ half.
#[repr(C)]
pub struct FramegenRuntime {
    /// cvr::framegen::ActiveBackend: 0 FidelityFX, 1 NVIDIA OFA + FidelityFX, 2 DLSS Frame Generation.
    active_backend: extern "C" fn() -> i32,
    /// cvr::framegen::dlssg::Reason(provider): 0 NVIDIA's DLSS-G, 1 ANR FG.
    dlssg_reason: extern "C" fn(u8) -> *const core::ffi::c_char,
    /// cvr::framegen::GetRuntimeStatus's text into a 160-byte buffer.
    runtime_status: extern "C" fn(*mut core::ffi::c_char),
}
/// The frame generation panel's table, built here (formerly src/Overlay/OverlayPanels.cpp's).
mod framegen_table {
    use super::FramegenRuntime;
    use core::ffi::c_char;
    /// cvr::framegen::GetRuntimeStatus's text into the caller's 160 bytes.
    extern "C" fn runtime_status(out: *mut c_char) {
        let mut text = [0u8; 160];
        cvr_gpu::framegen_core::cvr_framegen_runtime_status(text.as_mut_ptr());
        // SAFETY: the caller's 160 bytes.
        unsafe { core::ptr::copy_nonoverlapping(text.as_ptr(), out.cast(), text.len()) };
    }
    extern "C" fn dlssg_reason(provider: u8) -> *const c_char {
        crate::dlssg_native::reason_of(provider)
    }
    pub(super) static RT: FramegenRuntime = FramegenRuntime {
        active_backend: cvr_gpu::framegen_core::cvr_framegen_active_backend,
        dlssg_reason,
        runtime_status,
    };
}
static FRAMEGEN_RUNTIME: AtomicPtr<FramegenRuntime> = AtomicPtr::new((&raw const framegen_table::RT).cast_mut());
#[no_mangle]
pub extern "C" fn cvr_overlay_framegen_attach(runtime: *const FramegenRuntime) {
    FRAMEGEN_RUNTIME.store(runtime as *mut FramegenRuntime, Release);
}
const BACKEND_FIDELITYFX: i32 = 0;
const BACKEND_NVIDIA: i32 = 1;
const BACKEND_DLSSG: i32 = 2;
const BACKEND_ANR: i32 = 3;
const BACKEND_FSR3_INTERPOLATION: i32 = 4;
const BACKEND_FSR3_EXTRAPOLATION: i32 = 5;

/// DrawLiveControls' FRAMEGEN section: the generator, its backend and what the GPU allows of it, the optical flow's
/// scale, adaptive pacing, the runtime's status line.
///
/// # Safety
/// `state` is the panel's LiveControlsUiState.
#[no_mangle]
pub unsafe extern "C" fn cvr_draw_live_controls_framegen(state: *mut LiveControlsUiState) -> bool {
    // SAFETY: the caller's snapshot.
    let Some(st) = (unsafe { state.as_mut() }) else {
        return false;
    };
    // SAFETY: attached at the C++ half's static initialisation.
    let rt = unsafe { &*FRAMEGEN_RUNTIME.load(Acquire) };
    let fg = framegen_settings(st);
    let mut changed = false;
    changed |= ui::checkbox(c"Enable frame generation", &mut fg.enabled);
    ui::tooltip(c"While frame generation is enabled, hand smoothing runs at its rate times xr_hand_lerp_framegen_scale (1.10; 0 turns it off).");
    // the combo's rows are the backends' numbers (main's 0.2.4: ANR FG is 3)
    let mut row = fg.backend.clamp(0, 5);
    if ui::combo_z(
        c"Frame generator",
        &mut row,
        b"FidelityFX\0NVIDIA OFA + FidelityFX\0NVIDIA DLSS Frame Generation\0ANR FG (Apex Neural Rendering)\0FSR3 interpolation\0FSR3 extrapolation\0\0",
    ) {
        fg.backend = row.clamp(0, 5);
        changed = true;
    }
    use cvr_gpu::framegen_core::{FSR3_HIDE, FSR3_NO_OPTICAL_FLOW};
    if fg.backend == BACKEND_FSR3_INTERPOLATION {
        let mut flow = fg.flags & FSR3_NO_OPTICAL_FLOW == 0;
        if ui::checkbox(c"FSR3 optical flow", &mut flow) {
            fg.flags = if flow { fg.flags & !FSR3_NO_OPTICAL_FLOW } else { fg.flags | FSR3_NO_OPTICAL_FLOW };
            changed = true;
        }
    }
    if fg.backend == BACKEND_FSR3_INTERPOLATION || fg.backend == BACKEND_FSR3_EXTRAPOLATION {
        let mut show = fg.flags & FSR3_HIDE == 0;
        if ui::checkbox(c"Show FSR3 generated frames", &mut show) {
            fg.flags = if show { fg.flags & !FSR3_HIDE } else { fg.flags | FSR3_HIDE };
            changed = true;
        }
    }
    let active = (rt.active_backend)();
    if fg.backend == BACKEND_DLSSG && fg.enabled && active != BACKEND_DLSSG {
        ui::text_wrapped(
            c"DLSS Frame Generation is not available here (%s); FidelityFX is used.",
            &[Arg::S((rt.dlssg_reason)(0))],
        );
    } else if fg.backend == BACKEND_ANR && fg.enabled && active != BACKEND_ANR {
        ui::text_wrapped(c"ANR FG is not available here (%s); FidelityFX is used.", &[Arg::S((rt.dlssg_reason)(1))]);
    } else if fg.backend == BACKEND_NVIDIA {
        // xr_framegen_quality is only NVIDIA OFA's performance level: FidelityFX (backend 0, or backend 1 downgraded on
        // AMD/Intel) has no such setting, so the combo is hidden there; Optical flow below stays as it is. -1: the
        // generator has not checked this GPU yet (frame generation not run), 0: no NVIDIA optical flow, 1: available.
        let ofa = crate::framegen_generator::nvidia_optical_flow_status();
        // flow_scale 0 also runs FidelityFX (game vectors only), which is not a missing NVIDIA OFA
        let downgraded = fg.enabled && fg.flow_scale != 0 && active == BACKEND_FIDELITYFX;
        if ofa == 0 || downgraded {
            ui::text_wrapped(
                c"NVIDIA optical flow is not available on this GPU; FidelityFX optical flow is used (NVIDIA quality does not apply).",
                &[],
            );
        } else if fg.flow_scale != 0 {
            // PR #371 NVIDIA UX fix: keep NVIDIA quality configurable even before framegen has run once (`ofa < 0`).
            changed |= ui::combo_z(
                c"NVIDIA quality",
                &mut fg.quality,
                b"Fast (performance)\0Medium (balanced)\0Slow (best)\0\0",
            );
            if ui::is_item_hovered() {
                ui::set_tooltip(c"NVIDIA optical flow's performance level. Does not affect FidelityFX.", &[]);
            }
        }
    }
    if fg.backend == BACKEND_FIDELITYFX || fg.backend == BACKEND_NVIDIA {
        let mut scale = match fg.flow_scale {
            100 => 3,
            75 => 2,
            0 => 0,
            _ => 1,
        };
        if ui::combo_z(
            c"Optical flow",
            &mut scale,
            b"Off (game vectors only)\0 50%\0 75%\0 100%\0\0",
        ) {
            fg.flow_scale = match scale {
                3 => 100,
                2 => 75,
                0 => 0,
                _ => 50,
            };
            changed = true;
        }
        ui::tooltip(c"The game's motion vectors already describe almost all motion; optical flow adds GPU time\nand memory for what they miss (some particles and effects).");
    }
    if fg.backend == BACKEND_DLSSG {
        ui::text_wrapped(c"NVIDIA's frame generation model on the game's motion vectors and depth. Highest quality, RTX 40/50.", &[]);
    }
    if fg.backend == BACKEND_ANR {
        ui::text_wrapped(c"Apex Neural Rendering's frame generation model (beta), run as a DLSS-G provider on the game's motion vectors and depth. Any recent NVIDIA, AMD or Intel GPU.", &[]);
    }
    changed |= ui::checkbox(c"Adaptive real-frame pacing", &mut fg.auto_pace);
    ui::tooltip(c"Up to half headset refresh. Leaves more GPU time for generated frames when adjacent real frames are being missed.");
    if fg.backend == BACKEND_FSR3_EXTRAPOLATION {
        ui::text_wrapped(c"The real stereo pair is shown first. A spare display cycle can show a half-frame prediction from its motion vectors.", &[]);
    } else {
        ui::text_wrapped(c"Uses game motion vectors and depth in both eyes. Adds one intermediate frame between real frames.", &[]);
    }
    ui::separator();
    let mut text = [0 as core::ffi::c_char; 160];
    (rt.runtime_status)(text.as_mut_ptr());
    ui::text_wrapped(c"%s", &[Arg::S(text.as_ptr())]);
    changed
}

// ---- the live controls: HUD ----------------------------------------------------------------------------------------

/// The HUD section's element combo: `static int element=10;` (the minimap).
static HUD_ELEMENT: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(10);
/// cvr::hud::Elements' labels as C strings, for the element combo.
fn hud_element_labels() -> &'static [std::ffi::CString] {
    static LABELS: std::sync::OnceLock<Vec<std::ffi::CString>> = std::sync::OnceLock::new();
    LABELS.get_or_init(|| {
        cvr_settings::hud_layout::ELEMENTS
            .iter()
            .map(|e| std::ffi::CString::new(e.label).expect("a label without NUL"))
            .collect()
    })
}

/// DrawLiveControls' HUD section: the HUD panel, how it follows, its depth and what keeps it in front of the world and
/// the hands, its look; the interactions / dialogs panel; one HUD element's place, size and opacity.
///
/// # Safety
/// `state` is the panel's LiveControlsUiState.
#[no_mangle]
pub unsafe extern "C" fn cvr_draw_live_controls_hud(state: *mut LiveControlsUiState) -> bool {
    use cvr_settings::hud_layout::{self, ElementSettings};
    // SAFETY: the caller's snapshot.
    let Some(st) = (unsafe { state.as_mut() }) else {
        return false;
    };
    let mut changed = false;
    changed |= checkbox_int(c"Enable HUD panel", &mut st.xrHudPanel);
    changed |= ui::combo(
        c"Follow",
        &mut st.xrHudFollowMode,
        &[c"Head / free-look cone", c"Body rotation"],
    );
    ui::begin_disabled(st.xrHudFollowMode != 0);
    changed |= ui::slider_float(
        c"Free-look cone",
        &mut st.xrHudFollowDeg,
        5.0,
        90.0,
        c"%.1f deg",
    );
    ui::tooltip(c"Catch up beyond the cone, or after 3 seconds at rest when the yaw offset is over 10 degrees inside it.");
    ui::end_disabled();
    changed |= ui::slider_float(c"HUD FOV", &mut st.xrHudFov, 30.0, 120.0, c"%.1f deg");
    changed |= checkbox_int(c"Stereo depth", &mut st.xrHudStereoDepth);
    ui::tooltip(c"Off: the HUD has the same direction in both eyes.\nOn: place it at the selected physical depth.");
    ui::begin_disabled(st.xrHudStereoDepth == 0);
    changed |= ui::slider_float(c"Depth", &mut st.xrHudDistance, 0.5, 5.0, c"%.2f m");
    // In front of the world, never inside it (Runtimes/HudClearance.hpp).
    changed |= checkbox_int(c"Keep HUD in front of the world", &mut st.xrHudClearance);
    ui::tooltip(c"The HUD comes closer when a wall or a person is nearer than Depth.\nOff: always at Depth.");
    ui::begin_disabled(st.xrHudClearance == 0);
    changed |= ui::slider_float(
        c"Grow when brought closer",
        &mut st.xrHudClearanceGrow,
        0.0,
        1.0,
        c"%.2f",
    );
    ui::tooltip(c"0: same size on screen. 1: same size in the world.");
    changed |= checkbox_int(
        c"Hands push the HUD out of view",
        &mut st.xrHudClearanceHands,
    );
    ui::tooltip(c"While a hand is in front of the HUD, the HUD grows until its elements leave the view,\nso your hands are not covered by it.");
    ui::begin_disabled(st.xrHudClearanceHands == 0);
    changed |= ui::slider_float(
        c"Out-of-view amount",
        &mut st.xrHudClearanceHandsScale,
        1.0,
        3.0,
        c"%.2fx",
    );
    ui::tooltip(c"How far the HUD moves out while a hand is in front of it.\n1: not at all. 2: to the edge of the view, a small head turn away. 3: fully out of view.");
    ui::end_disabled();
    ui::end_disabled();
    ui::end_disabled();
    changed |= ui::slider_float(c"Brightness", &mut st.xrHudBrightness, 0.25, 3.0, c"%.2fx");
    changed |= ui::slider_float(c"Shadow / outline", &mut st.xrHudShadow, 0.0, 2.0, c"%.2fx");
    changed |= ui::slider_float(c"Glow", &mut st.xrHudGlow, 0.0, 2.0, c"%.2fx");
    // HUD-01: the clean HUD (cvr-ffi mechanics/hud_clean.rs); our old checkbox and tooltip, for what this build does.
    ui::separator();
    changed |= checkbox_int(c"Clean HUD (show only what matters)", &mut st.xrHudClean);
    ui::tooltip(c"Hides the button hints and input prompts, the crouch indicator, the quick slots and consumables and the stamina bar.\nHealth, ammo, minimap, quest tracker and cooldowns appear when they matter, or when you rest your eyes where they sit\n(for now: when you turn your head to them). Prompts sit at their object's depth.\nIn a vehicle the minimap and quest tracker stay where they are. Off: the full HUD, as the game has it.");
    // HUD-02: where the ammo counter goes: on the right wrist (the default), our old counter by the gun, or the HUD.
    ui::separator();
    let mut ammo = if st.xrHudAmmoWrist != 0 { 1 } else if st.xrHudAmmoGun != 0 { 2 } else { 0 };
    if ui::combo(c"Ammo counter", &mut ammo, &[c"In the HUD", c"On the right wrist", c"By the gun"]) {
        st.xrHudAmmoWrist = (ammo == 1) as i32;
        if ammo != 1 {
            st.xrHudAmmoGun = (ammo == 2) as i32;
        }
        changed = true;
    }
    ui::tooltip(c"On the right wrist: on the back of your right wrist, like the readout on your left forearm.\nTurn the back of the wrist toward you to read it.\nBy the gun: floats above your hand, only while you aim down the sights.\nIn the HUD: where the game shows it.");
    ui::begin_disabled(ammo != 2);
    changed |= ui::slider_int(c"Ammo counter sight angle", &mut st.xrHudAmmoSightDeg, 5, 45);
    ui::tooltip(c"The ammo counter by your gun shows only while you look down the sights, within this many degrees\nof the barrel's line. It stays hidden at the hip and while you turn the gun to inspect it. Raise it if it is hard to bring up.");
    ui::end_disabled();
    // HUD-05: where the phone's screens open (our old combo); with the clean HUD, as before.
    ui::begin_disabled(st.xrHudClean == 0);
    let mut phone = (st.xrHudPhoneHand != 0) as i32;
    if ui::combo(c"Phone", &mut phone, &[c"In front", c"Right hand"]) {
        st.xrHudPhoneHand = phone;
        changed = true;
    }
    if ui::is_item_hovered_flags(ALLOW_WHEN_DISABLED) {
        ui::set_tooltip(c"Where your contacts and messages open, and the car and radio lists. Needs the clean HUD.\nRight hand: a small phone in your right hand. In front: where the game shows them, in the HUD.\nCalls keep their usual projection either way.", &[]);
    }
    ui::end_disabled();
    ui::separator();
    if ui::collapsing_header(c"INTERACTIONS / DIALOGS", DEFAULT_OPEN) {
        changed |= checkbox_int(
            c"World-space interactions / dialogs",
            &mut st.xrInteractionPanel,
        );
        changed |= ui::slider_float(
            c"Interaction free-look cone",
            &mut st.xrInteractionFollowDeg,
            0.0,
            90.0,
            c"%.1f deg",
        );
        changed |= ui::slider_float(
            c"Loot free-look cone",
            &mut st.xrLootFollowDeg,
            0.0,
            90.0,
            c"%.1f deg",
        );
        ui::tooltip(
            c"Used while the loot panel and item description are visible. Default: 10 degrees.",
        );
        changed |= ui::slider_float(
            c"Interaction distance",
            &mut st.xrInteractionDistance,
            0.5,
            5.0,
            c"%.2f m",
        );
        changed |= checkbox_int(c"Prompt at the object's depth", &mut st.xrInteractionAnchor);
        ui::tooltip(c"The prompt sits 10 cm in front of the object it names.\nInteraction distance is then used only when nothing is targeted.");
        changed |= ui::slider_float(
            c"Interaction FOV",
            &mut st.xrInteractionFov,
            30.0,
            120.0,
            c"%.1f deg",
        );
        ui::text_wrapped(
            c"Interaction prompts and dialog choices share this panel. It follows only beyond the cone; no delayed catch-up at rest.",
            &[],
        );
    }
    ui::separator();
    let labels: Vec<&core::ffi::CStr> = hud_element_labels().iter().map(|s| s.as_c_str()).collect();
    let mut element = HUD_ELEMENT.load(Relaxed);
    ui::combo(c"Element", &mut element, &labels);
    HUD_ELEMENT.store(element, Relaxed);
    let element = element.clamp(0, hud_layout::COUNT as i32 - 1) as usize;
    if !hud_layout::status()[element].available {
        ui::text_disabled(
            c"Not currently visible in gameplay; settings are still saved.",
            &[],
        );
    }
    // SAFETY: cvr::hud::LayoutSettings, 40 ElementSettings of 20 bytes, held as 200 u32 of the same alignment.
    let elements =
        unsafe { &mut *(st.hudElements.as_mut_ptr() as *mut [ElementSettings; hud_layout::COUNT]) };
    let transform = &mut elements[element];
    changed |= checkbox_int(c"Show element", &mut transform.visible);
    changed |= ui::slider_float(
        c"Horizontal offset",
        &mut transform.x,
        -100.0,
        100.0,
        c"%.1f %%",
    );
    changed |= ui::slider_float(
        c"Vertical offset",
        &mut transform.y,
        -100.0,
        100.0,
        c"%.1f %%",
    );
    changed |= ui::slider_float(c"Size", &mut transform.scale, 0.1, 3.0, c"%.2fx");
    changed |= ui::slider_float(c"Opacity", &mut transform.opacity, 0.0, 1.0, c"%.2f");
    if ui::button(c"Reset element") {
        *transform = ElementSettings::DEFAULT;
        changed = true;
    }
    ui::same_line();
    if ui::button(c"Reset all elements") {
        *elements = [ElementSettings::DEFAULT; hud_layout::COUNT];
        changed = true;
    }
    changed
}

// ---- the live controls: CONTROLS -----------------------------------------------------------------------------------

/// What the CONTROLS section asks of the C++ half.
#[repr(C)]
pub struct ControlsRuntime {
    /// The FBT calibration's step, availability, start and cancel (fbt_calibration.rs).
    calibration_step: extern "C" fn() -> i32,
    calibration_available: extern "C" fn() -> bool,
    start_calibration: extern "C" fn(),
    cancel_calibration: extern "C" fn(),
    /// OpenXRManager::SetWeaponAimEnable.
    set_weapon_aim_enable: extern "C" fn(i32),
}
// SAFETY: the table holds plain functions.
unsafe impl Sync for ControlsRuntime {}
static CONTROLS_RT: ControlsRuntime = ControlsRuntime {
    calibration_step: crate::fbt_calibration::cvr_cpp_fbt_calibration_step,
    calibration_available: crate::fbt_calibration::calibration_available,
    start_calibration: crate::fbt_calibration::start_calibration,
    cancel_calibration: crate::fbt_calibration::cvr_cpp_fbt_cancel_calibration,
    set_weapon_aim_enable: xr::set_weapon_aim_enable,
};
/// The FULL-BODY TRACKING section (formerly cvr::fbt::game::DrawSettingsSection, Fbt/Game/Menu.cpp): the calibration's
/// button for its step (in game only), and the switches, each needing the one before.
fn fbt_settings(rt: &ControlsRuntime) {
    use cvr_settings::fbt_settings::{enabled, set_enabled, ARMS, LEGS, SLIME_JOINTS, SPINE, STICK_STEPS};
    if !ui::collapsing_header(c"FULL-BODY TRACKING", DEFAULT_OPEN) {
        return;
    }
    match (rt.calibration_step)() {
        0 => {
            let available = (rt.calibration_available)();
            ui::begin_disabled(!available);
            if ui::button(c"Calibrate full-body tracking") {
                (rt.start_calibration)();
            }
            ui::tooltip(c"Three steps: look ahead at the horizon line, press both triggers;\nstand straight, arms along the body, look down, press both triggers;\nthen the T-pose on the cross until the countdown ends.\nNeeds the Vive Trackers on the waist and both feet.");
            ui::end_disabled();
            if !available {
                ui::text_colored([1.0, 0.75, 0.2, 1.0], c"Full-body calibration works in game only: load a save first.", &[]);
            }
        }
        1 => {
            if ui::button(c"Step 1: look ahead at the horizon line, then press both triggers (press to cancel)") {
                (rt.cancel_calibration)();
            }
            ui::tooltip(c"Release both triggers, take the pose, then pull both together.");
        }
        2 => {
            if ui::button(c"Step 2: arms down, look down, then press both triggers (press to cancel)") {
                (rt.cancel_calibration)();
            }
            ui::tooltip(c"Release both triggers, take the pose, then pull both together.");
        }
        _ => {
            if ui::button(c"Step 3: face the cross: head on its top, arms straight out along its arms, until the countdown ends (press to keep V's arms)") {
                (rt.cancel_calibration)();
            }
            ui::tooltip(c"Stand facing the cross; the dots turn green on their marks, then the countdown runs.");
        }
    }
    let mut slime_joints = enabled(SLIME_JOINTS);
    if ui::checkbox(c"SlimeVR chest, knees and elbows", &mut slime_joints) {
        set_enabled(SLIME_JOINTS, slime_joints);
    }
    ui::tooltip(c"Use SlimeVR's anatomical joint trackers, assigned Chest, Left/Right Knee and Left/Right Elbow in SteamVR.\nCalibrate with the chest tracker active. Knees require legs; chest requires spine; elbows require arms.\nMissing optional trackers fall back to the normal IK. Physical Vive trackers need different joint offsets.");
    let mut legs = enabled(LEGS);
    if ui::checkbox(c"V's legs follow the trackers", &mut legs) {
        set_enabled(LEGS, legs);
    }
    ui::tooltip(c"V's hips and legs follow your waist and foot trackers (needs a calibration).\nThe spine, head and arms stay as before.");
    ui::begin_disabled(!legs);
    let mut steps = enabled(STICK_STEPS);
    if ui::checkbox(c"Animate feet during stick movement", &mut steps) {
        set_enabled(STICK_STEPS, steps);
    }
    ui::tooltip(c"Adds steps at your in-game walking or running speed. Moving your real feet takes priority.");
    let mut spine = enabled(SPINE);
    if ui::checkbox(c"V's spine and head follow the headset", &mut spine) {
        set_enabled(SPINE, spine);
    }
    ui::tooltip(c"V's spine bends from your hips to your headset, V's eyes on your view (with the legs on).\nThe arms stay as before.");
    ui::begin_disabled(!spine);
    let mut arms = enabled(ARMS);
    if ui::checkbox(c"V's arms follow the controllers", &mut arms) {
        set_enabled(ARMS, arms);
    }
    ui::tooltip(c"V's arms reach your controllers with V's arm length set by the calibration (with the spine on).\nOff: the arms as before.");
    ui::end_disabled();
    ui::end_disabled();
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CvrFaceSettings {
    enabled: u8,
    mouth: u8,
    blink: u8,
    eyes: u8,
    brows: u8,
    port: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct CvrFaceStatus {
    listening: u8,
    hooks: u8,
    bound: u8,
    _pad: u8,
    socket_error: i32,
    save_error: i32,
    fresh: u32,
    mapped: u32,
    packets: u64,
    malformed: u64,
    owner_passes: u64,
    facial_passes: u64,
    writes: u64,
    faults: u64,
    rejected: u64,
}

extern "C" {
    fn cvr_cpp_face_get_settings(out: *mut CvrFaceSettings);
    fn cvr_cpp_face_set_settings(settings: *const CvrFaceSettings);
    fn cvr_cpp_face_get_status(out: *mut CvrFaceStatus);
}

/// The FACE TRACKING section (src/Anim/FaceTracking.cpp): Quest Pro / Steam Link ALT OSC in interactive mirrors.
fn face_tracking_settings() {
    if !ui::collapsing_header(c"FACE TRACKING", 0) {
        return;
    }
    let mut s = CvrFaceSettings::default();
    // SAFETY: plain repr(C) struct filled by src/Anim/FaceTracking.cpp.
    unsafe { cvr_cpp_face_get_settings(&mut s) };
    let mut enabled = s.enabled != 0;
    let mut mouth = s.mouth != 0;
    let mut blink = s.blink != 0;
    let mut eyes = s.eyes != 0;
    let mut brows = s.brows != 0;
    let mut changed = false;
    changed |= ui::checkbox(c"Quest Pro face tracking in mirrors (experimental)", &mut enabled);
    ui::text_wrapped(c"Steam Link ALT OSC. Applies to V in interactive mirrors; story scenes retain their animation.", &[]);
    ui::begin_disabled(!enabled);
    changed |= ui::checkbox(c"Smile and mouth", &mut mouth);
    changed |= ui::checkbox(c"Blink", &mut blink);
    changed |= ui::checkbox(c"Eye direction", &mut eyes);
    changed |= ui::checkbox(c"Eyebrows", &mut brows);
    ui::end_disabled();
    ui::text(c"OSC port: %d (localhost)", &[Arg::I(s.port)]);
    let mut st = CvrFaceStatus::default();
    // SAFETY: plain repr(C) struct filled by src/Anim/FaceTracking.cpp.
    unsafe { cvr_cpp_face_get_status(&mut st) };
    if st.save_error != 0 {
        ui::text_wrapped(c"Settings apply this session, but saving face_tracking.ini failed.", &[]);
    }
    if enabled {
        if st.hooks == 0 {
            ui::text_wrapped(c"Facial adapter unavailable for this game build.", &[]);
        } else if st.socket_error == 10048 || st.socket_error == 10013 {
            ui::text_wrapped(c"OSC port is busy or unavailable. Close the face diagnostic or another listener, or change port in face_tracking.ini.", &[]);
        } else if st.socket_error != 0 {
            ui::text(c"OSC socket error: %d", &[Arg::I(st.socket_error)]);
        } else if st.fresh == 0 {
            ui::text_wrapped(c"Waiting for face data. Enable Steam Link face sharing and ALT OSC output.", &[]);
        } else {
            ui::text(c"Live face channels: %u", &[Arg::U(u64::from(st.fresh))]);
        }
        if st.bound != 0 {
            ui::text(c"V's mirror rig: %u mapped controls", &[Arg::U(u64::from(st.mapped))]);
        } else {
            ui::text_wrapped(c"Open an interactive mirror to connect V's face.", &[]);
        }
    }
    if changed {
        s.enabled = u8::from(enabled);
        s.mouth = u8::from(mouth);
        s.blink = u8::from(blink);
        s.eyes = u8::from(eyes);
        s.brows = u8::from(brows);
        // SAFETY: plain repr(C) struct read by src/Anim/FaceTracking.cpp.
        unsafe { cvr_cpp_face_set_settings(&s) };
    }
}
/// The CONTROLS section's page: `static int page=0;` -- GENERAL, DRIVING, BINDINGS.
static CONTROLS_PAGE: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(0);
/// The hand aim switch: `static bool s_weaponAim = true;` -- the backend's m_weaponAimEnable also starts at 1.
static WEAPON_AIM: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(true);

/// DrawLiveControls' CONTROLS section: its pages -- the driving panel, the bindings, and the general controls:
/// handedness, finger tracking, full-body tracking, the weapon aim, vibration, the menu gesture and the weapon wheel,
/// the XInput merge, holsters, locomotion, swimming and crouch, ladders, turning.
///
/// # Safety
/// `state` is the panel's LiveControlsUiState.
#[no_mangle]
pub unsafe extern "C" fn cvr_draw_live_controls_controls(state: *mut LiveControlsUiState) -> bool {
    // SAFETY: attached at the C++ half's static initialisation.
    let rt = &CONTROLS_RT;
    let mut page = CONTROLS_PAGE.load(Relaxed);
    ui::tabs(
        c"controls-pages",
        &mut page,
        &[c"GENERAL", c"DRIVING", c"BINDINGS"],
    );
    CONTROLS_PAGE.store(page, Relaxed);
    if page == 1 {
        // SAFETY: the caller's snapshot.
        return unsafe { cvr_draw_driving_controls(state) };
    }
    if page == 2 {
        ui::draw_bindings();
        return false;
    }
    // SAFETY: the caller's snapshot.
    let Some(st) = (unsafe { state.as_mut() }) else {
        return false;
    };
    let mut changed = false;
    ui::text_wrapped(
        c"Movement, weapon aiming and physical interaction shortcuts.",
        &[],
    );

    changed |= checkbox_int(c"Left-handed controls", &mut st.xrLeftHanded);
    ui::tooltip(
        c"The two controllers trade roles: the left trigger fires and the right one aims,
the right stick walks and the left one turns, dashes and crouches.
X jumps, Y drops the magazine, A reloads and interacts, B switches weapons,
and the right stick click is the D-pad. Button prompts show these buttons.",
    );
    // How far the controllers trade (Hooks/Handedness.hpp): the triggers and grips always go with the weapon hand.
    if st.xrLeftHanded != 0 {
        changed |= ui::combo_z(
            c"Left-handed bindings",
            &mut st.xrLeftHandedBindings,
            b"Same as right-handed\0Left stick walks, buttons mirrored\0Left stick turns, buttons mirrored\0\0",
        );
        ui::tooltip(
            c"Same as right-handed: the buttons and sticks as right-handed; only the triggers
and grips go with the weapon hand.
Left stick walks: the buttons mirrored (X jumps, A reloads...), the sticks as they were.
Left stick turns: the buttons and the sticks mirrored.",
        );
    }
    ui::separator();
    // Finger tracking from OpenXR hand tracking (Runtimes/FingerGrip.hpp, Anim/HandGestures.hpp).
    if ui::collapsing_header(c"FINGER TRACKING", DEFAULT_OPEN) {
        changed |= checkbox_int(c"Enable finger tracking", &mut st.xrFingerBones);
        ui::tooltip(c"Each of V's fingers follows your own, from hand tracking (finger-tracking gloves, Index controllers).\nTurning it on applies at the next game start. Off: finger poses from the buttons.");
        ui::begin_disabled(st.xrFingerBones == 0);
        changed |= checkbox_int(
            c"Grip input from finger position instead of the sensor",
            &mut st.xrGripFromFingers,
        );
        ui::tooltip(c"The grip is a fist or a thumbs-up, from the fingers' position,\nnot the controller's grip sensor: a relaxed hand never grips.");
        changed |= checkbox_int(c"Enable finger spread", &mut st.xrFingerSpreadOn);
        ui::tooltip(c"V's fingers also spread sideways as yours do.\nOff: the fingers only bend, from the curl.");
        ui::begin_disabled(st.xrFingerSpreadOn == 0);
        changed |= ui::slider_float(c"Finger spread", &mut st.xrFingerSpread, 0.0, 2.0, c"%.2fx");
        ui::tooltip(
            c"V's fingers spread sideways as yours do.\n0: off, the fingers only curl. 1: default.",
        );
        ui::end_disabled();
        ui::end_disabled();
    }

    fbt_settings(rt); // formerly Fbt/Game/Menu.cpp
    face_tracking_settings();

    // Weapon aim: bullets / projectiles fly down the weapon barrel (controller-pointed) instead of the camera
    // crosshair; the RED4ext plugin applies it.
    {
        let mut weapon_aim = WEAPON_AIM.load(Relaxed);
        if ui::checkbox(c"Hand aim  (off = Decoupled VR Head Aim)", &mut weapon_aim) {
            (rt.set_weapon_aim_enable)(weapon_aim as i32);
        }
        WEAPON_AIM.store(weapon_aim, Relaxed);
        ui::tooltip(
            c"ON (Hand Aim): the controller points the weapon and VRIK drives the arms.
OFF (Decoupled VR Head Aim): the WEAPON follows your head instead, the game
keeps owning its position and its ADS animations, and VRIK stands down for
the weapon arm. Either way the shot leaves the real muzzle, for guns and
projectiles alike, and free-look while aiming is preserved.",
        );
        changed |= ui::checkbox(
            c"Weapon Aim laser dot (where the bullet hits)",
            &mut st.xrWeaponLaserDot,
        );
        ui::tooltip(
            c"Red dot projected from the actual weapon muzzle direction through the
game camera -- marks exactly where the bullet will fly.",
        );
    }
    ui::separator();

    let route = &cvr_settings::haptic_route::HAPTIC_ROUTE;
    if cvr_xr::runtime_info::RUNTIME.psvr2() {
        changed |= ui::combo(
            c"PSVR2 haptics output (restart)",
            &mut st.xrPsvr2HapticBackend,
            &[c"OpenXR (standard vibration)", c"Prefer Toolkit (OpenXR fallback)", c"Auto (detect bridge at startup)"],
        );
        ui::text_wrapped(c"Restart the game after changing output. OpenXR: stop the Toolkit bridge. Toolkit: start the bridge before the game; provides advanced triggers and optional audio haptics.", &[]);
        ui::text(
            c"Active output: %s",
            &[Arg::S(if route.toolkit() { c"Toolkit bridge" } else { c"OpenXR" }.as_ptr())],
        );
        if route.pending(true) {
            ui::text_unformatted(c"Saved output will take effect after restarting the game.");
        }
        if !route.bridge_detected() && st.xrPsvr2HapticBackend != 0 {
            ui::text_wrapped(c"No compatible bridge listener detected at startup: using OpenXR. Start bridge BEFORE launching game for advanced haptics.", &[]);
        }
        if route.toolkit() {
            ui::text_wrapped(c"Vibration controls below affect port events. Toolkit audio is controlled separately below.", &[]);
        } else {
            ui::text_wrapped(c"OpenXR output requires working SteamVR haptic bindings. Toolkit-only trigger effects are not available in this mode.", &[]);
        }
    }
    if route.toolkit() {
        toolkit_audio_settings();
    }
    changed |= checkbox_int(c"Controller vibration", &mut st.xrHaptics);
    ui::tooltip(
        c"Haptics: weapon-strength recoil and physical melee swings,
melee block and parry, bullet block and deflect, reaching a belt element,
pulling a grenade pin, and audio-derived driving rumble.
Two-handed gun grip: weaker support-hand pulse, as in our earlier fork.",
    );
    ui::begin_disabled(st.xrHaptics == 0);
    changed |= ui::slider_float(
        c"Vibration strength",
        &mut st.xrHapticScale,
        0.0,
        2.0,
        c"%.2fx",
    );
    if !route.toolkit() {
        changed |= ui::slider_float(c"OpenXR gun/swing/road gain", &mut st.xrOpenXrHapticGain, 0.0, 2.0, c"%.2fx");
    }
    let mut vehicle_audio = st.xrOpenXrVehicleHapticGain > 0.0;
    if ui::checkbox(c"Driving road/engine haptics", &mut vehicle_audio) {
        st.xrOpenXrVehicleHapticGain = if vehicle_audio { 1.0 } else { 0.0 };
        changed = true;
    }
    changed |= ui::slider_float(
        c"Driving road/engine strength",
        &mut st.xrOpenXrVehicleHapticGain,
        0.0,
        2.0,
        c"%.2fx",
    );
    changed |= ui::combo(
        c"Driving audio channels",
        &mut st.xrVehicleAudioChannels,
        &[c"Stereo", c"Stronger channel to both hands", c"Left audio to both hands", c"Right audio to both hands"],
    );
    changed |= ui::checkbox(c"Driving audio only while each hand holds wheel/handlebar", &mut st.xrVehicleAudioRequireGrip);
    ui::text_wrapped(c"Unchecked: road/engine rumble continues with hands off while driving. Uses the active Toolkit or OpenXR output. Toolkit full-game audio above is independent; leave it off if you only want driving rumble.", &[]);
    ui::tooltip(c"Earlier fork's 28-320 Hz road/engine envelope, only while driving.\nDefault output audio (including music/other apps) can contribute. Zero disables vehicle rumble only.");
    // CRASH AND BUMP KNOCKS (r34): read from the car's own motion by the driving mechanic (cvr-ffi mechanics.rs), not
    // from the sound, so they come without the engine's hum and can stay on with the rumble above off.
    let mut vehicle_impact = st.xrVehicleImpactHapticGain > 0.0;
    if ui::checkbox(c"Driving crash and bump haptics", &mut vehicle_impact) {
        st.xrVehicleImpactHapticGain = if vehicle_impact { 1.0 } else { 0.0 };
        changed = true;
    }
    ui::tooltip(c"A knock in both hands for each crash, kerb and landing of the car you drive,\nas hard as the jolt. Read from the car's motion, not its sound: no engine hum.");
    changed |= ui::slider_float(c"Driving crash and bump strength", &mut st.xrVehicleImpactHapticGain, 0.0, 2.0, c"%.2fx");
    if ui::button(c"Test left vibration") {
        // SAFETY: cvr-rig's haptic event under its C name: the belt touch, the left hand.
        unsafe { cvr_haptics_play(1, 1) };
    }
    ui::same_line();
    if ui::button(c"Test right vibration") {
        // SAFETY: as above, the right hand.
        unsafe { cvr_haptics_play(1, 2) };
    }
    ui::end_disabled();
    ui::separator();

    changed |= checkbox_int(c"Open the VR menu with a grip swipe", &mut st.xrMenuGesture);
    ui::tooltip(
        c"Hold the right grip and sweep the hand straight down to open or close the VR menu.
Off: only L3 + R3 (both sticks pressed) opens it.
A hand holding something (the steering wheel, a ladder, an item) never opens it.",
    );
    changed |= checkbox_int(c"VR weapon wheel on a held Y", &mut st.xrVrWeaponWheel);
    ui::tooltip(
        c"Hold Y: a small wheel opens in front of the body and the game keeps running.
Point at a weapon, the arm cyberware, fists, a grenade or a consumable, then let go of Y.
A tap of Y is still the next weapon. Off: the game's own wheel, which slows time.",
    );
    // SCN-01: the scanner follows the eyes, and the right trigger holds its target (the old panel's, without the
    // circle's settings: this build does not show the circle at the target; its keys are kept).
    // SAFETY: the snapshot's scannerGaze member is a cvr_settings::scanner_gaze::Keys (36 bytes, 4-aligned).
    let scan = unsafe { &mut *(st.scannerGaze.as_mut_ptr() as *mut cvr_settings::scanner_gaze::Keys) };
    changed |= checkbox_int(c"Scanner follows eye tracking", &mut scan.gaze);
    ui::tooltip(
        c"While the scanner is open it scans what your eyes look at, not only what is straight ahead.
Needs an eye-tracked headset (OpenXR eye gaze); without a tracked gaze it uses the head as before.",
    );
    if scan.gaze != 0 {
        ui::text_disabled(c"Eye tracking: %s", &[Arg::S(cvr_xr::eye_gaze_fov::gaze_state().text().as_ptr())]);
    }
    ui::begin_disabled(scan.gaze == 0);
    changed |= ui::slider_int(c"Scanner gaze smoothing", &mut scan.smoothing, 0, 100);
    if ui::is_item_hovered_flags(ALLOW_WHEN_DISABLED) {
        ui::set_tooltip(
            c"How steady what the scanner picks is (it follows your eyes with an adaptive filter: no lag when they move,\nsteadier when they rest). 0 = most responsive, 100 = steadiest.",
            &[],
        );
    }
    ui::end_disabled();
    // SCN-01c: the scanner circle's settings (the old panel's, OverlayPanels.cpp 1446-1480): its scale and offsets with
    // the gaze, the port's own circle at the target, and for that circle what it does off-target and how much of the
    // window it cuts out.
    ui::begin_disabled(scan.gaze == 0);
    changed |= ui::slider_int(c"Scanner circle scale", &mut scan.reticle_scale, 50, 200);
    if ui::is_item_hovered_flags(ALLOW_WHEN_DISABLED) {
        ui::set_tooltip(
            c"How far the scanner circle moves for a look, in %%. 100 is the computed amount. If the circle stops short\nof where you look, raise it; if it overshoots, lower it.",
            &[],
        );
    }
    let (mut circle_x, mut circle_y) = (scan.reticle_offset_x as f32 / 10.0, scan.reticle_offset_y as f32 / 10.0);
    if ui::slider_float(c"Scanner circle offset X", &mut circle_x, -15.0, 15.0, c"%.1f deg") {
        scan.reticle_offset_x = (circle_x * 10.0).round() as i32;
        changed = true;
    }
    if ui::is_item_hovered_flags(ALLOW_WHEN_DISABLED) {
        ui::set_tooltip(
            c"Moves where the scanner circle shows, left (negative) or right (positive). With something selected the circle\nsits on it; if it still shows beside it, slide this until it is on it. Only the circle moves: what is scanned does not.",
            &[],
        );
    }
    if ui::slider_float(c"Scanner circle offset Y", &mut circle_y, -15.0, 15.0, c"%.1f deg") {
        scan.reticle_offset_y = (circle_y * 10.0).round() as i32;
        changed = true;
    }
    if ui::is_item_hovered_flags(ALLOW_WHEN_DISABLED) {
        ui::set_tooltip(c"Down (negative) or up (positive).", &[]);
    }
    ui::end_disabled();
    changed |= checkbox_int(c"Port's own scanner circle (at the target's depth)", &mut scan.own_reticle);
    ui::tooltip(
        c"The game's scanner circle is cut out of the flat scanner window and shown on the target itself, at its\ndistance, so it sits on it in both eyes. It is the game's own picture, progress ring and all.\nOff: the game's circle moves inside the scanner window, as before.",
    );
    ui::begin_disabled(scan.own_reticle == 0);
    let mut off_target = (scan.reticle_idle != 0) as i32;
    if ui::combo(c"Scanner circle off-target", &mut off_target, &[c"Hidden", c"Follow gaze"]) {
        scan.reticle_idle = off_target;
        changed = true;
    }
    if ui::is_item_hovered_flags(ALLOW_WHEN_DISABLED) {
        ui::set_tooltip(
            c"Hidden: the circle shows only on a target, locked onto it, and goes when you look away.\nFollow gaze: with no target it follows your eyes.",
            &[],
        );
    }
    changed |= ui::slider_int(c"Scanner circle cut-out size", &mut scan.reticle_size, 50, 200);
    if ui::is_item_hovered_flags(ALLOW_WHEN_DISABLED) {
        ui::set_tooltip(
            c"How much of the scanner window is cut out round the circle, in %%. Raise it if the circle's edge or\nits progress ring is cut off; lower it if a piece of the window around it travels with the circle.\nThe circle keeps its size either way.",
            &[],
        );
    }
    ui::end_disabled();
    changed |= checkbox_int(c"Hold the right trigger to keep the scan", &mut scan.lock);
    ui::tooltip(
        c"While the scanner is open, holding the right trigger keeps the object you are scanning selected,
so you can look at the quickhacks and other panels without losing it; held a moment, it is outlined.
Let go to scan again. A quick pull still only tags the target.",
    );
    ui::separator();

    changed |= checkbox_int(c"Enable VR -> XInput merge", &mut st.xrXInputHook);
    ui::tooltip(
        c"OR the VR controller state into XInput gamepad 0 every poll.
Off = the game only sees a physical pad / nothing.",
    );

    ui::separator();
    ui::text_unformatted(c"Weapon holsters (reach + right grip)");
    changed |= checkbox_int(c"Immersive holsters", &mut st.xrImmersiveHolsters);
    ui::tooltip(
        c"ON  - every equipped weapon hangs on the body where it belongs:
      pistols on the right hip, blades and clubs on the left hip,
      rifles and shotguns over the shoulders, knives on the chest.
      Reach for one and squeeze the grip to draw it (a blade at the
      hip is pulled out along its handle); grip at its place to put it away.
OFF - no weapons on the body, fixed slot per zone:
      over-shoulder = EquipmentSlot1, right hip = Slot2, left hip = Slot3.",
    );

    changed |= checkbox_int(c"Hold the gun by the grip", &mut st.xrWeaponGripHold);
    ui::tooltip(
        c"ON  - a gun stays in the hand only while you hold its grip. Let go and it
      flies from the hand as you moved it -- spinning, falling, bouncing off
      the world -- and goes back to its holster once it lies still or flies
      too far. Squeeze a grip near it, in the air or on the ground, to catch it
      with that hand.
OFF - the gun stays in the hand until you put it away (the grip need not be held).",
    );

    ui::separator();
    ui::text_unformatted(c"Physical reload");
    changed |= checkbox_int(c"Reload highlight", &mut st.xrReloadGlow);
    ui::tooltip(c"On: the gun shows the free hand what it needs - an empty magazine pulses,\nthe place of a removed one stays lit, the bolt or the slide to rack glows.\nOff: no highlight; the reload itself works the same.");
    // RLD-10: how easily a flick shuts a revolver's open cylinder (cvr-ffi reload_parts.rs hatch).
    changed |= slider_int_clamped(
        c"Revolver flick-close sensitivity (%)",
        &mut st.xrRevolverFlickSensitivity,
        cvr_settings::revolver_flick::MIN,
        cvr_settings::revolver_flick::MAX,
    );
    ui::tooltip(
        c"How easily a flick of the gun shuts a revolver's open cylinder.
100 (default): as before the update - a sideways snap across the barrel,
or a quick roll of the wrist about it, shuts it.
Higher: a gentler flick is enough. Lower: it takes a harder one.",
    );

    ui::separator();
    ui::text_unformatted(c"Locomotion direction");
    let mut analog_movement = st.xrMovementSpeedMode == 1;
    if ui::checkbox(c"Analog movement", &mut analog_movement) {
        st.xrMovementSpeedMode = analog_movement as i32;
        changed = true;
    }
    ui::tooltip(c"On: speed follows left-stick travel. Off: the current fixed-speed movement (default).\nVehicle controls keep their existing response.");
    ui::begin_disabled(!analog_movement);
    let mut left_deadzone = (st.xrLeftStickDeadzone * 100.0 + 0.5) as i32;
    let mut right_deadzone = (st.xrRightStickDeadzone * 100.0 + 0.5) as i32;
    let mut full_input = (st.xrMaxInputThreshold * 100.0 + 0.5) as i32;
    if ui::slider_int_fmt(c"Left stick deadzone", &mut left_deadzone, 0, 30, c"%d%%") {
        st.xrLeftStickDeadzone = left_deadzone as f32 * 0.01;
        changed = true;
    }
    if ui::slider_int_fmt(c"Right stick deadzone", &mut right_deadzone, 0, 30, c"%d%%") {
        st.xrRightStickDeadzone = right_deadzone as f32 * 0.01;
        changed = true;
    }
    if ui::slider_int_fmt(c"Full input threshold", &mut full_input, 80, 100, c"%d%%") {
        st.xrMaxInputThreshold = full_input as f32 * 0.01;
        changed = true;
    }
    ui::tooltip(c"Raw travel that produces full analog input and activates sprint, dash and crouch.\nThe usable travel between the deadzone and this threshold maps to 0-100%%.");
    ui::end_disabled();
    // How the sprint starts (Hooks/XInput.cpp, the sprint gesture).
    changed |= ui::combo_z(
        c"Sprint",
        &mut st.xrSprintMode,
        b"Hold the left stick forward\0Click the left stick\0\0",
    );
    ui::tooltip(
        c"Hold the left stick forward: the stick held at the stop for a moment sprints (default).
Click the left stick: a click sprints until the stick is let go.",
    );
    // INP-02: the D-pad from the sticks (cvr-xr input.rs dpad_chord), for controllers without a D-pad of their own.
    changed |= checkbox_int(c"Left stick click + right stick = D-pad", &mut st.xrStickDpadChord);
    ui::tooltip(
        c"On: hold the left stick in and push the right stick to press the D-pad,
for controllers without one.
Off: the right stick keeps turning while the left stick is held in (default).
A controller's own D-pad, like the Steam Frame's, works either way.",
    );
    let mut move_source = st.xrMovementSource;
    if !(0..=3).contains(&move_source) {
        move_source = (st.xrMovementControl != 0) as i32;
    }
    if ui::combo(
        c"Move source",
        &mut move_source,
        &[c"Game (camera)", c"HMD (head)", c"Left hand", c"Right hand"],
    ) {
        st.xrMovementSource = move_source;
        st.xrMovementControl = (move_source != 0) as i32;
        changed = true;
    }
    ui::tooltip(
        c"Game     - left stick walks the way the camera faces (vanilla).
HMD      - left stick walks the way the headset faces.
Left/Right hand - walks the way the chosen controller points.
Vehicles always keep game heading.",
    );

    ui::separator();
    changed |= checkbox_int(c"Breaststroke swimming", &mut st.xrBreaststrokeSwim);
    changed |= checkbox_int(c"Physical crouch", &mut st.xrPhysicalCrouch);
    let mut crouch_cm = st.xrPhysicalCrouchDepth * 100.0;
    if ui::ui_slider_float(
        c"Physical crouch depth",
        &mut crouch_cm,
        15.0,
        55.0,
        c"%.0f cm",
    ) {
        st.xrPhysicalCrouchDepth = crouch_cm * 0.01;
        changed = true;
    }
    ui::tooltip(c"Height loss after the measured lean. Standing back up releases physical crouch.");
    // As in C++: the swimming tooltip follows the crouch depth's and replaces it.
    ui::tooltip(
        c"In water: reach forward with both hands, sweep out and pull back.
Movement begins during the pull. Gentle strokes swim normally; fast pulls boost.
Swim where the headset points, including up/down; no stick needed.
To rise, raise separated hands to chest level and push both down.
Repeat strokes to keep moving. Pull the left stick back to stop.",
    );
    ui::separator();
    changed |= checkbox_int(c"Ladder grip climbing", &mut st.xrLadderGripClimb);
    ui::tooltip(
        c"Grip a side rail or rung. Pull the hand down to climb up,
or move it up to climb down. Release to stop. Native pelvis and legs stay on the ladder.",
    );
    changed |= checkbox_int(c"Auto finish near ladder top", &mut st.xrLadderAutoFinish);
    ui::tooltip(
        c"After an upward pull near the top, finish climbing even when grips are released.
Move the stick or push a held hand upward to cancel.",
    );
    if st.xrLadderAutoFinish != 0 {
        changed |= ui::slider_float(
            c"Ladder finish distance",
            &mut st.xrLadderFinishDistance,
            0.2,
            1.2,
            c"%.2f m",
        );
    }
    ui::separator();
    ui::text_unformatted(c"Turning (right stick)");
    changed |= checkbox_int(c"Snap turn", &mut st.xrSnapTurn);
    ui::tooltip(
        c"Convert the right-stick X axis into discrete snap pulses
instead of smooth rotation. Helps with motion sickness.",
    );
    if st.xrSnapTurn != 0 {
        changed |= ui::slider_float(
            c"Snap angle",
            &mut st.xrSnapTurnAngleDeg,
            10.0,
            90.0,
            c"%.0f deg",
        );
    }
    // MEL-01 (r71): physical melee force's switches (this session only)
    draw_physical_melee();
    // MNT-01 / MNT-02 (r74), MNT-03 / MNT-04 (r75): the Mantis Blades' length and hinges by the arm's reach, the block,
    // finger tracking on their hands (this session only)
    draw_mantis_blades();
    changed
}

// ---- the live controls: STEREO, AVATAR and the panel ---------------------------------------------------------------

extern "C" {
    /// ImGuiOverlay.cpp: 1 skips the overlay's submission when nothing is drawn.
    static mut CyberpunkVR_OverlaySkipEmpty: i32;
    /// Stereo/EngineStereo.cpp: the mono switch and the eyes-take-turns switch, as the live controls set them.
    static mut CyberpunkVR_MonoMode: i32;
    static mut CyberpunkVR_Afw: i32;
    /// Hooks/Reflex: the mode the game's options block was last given; -2 before the first.
    fn cvr_reflex_get_applied_mode() -> i32;
}
fn log(text: &str) {
    cvr_host::log::write(text);
}
/// cvr::engine_stereo::RestartPending: the running launch does not match the switches -- engine stereo, the way out
/// of a mono launch, eyes taking turns on or off need a restart.
fn restart_pending() -> bool {
    let afw = g!(CyberpunkVR_Afw) != 0;
    if afw != crate::afw::cvr_afw_launch() {
        return true;
    }
    if afw {
        return false;
    }
    let mono = g!(CyberpunkVR_MonoMode);
    ((crate::engine_stereo::cvr_engine_stereo_requested() && mono == 0)
        != crate::engine_stereo::cvr_engine_stereo_enabled())
        || (crate::engine_stereo::cvr_engine_stereo_mono_launch() && mono == 0)
}

/// DrawLiveControls' STEREO section: performance -- the empty-overlay pacing, NVIDIA Reflex, the FPS cap; the stereo
/// view -- mono, OSR / AFW and their statistics, the FOV control, prediction, separation, world and IPD scale, frame
/// reuse, the asymmetric projection; then the stereo panel.
fn draw_live_controls_stereo(st: &mut LiveControlsUiState) -> bool {
    let mut changed = false;
    crate::neural_render::draw_controls();
    if ui::collapsing_header(c"PERFORMANCE", DEFAULT_OPEN) {
        let mut stable_empty_pacing = g!(CyberpunkVR_OverlaySkipEmpty) == 0;
        if ui::checkbox(
            c"Stable pacing with no overlay graphics",
            &mut stable_empty_pacing,
        ) {
            s!(
                CyberpunkVR_OverlaySkipEmpty,
                if stable_empty_pacing { 0 } else { 1 }
            );
            let line = cvr_crt::format(
                c"[pacing] stable empty-overlay pacing=%d (skipEmpty=%d)\n",
                &[
                    Arg::I(stable_empty_pacing as i32),
                    Arg::I(g!(CyberpunkVR_OverlaySkipEmpty)),
                ],
            );
            log(&line.to_string_lossy());
        }
        ui::tooltip(
            c"Keep the previous-overlay fence pacing even when no overlay is drawn.
May improve headset delivery when mounting or holstering. Adds a small
empty command submission. Uncheck for upstream behavior; resets ON at launch.",
        );

        let mut reflex = st.nvidiaReflex + 1;
        if ui::combo_z(
            c"NVIDIA Reflex",
            &mut reflex,
            b"Game setting\0Off (higher FPS)\0On (lower latency)\0On + Boost\0\0",
        ) {
            st.nvidiaReflex = reflex - 1;
            changed = true;
        }
        ui::text_wrapped(
            c"Off can improve GPU utilization and FPS, but may increase input latency.",
            &[],
        );
        // SAFETY: a plain query.
        let applied = unsafe { cvr_reflex_get_applied_mode() };
        let applied_name = match applied {
            0 => c"Off",
            1 => c"On",
            2 => c"On + Boost",
            _ => c"Waiting for renderer",
        };
        ui::text_disabled(c"Applied: %s", &[Arg::S(applied_name.as_ptr())]);
        changed |= checkbox_int(c"Limit FPS to the headset refresh rate", &mut st.fpsCap);
        ui::tooltip(
            c"Frames above the headset's refresh rate are never shown: they only load the GPU
and make the picture stutter now and then. Off lets the game run free.",
        );
    }
    if ui::collapsing_header(c"STEREO VIEW", DEFAULT_OPEN) {
        changed |= checkbox_int(c"Mono mode", &mut st.monoMode);
        ui::tooltip(
            c"One picture for both eyes, drawn once from the centre of the head:
no depth, the most frames. Engine stereo and the second view are off.",
        );
        // OSR and AFW (the eyes in turn) are no longer offered here (2026-11-24): their ini keys, xr_osr and xr_afw,
        // still start them for development; the launch's state is shown while one runs.
        if crate::afw::cvr_afw_launch() {
            let source = if crate::afw::cvr_afw_uses_osr() { c"OSR" } else { c"AFW" };
            ui::text_disabled(c"%s on from the ini (xr_osr / xr_afw)", &[Arg::S(source.as_ptr())]);
        }
        // Engine stereo is sized into the window at start-up and a launch in mono has no second view, so those
        // directions wait for the next launch (Stereo/EngineStereo.hpp ApplyMonoMode, RestartPending).
        if restart_pending() {
            ui::text_colored([1.0, 0.8, 0.35, 1.0], c"Restart the game to apply", &[]);
        }
        // SAFETY: the caller's snapshot.
        changed |= unsafe { cvr_draw_fov_control(st) };
        changed |= ui::slider_float(
            c"Motion prediction (ms)",
            &mut st.xrMotionPredictMs,
            0.0,
            60.0,
            c"%.1f ms",
        );
        ui::tooltip(
            c"Forward-predicts the head pose by this many ms using head
velocity, hiding render-to-photon latency. 0 = off.
Tune up until motion feels responsive without overshoot.",
        );
        changed |= ui::slider_float(
            c"Stereo separation x",
            &mut st.xrStereoScale,
            0.25,
            5.0,
            c"%.2fx",
        );
        ui::tooltip(
            c"Personal fine-tune on the auto IPD. 1.0 = calibrated natural
separation, auto-scaled to the headset's runtime IPD. Nudge
0.8-1.2 for taste; crank to 3-5x to exaggerate depth and make
the eye alternation obvious on the flat monitor for testing.",
        );
        // World scale and the honest IPD.
        changed |= ui::slider_float(c"World scale", &mut st.xrWorldScale, 0.20, 3.0, c"%.2f");
        ui::tooltip(
            c"Scales eye separation AND head translation together.
Lower it (e.g. 0.8) to make the world look
BIGGER / yourself smaller; raise to shrink the world. Use this if V
and NPCs feel too large.",
        );
        changed |= ui::slider_float(c"IPD scale", &mut st.xrIpdScale, 0.50, 2.0, c"%.2fx");
        ui::tooltip(
            c"Eye-separation multiplier on the runtime IPD. 1.0 = the neutral
baseline (+-0.033 m on a typical headset).
Affects stereo depth (diorama vs giant), NOT the monocular size.",
        );
        let mut reuse_last_frame = st.xrReuseLastFrame != 0;
        if ui::checkbox(c"Reuse last clean frame", &mut reuse_last_frame) {
            st.xrReuseLastFrame = reuse_last_frame as i32;
            changed = true;
        }
        ui::tooltip(
            c"On stale ticks, re-submit the last clean captured eye and let
the compositor reproject it, instead of warping stale content
again. May lower submit rate
toward the capture rate. Off = always warp the stale eye.",
        );
        // The "Pose pair-lock" checkbox is gone: it toggled a freeze that only meant something under AER's one-camera
        // eye alternation. The ini key still round-trips so old files load.
        changed |= checkbox_int(c"Asymmetric projection", &mut st.xrAsymProjection);
        ui::tooltip(
            c"ON: each eye renders exactly its own off-centre lens window
(more of the panel used, square pixels).
OFF: the symmetric frustum sized to the widest half-angle.",
        );
    }

    draw_shader_fix_tests();
    cvr_draw_stereo_controls();
    changed
}

fn draw_shader_fix_tests() {
    use crate::shader_patches as sp;
    const ABOUT: [&str; 17] = [
        "Fog",
        "Screen-space reflections",
        "Ambient occlusion (contact shadows)",
        "Particles facing each eye",
        "Exposure",
        "Shadows",
        "View direction",
        "Screen effects",
        "Reflections and lights seen from each eye",
        "Puddles and other per-eye passes",
        "Bloom",
        "Particle lighting",
        "Which lights each eye gets (light culling)",
        "Distant lights",
        "Which reflection probes each eye gets",
        "Ray-traced reflections",
        "Tiled lights, second form",
    ];
    static LAST_BINDS: Mutex<[u64; 17]> = Mutex::new([0; 17]);
    if !ui::collapsing_header(c"PER-EYE SHADER FIXES (TEST)", 0) {
        return;
    }
    ui::text_wrapped(
        c"Each line is one of the port's fixes that draw a pass from each eye. Turn one off while looking at
the problem: if it changes, that pass is the one. \"in use\" means the game drew with it in the last frame.
Not saved: the next launch turns them all on again.",
        &[],
    );
    let mut last = LAST_BINDS.lock().unwrap_or_else(|p| p.into_inner());
    for group in 0..sp::group_count().min(ABOUT.len()) {
        let state = sp::group_state(group);
        if state.loaded == 0 {
            continue;
        }
        let in_use = state.binds > last[group];
        last[group] = state.binds;
        let mut on = state.enabled;
        let label = format!("{} ({})##twin{group}", ABOUT[group], sp::group_folder(group));
        if ui::checkbox_str(&label, &mut on) {
            sp::set_group_enabled(group, on);
        }
        ui::same_line();
        let line = std::ffi::CString::new(format!(
            "{} files, {} made, {} failed{}",
            state.loaded,
            state.built,
            state.failed,
            if in_use { ", in use" } else { "" }
        ))
        .unwrap_or_default();
        ui::text_disabled(c"%s", &[Arg::S(line.as_ptr())]);
    }
}

/// MEL-01 (r71): PHYSICAL MELEE -- what a VR melee stroke does follows how hard it is (cvr_settings::melee_force; the
/// mechanics in cvr-ffi's mechanics/melee_force.rs). Not saved: each launch has them all on at their defaults.
fn draw_physical_melee() {
    use cvr_settings::melee_force as mf;
    if !ui::collapsing_header(c"PHYSICAL MELEE", DEFAULT_OPEN) {
        return;
    }
    ui::text_wrapped(
        c"Your melee weapon stops on bodies (a fast swing carries through), the part you hit reacts, the hit counts
where the weapon crossed, and how hard you swing decides what it does. Turn a line off to get that part back
as it was. Saved as you change it, in cyberpunkvrport\\config\\physical_melee.ini (MEL-14).",
        &[],
    );
    let mut on = mf::collide_on();
    if ui::checkbox_str("Weapons stop on bodies (MEL-02)##mel02collide", &mut on) {
        mf::set_collide(on);
    }
    ui::tooltip(
        c"A club, a hammer or a blade stops on a person's body as your empty hand does, and the hit lands there.
A blade thrust tip first at the strike speed or faster still goes in, so stabbing and a lodged blade
work as before; a slower push stops on the body (MEL-12). Off: the weapon passes through bodies, as before.",
    );
    let collide = on;
    ui::begin_disabled(!collide);
    let mut on = mf::pass_on();
    if ui::checkbox_str("Fast swings carry through (MEL-02)##mel02pass", &mut on) {
        mf::set_pass(on);
    }
    ui::tooltip(
        c"A swing at the carry-through speed or faster catches on the body for a split second
(90 ms at that speed, 40 ms at twice it), then goes on through. A slower one stops there.
Off: every swing stops on the body.",
    );
    ui::begin_disabled(!on);
    let mut pass = mf::pass_speed();
    if ui::slider_float(c"Carry-through speed##mel02passspeed", &mut pass, mf::PASS_SPEED_MIN, mf::PASS_SPEED_MAX, c"%.1f m/s") {
        mf::set_pass_speed(pass);
    }
    ui::tooltip(c"How fast your hand must move for a swing to carry through a body. Lower: more swings go through.");
    ui::end_disabled();
    let mut solid = mf::people_solid_on();
    if ui::checkbox_str("Bodies solid to your melee weapon (MEL-11)##mel11solid", &mut solid) {
        mf::set_people_solid(solid);
    }
    ui::tooltip(
        c"The people near your hands are solid while a melee weapon is in hand, so the weapon (and your hand)
stops on their bodies. Before r76 they were left out with a melee weapon, and it went through.
Off: left out again, as before.",
    );
    ui::end_disabled();
    let mut on = mf::strike_on();
    if ui::checkbox_str("A touch is not a strike (MEL-05)##mel05strike", &mut on) {
        mf::set_strike(on);
    }
    ui::tooltip(
        c"Touching or leaning a weapon on someone does not attack them: a stroke strikes only
at the strike speed or faster. Off: any contact while moving strikes, as before.",
    );
    ui::begin_disabled(!on);
    let mut least = mf::strike_speed();
    if ui::slider_float(c"Strike speed##mel05speed", &mut least, mf::STRIKE_SPEED_MIN, mf::STRIKE_SPEED_MAX, c"%.1f m/s") {
        mf::set_strike_speed(least);
    }
    ui::tooltip(c"The least speed of a stroke that attacks. A deliberate swing begins at 3 m/s; a light tap is under 1.");
    ui::end_disabled();
    let mut arm = mf::arm_strike_on();
    if ui::checkbox_str("Strikes follow your arm, not the blade tip (MEL-12)##mel12arm", &mut arm) {
        mf::set_arm_strike(arm);
    }
    ui::tooltip(
        c"A short stroke against a body strikes only when your hand itself moves at the strike speed:
turning the wrist swings a katana's tip fast and no longer strikes. A blade pushed tip first
slower than the strike speed stops on the body instead of stabbing in.
Off: the blade tip's speed decides, and a push from 0.8 m/s stabs, as before.",
    );
    let mut downed = mf::downed_on();
    if ui::checkbox_str("Strike enemies on the ground (MEL-16)##mel16downed", &mut downed) {
        mf::set_downed(downed);
    }
    ui::tooltip(
        c"A downed enemy who is not dead yet (defeated, knocked out or incapacitated) is struck
like one standing, so you can finish them. Off: a stroke only pushes their body, as before.",
    );
    let mut corpses = mf::corpses_on();
    if ui::checkbox_str("Strike dead bodies (MEL-17)##mel17corpses", &mut corpses) {
        mf::set_corpses(corpses);
    }
    ui::tooltip(
        c"A stroke on a dead body strikes it: the game takes the hit without damage (its blood, and a
blade's cut can take a limb), with the hit's sound and pulse, and with \"Bodies solid to your
melee weapon\" on, the dead bodies near are solid to it as the living are (none while a hand
carries something). Off: a stroke goes through a dead body and only pushes it, as before.",
    );
    let mut steady = mf::corpse_steady_on();
    if ui::checkbox_str("Steady against dead bodies (MEL-21)##mel21steady", &mut steady) {
        mf::set_corpse_steady(steady);
    }
    ui::tooltip(
        c"Pressing a blade into a body no longer shakes you: a Mantis blade keeps its full length
while it touches a body, a hand is not snapped back to your controller where its weapon
would be inside someone, and you are not pushed off a dead body.
Off: as in r80.",
    );
    let mut mantis = mf::mantis_collide_on();
    if ui::checkbox_str("Mantis Blades stop on bodies (MEL-18)##mel18mantis", &mut mantis) {
        mf::set_mantis_collide(mantis);
    }
    ui::tooltip(
        c"The Mantis Blades follow the melee weapon's rules: each blade stops on a body when moved slowly,
a fast stroke is caught a moment and carries through (the carry-through speed above), a slow push
tip first stops and a stab from the strike speed goes in, and the strike is made where your hand
is. Both blades at once, each on its own. The blades never stop on your other hand.
Off: the blades go through bodies as before (the hits are struck the same).",
    );
    ui::begin_disabled(!mantis);
    let mut hold = mf::mantis_hold_on();
    if ui::checkbox_str("Mantis Blades never pass through bodies (MEL-23)##mel23hold", &mut hold) {
        mf::set_mantis_hold(hold);
    }
    ui::tooltip(
        c"A Mantis blade stops on a body at any speed, a fast or sideways swipe too: it no longer
carries through (the katana still does), and its hand's collision follows the blade as it
turns. The hit is struck where it meets the body. Off: fast strokes carry through, as in r80.",
    );
    ui::end_disabled();
    let mut tip = mf::mantis_tip() * 100.0;
    if ui::slider_float(c"Mantis blade tip (MEL-24)##mel24tip", &mut tip, mf::MANTIS_TIP_MIN * 100.0, mf::MANTIS_TIP_MAX * 100.0, c"%.0f cm") {
        mf::set_mantis_tip(tip / 100.0);
    }
    ui::tooltip(
        c"Each Mantis blade meets bodies and strikes as its meshes measure, its housing and the whole
blade to its visible tip. This reaches further past the tip. 0: the tip itself.",
    );
    let mut pad = mf::mantis_pad() * 100.0;
    if ui::slider_float(c"Mantis blade padding (MEL-24)##mel24pad", &mut pad, mf::MANTIS_PAD_MIN * 100.0, mf::MANTIS_PAD_MAX * 100.0, c"%.1f cm") {
        mf::set_mantis_pad(pad / 100.0);
    }
    ui::tooltip(
        c"Makes each Mantis blade's hit boxes this much bigger than the blade on every side. 0: the
blade as measured (3 cm thick at the housing, 1.6 cm beyond it).",
    );
    let mut on = mf::along_on();
    if ui::checkbox_str("Stagger goes along the blow (MEL-06)##mel06along", &mut on) {
        mf::set_along(on);
    }
    ui::tooltip(
        c"A blow from someone's left staggers them to their right, and the other way round,
whatever step of the combo the swing was. Off: the game picks the side from the combo step, as before.",
    );
    let mut on = mf::flinch_on();
    if ui::checkbox_str("Struck body part reacts (MEL-03)##mel03flinch", &mut on) {
        mf::set_flinch(on);
    }
    ui::tooltip(
        c"The arm, leg, head or chest you hit is knocked along your swing and comes back,
further the harder the blow, on top of the enemy's own reaction.
Off: only the game's reaction animation, as before.",
    );
    ui::begin_disabled(!on);
    let mut flinch = mf::flinch_scale();
    if ui::slider_float(c"Body reaction strength##mel03scale", &mut flinch, mf::FLINCH_MIN, mf::FLINCH_MAX, c"%.2fx") {
        mf::set_flinch_scale(flinch);
    }
    ui::tooltip(c"At 1: an arm moves up to 20 cm, the head or chest 11 cm, a leg 8 cm, for the hardest blows.");
    ui::end_disabled();
    let mut on = mf::nudge_on();
    if ui::checkbox_str("Pressing a weapon on someone moves them (MEL-25)##mel25nudge", &mut on) {
        mf::set_nudge(on);
    }
    ui::tooltip(
        c"A weapon or a Mantis blade held against a living enemy moves the part it presses, the way you
press: their head, an arm or a leg follows it, the chest a little. Let go, it eases back.
Needs \"Weapons stop on bodies\". Off: they stand still under it, as before.",
    );
    ui::begin_disabled(!on);
    let mut nudge = mf::nudge_scale();
    if ui::slider_float(c"Pressed body part strength##mel25scale", &mut nudge, mf::NUDGE_MIN, mf::NUDGE_MAX, c"%.2fx") {
        mf::set_nudge_scale(nudge);
    }
    ui::tooltip(c"At 1: the head moves up to 15 cm, an arm 25 cm, a leg 10 cm, the chest 7 cm.");
    ui::end_disabled();
    let mut on = mf::accurate_on();
    if ui::checkbox_str("Hit lands where the weapon crossed (MEL-04)##mel04accurate", &mut on) {
        mf::set_accurate(on);
    }
    ui::tooltip(
        c"A club's or a fist's hit counts on the body part it actually crossed (head, arm, leg or torso),
so its damage, the reaction and any wound go there. Armor in front still counts.
Off: the game picks the part from everything near the blow, as before.",
    );
    let mut on = mf::damage_on();
    if ui::checkbox_str("Damage follows swing speed (MEL-01)##mel01damage", &mut on) {
        mf::set_damage(on);
    }
    ui::tooltip(
        c"A tap does a quarter of the weapon's damage, a full swing the weapon's own,
a very hard swing up to 1.6 times. Off: full damage at any speed, 1.5 times for a fast swing.",
    );
    ui::begin_disabled(!on);
    let mut full = mf::full_speed();
    if ui::slider_float(c"Full-damage swing speed##mel01full", &mut full, mf::FULL_SPEED_MIN, mf::FULL_SPEED_MAX, c"%.1f m/s") {
        mf::set_full_speed(full);
    }
    ui::tooltip(c"The swing speed that does the weapon's full damage. A swing begins at 3 m/s.");
    ui::end_disabled();
    let mut on = mf::reaction_on();
    if ui::checkbox_str("Reactions follow swing force (MEL-01)##mel01reaction", &mut on) {
        mf::set_reaction(on);
    }
    ui::tooltip(
        c"A blow's force is its speed times the weapon's weight, more with both hands:
a light blow makes them flinch, a harder one hits, then staggers, then knocks down.
A hammer or Gorilla Arms gets there sooner than a knife. The game's own limits stay:
bosses, big enemies, blocks, dodges and its cooldowns. Off: the game's reaction, as before.",
    );
    ui::begin_disabled(!on);
    let mut stagger = mf::stagger_force();
    if ui::slider_float(c"Force to stagger##mel01stagger", &mut stagger, mf::STAGGER_MIN, mf::STAGGER_MAX, c"%.1f") {
        mf::set_stagger_force(stagger);
    }
    ui::tooltip(
        c"Lower: enemies stagger and fall from softer blows. A knockdown takes 1.6 times this force.
A katana at 5 m/s has a force of 5, a knife 3.5, a hammer 9.",
    );
    ui::end_disabled();
    let mut on = mf::push_on();
    if ui::checkbox_str("Bodies pushed by the blow (MEL-01)##mel01push", &mut on) {
        mf::set_push(on);
    }
    ui::tooltip(
        c"A blow that kills sends the body along your swing, a very hard one throws it down.
A swing through a body on the ground (a corpse, someone knocked down) moves it.
A blow pushes once: your swing going on through the body it just took down adds nothing (MEL-10).",
    );
    ui::begin_disabled(!on);
    let mut scale = mf::push_scale();
    if ui::slider_float(c"Push strength##mel01pushscale", &mut scale, mf::PUSH_MIN, mf::PUSH_MAX, c"%.2fx") {
        mf::set_push_scale(scale);
    }
    ui::tooltip(
        c"0.25 (the start since r77, MEL-15) throws a body about a quarter as far as 0.50 did,
and 0.50 (the start since r73) throws a body about a quarter as far as 1.00 did:
a body's travel grows with the square of the push. Lower it for less, raise it for more.",
    );
    ui::end_disabled();
    let mut on = mf::pulse_on();
    if ui::checkbox_str("Hit vibration follows force (MEL-01)##mel01pulse", &mut on) {
        mf::set_pulse(on);
    }
    ui::tooltip(
        c"Every melee hit vibrates the hands that swung, stronger and longer the harder it was.
Off: only a blade's hit vibrates, the same for every hit.",
    );
    ui::begin_disabled(!on);
    let mut strength = mf::pulse_strength();
    if ui::slider_float(c"Hit vibration strength (MEL-09)##mel09pulse", &mut strength, mf::PULSE_STRENGTH_MIN, mf::PULSE_STRENGTH_MAX, c"%.2fx") {
        mf::set_pulse_strength(strength);
    }
    ui::tooltip(
        c"How strong and how long a hit's vibration is. At 1: a light hit 0.63 for 80 ms, a hard one
at full strength for up to 180 ms. 2 makes it stronger and half again as long; 0.5 weaker and shorter.",
    );
    ui::end_disabled();
    let mut on = mf::by_person_on();
    if ui::checkbox_str("Every hit heard and felt (MEL-08)##mel08person", &mut on) {
        mf::set_by_person(on);
    }
    ui::tooltip(
        c"A hit the game reports with its attack as another object, or on a second person your swing met,
still finds your swing, so its sound, vibration, reaction and push happen. Off: such hits are silent, as before.",
    );
    let mut loud = mf::game_sound_loud_on();
    if ui::checkbox_str("Game's hit sound louder (MEL-09)##mel09loud", &mut loud) {
        mf::set_game_sound_loud(loud);
    }
    ui::tooltip(
        c"The game's own hit sound (the one every landed hit plays) is played a second time on you,
so it stands out over the fight. Off: once, on the person you hit, as before.",
    );
    let mut game = mf::game_sounds_on();
    if ui::checkbox_str("Game's own melee sounds at your volume (MEL-13)##mel13game", &mut game) {
        mf::set_game_sounds(game);
    }
    ui::tooltip(
        c"The game's own swing whooshes and weapon impacts (a katana's flesh hit, a blunt hit, a fist's, the Mantis Blades'),
taken from the game's sound files, played by the port at the volumes below: a swing at the swing volume,
a hit that lands at the hit volume, louder the harder the blow. Off: the game plays its swings as before
and a hit adds no impact of its own.",
    );
    ui::begin_disabled(!game);
    let mut swing = mf::swing_volume();
    if ui::slider_float(c"Swing sound volume (MEL-13)##mel13swing", &mut swing, mf::SWING_VOLUME_MIN, mf::SWING_VOLUME_MAX, c"%.2f") {
        mf::set_swing_volume(swing);
    }
    ui::tooltip(c"The whoosh of a swing: 1 is the game's own level, up to 4 times it; 0 silences it.");
    let found = match mf::game_files() {
        Some((events, files)) => format!("The game's sounds: {events} sounds in {files} files."),
        None => String::from("The game's sounds: not looked at yet."),
    };
    let found = std::ffi::CString::new(found).unwrap_or_default();
    ui::text_disabled(c"%s", &[Arg::S(found.as_ptr())]);
    ui::end_disabled();
    let mut on = mf::hit_sounds_on();
    if ui::checkbox_str("Hit sounds (MEL-07)##mel07sounds", &mut on) {
        mf::set_hit_sounds(on);
    }
    ui::tooltip(
        c"A hit that lands plays its own sound: a blade or a blunt weapon, on flesh or on metal (robots, drones, mechs),
louder the harder the blow. A swing through the air or a blocked one does not. The sounds are the files in
cyberpunkvrport\\lua\\CyberpunkVRPort_MeleeSounds: blade_flesh, blade_metal, blunt_flesh, blunt_metal (.mp3, .ogg or .wav).",
    );
    ui::begin_disabled(!on);
    let mut volume = mf::hit_volume();
    if ui::slider_float(c"Hit sound volume##mel07volume", &mut volume, mf::HIT_VOLUME_MIN, mf::HIT_VOLUME_MAX, c"%.2f") {
        mf::set_hit_volume(volume);
    }
    ui::tooltip(
        c"Your sound files' loudness: 1 is the file's own level, 2 twice it (MEL-09). A tap plays at half.
Up to 4 (MEL-13), and the game's own hit sounds follow it too.",
    );
    if ui::button(c"Look for the sound files again##mel07rescan") {
        mf::ask_rescan();
    }
    ui::same_line();
    if ui::button(c"Back to the defaults (MEL-14)##mel14defaults") {
        mf::reset_defaults();
    }
    let files = match mf::slot_files() {
        Some(counts) => {
            let found: Vec<String> = mf::HIT_SLOTS.iter().zip(counts).map(|(n, c)| format!("{n} {}", if c == 0 { "none".to_string() } else { c.to_string() })).collect();
            format!("Sound files: {}.", found.join(", "))
        }
        None => String::from("Sound files: not looked at yet."),
    };
    let files = std::ffi::CString::new(files).unwrap_or_default();
    ui::text_disabled(c"%s", &[Arg::S(files.as_ptr())]);
    ui::end_disabled();
    let (hits, pushes) = mf::counts();
    let line = match mf::last_hit() {
        Some(h) => {
            let weapon = h.weapon.trim_start_matches("Wea_").trim_start_matches("Cyb_");
            let damage = if h.damage > 0.0 { format!("damage x{:.2}", h.damage) } else { String::from("damage as before") };
            let push = if h.push > 0.0 { format!(", pushed {:.0}", h.push) } else { String::new() };
            format!(
                "Last hit: {} at {:.1} m/s{}, force {:.1}, {damage}, asked {}, the game gave {}{push}. This session: {hits} hits, {pushes} pushes.",
                if weapon.is_empty() { "melee" } else { weapon },
                h.speed,
                if h.two_hands { " with both hands" } else { "" },
                h.force,
                mf::level_name(h.asked),
                if h.given >= 0 { mf::level_name(h.given) } else { "another reaction" }
            )
        }
        None => format!("No melee hit yet this session ({pushes} pushes)."),
    };
    let line = std::ffi::CString::new(line).unwrap_or_default();
    ui::text_disabled(c"%s", &[Arg::S(line.as_ptr())]);
    // MEL-02 / MEL-03: the last stroke against a body, and the last part pushed
    let mut more = String::new();
    if let Some(c) = mf::last_contact() {
        more = if c.carried {
            format!("Last contact: {:.1} m/s, caught {:.0} ms, carried through.", c.speed, c.caught_ms)
        } else {
            format!("Last contact: {:.1} m/s, stopped on the body.", c.speed)
        };
    }
    if let Some((part, reach)) = mf::last_flinch() {
        if !more.is_empty() {
            more.push(' ');
        }
        more.push_str(&format!("Last body reaction: the {part}, {:.0} cm.", 100.0 * reach));
    }
    // MEL-05 / MEL-06 / MEL-07: touches too slow to strike, the last blow's side, the last hit's sound
    let (slow, slow_speed) = mf::too_slow();
    if slow > 0 {
        if !more.is_empty() {
            more.push(' ');
        }
        more.push_str(&format!("Touches too slow to strike: {slow} (the last {slow_speed:.1} m/s)."));
    }
    if let Some((stroke, record, turned)) = mf::last_redirect() {
        if !more.is_empty() {
            more.push(' ');
        }
        more.push_str(&format!(
            "Last blow went {}, its combo step swings {}{}.",
            mf::direction_name(stroke),
            mf::direction_name(record),
            if turned { ": the reaction turned to follow the blow" } else { "" }
        ));
    }
    if let Some((slot, played)) = mf::last_hit_sound() {
        if !more.is_empty() {
            more.push(' ');
        }
        let name = mf::HIT_SLOTS.get(slot).copied().unwrap_or("?");
        more.push_str(&format!("Last hit sound: {name}{}.", if played { "" } else { " (no file, not played)" }));
    }
    // MEL-08 / MEL-10: how the hits found their swing, the pushes not doubled
    let [own, other, person, none] = mf::feedback_counts();
    if own + other + person + none > 0 {
        if !more.is_empty() {
            more.push(' ');
        }
        more.push_str(&format!(
            "Hits matched to your swing: {own} at once, {} found again (MEL-08), {none} with no swing.",
            other + person
        ));
    }
    let undoubled = mf::undoubled();
    if undoubled > 0 {
        if !more.is_empty() {
            more.push(' ');
        }
        more.push_str(&format!("Pushes not doubled: {undoubled}."));
    }
    if !more.is_empty() {
        let more = std::ffi::CString::new(more).unwrap_or_default();
        ui::text_disabled(c"%s", &[Arg::S(more.as_ptr())]);
    }
}

fn draw_mantis_blades() {
    use cvr_settings::mantis as mb;
    if !ui::collapsing_header(c"MANTIS BLADES", DEFAULT_OPEN) {
        return;
    }
    ui::text_wrapped(
        c"With the Mantis Blades out, the blades slide out as you reach out and back in as you draw your hands in:
by how bent your elbow is, the angle at the elbow of the arm you see (MNT-08, r83; MNT-05 below, off at first, goes by
how far each real hand is from your shoulder instead). Folded at the guard angle
and under, all the way out from the full-reach angle. The two hinges open with them: the blade low and along the
forearm with the hand in, swung forward over the hand with the arm out. The game's block folds the hinges and slides
the blade all the way out.
Not saved: the next launch has them at the first values again (MNT-05 off, the rest on).",
        &[],
    );
    let mut on = mb::reach_on();
    if ui::checkbox_str("Blades extend with arm reach (MNT-01)##mnt01reach", &mut on) {
        mb::set_reach(on);
    }
    ui::tooltip(
        c"The game's blades are telescopic: about 31 cm from the hinge when idle, 57 cm at an attack's furthest.
Their length follows the angle at your elbow (180 is a straight arm; the elbow of the arm you see, MNT-08; with
MNT-05 below on: your real elbow, from your real hand's distance to the shoulder), and the blade's reach in a fight with it.
Off: the blades stay at full length, as before.",
    );
    ui::begin_disabled(!on);
    let mut full = mb::full_angle();
    if ui::slider_float(c"Full length at elbow angle (MNT-01)##mnt01full", &mut full, mb::FULL_ANGLE_MIN, mb::FULL_ANGLE_MAX, c"%.0f deg") {
        mb::set_full_angle(full);
    }
    ui::tooltip(c"From this angle between upper arm and forearm on, the blades are out all the way. 135 at first.");
    let mut short = mb::short_angle();
    if ui::slider_float(c"Shortest at elbow angle (MNT-01)##mnt01short", &mut short, mb::SHORT_ANGLE_MIN, mb::SHORT_ANGLE_MAX, c"%.0f deg") {
        mb::set_short_angle(short);
    }
    ui::tooltip(
        c"The guard: at this angle and with the elbow bent more, the blades are folded at the game's idle length.
75 at first (the beta default; 45 before r79): a hand at your chest or by your face. The two stay at least 10 degrees apart.",
    );
    ui::end_disabled();
    // MNT-05 (r79): the reach from the real hand's distance to the body, by the T-pose's calibration
    let mut body = mb::body_reach_on();
    if ui::checkbox_str("Reach from your hand's distance to the body (MNT-05)##mnt05body", &mut body) {
        mb::set_body_reach(body);
    }
    ui::tooltip(
        c"The two elbow angles above go by your real elbow: its angle is worked out from how far each real hand is from
your shoulder and the arm the T-pose auto-calibration measured (Hand IK Calibration > Start Auto-Calibration; the arm
split evenly at the elbow), so arms tucked in keep the blades folded whatever the game body's elbow does.
The arm saved by the last calibration counts from launch (MNT-06, r81; marked (saved arm) below) until a new one.
Without a calibrated arm, or off: the angle at the game body's elbow.
Off at launch since r83 (MNT-08, the beta default: the blades by how bent the elbows are).",
    );
    let hand_line = |side: usize| {
        let which = if side == 0 { "left" } else { "right" };
        match mb::hand(side) {
            mb::Hand::At(share, distance, arm) => format!(
                "{which} {:.0} cm, {:.0} percent of a {:.0} cm arm, real elbow {:.0} deg{}",
                100.0 * distance,
                100.0 * share,
                100.0 * arm,
                mb::real_elbow_angle(share).unwrap_or(f32::NAN),
                // MNT-06 (r81): the arm saved in vrik_calibration.ini until this session calibrates one
                if mb::hand_arm_saved(side) { " (saved arm)" } else { "" }
            ),
            mb::Hand::NotCalibrated => format!("{which} not calibrated"),
            mb::Hand::Unknown => format!("{which} not tracked"),
        }
    };
    let line = format!("Hands from the shoulder now (MNT-05): {}, {}.", hand_line(0), hand_line(1));
    let line = std::ffi::CString::new(line).unwrap_or_default();
    ui::text_disabled(c"%s", &[Arg::S(line.as_ptr())]);
    let side_line = |side: usize| match mb::seen_blade(side) {
        Some((angle, extension, age)) if age < 1000 => match (mb::seen_share(side), angle) {
            (Some(share), _) => format!(
                "{} {:.0} percent (real elbow {:.0} deg)",
                if side == 0 { "left" } else { "right" },
                100.0 * extension,
                mb::real_elbow_angle(share).unwrap_or(f32::NAN)
            ),
            (None, Some(a)) => format!("{} {:.0} percent (elbow {:.0} deg)", if side == 0 { "left" } else { "right" }, 100.0 * extension, a),
            (None, None) => format!("{} full (elbow not known)", if side == 0 { "left" } else { "right" }),
        },
        _ => format!("{} not out", if side == 0 { "left" } else { "right" }),
    };
    let line = if on { format!("Blades now: {}, {}.", side_line(0), side_line(1)) } else { String::from("Blades now: full length (off).") };
    let line = std::ffi::CString::new(line).unwrap_or_default();
    ui::text_disabled(c"%s", &[Arg::S(line.as_ptr())]);
    // MNT-03 / MNT-04 (r75): the two hinges, and the game's block
    let mut hinges = mb::hinges_on();
    if ui::checkbox_str("Hinges open with arm reach (MNT-03)##mnt03hinges", &mut hinges) {
        mb::set_hinges(hinges);
    }
    ui::tooltip(
        c"The blade's two hinges, by your wrist and at the blade's body, follow the same reach:
bent, the link folds back and the blade lies low and along your forearm; straight, the link swings
forward over your hand and the blade reaches ahead (its tip about 76 cm from the wrist, 45 before r75).
Angles below are in the hinges' plane, from the forearm's line towards the back of the hand.
Off: the hinges stay where the game's attack has them, as before.",
    );
    ui::begin_disabled(!hinges);
    let mut v = mb::guard_link();
    if ui::slider_float(c"Wrist hinge when guarding (MNT-03)##mnt03gl", &mut v, mb::LINK_MIN, mb::LINK_MAX, c"%.0f deg") {
        mb::set_guard_link(v);
    }
    ui::tooltip(c"The link's angle with your arm bent. 160 at first; higher folds it further back and lower. The game's attack has 136.");
    let mut v = mb::reach_link();
    if ui::slider_float(c"Wrist hinge at full reach (MNT-03)##mnt03rl", &mut v, mb::LINK_MIN, mb::LINK_MAX, c"%.0f deg") {
        mb::set_reach_link(v);
    }
    ui::tooltip(c"The link's angle with your arm out. 20 at first, as far forward as it goes (both hinges open 160); higher swings it back, 90 stands it straight up.");
    let mut v = mb::guard_tilt();
    if ui::slider_float(c"Blade tilt when guarding (MNT-03)##mnt03gt", &mut v, mb::TILT_MIN, mb::TILT_MAX, c"%.0f deg") {
        mb::set_guard_tilt(v);
    }
    ui::tooltip(c"The blade's angle to your forearm with your arm bent. 0: parallel; below 0 points it down.");
    let mut v = mb::reach_tilt();
    if ui::slider_float(c"Blade tilt at full reach (MNT-03)##mnt03rt", &mut v, mb::TILT_MIN, mb::TILT_MAX, c"%.0f deg") {
        mb::set_reach_tilt(v);
    }
    ui::tooltip(c"The blade's angle to your forearm with your arm out. 0: straight ahead along it.");
    ui::end_disabled();
    let mut block = mb::block_slide_on();
    if ui::checkbox_str("Block slides the inner blade out (MNT-04)##mnt04block", &mut block) {
        mb::set_block_slide(block);
    }
    ui::tooltip(
        c"While the game's block is on, the hinges fold to the guard and the blade slides all the way out,
as the game's own block has it. Off: blocking changes nothing.",
    );
    let hinge_line = |side: usize| {
        let which = if side == 0 { "left" } else { "right" };
        match (mb::seen_blade(side), mb::seen_hinges(side)) {
            (Some((_, _, age)), Some((Some(link), Some(tilt), weight))) if age < 1000 => {
                format!("{which} link {link:.0} deg, blade {tilt:.0} deg{}", if weight > 0.5 { ", blocking" } else { "" })
            }
            (Some((_, _, age)), Some((_, _, weight))) if age < 1000 => {
                format!("{which} as the game's attack{}", if weight > 0.5 { ", blocking" } else { "" })
            }
            _ => format!("{which} not out"),
        }
    };
    let line = format!(
        "Hinges now: {}, {}. The game's block: {}.",
        hinge_line(0),
        hinge_line(1),
        if mb::blocking() { "on" } else { "off" }
    );
    let line = std::ffi::CString::new(line).unwrap_or_default();
    ui::text_disabled(c"%s", &[Arg::S(line.as_ptr())]);
    let mut fingers = mb::fingers_on();
    if ui::checkbox_str("Finger tracking on the mantis hands (MNT-02)##mnt02fingers", &mut fingers) {
        mb::set_fingers(fingers);
    }
    ui::tooltip(
        c"With finger tracking on, your own fingers pose the hands while the Mantis Blades are out,
as they do with empty hands. Off: the game's grip, as before.",
    );
    let tracked = |side: usize| matches!(mb::fingers_age(side), Some(age) if age < 1000);
    let line = format!(
        "Tracked fingers on the mantis hands now: left {}, right {}.",
        if tracked(0) { "yes" } else { "no" },
        if tracked(1) { "yes" } else { "no" }
    );
    let line = std::ffi::CString::new(line).unwrap_or_default();
    ui::text_disabled(c"%s", &[Arg::S(line.as_ptr())]);
}

/// DrawLiveControls (Overlay/OverlayInternal.hpp): recenter and save, then the sections -- all of them as tabs
/// (`section` < 0, the desktop overlay), or the one the VR menu's page asks for (0 GENERAL, 1 FRAMEGEN, 2 HUD,
/// 3 CONTROLS, 4 STEREO, 5 AVATAR). True when the snapshot changed.
///
/// # Safety
/// `state` is the panel's LiveControlsUiState; `foveated_editing` is null or writable.
#[no_mangle]
pub unsafe extern "C" fn cvr_draw_live_controls(
    state: *mut LiveControlsUiState,
    section: i32,
    foveated_editing: *mut bool,
) -> bool {
    let mut changed = false;
    // SAFETY: the caller's flag, or null.
    if let Some(editing) = unsafe { foveated_editing.as_mut() } {
        *editing = false;
    }

    if ui::button(c"Recenter HMD (F7)") {
        crate::live_controls_poll::RequestLiveControlsRecenter();
    }
    ui::same_line();
    if ui::button(c"Save") {
        // SAFETY: the caller's snapshot.
        unsafe { crate::live_controls_ui::SetLiveControlsUiState(state, 1) };
    }

    let tabs = section < 0;
    if !tabs || ui::begin_tab_bar(c"CyberpunkVRPortTabs") {
        let open = |index: i32, label: &core::ffi::CStr| {
            if tabs {
                ui::begin_tab_item(label)
            } else {
                section == index
            }
        };
        let close = || {
            if tabs {
                ui::end_tab_item();
            }
        };
        let mut hud_tab_open = false;
        if open(0, c"GENERAL") {
            // SAFETY: the caller's snapshot and flag.
            changed |= unsafe { cvr_draw_live_controls_general(state, foveated_editing) };
            close();
        }
        if open(1, c"FRAMEGEN") {
            // SAFETY: the caller's snapshot.
            changed |= unsafe { cvr_draw_live_controls_framegen(state) };
            close();
        }
        if open(2, c"HUD") {
            hud_tab_open = true;
            // SAFETY: the caller's snapshot.
            changed |= unsafe { cvr_draw_live_controls_hud(state) };
            close();
        }
        cvr_xr::hud_natives::set_hud_preview_overlay(hud_tab_open);
        if open(3, c"CONTROLS") {
            // SAFETY: the caller's snapshot.
            changed |= unsafe { cvr_draw_live_controls_controls(state) };
            close();
        }
        if open(4, c"STEREO") {
            // SAFETY: the caller's snapshot.
            if let Some(st) = unsafe { state.as_mut() } {
                changed |= draw_live_controls_stereo(st);
            }
            close();
        }
        if open(5, c"AVATAR") {
            cvr_draw_vr_hands_controls();
            close();
        }
        if tabs {
            ui::end_tab_bar();
        }
    }
    changed
}
