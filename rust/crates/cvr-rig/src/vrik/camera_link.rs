//! What the camera patch sites hand each other (formerly src/Camera/CameraLink.cpp; the ownership rule and the
//! single-publisher invariant are include/Camera/CameraLink.hpp's): the composed quaternion with the XR sample it
//! came from, the ring of writes the final camera identifies its frame by, the placed per-eye transforms, the main
//! eye's centre, the anchor recipe, and three one-instant packets (the located frame, the view frame, the barrel
//! frame) behind sequence locks so a reader never mixes two publications.
//!
//! The counters stay exports of src/Camera/CameraLinkState.cpp; what this side needs from the rest of the C++ half
//! (the tracking origin, the pose identities, the scene cameras) comes through src/Camera/CameraServices.cpp.
use super::env::log;
use cvr_body::cmath::atan2;
use cvr_camera::anchor::AnchorRecipe;
use cvr_camera::eye_centre::EyeCentreLedger;
use cvr_camera::history::{LabelPose, RenderedPoseHistory, RenderedPoseMatch};
use std::sync::atomic::{fence, AtomicU32, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};

/// OpenXRHeadPose (include/Runtimes/OpenXRManager.hpp), field for field; CameraRust.cpp checks the layout.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadPose {
    pub pos: [f32; 3],
    pub ori: [f32; 4],
    pub valid: bool,
    /// Recenter/reference-space generation of this exact sample.
    pub origin_serial: u64,
    /// cvr::body::BendSample: right, forward, angle.
    pub body_bend: [f32; 3],
    pub crouch_depth: f32,
    pub physical_crouch: bool,
    /// The AFW eye MAIN was placed at, 0 or 1; -1 not placed for AFW.
    pub afw_eye: i8,
}
impl Default for HeadPose {
    fn default() -> Self {
        HeadPose {
            pos: [0.0; 3],
            ori: [0.0; 4],
            valid: false,
            origin_serial: 0,
            body_bend: [0.0; 3],
            crouch_depth: 0.0,
            physical_crouch: false,
            afw_eye: -1,
        }
    }
}
impl LabelPose for HeadPose {
    fn valid(&self) -> bool {
        self.valid
    }
    fn position(&self) -> [f32; 3] {
        self.pos
    }
    fn orientation(&self) -> [f32; 4] {
        self.ori
    }
    fn origin_serial(&self) -> u64 {
        self.origin_serial
    }
}

/// cvr::roomscale::Vec2.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

/// cvr::camera::LocatedCameraFrame.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LocatedCameraFrame {
    pub world_pos: [f32; 3],
    pub world_quat: [f32; 4],
    pub sequence: u32,
    pub frame_epoch: u32,
    pub body_centre_known: u32,
    /// From the same component write, before VR translation/IPD.
    pub body_base_world: [f32; 3],
}
/// cvr::camera::ViewFrame.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewFrame {
    pub view_quat: [f32; 4],
    pub world_delta: [f32; 3],
    pub delta_semantics: f32,
    pub heading_rad: f32,
    pub head_ori: [f32; 4],
    pub stamp_ms: f32,
}
/// cvr::camera::BarrelFrame.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BarrelFrame {
    pub cam_quat: [f32; 4],
    pub muzzle_fwd: [f32; 3],
}

extern "C" {
    static CyberpunkVR_RuntimeDiagnostics: i32;
    static CyberpunkVR_BodyCentreMatch: AtomicU64;
    static CyberpunkVR_BodyCentreMiss: AtomicU64;
    static CyberpunkVR_BodyLuaCentreMatch: AtomicU64;
    static CyberpunkVR_BodyLuaCentreRejected: AtomicU64;
    static CyberpunkVR_PlacedPoseMatch: AtomicU64;
    static CyberpunkVR_PlacedPoseMiss: AtomicU64;
    static CyberpunkVR_PlacedPoseAmbiguous: AtomicU64;
    static mut CyberpunkVR_DebugFinalExact: u64;
    static mut CyberpunkVR_DebugFinalApprox: u64;
    static mut CyberpunkVR_DebugFinalExactTies: u64;
    static CyberpunkVR_OneSamplePerFrame: i32;
    static CyberpunkVR_CamWriteInPatch: i32;
    static CyberpunkVR_CamComposeAtWrite: i32;
    static CyberpunkVR_CamWriteInFinal: i32;
    static CyberpunkVR_HeadTranslationInPatch: i32;
    static CyberpunkVR_VrcamHeadTranslation: i32;
    static CyberpunkVR_DeltaFromFreshSample: i32;
    static CyberpunkVR_VrcamPosFromMain: i32;
    static CyberpunkVR_EngineBodyYawValid: i32;
    static CyberpunkVR_EngineBodyYawZ: f32;
    static CyberpunkVR_EngineBodyYawW: f32;
    static g_isInVehicle: bool;
    // src/Camera/CameraServices.cpp
    fn cvr_cpp_xr_tracking_origin_serial() -> u64;
    fn cvr_cpp_next_pose_identity() -> u64;
    fn cvr_cpp_device_cam_active() -> bool;
    fn cvr_cpp_braindance_active() -> bool;
}

fn diagnostics() -> bool {
    // SAFETY: a plain exported int.
    unsafe { CyberpunkVR_RuntimeDiagnostics != 0 }
}
fn count(counter: &AtomicU64) {
    if diagnostics() {
        counter.fetch_add(1, Ordering::Relaxed);
    }
}

// ---- the anchor recipe

static ANCHOR: Mutex<Option<AnchorRecipe>> = Mutex::new(None);

#[no_mangle]
pub unsafe extern "C" fn cvr_camera_anchor_recipe_publish(recipe: *const AnchorRecipe) {
    *ANCHOR.lock().unwrap_or_else(|e| e.into_inner()) = Some(*recipe);
}
/// Forget the published recipe: reads fail until the next publication.
#[no_mangle]
pub extern "C" fn cvr_camera_anchor_recipe_clear() {
    *ANCHOR.lock().unwrap_or_else(|e| e.into_inner()) = None;
}
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_anchor_recipe_read(recipe: *mut AnchorRecipe) -> bool {
    if recipe.is_null() {
        return false;
    }
    match *ANCHOR.lock().unwrap_or_else(|e| e.into_inner()) {
        Some(r) => {
            *recipe = r;
            true
        }
        None => false,
    }
}

// ---- the main eye's centre

static EYE_CENTRES: LazyLock<EyeCentreLedger> = LazyLock::new(EyeCentreLedger::default);

#[no_mangle]
pub unsafe extern "C" fn cvr_camera_main_eye_centre_publish(eye: *const [i32; 3], centre: *const [i32; 3], body_base: *const [i32; 3]) {
    EYE_CENTRES.publish(*eye, *centre, *body_base);
}
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_main_eye_centre_read(eye: *const [i32; 3], centre: *mut [i32; 3], body_base: *mut [i32; 3]) -> bool {
    let Some((value, base)) = EYE_CENTRES.read(*eye) else {
        count(&CyberpunkVR_BodyCentreMiss);
        return false;
    };
    count(&CyberpunkVR_BodyCentreMatch);
    *centre = value;
    if !body_base.is_null() {
        *body_base = base;
    }
    true
}
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_main_eye_centre_read_world(eye_or_centre: *const [f32; 3], centre: *mut [f32; 3], body_base: *mut [f32; 3]) -> bool {
    let Some((value, base)) = EYE_CENTRES.read_world(*eye_or_centre, !body_base.is_null()) else {
        count(&CyberpunkVR_BodyLuaCentreRejected);
        return false;
    };
    *centre = value;
    if !body_base.is_null() {
        *body_base = base;
    }
    count(&CyberpunkVR_BodyLuaCentreMatch);
    true
}

// ---- the composed quaternion and its source head pose

struct CamWrite {
    known: bool,
    quat: [f32; 4],
    pose: HeadPose,
    consumed: Vec2,
    consumed_known: bool,
    pose_id: u64,
}
static CAM_WRITE: LazyLock<Mutex<CamWrite>> = LazyLock::new(|| {
    Mutex::new(CamWrite {
        known: false,
        quat: [0.0, 0.0, 0.0, 1.0],
        pose: HeadPose::default(),
        consumed: Vec2::default(),
        consumed_known: false,
        pose_id: 0,
    })
});

#[no_mangle]
pub unsafe extern "C" fn cvr_camera_cam_write_quat_publish(x: f32, y: f32, z: f32, w: f32, pose: *const HeadPose, consumed: *const Vec2, source_id: u64) {
    let mut s = CAM_WRITE.lock().unwrap_or_else(|e| e.into_inner());
    s.quat = [x, y, z, w];
    s.pose = *pose;
    s.pose_id = if (*pose).valid {
        if source_id != 0 {
            source_id
        } else {
            cvr_cpp_next_pose_identity()
        }
    } else {
        0
    };
    s.consumed_known = !consumed.is_null();
    if !consumed.is_null() {
        s.consumed = *consumed;
    }
    s.known = true;
}
/// False when nothing was published; `out` is then untouched.
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_cam_write_quat_read(out: *mut [f32; 4], pose: *mut HeadPose, consumed: *mut Vec2, consumed_known: *mut bool, pose_id: *mut u64) -> bool {
    let s = CAM_WRITE.lock().unwrap_or_else(|e| e.into_inner());
    if !s.known {
        return false;
    }
    *out = s.quat;
    if !pose.is_null() {
        *pose = s.pose;
    }
    if !consumed.is_null() {
        *consumed = s.consumed;
    }
    if !consumed_known.is_null() {
        *consumed_known = s.consumed_known;
    }
    if !pose_id.is_null() {
        *pose_id = s.pose_id;
    }
    true
}

// ---- the write ring: what we wrote, so the final camera can recognise it

const RING: u64 = 16;
#[derive(Clone, Copy, Default)]
struct Record {
    quat: [f32; 4],
    pose: HeadPose,
    /// Monotonic write index; ordering is what disambiguates a tie.
    id: u64,
    valid: bool,
}
struct Ring {
    records: [Record; RING as usize],
    head: u64,
}
static WRITE_RING: LazyLock<Mutex<Ring>> = LazyLock::new(|| Mutex::new(Ring { records: [Record::default(); RING as usize], head: 0 }));
static PLACED: LazyLock<RenderedPoseHistory<HeadPose>> = LazyLock::new(RenderedPoseHistory::default);
static APPROX_LAST_REPORT: AtomicU64 = AtomicU64::new(0);

#[no_mangle]
pub unsafe extern "C" fn cvr_camera_cam_write_record_push(q: *const [f32; 4], pose: *const HeadPose) {
    let mut ring = WRITE_RING.lock().unwrap_or_else(|e| e.into_inner());
    let id = ring.head;
    ring.records[(id % RING) as usize] = Record { quat: *q, pose: *pose, id, valid: true };
    ring.head = id + 1;
}

/// The frame's pose from the quaternion the engine renders with: the bit-identical write when there is one (the
/// normal path), else the nearest record inside a loose gate, counted and reported as the fallback it is.
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_cam_write_record_find(q: *const [f32; 4], out: *mut HeadPose, out_age: *mut u32, out_ties: *mut u32) -> bool {
    let q = *q;
    let ring = WRITE_RING.lock().unwrap_or_else(|e| e.into_inner());
    let head = ring.head;
    let n = head.min(RING);
    let (mut have_best, mut best_d, mut best_id, mut best_pose, mut ties) = (false, 0.0f64, 0u64, HeadPose::default(), 0u32);
    let (mut exact_count, mut have_exact, mut exact_id, mut exact_pose) = (0u32, false, 0u64, HeadPose::default());
    for i in 1..=n {
        let r = &ring.records[(head.wrapping_sub(i) % RING) as usize];
        if !r.valid {
            continue;
        }
        if r.quat[0] == q[0] && r.quat[1] == q[1] && r.quat[2] == q[2] && r.quat[3] == q[3] {
            exact_count += 1;
            if !have_exact {
                have_exact = true;
                exact_id = r.id;
                exact_pose = r.pose;
            }
        }
        let dot = r.quat[0] as f64 * q[0] as f64 + r.quat[1] as f64 * q[1] as f64 + r.quat[2] as f64 * q[2] as f64 + r.quat[3] as f64 * q[3] as f64;
        // q and -q are the same rotation; align before differencing.
        let s = if dot < 0.0 { -1.0 } else { 1.0 };
        if dot * s <= 0.999999 {
            continue; // gate: obviously not this one
        }
        ties += 1;
        let mut d = 0.0f64;
        for k in 0..4 {
            let e = s * r.quat[k] as f64 - q[k] as f64;
            d += e * e;
        }
        if !have_best || d < best_d {
            best_d = d;
            best_id = r.id;
            best_pose = r.pose;
            have_best = true;
        }
    }
    // The exact hit decides whenever there is one: it is the identification, not an estimate.
    if have_exact {
        if diagnostics() {
            CyberpunkVR_DebugFinalExact += 1;
        }
        if exact_count > 1 && diagnostics() {
            CyberpunkVR_DebugFinalExactTies += 1;
        }
        if !out.is_null() {
            *out = exact_pose;
        }
        if !out_age.is_null() {
            *out_age = ((head - 1) - exact_id) as u32;
        }
        if !out_ties.is_null() {
            *out_ties = exact_count;
        }
        return true;
    }
    if !have_best {
        return false;
    }
    if diagnostics() {
        CyberpunkVR_DebugFinalApprox += 1;
    }
    let approx = CyberpunkVR_DebugFinalApprox;
    if approx.wrapping_sub(APPROX_LAST_REPORT.load(Ordering::Relaxed)) >= 600 {
        APPROX_LAST_REPORT.store(approx, Ordering::Relaxed);
        log(&format!(
            "POSEDIAG: WARNING -- the render camera quaternion is no longer a verbatim copy (approx={} exact={}). Frame identification has degraded to nearest-neighbour; expect the pose label to be within {:.3} deg rather than exact.\n",
            approx, CyberpunkVR_DebugFinalExact, 0.16
        ));
    }
    if !out.is_null() {
        *out = best_pose;
    }
    if !out_age.is_null() {
        *out_age = ((head - 1) - best_id) as u32;
    }
    if !out_ties.is_null() {
        *out_ties = ties;
    }
    true
}

/// The complete component path, on foot: position, orientation and eye identify the rendered transform.
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_placed_pose_enabled() -> bool {
    CyberpunkVR_OneSamplePerFrame != 0
        && CyberpunkVR_CamWriteInPatch != 0
        && CyberpunkVR_CamComposeAtWrite != 0
        && CyberpunkVR_CamWriteInFinal == 0
        && CyberpunkVR_HeadTranslationInPatch != 0
        && CyberpunkVR_VrcamHeadTranslation != 0
        && CyberpunkVR_DeltaFromFreshSample != 0
        && CyberpunkVR_VrcamPosFromMain != 3
        && !g_isInVehicle
        && !cvr_cpp_device_cam_active()
        && !cvr_cpp_braindance_active()
}
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_placed_pose_push(view: u32, q: *const [f32; 4], position: *const [i32; 3], pose: *const HeadPose) {
    PLACED.push(view, &*q, &*position, &*pose);
}
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_placed_pose_find(view: u32, q: *const [f32; 4], position: *const [i32; 3], out: *mut HeadPose, age: *mut u32, ties: *mut u32) -> bool {
    let origin = cvr_cpp_xr_tracking_origin_serial();
    let (found, detail) = PLACED.find(view, &*q, &*position, origin);
    if let Some(d) = &detail {
        if !ties.is_null() {
            *ties = d.ties;
        }
    }
    match found {
        RenderedPoseMatch::Exact => {
            if let Some(d) = detail {
                if !out.is_null() {
                    *out = d.pose;
                }
                if !age.is_null() {
                    *age = d.age;
                }
            }
            count(&CyberpunkVR_PlacedPoseMatch);
            true
        }
        RenderedPoseMatch::Ambiguous => {
            count(&CyberpunkVR_PlacedPoseAmbiguous);
            false
        }
        RenderedPoseMatch::Missing => {
            count(&CyberpunkVR_PlacedPoseMiss);
            false
        }
    }
}

// ---- the one-instant packets, behind sequence locks: odd = a write in progress, the reader retries; even and
// unchanged across the read = the copy is whole

struct SeqLock<const W: usize> {
    seq: AtomicU32,
    words: [AtomicU32; W],
}
impl<const W: usize> SeqLock<W> {
    const fn new() -> Self {
        SeqLock { seq: AtomicU32::new(0), words: [const { AtomicU32::new(0) }; W] }
    }
    fn publish(&self, words: &[u32; W]) {
        let s = self.seq.load(Ordering::Relaxed).wrapping_add(1); // odd
        self.seq.store(s, Ordering::Relaxed);
        fence(Ordering::Release);
        for (slot, w) in self.words.iter().zip(words) {
            slot.store(*w, Ordering::Relaxed);
        }
        fence(Ordering::Release);
        self.seq.store(s.wrapping_add(1), Ordering::Relaxed); // even = complete
    }
    fn read(&self) -> Option<[u32; W]> {
        for _ in 0..8 {
            let s0 = self.seq.load(Ordering::Acquire);
            if s0 == 0 {
                return None; // nothing published yet
            }
            if s0 & 1 != 0 {
                continue; // write in progress
            }
            let mut out = [0u32; W];
            for (o, slot) in out.iter_mut().zip(&self.words) {
                *o = slot.load(Ordering::Relaxed);
            }
            fence(Ordering::Acquire);
            if self.seq.load(Ordering::Relaxed) == s0 {
                return Some(out);
            }
        }
        None
    }
}
/// A repr(C) packet of 4-byte fields as its words.
unsafe fn to_words<T: Copy, const W: usize>(v: &T) -> [u32; W] {
    debug_assert_eq!(core::mem::size_of::<T>(), W * 4);
    core::mem::transmute_copy(v)
}
unsafe fn from_words<T: Copy, const W: usize>(w: &[u32; W]) -> T {
    core::mem::transmute_copy(w)
}
const LOCATED_WORDS: usize = core::mem::size_of::<LocatedCameraFrame>() / 4;
const VIEW_WORDS: usize = core::mem::size_of::<ViewFrame>() / 4;
const BARREL_WORDS: usize = core::mem::size_of::<BarrelFrame>() / 4;
static LOCATED: SeqLock<LOCATED_WORDS> = SeqLock::new();
static VIEW: SeqLock<VIEW_WORDS> = SeqLock::new();
static BARREL: SeqLock<BARREL_WORDS> = SeqLock::new();

#[no_mangle]
pub unsafe extern "C" fn cvr_camera_located_frame_publish(f: *const LocatedCameraFrame) {
    LOCATED.publish(&to_words(&*f));
}
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_located_frame_read(out: *mut LocatedCameraFrame) -> bool {
    if out.is_null() {
        return false;
    }
    match LOCATED.read() {
        Some(w) => {
            *out = from_words(&w);
            true
        }
        None => false,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_view_frame_publish(f: *const ViewFrame) {
    VIEW.publish(&to_words(&*f));
}
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_view_frame_read(out: *mut ViewFrame) -> bool {
    if out.is_null() {
        return false;
    }
    match VIEW.read() {
        Some(w) => {
            *out = from_words(&w);
            true
        }
        None => false,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_barrel_frame_publish(f: *const BarrelFrame) {
    BARREL.publish(&to_words(&*f));
}
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_barrel_frame_read(out: *mut BarrelFrame) -> bool {
    if out.is_null() {
        return false;
    }
    match BARREL.read() {
        Some(w) => {
            *out = from_words(&w);
            true
        }
        None => false,
    }
}

/// The engine's body yaw for the hand anchor (formerly CameraMath.cpp): its quaternion's Z/W, or `fallback` in a
/// vehicle, without one, or for a non-unit reading.
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_body_anchor_yaw(fallback: f32) -> f32 {
    if g_isInVehicle || CyberpunkVR_EngineBodyYawValid == 0 {
        return fallback;
    }
    let (z, w) = (CyberpunkVR_EngineBodyYawZ, CyberpunkVR_EngineBodyYawW);
    if !z.is_finite() || !w.is_finite() || z * z + w * w < 0.5 {
        return fallback;
    }
    2.0 * atan2(z, w)
}

// ---- DOT-01: THE LASER, TIED TO THE PICTURE IT IS DRAWN ON (our 0.2.45 include/Overlay/LaserFrames.hpp, and the sample its
// SetVRMuzzle kept, src/Natives/OrientationProvider.cpp)
//
// The laser is painted over a finished picture, and from numbers of three moments: the camera's turn of the frame being
// shown (the barrel frame above), the muzzle the weapon mechanic said last (a tick or two newer than that frame), and the
// head's place as last located (newer again). Standing still they agree. Turning the head, walking, turning by the stick or
// moving the gun they do not: the line was put where the barrel is NOW over a picture of where it WAS, and it left the gun
// in the picture by as much as had moved in between -- a beam that slides off its barrel and follows the head.
//
// Keep coherent camera-relative samples. The normal loader can read the
// attachment again on the main thread after the game updates its pose.
// A camera-only match is safe only when the attachment has not moved.
// Otherwise reproject the newest complete sample in the rendered eye pair.
//
// One writer (the game thread), one reader (the crosshair, at Present): a lock round sixteen copies.

extern "C" {
    // vrcore_exports.rs: the camera hook's last located camera (locate_camera.rs writes them), as the old SetVRMuzzle read it
    static g_lastLocateQuat: [f32; 4];
    static g_lastLocatePosFP: [i32; 3];
}

/// cvr::laser::Sample: one tick's barrel, as that tick's camera saw it (overlay_crosshair.rs declares the same layout).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaserSample {
    /// That tick's camera, the game's world (x y z w).
    pub cam: [f32; 4],
    /// The muzzle from the located eye, in the camera's axes (x right, y forward, z up), world metres.
    pub at: [f32; 3],
    /// The barrel's direction, the same axes.
    pub along: [f32; 3],
    /// When it was said (GetTickCount64 ms).
    pub ms: u64,
    /// 1, 2, 3...: the order they were said in (0: none).
    pub seq: u32,
}
const LASER_NONE: LaserSample = LaserSample { cam: [0.0, 0.0, 0.0, 1.0], at: [0.0; 3], along: [0.0, 1.0, 0.0], ms: 0, seq: 0 };
/// cvr::laser::Found: the sample kept for a camera (overlay_crosshair.rs declares the same layout).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaserFound {
    pub sample: LaserSample,
    /// Its camera is the one asked for (within 0.16 degrees), not merely the nearest.
    pub exact: bool,
    /// How many newer samples there are.
    pub behind: i32,
    /// How far its camera is turned from the one asked for, degrees.
    pub off_deg: f32,
}
const LASER_KEPT: usize = 16;
const LASER_FRESH_MS: u64 = 80;
/// A frame is shown at most this many ticks after its tick was said.
const LASER_BACK: u32 = 2;
/// Cameras this near (in 1 - |dot|) are one camera: the head stood still.
const LASER_SAME: f64 = 2e-7;
/// Within this, the camera asked for (0.16 degrees).
const LASER_EXACT: f64 = 1e-6;
/// Within this, near enough to stand for it (2 degrees).
const LASER_NEAR: f64 = 1.5e-4;
struct LaserFrames {
    kept: [LaserSample; LASER_KEPT],
    said: u32,
}
static LASER_FRAMES: Mutex<LaserFrames> = Mutex::new(LaserFrames { kept: [LASER_NONE; LASER_KEPT], said: 0 });

fn late_laser_fresh(now_ms: u64, late_ms: u64) -> bool {
    late_ms != 0 && now_ms >= late_ms && now_ms - late_ms <= 35
}

fn laser_fresh(s: &LaserSample, now_ms: u64) -> bool {
    s.seq != 0 && now_ms >= s.ms && now_ms - s.ms <= LASER_FRESH_MS
}
fn laser_newer(a: u32, b: u32) -> bool {
    (a.wrapping_sub(b) as i32) > 0
}
/// |dot| of two turns: 1 when they are the same turn (-1 for one that is no turn).
fn laser_agree(a: &[f32; 4], b: &[f32; 4]) -> f64 {
    let d = a[0] as f64 * b[0] as f64 + a[1] as f64 * b[1] as f64 + a[2] as f64 * b[2] as f64 + a[3] as f64 * b[3] as f64;
    let na = a[0] as f64 * a[0] as f64 + a[1] as f64 * a[1] as f64 + a[2] as f64 * a[2] as f64 + a[3] as f64 * a[3] as f64;
    let nb = b[0] as f64 * b[0] as f64 + b[1] as f64 * b[1] as f64 + b[2] as f64 * b[2] as f64 + b[3] as f64 * b[3] as f64;
    if !(na > 1e-12) || !(nb > 1e-12) || !(d + na + nb).is_finite() {
        return -1.0;
    }
    d.abs() / (na * nb).sqrt()
}
impl LaserFrames {
    fn push(&mut self, mut s: LaserSample) {
        self.said = self.said.wrapping_add(1);
        if self.said == 0 {
            self.said = 1;
        }
        s.seq = self.said;
        self.kept[s.seq as usize % LASER_KEPT] = s;
    }
    /// Keep stereo head compensation, but never learn a delay from an earlier head turn.
    /// For a still head, prefer the newest pose. When the hand sweeps independently,
    /// do not pair a new view with an old controller just because the head nodded back.
    fn find(&mut self, cam: &[f32; 4], now_ms: u64) -> Option<LaserFound> {
        let mut newest: Option<usize> = None;
        for (i, s) in self.kept.iter().enumerate() {
            if laser_fresh(s, now_ms) && newest.is_none_or(|n| laser_newer(s.seq, self.kept[n].seq)) {
                newest = Some(i);
            }
        }
        let newest = newest?;
        let last = self.kept[newest].seq;
        let recent = |s: &LaserSample| laser_fresh(s, now_ms) && last.wrapping_sub(s.seq) <= LASER_BACK;
        let mut best = -1.0f64;
        for s in &self.kept {
            if recent(s) {
                best = best.max(laser_agree(&s.cam, cam));
            }
        }
        if !(best >= 0.0) || !best.is_finite() {
            return None;
        }
        let miss = 1.0 - best;
        let mut pick = newest;
        if miss <= LASER_NEAR {
            // Smallest wrapping distance is the newest of equally good candidates.
            pick = self.kept.iter().enumerate()
                .filter(|(_, s)| recent(s) && laser_agree(&s.cam, cam) >= best - LASER_SAME)
                .min_by_key(|(_, s)| last.wrapping_sub(s.seq)).map_or(newest, |(i, _)| i);
            let latest = self.kept[newest];
            let matched = self.kept[pick];
            let delta2 = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>();
            // Compare in world axes so pure head turns keep the stereo match.
            use cvr_camera::overlay_projection::rotate;
            if 1.0 - laser_agree(&latest.cam, cam) <= LASER_EXACT
                || latest.ms.saturating_sub(matched.ms) > 25
                // The old dead bands let a camera match trail the hand by
                // almost a degree or 2 cm. Allow only roundoff here.
                || delta2(rotate(latest.along, latest.cam), rotate(matched.along, matched.cam)) > 1.0e-8
                || delta2(rotate(latest.at, latest.cam), rotate(matched.at, matched.cam)) > 1.0e-8
            {
                pick = newest;
            }
        }
        let sample = self.kept[pick];
        Some(LaserFound {
            sample,
            exact: 1.0 - laser_agree(&sample.cam, cam) <= LASER_EXACT,
            behind: last.wrapping_sub(sample.seq) as i32,
            off_deg: (2.0 * laser_agree(&sample.cam, cam).min(1.0).acos() * 57.29577951308232) as f32,
        })
    }
}

/// DOT-01: keep the muzzle the weapon mechanic has just said, as this tick's camera sees it (SetVRMuzzlePos calls it):
/// `muzzle` its world position, `q` its world orientation (+Y the barrel) as SetVRMuzzleQuat gave it. Nothing is kept
/// without a located camera, and not for the identity's +Y, which is no barrel (final_camera.rs latches past it too).
pub fn laser_sample_keep(muzzle: [f32; 3], q: [f32; 4]) {
    // The pre-update native can report the preceding frame's attachment
    // again with a newer head pose. Keep it as a fallback on loaders
    // without a late callback and on slow or interrupted frames.
    let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
    if !late_laser_fresh(now, LASER_AFTER_MS.load(Ordering::Relaxed)) {
        publish_laser(muzzle, q, now);
    }
}

static LASER_AFTER_MS: AtomicU64 = AtomicU64::new(0);

pub fn laser_after_update(muzzle: [f32; 3], q: [f32; 4]) {
    let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
    if publish_laser(muzzle, q, now) {
        LASER_AFTER_MS.store(now, Ordering::Relaxed);
    }
}

fn publish_laser(muzzle: [f32; 3], q: [f32; 4], ms: u64) -> bool {
    let length = q.iter().map(|v| v * v).sum::<f32>();
    if !(0.90..=1.10).contains(&length) || !muzzle.iter().all(|v| v.is_finite()) || muzzle.iter().map(|v| v*v).sum::<f32>() < 1.0 {
        return false;
    }
    let q = q.map(|v| v / length.sqrt());
    // SAFETY: the camera hook's exported words, read as weapon_aim.rs reads them.
    let (cam, eye) = unsafe { (core::ptr::read_volatile(&raw const g_lastLocateQuat), core::ptr::read_volatile(&raw const g_lastLocatePosFP)) };
    let eye = eye.map(|v| v as f32 / 131072.0);
    let n = cam[0] * cam[0] + cam[1] * cam[1] + cam[2] * cam[2] + cam[3] * cam[3];
    if !(n > 1e-12) || !n.is_finite() || !(eye[0] * eye[0] + eye[1] * eye[1] + eye[2] * eye[2] > 1.0) {
        return false;
    }
    let cam = cam.map(|v| v / n.sqrt());
    let (i, j, k, r) = (q[0], q[1], q[2], q[3]);
    let fwd = [2.0 * (i * j - k * r), 1.0 - 2.0 * (i * i + k * k), 2.0 * (j * k + i * r)];
    if fwd == [0.0, 1.0, 0.0] || !(fwd[0] * fwd[0] + fwd[1] * fwd[1] + fwd[2] * fwd[2] > 0.25) {
        return false;
    }
    let to_camera = [-cam[0], -cam[1], -cam[2], cam[3]];
    let at = cvr_camera::overlay_projection::rotate([muzzle[0] - eye[0], muzzle[1] - eye[1], muzzle[2] - eye[2]], to_camera);
    let along = cvr_camera::overlay_projection::rotate(fwd, to_camera);
    if !at.iter().chain(along.iter()).all(|v| v.is_finite()) {
        return false;
    }
    LASER_FRAMES.lock().unwrap_or_else(|e| e.into_inner()).push(LaserSample { cam, at, along, ms, seq: 0 });
    true
}
/// DOT-01: the sample kept for the camera `cam` (a shown frame's BarrelFrame::cam_quat) at `now_ms` (GetTickCount64). False
/// when no fresh one is kept; `out` is then untouched.
#[no_mangle]
pub unsafe extern "C" fn cvr_camera_laser_sample_find(cam: *const [f32; 4], now_ms: u64, out: *mut LaserFound) -> bool {
    if cam.is_null() || out.is_null() {
        return false;
    }
    match LASER_FRAMES.lock().unwrap_or_else(|e| e.into_inner()).find(&*cam, now_ms) {
        Some(found) => {
            *out = found;
            true
        }
        None => false,
    }
}
