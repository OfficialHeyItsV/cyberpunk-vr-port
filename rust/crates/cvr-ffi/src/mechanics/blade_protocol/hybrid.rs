//! Hybrid Mode (Blade Protocol 1.5.1): deploy an independent Mantis Blade on the free arm while
//! holding a firearm, katana, or unarmed in the primary hand.
//!
//! - Detects installed `Cyb_MantisBlades` cyberware in `ArmsCW` (cached per equip epoch; detects
//!   Physical/Thermal/Electric/Chemical element & MaxTac appearance).
//! - Yields cleanly to `shared[162]` (magazine reload / two-hand grip) and `vr_healing.rs`.
//! - Drives the 8 pre-baked chunkMask keyframes from `hybrid_bone_poses.lua` on optional ArchiveXL
//!   `pco_mantis_hybrid_{edge,mech,skin}_{left,right}` components when mounted, AND computes the exact
//!   3D blade segment `(base, tip, normal)` natively so Hybrid strikes, parry, wall climb, surface
//!   scratches, heat, and blood work 100% natively with or without optional archives.
//! - Targeted `Attack_GameEffect` hits are filtered strictly in `blade/hooks.rs::process_pipeline`
//!   and respect CyberpunkVRPort's unified `MELEE_PUSHBACK_SPEED = 7.0 m/s` reaction contract.

use super::deploy::FlickDetector;
use super::{
    len3, norm3, play_haptic, play_sound, qmul, qrot, sub3, v3_add, v3_mul, BladeGeom,
    Config, HandWorldSnapshot,
};
use crate::mechanics::lobby_rtti::{self as rt, Val, A};
use crate::mechanics::menu_rt as r;
use red4ext_abi::cname::CName;
use red4ext_abi::handle::{Handle, WeakHandle};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

const HYBRID_OPEN_SECS: f32 = 0.28;
const HYBRID_CLOSE_SECS: f32 = 0.30;
const HYBRID_FLICK_COOLDOWN: f64 = 0.42;
const HYBRID_SWING_SPEED: f32 = 1.85;
const HYBRID_STRONG_SPEED: f32 = 4.6;
const HYBRID_HIT_COOLDOWN: f64 = 0.24;
const HYBRID_BLADE_LEN: f32 = 0.44;

/// Exact 8-keyframe chunkMasks from Blade Protocol 1.5.1 `hybrid_bone_poses.lua`.
const HYBRID_MECH_MASKS: [u64; 8] = [
    2047,
    63_551,
    2_031_679,
    65_011_775,
    2_080_374_847,
    66_571_993_151,
    2_130_303_778_879,
    68_169_720_922_175,
];
const HYBRID_EDGE_MASKS: [u64; 8] = [
    7,
    56,
    448,
    3_584,
    28_672,
    229_376,
    1_835_008,
    14_680_064,
];
const HYBRID_SKIN_MASKS: [u64; 8] = [
    127,
    911,
    7_183,
    57_359,
    458_767,
    3_670_031,
    29_360_143,
    234_881_039,
];

/// Exact blade3 local offsets (x, y, z) and orientations (i, j, k, r) in wrist frame (`hybrid_bone_poses.lua`).
const BLADE3_POSE: [[([f32; 3], [f32; 4]); 8]; 2] = [
    [
        ([-0.085014, 0.080850, 0.087952], [-0.1395805, 0.0151673, -0.1537378, 0.9780858]),
        ([-0.062086, 0.140630, 0.020627], [-0.5710343, 0.0179805, -0.1032952, 0.8142031]),
        ([-0.048669, 0.150161, 0.022606], [-0.5391563, -0.0687525, -0.1834425, 0.8191047]),
        ([-0.034815, 0.153913, 0.044913], [-0.4891222, -0.1186981, -0.2324100, 0.8322595]),
        ([-0.034782, 0.135150, 0.092443], [-0.4270616, -0.0376628, -0.1216002, 0.8952169]),
        ([-0.019250, 0.100543, 0.132415], [-0.3309674, 0.0206412, -0.0306776, 0.9429175]),
        ([0.024209, 0.073087, 0.179366], [-0.1899587, 0.0025919, -0.0008034, 0.9817883]),
        ([0.037260, 0.064608, 0.194095], [-0.1593044, -0.0044767, -0.0206341, 0.9870037]),
    ],
    [
        ([0.086952, -0.082251, -0.086100], [-0.1395730, 0.0151613, -0.1537384, 0.9780869]),
        ([0.064024, -0.142028, -0.018777], [-0.5710278, 0.0179759, -0.1032947, 0.8142078]),
        ([0.050607, -0.151559, -0.020755], [-0.5391500, -0.0687589, -0.1834400, 0.8191088]),
        ([0.036754, -0.155311, -0.043062], [-0.4891159, -0.1187059, -0.2324065, 0.8322630]),
        ([0.036721, -0.136549, -0.090592], [-0.4270545, -0.0376680, -0.1215988, 0.8952202]),
        ([0.021188, -0.101943, -0.130564], [-0.3309597, 0.0206382, -0.0306779, 0.9429202]),
        ([-0.022270, -0.074488, -0.177514], [-0.1899507, 0.0025896, -0.0008036, 0.9817899]),
        ([-0.035322, -0.066009, -0.192243], [-0.1592964, -0.0044796, -0.0206342, 0.9870050]),
    ],
];

/// Lock-free flag read by `vr_healing.rs::left_hand_free()` so healing never spawns inside an open Hybrid blade.
static LEFT_HYBRID_OPEN: AtomicBool = AtomicBool::new(false);

#[inline]
pub fn left_hybrid_open() -> bool {
    LEFT_HYBRID_OPEN.load(Ordering::Acquire)
}

/// Active targeted Hybrid strikes (`attack_ptr -> (target_eid, created_time)`) filtered in `ProcessPipeline`.
#[derive(Clone,Copy)]
struct Contact {
    id: u64, when: f64, side: usize, amount: f32, point: [f32;3],
    vel: [f32;3], base: [f32;3], tip: [f32;3], edge: [f32;3],
    confirmed: bool,
}
static HYBRID_STRIKES: Mutex<Option<HashMap<usize, Contact>>> = Mutex::new(None);

pub fn register_hybrid_attack(ptr: usize, id: u64, when: f64, h: &HybridHitEvent) {
    let mut g = HYBRID_STRIKES.lock().unwrap_or_else(|p| p.into_inner());
    let map = g.get_or_insert_with(HashMap::new);
    map.retain(|_, c| (0.0..1.5).contains(&(when-c.when)));
    map.insert(ptr, Contact { id, when, side:h.side, amount:h.blood_amount, point:h.hit_pos, vel:h.tip_vel,
        base:h.base, tip:h.tip, edge:h.edge, confirmed:false });
}
pub fn lookup_hybrid_target(ptr: usize) -> Option<u64> {
    let now = crate::mechanics::melee::real_time();
    let g = HYBRID_STRIKES.lock().unwrap_or_else(|p| p.into_inner());
    g.as_ref()?.get(&ptr).filter(|c| (0.0..1.5).contains(&(now-c.when))).map(|c| c.id)
}
pub fn confirm(ptr: usize, id: u64, now:f64) {
    let mut g = HYBRID_STRIKES.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(c) = g.as_mut().and_then(|m|m.get_mut(&ptr)) {
        if c.id==id && (0.0..1.5).contains(&(now-c.when)) {c.confirmed=true;}
    }
}
// Only forward an actual damage callback. No blood or piercing from starting
// an effect, and no Blade Protocol lock taken inside the game's damage callback.
pub(super) fn received() -> Option<HybridHitEvent> {
    let c = {
        let mut g=HYBRID_STRIKES.lock().unwrap_or_else(|p| p.into_inner());
        let map=g.as_mut()?;
        let ptr=map.iter().find(|(_,c)| c.confirmed).map(|(ptr,_)|*ptr)?;
        map.remove(&ptr)?
    };
    let npc = crate::mechanics::find_entity(c.id).ok()?;
    if npc.is_null() {return None;}
    Some(HybridHitEvent {npc, side:c.side, hit_pos:c.point, tip_vel:c.vel, base:c.base, tip:c.tip, edge:c.edge,
        blood_amount:c.amount, strong:false, speed:0.0})
}

pub fn clear_hybrid_attacks() {
    if let Ok(mut g) = HYBRID_STRIKES.lock() {
        if let Some(m) = g.as_mut() {
            m.clear();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MantisElement {
    Physical,
    Thermal,
    Electric,
    Chemical,
}

impl MantisElement {
    pub fn prefix(self, max_tac: bool) -> &'static str {
        if max_tac {
            "max_tac"
        } else {
            match self {
                Self::Physical => "default",
                Self::Thermal => "thermal",
                Self::Electric => "electric",
                Self::Chemical => "chemical",
            }
        }
    }
}

#[derive(Default)]
struct HybridComps {
    edge: WeakHandle,
    mech: WeakHandle,
    skin: WeakHandle,
    last_frame: Option<usize>,
    last_visible: Option<bool>,
    last_appearance: Option<String>,
}

pub struct HybridHitEvent {
    pub npc: Handle,
    pub side: usize,
    pub hit_pos: [f32; 3],
    pub tip_vel: [f32; 3],
    pub base: [f32; 3],
    pub tip: [f32; 3],
    pub edge: [f32; 3],
    pub blood_amount: f32,
    pub strong: bool,
    pub speed: f32,
}

pub struct HybridState {
    cached_player_eid: u64,
    last_implant_check: f64,
    pub has_mantis_installed: bool,
    pub implant_id: [u64;2],
    dev_forced: bool,
    pub element: MantisElement,
    pub max_tac: bool,
    pub active_side: Option<usize>,
    pub open: bool,
    pub progress: f32,
    flick: FlickDetector,
    last_toggle_at: f64,
    prev_track_pos: Option<[f32; 3]>,
    prev_tip_world: Option<[f32; 3]>,
    last_hit_at: f64,
    separated: bool,
    comps: [HybridComps; 2],
    fallback: crate::mechanics::consume::WristBlade,
    comps_probed: bool,
    pending_hit: Option<HybridHitEvent>,
    pub strike_count: u32,
    pub toggle_count: u32,
}

impl Default for HybridState {
    fn default() -> Self {
        Self {
            cached_player_eid: 0,
            last_implant_check: -10.0,
            has_mantis_installed: false,
            implant_id: [0;2],
            dev_forced: false,
            element: MantisElement::Physical,
            max_tac: false,
            active_side: None,
            open: false,
            progress: 0.0,
            flick: FlickDetector::default(),
            last_toggle_at: -10.0,
            prev_track_pos: None,
            prev_tip_world: None,
            last_hit_at: -10.0,
            separated: true,
            comps: [HybridComps::default(), HybridComps::default()],
            fallback: Default::default(),
            comps_probed: false,
            pending_hit: None,
            strike_count: 0,
            toggle_count: 0,
        }
    }
}

impl HybridState {
    pub fn take_pending_hit(&mut self) -> Option<HybridHitEvent> {
        self.pending_hit.take()
    }
    pub fn reset(&mut self) {
        self.hide_all_visuals();
        *self = Self::default();
        LEFT_HYBRID_OPEN.store(false, Ordering::Release);
        clear_hybrid_attacks();
    }

    pub fn force_deploy(&mut self, player: &Handle, side: usize, open: bool, instant: bool, now: f64) {
        self.active_side = Some(side.min(1));
        self.open = open;
        self.dev_forced = open;
        if instant {
            self.progress = if open { 1.0 } else { 0.0 };
            if !open {
                self.hide_all_visuals();
            }
        }
        self.last_toggle_at = now;
        self.flick.reset();
        self.toggle_count += 1;
        let mask = if side == 0 { 1 } else { 2 };
        play_sound(player, if open { "w_cyb_mantis_equip" } else { "w_cyb_mantis_unequip" });
        play_haptic(mask, if open { 0.70 } else { 0.42 }, 36.0);
        LEFT_HYBRID_OPEN.store(side == 0 && self.progress > 0.15, Ordering::Release);
    }

    fn probe_implant(&mut self, player: &Handle, now: f64) {
        if self.dev_forced {
            self.has_mantis_installed = true;
            return;
        }
        if now - self.last_implant_check < 2.0 {
            return;
        }
        self.last_implant_check = now;
        self.has_mantis_installed = false;
        self.element = MantisElement::Physical;
        self.max_tac = false;

        let eq = rt::static_call("EquipmentSystem", "GetData", &[A::H(player)])
            .map(|o| Val::of(&o).handle())
            .unwrap_or_else(Handle::null);
        if eq.is_null() {
            return;
        }
        let area = r::ev("gamedataEquipmentArea", "ArmsCW");
        let id = rt::call_typed(&eq, "GetActiveItem", &["gamedataEquipmentArea"], &[A::N(area)])
            .map(|o| r::Id16::of(&Val::of(&o)))
            .unwrap_or_default();
        if !rt::static_call("ItemID", "IsValid", &[id.a()]).is_some_and(|o| Val::of(&o).bool()) {
            return;
        }
        let mantis_ty = r::ev("gamedataItemType", "Cyb_MantisBlades");
        let is_mantis = rt::static_call("WeaponObject", "IsOfType", &[id.a(), A::N(mantis_ty)])
            .is_some_and(|o| Val::of(&o).bool());
        if !is_mantis {
            return;
        }
        self.has_mantis_installed = true;
        self.implant_id = id.0;
        let rec_name = crate::mechanics::belt::record_name(id.tdbid()).unwrap_or_default();
        if rec_name.contains("MaxTac") {
            self.max_tac = true;
        }
        if rec_name.contains("Thermal") {
            self.element = MantisElement::Thermal;
        } else if rec_name.contains("Electric") {
            self.element = MantisElement::Electric;
        } else if rec_name.contains("Chemical") {
            self.element = MantisElement::Chemical;
        }
    }

    fn ensure_components(&mut self, player: &Handle, player_eid: u64) {
        if self.cached_player_eid != player_eid {
            self.fallback.clear();
            self.cached_player_eid = player_eid;
            self.comps = [HybridComps::default(), HybridComps::default()];
            self.comps_probed = false;
            self.last_implant_check = -10.0;
        }
        if self.comps_probed || player.is_null() {
            return;
        }
        self.comps_probed = true;
        const SETS: [[&str; 3]; 2] = [
            ["pco_mantis_hybrid_edge_left", "pco_mantis_hybrid_mech_left", "pco_mantis_hybrid_skin_left"],
            ["pco_mantis_hybrid_edge_right", "pco_mantis_hybrid_mech_right", "pco_mantis_hybrid_skin_right"],
        ];
        for side in 0..2 {
            let find = |n: &str| {
                let c = rt::obj(player, "FindComponentByName", &[A::Name(CName::hashed(n).0)]);
                if c.is_null() { WeakHandle::null() } else { WeakHandle::from_handle(&c) }
            };
            self.comps[side].edge = find(SETS[side][0]);
            self.comps[side].mech = find(SETS[side][1]);
            self.comps[side].skin = find(SETS[side][2]);
        }
    }

    fn hide_all_visuals(&mut self) {
        self.fallback.clear();
        for side in 0..2 {
            self.set_visual_visibility(side, false, 0, 0, false);
        }
    }

    fn set_visual_visibility(&mut self, side: usize, visible: bool, frame_idx: usize, heat_stage: u32, bloody: bool) {
        let c = &mut self.comps[side];
        let edge = c.edge.lock();
        let mech = c.mech.lock();
        let skin = c.skin.lock();
        if edge.is_null() && mech.is_null() && skin.is_null() {
            return;
        }
        if c.last_visible != Some(visible) {
            for comp in [&edge, &mech, &skin] {
                if !comp.is_null() {
                    rt::call(comp, "Toggle", &[A::B(visible)]);
                }
            }
            c.last_visible = Some(visible);
        }
        if !visible {
            return;
        }
        let idx = frame_idx.min(7);
        if c.last_frame != Some(idx) {
            set_chunk_mask(&mech, HYBRID_MECH_MASKS[idx]);
            set_chunk_mask(&edge, HYBRID_EDGE_MASKS[idx]);
            set_chunk_mask(&skin, HYBRID_SKIN_MASKS[idx]);
            c.last_frame = Some(idx);
        }
        if !edge.is_null() && idx == 7 {
            let want = hybrid_appearance_name(self.element, self.max_tac, heat_stage, bloody);
            if c.last_appearance.as_deref() != Some(want.as_str()) {
                crate::engine_objects::component_change_appearance(&edge, CName::hashed(&want).0, false);
                c.last_appearance = Some(want);
            }
        }
    }

    /// Tick Hybrid Mode and return the active Hybrid blade geometry `(side, BladeGeom)` when open.
    pub fn tick(
        &mut self,
        cfg: &Config,
        player: &Handle,
        player_eid: u64,
        mantis_equipped: bool,
        weapon_in_left: bool,
        snap: &HandWorldSnapshot,
        triggers: [f32; 2],
        grips: [f32; 2],
        shared_162: f32,
        heat_stage: u32,
        bloody: bool,
        dt: f32,
        now: f64,
    ) -> Option<(usize, BladeGeom)> {
        // Offhand flicks with another weapon equipped belong to that weapon.
        // Do not even create an arm mesh for the disabled hybrid feature.
        let enabled = cfg.hybrid_enabled.load(Ordering::Relaxed);
        if enabled && !mantis_equipped {
            self.ensure_components(player, player_eid);
            self.probe_implant(player, now);
        }
        if !enabled || mantis_equipped || !self.has_mantis_installed {
            if self.progress > 0.0 || self.open || self.comps.iter().any(|c| c.last_visible == Some(true)) {
                self.open = false;
                self.progress = 0.0;
                self.hide_all_visuals();
            }
            self.active_side = None;
            LEFT_HYBRID_OPEN.store(false, Ordering::Release);
            return None;
        }

        // Free arm is opposite the equipped primary weapon hand.
        let free_side = if weapon_in_left { 1usize } else { 0usize };
        if self.active_side != Some(free_side) {
            self.fallback.clear();
            if let Some(old) = self.active_side {
                self.set_visual_visibility(old, false, 0, 0, false);
            }
            self.active_side = Some(free_side);
            self.open = false;
            self.progress = 0.0;
            self.flick.reset();
            self.prev_track_pos = None;
            self.prev_tip_world = None;
        }

        // Yield cleanly to reload / two-hand grip (`shared[162] >= -0.5`) or VR healing on left arm.
        let yielded = super::hand_occupied(free_side)
            || (shared_162 >= -0.5 && (shared_162.round() as i32) == free_side as i32);
        if yielded && self.open {
            self.open = false;
        }

        let valid = snap.valid && snap.hand_valid[free_side];
        let vel = if valid && dt > 1e-4 && dt <= 0.12 {
            let cur = snap.hand_track_pos[free_side];
            let v = match self.prev_track_pos {
                Some(prev) => v3_mul(sub3(cur, prev), 1.0 / dt),
                None => [0.0; 3],
            };
            self.prev_track_pos = Some(cur);
            v
        } else {
            self.prev_track_pos = None;
            self.flick.reset();
            [0.0; 3]
        };

        // A running/climbing chord must never retract the planted blade.
        let trig_held = triggers[free_side] >= 0.52 && grips[free_side] < 0.32
            && !super::traversal::climbing(free_side);
        if !yielded && trig_held && valid && (now - self.last_toggle_at) >= HYBRID_FLICK_COOLDOWN {
            let sens = if self.open {
                cfg.close_sensitivity.load(Ordering::Relaxed)
            } else {
                cfg.open_sensitivity.load(Ordering::Relaxed)
            };
            if self.flick.gesture(vel, dt, sens, free_side, self.open, snap) {
                self.open = !self.open;
                self.last_toggle_at = now;
                self.toggle_count += 1;
                self.flick.reset();
                let mask = if free_side == 0 { 1 } else { 2 };
                play_sound(player, if self.open { "w_cyb_mantis_equip" } else { "w_cyb_mantis_unequip" });
                play_haptic(mask, if self.open { 0.70 } else { 0.44 }, 36.0);
            }
        } else {
            self.flick.reset();
        }

        let target = if self.open { 1.0 } else { 0.0 };
        let dur = if self.open { HYBRID_OPEN_SECS } else { HYBRID_CLOSE_SECS };
        if (self.progress - target).abs() > 1e-4 {
            let step = dt / dur;
            self.progress = if target > self.progress {
                (self.progress + step).min(1.0)
            } else {
                (self.progress - step).max(0.0)
            };
        } else {
            self.progress = target;
        }

        LEFT_HYBRID_OPEN.store(free_side == 0 && self.progress > 0.15, Ordering::Release);

        let visible = self.progress > 0.04;
        let frame_idx = ((self.progress * 7.0).round() as usize).min(7);
        self.set_visual_visibility(free_side, visible, frame_idx, heat_stage, bloody);

        // The optional pco components are absent on a stock 2.50 install.
        // Use our own rigid mesh and the same aim axis for display and contact.
        let standalone = self.comps[free_side].edge.lock().is_null();
        // A controller grip is not the forearm axis. Match the solved hand
        // used by fists and Gorilla Arms, including the user's grip adjustment.
        let mut wrist = snap.hand_world_pos[free_side];
        let forward = norm3(snap.hand_fwd[free_side]);
        let vertical = norm3(snap.hand_up[free_side]);
        let mut axis = forward;
        let mut up = vertical;
        if standalone {
            // Neutral OpenXR grip correction while a fresh joint frame is loading.
            axis = norm3(v3_mul(v3_add(forward, vertical),-1.0));
            if let Some(f) = cvr_rig::vrik::cyberware::read_fists_frame().filter(|f| f.count[free_side] == 2) {
                let [a,b] = [0,1].map(|i| {
                    let v = f.points[free_side][i];
                    [v.x,v.y,v.z]
                });
                let bone = sub3(b,a);
                if (0.065..0.22).contains(&len3(bone)) && len3(sub3(wrist,a)) < 0.22 {
                    wrist = a;
                    axis = norm3(bone);
                }
            }
            let lateral = norm3(super::cross3(axis,forward));
            up = norm3(super::cross3(lateral,axis));
            if len3(up) < 0.9 { up = norm3(super::cross3(snap.hand_right[free_side],axis)); }
        }
        let root = v3_add(wrist, v3_add(v3_mul(up, 0.086), v3_mul(axis, 0.012)));
        let ready = if standalone && visible && valid && !yielded {
            let t = self.progress;
            let angle = (1.0 - t*t*(3.0-2.0*t)) * 1.86;
            let dir = v3_add(v3_mul(axis,angle.cos()),v3_mul(up,angle.sin()));
            let normal = v3_add(v3_mul(up,angle.cos()),v3_mul(axis,-angle.sin()));
            self.fallback.place(player,free_side,root,dir,normal)
        } else {
            self.fallback.clear();
            !standalone
        };
        if !ready || !self.open || yielded || self.progress < 0.85 || (standalone && self.progress < 0.999) || !valid {
            self.prev_tip_world = None;
            self.separated = true;
            return None;
        }

        // Compute exact world blade geometry from wrist world pose + `BLADE3_POSE[free_side][7]`.
        let (loc_off, loc_q) = BLADE3_POSE[free_side][7];
        let wrist_pos = snap.hand_world_pos[free_side];
        let wrist_rot = snap.hand_world_rot[free_side];
        let base = if standalone { root } else { v3_add(wrist_pos, qrot(wrist_rot, loc_off)) };
        let blade_q = qmul(wrist_rot, loc_q);
        let fwd_dir = axis;
        let tip = v3_add(base, v3_mul(fwd_dir, HYBRID_BLADE_LEN));
        let normal = if standalone { norm3(super::cross3(axis, up)) } else { norm3(qrot(blade_q, [1.0, 0.0, 0.0])) };

        let prev_tip = self.prev_tip_world.replace(tip).unwrap_or(tip);
        let tip_vel = if dt > 1e-4 && dt <= 0.12 {
            v3_mul(sub3(tip, prev_tip), 1.0 / dt)
        } else {
            [0.0; 3]
        };
        let speed = len3(tip_vel).max(len3(vel)).min(30.0);

        // Targeted Hybrid melee strike when swinging deployed free-arm blade through an NPC.
        let edge_dir = up;
        // A single thrust may travel in both directions through a person.
        // Require real hand motion and re-arm only after separation.
        let traced = probe_hybrid_npc_hit(player, base, tip, prev_tip);
        if traced.is_none() { self.separated = true; }
        if self.separated && len3(vel) >= 0.8 && speed >= HYBRID_SWING_SPEED && (now - self.last_hit_at) >= HYBRID_HIT_COOLDOWN {
            if let Some((npc, hit_pos)) = traced {
                let strong = speed >= HYBRID_STRONG_SPEED;
                {
                    self.last_hit_at = now;
                    self.separated = false;
                    self.pending_hit = Some(HybridHitEvent {
                        npc, strong, speed,
                        side: free_side,
                        hit_pos,
                        tip_vel,
                        base,
                        tip,
                        edge: edge_dir,
                        blood_amount: if strong { 0.28 } else { 0.18 },
                    });
                }
            }
        }

        Some((
            free_side,
            BladeGeom {
                base,
                tip,
                prev_tip,
                normal,
                edge: edge_dir,
                vel: tip_vel,
                speed,
                is_hybrid: true,
                is_katana: false,
                heat_exempt: self.element == MantisElement::Thermal,
            },
        ))
    }
}

pub fn hybrid_appearance_name(element: MantisElement, max_tac: bool, heat_stage: u32, bloody: bool) -> String {
    let base = element.prefix(max_tac);
    if heat_stage > 0 && element != MantisElement::Thermal {
        let s = heat_stage.clamp(1, 30);
        if bloody {
            format!("pco_heat_{base}_{s}_blood")
        } else {
            format!("pco_heat_{base}_{s}")
        }
    } else if bloody {
        format!("pco_blood_{base}")
    } else {
        base.to_string()
    }
}

fn set_chunk_mask(comp: &Handle, mask: u64) {
    if comp.is_null() {
        return;
    }
    if let Some(f) = rt::field(comp, "chunkMask") {
        // SAFETY: `entMeshComponent.chunkMask` is a `Uint64` property on a live component handle.
        unsafe { *(f.ptr as *mut u64) = mask };
    }
}

fn probe_hybrid_npc_hit(player: &Handle, base: [f32; 3], tip: [f32; 3], prev_tip: [f32; 3]) -> Option<(Handle, [f32; 3])> {
    let sq = crate::mechanics::game_system("GetSpatialQueriesSystem");
    if sq.is_null() {
        return None;
    }
    let player_eid = crate::mechanics::melee::entity_id(player);
    for (a, b) in [(prev_tip, tip), (base, tip)] {
        if len3(sub3(b, a)) < 0.015 {
            continue;
        }
        let mut trace = super::TraceHit::default();
        if super::raycast_preset(&sq, a, b, "Melee", false, &mut trace) {
            if !trace.entity.is_null()
                && r::is_a(&trace.entity, "NPCPuppet")
                && crate::mechanics::melee::entity_id(&trace.entity) != player_eid
                && !r::b(&trace.entity, "IsDead", &[])
            {
                return Some((trace.entity, trace.pos));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hybrid_appearance_naming_matches_archive() {
        assert_eq!(hybrid_appearance_name(MantisElement::Physical, false, 0, false), "default");
        assert_eq!(hybrid_appearance_name(MantisElement::Physical, false, 0, true), "pco_blood_default");
        assert_eq!(hybrid_appearance_name(MantisElement::Electric, false, 15, false), "pco_heat_electric_15");
        assert_eq!(hybrid_appearance_name(MantisElement::Physical, true, 30, true), "pco_heat_max_tac_30_blood");
        // Thermal blades never get artificial friction heat stages.
        assert_eq!(hybrid_appearance_name(MantisElement::Thermal, false, 20, false), "thermal");
        assert_eq!(hybrid_appearance_name(MantisElement::Thermal, false, 20, true), "pco_blood_thermal");
    }

    #[test]
    fn hybrid_chunk_masks_monotonically_increase() {
        for i in 1..8 {
            assert!(HYBRID_MECH_MASKS[i] > HYBRID_MECH_MASKS[i - 1]);
            assert!(HYBRID_EDGE_MASKS[i] > HYBRID_EDGE_MASKS[i - 1]);
            assert!(HYBRID_SKIN_MASKS[i] > HYBRID_SKIN_MASKS[i - 1]);
        }
    }
}
