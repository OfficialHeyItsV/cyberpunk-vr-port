//! Deflect aim for the 2.50 edition.
//!
//! What the game does (its scripts: damageManager.script, damageSystem.script ProcessBulletBlockAndDeflect and
//! ProcessBulletDeflect): a bullet that hits V while V blocks (stat IsBlocking 1) or parries (IsDeflecting 1) with a
//! blade in the right hand is deflected when the Reflexes perk Bullet Deflect is bought (Reflexes_Right_Perk_2_1, with
//! Reflexes_Right_Milestone_2 at level 2) and V's stamina is above Reflexes_Right_Milestone_2_StaminaDeflectPerc of the
//! pool; else it is only blocked. The deflected shot is a new attack along the crosshair
//! (TargetingSystem.GetDefaultCrosshairData: its origin and forward), its origin moved at random by an offset that grows
//! as stamina drops; in Bullet Time (Reflexes_Right_Perk_2_3 with time slowed) and on a parry the game sends it to the
//! enemy nearest the crosshair instead.
//!
//! In the headset the port tilts that crosshair ray down to the vertical centre of the headset's picture (cvr-rig
//! weapon_aim.rs center_head_gaze, for the scanner, the interaction prompts, looting and smart-gun locking), so deflected
//! bullets went that much under the eye-tracker calibration dot, which is drawn straight ahead of the headset (cvr-render
//! foveated_gaze.rs, the view's forward). MEL-37 leaves the shared ray alone: only while the game runs
//! DamageSystem.ProcessBulletBlockAndDeflect (a count on this thread, before and after it), GetDefaultCrosshairData's
//! answer for the player has its forward replaced by the camera's own (the headset's straight ahead; its origin and w
//! are the game's), so the deflected bullet leaves along the calibration dot's line. Bullet Time and parries still go
//! to the nearest enemy, as the game sends them. The first deflect of a launch is logged with how far the line moved.
//!
//! While a deflect would happen, each frame the same straight-ahead line is traced from the camera (1 m ahead, 60 m on;
//! the "Bullet" query, else "Camera", else "Sight Blocker", the one that last hit first) and the point it reaches, in
//! the camera's axes, goes to the overlay (cvr-render overlay_deflect.rs), which draws a faint white dot there in both
//! eyes: on the calibration dot, at the depth of what it covers. Not blocking, no blade in the right hand, no perk, too
//! little stamina or the game paused: no dot. The first dot of a launch is logged, its trace's first hit (or 90 frames
//! with none), and once each reason a block showed none.
use super::lobby_rtti::{self as rt, A};
use super::menu_rt as r;
use super::view::{self, V3};
use crate::script_call::Value;
use crate::script_hooks::{Call, HookFn, Kind};
use red4ext_abi::handle::Handle;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

/// The straight-ahead line is traced from this far ahead of the camera (clear of V's own body and the blade held up in
/// front of the face), to RAY_M; with nothing hit the dot is NO_HIT_M away.
const RAY_FROM_M: f64 = 1.0;
const RAY_M: f64 = 60.0;
const NO_HIT_M: f64 = 30.0;
/// The traces tried in turn (the port's other world rays do the same), from the one that hit last (PICK).
const PRESETS: [&str; 3] = ["Bullet", "Camera", "Sight Blocker"];
static PICK: AtomicUsize = AtomicUsize::new(0);
/// The dot's trace: its first hit said (bit 1), 90 frames with none said (bit 2); the frames with none so far.
static TRACE_SAID: AtomicU32 = AtomicU32::new(0);
static TRACE_MISSES: AtomicU32 = AtomicU32::new(0);
const MISSES_TO_SAY: u32 = 90;
thread_local! {
    /// MEL-37: inside DamageSystem.ProcessBulletBlockAndDeflect on this thread (its depth).
    static IN_DEFLECT: Cell<u32> = const { Cell::new(0) };
}
/// The deflects whose line was moved this launch; the camera failing inside one, said once.
static MOVED: AtomicU32 = AtomicU32::new(0);
static MOVE_FAILED_SAID: AtomicBool = AtomicBool::new(false);
/// The perk's answer, asked again after a second: (when, bought).
static PERK: Mutex<(f64, bool)> = Mutex::new((-10.0, false));
/// Whether the dot was shown last frame; the dots shown this launch.
static SHOWN: AtomicBool = AtomicBool::new(false);
static SHOWS: AtomicU32 = AtomicU32::new(0);
/// The reasons a block showed no dot, each logged once a launch (bits: 1 no blade, 2 no perk, 4 too little stamina,
/// 8 no camera).
static NONE_SAID: AtomicU32 = AtomicU32::new(0);

fn hide() {
    if SHOWN.swap(false, Relaxed) {
        cvr_render::overlay_deflect::hide();
    }
}
fn none_because(bit: u32, why: &str) {
    if NONE_SAID.fetch_or(bit, Relaxed) & bit == 0 {
        cvr_host::log!("[melee] blocking, no deflect dot: {why} (MEL-36)\n");
    }
}
/// Bullet Deflect bought (Reflexes_Right_Milestone_2 at level 2 and Reflexes_Right_Perk_2_1), asked once a second.
fn perk_bought(pl: &Handle, now: f64) -> bool {
    let mut g = PERK.lock().unwrap_or_else(|p| p.into_inner());
    if now >= g.0 && now - g.0 < 1.0 {
        return g.1;
    }
    let data = rt::static_obj("PlayerDevelopmentSystem", "GetData", &[A::H(pl)]);
    let level = |perk: &str| rt::num(&data, "IsNewPerkBought", &[A::N(r::ev("gamedataNewPerkType", perk))]).unwrap_or(0.0);
    let bought = !data.is_null() && level("Reflexes_Right_Milestone_2") >= 2.0 && level("Reflexes_Right_Perk_2_1") > 0.0;
    *g = (now, bought);
    bought
}
/// V's stamina is above the share a deflect needs (else the bullet is only blocked).
fn stamina_to_deflect(id: u64) -> bool {
    let pools = super::game_system("GetStatPoolsSystem");
    let sid = [id, 0u64];
    let current = rt::num(&pools, "GetStatPoolValue", &[A::P(sid.as_ptr().cast()), A::N(r::ev("gamedataStatPoolType", "Stamina")), A::B(false)]);
    let Some(current) = current else { return true };
    current > super::melee::stat(id, "Stamina") * super::melee::stat(id, "Reflexes_Right_Milestone_2_StaminaDeflectPerc")
}
/// The first hit of the line from `a` to `b`: the remembered trace first, then the others; the hit and its trace.
fn trace(a: V3, b: V3) -> Option<(V3, &'static str)> {
    let sq = super::game_system("GetSpatialQueriesSystem");
    if sq.is_null() {
        return None;
    }
    let start = PICK.load(Relaxed) % PRESETS.len();
    for n in 0..PRESETS.len() {
        let i = (start + n) % PRESETS.len();
        if let Ok(Some(p)) = view::raycast(sq.instance, "SyncRaycastByQueryPreset", a, b, PRESETS[i], &[Value::Bool(false), Value::Bool(false)]) {
            PICK.store(i, Relaxed);
            return Some((p, PRESETS[i]));
        }
    }
    None
}
/// MEL-37: the point the headset's straight-ahead line (the camera's forward, where the eye calibration dot is drawn)
/// reaches, in the active camera's axes (x right, y forward, z up).
fn straight_ahead_point() -> Option<[f32; 3]> {
    let (camera, ahead, up) = view::camera_axes().ok().flatten()?;
    let ahead = view::norm(ahead)?;
    let at = |m: f64| -> V3 { [camera[0] + ahead[0] * m, camera[1] + ahead[1] * m, camera[2] + ahead[2] * m] };
    let hit = trace(at(RAY_FROM_M), at(RAY_M));
    let point = hit.map_or_else(|| at(NO_HIT_M), |(p, _)| p);
    let right = view::norm(view::cross(ahead, up))?;
    let local = [view::depth(point, camera, right), view::depth(point, camera, ahead), view::depth(point, camera, up)];
    let far = (local[0] * local[0] + local[1] * local[1] + local[2] * local[2]).sqrt();
    match hit {
        Some((_, preset)) => {
            TRACE_MISSES.store(0, Relaxed);
            if TRACE_SAID.fetch_or(1, Relaxed) & 1 == 0 {
                cvr_host::log!("[melee] the deflect dot's line first hits the world at {far:.1} m, with the {preset} trace (MEL-37)\n");
            }
        }
        None => {
            if TRACE_MISSES.fetch_add(1, Relaxed) + 1 == MISSES_TO_SAY && TRACE_SAID.fetch_or(2, Relaxed) & 2 == 0 {
                cvr_host::log!("[melee] the deflect dot's line hit nothing in 90 frames (open sky, or no trace answers): the dot sits 30 m ahead (MEL-37)\n");
            }
        }
    }
    (local[1] > 0.3 && far.is_finite()).then(|| local.map(|v| v as f32))
}

/// DamageSystem.ProcessBulletBlockAndDeflect, before and after: the deflect's GetDefaultCrosshairData is the one to move.
fn deflect_enter(_call: &mut Call) {
    IN_DEFLECT.with(|d| d.set(d.get() + 1));
}
fn deflect_leave(_call: &mut Call) {
    IN_DEFLECT.with(|d| d.set(d.get().saturating_sub(1)));
}
/// MEL-37: TargetingSystem.GetDefaultCrosshairData (after), inside a bullet's block-and-deflect only: the player's
/// crosshair forward becomes the camera's (the headset's straight ahead, the calibration dot's line); the origin and the
/// forward's w stay the game's.
fn straight_ahead_forward(call: &mut Call) {
    if IN_DEFLECT.with(|d| d.get()) == 0 || !r::is_a(&call.arg_handle(0), "PlayerPuppet") {
        return;
    }
    let vector = |i: usize| -> Option<(*mut core::ffi::c_void, [f32; 4])> {
        let (p, ty) = call.arg(i)?;
        // SAFETY: a Vector4 out argument's storage (the caller's own variable), written by the original.
        (ty.name().text() == "Vector4" && !p.is_null()).then(|| (p, unsafe { *(p as *const [f32; 4]) }))
    };
    let (Some((_, origin)), Some((fp, old))) = (vector(1), vector(2)) else { return };
    let Some((camera, ahead, _)) = view::camera_axes().ok().flatten() else {
        if !MOVE_FAILED_SAID.swap(true, Relaxed) {
            cvr_host::log!("[melee] a deflected bullet keeps the game's crosshair line: the camera could not be read (MEL-37)\n");
        }
        return;
    };
    let Some(ahead) = view::norm(ahead) else { return };
    let was = view::norm(view::v3(old));
    let new = [ahead[0] as f32, ahead[1] as f32, ahead[2] as f32, old[3]];
    // SAFETY: as above.
    unsafe { *(fp as *mut [f32; 4]) = new };
    let n = MOVED.fetch_add(1, Relaxed) + 1;
    if let Some(was) = was {
        let cos = (was[0] * ahead[0] + was[1] * ahead[1] + was[2] * ahead[2]).clamp(-1.0, 1.0);
        let deg = cos.acos().to_degrees();
        let up = (ahead[2].clamp(-1.0, 1.0).asin() - was[2].clamp(-1.0, 1.0).asin()).to_degrees();
        let o = view::v3(origin);
        let gap = ((o[0] - camera[0]).powi(2) + (o[1] - camera[1]).powi(2) + (o[2] - camera[2]).powi(2)).sqrt();
        if n == 1 {
            cvr_host::log!(
                "[melee] a deflected bullet goes along the headset's straight-ahead line (the eye calibration dot): {deg:.1} deg from the game's crosshair line, {up:+.1} deg up, its origin {gap:.2} m from the camera (MEL-37)\n"
            );
        }
        cvr_host::vlog!("[melee] deflect {n}: the line moved {deg:.1} deg ({up:+.1} up) onto the headset's straight ahead (MEL-37)\n");
    }
}
/// The hooks on members, in reds_hooks' table.
pub(super) const HOOKS: [(&str, &str, Kind, HookFn); 3] = [
    ("DamageSystem", "ProcessBulletBlockAndDeflect", Kind::Before, deflect_enter),
    ("DamageSystem", "ProcessBulletBlockAndDeflect", Kind::After, deflect_leave),
    ("TargetingSystem", "GetDefaultCrosshairData", Kind::After, straight_ahead_forward),
];

/// Each frame (weapon_combat.rs, after the leap's tick): the dot while a deflect would happen, else none.
pub(super) fn tick(pl: &Handle, paused: bool) {
    if pl.is_null() || paused {
        hide();
        return;
    }
    let id = super::melee::entity_id(pl);
    if id == 0 || !(super::melee::stat(id, "IsBlocking") == 1.0 || super::melee::stat(id, "IsDeflecting") == 1.0) {
        hide();
        return;
    }
    let weapon = super::belt::in_slot(pl, "AttachmentSlots.WeaponRight");
    if !r::is_a(&weapon, "WeaponObject") || !r::b(&weapon, "IsBlade", &[]) {
        none_because(1, "the right hand holds no blade");
        hide();
        return;
    }
    if !perk_bought(pl, super::melee::real_time()) {
        none_because(2, "the Reflexes perk Bullet Deflect is not bought (bullets are only blocked)");
        hide();
        return;
    }
    if !stamina_to_deflect(id) {
        none_because(4, "too little stamina to deflect (bullets are only blocked)");
        hide();
        return;
    }
    let Some(point) = straight_ahead_point() else {
        none_because(8, "the camera's straight-ahead line could not be read");
        hide();
        return;
    };
    cvr_render::overlay_deflect::show(point);
    if !SHOWN.swap(true, Relaxed) {
        let n = SHOWS.fetch_add(1, Relaxed) + 1;
        if n == 1 {
            let far = (point[0] * point[0] + point[1] * point[1] + point[2] * point[2]).sqrt();
            cvr_host::log!(
                "[melee] blocking with Bullet Deflect: a faint white dot marks where deflected bullets go, first at {far:.1} m (MEL-36)\n"
            );
        }
    }
}
