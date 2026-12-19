//! Arm cyberware (formerly src/Anim/Cyberware.cpp): the gorilla arms' and mantis blades' skinned finger chain, the
//! mantis assembly mounted on the tracked wrist, the launcher's wrist binding, the muscle curves of an attack, the
//! monowire's line out of the forearm housing, and the frame the combat side reads. The C forms (VRIK_*) keep their
//! names; cvr::cyberware's functions are exported as cvr_cyberware_* and forwarded by src/Anim/CharacterRigRust.cpp.
use super::env::*;
use super::gestures::{cvr_gestures_apply, cvr_gestures_owns_hand, now_ms};
use super::rig::*;
use super::*;
use crate::data::{MantisDeploymentBone, MANTIS_DEPLOYMENT, MANTIS_DEPLOYMENT_REFERENCE_LENGTH, MANTIS_DEPLOYMENT_WRIST_ANCHOR};
use crate::data::{MUSCLE_CURVES, MUSCLE_SAMPLE_COUNT};
use crate::math::{cross3, dot3, norm3, quat_conj, quat_from_to, quat_mul, quat_norm, quat_rotate_vec};
use crate::skeleton::equal_bone_name;
use crate::wire::{finite, length, unit, v3, Plane, Vec3, Wire, COUNT as WIRE_COUNT, REACH};
use core::ffi::{c_char, CStr};
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering};
use cvr_body::cmath::{atan2, clamp, cos, min, sin, sqrt};
use std::sync::Mutex;

extern "C" {
    static g_VrikFrameEpoch: AtomicU32;
    fn VRIK_ReadCurrentBodyFrame(worldPosition: *mut f32, worldRotation: *mut f32, trackingYaw: *mut f32) -> bool;
}

/// cvr::cyberware::Frame, the combat side's read of the arm cyberware (Anim/Cyberware.hpp).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frame {
    pub family: i32,
    pub count: [i32; 2],
    pub points: [[Vec3; WIRE_COUNT]; 2],
    pub body_origin: Vec3,
    pub wrists: [Vec3; 2],
    pub hand_rotation: [[f32; 4]; 2],
    pub deployment: [f32; 2],
    pub epoch: u32,
    pub stamp: u64,
}
const _: () = assert!(core::mem::size_of::<Frame>() == 1208);
const _: () = assert!(core::mem::size_of::<Plane>() == 28);
impl Frame {
    pub const ZERO: Frame = Frame {
        family: 0,
        count: [0; 2],
        points: [[v3(0.0, 0.0, 0.0); WIRE_COUNT]; 2],
        body_origin: v3(0.0, 0.0, 0.0),
        wrists: [v3(0.0, 0.0, 0.0); 2],
        hand_rotation: [[0.0; 4]; 2],
        deployment: [0.0; 2],
        epoch: 0,
        stamp: 0,
    };
}

#[derive(Clone, Copy)]
struct MantisSide {
    wrist: i32,
    index: i32,
    source_index: i32,
    forearm: i32,
    hand: i32,
    blade_joint: i32,
    dorsal_hand: V3,
    dorsal_forearm: V3,
    frame_valid: bool,
}
const MANTIS0: MantisSide = MantisSide {
    wrist: -1,
    index: -1,
    source_index: -1,
    forearm: -1,
    hand: -1,
    blade_joint: -1,
    dorsal_hand: [0.0; 3],
    dorsal_forearm: [0.0; 3],
    frame_valid: false,
};
#[derive(Clone, Copy)]
struct FingerLink {
    source: i32,
    target: i32,
    side: i32,
}
/// The monowire's own route out of the left hand in the unmodified game (fixed-point 1/131072 m): the root on the
/// forearm housing, across the wrist crease on the palm side, then along the palm under the curled fingers. The
/// right arm mirrors it.
struct LeadPoint {
    hand: bool,
    x: f32,
    y: f32,
    z: f32,
}
const WIRE_LEAD: [LeadPoint; 5] = [
    LeadPoint { hand: false, x: -3998.0, y: -317.0, z: -2910.0 },
    LeadPoint { hand: false, x: 622.0, y: 677.0, z: -3734.0 },
    LeadPoint { hand: false, x: 2085.0, y: 1115.0, z: -3663.0 },
    LeadPoint { hand: true, x: 2226.0, y: 264.0, z: -3619.0 },
    LeadPoint { hand: true, x: 5789.0, y: -581.0, z: -4246.0 },
];
#[derive(Clone, Copy)]
struct CombatSide {
    hand: i32,
    knuckle: i32,
    wire_anchor: i32,
    wire_root: i32,
    wire_control: i32,
    wire_source: i32,
    wire: [i32; WIRE_COUNT],
    wire_axis: [Vec3; WIRE_COUNT],
    length: f32,
    dynamics: Wire,
}
const COMBAT0: CombatSide = CombatSide {
    hand: -1,
    knuckle: -1,
    wire_anchor: -1,
    wire_root: -1,
    wire_control: -1,
    wire_source: -1,
    wire: [-1; WIRE_COUNT],
    wire_axis: [v3(0.0, 0.0, 0.0); WIRE_COUNT],
    length: 0.0,
    dynamics: Wire::ZERO,
};
#[derive(Clone, Copy)]
struct WristBinding {
    bone: i32,
    position: V3,
    rotation: Q,
}
const BINDING0: WristBinding = WristBinding { bone: -1, position: [0.0; 3], rotation: [0.0; 4] };

const N_DEPLOY: usize = MANTIS_DEPLOYMENT.len();
/// MNT-01 (r74): the blade's three sliding sections where the game's idle pose has them (VRIK off, Mantis Blades out,
/// not attacking): l_blade03_JNT, l_blade04_JNT and l_blade05_JNT in l_blade02_JNT's frame, metres
/// (tools/vrik_tests/fixtures/mantis/player_local.bin). MANTIS_DEPLOYMENT has them where an attack slides them furthest
/// (0.18155, 0.44609 and 0.57143 along the blade); the right blade's are these mirrored, as the table's are.
const MANTIS_IDLE_SECTIONS: [(&str, V3); 3] = [
    ("blade03_JNT", [0.0553299151, 0.0, 0.0390486345]),
    ("blade04_JNT", [0.182367489, 0.0, 0.0338463150]),
    ("blade05_JNT", [0.307404101, 0.0, -0.00373243284]),
];
/// r81: how far the blade's last section (skinned to blade04_JNT) goes past blade04 along the blade, in metres: the
/// port's Mantis Blade meshes (vrport\body\hands\a0_003_ma__mantisblade_left_6e51ed.mesh and its right, wa__ and ma__
/// twins, exported by WolvenKit 9.1.1 and measured in blade04's own frame: x -13.97 to 14.37 cm, -14.37 to 13.97 on the
/// right). blade05 rides 12.5 cm past blade04 (MANTIS_IDLE_SECTIONS and the table), so the visible tip is 1.8 to 1.9
/// cm past blade05 at any slide.
const MANTIS_TIP_PAST_BLADE04: f32 = 0.1437;
/// r81: VRCyberwarePoint 3 lies this far (m) from the hinge (blade02) along blade02's own +Z (-Z on the right): the
/// blade's back, the side its flat extends to (the meshes: blade02's housing -1.5 to 5.2 cm, the middle section 0 to
/// 5.6 cm, the last 0.6 to 3.2 cm from the line through blade02 and blade05; thickness 3 cm, 1.2 cm and 0.7 cm).
const MANTIS_BACK: f32 = 0.10;
const N_MUSCLE: usize = MUSCLE_CURVES.len();
static mut SIDES: [MantisSide; 2] = [MANTIS0; 2];
static mut SKIN_FINGERS: [FingerLink; 38] = [FingerLink { source: -1, target: -1, side: 0 }; 38];
static mut SKIN_FINGER_COUNT: usize = 0;
static mut DEPLOYMENT_INDICES: [i32; N_DEPLOY] = [0; N_DEPLOY];
static mut DEPLOYMENT_SCALE: [f32; 2] = [1.0, 1.0];
static mut COMBAT: [CombatSide; 2] = [COMBAT0; 2];
static mut WIRE_TRACK: [i32; 2] = [-1, -1];
static mut WIRE_TRACK_REFERENCE: *const f32 = core::ptr::null();
static mut LAUNCHER_AMMO: i32 = -1;
static mut LAUNCHER_MUZZLE: i32 = -1;
static mut LAUNCHER_BASE: i32 = -1;
static mut LAUNCHER_WRIST: [WristBinding; 2] = [BINDING0; 2];
static mut WIRE_EPOCH: u32 = !0;
static mut WIRE_STAMP: u64 = 0;
static mut WIRE_ORIGIN: Vec3 = v3(0.0, 0.0, 0.0);
static mut WIRE_ORIGIN_VALID: bool = false;
static FRAME_MUTEX: Mutex<()> = Mutex::new(());
static mut FRAME: Frame = Frame::ZERO;
static mut FIST_FRAME: Frame = Frame::ZERO;
static FISTS_EQUIPPED: AtomicBool = AtomicBool::new(false);
static FISTS_STAMP: AtomicU64 = AtomicU64::new(0);
/// Forward fist tip extension past `HandMiddle1` knuckle (4.5 cm): turns the 8.15 cm wrist-to-MCP bone
/// segment into ~12.65 cm so the contact segment covers the closed fist front cleanly without air hits.
pub const FIST_TIP_EXTEND_M: f32 = 0.045;
const PLANE0: Plane = Plane { position: v3(0.0, 0.0, 0.0), normal: v3(0.0, 0.0, 0.0), valid: false };
static mut COLLISION_PLANES: [[Plane; WIRE_COUNT]; 2] = [[PLANE0; WIRE_COUNT]; 2];
static mut COLLISION_STAMP: [u64; 2] = [0; 2];
/// One atomic packet per side: start milliseconds in the high bits, duration in the low 16.
static MUSCLE_PULSE: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static mut MUSCLE_INDICES: [i32; N_MUSCLE] = [-1; N_MUSCLE];
static mut MUSCLE_REFERENCE_SCALE: [[f32; 3]; N_MUSCLE] = [[0.0; 3]; N_MUSCLE];
static SELECTED_KIND: AtomicI32 = AtomicI32::new(0);
static SELECTED_STAMP: AtomicU64 = AtomicU64::new(0);
static RAW_GRIP: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
/// Blade Protocol native per-hand Mantis deployment override (`0.0` stowed .. `1.0` open; `NaN` = default full open).
static MANTIS_DEPLOY_OVERRIDE: [AtomicU32; 2] = [
    AtomicU32::new(f32::NAN.to_bits()),
    AtomicU32::new(f32::NAN.to_bits()),
];
/// Blade Protocol native dynamic blade articulation angles (radians: pitch/flex around hinge + lateral yaw flex).
static MANTIS_DYN_PITCH: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
static MANTIS_DYN_YAW: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];

/// Set per-hand Mantis deployment (`0.0..=1.0`, or `< 0.0` / `NaN` to release back to default `1.0`).
pub fn set_mantis_deploy(side: usize, t: f32) {
    if side >= 2 {
        return;
    }
    let val = if t.is_finite() && t >= 0.0 { clamp(t, 0.0, 1.0) } else { f32::NAN };
    MANTIS_DEPLOY_OVERRIDE[side].store(val.to_bits(), Ordering::Relaxed);
}

/// Current per-hand Mantis deployment fraction (`0.0..=1.0`; returns `1.0` when no override is active).
pub fn mantis_deploy(side: usize) -> f32 {
    if side >= 2 {
        return 1.0;
    }
    let v = f32::from_bits(MANTIS_DEPLOY_OVERRIDE[side].load(Ordering::Relaxed));
    if v.is_finite() { clamp(v, 0.0, 1.0) } else { 1.0 }
}

/// Set per-hand dynamic Mantis blade hinge flex angles (radians, clamped to safe anatomical/mechanical bounds).
pub fn set_mantis_dynamic(side: usize, pitch_rad: f32, yaw_rad: f32) {
    if side >= 2 {
        return;
    }
    let p = if pitch_rad.is_finite() { clamp(pitch_rad, -0.35, 0.35) } else { 0.0 };
    let y = if yaw_rad.is_finite() { clamp(yaw_rad, -0.25, 0.25) } else { 0.0 };
    MANTIS_DYN_PITCH[side].store(p.to_bits(), Ordering::Relaxed);
    MANTIS_DYN_YAW[side].store(y.to_bits(), Ordering::Relaxed);
}

// A wall grip owns the mechanical blade only while refreshed by traversal.
// Targets are world-space because the body moves underneath a planted hand.
static PLANTED: Mutex<[Option<(V3, u64)>; 2]> = Mutex::new([None; 2]);

pub(super) fn planted(side: usize) -> bool {
    let now = cvr_settings::mantis::clock_ms();
    PLANTED
        .try_lock()
        .ok()
        .is_some_and(|g| g[side].is_some_and(|(_, until)| now <= until))
}

pub fn plant_mantis(side: usize, tip: Option<V3>) {
    if side > 1 {
        return;
    }
    let mut g = PLANTED.lock().unwrap_or_else(|e| e.into_inner());
    g[side] = tip
        .filter(|p| p.iter().all(|v| v.is_finite()))
        .map(|p| (p, cvr_settings::mantis::clock_ms().saturating_add(110)));
}

/// Clear all Blade Protocol Mantis rig overrides (restores default full open, zero dynamic flex).
pub fn reset_mantis_overrides() {
    *PLANTED.lock().unwrap_or_else(|e| e.into_inner()) = [None; 2];
    for side in 0..2 {
        MANTIS_DEPLOY_OVERRIDE[side].store(f32::NAN.to_bits(), Ordering::Relaxed);
        MANTIS_DYN_PITCH[side].store(0, Ordering::Relaxed);
        MANTIS_DYN_YAW[side].store(0, Ordering::Relaxed);
    }
}
// configure scratch (static rather than stack: VRIK_MAX_BONES entries)
static mut RP: [[f32; 3]; MAX_BONES] = [[0.0; 3]; MAX_BONES];
static mut RQ: [[f32; 4]; MAX_BONES] = [[0.0; 4]; MAX_BONES];
static mut RVALID: [bool; MAX_BONES] = [false; MAX_BONES];

#[inline(always)]
unsafe fn valid(i: i32) -> bool {
    i >= 0 && i < g_VRBoneCount
}
#[inline(always)]
unsafe fn position(i: i32) -> Vec3 {
    let p = g_fkPos[i as usize];
    v3(p[0], p[1], p[2])
}
#[inline(always)]
fn rotated(q: &Q, v: Vec3) -> Vec3 {
    let b = quat_rotate_vec(q, &[v.x, v.y, v.z]);
    v3(b[0], b[1], b[2])
}
#[inline(always)]
fn grip(side: usize) -> bool {
    RAW_GRIP[side].load(Ordering::Relaxed)
}
unsafe fn descends_from(mut bone: i32, parent: i32) -> bool {
    let mut steps = 0;
    while valid(bone) && {
        let s = steps;
        steps += 1;
        s < g_VRBoneCount
    } {
        if bone == parent {
            return true;
        }
        bone = g_VRBoneParent[bone as usize] as i32;
    }
    false
}
unsafe fn model_position(buffer: *mut u8, bone: i32, p: &V3) {
    let parent = g_VRBoneParent[bone as usize] as i32;
    if valid(parent) {
        write_local_pos(buffer, bone, &g_fkPos[parent as usize], &g_fkRot[parent as usize], p);
    }
}
unsafe fn mount_frame(s: &MantisSide) -> Option<Q> {
    if !s.frame_valid || !valid(s.hand) || !valid(s.forearm) {
        return None;
    }
    let mut axis = sub3(&g_fkPos[s.hand as usize], &g_fkPos[s.forearm as usize]);
    if dot3(&axis, &axis) < 1e-6 {
        return None;
    }
    norm3(&mut axis);
    let mut dorsal = quat_rotate_vec(&g_fkRot[s.hand as usize], &s.dorsal_hand);
    let project = |dorsal: &mut V3| {
        let d = dot3(dorsal, &axis);
        for k in 0..3 {
            dorsal[k] -= axis[k] * d;
        }
    };
    project(&mut dorsal);
    if dot3(&dorsal, &dorsal) < 1e-5 {
        dorsal = quat_rotate_vec(&g_fkRot[s.forearm as usize], &s.dorsal_forearm);
        project(&mut dorsal);
    }
    if dot3(&dorsal, &dorsal) < 1e-5 {
        return None;
    }
    norm3(&mut dorsal);
    let swing = quat_from_to(&[0.0, 1.0, 0.0], &axis);
    let normal = quat_rotate_vec(&swing, &[0.0, 0.0, 1.0]);
    let cross = cross3(&normal, &dorsal);
    let half = 0.5 * atan2(dot3(&cross, &axis), dot3(&normal, &dorsal));
    let turn = [axis[0] * sin(half), axis[1] * sin(half), axis[2] * sin(half), cos(half)];
    let mut mount = quat_mul(&turn, &swing);
    quat_norm(&mut mount);
    Some(mount)
}

unsafe fn find(names: *const *const c_char, count: i32, name: &str) -> i32 {
    for i in 0..count {
        let p = *names.offset(i as isize);
        if !p.is_null() && equal_bone_name(CStr::from_ptr(p).to_bytes(), name.as_bytes()) {
            return i;
        }
    }
    -1
}

#[no_mangle]
pub unsafe extern "C" fn VRIK_ConfigureCyberwareRig(names: *const *const c_char, count: i32, reference: *const u8, referenceCount: i32) {
    WIRE_TRACK = [-1, -1];
    WIRE_TRACK_REFERENCE = core::ptr::null();
    SIDES = [MANTIS0; 2];
    DEPLOYMENT_INDICES = [-1; N_DEPLOY];
    SKIN_FINGER_COUNT = 0;
    DEPLOYMENT_SCALE = [1.0, 1.0];
    COMBAT = [COMBAT0; 2];
    LAUNCHER_AMMO = -1;
    LAUNCHER_MUZZLE = -1;
    LAUNCHER_BASE = -1;
    WIRE_EPOCH = !0;
    WIRE_STAMP = 0;
    WIRE_ORIGIN_VALID = false;
    LAUNCHER_WRIST = [BINDING0; 2];
    for pulse in MUSCLE_PULSE.iter() {
        pulse.store(0, Ordering::Relaxed);
    }
    MUSCLE_INDICES = [-1; N_MUSCLE];
    {
        let _lock = FRAME_MUTEX.lock();
        FRAME = Frame::ZERO;
        FIST_FRAME = Frame::ZERO;
        COLLISION_STAMP = [0, 0];
    }
    // Always resolve both hands' wrist and middle-knuckle bones so plain `Wea_Fists` (even without arm
    // cyberware or alongside Projectile Launcher) publishes identical dual-hand fist segments as Gorilla Arms.
    for side in 0..2usize {
        let h = if side != 0 { "Right" } else { "Left" };
        let c = &mut COMBAT[side];
        c.hand = find(names, count, &format!("{h}Hand"));
        c.knuckle = find(names, count, &format!("{h}HandMiddle1_setup"));
        if !valid(c.knuckle) {
            c.knuckle = find(names, count, &format!("{h}HandMiddle1"));
        }
    }
    if g_VRCyberwareFamily == 0 {
        return;
    }
    let family = g_VRCyberwareFamily;
    if family == 1 || family == 2 {
        for side in 0..2 {
            let hand = if side != 0 { "Right" } else { "Left" };
            let prefix = if side != 0 { "r_" } else { "l_" };
            for joint in 0..4 {
                for digit in ["Thumb", "Index", "Middle", "Ring", "Pinky"] {
                    if joint == 3 && digit == "Thumb" {
                        continue;
                    }
                    let canonical =
                        if joint == 0 { format!("{hand}InHand{digit}") } else { format!("{hand}Hand{digit}{joint}") };
                    let actual = if family == 1 {
                        format!("{canonical}_setup")
                    } else {
                        format!("{prefix}hand{digit}0{}_JNT", joint + 1)
                    };
                    let (source, target) = (find(names, count, &canonical), find(names, count, &actual));
                    if valid(source) && valid(target) && SKIN_FINGER_COUNT < SKIN_FINGERS.len() {
                        SKIN_FINGERS[SKIN_FINGER_COUNT] = FingerLink { source, target, side };
                        SKIN_FINGER_COUNT += 1;
                    }
                }
            }
        }
    }
    // Arming cannot borrow the animation job's working FK arrays.
    RP = [[0.0; 3]; MAX_BONES];
    RQ = [[0.0; 4]; MAX_BONES];
    RVALID = [false; MAX_BONES];
    let (rp, rq, rvalid) = (&mut RP, &mut RQ, &mut RVALID);
    let limit = count.min(referenceCount).min(MAXB);
    if !reference.is_null() {
        for i in 0..limit {
            let iu = i as usize;
            let p = reference.offset(i as isize * 48) as *const f32;
            let parent = g_VRBoneParent[iu] as i32;
            if parent >= i || (parent >= 0 && !rvalid[parent as usize]) {
                continue;
            }
            let mut fin = true;
            for k in 0..8 {
                fin = fin && (*p.add(k)).is_finite();
            }
            let norm = *p.add(4) * *p.add(4) + *p.add(5) * *p.add(5) + *p.add(6) * *p.add(6) + *p.add(7) * *p.add(7);
            if !fin || norm < 0.5 || norm > 1.5 {
                continue;
            }
            let t = a3(p);
            let r = a4(p.add(4));
            if parent >= 0 {
                let pu = parent as usize;
                let mut pos = quat_rotate_vec(&rq[pu], &t);
                for k in 0..3 {
                    pos[k] += rp[pu][k];
                }
                rp[iu] = pos;
                rq[iu] = quat_mul(&rq[pu], &r);
            } else {
                rp[iu] = t;
                rq[iu] = r;
            }
            quat_norm(&mut rq[iu]);
            rvalid[iu] = true;
        }
    }
    let ok = |i: i32| valid(i) && rvalid[i as usize];
    for side in 0..2usize {
        let p = if side != 0 { "r_" } else { "l_" };
        let h = if side != 0 { "Right" } else { "Left" };
        let c = &mut COMBAT[side];
        c.hand = find(names, count, &format!("{h}Hand"));
        c.knuckle = find(names, count, &format!("{h}HandMiddle1_setup"));
        if !valid(c.knuckle) {
            c.knuckle = find(names, count, &format!("{h}HandMiddle1"));
        }
        // The outlet light is bound to InHandThumb; nanoWire01_off is an animation control in the forearm.
        c.wire_anchor = find(names, count, &format!("{h}InHandThumb"));
        c.wire_root = find(names, count, &format!("{p}nanoWire01_grp"));
        c.wire_control = find(names, count, &format!("{p}nanoWire01_off"));
        // The housing on the inner forearm is skinned ~70% to the distal twist joint.
        c.wire_source = find(names, count, &format!("{p}Wrist_2_JNT"));
        for k in 0..WIRE_COUNT {
            c.wire[k] = find(names, count, &format!("{p}nanoWire{:02}_jnt", k + 1));
        }
        for k in 0..WIRE_COUNT {
            let bone = c.wire[k];
            let next = c.wire[if k + 1 < WIRE_COUNT { k + 1 } else { k - 1 }];
            if !ok(bone) || !ok(next) {
                continue;
            }
            let sign = if k + 1 < WIRE_COUNT { 1.0f32 } else { -1.0 };
            let (bu, nu) = (bone as usize, next as usize);
            let mut axis = [(rp[nu][0] - rp[bu][0]) * sign, (rp[nu][1] - rp[bu][1]) * sign, (rp[nu][2] - rp[bu][2]) * sign];
            if k + 1 < WIRE_COUNT {
                c.length += sqrt(dot3(&axis, &axis));
            }
            norm3(&mut axis);
            let inverse = quat_conj(&rq[bu]);
            let local = quat_rotate_vec(&inverse, &axis);
            c.wire_axis[k] = v3(local[0], local[1], local[2]);
        }
        let s = &mut SIDES[side];
        s.wrist = find(names, count, &format!("{p}innerWrist01_JNT"));
        s.index = find(names, count, &format!("{p}handIndex01_JNT"));
        s.source_index = find(names, count, &format!("{h}InHandIndex"));
        s.forearm = find(names, count, &format!("{h}ForeArm"));
        s.hand = find(names, count, &format!("{h}Hand"));
        s.blade_joint = find(names, count, &format!("{p}blade02_JNT"));
        if !descends_from(s.index, s.wrist) || !descends_from(s.source_index, s.hand) {
            *s = MANTIS0;
        }
        let index = find(names, count, &format!("{h}HandIndex1"));
        let pinky = find(names, count, &format!("{h}HandPinky1"));
        if ok(index) && ok(pinky) && ok(s.hand) && ok(s.forearm) {
            let (iu, pu, hu, fu) = (index as usize, pinky as usize, s.hand as usize, s.forearm as usize);
            let a = sub3(&rp[iu], &rp[hu]);
            let b = sub3(&rp[pu], &rp[hu]);
            let mut dorsal = cross3(&a, &b);
            if side != 0 {
                for v in dorsal.iter_mut() {
                    *v = -*v;
                }
            }
            if dot3(&dorsal, &dorsal) > 1e-10 {
                norm3(&mut dorsal);
                s.dorsal_hand = quat_rotate_vec(&quat_conj(&rq[hu]), &dorsal);
                s.dorsal_forearm = quat_rotate_vec(&quat_conj(&rq[fu]), &dorsal);
                s.frame_valid = true;
            }
        }
        if !reference.is_null() && valid(s.blade_joint) && s.blade_joint < referenceCount {
            // The sampled rig's native blade hinge length scales the deployed translations.
            let hinge = a3(reference.offset(s.blade_joint as isize * 48) as *const f32);
            let len = sqrt(dot3(&hinge, &hinge));
            if len.is_finite() {
                DEPLOYMENT_SCALE[side] = clamp(len / MANTIS_DEPLOYMENT_REFERENCE_LENGTH[side], 0.5, 2.0);
            }
        }
    }
    // Both arms pay out the same authored line.
    if COMBAT[0].length > 0.2 && COMBAT[1].length > 0.2 {
        let len = min(REACH, min(COMBAT[0].length, COMBAT[1].length));
        COMBAT[0].length = len;
        COMBAT[1].length = len;
    }
    for (i, bone) in MANTIS_DEPLOYMENT.iter().enumerate() {
        DEPLOYMENT_INDICES[i] = find(names, count, bone.name);
    }
    LAUNCHER_AMMO = find(names, count, "launcher_ammo_base");
    LAUNCHER_MUZZLE = find(names, count, "launcher_fragment_fire");
    LAUNCHER_BASE = find(names, count, "launcher_base");
    if family == 4 && ok(COMBAT[0].hand) {
        let hand = COMBAT[0].hand as usize;
        let inverse = quat_conj(&rq[hand]);
        for (i, root) in ["LeftHand_setup", "l_Wrist_2_JNT_setup"].iter().enumerate() {
            let bone = find(names, count, root);
            if !ok(bone) {
                continue;
            }
            let binding = &mut LAUNCHER_WRIST[i];
            binding.bone = bone;
            let offset = sub3(&rp[bone as usize], &rp[hand]);
            binding.position = quat_rotate_vec(&inverse, &offset);
            binding.rotation = quat_mul(&inverse, &rq[bone as usize]);
        }
    }
    for (i, curve) in MUSCLE_CURVES.iter().enumerate() {
        if curve.family != family {
            continue;
        }
        let bone = find(names, count, curve.name);
        MUSCLE_INDICES[i] = bone;
        for k in 0..3 {
            MUSCLE_REFERENCE_SCALE[i][k] = if !reference.is_null() && bone >= 0 && bone < referenceCount {
                *(reference.offset(bone as isize * 48) as *const f32).add(8 + k)
            } else {
                1.0
            };
        }
    }
}

/// Cyberware's second, skinned finger chain takes the controlled model rotations, keeping its authored lengths.
/// `tracked`: MNT-02 (r74), the player's tracked fingers are on that side's canonical chain (the Mantis Blades' hands).
unsafe fn apply_skin_fingers(buffer: *mut u8, count: i32, tracked: [bool; 2]) {
    if SKIN_FINGER_COUNT == 0 {
        return;
    }
    for i in 0..SKIN_FINGER_COUNT {
        let link = SKIN_FINGERS[i];
        let parent = g_VRBoneParent[link.target as usize] as i32;
        let tracked_here = (0..2).contains(&link.side) && tracked[link.side as usize];
        if !(cvr_gestures_owns_hand(link.side) || tracked_here) || !valid(parent) {
            continue;
        }
        let r = g_fkRot[link.source as usize];
        write_local_rot(buffer, link.target, &g_fkRot[parent as usize], &r);
        g_fkRot[link.target as usize] = r;
    }
    VRIK_ComputeFK(buffer, count);
}

/// The launcher skin's wrist (a sibling of LeftHand) driven from the tracked hand with its own binding.
unsafe fn apply_launcher_wrist(buffer: *mut u8) {
    let hand = COMBAT[0].hand;
    if g_VRCyberwareFamily != 4 || !valid(hand) {
        return;
    }
    let hu = hand as usize;
    for binding in LAUNCHER_WRIST {
        let bone = binding.bone;
        if !valid(bone) || !valid(g_VRBoneParent[bone as usize] as i32) {
            continue;
        }
        let mut pos = quat_rotate_vec(&g_fkRot[hu], &binding.position);
        for k in 0..3 {
            pos[k] += g_fkPos[hu][k];
        }
        let rotation = quat_mul(&g_fkRot[hu], &binding.rotation);
        model_position(buffer, bone, &pos);
        let parent = g_VRBoneParent[bone as usize] as usize;
        write_local_rot(buffer, bone, &g_fkRot[parent], &rotation);
    }
    VRIK_ComputeFK(buffer, VRIK_FKCount());
}

/// MNT-01 (r74): where a bone of the mantis table goes in the hand's frame with its blade `extension` out (0 the game's
/// idle length .. 1 the table's): a sliding section (blade03 to blade05) between its idle place along the blade --
/// from the blade's hinge joint, blade02, in that joint's frame (`hinge`, the table's) -- and the table's place;
/// every other bone, or with no hinge, the table's place.
fn mantis_place(bone: &MantisDeploymentBone, hinge: Option<&MantisDeploymentBone>, extension: f32) -> V3 {
    let mut place = bone.position;
    let section = MANTIS_IDLE_SECTIONS.iter().find(|(n, _)| bone.name.get(2..) == Some(*n));
    if let (true, Some(blade), Some((_, idle))) = (extension < 1.0, hinge, section) {
        let sign = if bone.name.as_bytes()[0] == b'r' { -1.0f32 } else { 1.0 };
        let along = quat_rotate_vec(&blade.rotation, &[idle[0] * sign, idle[1] * sign, idle[2] * sign]);
        let e = clamp(extension, 0.0, 1.0);
        for k in 0..3 {
            let shortest = blade.position[k] + along[k];
            place[k] = shortest + (bone.position[k] - shortest) * e;
        }
    }
    place
}

/// MNT-03 (r75): the blade's two hinges turned, as rotations of the mantis table in the hand's frame. The game's rig
/// turns the link (blade01, on the wrist) and the blade's body (blade02, at the link's end) about one axis, the link's
/// own +Y across the forearm (l_blade02_JNT turns about +Y only; tools/vrik_tests/fixtures/mantis: the idle and the
/// attack differ by 15 and 38 degrees about it); the link's side plates (bladeHinge03 and its four skin joints) turn
/// with the link, the piston (bladePiston01, at the body's hinge) keeps the link's turn.
#[derive(Clone, Copy)]
struct HingeTurn {
    /// The link's hinge (blade01's place) and its turn.
    link_pivot: V3,
    link: Q,
    /// bladeHinge03's place: its skin joints turn about it.
    plate_pivot: V3,
    /// The body's hinge, where the table has it and where the turned link takes it, and the blade's own turn.
    blade_from: V3,
    blade_to: V3,
    blade: Q,
}
// Fold about the actual selfsame two pivots as the guard. Moving or
// shrinking each skinned joint separately stretches the webbing between
// the wrist and forearm. Keep both rigid lengths and all bind scales.
fn folded_hinge(right: bool, active: Option<HingeTurn>, progress: f32) -> Option<HingeTurn> {
    if progress >= 1. {
        return active;
    }
    let shut = hinge_turn(right, 171., -3.)?;
    let u = progress.clamp(0., 1.);
    // Lift the cover before the blade swings. Ease both ends so the
    // reverse stroke retracts the cutting edge before closing the cover.
    let ease = |a: f32| {
        let a = a.clamp(0., 1.);
        a * a * a * (10. + a * (-15. + 6. * a))
    };
    let t = ease(u / 0.78);
    let swing = ease((u - 0.12) / 0.80);
    let interpolate = |a: Q, b: Q, t: f32| {
        let sign = if a.iter().zip(b.iter()).map(|(x, y)| x * y).sum::<f32>() < 0. {
            -1.
        } else {
            1.
        };
        let mut q = core::array::from_fn(|k| a[k] * (1. - t) + sign * b[k] * t);
        quat_norm(&mut q);
        q
    };
    let identity = [0., 0., 0., 1.];
    let link = interpolate(shut.link, active.map_or(identity, |h| h.link), t);
    let blade = interpolate(shut.blade, active.map_or(identity, |h| h.blade), swing);
    let blade_to = add3(&shut.link_pivot, &quat_rotate_vec(&link, &sub3(&shut.blade_from, &shut.link_pivot)));
    Some(HingeTurn {
        link,
        blade,
        blade_to,
        ..shut
    })
}
fn axis_angle(axis: &V3, radians: f32) -> Q {
    let (s, c) = (sin(radians * 0.5), cos(radians * 0.5));
    [axis[0] * s, axis[1] * s, axis[2] * s, c]
}
/// MNT-03: the turn that puts one side's link at `link` and its blade at `tilt` (degrees in the hinges' plane, from the
/// forearm's line (+Y) towards the back of the hand (+Z)). Measured on the table's own geometry, so the mirrored right
/// arm (its joints' axes flipped) turns the same way. None when the table lacks a joint or the plane is degenerate.
fn hinge_turn(right: bool, link: f32, tilt: f32) -> Option<HingeTurn> {
    let prefix = if right { "r_" } else { "l_" };
    let get = |suffix: &str| MANTIS_DEPLOYMENT.iter().find(|b| b.name.starts_with(prefix) && b.name.get(2..) == Some(suffix));
    let (b1, b2, b5, h3) = (get("blade01_JNT")?, get("blade02_JNT")?, get("blade05_JNT")?, get("bladeHinge03_JNT")?);
    let mut axis = quat_rotate_vec(&b1.rotation, &[0.0, 1.0, 0.0]);
    if !(norm3(&mut axis) > 1e-6) {
        return None;
    }
    let along = axis[1];
    let mut forward = [-along * axis[0], 1.0 - along * axis[1], -along * axis[2]];
    if !(norm3(&mut forward) > 1e-3) {
        return None;
    }
    let mut up = cross3(&axis, &forward);
    norm3(&mut up);
    if up[2] < 0.0 {
        up = [-up[0], -up[1], -up[2]];
    }
    let mut turn_axis = cross3(&forward, &up);
    norm3(&mut turn_axis);
    let angle = |d: &V3| atan2(dot3(d, &up), dot3(d, &forward));
    let arm = sub3(&b2.position, &b1.position);
    let blade = sub3(&b5.position, &b2.position);
    let q_link = axis_angle(&turn_axis, link.to_radians() - angle(&arm));
    let q_blade = axis_angle(&turn_axis, tilt.to_radians() - angle(&blade));
    let blade_to = add3(&b1.position, &quat_rotate_vec(&q_link, &arm));
    let ok = q_link.iter().chain(q_blade.iter()).chain(blade_to.iter()).all(|v| v.is_finite());
    ok.then_some(HingeTurn { link_pivot: b1.position, link: q_link, plate_pivot: h3.position, blade_from: b2.position, blade_to, blade: q_blade })
}
/// MNT-03: a table bone's place (`place`, after MNT-01's slide) and rotation with the hinges turned.
fn hinged(bone: &MantisDeploymentBone, place: V3, turn: Option<&HingeTurn>) -> (V3, Q) {
    let Some(t) = turn else { return (place, bone.rotation) };
    let about = |pivot: &V3, q: &Q| add3(pivot, &quat_rotate_vec(q, &sub3(&place, pivot)));
    match bone.name.get(2..).unwrap_or("") {
        "blade01_JNT" | "bladeHinge03_JNT" => (place, quat_mul(&t.link, &bone.rotation)),
        "bladePiston01_JNT" => (about(&t.link_pivot, &t.link), quat_mul(&t.link, &bone.rotation)),
        "bladeLeftRealSkinn01_JNT" | "bladeRightRealSkinn01_JNT" | "bladeLeftRealSkinn02_JNT" | "bladeRightRealSkinn02_JNT" => {
            (about(&t.plate_pivot, &t.link), quat_mul(&t.link, &bone.rotation))
        }
        "blade02_JNT" | "blade03_JNT" | "blade04_JNT" | "blade05_JNT" => {
            (add3(&t.blade_to, &quat_rotate_vec(&t.blade, &sub3(&place, &t.blade_from))), quat_mul(&t.blade, &bone.rotation))
        }
        _ => (place, bone.rotation),
    }
}
/// MNT-04 (r75): the block's weight per side (0..1, eased) and the clock it was last eased at (cvr_settings::mantis).
static mut BLOCK_WEIGHT: [f32; 2] = [0.0; 2];
static mut BLOCK_CLOCK: u64 = 0;

/// The mantis assembly mounted round the tracked wrist socket, its native shape kept.
// Solve extension about the real blade02 pivot. The calibrated sections
// telescope before turning, keeping the piston, cuff and palm on the arm.
// The guard and the visible combat-frame tip use the very same FK solution.
fn plant_solution(short: V3, long: V3, goal: V3) -> Option<(f32, Q)> {
    let mut toward = goal;
    let reach = norm3(&mut toward);
    if !(0.08..=1.1).contains(&reach) {
        return None;
    }
    let axis = sub3(&long, &short);
    let offset = |t: f32| [short[0] + axis[0] * t, short[1] + axis[1] * t, short[2] + axis[2] * t];
    // At most 0.4 mm quantization with the native slide length.
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..11 {
        let t = (lo + hi) * 0.5;
        let p = offset(t);
        if dot3(&p, &p) < reach * reach {
            lo = t;
        } else {
            hi = t;
        }
    }
    let t = (lo + hi) * 0.5;
    let mut free = offset(t);
    if norm3(&mut free) < 0.01 || dot3(&free, &toward) < -0.2 {
        return None;
    }
    Some((t, quat_from_to(&free, &toward)))
}

unsafe fn plant_in_model(now: u64) -> [Option<V3>; 2] {
    let goals = *PLANTED.lock().unwrap_or_else(|e| e.into_inner());
    if !goals.iter().flatten().any(|g| g.1 >= now) {
        return [None; 2];
    }
    let mut origin = [0.0; 3];
    let mut rot = [0.0; 4];
    let mut yaw = 0.0;
    if !VRIK_ReadCurrentBodyFrame(origin.as_mut_ptr(), rot.as_mut_ptr(), &mut yaw) {
        return [None; 2];
    }
    goals.map(|g| {
        g.filter(|g| g.1 >= now)
            .map(|g| quat_rotate_vec(&quat_conj(&rot), &sub3(&g.0, &origin)))
    })
}

unsafe fn apply_mantis_pose(buffer: *mut u8) {
    if buffer.is_null() || !VRIK_UsesNativeCyberware() || g_VRCyberwareFamily != 2 || g_VRBind != 4 {
        return;
    }
    let count = VRIK_FKCount();
    VRIK_ComputeFK(buffer, count);
    let m0 = mount_frame(&SIDES[0]);
    let m1 = mount_frame(&SIDES[1]);
    let mounted = [m0.is_some(), m1.is_some()];
    let mounts = [m0.unwrap_or([0.0; 4]), m1.unwrap_or([0.0; 4])];
    let mut wrist_position = [[0.0f32; 3]; 2];
    let mut wrist_rotation = [[0.0f32; 4]; 2];
    let mut mount_origin = [[0.0f32; 3]; 2];
    let mut tracked_wrist = [false; 2];
    for side in 0..2 {
        let s = SIDES[side];
        if !mounted[side] {
            continue;
        }
        mount_origin[side] = g_fkPos[s.hand as usize];
        if !valid(s.wrist) || !valid(s.index) || !valid(s.source_index) {
            continue;
        }
        let (wu, iu, su) = (s.wrist as usize, s.index as usize, s.source_index as usize);
        let inverse = quat_conj(&g_fkRot[iu]);
        let mut delta = quat_mul(&g_fkRot[su], &inverse);
        quat_norm(&mut delta);
        let offset = sub3(&g_fkPos[wu], &g_fkPos[iu]);
        let mut wp = quat_rotate_vec(&delta, &offset);
        for k in 0..3 {
            wp[k] += g_fkPos[su][k];
        }
        wrist_position[side] = wp;
        wrist_rotation[side] = quat_mul(&delta, &g_fkRot[wu]);
        let anchor = quat_rotate_vec(&mounts[side], &MANTIS_DEPLOYMENT_WRIST_ANCHOR[side]);
        // Mount around the actual tracked wrist socket, not the canonical Hand origin.
        for k in 0..3 {
            mount_origin[side][k] = wp[k] - anchor[k] * DEPLOYMENT_SCALE[side];
        }
        tracked_wrist[side] = true;
    }
    // MNT-01 (r74): THE BLADE SLIDES OUT AS THE ARM STRAIGHTENS. Each blade's sections are where the game's idle pose
    // has them with the elbow bent to the shortest angle, where its attack slides them furthest (the table) from the
    // full angle on, in proportion between (cvr_settings::mantis). Off: the table's, always (as before r74).
    // MNT-03 (r75): THE HINGES OPEN WITH IT. By the same reach the link swings from the guard's angle (folded back, the
    // blade low and parallel to the forearm) to the reach's (forward over the hand, the blade ahead). Off: the table's.
    // MNT-04 (r75): THE GAME'S BLOCK folds the hinges to the guard and slides the sections all the way out, eased over
    // BLOCK_EASE_S. Off: the block changes nothing.
    use cvr_settings::mantis as mb;
    let (slide, hinges_on, block_slide) = (mb::reach_on(), mb::hinges_on(), mb::block_slide_on());
    let (short_angle, full_angle) = (mb::short_angle(), mb::full_angle());
    let (guard, out) = mb::hinge_angles();
    let now = mb::clock_ms();
    let dt = if BLOCK_CLOCK != 0 && now >= BLOCK_CLOCK { (now - BLOCK_CLOCK) as f32 * 0.001 } else { 0.0 };
    BLOCK_CLOCK = now;
    let block_target = if block_slide && mb::blocking() { 1.0 } else { 0.0 };
    let mut extension = [1.0f32; 2];
    let mut hinge: [Option<&MantisDeploymentBone>; 2] = [None, None];
    let mut turns: [Option<HingeTurn>; 2] = [None, None];
    for side in 0..2 {
        let s = SIDES[side];
        let upper = if side != 0 { g_VRRightUpperArmIdx } else { g_VRLeftUpperArmIdx };
        BLOCK_WEIGHT[side] = mb::approach(BLOCK_WEIGHT[side], block_target, dt, mb::BLOCK_EASE_S);
        if !(slide || hinges_on || block_slide) || !mounted[side] {
            continue;
        }
        let angle = if valid(upper) && valid(s.forearm) && valid(s.hand) {
            mb::elbow_angle(g_fkPos[upper as usize], g_fkPos[s.forearm as usize], g_fkPos[s.hand as usize])
        } else {
            None
        };
        // MNT-05 (r79): the real hand's distance from its calibrated shoulder, when the arm is calibrated; else the angle.
        let (reach, share) = mb::reach_for(side, angle, short_angle, full_angle);
        let pose = mb::blade_pose(reach, BLOCK_WEIGHT[side], slide, hinges_on, block_slide, guard, out);
        extension[side] = pose.sections;
        mb::note_blade(side, angle, extension[side]);
        mb::note_share(side, share);
        if let (Some(link), Some(tilt)) = (pose.link, pose.tilt) {
            turns[side] = hinge_turn(side != 0, link, tilt);
        }
        mb::note_hinges(side, turns[side].and(pose.link), turns[side].and(pose.tilt), BLOCK_WEIGHT[side]);
        let which = if side != 0 { "right" } else { "left" };
        if let (Some(a), true, None) = (angle, slide, share) {
            static TOLD: AtomicBool = AtomicBool::new(false);
            if !TOLD.swap(true, Ordering::Relaxed) {
                cvr_host::log!(
                    "[cyberware] the Mantis Blades slide with the arm's reach (MNT-01): first this session the {} blade, {:.0} percent out at an elbow angle of {:.0} degrees (the game's idle length at {:.0}, full from {:.0})\n",
                    which,
                    100.0 * extension[side],
                    a,
                    short_angle,
                    full_angle
                );
            }
            // MNT-08 (r83): the elbow's bend drives them from launch; MNT-05 (the hand's distance) is F10's, off
            if !mb::body_reach_on() {
                static TOLD_ELBOW: AtomicBool = AtomicBool::new(false);
                if !TOLD_ELBOW.swap(true, Ordering::Relaxed) {
                    cvr_host::log!(
                        "[cyberware] the Mantis Blades go by the elbow's bend (MNT-08, r83): the {} arm's elbow at {:.0} degrees as drawn; MNT-05's reach from the hand's distance to the body is off at launch (F10 > Controls > MANTIS BLADES)\n",
                        which,
                        a
                    );
                }
            }
        }
        if let (Some(a), Some(link), Some(tilt), true, None) = (angle, pose.link, pose.tilt, turns[side].is_some(), share) {
            static TOLD: AtomicBool = AtomicBool::new(false);
            if !TOLD.swap(true, Ordering::Relaxed) {
                cvr_host::log!(
                    "[cyberware] the Mantis Blades' hinges open with the arm's reach (MNT-03): first this session the {} blade, the link at {:.0} degrees and the blade at {:.0} for an elbow angle of {:.0} (guard {:.0} and {:.0}, reach {:.0} and {:.0})\n",
                    which,
                    link,
                    tilt,
                    a,
                    guard.0,
                    guard.1,
                    out.0,
                    out.1
                );
            }
        }
        if let (Some(sh), mb::Hand::At(_, distance, arm)) = (share, mb::hand(side)) {
            static TOLD: AtomicBool = AtomicBool::new(false);
            if !TOLD.swap(true, Ordering::Relaxed) {
                cvr_host::log!(
                    "[cyberware] the Mantis Blades follow the real hand's distance from the body (MNT-05): first this session the {} blade, {:.0} percent out with the hand {:.0} cm from its shoulder, {:.0} percent of the calibrated arm ({:.0} cm, {}), a real elbow of {:.0} deg (folded at the guard's {:.0} deg and under, all the way out from {:.0})\n",
                    which,
                    100.0 * reach.unwrap_or(1.0),
                    100.0 * distance,
                    100.0 * sh,
                    100.0 * arm,
                    // MNT-06 (r81): the arm saved in vrik_calibration.ini until this session calibrates one
                    if mb::hand_arm_saved(side) { "the arm saved in vrik_calibration.ini at launch (MNT-06)" } else { "calibrated this session" },
                    mb::real_elbow_angle(sh).unwrap_or(f32::NAN),
                    short_angle,
                    full_angle
                );
            }
        } else if mb::body_reach_on() && matches!(mb::hand(side), mb::Hand::NotCalibrated) {
            static TOLD: AtomicBool = AtomicBool::new(false);
            if !TOLD.swap(true, Ordering::Relaxed) {
                cvr_host::log!(
                    "[cyberware] MNT-05: no calibrated arm length yet (none saved in vrik_calibration.ini, MNT-06, and no T-pose or height this session; F10's T-pose auto-calibration measures it and saves it), so the elbow's angle drives the Mantis Blades (MNT-01) until there is one\n"
                );
            }
        }
        if BLOCK_WEIGHT[side] > 0.5 {
            static TOLD: AtomicBool = AtomicBool::new(false);
            if !TOLD.swap(true, Ordering::Relaxed) {
                cvr_host::log!(
                    "[cyberware] the game's block with the Mantis Blades: the hinges fold to the guard and the blade slides all the way out (MNT-04; first this session, the {} blade)\n",
                    which
                );
            }
        }
        let name = if side != 0 { "r_blade02_JNT" } else { "l_blade02_JNT" };
        hinge[side] = MANTIS_DEPLOYMENT.iter().find(|b| b.name == name);
    }
    let deploy_t = [mantis_deploy(0), mantis_deploy(1)];
    for side in 0..2 {
        let t = deploy_t[side];
        if t < 1. && mounted[side] {
            turns[side] = folded_hinge(side == 1, turns[side], t);
            let name = if side == 0 { "l_blade02_JNT" } else { "r_blade02_JNT" };
            hinge[side] = MANTIS_DEPLOYMENT.iter().find(|b| b.name == name);
            let u = ((t - 0.38) / 0.62).clamp(0., 1.);
            extension[side] *= u * u * (3. - 2. * u);
        }
    }
    let dyn_pitch = [
        f32::from_bits(MANTIS_DYN_PITCH[0].load(Ordering::Relaxed)),
        f32::from_bits(MANTIS_DYN_PITCH[1].load(Ordering::Relaxed)),
    ];
    let dyn_yaw = [
        f32::from_bits(MANTIS_DYN_YAW[0].load(Ordering::Relaxed)),
        f32::from_bits(MANTIS_DYN_YAW[1].load(Ordering::Relaxed)),
    ];
    let goals = plant_in_model(now);
    let mut planted = [None; 2];
    for side in 0..2 {
        let (Some(goal), Some(root)) = (goals[side], hinge[side]) else {
            continue;
        };
        if !mounted[side] || deploy_t[side] < 0.995 {
            continue;
        }
        let name = if side == 0 { "l_blade04_JNT" } else { "r_blade04_JNT" };
        let Some(end) = MANTIS_DEPLOYMENT.iter().find(|b| b.name == name) else {
            continue;
        };
        let scale = DEPLOYMENT_SCALE[side];
        if !(0.4..=2.0).contains(&scale) {
            continue;
        }
        let turn = turns[side].as_ref();
        let pivot = hinged(root, root.position, turn).0;
        let relative = quat_rotate_vec(&quat_conj(&mounts[side]), &sub3(&goal, &mount_origin[side]));
        let target = sub3(&relative.map(|x| x / scale), &pivot);
        let tip = |e| {
            let (p, r) = hinged(end, mantis_place(end, Some(root), e), turn);
            let axis = if side == 0 { 1.0 } else { -1.0 };
            let extra = quat_rotate_vec(&r, &[axis * MANTIS_TIP_PAST_BLADE04 / scale, 0., 0.]);
            add3(&sub3(&p, &pivot), &extra)
        };
        if let Some((e, q)) = plant_solution(tip(0.), tip(1.), target) {
            extension[side] = e;
            planted[side] = Some((pivot, q));
        }
    }
    for (i, pose) in MANTIS_DEPLOYMENT.iter().enumerate() {
        let bone = DEPLOYMENT_INDICES[i];
        if !valid(bone) {
            continue;
        }
        let pose: &MantisDeploymentBone = pose;
        let side = (pose.name.as_bytes()[0] == b'r') as usize;
        let parent = g_VRBoneParent[bone as usize] as i32;
        if !mounted[side] || !valid(parent) {
            continue;
        }
        let t = deploy_t[side];
        let is_blade_tip_chain = pose.name.contains("blade02")
            || pose.name.contains("blade03")
            || pose.name.contains("blade04")
            || pose.name.contains("blade05");
        // Mount, telescope and rotate each joint in parent order.
        let mut at = mantis_place(pose, hinge[side], extension[side]);
        if t < 0.45 {
            let slide = match pose.name.get(2..) {
                Some("blade03_JNT") => 0.048,
                Some("blade04_JNT") | Some("blade05_JNT") => 0.148,
                _ => 0.,
            };
            if let Some(joint) = hinge[side] {
                let u = (t / 0.45).clamp(0., 1.);
                let retreat = slide * (1. - u * u * (3. - 2. * u));
                let local = if side == 1 { retreat } else { -retreat };
                at = add3(&at, &quat_rotate_vec(&joint.rotation, &[local, 0., 0.]));
            }
        }
        let (mut local_p, mut local_r) = hinged(pose, at, turns[side].as_ref());
        // Dynamic wrist-inertia articulated blade flex when blade is deployed (`t > 0.65`).
        if let Some((pivot, q)) = planted[side].filter(|_| is_blade_tip_chain && !pose.name.contains("Piston")) {
            local_p = add3(&pivot, &quat_rotate_vec(&q, &sub3(&local_p, &pivot)));
            local_r = quat_mul(&q, &local_r);
            quat_norm(&mut local_r);
        } else if t > 0.65 && is_blade_tip_chain && planted[side].is_none() {
            let weight = clamp((t - 0.65) / 0.35, 0.0, 1.0);
            let dp = dyn_pitch[side] * weight;
            let dy = dyn_yaw[side] * weight;
            if dp.abs() + dy.abs() > 1e-4 {
                let hinge = turns[side].map_or_else(|| hinge[side].map_or(local_p, |bone| bone.position), |h| h.blade_to);
                let qp = [sin(dp * 0.5), 0.0, 0.0, cos(dp * 0.5)];
                let qy = [0.0, 0.0, sin(dy * 0.5), cos(dy * 0.5)];
                let mut qd = quat_mul(&qy, &qp);
                quat_norm(&mut qd);
                let rel = [local_p[0] - hinge[0], local_p[1] - hinge[1], local_p[2] - hinge[2]];
                let rot_rel = quat_rotate_vec(&qd, &rel);
                local_p = [hinge[0] + rot_rel[0], hinge[1] + rot_rel[1], hinge[2] + rot_rel[2]];
                local_r = quat_mul(&qd, &local_r);
                quat_norm(&mut local_r);
            }
        }
        let mut pos = quat_rotate_vec(&mounts[side], &local_p);
        for k in 0..3 {
            pos[k] = mount_origin[side][k] + pos[k] * DEPLOYMENT_SCALE[side];
        }
        let mut rotation = quat_mul(&mounts[side], &local_r);
        quat_norm(&mut rotation);
        model_position(buffer, bone, &pos);
        write_local_rot(buffer, bone, &g_fkRot[parent as usize], &rotation);
        // Profile order is parent-before-child: keep FK current for each dependent joint.
        g_fkPos[bone as usize] = pos;
        g_fkRot[bone as usize] = rotation;
    }
    VRIK_ComputeFK(buffer, count);
    for side in 0..2 {
        let s = SIDES[side];
        if !tracked_wrist[side] {
            continue;
        }
        // The skin and mechanism share the index metacarpal bind: transport the complete mechanical wrist.
        let parent = g_VRBoneParent[s.wrist as usize] as i32;
        if !valid(parent) {
            continue;
        }
        model_position(buffer, s.wrist, &wrist_position[side]);
        write_local_rot(buffer, s.wrist, &g_fkRot[parent as usize], &wrist_rotation[side]);
        VRIK_ComputeFK(buffer, count);
    }
}

/// An attack's muscle curves (sampled from the native attacks), played over a pulse.
unsafe fn apply_muscles(buffer: *mut u8) {
    let now = now_ms();
    for (i, curve) in MUSCLE_CURVES.iter().enumerate() {
        let bone = MUSCLE_INDICES[i];
        let side = (curve.name.as_bytes()[0] == b'r') as usize;
        if curve.family != g_VRCyberwareFamily || !valid(bone) {
            continue;
        }
        let pulse = MUSCLE_PULSE[side].load(Ordering::Acquire);
        let (start, duration) = (pulse >> 16, pulse & 0xffff);
        let active = duration != 0 && now >= start && now - start < duration && cvr_cyberware_selected_kind() == curve.family;
        let transform = bone12(buffer, bone);
        if curve.family == 1 {
            for k in 0..3 {
                (*transform)[8 + k] = MUSCLE_REFERENCE_SCALE[i][k];
            }
        }
        if !active {
            continue;
        }
        let phase = (now - start) as f32 / duration as f32 * (MUSCLE_SAMPLE_COUNT - 1) as f32;
        let a = (phase as i32).clamp(0, MUSCLE_SAMPLE_COUNT as i32 - 2) as usize;
        let weight = phase - a as f32;
        let (first, next) = (&curve.samples[a], &curve.samples[a + 1]);
        let fr = &first.rotation;
        let nr = &next.rotation;
        let sign = if dot3(&[fr[0], fr[1], fr[2]], &[nr[0], nr[1], nr[2]]) + fr[3] * nr[3] < 0.0 { -1.0f32 } else { 1.0 };
        let mut delta = [0.0f32; 4];
        for k in 0..4 {
            delta[k] = fr[k] * (1.0 - weight) + nr[k] * weight * sign;
        }
        quat_norm(&mut delta);
        let t = &mut *transform;
        if curve.family == 2 {
            for k in 0..3 {
                t[k] += (first.position[k] * (1.0 - weight) + next.position[k] * weight) * DEPLOYMENT_SCALE[side];
            }
            let mut rotation = quat_mul(&delta, &[t[4], t[5], t[6], t[7]]);
            quat_norm(&mut rotation);
            t[4..8].copy_from_slice(&rotation);
        }
        for k in 0..3 {
            t[8 + k] = MUSCLE_REFERENCE_SCALE[i][k] * (first.scale[k] * (1.0 - weight) + next.scale[k] * weight);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn VRIK_ConfigureCyberwareTracks(names: *const *const c_char, count: i32, reference: *const f32) {
    WIRE_TRACK = [-1, -1];
    WIRE_TRACK_REFERENCE = reference;
    if names.is_null() || !(0..=8192).contains(&count) {
        return;
    }
    for i in 0..count {
        let p = *names.offset(i as isize);
        if p.is_null() {
            continue;
        }
        let n = CStr::from_ptr(p).to_bytes();
        if n == b"leftWireSlideFactor" {
            WIRE_TRACK[0] = i;
        }
        if n == b"rightWireSlideFactor" {
            WIRE_TRACK[1] = i;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn VRIK_ApplyWireTracks(tracks: *mut f32, count: u32) {
    if tracks.is_null() || tracks as *const f32 == WIRE_TRACK_REFERENCE || count > 8192 || g_VRBind != 4 || g_VRCyberwareFamily != 3 {
        return;
    }
    // Geometry owns the payout: render the full current curve, never a second shortened one.
    for side in 0..2 {
        let t = WIRE_TRACK[side];
        if t >= 0 && (t as u32) < count {
            *tracks.add(t as usize) = if COMBAT[side].dynamics.deployed > 0.0001 { 1.0 } else { 0.0 };
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn VRIK_ApplyCyberwarePose(buffer: *mut u8, tracks: *mut f32, trackCount: u32) {
    if buffer.is_null() || !VRIK_UsesNativeCyberware() || g_VRBind != 4 {
        return;
    }
    cvr_gestures_apply(buffer);
    // MNT-02 (r74): FINGER TRACKING ON THE MANTIS BLADES' HANDS. The gloves' layer (finger tracking) poses the canonical
    // fingers in the player's base pass only, and the skinned chain below took the canonical fingers only from the
    // controllers' gestures: with the blades out the hands kept the game's grip. Now the tracked fingers are put on the
    // canonical chain again here, in every pass this runs in (the same absolute pose each time), and the skinned chain
    // takes them.
    let mut tracked = [false; 2];
    if g_VRCyberwareFamily == 2 {
        for side in 0..2 {
            tracked[side] = super::gestures::tracked_fingers_on_cyberware(buffer, side as i32);
        }
    }
    if g_VRCyberwareFamily == 2 {
        apply_mantis_pose(buffer);
    } else {
        VRIK_ComputeFK(buffer, VRIK_FKCount());
    }
    apply_launcher_wrist(buffer);
    apply_skin_fingers(buffer, VRIK_FKCount(), tracked);
    apply_muscles(buffer);
    if g_VRCyberwareFamily == 2 {
        VRIK_ComputeFK(buffer, VRIK_FKCount());
    }
    let mut world_pos = [0.0f32; 3];
    let mut world_rot = [0.0f32; 4];
    let mut tracking_yaw = 0.0f32;
    if !VRIK_ReadCurrentBodyFrame(world_pos.as_mut_ptr(), world_rot.as_mut_ptr(), &mut tracking_yaw) {
        return;
    }
    let origin = v3(world_pos[0], world_pos[1], world_pos[2]);
    let inverse = quat_conj(&world_rot);
    let now = now_ms();
    let epoch = g_VrikFrameEpoch.load(Ordering::Relaxed);
    let advance = epoch != WIRE_EPOCH;
    let dt = if WIRE_STAMP != 0 && now >= WIRE_STAMP { (now - WIRE_STAMP) as f32 * 0.001 } else { 0.0 };
    // Locomotion carries the wire instead of dragging it.
    let carry = if WIRE_ORIGIN_VALID { origin - WIRE_ORIGIN } else { Vec3::default() };
    let mut output = Frame::ZERO;
    output.family = g_VRCyberwareFamily;
    output.epoch = epoch;
    output.stamp = now;
    output.body_origin = origin;
    let world = |bone: i32| origin + rotated(&world_rot, position(bone));
    for side in 0..2usize {
        let hand = COMBAT[side].hand;
        if !valid(hand) {
            continue;
        }
        let raw = v3(g_VRHandRawModel[side][0], g_VRHandRawModel[side][1], g_VRHandRawModel[side][2]);
        output.wrists[side] = origin + rotated(&world_rot, raw);
        let raw_rotation = g_VRHandRawRot[side];
        let mut hr = quat_mul(&world_rot, &raw_rotation);
        quat_norm(&mut hr);
        output.hand_rotation[side] = hr;
        let c = &mut COMBAT[side];
        if g_VRCyberwareFamily == 3 && valid(c.wire[0]) && valid(c.wire[WIRE_COUNT - 1]) && c.length > 0.2 {
            // The simulated first joint is an OUTPUT, never its own anchor.
            let anchor_bone = c.wire_anchor;
            if !valid(anchor_bone) {
                continue;
            }
            // The native light_slots offset in fixed-point units: the glowing opening of the link housing.
            let sign = if side != 0 { -1.0f32 } else { 1.0 };
            let outlet = v3(sign * 3128.0 / 131072.0, -sign * 3244.0 / 131072.0, (if side != 0 { -3218.0 } else { 3217.0 }) / 131072.0);
            let anchor = world(anchor_bone) + rotated(&world_rot, rotated(&g_fkRot[anchor_bone as usize], outlet));
            let direction = if valid(c.knuckle) { world(c.knuckle) - world(c.hand) } else { rotated(&world_rot, v3(0.0, 1.0, 0.0)) };
            for root in [c.wire_root, c.wire_control] {
                if valid(root) {
                    let scale = bone12(buffer, root);
                    (*scale)[8] = 1.0;
                    (*scale)[9] = 1.0;
                    (*scale)[10] = 1.0;
                }
            }
            if advance {
                {
                    let _lock = FRAME_MUTEX.lock();
                    if now >= COLLISION_STAMP[side] && now - COLLISION_STAMP[side] < 100 {
                        c.dynamics.planes = COLLISION_PLANES[side];
                    } else {
                        c.dynamics.planes = [PLANE0; WIRE_COUNT];
                    }
                }
                c.dynamics.step(anchor, direction, grip(side), dt, c.length, carry);
            }
            if !c.dynamics.valid {
                continue;
            }
            output.deployment[side] = c.dynamics.deployed;
            output.count[side] = if c.dynamics.deployed > 0.1 && grip(side) { WIRE_COUNT as i32 } else { 0 };
            // THE LINE LEAVES THE FOREARM HOUSING, THEN THE FIST: the first five rendered joints follow the game's own
            // route, the rest the simulated line resampled by arc length; shown where the body is now.
            let mut points = c.dynamics.point;
            if !advance && finite(carry) {
                for p in points.iter_mut() {
                    *p = *p + carry;
                }
            }
            let mut shown = points;
            if valid(c.wire_source) {
                const N: usize = WIRE_COUNT;
                let lead = WIRE_LEAD.len();
                let mut fin = true;
                for k in 0..lead {
                    let p = &WIRE_LEAD[k];
                    let bone = if p.hand { c.hand } else { c.wire_source };
                    let offset = v3(sign * p.x / 131072.0, sign * p.y / 131072.0, sign * p.z / 131072.0);
                    shown[k] = world(bone) + rotated(&world_rot, rotated(&g_fkRot[bone as usize], offset));
                    fin = fin && finite(shown[k]);
                }
                let reach = length(shown[0] - anchor);
                if !fin || reach < 0.005 || reach > 0.25 {
                    shown = points;
                } else {
                    let point = &points;
                    let mut arc = [0.0f32; N];
                    for i in 1..N {
                        arc[i] = arc[i - 1] + length(point[i] - point[i - 1]);
                    }
                    let mut i = 1usize;
                    for k in lead..N {
                        let s = arc[N - 1] * (k - lead) as f32 / (N - 1 - lead) as f32;
                        while i < N - 1 && arc[i] < s {
                            i += 1;
                        }
                        let span = arc[i] - arc[i - 1];
                        let f = if span > 1e-6 { clamp((s - arc[i - 1]) / span, 0.0, 1.0) } else { 0.0 };
                        shown[k] = point[i - 1] + (point[i] - point[i - 1]) * f;
                    }
                }
            }
            for k in 0..WIRE_COUNT {
                let bone = c.wire[k];
                if !valid(bone) || !valid(g_VRBoneParent[bone as usize] as i32) {
                    continue;
                }
                let model = rotated(&inverse, shown[k] - origin);
                let a = shown[if k != 0 { k - 1 } else { k }];
                let b = shown[if k + 1 < WIRE_COUNT { k + 1 } else { k }];
                let direction_model = rotated(&inverse, unit(b - a));
                let native_axis = rotated(&g_fkRot[bone as usize], c.wire_axis[k]);
                let delta = quat_from_to(&[native_axis.x, native_axis.y, native_axis.z], &[direction_model.x, direction_model.y, direction_model.z]);
                let mut rotation = quat_mul(&delta, &g_fkRot[bone as usize]);
                quat_norm(&mut rotation);
                let pos = [model.x, model.y, model.z];
                model_position(buffer, bone, &pos);
                let parent = g_VRBoneParent[bone as usize] as usize;
                write_local_rot(buffer, bone, &g_fkRot[parent], &rotation);
                let scale = bone12(buffer, bone);
                (*scale)[8] = 1.0;
                (*scale)[9] = 1.0;
                (*scale)[10] = 1.0;
                g_fkPos[bone as usize] = pos;
                g_fkRot[bone as usize] = rotation;
                output.points[side][k] = c.dynamics.point[k];
            }
        } else if g_VRCyberwareFamily == 2 {
            let s = SIDES[side];
            let mut tip = -1;
            let mut last = -1;
            let name = if side != 0 { "r_blade05_JNT" } else { "l_blade05_JNT" };
            let last_name = if side != 0 { "r_blade04_JNT" } else { "l_blade04_JNT" };
            for (i, bone) in MANTIS_DEPLOYMENT.iter().enumerate() {
                if bone.name == name {
                    tip = DEPLOYMENT_INDICES[i];
                }
                if bone.name == last_name {
                    last = DEPLOYMENT_INDICES[i];
                }
            }
            if valid(s.blade_joint) && valid(tip) {
                output.deployment[side] = mantis_deploy(side);
                output.count[side] = 2;
                output.points[side][0] = world(s.blade_joint);
                output.points[side][1] = world(tip);
                // r81, for MEL-18's boxes (the melee thread's r82): past the chain's two points, which stay its count
                // (VRCyberwareFrame is unchanged), VRCyberwarePoint gives 2, the blade's visible tip, and 3, a point
                // MANTIS_BACK m from the hinge towards the blade's back (its flat lies between the line 0..1 and 5.6 cm
                // that way). The mirrored right rig has the blade along -X and its back along -Z.
                let sign = if side != 0 { -1.0f32 } else { 1.0 };
                if valid(last) {
                    let along = rotated(&world_rot, rotated(&g_fkRot[last as usize], v3(sign * MANTIS_TIP_PAST_BLADE04, 0.0, 0.0)));
                    output.points[side][2] = world(last) + along;
                }
                let back = rotated(&world_rot, rotated(&g_fkRot[s.blade_joint as usize], v3(0.0, 0.0, sign * MANTIS_BACK)));
                output.points[side][3] = output.points[side][0] + back;
                if valid(last) {
                    static TOLD: AtomicBool = AtomicBool::new(false);
                    if !TOLD.swap(true, Ordering::Relaxed) {
                        cvr_host::log!(
                            "[cyberware] the Mantis Blades' visible tip and back for the hit boxes (r81, VRCyberwarePoint 2 and 3): first this session the {} blade, its tip {:.1} cm past its last joint (blade05), {:.1} cm from its hinge\n",
                            if side != 0 { "right" } else { "left" },
                            100.0 * length(output.points[side][2] - output.points[side][1]),
                            100.0 * length(output.points[side][2] - output.points[side][0])
                        );
                    }
                }
            }
        } else if g_VRCyberwareFamily == 1 && valid(c.knuckle) {
            let [a, b] = fist_segment(world(c.hand), world(c.knuckle));
            output.count[side] = 2;
            output.points[side][0] = a;
            output.points[side][1] = b;
        } else if g_VRCyberwareFamily == 4 && side == 0 && valid(LAUNCHER_AMMO) && valid(LAUNCHER_MUZZLE) && valid(LAUNCHER_BASE) {
            output.count[side] = 2;
            output.points[side][0] = world(LAUNCHER_MUZZLE);
            // The housing's +Z: the housing lies along the forearm.
            let direction = rotated(&world_rot, rotated(&g_fkRot[LAUNCHER_BASE as usize], v3(0.0, 0.0, 1.0)));
            output.points[side][1] = output.points[side][0] + direction * 0.4;
        }
    }
    if advance {
        WIRE_EPOCH = epoch;
        WIRE_STAMP = now;
        WIRE_ORIGIN = origin;
        WIRE_ORIGIN_VALID = true;
    }
    VRIK_ApplyWireTracks(tracks, trackCount);
    if g_VRCyberwareFamily == 3 {
        VRIK_ComputeFK(buffer, VRIK_FKCount());
    }
    let _lock = FRAME_MUTEX.lock();
    FRAME = output;
}

/// Extend the wrist-to-MCP knuckle segment forward by `FIST_TIP_EXTEND_M` (4.5 cm) along the knuckle axis.
pub(crate) fn fist_segment(hand_w: Vec3, knuckle_w: Vec3) -> [Vec3; 2] {
    let d = knuckle_w - hand_w;
    let l = length(d);
    let tip = if l > 0.01 { knuckle_w + d * (FIST_TIP_EXTEND_M / l) } else { knuckle_w };
    [hand_w, tip]
}

/// Published every frame by `weapon_combat.rs`: true strictly while plain `Wea_Fists` is the active weapon.
pub fn set_fists_equipped(active: bool) {
    FISTS_EQUIPPED.store(active, Ordering::Relaxed);
    // SAFETY: `now_ms()` wraps `GetTickCount64()`.
    FISTS_STAMP.store(if active { unsafe { now_ms() } } else { 0 }, Ordering::Release);
}

/// True while plain `Wea_Fists` is actively equipped in controller VRIK (250 ms staleness guard).
pub unsafe fn fists_equipped() -> bool {
    let stamp = FISTS_STAMP.load(Ordering::Acquire);
    let now = now_ms();
    g_VRBind == 4 && stamp != 0 && now >= stamp && now - stamp < 250 && FISTS_EQUIPPED.load(Ordering::Relaxed)
}

/// Publish dual-hand fist segments into `FIST_FRAME` strictly when `Wea_Fists` is equipped, without touching
/// `FRAME` (so Projectile Launcher or non-cyberware passes keep their exact existing contracts).
pub unsafe fn publish_fists_frame(buffer: *mut u8) {
    if buffer.is_null() || g_VRBind != 4 || !fists_equipped() {
        return;
    }
    if !VRIK_UsesNativeCyberware() {
        VRIK_ComputeFK(buffer, VRIK_FKCount());
    }
    let mut world_pos = [0.0f32; 3];
    let mut world_rot = [0.0f32; 4];
    let mut tracking_yaw = 0.0f32;
    if !VRIK_ReadCurrentBodyFrame(world_pos.as_mut_ptr(), world_rot.as_mut_ptr(), &mut tracking_yaw) {
        return;
    }
    let origin = v3(world_pos[0], world_pos[1], world_pos[2]);
    let now = now_ms();
    let epoch = g_VrikFrameEpoch.load(Ordering::Relaxed);
    let mut output = Frame::ZERO;
    output.family = 1;
    output.epoch = epoch;
    output.stamp = now;
    output.body_origin = origin;
    let world = |bone: i32| origin + rotated(&world_rot, position(bone));
    for side in 0..2usize {
        let c = &COMBAT[side];
        if !valid(c.hand) || !valid(c.knuckle) {
            continue;
        }
        let raw = v3(g_VRHandRawModel[side][0], g_VRHandRawModel[side][1], g_VRHandRawModel[side][2]);
        output.wrists[side] = origin + rotated(&world_rot, raw);
        let raw_rotation = g_VRHandRawRot[side];
        let mut hr = quat_mul(&world_rot, &raw_rotation);
        quat_norm(&mut hr);
        output.hand_rotation[side] = hr;
        let [a, b] = fist_segment(world(c.hand), world(c.knuckle));
        output.count[side] = 2;
        output.points[side][0] = a;
        output.points[side][1] = b;
    }
    let _lock = FRAME_MUTEX.lock();
    FIST_FRAME = output;
}

/// Read the latest dual-hand `Wea_Fists` frame if fresh (<= 150 ms).
pub fn read_fists_frame() -> Option<Frame> {
    let _lock = FRAME_MUTEX.lock();
    // SAFETY: guarded by `FRAME_MUTEX`; `now_ms()` wraps `GetTickCount64()`.
    let f = unsafe {
        let now = now_ms();
        if g_VRBind != 4 || FIST_FRAME.family != 1 || now < FIST_FRAME.stamp || now - FIST_FRAME.stamp > 150 {
            return None;
        }
        FIST_FRAME
    };
    Some(f)
}

/// One point of the latest dual-hand `Wea_Fists` frame (side 0 left / 1 right, index 0 wrist / 1 extended knuckle).
pub fn fist_point(side: i32, index: i32) -> Option<[f32; 3]> {
    if !(0..=1).contains(&side) || !(0..=1).contains(&index) {
        return None;
    }
    let f = read_fists_frame()?;
    if index >= f.count[side as usize] {
        return None;
    }
    let p = f.points[side as usize][index as usize];
    Some([p.x, p.y, p.z])
}

#[no_mangle]
pub unsafe extern "C" fn cvr_cyberware_read_frame(out: *mut Frame) -> bool {
    let _lock = FRAME_MUTEX.lock();
    let now = now_ms();
    if g_VRBind != 4 || FRAME.family == 0 || FRAME.family != g_VRCyberwareFamily || now < FRAME.stamp || now - FRAME.stamp > 150 {
        return false;
    }
    *out = FRAME;
    true
}

#[no_mangle]
pub unsafe extern "C" fn cvr_cyberware_launcher_line(origin: *mut f32, direction: *mut f32) -> bool {
    // The rig keeps the launcher's bones while it is installed: selected is what makes the left trigger fire it.
    let mut value = Frame::ZERO;
    if cvr_cyberware_selected_kind() != 4
        || super::weapon_arm::cvr_anim_is_head_aim_weapon_active()
        || !cvr_cyberware_read_frame(&mut value)
        || value.family != 4
        || value.count[0] != 2
    {
        return false;
    }
    let (start, end) = (value.points[0][0], value.points[0][1]);
    let d = [end.x - start.x, end.y - start.y, end.z - start.z];
    let len = sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
    if !(len > 0.01) {
        return false;
    }
    *origin = start.x;
    *origin.add(1) = start.y;
    *origin.add(2) = start.z;
    for k in 0..3 {
        *direction.add(k) = d[k] / len;
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn cvr_cyberware_wire_deployment(side: i32) -> f32 {
    let mut value = Frame::ZERO;
    if (0..2).contains(&side) && cvr_cyberware_read_frame(&mut value) && value.family == 3 {
        value.deployment[side as usize]
    } else {
        0.0
    }
}

#[no_mangle]
pub unsafe extern "C" fn cvr_cyberware_set_wire_planes(side: i32, epoch: u32, planes: *const Plane) {
    if !(0..=1).contains(&side) || planes.is_null() {
        return;
    }
    let _lock = FRAME_MUTEX.lock();
    if FRAME.family != 3 || FRAME.epoch.wrapping_sub(epoch) > 8 {
        return;
    }
    COLLISION_PLANES[side as usize] = *(planes as *const [Plane; WIRE_COUNT]);
    COLLISION_STAMP[side as usize] = now_ms();
}

#[no_mangle]
pub unsafe extern "C" fn cvr_cyberware_muscle_pulse(side: i32, duration: f32) {
    if !(0..=1).contains(&side) || !duration.is_finite() {
        return;
    }
    let milliseconds = (clamp(duration, 0.0, 1.5) * 1000.0) as u64;
    MUSCLE_PULSE[side as usize].store((now_ms() << 16) | milliseconds, Ordering::Release);
}

#[no_mangle]
pub unsafe extern "C" fn cvr_cyberware_select(kind: i32) {
    SELECTED_KIND.store(if (0..=5).contains(&kind) { kind } else { 0 }, Ordering::Relaxed);
    SELECTED_STAMP.store(now_ms(), Ordering::Release);
}

#[no_mangle]
pub unsafe extern "C" fn cvr_cyberware_selected_kind() -> i32 {
    let stamp = SELECTED_STAMP.load(Ordering::Acquire);
    let now = now_ms();
    if g_VRBind == 4 && now >= stamp && now - stamp < 250 {
        SELECTED_KIND.load(Ordering::Relaxed)
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn cvr_cyberware_publish_grips(left: bool, right: bool) {
    RAW_GRIP[0].store(left, Ordering::Relaxed);
    RAW_GRIP[1].store(right, Ordering::Relaxed);
}

#[no_mangle]
pub unsafe extern "C" fn cvr_cyberware_collision_info(values: *mut f32) {
    let _lock = FRAME_MUTEX.lock();
    *values = 0.0;
    *values.add(1) = 0.0;
    for side in 0..2 {
        for plane in COLLISION_PLANES[side].iter() {
            if plane.valid {
                *values.add(side) += 1.0;
            }
        }
    }
    let stamp = COLLISION_STAMP[0].max(COLLISION_STAMP[1]);
    *values.add(2) = if stamp != 0 { now_ms().wrapping_sub(stamp) as f32 } else { -1.0 };
    *values.add(3) = ((if grip(0) { 1 } else { 0 }) | (if grip(1) { 2 } else { 0 })) as f32;
}

/// One step of a line the caller holds (cvr::cyberware::Wire's layout): the parity trace steps the C++ and the Rust
/// simulation on the same inputs.
#[no_mangle]
pub unsafe extern "C" fn cvr_cyberware_wire_step(
    wire: *mut Wire,
    anchor: *const f32,
    direction: *const f32,
    grip: bool,
    dt: f32,
    length: f32,
    carry: *const f32,
) {
    let v = |p: *const f32| v3(*p, *p.add(1), *p.add(2));
    (*wire).step(v(anchor), v(direction), grip, dt, length, v(carry));
}

/// MNT-05 (r79): the real hand's distance (m) from its calibrated shoulder, the vector VRIK_BuildHandTarget (arm.rs)
/// takes for the hand's target: the controller (`vr_pos`) turned into the body's frame by the head's (`hmd_rel`, a
/// near-zero one taken as none), less the T-pose's shoulder (`shoulder_body`), before any scale or offset.
pub fn real_hand_distance(shoulder_body: &V3, hmd_rel: &Q, vr_pos: &V3) -> f32 {
    let mut hq = *hmd_rel;
    if (hq[0] * hq[0] + hq[1] * hq[1] + hq[2] * hq[2] + hq[3] * hq[3]) > 1e-4 {
        quat_norm(&mut hq);
    } else {
        hq = [0.0, 0.0, 0.0, 1.0];
    }
    let c = quat_rotate_vec(&hq, vr_pos);
    let d = [c[0] - shoulder_body[0], c[1] - shoulder_body[1], c[2] - shoulder_body[2]];
    sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2])
}

/// MNT-05 (r79): pose_hook's report of a hand (side 0 left, 1 right) each frame its arm is built from the controller,
/// with the same shoulder, head and controller as that hand's VRIK_BuildHandTarget, and the T-pose's arm for it.
///
/// # Safety
/// Reads the rig's calibration globals, from the pose hook's thread.
pub(super) unsafe fn note_real_hand(side: usize, shoulder_body: &V3, hmd_rel: &Q, vr_pos: &V3) {
    let arm = if side != 0 { g_VRUserArmLenR } else { g_VRUserArmLenL };
    cvr_settings::mantis::note_hand(side, real_hand_distance(shoulder_body, hmd_rel, vr_pos), arm);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stowing_keeps_the_hinge_attached_at_every_step() {
        for right in [false, true] {
            for link in [62., 115., 156.] {
                for step in 0..=100 {
                    let h = folded_hinge(right, hinge_turn(right, link, 9.), step as f32 / 100.).unwrap();
                    let len = |v: V3| dot3(&v, &v).sqrt();
                    assert!((len(sub3(&h.blade_to, &h.link_pivot)) - len(sub3(&h.blade_from, &h.link_pivot))).abs() < 1e-5);
                    for q in [h.blade, h.link] {
                        assert!((q.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 1e-5);
                    }
                }
            }
        }
    }
    #[test]
    fn fist_segment_extends_knuckle_forward_by_45mm() {
        let hand = v3(0.0, 0.0, 0.0);
        let knuckle = v3(0.0, 0.0815, 0.0);
        let [a, b] = fist_segment(hand, knuckle);
        assert!((a.y - 0.0).abs() < 1e-6);
        assert!((b.y - (0.0815 + FIST_TIP_EXTEND_M)).abs() < 1e-6);
        // Degenerate zero-length falls back cleanly without NaN.
        let [_, d] = fist_segment(hand, hand);
        assert!(d.x.is_finite() && d.y.is_finite() && d.z.is_finite());
    }

    #[test]
    fn planted_tip_uses_the_real_slide_range_on_both_arms() {
        for side in [-1., 1.] {
            let short = [0.28 * side, 0., 0.];
            let long = [0.64 * side, 0., 0.];
            for angle in [-0.75_f32, -0.42, 0., 0.65] {
                for reach in [0.23, 0.28, 0.34, 0.50, 0.64, 0.70] {
                    let dir = [side * angle.cos(), 0., angle.sin()];
                    let (extension, q) = plant_solution(short, long, dir.map(|d| d * reach)).unwrap();
                    assert!((0.0..=1.0).contains(&extension));
                    let p = quat_rotate_vec(&q, &[side * (0.28 + 0.36 * extension), 0., 0.]);
                    let expected = dir.map(|d| d * reach.clamp(0.28, 0.64));
                    for i in 0..3 {
                        assert!((p[i] - expected[i]).abs() < 0.001);
                    }
                }
            }
        }
    }

    #[test]
    fn planted_tip_rejects_bad_or_backward_anchors() {
        for p in [[0.; 3], [-0.5, 0., 0.], [f32::NAN, 0., 0.], [3., 0., 0.]] {
            assert!(plant_solution([0.29, 0., 0.], [0.60, 0., 0.], p).is_none());
        }
    }
}
