//! Melee nudge for the 2.50 edition.
//!
//! A melee weapon or a Mantis blade held at a living person (MEL-02, MEL-18: the physics hands stop its boxes on their
//! capsules, physhands melee.rs's touch names the capsule) leaves the drawn hand short of the controller: that press --
//! how far the controller is past where the weapon is held -- moves the part the weapon touches, the way the press goes:
//! the head 0.8 of it up to 15 cm, an arm 0.9 of it up to 25 cm, a leg half of it up to 10 cm, the chest 0.3 of it up to
//! 7 cm (cvr_settings::melee_force::nudge_target, times F10's "Pressed body part strength"). A part that gives way lets
//! the weapon follow it on, so it settles where the press and the part's share meet; let go, it eases back in 0.25 s.
//!
//! The pose is cvr-rig's npc_grip, as MEL-03's struck part is moved (npc_grip::strike: an arm or a leg solved to where
//! it is moved, the neck and the spine bent to the head or the chest), in the pressing hand's slot. A stroke's push
//! (MEL-03) takes the slot when it strikes; a hold that hand begins takes it at once. Not a dead body (its ragdoll),
//! not with F10's "Pressing a weapon on someone moves them (MEL-25)" off.
use cvr_rig::vrik::physhands::melee as phys;
use cvr_settings::melee_force as mf;
use red4ext_abi::handle::Handle;
use std::sync::Mutex;

type Q = [f32; 4];

/// A part being pressed: who, which part, where its push began (the entity's model space), how far it is moved now (the
/// world's), when it was last pressed (sim time).
struct Press {
    npc: Handle,
    part: usize,
    base: [f32; 3],
    moved: [f64; 3],
    pressed_at: f64,
    most: f64,
}
#[derive(Default)]
struct State {
    presses: [Option<Press>; 2],
    said: bool,
    lines: u32,
    refused: u32,
}
// SAFETY: the handles are made, used and dropped on the game's main thread (the mechanics' tick).
unsafe impl Send for State {}
static STATE: Mutex<Option<State>> = Mutex::new(None);
fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut g = STATE.lock().unwrap_or_else(|p| p.into_inner());
    f(g.get_or_insert_with(State::default))
}
const LINES: u32 = 30;
/// a touch counts for this long (ms), and a press let go of is dropped after this long (s) or under 3 mm
const TOUCH_MS: u64 = 80;
const LET_GO: f64 = 1.0;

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
fn strike(npc: &Handle, side: usize, part: usize, target: &[f32; 4], begin: bool) -> f32 {
    cvr_rig::vrik::npc_grip::strike(npc, side as i32, part as i32, target, begin, &|| crate::npc_grip_natives::root_object(npc))
}
/// The person's place and turn (the turn normalised), the world's.
fn frame(npc: &Handle) -> Option<([f32; 4], Q)> {
    let e = super::belt::m::<[f32; 4]>(npc, "GetWorldPosition", &[]).ok()?;
    let mut q = super::belt::m::<[f32; 4]>(npc, "GetWorldOrientation", &[]).ok()?;
    let n = (q.iter().map(|v| v * v).sum::<f32>()).sqrt();
    if !(n.is_finite() && n > 0.5) {
        return None;
    }
    q.iter_mut().for_each(|v| *v /= n);
    Some((e, q))
}
fn len(v: &[f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}
/// The press moved on in `side`'s slot: the part placed at its base moved by `moved` (the world's way, turned into the
/// person's model space). Below 0: the slot is no longer this press's.
fn place(p: &Press, side: usize) -> f32 {
    let Some((_, q)) = frame(&p.npc) else { return -1.0 };
    let m = rot(&conj(&q), &[p.moved[0] as f32, p.moved[1] as f32, p.moved[2] as f32]);
    strike(&p.npc, side, p.part, &[p.base[0] + m[0], p.base[1] + m[1], p.base[2] + m[2], 1.0], false)
}
fn let_go(p: &Press, side: usize, why: &str) {
    let _ = strike(&p.npc, side, p.part, &[0.0; 4], false);
    let line = with(|s| {
        s.lines += 1;
        s.lines <= LINES
    });
    if line {
        cvr_host::log!("[melee-nudge] the pressed {} let go ({why}): it was moved {:.0} cm at the most (MEL-25)\n", mf::PART_NAMES[p.part], 100.0 * p.most);
    }
}

/// MEL-22 (r82): a new player (a load): the presses forgotten (their people went with the old world).
pub(super) fn reset() {
    with(|s| s.presses = [None, None]);
}

/// Every frame, for each hand: the part its weapon is pressed on moved with the press, and let go after.
pub(super) fn tick(dt: f64) {
    let on = mf::nudge_on() && mf::collide_on();
    let now = super::melee::sim_time();
    for side in 0..2usize {
        // a stroke's push (MEL-03) has the slot: this press gives way to it
        if super::melee_flinch::busy(side) {
            with(|s| s.presses[side] = None);
            continue;
        }
        let touch = if on && phys::MEET_SHOWN[side].load(core::sync::atomic::Ordering::Relaxed) { phys::touched(side, TOUCH_MS).filter(|o| *o > 0) } else { None };
        let who = touch.and_then(super::hand_collision::person_part);
        let press = phys::lag(side, 100).map(|l| [0, 1, 2].map(|k| f64::from(l.track[k] - l.drawn[k]))).filter(|v| v.iter().all(|x| x.is_finite()));
        let current = with(|s| s.presses[side].take());
        match (who, current) {
            (Some((npc, part, point)), current) => {
                // another person or part than the one pressed: that one let go first
                let mut p = match current {
                    Some(p) if p.npc.instance == npc.instance && p.part == part => p,
                    other => {
                        if let Some(o) = other {
                            let_go(&o, side, "the weapon moved onto another part");
                        }
                        let Some((e, q)) = frame(&npc) else { continue };
                        let base = rot(&conj(&q), &[point[0] - e[0], point[1] - e[1], point[2] - e[2]]);
                        if strike(&npc, side, part, &[base[0], base[1], base[2], 1.0], true) < 0.0 {
                            let line = with(|s| {
                                s.refused += 1;
                                s.refused <= 10
                            });
                            if line {
                                cvr_host::log!("[melee-nudge] the pressed {} could not be moved: a hand holds it, or its rig has no such part (MEL-25)\n", mf::PART_NAMES[part]);
                            }
                            continue;
                        }
                        let first = with(|s| !std::mem::replace(&mut s.said, true));
                        if first {
                            cvr_host::log!(
                                "[melee-nudge] a weapon pressed on someone moves the part it presses (MEL-25): the head, the arms and the legs with the press, the chest less, strength x{:.2} (F10 > Controls > PHYSICAL MELEE)\n",
                                mf::nudge_scale()
                            );
                        }
                        Press { npc, part, base, moved: [0.0; 3], pressed_at: now, most: 0.0 }
                    }
                };
                let target = mf::nudge_target(part, press.unwrap_or([0.0; 3]), p.moved, f64::from(mf::nudge_scale()));
                p.moved = mf::nudge_ease(p.moved, target, dt, true);
                p.most = p.most.max(len(&p.moved));
                p.pressed_at = now;
                if place(&p, side) < 0.0 {
                    continue;
                }
                with(|s| s.presses[side] = Some(p));
            }
            (None, Some(mut p)) => {
                // let go of: eased back, then the slot freed
                p.moved = mf::nudge_ease(p.moved, [0.0; 3], dt, false);
                if !on || len(&p.moved) < 0.003 || !(now - p.pressed_at >= 0.0 && now - p.pressed_at < LET_GO) {
                    let_go(&p, side, if on { "the weapon is off it" } else { "switched off" });
                    continue;
                }
                if place(&p, side) < 0.0 {
                    continue;
                }
                with(|s| s.presses[side] = Some(p));
            }
            (None, None) => {}
        }
    }
}
