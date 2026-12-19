//! Wall contact, banked sprint and limb coordination for VR traversal.
//! The capsule, tracked view and contact sensors remain under player control.
use super::*;
use crate::math::cross3;
use std::sync::Mutex;
use std::time::Instant;

#[derive(Clone, Copy)]
struct Contact {
    point: V3,
    normal: V3,
    run: Option<V3>,
    stamp: Instant,
    began: Instant,
    released: Option<Instant>,
    travel: f32,
    last: V3,
    pins: [Option<V3>; 2],
}
static CONTACT: Mutex<Option<Contact>> = Mutex::new(None);
static ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn offset(p: V3, d: V3, r: f32) -> V3 {
    std::array::from_fn(|i| p[i] + d[i] * r)
}
fn planar(mut v: V3, n: V3) -> V3 {
    v = offset(v, n, -dot3(&v, &n));
    if norm3(&mut v) < 0.001 {
        [0.; 3]
    } else {
        v
    }
}
pub fn publish(input: Option<(V3, V3, Option<V3>, V3)>) {
    use std::sync::atomic::Ordering::{Acquire, Release};
    if input.is_none() && !ACTIVE.load(Acquire) {
        return;
    }
    let mut state = CONTACT.lock().unwrap_or_else(|p| p.into_inner());
    let now = Instant::now();
    let Some((point, mut normal, run, body)) = input.filter(|(p, n, r, b)| {
        p.iter()
            .chain(n)
            .chain(b)
            .chain(r.iter().flatten())
            .all(|v| v.is_finite())
            && n[2].abs() < 0.56
            && dot3(n, n) > 0.8
    }) else {
        if input.is_none() {
            if let Some(c) = state.as_mut().filter(|c| c.run.is_some()) {
                let t = *c.released.get_or_insert(now);
                if t.elapsed().as_secs_f32() < RELEASE && c.stamp.elapsed().as_millis() < 160 {
                    return;
                }
            }
        }
        *state = None;
        ACTIVE.store(false, Release);
        return;
    };
    norm3(&mut normal);
    let run = run
        .map(|dir| planar(dir, normal))
        .filter(|dir| dot3(dir, dir) > 0.9);
    // A moving blade can settle back into a static cling without a
    // release event. Ease out the run before acquiring the new footholds.
    // Never carry the bank across a corner, teleport or new wall.
    if run.is_none() {
        if let Some(c) = state.as_mut().filter(|c| {
            c.run.is_some()
                && c.stamp.elapsed().as_millis() < 160
                && dot3(&c.normal, &normal) > 0.96
                && dist3(&body, &c.last) < 1.8
        }) {
            let t = *c.released.get_or_insert(now);
            if t.elapsed().as_secs_f32() < RELEASE {
                c.point = point;
                c.stamp = now;
                c.last = body;
                return;
            }
        }
    }
    let valid = state.as_ref().is_some_and(|s| {
        s.stamp.elapsed().as_millis() < 180
            && dot3(&s.normal, &normal) > 0.96
            && dist3(&body, &s.last) < 1.8
            && s.released.is_none()
            && (s.run.is_some() == run.is_some())
            && s.run.zip(run).is_none_or(|(a, b)| dot3(&a, &b) > 0.9)
    });
    if !valid {
        *state = Some(Contact {
            point,
            normal,
            run,
            stamp: now,
            began: now,
            released: None,
            travel: 0.,
            last: body,
            pins: [None; 2],
        });
    } else if let Some(s) = state.as_mut() {
        if let Some(dir) = run {
            s.travel += dot3(&sub3(&body, &s.last), &dir);
        }
        s.last = body;
        s.stamp = now;
        s.point = point;
        s.normal = normal;
        s.run = run;
    }
    ACTIVE.store(true, Release);
}

// Distance drives the pose so both eyes, pauses and generated frames see the
// same stride. There is no animation clock that can get ahead of the wall.
const STRIDE: f32 = 3.10;
const RELEASE: f32 = 0.135;
const Z: V3 = [0., 0., 1.];

fn pulse(c: &Contact, side: usize) -> f32 {
    let t = (c.travel / STRIDE + 0.5 * side as f32).rem_euclid(1.);
    (core::f32::consts::TAU * (t - 0.12)).sin()
}
fn weight(c: &Contact) -> f32 {
    let end = c.released.unwrap_or_else(Instant::now);
    let start = end.saturating_duration_since(c.began).as_secs_f32();
    let fade = c.released.map_or(1., |t| {
        1. - smooth_range(t.elapsed().as_secs_f32(), 0., RELEASE)
    });
    smooth_range(start, 0., if c.run.is_some() { 0.158 } else { 0.105 }) * fade
}
fn running_contact() -> Option<Contact> {
    if !ACTIVE.load(std::sync::atomic::Ordering::Acquire) {
        return None;
    }
    let c = (*CONTACT.lock().unwrap_or_else(|p| p.into_inner()))?;
    (c.run.is_some() && c.stamp.elapsed().as_millis() < 160 && weight(&c) > 0.).then_some(c)
}

pub(crate) fn palm_open() -> f32 {
    running_contact().as_ref().map_or(0., weight)
}

// Steer the elbow around the tracked shoulder-wrist axis. This can never
// change the hit point, weapon aim or the player's free-hand input.
pub(crate) unsafe fn counterbalance(left: bool, axis: V3, pole: &mut V3) {
    let Some(c) = running_contact() else {
        return;
    };
    let Some((view, _, _)) = super::super::hand_body::world_model_frame() else {
        return;
    };
    let dir = c.run.unwrap();
    let wall_left = dot3(&cross3(&dir, &Z), &c.normal) > 0.;
    let inside = wall_left == left;
    let side = if left { 1 } else { 0 };
    let drive = pulse(&c, side);
    let candidate = if inside {
        offset(offset([0., 0., -0.55], dir, -0.86), c.normal, -0.32)
    } else {
        offset(
            offset([0., 0., -0.86], dir, -0.36 + 0.62 * drive),
            c.normal,
            0.32,
        )
    };
    let bent = planar(quat_rotate_vec(&view, &candidate), axis);
    if dot3(&bent, &bent) < 0.99 {
        return;
    }
    let gain = weight(&c) * if inside { 0.54 } else { 0.63 };
    let mut next = offset(*pole, sub3(&bent, pole), gain);
    if norm3(&mut next) > 0.1 {
        *pole = next;
    }
}

fn turn(axis: V3, angle: f32) -> Q {
    let (s, c) = (angle * 0.5).sin_cos();
    [axis[0] * s, axis[1] * s, axis[2] * s, c]
}
fn bank(forward: V3, side: f32, roll: f32, pitch: f32, twist: f32) -> Q {
    let yaw = turn(Z, (-forward[0]).atan2(forward[1]));
    let tip = turn([0., 1., 0.], side * roll.to_radians());
    let lean = turn([1., 0., 0.], -pitch.to_radians());
    // Pitch on a rolled frame pulls the facing direction toward the wall.
    // Solve for the requested horizontal heading after both rotations.
    let (sr, cr) = roll.to_radians().sin_cos();
    let (sp, cp) = pitch.to_radians().sin_cos();
    let swivel = turn(
        Z,
        side * (twist.to_radians().tan() * cp - sr * sp).atan2(cr),
    );
    quat_mul(&yaw, &quat_mul(&tip, &quat_mul(&lean, &swivel)))
}

// Build the chain in scratch space. Rotations are absolute in model space,
// so neither an existing lean nor extra IK passes can compound the bank.
// The skull is the pivot. Translate the pelvis by the exact FK difference
// and counter-rotate both neck joints without touching either camera.
unsafe fn torso(buf: *mut u8, c: &Contact, view: Q, world: V3, model: V3, w: f32) {
    let hanging = c.run.is_none();
    let run = c.run.unwrap_or_else(|| c.normal.map(|x| -x));
    let count = g_VRSpineCount;
    if !(1..=8).contains(&count) || w <= 0. {
        return;
    }
    let n = quat_rotate_vec(&view, &c.normal);
    let forward = planar(quat_rotate_vec(&view, &run), Z);
    if dot3(&forward, &forward) < 0.99 {
        return;
    }
    let side = dot3(&cross3(&forward, &Z), &n).signum();
    let mut joints = [-1; 12];
    joints[0] = g_VRHipsIdx;
    let mut len = 1;
    for i in 0..count as usize {
        joints[len] = g_VRSpineIdx[i];
        len += 1;
    }
    for bone in [g_VRNeckIdx, g_VRNeck1Idx, g_VRHeadBoneIdx] {
        if bone >= 0 {
            joints[len] = bone;
            len += 1;
        }
    }
    if g_VRHeadBoneIdx < 0
        || joints[..len]
            .iter()
            .any(|&b| b < 0 || b >= VRIK_FKCount() || !s_referenceValid[b as usize])
    {
        return;
    }
    let head = g_VRHeadBoneIdx as usize;
    let old_head = g_fkPos[head];
    let old_rot = g_fkRot[head];
    let depth = dot3(&sub3(&world, &c.point), &c.normal) + dot3(&sub3(&old_head, &model), &n);
    // Keep hip clearance for a player leaning in close to the surface.
    let clearance = ((depth - 0.23) / 0.42).clamp(0., 1.);
    let beat = pulse(c, 0);
    let mut parents = [0; 12];
    let mut goal = [[0.; 4]; 12];
    let mut pos = [[0.; 3]; 12];
    let mut desired = [0.; 3];
    let mut bank_scale = clearance;
    let desired_depth = stance_depth(depth);
    // As the head moves away the pelvis follows only part of the distance.
    // Keep the eye fixed, preserving the player's actual room-scale motion.
    let mut climb_pitch = ((desired_depth - depth) * 96.).clamp(-43., 16.);
    let initial_depth = depth - dot3(&sub3(&old_head, &g_fkPos[joints[0] as usize]), &n);
    let blend_depth = initial_depth + (desired_depth - initial_depth) * w;
    for trial in 0..3 {
        for i in 0..len {
            let b = joints[i] as usize;
            if i != 0 {
                let p = g_VRBoneParent[b] as i32;
                let Some(parent) = joints[..i].iter().position(|&x| x == p) else {
                    return;
                };
                parents[i] = parent;
                pos[i] = offset(
                    pos[parent],
                    quat_rotate_vec(&goal[parent], &a3(bt(buf, joints[i]))),
                    1.,
                );
            }
            if b == head {
                goal[i] = old_rot;
                continue;
            }
            let t = (i as f32 / count as f32).min(1.);
            let action = if i == 0 {
                9. + side * beat * 4.
            } else {
                7. - 16. * t - side * beat * 5. * t
            };
            let q = if hanging {
                // Tuck the hips under the body, with a gentler upper back.
                bank(forward, 1., 0., climb_pitch * (1.15 - 0.34 * t), 0.)
            } else {
                bank(
                    forward,
                    side,
                    (35. + 5. * t) * bank_scale,
                    18. + 7. * t + 1.3 * beat.abs(),
                    action,
                )
            };
            let start = g_fkRot[b];
            let mut goal_rot = quat_mul(&q, &s_referenceModelRot[b]);
            if i > count as usize {
                let level = if joints[i] == g_VRNeck1Idx || g_VRNeck1Idx < 0 {
                    0.76
                } else {
                    0.39
                };
                goal_rot = quat_nlerp(&goal_rot, &start, level);
            }
            goal[i] = quat_nlerp(&start, &goal_rot, w);
        }
        desired = sub3(&old_head, &pos[len - 1]);
        if !desired.iter().all(|x| x.is_finite()) {
            return;
        }
        let room = depth - dot3(&pos[len - 1], &n);
        if hanging {
            let residual = blend_depth - room;
            if residual.abs() < 0.002 {
                break;
            }
            climb_pitch = (climb_pitch + 98. * residual).clamp(-43., 16.);
            continue;
        }
        if room >= 0.22 || bank_scale < 0.02 || trial == 2 {
            break;
        }
        bank_scale = (bank_scale - (0.235 - room) * 2.7).max(0.);
    }
    let root = joints[0];
    let parent = g_VRBoneParent[root as usize] as i32;
    write_local_pos(
        buf,
        root,
        &parent_pos(parent),
        &parent_rot(parent),
        &desired,
    );
    write_local_rot(buf, root, &parent_rot(parent), &goal[0]);
    for i in 1..len {
        write_local_rot(buf, joints[i], &goal[parents[i]], &goal[i]);
    }
    VRIK_ComputeFK(buf, VRIK_FKCount());
    if trace_on() {
        let chest = joints[count as usize] as usize;
        let rot = quat_mul(&g_fkRot[chest], &quat_conj(&s_referenceModelRot[chest]));
        let up = quat_rotate_vec(&rot, &Z);
        let roll = (side * dot3(&up, &cross3(&forward, &Z)))
            .atan2(up[2])
            .to_degrees();
        let pitch = dot3(&up, &forward).clamp(-1., 1.).asin().to_degrees();
        let head_err = dist3(&g_fkPos[head], &old_head) * 1000.;
        let alignment = quat_mul(&g_fkRot[head], &quat_conj(&old_rot));
        let tilt = dist3(&[alignment[0], alignment[1], alignment[2]], &[0.; 3]) * 114.592;
        if hanging {
            let pelvis = depth - dot3(&sub3(&old_head, &g_fkPos[root as usize]), &n);
            if w > 0.99 {
                cvr_host::log!("[wall-hips] depth={depth:.4} hip={pelvis:.4} head_mm={head_err:.4} head_deg={tilt:.4}\n");
            }
            return;
        }
        let out = c.released.is_some();
        let facing = |b: usize| {
            let orientation = quat_mul(&g_fkRot[b], &quat_conj(&s_referenceModelRot[b]));
            let look = quat_rotate_vec(&orientation, &[0., 1., 0.]);
            (side * dot3(&look, &cross3(&forward, &Z)))
                .atan2(dot3(&look, &forward))
                .to_degrees()
        };
        let hips_yaw = facing(root as usize);
        let chest_yaw = facing(chest);
        cvr_host::log!("[wall-sprint] side={side} w={w:.3} release={out} bank={roll:.2} pitch={pitch:.2} head_mm={head_err:.4} head_deg={tilt:.4} depth={depth:.3} hips={hips_yaw:.2} chest={chest_yaw:.2}\n");
    }
}

fn trace_on() -> bool {
    static TRACE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *TRACE.get_or_init(|| std::env::var_os("CVR_MELEE_TRACE").is_some())
}

// Normal reach follows the player. Leave room for both legs to flex at
// close range and for the lower foot to bear weight at the far end.
fn stance_depth(head_gap: f32) -> f32 {
    (0.685 + 0.33 * (head_gap - 0.825)).clamp(0.49, 0.762)
}
const BALL: f32 = 0.164;
const SOLE: f32 = 0.102;
fn smear(tangent: V3, normal: V3, depth: f32) -> (V3, V3, f32) {
    // Rotate around the forefoot so the heel lowers under load. The contact
    // point is BALL along the toe axis and SOLE below the ankle.
    let angle = (10. + 12. * smooth_range(depth, 0.40, 0.82)).to_radians();
    let (s, c) = angle.sin_cos();
    let toe = offset(tangent.map(|v| v * c), normal, -s);
    let sole = offset(normal.map(|v| v * c), tangent, s);
    (toe, sole, SOLE * c + BALL * s)
}

// During stance the boot moves backwards exactly as far as the body travels.
// Swing clears the sole before returning to the next foothold. The two
// derivatives at heel strike and toe-off match the stance velocity.
fn step(distance: f32, side: usize) -> (f32, f32) {
    let stride = STRIDE;
    let stance = 0.25;
    let t = (distance / stride + 0.5 * side as f32).rem_euclid(1.);
    let u = ((t - stance) / (1. - stance)).clamp(0., 1.);
    (
        stride * (0.5 * stance - t + u * u * (3. - 2. * u)),
        16. * u * u * (1. - u) * (1. - u),
    )
}

pub(super) unsafe fn solve(buf: *mut u8, saved: Option<*mut BendLegRestore>) -> bool {
    if !ACTIVE.load(std::sync::atomic::Ordering::Acquire) {
        return false;
    }
    let j = leg_joints();
    if j.iter()
        .any(|&i| i < 0 || i >= VRIK_FKCount() || !s_referenceValid[i as usize])
    {
        return false;
    }
    let Some((to_model, world, model)) = super::super::hand_body::world_model_frame() else {
        return false;
    };
    let to_world = quat_conj(&to_model);
    // Never hold the publication lock while evaluating the skeleton.
    let Some(mut sample) = (*CONTACT.lock().unwrap_or_else(|p| p.into_inner()))
        .filter(|c| c.stamp.elapsed().as_millis() < 160)
    else {
        return false;
    };
    let c = &mut sample;
    let n = c.normal;
    let up = planar([0., 0., 1.], n);
    let across = cross3(&n, &up);
    // Right on a wall directly in front of V is up cross normal.
    let mut aims = [([0.; 3], [0.; 3], [0.; 4]); 2];
    let phase = c.travel;
    let weight = weight(c);
    torso(buf, c, to_model, world, model, weight);
    let running = c.run.is_some();
    let mut swing = [0.; 2];
    let mut ankle_depths = [0.; 2];
    let mut slip = [0.; 2];
    for side in 0..2 {
        let sign = if side == 0 { 1. } else { -1. };
        let a = j[3 * side] as usize;
        let k = j[3 * side + 1] as usize;
        let f = j[3 * side + 2] as usize;
        let reach = dist3(&g_fkPos[a], &g_fkPos[k]) + dist3(&g_fkPos[k], &g_fkPos[f]);
        let hip = offset(
            world,
            quat_rotate_vec(&to_world, &sub3(&g_fkPos[a], &model)),
            1.,
        );
        let depth = dot3(&sub3(&hip, &c.point), &n);
        if !(if running { 0.045..1.52 } else { 0.12..1.42 }).contains(&depth)
            || !(0.45..1.65).contains(&reach)
        {
            return false;
        }
        let (mut aim, toe, pole) = if let Some(dir) = c.run {
            let (along, lift) = step(phase, side);
            swing[side] = lift;
            // Drive the returning knee up and forward. The trailing heel
            // tucks close before the leg extends into the next foot plant.
            let inside = (-dot3(&cross3(&dir, &up), &n) * sign).signum();
            let drive = lift * (0.5 - 0.5 * pulse(c, side));
            let goal = offset(
                offset(hip, dir, along * (1. - 0.38 * lift)),
                up,
                -0.53 + 0.20 * lift + 0.13 * drive + inside * 0.062,
            );
            let toe = planar(offset(dir, up, 0.14 + 0.26 * drive), n);
            let knee = offset(offset(dir, up, 0.32 + 0.63 * drive), n, 0.32);
            (goal, toe, knee)
        } else {
            // leg_joints is right first. The right boot is higher, both
            // knees track over the toes with only a small lateral offset.
            let home = offset(
                offset(hip, up, -(0.493 - sign * 0.026) * reach),
                across,
                -sign * 0.064,
            );
            // The hips are still settling while the leg blends in. A pin
            // captured from the old hanging pose costs the lower leg several
            // centimetres of reach and makes it straighten on a shallow push.
            if weight < 0.995 {
                c.pins[side] = None;
            }
            let pin = c.pins[side].get_or_insert(home);
            // Keep a foothold in world space through hand shakes. Re-step
            // only once the pelvis has moved far enough along the wall.
            let d = sub3(&home, pin);
            let mut tang = offset(d, n, -dot3(&d, &n));
            let length = norm3(&mut tang);
            // Step the lower boot sooner during a pull so both knees keep
            // flex in reserve at the far end of a reach.
            let travel = if side == 0 { 0.085 } else { 0.062 };
            if length > travel {
                *pin = offset(*pin, tang, length - travel);
            }
            (
                *pin,
                planar(offset(up, across, -sign * (0.16 + 0.04 * sign)), n),
                offset(offset(up, across, -sign * 0.09), n, -0.62),
            )
        };
        let (toe, sole_normal, gap) = if running {
            (toe, n, 0.102 + 0.135 * swing[side])
        } else {
            smear(toe, n, depth)
        };
        if !running {
            // Pin the ball, not the ankle, as the heel drops. Compensate
            // tangential drift of the sole caused by the changing boot angle.
            let local_ball = offset(toe.map(|x| BALL * x), sole_normal, -SOLE);
            let tangential = offset(local_ball, n, -dot3(&local_ball, &n));
            let neutral = planar(toe, n);
            aim = offset(offset(aim, neutral, 0.128), tangential, -1.);
        }
        ankle_depths[side] = gap;
        aim = offset(aim, n, gap - dot3(&sub3(&aim, &c.point), &n));
        // Long reach reduces tangential spread first. Never stretch a limb.
        let limit = reach * if running { 0.985 } else { 0.972 };
        let radial = (gap - depth).clamp(-0.985 * limit, 0.985 * limit);
        let center = offset(hip, n, radial);
        let mut tangent = sub3(&aim, &center);
        tangent = offset(tangent, n, -dot3(&tangent, &n));
        let size = norm3(&mut tangent);
        aim = offset(
            center,
            tangent,
            size.min((limit * limit - radial * radial).max(0.).sqrt()),
        );
        if !running {
            slip[side] = (size - (limit * limit - radial * radial).max(0.).sqrt()).max(0.);
        }
        let target = offset(model, quat_rotate_vec(&to_model, &sub3(&aim, &world)), 1.);
        let sole = quat_rotate_vec(&to_model, &sole_normal);
        let tilt = quat_from_to(&[0., 0., 1.], &sole);
        let front = quat_rotate_vec(&tilt, &[0., 1., 0.]);
        let heading = quat_from_to(&front, &quat_rotate_vec(&to_model, &toe));
        let boot = quat_mul(&quat_mul(&heading, &tilt), &s_referenceModelRot[f]);
        aims[side] = (target, quat_rotate_vec(&to_model, &pole), boot);
    }
    let contact_point = c.point;
    let run_axis = c.run.unwrap_or_default();
    if !running {
        if let Some(current) = CONTACT
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .as_mut()
            .filter(|s| s.began == c.began)
        {
            current.pins = c.pins;
        }
    }
    let restore = saved.unwrap_or_else(|| save_legs(buf, &j));
    let mut errors = [0.; 2];
    for (side, (target, pole, boot)) in aims.into_iter().enumerate() {
        let [thigh, knee, ankle] = [j[3 * side], j[3 * side + 1], j[3 * side + 2]];
        let bones = [thigh, knee, ankle];
        let before = bones.map(|i| a4(br(buf, i)));
        solve_leg(buf, thigh, knee, ankle, &target, &pole);
        VRIK_ComputeFK(buf, VRIK_FKCount());
        write_local_rot(buf, ankle, &g_fkRot[knee as usize], &boot);
        for (i, from) in bones.into_iter().zip(before) {
            let rot = br(buf, i);
            if weight < 1. {
                put4(rot, &quat_nlerp(&from, &a4(rot), weight));
            }
            s_bendLegOwned[i as usize] = true;
        }
        VRIK_ComputeFK(buf, VRIK_FKCount());
        errors[side] = dist3(&target, &g_fkPos[ankle as usize]);
    }
    for i in 0..(*restore).count as usize {
        copy_bone(&mut (*restore).solved[i], buf, (*restore).bones[i]);
    }
    if trace_on() && weight > 0.99 {
        if running {
            let gap = [j[2], j[5]].map(|i| {
                let p = offset(
                    world,
                    quat_rotate_vec(&to_world, &sub3(&g_fkPos[i as usize], &model)),
                    1.,
                );
                dot3(&sub3(&p, &contact_point), &n) - 0.102
            });
            let knee = [0, 1].map(|i| {
                let p = sub3(&g_fkPos[j[3 * i + 1] as usize], &g_fkPos[j[3 * i] as usize]);
                let world_dir = quat_rotate_vec(&to_world, &p);
                [dot3(&world_dir, &up), dot3(&world_dir, &run_axis)]
            });
            cvr_host::log!("[wall-stance] gap={gap:.4?} knee={knee:.3?} lift={swing:.3?}\n");
        } else {
            let mut bend = [0.; 2];
            let mut contact = [0.; 2];
            let mut spread = [0.; 2];
            for side in 0..2 {
                let [thigh, knee, foot] =
                    [j[side * 3], j[side * 3 + 1], j[side * 3 + 2]].map(|i| g_fkPos[i as usize]);
                let mut femur = sub3(&knee, &thigh);
                let mut shin = sub3(&foot, &knee);
                spread[side] = dot3(&quat_rotate_vec(&to_world, &femur), &across)
                    * if side == 0 { -1. } else { 1. };
                norm3(&mut femur);
                norm3(&mut shin);
                bend[side] = dot3(&femur, &shin).clamp(-1., 1.).acos().to_degrees();
                let ankle = offset(world, quat_rotate_vec(&to_world, &sub3(&foot, &model)), 1.);
                let boot = quat_mul(
                    &g_fkRot[j[side * 3 + 2] as usize],
                    &quat_conj(&s_referenceModelRot[j[side * 3 + 2] as usize]),
                );
                let ball = quat_rotate_vec(&to_world, &quat_rotate_vec(&boot, &[0., BALL, -SOLE]));
                contact[side] = dot3(&sub3(&offset(ankle, ball, 1.), &contact_point), &n);
            }
            cvr_host::log!("[wall-smear] bend={bend:.2?} contact={contact:.4?} outward={spread:.3?} ankle={ankle_depths:.3?} adjust={slip:.4?}\n");
        }
        cvr_host::log!(
            "[wall-feet] run={running} travel={phase:.3} swing={swing:.3?} err={errors:.4?}\n"
        );
    }
    true
}

#[test]
fn stance_is_fixed_and_strides_alternate() {
    for i in 0..30 {
        let d = i as f32 / 40.;
        let (x, h) = step(d, 0);
        assert!((x + d - step(0., 0).0).abs() < 0.0001 && h == 0.);
        assert!(step(d, 1).1 > 0.);
        assert!((step(d + 1.55, 1).0 - x).abs() < 0.0001);
    }
}

#[test]
fn wall_bank_is_mirrored_around_travel() {
    for degrees in (0..360).step_by(5) {
        let (a, b) = (degrees as f32).to_radians().sin_cos();
        let forward = [a, b, 0.];
        let right = cross3(&forward, &Z);
        for side in [-1., 1.] {
            let chest = bank(forward, side, 40., 25., -9.);
            let up = quat_rotate_vec(&chest, &Z);
            let roll = (side * dot3(&up, &right)).atan2(up[2]).to_degrees();
            let pitch = dot3(&up, &forward).asin().to_degrees();
            assert!((roll - 40.).abs() < 0.001 && (pitch - 25.).abs() < 0.001);
            let hips = bank(forward, side, 35., 18., 9.);
            let heading = [0., 1., 0.];
            for (rotation, expected) in [(hips, -9.), (chest, 9.)] {
                let look = quat_rotate_vec(&rotation, &heading);
                let angle = (side * dot3(&look, &right))
                    .atan2(dot3(&look, &forward))
                    .to_degrees();
                assert!((angle - expected).abs() < 0.001);
            }
        }
    }
}

#[test]
fn fast_wall_stride_remains_continuous() {
    for side in [0, 1] {
        for cycle in -4..5 {
            for marker in [0., 0.25, 0.5, 0.75] {
                let t = (cycle as f32 + marker) * STRIDE;
                let (a, b) = step(t - 0.0001, side);
                let (x, y) = step(t + 0.0001, side);
                assert!((a - x).abs() < 0.0005 && (b - y).abs() < 0.0005);
            }
        }
    }
}

#[test]
fn smear_keeps_ball_of_boot_on_surface_at_all_depths() {
    let mut prev = 0.;
    for i in 0..=88 {
        let depth = stance_depth(0.36 + i as f32 * 0.01);
        let (toe, sole, gap) = smear([0., 0., 1.], [0., -1., 0.], depth);
        assert!(dot3(&toe, &sole).abs() < 1e-5);
        assert!((gap - BALL * toe[1] + SOLE * sole[1]).abs() < 1e-5);
        assert!(depth - gap >= prev);
        prev = depth - gap;
    }
}
