//! The exact barrel crosshair (src/Overlay/OverlayDebugDraw.cpp, `DrawBarrelCrosshair`): the point the bullet reaches
//! at the dot distance -- from the muzzle the camera publishes with its own quaternion in one seqlocked frame, the
//! arm launcher's line when it is selected, the shot leaving the sight line while one is looked through -- seen from
//! each eye's own position, so both eyes mark the same place in the world; else (no world data, or the world path
//! off) the barrel direction projected once with the zero-distance parallax for the second eye. Its NDC is published
//! for the second-eye pass (MAIN's in X/Y, the second eye's X carried across the asymmetric windows and nudged), and
//! it is drawn red on the background list: in both halves of the backbuffer under engine stereo, else once. The world
//! path's state is logged when it changes.
//!
//! The Rust build draws it here, on cvr-camera's barrel_dot and sight_line arithmetic; the C++ half lends what it owns
//! through the attached runtime (the shared slots, the switch, engine stereo, the asymmetric windows, the overlay's
//! projection and its tangents, the runtime IPD).

use crate::eye_windows as ew;
use crate::imgui::{background_draw_list_handle, Io};
use crate::overlay_exports::{
    CyberpunkVR_BarrelDotDistM, CyberpunkVR_BarrelDotEyeSign, CyberpunkVR_BarrelDotNdcX, CyberpunkVR_BarrelDotNdcX2, CyberpunkVR_BarrelDotNdcY,
    CyberpunkVR_BarrelDotOffX2, CyberpunkVR_BarrelDotRadiusPx, CyberpunkVR_BarrelDotTick, CyberpunkVR_BarrelDotWorld, CyberpunkVR_SightZeroMeters,
};
use core::sync::atomic::{AtomicPtr, Ordering::Acquire};
// DOT-01: the laser's switches and state
use core::sync::atomic::{AtomicI32, AtomicU32, AtomicU64, Ordering::Relaxed};
use cvr_camera::barrel_dot::{camera_right, eye_pixel, eye_ray, half_ipd, head_center, main_sign, ndc, parallax};
use cvr_camera::overlay_projection::rotate;
use cvr_camera::projection::{map_ndc_x, map_ndc_y, EyeWindow};
use cvr_camera::sight_line::sight_line_offset;
use std::sync::Mutex;

/// What the crosshair reads of the C++ half.
#[repr(C)]
pub struct CrosshairRuntime {
    /// OpenXRManager::GetSharedSlot.
    shared_slot: extern "C" fn(i32) -> f32,
    /// overlay::g_drawBarrelCross.
    draw_barrel_cross: *const bool,
    /// engine_stereo::Enabled and OnePicture.
    engine_stereo: extern "C" fn() -> bool,
    one_picture: extern "C" fn() -> bool,
    /// projection::Active() && OpenXRManager::GetAsymmetricEyeWindows.
    asym_windows: extern "C" fn(*mut [EyeWindow; 2]) -> bool,
    /// ProjectHeadSpacePointToScreen.
    project: extern "C" fn(f32, f32, f32, f32, f32, *mut [f32; 2]) -> bool,
    /// GetOverlayProjTans.
    proj_tans: extern "C" fn(f32, f32, *mut f32, *mut f32) -> bool,
    /// OpenXRManager::GetRuntimeIpd.
    runtime_ipd: extern "C" fn() -> f32,
}
// SAFETY: the table holds plain functions and addresses of statics.
unsafe impl Sync for CrosshairRuntime {}
/// The table, built here (formerly OverlayDebugDraw.cpp's, attached at its static initialisation): the services are
/// eye_windows.rs's, the switches ImGuiOverlay.cpp's.
static RT: CrosshairRuntime = CrosshairRuntime {
    shared_slot: ew::shared_slot,
    draw_barrel_cross: &raw const ew::g_drawBarrelCross,
    engine_stereo: ew::engine_stereo,
    one_picture: ew::one_picture,
    asym_windows: ew::asym_windows,
    project: ew::project,
    proj_tans: ew::proj_tans,
    runtime_ipd: ew::runtime_ipd,
};
static RUNTIME: AtomicPtr<CrosshairRuntime> = AtomicPtr::new((&raw const RT).cast_mut());

/// camera::BarrelFrame.
#[repr(C)]
#[derive(Default)]
struct BarrelFrame {
    cam_quat: [f32; 4],
    muzzle_fwd: [f32; 3],
}

#[allow(non_upper_case_globals)]
extern "C" {
    fn CyberpunkVRPort_HalfIpd() -> f32;
    fn cvr_camera_barrel_frame_read(out: *mut BarrelFrame) -> bool;
    fn cvr_cyberware_launcher_line(origin: *mut f32, direction: *mut f32) -> bool;
    static g_lastLocatePosFP: [i32; 3];
    static CyberpunkVR_MainIsRightEye: i32;
    static CyberpunkVR_WeaponClass: i32;
    static CyberpunkVR_SightDot: i32;
    static CyberpunkVR_HitscanFromSightLine: i32;
    static CyberpunkVR_SightLineTick: u64;
    static CyberpunkVR_SightLineOffset: [f32; 3];
}

/// DOT-01: camera::LaserSample (cvr-rig vrik/camera_link.rs): one tick's barrel as that tick's camera saw it -- its camera,
/// the muzzle from the located eye and the barrel's direction in the camera's axes (x right, y forward, z up), when, and
/// the order it was said in.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct LaserSample {
    cam: [f32; 4],
    at: [f32; 3],
    along: [f32; 3],
    ms: u64,
    seq: u32,
}
/// DOT-01: camera::LaserFound: the sample kept for a camera; `exact` its own tick, `behind` how many newer ticks there
/// are, `off_deg` how far its camera is turned from the one asked for.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct LaserFound {
    sample: LaserSample,
    exact: bool,
    behind: i32,
    off_deg: f32,
}
// DOT-01: the barrel kept per tick (cvr-rig camera_link.rs), the aim line's hit (cvr-rig provider.rs), and the zoom in use
// (DOT-02's, for the recorder).
#[allow(non_upper_case_globals)]
extern "C" {
    fn cvr_camera_laser_sample_find(cam: *const [f32; 4], now_ms: u64, out: *mut LaserFound) -> bool;
    fn cvr_provider_aim_hit(out: *mut [f32; 3]) -> u64;
    static CyberpunkVR_MainAdsZoomFactor: f32;
}

/// A C++ global, read as the .cpp reads it.
///
/// # Safety
/// `value` is a live global.
unsafe fn get<T: Copy>(value: *const T) -> T {
    unsafe { core::ptr::read_volatile(value) }
}
/// A C++ global, written as the .cpp writes it.
///
/// # Safety
/// `value` is a live global.
unsafe fn set<T: Copy>(value: *mut T, v: T) {
    unsafe { core::ptr::write_volatile(value, v) }
}

/// The function statics the .cpp keeps.
struct State {
    muzzle: [f32; 3],
    dbg_ly: [f32; 2],
    dbg_why: f32,
    said: i32,
}
static STATE: Mutex<State> = Mutex::new(State { muzzle: [0.0; 3], dbg_ly: [0.0; 2], dbg_why: 0.0, said: -1 });

const EQUIPPED_SLOT: i32 = 144;
const MUZZLE_SLOT: i32 = 200;
const HALF_IPD_SLOT: i32 = 95;
const LAUNCHER_CLASS: i32 = 5;
/// IM_COL32(255, 60, 60, 255).
const RED: u32 = (255 << 24) | (60 << 16) | (60 << 8) | 255;
const RADIUS: f32 = 3.0;

// DOT-01: THE LASER, as our 0.2.45 drew it (src/Overlay/OverlayDebugDraw.cpp, include/Overlay/LaserBeam.hpp): tied to the
// picture it lies on, the dot at what the bullet will hit, a faint beam from the muzzle to it, a glow round it. The switches
// keep the old names and defaults; they are exports, as they were, with no ini key.
/// 1 = the dot is drawn at the surface the barrel's line hits (the weapon mechanic's ray along it, SetVRAimHit); 0 = always
/// CyberpunkVR_BarrelDotDistM away.
#[no_mangle]
pub static CyberpunkVR_BarrelDotAtHit: AtomicI32 = AtomicI32::new(1);
/// 1 = a faint beam from the muzzle to the dot, so the dot is seen to be the gun's (engine stereo: both eyes); 0 = the dot alone.
#[no_mangle]
pub static CyberpunkVR_BarrelBeam: AtomicI32 = AtomicI32::new(1);
/// 1: the laser is the gun as the frame being shown has it (camera_link.rs's kept ticks); 0: from the newest numbers, as 0.2.5.9.
#[no_mangle]
pub static CyberpunkVR_LaserTied: AtomicI32 = AtomicI32::new(1);
/// 1 = twice a second, with the verbose diagnostics on, what the laser was drawn from and where it landed (the "Laser:" lines).
#[no_mangle]
pub static CyberpunkVR_LaserRecord: AtomicI32 = AtomicI32::new(1);
/// The dot's distance down the barrel, eased toward the hit (metres, f32 bits; 20 to start).
static DOT_DIST: AtomicU32 = AtomicU32::new(0x41A0_0000);
/// When the recorder last wrote (GetTickCount64 ms).
static LASER_SAID_MS: AtomicU64 = AtomicU64::new(0);
/// IM_COL32(255, 60, 60, 70): the glow round the dot.
const GLOW: u32 = (70 << 24) | (60 << 16) | (60 << 8) | 255;
const BEAM_PARTS: i32 = 14;
/// How far down the barrel the dot goes (include/Anim/MuzzleInHand.hpp DotDistance): to the hit, along the barrel, when one is
/// fresh (0.3 to 500 m); else `fallback`.
fn dot_distance(muzzle: [f32; 3], forward: [f32; 3], hit: [f32; 3], fresh: bool, fallback: f32) -> f32 {
    if !fresh {
        return fallback;
    }
    let along = (hit[0] - muzzle[0]) * forward[0] + (hit[1] - muzzle[1]) * forward[1] + (hit[2] - muzzle[2]) * forward[2];
    if !along.is_finite() {
        return fallback;
    }
    along.clamp(0.3, 500.0)
}
/// The dot's radius in pixels: a little larger close by, as a real one is, never a speck and never a blob (LaserBeam.hpp
/// DotRadius: x3 at arm's length, x1.3 at 3 m, x1.06 at 20 m).
fn dot_radius(base: f32, metres: f32) -> f32 {
    if !(metres > 0.0) || !metres.is_finite() {
        return base;
    }
    let r = base * (1.0 + 1.2 / (0.6 + metres));
    if r < base {
        base
    } else if r > base * 2.5 {
        base * 2.5
    } else {
        r
    }
}
/// How strong the beam is drawn at t of its way (0 the muzzle, 1 the dot): clear where it leaves the barrel, faint by the
/// time it arrives, so the dot is what is seen on the target and the beam says whose it is (LaserBeam.hpp BeamAlpha).
fn beam_alpha(t: f32) -> f32 {
    let t = if t < 0.0 {
        0.0
    } else if t > 1.0 {
        1.0
    } else {
        t
    };
    let fade = 1.0 - t;
    0.10 + 0.40 * fade * fade
}
/// The part of the segment a..b in front of the eye (y >= near_y); None when none of it is (LaserBeam.hpp ClipNear).
fn clip_near(mut a: [f32; 3], mut b: [f32; 3], near_y: f32) -> Option<([f32; 3], [f32; 3])> {
    if !(a[0] + a[1] + a[2] + b[0] + b[1] + b[2]).is_finite() {
        return None;
    }
    if a[1] < near_y && b[1] < near_y {
        return None;
    }
    if a[1] < near_y {
        let t = (near_y - a[1]) / (b[1] - a[1]);
        a = [a[0] + (b[0] - a[0]) * t, near_y, a[2] + (b[2] - a[2]) * t];
    } else if b[1] < near_y {
        let t = (near_y - b[1]) / (a[1] - b[1]);
        b = [b[0] + (a[0] - b[0]) * t, near_y, b[2] + (a[2] - b[2]) * t];
    }
    Some((a, b))
}

/// r46 (2026-11-25): the weapon in hand has a sight to aim through -- an optic fitted, or a sniper rifle -- as the weapon
/// mechanic says (cvr-ffi mechanics/weapon.rs laser_for, the weapon mod's laserFor): its dot goes out while that sight is
/// aimed through. False: the gun has iron sights only, and keeps its dot always.
pub static LASER_SIGHTED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// Whether the dot was left out for that the last time the gate was asked, so the log says it once each time it goes out.
static LASER_AIMED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
/// OPT-01b: the optics mechanic's path for the gun in hand (SetVRPhysicalOpticsPath: 0 none, 1 collimator, 2 shader,
/// 3 camera, 4 native): anything but none is a sight on it.
fn optics_path() -> i32 {
    // SAFETY: a Rust-defined export, an int the optics mechanic writes.
    unsafe { core::ptr::read_volatile(&raw const crate::used_moved_exports::CyberpunkVR_OpticsPath) }
}
/// OPT-01b: the gun in hand has a sight to aim through: the weapon script says so (an optic fitted, a sniper rifle), or
/// the optics mechanic found one on it (a built-in sight included).
pub fn laser_sighted(script_says: bool, optics_path: i32) -> bool {
    script_says || optics_path != 0
}
/// OPT-01b: what the optics' sight made of the laser, said once each time that changes.
static OPTICS_SIGHT_SAID: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1);
fn say_optics_sight(sighted: bool, path: i32) {
    let now = if sighted { path.max(0) + 1 } else { 0 };
    if OPTICS_SIGHT_SAID.swap(now, core::sync::atomic::Ordering::Relaxed) == now {
        return;
    }
    if sighted && !LASER_SIGHTED.load(core::sync::atomic::Ordering::Relaxed) {
        cvr_host::log::write(&format!(
            "Laser: this gun's sight is the optics' (path {path}): its laser goes out while that sight is aimed through\n"
        ));
    }
}

/// DrawBarrelCrosshair.
#[no_mangle]
pub extern "C" fn cvr_overlay_barrel_crosshair() {
    // Invalidate the second-eye/mirror publication before any early return.
    // SAFETY: a C++ global.
    unsafe { set(core::ptr::addr_of_mut!(CyberpunkVR_BarrelDotTick), 0) };
    let runtime = RUNTIME.load(Acquire);
    if runtime.is_null() {
        return;
    }
    // SAFETY: attached once at load, from a static.
    let r = unsafe { &*runtime };
    let slot = r.shared_slot;
    let equipped = slot(EQUIPPED_SLOT);
    let (mut launcher_pos, mut launcher_fwd) = ([0.0f32; 3], [0.0f32; 3]);
    // SAFETY: two writable vectors.
    let launcher = unsafe { cvr_cyberware_launcher_line(launcher_pos.as_mut_ptr(), launcher_fwd.as_mut_ptr()) };
    // SAFETY: the overlay's bool and C++ globals.
    let (cross, sight_dot, weapon_class) = unsafe { (*r.draw_barrel_cross, get(core::ptr::addr_of!(CyberpunkVR_SightDot)), get(core::ptr::addr_of!(CyberpunkVR_WeaponClass))) };
    if !launcher && (!(cross || sight_dot != 0) || !(equipped >= 0.9) || weapon_class == LAUNCHER_CLASS) {
        return;
    }
    // THE LASER GOES OUT WHILE A SIGHT IS AIMED THROUGH (r46, include/Overlay/LaserBeam.hpp's Hidden::Aiming). The sight
    // shows where the bullet goes, and the dot only lies over the sight's picture. A gun with a sight to aim through
    // (LASER_SIGHTED) loses it while that sight is aimed through: the eye on the sight's line (the optics mechanic
    // refreshes the line while it is: sight_line::on_sight) or the game's own aim held (g_isAiming). It is back the moment
    // the eye leaves the sight and the aim is let go: from the hip every gun has it, a sniper rifle too. A gun with iron
    // sights only keeps it always, the arm launcher too, and so does a sight whose reticle IS this dot (CyberpunkVR_SightDot).
    // SAFETY: a C++ global and a plain clock read.
    let on_sight = unsafe {
        cvr_camera::sight_line::on_sight(get(core::ptr::addr_of!(CyberpunkVR_SightLineTick)), windows_sys::Win32::System::SystemInformation::GetTickCount64())
    };
    // OPT-01b (r63, 2026-11-28: "When looking down sights with a sight, the laser still shows"): a sight the optics
    // mechanic found on the gun in hand is a sight to aim through too -- a built-in one such as the Ajax's display, which
    // the game's HasScope does not count (the weapon script's LASER_SIGHTED said "always on" for every gun of that
    // morning) -- so the gun has one when either says so. The eye on the sight's line is only ever reported for a gun
    // the optics found a sight on.
    let sighted = laser_sighted(LASER_SIGHTED.load(core::sync::atomic::Ordering::Relaxed), optics_path());
    let aimed = !launcher
        && sight_dot == 0
        && sighted
        && (crate::vrcore_exports::g_isAiming.load(core::sync::atomic::Ordering::Relaxed) || on_sight);
    say_optics_sight(sighted, optics_path());
    let was_aimed = LASER_AIMED.swap(aimed, core::sync::atomic::Ordering::Relaxed);
    if aimed {
        if !was_aimed {
            cvr_host::log::write("Laser: not drawn: aiming through a sight\n");
        }
        return;
    }
    let mut bf = BarrelFrame::default();
    // SAFETY: a plain read into a local.
    if !unsafe { cvr_camera_barrel_frame_read(&mut bf) } {
        return;
    }
    let mf = bf.muzzle_fwd;
    if mf[0] * mf[0] + mf[1] * mf[1] + mf[2] * mf[2] < 0.25 {
        return;
    }
    let q = bf.cam_quat;
    let Ok(mut state) = STATE.lock() else { return };
    // The muzzle position, latched: a zero read changes nothing.
    {
        let (rx, ry, rz) = (slot(MUZZLE_SLOT), slot(MUZZLE_SLOT + 1), slot(MUZZLE_SLOT + 2));
        if rx * rx + ry * ry + rz * rz > 1.0 {
            state.muzzle = [rx, ry, rz];
        }
    }
    // The shot's own origin: on the sight line while the eye is on a sight.
    // SAFETY: C++ globals.
    let lift = unsafe {
        let offset = core::ptr::addr_of!(CyberpunkVR_SightLineOffset).cast::<f32>();
        sight_line_offset(
            get(core::ptr::addr_of!(CyberpunkVR_HitscanFromSightLine)) != 0,
            get(core::ptr::addr_of!(CyberpunkVR_SightLineTick)),
            windows_sys::Win32::System::SystemInformation::GetTickCount64(),
            [get(offset), get(offset.add(1)), get(offset.add(2))],
            mf,
        )
    }
    .unwrap_or([0.0; 3]);
    let mp = if launcher { launcher_pos } else { [state.muzzle[0] + lift[0], state.muzzle[1] + lift[1], state.muzzle[2] + lift[2]] };
    // SAFETY: the camera hook's published head (a C++ global, volatile).
    let fixed = unsafe {
        let head = core::ptr::addr_of!(g_lastLocatePosFP).cast::<i32>();
        [get(head), get(head.add(1)), get(head.add(2))]
    };
    let (hc, head_real) = head_center(fixed);
    let have_world = (mp[0] * mp[0] + mp[1] * mp[1] + mp[2] * mp[2]) > 1.0 && head_real;
    let engine_stereo = (r.engine_stereo)();
    if engine_stereo && (r.one_picture)() {
        return;
    }
    let back = Io::get().display_size();
    let display = [if engine_stereo { back[0] * 0.5 } else { back[0] }, back[1]];
    if display[0] <= 1.0 || display[1] <= 1.0 {
        return;
    }
    let rgt = camera_right(q);
    // SAFETY: a plain call.
    let half = half_ipd(unsafe { CyberpunkVRPort_HalfIpd() }, slot(HALF_IPD_SLOT));
    // SAFETY: C++ globals (dllexport live controls).
    let (distance, eye_sign, off_x2, world, zero_m, main_is_right) = unsafe {
        (
            get(core::ptr::addr_of!(CyberpunkVR_BarrelDotDistM)),
            get(core::ptr::addr_of!(CyberpunkVR_BarrelDotEyeSign)),
            get(core::ptr::addr_of!(CyberpunkVR_BarrelDotOffX2)),
            get(core::ptr::addr_of!(CyberpunkVR_BarrelDotWorld)),
            get(core::ptr::addr_of!(CyberpunkVR_SightZeroMeters)),
            get(core::ptr::addr_of!(CyberpunkVR_MainIsRightEye)) != 0,
        )
    };
    // DOT-01: THE DOT SITS ON WHAT THE BULLET WILL HIT. A mark a fixed distance down the barrel is on the bullet's line but not
    // on the thing in its way, and from an eye beside the barrel the two are different places: with the muzzle 30 cm from the
    // eye and a wall at 3 m, almost 5 degrees apart. The weapon mechanic traces the same line every tick (SetVRAimHit); the dot
    // goes where that ray ended, eased so it does not flicker across an edge. With nothing in the way, for the launcher, or with
    // CyberpunkVR_BarrelDotAtHit 0, it is the far mark CyberpunkVR_BarrelDotDistM away.
    // SAFETY: a plain clock read.
    let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
    let mut hit = [0.0f32; 3];
    // SAFETY: a writable vector.
    let hit_ms = unsafe { cvr_provider_aim_hit(&mut hit) };
    let hit_age = if hit_ms != 0 && now >= hit_ms { now - hit_ms } else { 99999 };
    let hit_fresh = !launcher && CyberpunkVR_BarrelDotAtHit.load(Relaxed) != 0 && hit_age < 150;
    let dist = {
        let n = (mf[0] * mf[0] + mf[1] * mf[1] + mf[2] * mf[2]).sqrt();
        let want = dot_distance(mp, [mf[0] / n, mf[1] / n, mf[2] / n], hit, hit_fresh, distance);
        let was = f32::from_bits(DOT_DIST.load(Relaxed));
        let eased = if was.is_finite() && was > 0.0 { was + (want - was) * 0.5 } else { want };
        DOT_DIST.store(eased.to_bits(), Relaxed);
        eased
    };
    // DOT-01: THE LASER IN THE CAMERA'S OWN AXES (x right, y forward, z up), from the head's centre: the muzzle and the barrel,
    // TIED TO THE PICTURE (camera_link.rs). The numbers above are of three moments: this frame's camera turn, the muzzle as last
    // said (a tick or two newer than the frame) and the head's place as last located (newer again); turning the head, walking
    // or moving the gun, the line slid off the barrel in the picture by as much as had moved in between. So the barrel kept
    // with THIS frame's camera turn is used: the gun exactly as it stands in the picture under the line. From the newest
    // numbers only for the launcher, with CyberpunkVR_LaserTied 0, or when no kept tick is fresh.
    let to_q = [-q[0], -q[1], -q[2], q[3]];
    let mut found = LaserFound::default();
    // SAFETY: this frame's camera and a writable answer.
    let tied = (!launcher && CyberpunkVR_LaserTied.load(Relaxed) != 0 && unsafe { cvr_camera_laser_sample_find(&q, now, &mut found) }).then(|| {
        let c = found.sample.cam;
        // the sight line's lift is said in the world: into that tick's camera
        let lift_cam = rotate(lift, [-c[0], -c[1], -c[2], c[3]]);
        let at = [0, 1, 2].map(|k| found.sample.at[k] + lift_cam[k]);
        let along = found.sample.along;
        if found.exact {
            (at, along)
        } else {
            // Not this frame's own tick (a camera between two ticks, or one that is not the port's): its vectors are turned
            // from its camera into this frame's, which leaves only what the head MOVED between the two.
            (rotate(rotate(at, c), to_q), rotate(rotate(along, c), to_q))
        }
    });
    let have_world = have_world || tied.is_some();
    let (at_cam, along_cam) = tied.unwrap_or_else(|| (rotate([mp[0] - hc[0], mp[1] - hc[1], mp[2] - hc[2]], to_q), rotate(mf, to_q)));
    let project = |p: [f32; 3]| -> Option<[f32; 2]> {
        let mut out = [0.0f32; 2];
        (r.project)(p[0], p[1], p[2], display[0], display[1], &mut out).then_some(out)
    };
    // The impact point's pixel as seen from one eye; the .cpp's diagnostics kept.
    let dot_for_eye = |state: &mut State, sign: f32| -> Option<[f32; 2]> {
        if !have_world {
            state.dbg_why = 1.0;
            return None;
        }
        if !(dist > 0.25) {
            state.dbg_why = 2.0;
            return None;
        }
        // DOT-01: the point the bullet reaches at the dot's distance, from THIS eye (half the eyes' distance along the camera's
        // own x), of the tied barrel; else 0.2.5.9's ray from the newest numbers.
        let local = if tied.is_some() {
            [at_cam[0] + along_cam[0] * dist - half * sign, at_cam[1] + along_cam[1] * dist, at_cam[2] + along_cam[2] * dist]
        } else {
            eye_ray(mp, mf, dist, hc, rgt, half, sign, q)
        };
        state.dbg_ly[usize::from(sign > 0.0)] = local[1];
        let at = project([local[0], local[2], -local[1]]);
        if at.is_none() {
            state.dbg_why = 3.0;
        }
        at
    };
    let v = along_cam;
    let s_main = main_sign(engine_stereo, main_is_right, eye_sign);
    let main = dot_for_eye(&mut state, s_main);
    let main_ok = main.is_some();
    let mut sc = main.unwrap_or([0.0; 2]);
    let sc_right = dot_for_eye(&mut state, -s_main).unwrap_or(sc);
    let world_ok = main_ok && world != 0;
    {
        let now = i32::from(world_ok);
        if now != state.said {
            state.said = now;
            // SAFETY: C++ globals.
            let (ndc_x, ndc_x2) = unsafe { (get(core::ptr::addr_of!(CyberpunkVR_BarrelDotNdcX)), get(core::ptr::addr_of!(CyberpunkVR_BarrelDotNdcX2))) };
            // LOG-02 (r101): only with the launcher's DEBUG
            cvr_host::vlog!(
                "BarrelDot: worldPath={now} why={:.0} ly=({:.3} {:.3}) v=({:.3} {:.3} {:.3}) fwd=({:.3} {:.3} {:.3}) D={distance:.1} \
                 ndc=({ndc_x:.5} {ndc_x2:.5}) muzzle=({:.3} {:.3} {:.3}) head=({:.3} {:.3} {:.3}) halfIpd={half:.4}\n",
                state.dbg_why, state.dbg_ly[0], state.dbg_ly[1], v[0], v[1], v[2], mf[0], mf[1], mf[2], mp[0], mp[1], mp[2], hc[0], hc[1], hc[2]
            );
        }
    }
    drop(state);
    // DOT-01: THE RECORDER (our 0.2.45 OverlayDebugDraw.cpp, with DOT-02's zoom beside it): twice a second, with the verbose
    // diagnostics on, what the laser was made from and where it landed. v is the barrel in the camera's axes (x right,
    // y forward, z up), muzzle the muzzle from the head's centre in the same axes, D the dot's distance, hit whether it is at
    // the aim line's hit (age: how old that is, ms), ndc the dot in the first eye and ndc2 in the second, cam this frame's
    // camera; tied whether the barrel is the one kept with that camera (exact: its own tick; behind: how many newer ticks
    // there were; off: how far its camera was turned from this one, degrees).
    let record = |drawn: bool, beam: bool, second_y: f32| {
        let said = LASER_SAID_MS.load(Relaxed);
        if CyberpunkVR_LaserRecord.load(Relaxed) == 0 || !cvr_host::log::verbose() || now.wrapping_sub(said) < 500 {
            return;
        }
        LASER_SAID_MS.store(now, Relaxed);
        let zoom = |a: &[AtomicU32; 3]| [0, 1, 2].map(|i| f32::from_bits(a[i].load(Relaxed)));
        let (refused, taken) = (zoom(&crate::stereo_dlss::CyberpunkVR_ZoomRefused), zoom(&crate::stereo_dlss::CyberpunkVR_ZoomTaken));
        // SAFETY: C++ globals.
        let (ndc_x, ndc_y, ndc_x2, radius, used) = unsafe {
            (
                get(core::ptr::addr_of!(CyberpunkVR_BarrelDotNdcX)),
                get(core::ptr::addr_of!(CyberpunkVR_BarrelDotNdcY)),
                get(core::ptr::addr_of!(CyberpunkVR_BarrelDotNdcX2)),
                get(core::ptr::addr_of!(CyberpunkVR_BarrelDotRadiusPx)),
                get(core::ptr::addr_of!(CyberpunkVR_MainAdsZoomFactor)),
            )
        };
        cvr_host::log::write(&format!(
            "Laser: drawn={} beam={} world={} stereo={} main={} v=({:.3} {:.3} {:.3}) muzzle=({:.2} {:.2} {:.2}) D={dist:.2} hit={} age={hit_age} \
             ndc=({ndc_x:.4} {ndc_y:.4}) ndc2=({ndc_x2:.4} {second_y:.4}) r={radius:.1} sight={} launcher={} class={weapon_class} \
             cam=({:.4} {:.4} {:.4} {:.4}) tied={} exact={} behind={} off={:.3} zoom={used:.3} refused={}({:.3} fov {:.2} yy {:.4}) \
             taken={}({:.3} fov {:.2} yy {:.4}) ran out={}\n",
            u8::from(drawn),
            u8::from(beam),
            u8::from(world_ok),
            u8::from(engine_stereo),
            u8::from(main_is_right),
            v[0],
            v[1],
            v[2],
            at_cam[0],
            at_cam[1],
            at_cam[2],
            u8::from(hit_fresh),
            u8::from(on_sight),
            u8::from(launcher),
            q[0],
            q[1],
            q[2],
            q[3],
            u8::from(tied.is_some()),
            u8::from(tied.is_some() && found.exact),
            if tied.is_some() { found.behind } else { -1 },
            if tied.is_some() { found.off_deg } else { 0.0 },
            crate::stereo_dlss::CyberpunkVR_ZoomRefusals.load(Relaxed),
            refused[0],
            refused[1],
            refused[2],
            crate::stereo_dlss::CyberpunkVR_ZoomTakes.load(Relaxed),
            taken[0],
            taken[1],
            taken[2],
            crate::stereo_dlss::CyberpunkVR_ZoomExpiries.load(Relaxed),
        ));
    };
    // With world data present the direction path is not a fallback, it is a wrong answer.
    // DOT-01: NEVER FROM THE HEAD (our 0.2.45 OverlayDebugDraw.cpp). Without the muzzle's place in the world there is no line to
    // draw either: the barrel's direction alone, projected, is a mark along that direction from the EYE -- a laser from the
    // face, and one that follows the head. So nothing is drawn then, as when the point is behind the eyes.
    // (CyberpunkVR_BarrelDotWorld 0 still asks for that old mark, to compare.)
    if world != 0 && !world_ok {
        record(false, false, 0.0);
        return;
    }
    if !world_ok {
        match project([v[0], v[2], -v[1]]) {
            Some(at) => sc = at,
            None => return,
        }
    }
    let [ndc_x, ndc_y] = ndc(sc, display);
    // The second eye: its own ray, or the zero distance's parallax; carried across the asymmetric windows.
    let (mut thx, mut thy) = (0.0f32, 0.0f32);
    let tans = zero_m > 0.1 && (r.proj_tans)(display[0], display[1], &mut thx, &mut thy);
    let dx = parallax(zero_m, tans.then_some(thx), if tans { (r.runtime_ipd)() } else { 0.0 }, main_is_right);
    let mut ndc_x2 = if world_ok { ndc(sc_right, display)[0] } else { ndc_x + dx };
    let main_eye = usize::from(main_is_right);
    let mut windows = [EyeWindow::default(); 2];
    if (r.asym_windows)(&mut windows) {
        ndc_x2 = map_ndc_x(ndc_x2, &windows[main_eye], &windows[1 - main_eye]);
    }
    let ndc_x2 = ndc_x2 + off_x2;
    // DOT-01: a real dot is larger close by; the second eye's composite and the mirror draw the same size.
    let dot_rad = dot_radius(RADIUS, dist);
    // SAFETY: C++ globals (the second-eye pass reads them).
    unsafe {
        set(core::ptr::addr_of_mut!(CyberpunkVR_BarrelDotNdcX), ndc_x);
        set(core::ptr::addr_of_mut!(CyberpunkVR_BarrelDotNdcY), ndc_y);
        set(core::ptr::addr_of_mut!(CyberpunkVR_BarrelDotNdcX2), ndc_x2);
        set(core::ptr::addr_of_mut!(CyberpunkVR_BarrelDotRadiusPx), dot_rad);
        set(core::ptr::addr_of_mut!(CyberpunkVR_BarrelDotTick), windows_sys::Win32::System::SystemInformation::GetTickCount64());
    }
    let Some(dl) = background_draw_list_handle() else { return };
    if !engine_stereo {
        // DOT-01: the glow round it, and the dot
        dl.circle_filled(sc, dot_rad * 2.2, GLOW);
        dl.circle_filled(sc, dot_rad, RED);
        record(true, false, ndc_y);
        return;
    }
    let mut second_y = if world_ok { 1.0 - 2.0 * sc_right[1] / display[1] } else { ndc_y };
    if (r.asym_windows)(&mut windows) {
        second_y = map_ndc_y(second_y, &windows[main_eye], &windows[1 - main_eye]);
    }
    // DOT-01: THE BEAM, in each eye from that eye's own place: the muzzle to the dot, the part in front of the eye, in steps
    // closer near the muzzle, where the line is long on the screen and its fade is steepest. Not while a gun's sight is aimed
    // through (OPT-01): only a sight whose reticle is this dot is drawn then, and it keeps the dot, as its reticle, with no
    // line from the barrel across its picture.
    let aimed_sight = !launcher
        && laser_sighted(LASER_SIGHTED.load(Relaxed), optics_path())
        && (crate::vrcore_exports::g_isAiming.load(Relaxed) || on_sight);
    let beam = CyberpunkVR_BarrelBeam.load(Relaxed) != 0 && world_ok && (cross || launcher) && !aimed_sight;
    let mapped = (r.asym_windows)(&mut windows);
    let mut beam_drawn = false;
    for eye in 0..2usize {
        let point = if eye == main_eye { [ndc_x, ndc_y] } else { [ndc_x2, second_y] };
        let left = eye as f32 * display[0];
        dl.push_clip_rect([left, 0.0], [left + display[0], display[1]], true);
        if beam {
            let sign = if eye == main_eye { s_main } else { -s_main };
            let from = [at_cam[0] - half * sign, at_cam[1], at_cam[2]];
            let to = [0, 1, 2].map(|k| from[k] + along_cam[k] * dist);
            if let Some((from, to)) = clip_near(from, to, 0.06) {
                let mut before: Option<[f32; 2]> = None;
                for i in 0..=BEAM_PARTS {
                    let t = i as f32 / BEAM_PARTS as f32;
                    let along = t * t;
                    let p = [0, 1, 2].map(|k| from[k] + (to[k] - from[k]) * along);
                    let here = project([p[0], p[2], -p[1]]).map(|mut h| {
                        if eye != main_eye {
                            if mapped {
                                let [nx, ny] = ndc(h, display);
                                let nx = map_ndc_x(nx, &windows[main_eye], &windows[1 - main_eye]);
                                let ny = map_ndc_y(ny, &windows[main_eye], &windows[1 - main_eye]);
                                h = [(nx * 0.5 + 0.5) * display[0], (0.5 - ny * 0.5) * display[1]];
                            }
                            h[0] += off_x2 * 0.5 * display[0];
                        }
                        h[0] += left;
                        h
                    });
                    if let (Some(a), Some(b)) = (before, here) {
                        let mid = (i as f32 - 0.5) / BEAM_PARTS as f32;
                        let alpha = (beam_alpha(mid * mid) * 255.0) as u32;
                        dl.line(a, b, (alpha << 24) | (60 << 16) | (60 << 8) | 255, 1.6);
                        beam_drawn = true;
                    }
                    before = here;
                }
            }
        }
        // DOT-01: the glow round it, and the dot
        let at = eye_pixel(point, eye as i32, display);
        dl.circle_filled(at, dot_rad * 2.2, GLOW);
        dl.circle_filled(at, dot_rad, RED);
        dl.pop_clip_rect();
    }
    record(true, beam_drawn, second_y);
}
