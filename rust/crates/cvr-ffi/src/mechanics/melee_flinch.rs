//! Melee flinch for the 2.50 edition.
//!
//! A living person a VR stroke hits plays the game's reaction (MEL-01 picks it by the stroke's force): an animation
//! that does not know where it was struck, nor which way. Here the part the stroke struck -- an arm, a leg, the head
//! or the chest, as the hit's shape names it (its EHitReactionZone; MEL-04 keeps the shape the weapon crossed) -- is
//! also moved from where its animation has it along the stroke and back: in at once, furthest after 70 ms, gone by
//! 0.45 s, as far as the stroke's force (MEL-01's) puts it -- an arm up to 0.2 m, the head or the chest 0.11 m, a leg
//! 0.08 m along the ground -- times F10's strength (F10 > Controls > PHYSICAL MELEE, "Struck body part reacts").
//!
//! The pose is cvr-rig's npc_grip (the hands' hold of a person: an arm or a leg solved to where it is moved, the neck
//! and the spine bent to the head or the chest), as a stroke's push (npc_grip::strike) in the striking hand's slot (the
//! other's when a hold has that one); a hold that hand begins takes the slot at once. A person the blow takes down or
//! kills is not pushed here (MEL-01 pushes the ragdoll), nor a blocked, dodged or harmless stroke, nor a lodged blade.
use super::menu_rt as r;
use cvr_settings::melee_force as mf;
use red4ext_abi::handle::Handle;
use std::sync::Mutex;

type V3 = [f64; 3];
type Q = [f32; 4];

/// A struck part being pushed: where the push began and how far along (the entity's model space), since when.
struct Push {
    npc: Handle,
    side: i32,
    part: i32,
    base: [f32; 3],
    along: [f32; 3],
    onset: f64,
    at: f64,
}
#[derive(Default)]
struct State {
    pushes: [Option<Push>; 2],
    said: bool,
    lines: u32,
    refused: u32,
}
// SAFETY: the handles are made, used and dropped on the game's main thread (the reaction hook, the mechanics' tick).
unsafe impl Send for State {}
static STATE: Mutex<Option<State>> = Mutex::new(None);
fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut g = STATE.lock().unwrap_or_else(|p| p.into_inner());
    f(g.get_or_insert_with(State::default))
}
const LINES: u32 = 40;

fn now() -> f64 {
    // This is an additive tracked gesture. Leave the NPC simulation clock alone.
    super::gesture_time::now()
}
fn conj(q: &Q) -> Q {
    [-q[0], -q[1], -q[2], q[3]]
}
fn rot(q: &Q, v: &[f32; 3]) -> [f32; 3] {
    let u = [q[0], q[1], q[2]];
    let s = q[3];
    let c = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let uv = u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
    let uu = u[0] * u[0] + u[1] * u[1] + u[2] * u[2];
    [0, 1, 2].map(|k| 2.0 * uv * u[k] + (s * s - uu) * v[k] + 2.0 * s * c[k])
}
fn strike(npc: &Handle, side: i32, part: i32, target: &[f32; 4], begin: bool) -> f32 {
    cvr_rig::vrik::npc_grip::strike(npc, side, part, target, begin, &|| crate::npc_grip_natives::root_object(npc))
}

/// The part (npc_grip's: 0 left arm, 1 right arm, 2 left leg, 3 right leg, 4 head, 5 chest) of a hit's reaction zone;
/// the chest for a zone not known.
fn part_of(zone: f64) -> usize {
    let is = |m: &str| zone == r::ev("EHitReactionZone", m);
    if zone < 0.0 {
        5
    } else if is("Head") {
        4
    } else if is("ArmLeft") || is("HandLeft") {
        0
    } else if is("ArmRight") || is("HandRight") {
        1
    } else if is("LegLeft") {
        2
    } else if is("LegRight") {
        3
    } else {
        5
    }
}

/// melee_force.rs reaction: a VR stroke of `force` hit the living `npc` (not blocked, not harmless, not taking it down)
/// in `zone` (EHitReactionZone, -1 not known), at `point` along `motion` (the world's, a unit): its part pushed along
/// the stroke, in the slot of the hand that struck (`side`).
pub(super) fn struck(npc: &Handle, side: i32, zone: f64, point: V3, motion: V3, force: f64, linear: bool) {
    if !mf::flinch_on() || npc.is_null() || !(0..=1).contains(&side) {
        return;
    }
    let scale = f64::from(mf::flinch_scale());
    let part = part_of(zone);
    let stagger = f64::from(mf::stagger_force());
    let (reach, onset) = if linear {
        mf::linear_recoil(force, stagger, part, scale)
    } else {
        (mf::flinch_reach(force, stagger, part, scale), 1.0)
    };
    if !(reach >= 0.005) {
        return;
    }
    let (Ok(e), Ok(mut q)) = (super::belt::m::<[f32; 4]>(npc, "GetWorldPosition", &[]), super::belt::m::<[f32; 4]>(npc, "GetWorldOrientation", &[])) else { return };
    let n = (q.iter().map(|v| v * v).sum::<f32>()).sqrt();
    if !(n.is_finite() && n > 0.5) {
        return;
    }
    q.iter_mut().for_each(|v| *v /= n);
    let inv = conj(&q);
    let world = [(point[0] - f64::from(e[0])) as f32, (point[1] - f64::from(e[1])) as f32, (point[2] - f64::from(e[2])) as f32];
    let base = rot(&inv, &world);
    let mut along = rot(&inv, &[motion[0] as f32, motion[1] as f32, motion[2] as f32]);
    // a leg is pushed along the ground; the head and the chest less up or down than across
    match part {
        2 | 3 => along[2] = 0.0,
        4 | 5 => along[2] *= 0.5,
        _ => {}
    }
    let l = (along.iter().map(|v| v * v).sum::<f32>()).sqrt();
    if !(base.iter().chain(along.iter()).all(|v| v.is_finite()) && l >= 0.15 && l <= 1.01) {
        return;
    }
    let along = along.map(|v| v * reach as f32);
    let target = [base[0], base[1], base[2], 1.0];
    // the striking hand's slot, else the other's (a hold has that one)
    let mut used = -1;
    for s in [side, 1 - side] {
        if strike(npc, s, part as i32, &target, true) >= 0.0 {
            used = s;
            break;
        }
    }
    if used < 0 {
        let line = with(|s| {
            s.refused += 1;
            s.refused <= 10
        });
        if line {
            cvr_host::log!("[melee-flinch] the struck {} could not be pushed: both hands hold it, or its rig has no such part (MEL-03)\n", mf::PART_NAMES[part]);
        }
        return;
    }
    if std::env::var("CVR_MELEE_TRACE").is_ok_and(|v| v == "1") {
        cvr_host::log!("[swing-recoil] part {part} force {force:.5} reach {reach:.6} onset {onset:.6} linear {linear}\n");
    }
    // Start the displacement this tick, including rapid successive hits.
    let at = now() - 0.010;
    let k = mf::recoil_curve(0.010, onset) as f32;
    let _ = strike(npc, used, part as i32, &[base[0] + k * along[0], base[1] + k * along[1], base[2] + k * along[2], 1.0], false);
    let (first, line) = with(|s| {
        // a push of the other slot on the same person ends with this one (one push a person)
        let other = 1 - used as usize;
        let stale = s.pushes[other].as_ref().is_some_and(|p| p.npc.instance == npc.instance);
        if stale {
            if let Some(p) = s.pushes[other].take() {
                let _ = strike(&p.npc, p.side, p.part, &[0.0; 4], false);
            }
        }
        s.pushes[used as usize] = Some(Push { npc: npc.clone(), side: used, part: part as i32, base, along, onset, at });
        s.lines += 1;
        (!std::mem::replace(&mut s.said, true), s.lines <= LINES)
    });
    mf::publish_flinch(mf::PART_NAMES[part], reach as f32);
    if first {
        cvr_host::log!("[melee-flinch] the struck body part reacts (MEL-03): pushed along the stroke and back in 0.45 s, by its force, strength x{:.2} (F10 > Controls > PHYSICAL MELEE)\n", scale);
    }
    if line {
        cvr_host::vlog!(
            "[melee-flinch] the {} struck at {:.2} m up is pushed {:.0} cm along the stroke (force {:.1}) (MEL-03)\n",
            mf::PART_NAMES[part],
            base[2],
            100.0 * reach,
            force
        );
    }
}

/// MEL-33 (r94): the player leaves the world (a load): the struck parts' pushes (each holds its person) let go of while
/// that world still stands.
pub(super) fn reset() {
    let old = with(|s| core::mem::take(&mut s.pushes));
    drop(old);
}
/// MEL-25 (r82): a stroke's push is on in `side`'s slot (melee_nudge.rs leaves the slot to it).
pub(super) fn busy(side: usize) -> bool {
    with(|s| s.pushes.get(side).is_some_and(Option::is_some))
}
/// Every frame: each push moved on along its curve, and let go at its end (or when its slot was taken, or the switch
/// turned off).
pub(super) fn tick() {
    let busy = with(|s| s.pushes.iter().any(Option::is_some));
    if !busy {
        return;
    }
    let t = now();
    for side in 0..2 {
        let Some((npc, s, part, base, along, onset, at)) = with(|st| st.pushes[side].as_ref().map(|p| (p.npc.clone(), p.side, p.part, p.base, p.along, p.onset, p.at))) else { continue };
        let age = t - at;
        let over = !(age >= 0.0 && age < mf::FLINCH_SECS) || !mf::flinch_on() || !super::melee_force::can_flinch(&npc);
        let answer = if over {
            strike(&npc, s, part, &[0.0; 4], false);
            -1.0
        } else {
            let k = mf::recoil_curve(age, onset) as f32;
            strike(&npc, s, part, &[base[0] + along[0] * k, base[1] + along[1] * k, base[2] + along[2] * k, 1.0], false)
        };
        if answer < 0.0 {
            with(|st| {
                if st.pushes[side].as_ref().is_some_and(|p| p.at == at) {
                    st.pushes[side] = None;
                }
            });
        }
    }
}
