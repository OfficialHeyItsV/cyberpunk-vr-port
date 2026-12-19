//! VRIK pose-pass bridge for `crate::melee_slot::MeleeSlotLock`: locks `WeaponRight` / `WeaponLeft` local
//! `(pos, rot)` to the held melee weapon's captured `MeleeIdle` pose across all melee animation states EXCEPT
//! active bullet block/deflect (`MeleeBulletDeflect`).

use super::env::*;
use super::rig::VRIK_UsesNativeCyberware;
use super::state::s_rigRevision;
use super::{a3, a4, br, bt, put3, put4, MAXB};
use crate::melee_slot::MeleeSlotLock;
use core::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static ACTIVE: AtomicBool = AtomicBool::new(false);
static LOCK: Mutex<MeleeSlotLock> = Mutex::new(MeleeSlotLock::new());

extern "C" {
    static g_VRSmokeCigIdx: i32;
    static g_VRSmokeLighterIdx: i32;
    static g_VRSmokeFingerActive: i32;
    static g_VRSmokeFingerActiveL: i32;
    static CyberpunkVR_CarryLeft: i32;
}

fn tick_ms() -> u64 {
    // SAFETY: plain OS millisecond counter.
    unsafe { GetTickCount64() }
}

/// Publish current active melee weapon eligibility from `cvr-ffi/src/mechanics/weapon.rs` once per game frame.
pub fn set_active_melee(eligible: bool, weapon_key: u64, side: usize, can_capture_neutral: bool) {
    let active = eligible && weapon_key != 0 && side <= 1;
    let mut g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    g.set_active(active, weapon_key, side, can_capture_neutral);
    ACTIVE.store(active, Ordering::Release);
}

/// Publish input and weapon identity in one transaction for the animation thread.
pub fn set_knife(key: u64, side: usize, capture: bool, trigger: f32, throw: f32) {
    let mut g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    g.set_active(true, key, side, capture);
    g.knife_input(tick_ms(), trigger, throw);
    ACTIVE.store(g.eligible, Ordering::Release);
}

/// True once `(weapon_key, side)` already has a cached neutral `MeleeIdle` pose for the current rig revision.
pub fn has_cached(weapon_key: u64, side: usize) -> bool {
    let rig_rev = unsafe { s_rigRevision };
    let g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    g.has_cached(weapon_key, side, rig_rev)
}

/// Notify that a bullet was just blocked/deflected/parried with the melee blade (allows `MeleeBulletDeflect` animation).
pub fn notify_bullet_block() {
    let now = tick_ms();
    let mut g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    g.notify_bullet_block_at(now);
}

/// Clear active state and cached neutral poses on player detach / save reload.
pub fn reset() {
    ACTIVE.store(false, Ordering::Release);
    let mut g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    g.reset();
}

/// Apply melee weapon slot lock onto `WeaponRight` / `WeaponLeft` in `bone_buf` on every player pose pass.
pub unsafe fn apply(bone_buf: *mut u8, pose_ladder: bool, carry_left_arm: bool, carry_right_arm: bool) {
    if !ACTIVE.load(Ordering::Acquire) || bone_buf.is_null() {
        return;
    }
    if pose_ladder || VRIK_UsesNativeCyberware() || CyberpunkVR_CarryLeft != 0 || super::sling_carry::is_active() {
        return;
    }
    let now = tick_ms();
    let rig_rev = s_rigRevision;
    let mut g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if !g.eligible {
        return;
    }
    let side = g.active_side as usize;
    if (side == 1 && (carry_right_arm || g_VRSmokeFingerActive != 0))
        || (side == 0 && (carry_left_arm || g_VRSmokeFingerActiveL != 0))
        || super::grasp::grasp_holding(side)
    {
        return;
    }
    let bone = if side == 0 { g_VRSmokeLighterIdx } else { g_VRSmokeCigIdx };
    if !(0..MAXB).contains(&bone) {
        return;
    }
    let anim_pos = a3(bt(bone_buf, bone));
    let anim_rot = a4(br(bone_buf, bone));
    let key = g.active_key;
    let (out, just_captured) = g.process_pass(rig_rev, now, anim_pos, anim_rot);
    if let Some((out_pos, out_rot)) = out {
        put3(bt(bone_buf, bone), &out_pos);
        put4(br(bone_buf, bone), &out_rot);
        if let Some(openness) = g.knife_release() {
            guide_handle(bone_buf, side, openness);
        }
        if just_captured {
            cvr_host::log!(
                "[melee-slot-lock] captured neutral side={} key=0x{:x} pos=({:.4},{:.4},{:.4}) rot=({:.4},{:.4},{:.4},{:.4})\n",
                if side == 0 { "L" } else { "R" },
                key,
                out_pos[0], out_pos[1], out_pos[2],
                out_rot[0], out_rot[1], out_rot[2], out_rot[3]
            );
        }
    }
}

// Blend the current, rig-specific weapon grip toward each joint's local
// rest rotation. The slot and the fingers sample one locked animation phase.
unsafe fn guide_handle(buf: *mut u8, side: usize, openness: [f32;5]) {
    use super::state::{s_referenceModelRot, s_referenceValid};
    use crate::math::{quat_conj, quat_mul};
    const CHAINS: [[i32;3];5] = [[6,11,15],[7,12,16],[8,13,17],[9,14,18],[0,5,10]];
    for (slots,weight) in CHAINS.into_iter().zip(openness) {
        if weight <= 0. { continue; }
        for (slot,gain) in slots.into_iter().zip([1.,1.,0.87]) {
            let bone = super::rig::VRIK_LadderFingerBone(side as i32,slot);
            let valid = |i:i32| (0..g_VRBoneCount.min(MAXB)).contains(&i) && s_referenceValid[i as usize];
            if !valid(bone) { continue; }
            let parent = g_VRBoneParent[bone as usize] as i32;
            if !valid(parent) { continue; }
            let straight = quat_mul(&quat_conj(&s_referenceModelRot[parent as usize]), &s_referenceModelRot[bone as usize]);
            let p = br(buf,bone);
            let q = crate::melee_slot::nlerp_quat(a4(p),straight,weight*gain);
            put4(p,&q);
        }
    }
}
