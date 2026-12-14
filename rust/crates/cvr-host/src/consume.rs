//! CON (r120): VR eating and drinking, the parts that are plain arithmetic (the callers are cvr-ffi's
//! mechanics/consume.rs and mechanics/menu_wheel.rs; tested here).
//!
//! Here: when the held thing is at the mouth (Mouth), the wheel's second arc of a group's items (sub_arc, sub_angle,
//! sub_hit), how a thing of a given box is taken into the hand for the port's grasp (take: the primitive the fingers
//! close on and where it lies on the measured palm), how far it is from the mouth (mouth_dist) and what it flies as
//! once it is thrown away (thrown).

pub type V3 = [f64; 3];
pub type Q = [f64; 4];

/// Bites or sips one item takes.
pub const BITES: u8 = 3;
/// Seconds between two bites or sips at the least.
pub const BITE_GAP: f64 = 0.6;

/// The mouth test of one held thing.
#[derive(Default, Clone, Copy, Debug)]
pub struct Mouth {
    at: bool,
    since: f64,
    primed: bool,
}
impl Mouth {
    /// One frame with the distance from the thing to the mouth: at the mouth within `near`, away again past `far`.
    /// True on the frame a bite or sip happens. A thing that appears in the hand already at the mouth does not bite:
    /// it has to come to the mouth.
    pub fn step(&mut self, dist: f64, dt: f64, near: f64, far: f64) -> bool {
        self.since += dt.max(0.0);
        if !dist.is_finite() {
            return false;
        }
        if !self.primed {
            if dist > far {
                self.primed = true;
            }
            return false;
        }
        if self.at {
            if dist > far {
                self.at = false;
            }
            return false;
        }
        if dist < near && self.since >= BITE_GAP {
            self.at = true;
            self.since = 0.0;
            return true;
        }
        false
    }
    pub fn at_mouth(&self) -> bool {
        self.at
    }
}

// ---------------------------------------------------------------- the wheel's second arc
/// The second arc's radius on the wheel's canvas (the first arc's discs end at 689, the canvas at 800).
pub const R_SUB: f64 = 742.0;
/// A disc of the second arc: at most, at the least, and the gap between two.
pub const R_SUB_MOST: f64 = 46.0;
pub const R_SUB_LEAST: f64 = 30.0;
pub const SUB_GAP: f64 = 8.0;
/// The second arc may span this many degrees in all.
pub const SUB_SPAN: f64 = 200.0;

/// The second arc for `n` items: (how many are shown, the step between two in degrees, a disc's radius). Few items are
/// full size side by side; more make every disc smaller, down to the least size; past that the rest is not shown.
pub fn sub_arc(n: usize) -> (usize, f64, f64) {
    if n == 0 {
        return (0, 0.0, R_SUB_MOST);
    }
    let step_most = ((2.0 * R_SUB_MOST + SUB_GAP) / R_SUB).to_degrees();
    let step_least = ((2.0 * R_SUB_LEAST + SUB_GAP) / R_SUB).to_degrees();
    let fit = (SUB_SPAN / step_least).floor() as usize;
    let shown = n.min(fit.max(1));
    let step = step_most.min(SUB_SPAN / shown as f64);
    let radius = ((step.to_radians() * R_SUB - SUB_GAP) / 2.0).clamp(R_SUB_LEAST, R_SUB_MOST);
    (shown, step, radius)
}
/// The angle of item `k` of `shown` on a second arc centred on `centre` (degrees, the wheel's: 0 up, clockwise).
pub fn sub_angle(centre: f64, shown: usize, k: usize, step: f64) -> f64 {
    centre + (k as f64 - (shown as f64 - 1.0) / 2.0) * step
}
/// The item of the second arc under the angle `a` (degrees) at the radius `r` (canvas pixels), if any.
pub fn sub_hit(centre: f64, n: usize, a: f64, r: f64) -> Option<usize> {
    let (shown, step, radius) = sub_arc(n);
    if shown == 0 || r < R_SUB - radius - SUB_GAP || r > R_SUB + radius + 30.0 {
        return None;
    }
    let turn = (a - centre + 540.0).rem_euclid(360.0) - 180.0;
    let k = (turn / step + (shown as f64 - 1.0) / 2.0).round();
    if k < 0.0 || k >= shown as f64 {
        return None;
    }
    let k = k as usize;
    let off = (turn - (k as f64 - (shown as f64 - 1.0) / 2.0) * step).abs();
    (off <= step / 2.0).then_some(k)
}

// ---------------------------------------------------------------- vectors
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(v: V3) -> Option<V3> {
    let l = dot(v, v).sqrt();
    (l > 1e-9).then(|| mul(v, 1.0 / l))
}
/// The rotation whose columns are x, y, z.
fn quat_from_basis(x: V3, y: V3, z: V3) -> Q {
    let (m00, m01, m02) = (x[0], y[0], z[0]);
    let (m10, m11, m12) = (x[1], y[1], z[1]);
    let (m20, m21, m22) = (x[2], y[2], z[2]);
    let tr = m00 + m11 + m22;
    if tr > 0.0 {
        let s = (tr + 1.0).sqrt() * 2.0;
        [(m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [(m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [(m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s]
    }
}
pub fn qrot(q: Q, v: V3) -> V3 {
    let (i, j, k, r) = (q[0], q[1], q[2], q[3]);
    let (x, y, z) = (v[0], v[1], v[2]);
    let (tx, ty, tz) = (2.0 * (j * z - k * y), 2.0 * (k * x - i * z), 2.0 * (i * y - j * x));
    [x + r * tx + (j * tz - k * ty), y + r * ty + (k * tx - i * tz), z + r * tz + (i * ty - j * tx)]
}
fn conj(q: Q) -> Q {
    [-q[0], -q[1], -q[2], q[3]]
}
/// a after b.
pub fn qmul(a: Q, b: Q) -> Q {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
/// The turn that puts the thing's axis `a` along `da` and its axis `b` as near `db` as that leaves it (the third by
/// the right hand's rule). None when the two directions do not make a frame.
pub fn turn(a: usize, da: V3, b: usize, db: V3) -> Option<Q> {
    if a > 2 || b > 2 || a == b {
        return None;
    }
    let ea = norm(da)?;
    let eb = norm(sub(db, mul(ea, dot(db, ea))))?;
    let c = 3 - a - b;
    let ec = if (b + 3 - a) % 3 == 1 { cross(ea, eb) } else { cross(eb, ea) };
    let mut ax = [[0.0; 3]; 3];
    (ax[a], ax[b], ax[c]) = (ea, eb, ec);
    Some(quat_from_basis(ax[0], ax[1], ax[2]))
}

// ---------------------------------------------------------------- the take
/// How the hand holds a thing (consume_data.rs's hold): upright through the fist, its top to the mouth (a bottle, a
/// can, a cup); a bar through the fist (a hot dog, a wrap); a pouch standing on the palm between the fingers and the
/// thumb; lying on the palm (a bowl, a tray, a burger).
pub const UP: u8 = 0;
pub const BAR: u8 = 1;
pub const EDGE: u8 = 2;
pub const PALM: u8 = 3;
/// The grasp's primitives (cvr-rig's grasp: K_BOX, K_CYLINDER whose axis is its z).
pub const BOX: i32 = 0;
pub const CYLINDER: i32 = 2;
/// The grasp's own measures (cvr-rig grasp/mod.rs): a cylinder up to WRAP_RADIUS is wrapped, a wider one lies on the
/// palm; a bar is wrapped up to WRAP_THICK; a plate thinner than PINCH_UNDER is held by its edge, a thicker one in
/// three fingers.
const WRAP_RADIUS: f64 = 0.048;
const FLAT_RADIUS: f64 = 0.051;
const WRAP_THICK: f64 = 0.042;
const PINCH_UNDER: f64 = 0.0195;

/// The palm as the grasp measured it, in the hand's slot: the middle of its skin, the way out of it, the way to the
/// fingers, the way from the little finger to the thumb's side.
#[derive(Clone, Copy, Debug)]
pub struct Palm {
    pub skin: V3,
    pub n: V3,
    pub d: V3,
    pub t: V3,
}
/// What the grasp is asked: the primitive (its half sizes), where its middle is and how it is turned in the slot as the
/// hand takes it, the thing's own box's middle, and the hold it is for.
#[derive(Clone, Copy, Debug)]
pub struct Take {
    pub hold: u8,
    pub shape: i32,
    pub half: V3,
    pub p: V3,
    pub q: Q,
    pub centre: V3,
}
/// The hold a thing of that box is given: the model's own, but a pouch much longer than wide, or too narrow to stand
/// on the palm, is held as a bar.
pub fn hold_for(hold: u8, min: V3, max: V3) -> u8 {
    if hold != EDGE {
        return hold.min(PALM);
    }
    let mut h = [(max[0] - min[0]).abs() / 2.0, (max[1] - min[1]).abs() / 2.0, (max[2] - min[2]).abs() / 2.0];
    h.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    if h[2] >= 1.8 * h[1] || h[1] <= WRAP_THICK {
        BAR
    } else {
        EDGE
    }
}
/// The take of a thing of the box (min, max) for `hold` on that palm. `spout`: its +y is turned to the wrist (an
/// inhaler's mouthpiece, toward the face when the thumb is up). None when the palm's frame is not one.
pub fn take(hold: u8, min: V3, max: V3, palm: &Palm, spout: bool) -> Option<Take> {
    let hold = hold_for(hold, min, max);
    let h = [(max[0] - min[0]).abs() / 2.0, (max[1] - min[1]).abs() / 2.0, (max[2] - min[2]).abs() / 2.0];
    let centre = [(max[0] + min[0]) / 2.0, (max[1] + min[1]) / 2.0, (max[2] + min[2]) / 2.0];
    let (n, d, t) = (norm(palm.n)?, norm(palm.d)?, norm(palm.t)?);
    let at = |out: f64, along: f64| add(add(palm.skin, mul(n, out + 0.012)), mul(t, along));
    Some(match hold {
        UP => {
            let r = h[0].max(h[1]).min(WRAP_RADIUS);
            let q = if spout { turn(2, t, 1, mul(d, -1.0))? } else { turn(2, t, if h[0] <= h[1] { 0 } else { 1 }, n)? };
            // held below its middle: a bottle by its body, a can round its middle
            Take { hold, shape: CYLINDER, half: [r, r, h[2]], p: at(r, (h[2] - 0.085).clamp(0.0, 0.06)), q, centre }
        }
        BAR => {
            let a = if h[0] >= h[1] && h[0] >= h[2] {
                0
            } else if h[1] >= h[2] {
                1
            } else {
                2
            };
            let (b, c) = ((a + 1) % 3, (a + 2) % 3);
            let thin = if h[b] <= h[c] { b } else { c };
            let mut half = h;
            half[b] = half[b].min(WRAP_THICK);
            half[c] = half[c].min(WRAP_THICK);
            // its end out past the thumb's side, to the mouth
            Take { hold, shape: BOX, half, p: at(half[thin], (h[a] - 0.05).clamp(0.0, 0.07)), q: turn(a, t, thin, n)?, centre }
        }
        EDGE => {
            let thin = if h[0] <= h[1] && h[0] <= h[2] {
                0
            } else if h[1] <= h[2] {
                1
            } else {
                2
            };
            let (b, c) = ((thin + 1) % 3, (thin + 2) % 3);
            // its top out of the palm: the taller of the two, z when they are as good as the same
            let a = if c == 2 && h[c] >= 0.9 * h[b] || h[c] > h[b] && !(b == 2 && h[b] >= 0.9 * h[c]) { c } else { b };
            let mut half = h;
            half[thin] = half[thin].min(PINCH_UNDER);
            Take { hold, shape: BOX, half, p: at(h[a], 0.0), q: turn(a, n, thin, d)?, centre }
        }
        _ => {
            let r = h[0].max(h[1]).max(FLAT_RADIUS);
            Take { hold, shape: CYLINDER, half: [r, r, h[2]], p: at(h[2], 0.0), q: turn(2, n, 0, d)?, centre }
        }
    })
}
/// The thing's own origin in the slot once the grasp has seated its primitive at (p, q): (position, turn).
pub fn origin(seat_p: V3, seat_q: Q, centre: V3) -> (V3, Q) {
    (sub(seat_p, qrot(seat_q, centre)), seat_q)
}

/// How far the mouth is from the thing: its origin at `p` turned `q` in the world, its box (min, max) drawn at
/// `scale`. Held upright it is the middle of its top that goes to the mouth; anything else, the nearest of the box.
pub fn mouth_dist(hold: u8, min: V3, max: V3, scale: f64, p: V3, q: Q, mouth: V3) -> f64 {
    let (lo, hi) = (mul(min, scale), mul(max, scale));
    let local = qrot(conj(q), sub(mouth, p));
    let near = if hold == UP {
        [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, hi[2]]
    } else {
        [local[0].clamp(lo[0].min(hi[0]), lo[0].max(hi[0])), local[1].clamp(lo[1].min(hi[1]), lo[1].max(hi[1])), local[2].clamp(lo[2].min(hi[2]), lo[2].max(hi[2]))]
    };
    let v = sub(local, near);
    dot(v, v).sqrt()
}
pub fn mouth_dist_cut(hold: u8, min: V3, max: V3, scale: f64, cut: V3, at: (V3, Q), mouth: V3) -> f64 {
    if hold == UP || (cut[0] == 0.0 && cut[1] == 0.0) {
        return mouth_dist(hold, min, max, scale, at.0, at.1, mouth);
    }
    let (lo, hi) = (mul(min, scale), mul(max, scale));
    let local = qrot(conj(at.1), sub(mouth, at.0));
    let boxed = |v: V3| [v[0].clamp(lo[0].min(hi[0]), lo[0].max(hi[0])), v[1].clamp(lo[1].min(hi[1]), lo[1].max(hi[1])), v[2].clamp(lo[2].min(hi[2]), lo[2].max(hi[2]))];
    let mut near = boxed(local);
    let over = near[0] * cut[0] + near[1] * cut[1] - cut[2] * scale;
    if over > 0.0 {
        // in the bitten part: back to the cut, and into the box again
        near = boxed([near[0] - over * cut[0], near[1] - over * cut[1], near[2]]);
    }
    let v = sub(local, near);
    dot(v, v).sqrt()
}
/// CON-09 (r121): the turn (radians, about the thing's own z) that brings the bitten side of what is left of it to
/// the mouth: a bite is where the mouth was. `dir` is the stage's bitten side seen along z (the model's own frame),
/// `centre` the middle of its box, `at` its pose and `mouth` the mouth in one frame. A thing lying on the palm turns
/// freely; a bar turns end for end or stays. None: no bitten side, a thing that is not turned (upright, a pouch), or
/// the mouth over its middle (no side is the nearer one).
pub fn bite_turn(hold: u8, dir: [f64; 2], centre: V3, at: (V3, Q), mouth: V3) -> Option<f64> {
    use core::f64::consts::{FRAC_PI_2, PI, TAU};
    if (hold != PALM && hold != BAR) || (dir[0] == 0.0 && dir[1] == 0.0) {
        return None;
    }
    let local = sub(qrot(conj(at.1), sub(mouth, at.0)), centre);
    if !(local[0].is_finite() && local[1].is_finite()) || (local[0] * local[0] + local[1] * local[1]).sqrt() < 0.015 {
        return None;
    }
    let turn = (local[1].atan2(local[0]) - dir[1].atan2(dir[0]) + PI).rem_euclid(TAU) - PI;
    Some(if hold != BAR {
        turn
    } else if turn.abs() > FRAC_PI_2 {
        PI
    } else {
        0.0
    })
}
/// The thing's place in the hand's slot after a turn of `yaw` about its own z through `centre` (the middle of its
/// box stays where the grasp holds it).
pub fn turned(local: (V3, Q), centre: V3, yaw: f64) -> (V3, Q) {
    let seat = add(local.0, qrot(local.1, centre));
    let (s, c) = (yaw / 2.0).sin_cos();
    let q = qmul(local.1, [0.0, 0.0, s, c]);
    (sub(seat, qrot(q, centre)), q)
}
/// CON-09: a bar taken into the hand with a bite out of it already (put away half eaten): the turn that puts its
/// bitten end where `take` points a bar's end to the mouth, the + end of its long axis. 0 when it is there already,
/// when the thing is no bar or has no bitten side, or when it is longest along z (it is not turned about z).
pub fn bar_turn(hold: u8, dir: [f64; 2], min: V3, max: V3) -> f64 {
    if hold != BAR {
        return 0.0;
    }
    let h = [(max[0] - min[0]).abs() / 2.0, (max[1] - min[1]).abs() / 2.0, (max[2] - min[2]).abs() / 2.0];
    let a = if h[0] >= h[1] && h[0] >= h[2] {
        0
    } else if h[1] >= h[2] {
        1
    } else {
        return 0.0;
    };
    if dir[a] < 0.0 {
        core::f64::consts::PI
    } else {
        0.0
    }
}

pub fn take_at(hold: u8, min: V3, max: V3, palm: &Palm, grip: [f64; 2]) -> Option<Take> {
    let mut t = take(hold, min, max, palm, false)?;
    if t.hold != UP || !(grip[0] > 0.0) || !grip[1].is_finite() {
        return Some(t);
    }
    let (n, along) = (norm(palm.n)?, norm(palm.t)?);
    let r = grip[0].min(WRAP_RADIUS);
    t.half = [r, r, t.half[2]];
    t.p = add(add(palm.skin, mul(n, r + 0.012)), mul(along, t.centre[2] - grip[1]));
    Some(t)
}
pub const SPOUT_OUT: f64 = 0.35;
/// CON-11: the turn (radians, about the thing's own z) that brings the drinking hole of an upright thing (a can's
/// opening, a cup's straw, a carton's cap) over the thumb. `spout` is where the hole lies in the model's own frame:
/// radians round its z from its +x toward its +y. `q` is the thing's turn in the hand's slot as the grasp seated it,
/// `palm` the palm in the same frame. `take` puts whichever of the model's sides is the narrower by a hair out of the
/// palm, so two cans of one shape were held a quarter turn apart; this is asked after it. None: no hole, a thing
/// that is not held upright, or one whose axis lies along the thumb's way (no side of it is over the thumb).
pub fn spout_turn(hold: u8, spout: f64, q: Q, palm: &Palm) -> Option<f64> {
    use core::f64::consts::{PI, TAU};
    if hold != UP || !spout.is_finite() {
        return None;
    }
    let (n, d) = (norm(palm.n)?, norm(palm.d)?);
    let (s, c) = SPOUT_OUT.sin_cos();
    let thumb = qrot(conj(q), add(mul(d, -c), mul(n, s)));
    if !(thumb[0].is_finite() && thumb[1].is_finite()) || (thumb[0] * thumb[0] + thumb[1] * thumb[1]).sqrt() < 0.2 {
        return None;
    }
    Some((thumb[1].atan2(thumb[0]) - spout + PI).rem_euclid(TAU) - PI)
}

/// What a thing of that box flies as once it is thrown away (smoke_toss.rs's Body): its middle, its long axis, its
/// thin axis when it is a slab (it comes to lie on a broad face; a rod lies along the ground), the probes' radius and
/// how far the outer two are from the middle, how high the middle lies at rest, and its inertia per unit mass about a
/// cross axis.
#[derive(Clone, Copy, Debug)]
pub struct Thrown {
    pub centre: V3,
    pub long: V3,
    pub thin: Option<V3>,
    pub probe: f64,
    pub arm: f64,
    pub flat: f64,
    pub inertia: f64,
}
pub fn thrown(min: V3, max: V3) -> Thrown {
    let size = [(max[0] - min[0]).abs().max(0.004), (max[1] - min[1]).abs().max(0.004), (max[2] - min[2]).abs().max(0.004)];
    let centre = [(max[0] + min[0]) / 2.0, (max[1] + min[1]) / 2.0, (max[2] + min[2]) / 2.0];
    let mut order = [0usize, 1, 2];
    order.sort_by(|a, b| size[*a].partial_cmp(&size[*b]).unwrap_or(core::cmp::Ordering::Equal));
    let (s, mid, l) = (order[0], order[1], order[2]);
    let axis = |k: usize| {
        let mut v = [0.0; 3];
        v[k] = 1.0;
        v
    };
    let slab = size[s] < 0.6 * size[mid];
    let probe = if slab { size[s] / 2.0 } else { (size[s] + size[mid]) / 4.0 };
    Thrown {
        centre,
        long: axis(l),
        thin: slab.then(|| axis(s)),
        probe,
        arm: (size[l] / 2.0 - probe).max(0.0),
        flat: probe,
        inertia: (size[l] * size[l] + size[mid] * size[mid]) / 12.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEAR: f64 = 0.115;
    const FAR: f64 = 0.175;

    #[test]
    fn a_bite_needs_the_way_to_the_mouth_and_back() {
        let mut m = Mouth::default();
        // appears at the mouth: nothing
        assert!(!m.step(0.05, 1.0, NEAR, FAR));
        assert!(!m.step(0.05, 1.0, NEAR, FAR));
        // away, then to the mouth: one bite, and only one while it stays
        assert!(!m.step(0.40, 0.1, NEAR, FAR));
        assert!(m.step(0.10, 0.1, NEAR, FAR));
        assert!(!m.step(0.08, 0.1, NEAR, FAR));
        assert!(m.at_mouth());
        // not far enough away: no second bite
        assert!(!m.step(0.15, 1.0, NEAR, FAR));
        assert!(!m.step(0.10, 1.0, NEAR, FAR));
        // away and back, but too soon after the last
        let mut m2 = Mouth::default();
        assert!(!m2.step(0.5, 1.0, NEAR, FAR));
        assert!(m2.step(0.1, 0.1, NEAR, FAR));
        assert!(!m2.step(0.5, 0.1, NEAR, FAR));
        assert!(!m2.step(0.1, 0.1, NEAR, FAR));
        assert!(!m2.step(0.5, 0.1, NEAR, FAR));
        assert!(!m2.step(0.5, 0.5, NEAR, FAR));
        assert!(m2.step(0.1, 0.1, NEAR, FAR));
        // no number: nothing
        assert!(!m2.step(f64::NAN, 0.1, NEAR, FAR));
    }

    #[test]
    fn the_second_arc_shrinks_with_more_items() {
        let (s1, _, r1) = sub_arc(1);
        let (s9, step9, r9) = sub_arc(9);
        let (s30, step30, r30) = sub_arc(30);
        let (s60, step60, r60) = sub_arc(60);
        assert!(s1 == 1 && (r1 - R_SUB_MOST).abs() < 1e-6);
        assert!(s9 == 9 && (r9 - R_SUB_MOST).abs() < 1e-6);
        assert_eq!(s30, 30);
        assert!(r30 < R_SUB_MOST && r30 > R_SUB_LEAST && step30 < step9);
        assert!(s60 < 60 && (r60 - R_SUB_LEAST).abs() < 0.6 && step60 * s60 as f64 <= SUB_SPAN + 1e-9);
        assert_eq!(sub_arc(0).0, 0);
        // every disc inside the canvas (800 from the centre) and outside the first arc's discs (689)
        for n in 1..80 {
            let (_, _, r) = sub_arc(n);
            assert!(R_SUB + r < 800.0 && R_SUB - r > 689.0);
        }
    }

    #[test]
    fn the_second_arc_is_hit_where_it_is_drawn() {
        for n in [1usize, 2, 5, 9, 14, 20, 33, 50] {
            let (shown, step, radius) = sub_arc(n);
            for k in 0..shown {
                let a = sub_angle(203.0, shown, k, step);
                assert_eq!(sub_hit(203.0, n, a, R_SUB), Some(k), "n {n} k {k}");
                assert_eq!(sub_hit(203.0, n, a + step * 0.4, R_SUB + radius * 0.5), Some(k));
                assert_eq!(sub_hit(203.0, n, a, R_SUB - radius - SUB_GAP - 1.0), None);
            }
            let first = sub_angle(203.0, shown, 0, step);
            assert_eq!(sub_hit(203.0, n, first - step * 0.6, R_SUB), None);
        }
        // across the 0/360 seam
        let (shown, step, _) = sub_arc(5);
        for k in 0..shown {
            let a = sub_angle(355.0, shown, k, step).rem_euclid(360.0);
            assert_eq!(sub_hit(355.0, 5, a, R_SUB), Some(k));
        }
    }

    fn close(a: V3, b: V3) -> bool {
        (0..3).all(|k| (a[k] - b[k]).abs() < 1e-9)
    }
    /// A right hand's palm, the thumb up: out of the palm to the left, the fingers ahead.
    fn right() -> Palm {
        Palm { skin: [0.02, 0.05, 0.0], n: [-1.0, 0.0, 0.0], d: [0.0, 1.0, 0.0], t: [0.0, 0.0, 1.0] }
    }
    /// The left hand's, mirrored: out of the palm to the right.
    fn left() -> Palm {
        Palm { skin: [-0.02, 0.05, 0.0], n: [1.0, 0.0, 0.0], d: [0.0, 1.0, 0.0], t: [0.0, 0.0, 1.0] }
    }

    #[test]
    fn a_turn_is_a_right_handed_frame_in_either_hand() {
        for palm in [right(), left()] {
            for (a, b) in [(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)] {
                let q = turn(a, palm.t, b, palm.n).expect("a frame");
                let ax = [qrot(q, [1.0, 0.0, 0.0]), qrot(q, [0.0, 1.0, 0.0]), qrot(q, [0.0, 0.0, 1.0])];
                assert!(close(ax[a], palm.t) && close(ax[b], palm.n), "{a} {b}");
                assert!(close(cross(ax[0], ax[1]), ax[2]), "{a} {b}");
            }
        }
        assert!(turn(0, [1.0, 0.0, 0.0], 1, [2.0, 0.0, 0.0]).is_none());
        assert!(turn(1, [1.0, 0.0, 0.0], 1, [0.0, 1.0, 0.0]).is_none());
    }

    #[test]
    fn a_bottle_stands_in_the_fist_and_a_bowl_lies_on_the_palm() {
        for palm in [right(), left()] {
            // a 30 cm bottle, 7.4 cm across, standing on its origin
            let bottle = take(UP, [-0.037, -0.037, 0.0], [0.037, 0.037, 0.298], &palm, false).expect("a take");
            assert_eq!((bottle.hold, bottle.shape), (UP, CYLINDER));
            assert!(close(qrot(bottle.q, [0.0, 0.0, 1.0]), palm.t));
            assert!(bottle.half[0] <= 0.05 && (bottle.half[2] - 0.149).abs() < 1e-9);
            // its middle is above the palm's, toward the thumb, and out of the palm
            assert!(dot(sub(bottle.p, palm.skin), palm.t) > 0.05 && dot(sub(bottle.p, palm.skin), palm.n) > 0.03);
            // a fat bottle is still wrapped
            let fat = take(UP, [-0.066, -0.066, 0.0], [0.066, 0.066, 0.22], &palm, false).expect("a take");
            assert!(fat.half[0] <= 0.05);
            // a can: round its middle
            let can = take(UP, [-0.039, -0.039, 0.0], [0.039, 0.039, 0.132], &palm, false).expect("a take");
            assert!(dot(sub(can.p, palm.skin), palm.t).abs() < 1e-9);
            // an inhaler: its mouthpiece (+y) back to the wrist
            let inhaler = take(UP, [-0.0163, -0.0207, -0.0268], [0.0163, 0.0389, 0.0626], &palm, true).expect("a take");
            assert!(close(qrot(inhaler.q, [0.0, 1.0, 0.0]), mul(palm.d, -1.0)));
            // a bowl: its up out of the palm, wide enough to lie on it
            let bowl = take(PALM, [-0.0855, -0.0855, 0.0], [0.0855, 0.0855, 0.06], &palm, false).expect("a take");
            assert_eq!(bowl.shape, CYLINDER);
            assert!(bowl.half[0] > 0.05 && close(qrot(bowl.q, [0.0, 0.0, 1.0]), palm.n));
            // a burger is narrower than the widest wrap: still on the palm
            let burger = take(PALM, [-0.02, -0.02, 0.0], [0.02, 0.02, 0.03], &palm, false).expect("a take");
            assert!(burger.half[0] > 0.05);
            // a hot dog: a bar along the thumb's side, its top out of the palm
            let dog = take(BAR, [-0.0974, -0.0376, 0.0], [0.0974, 0.0376, 0.0501], &palm, false).expect("a take");
            assert_eq!((dog.hold, dog.shape), (BAR, BOX));
            assert!(close(qrot(dog.q, [1.0, 0.0, 0.0]), palm.t) && close(qrot(dog.q, [0.0, 0.0, 1.0]), palm.n));
            assert!(dog.half[1] <= 0.042 && dog.half[2] <= 0.042 && dog.half[0] >= 1.5 * dog.half[1]);
            // a snack pouch (hanging from its origin): its top out of the palm, thinner than the three fingers' pinch
            let pouch = take(EDGE, [-0.075, -0.012, -0.15], [0.075, 0.012, 0.0], &palm, false).expect("a take");
            assert_eq!((pouch.hold, pouch.shape), (EDGE, BOX));
            assert!(close(qrot(pouch.q, [0.0, 0.0, 1.0]), palm.n) && close(qrot(pouch.q, [0.0, 1.0, 0.0]), palm.d));
            assert!(pouch.half[1] < 0.02 && pouch.half[1] < 0.45 * pouch.half[0] && pouch.half[0] > 0.042);
            // a thick meat bag: held by its edge too, asked thinner than it is
            let bag = take(EDGE, [-0.085, -0.086, -0.025], [0.085, 0.086, 0.025], &palm, false).expect("a take");
            assert_eq!(bag.hold, EDGE);
            assert!(bag.half[2] < 0.02);
            // a burrito, a tall narrow pouch: bars
            assert_eq!(hold_for(EDGE, [-0.064, -0.138, -0.023], [0.064, 0.138, 0.023]), BAR);
            assert_eq!(hold_for(EDGE, [-0.055, -0.018, -0.22], [0.055, 0.031, 0.0]), BAR);
            let burrito = take(EDGE, [-0.064, -0.138, -0.023], [0.064, 0.138, 0.023], &palm, false).expect("a take");
            assert!(close(qrot(burrito.q, [0.0, 1.0, 0.0]), palm.t) && close(qrot(burrito.q, [0.0, 0.0, 1.0]), palm.n));
        }
        // no palm yet (all zero): no take
        let none = Palm { skin: [0.0; 3], n: [0.0; 3], d: [0.0; 3], t: [0.0; 3] };
        assert!(take(UP, [-0.03, -0.03, 0.0], [0.03, 0.03, 0.1], &none, false).is_none());
    }

    #[test]
    fn the_origin_follows_the_seat() {
        let q = turn(2, [0.0, 0.0, 1.0], 0, [0.0, 1.0, 0.0]).expect("a frame");
        let (p, r) = origin([0.1, 0.2, 0.3], q, [0.0, 0.0, 0.15]);
        assert!(close(p, [0.1, 0.2, 0.15]) && r == q);
        // the box's middle is back at the seat
        assert!(close(add(p, qrot(r, [0.0, 0.0, 0.15])), [0.1, 0.2, 0.3]));
    }

    #[test]
    fn the_mouth_is_measured_to_the_top_or_the_box() {
        let id = [0.0, 0.0, 0.0, 1.0];
        let (min, max) = ([-0.04, -0.04, 0.0], [0.04, 0.04, 0.3]);
        // upright: the middle of the top, wherever the mouth is beside the body
        assert!((mouth_dist(UP, min, max, 1.0, [0.0; 3], id, [0.0, 0.0, 0.35]) - 0.05).abs() < 1e-9);
        assert!((mouth_dist(UP, min, max, 1.0, [0.0; 3], id, [0.0, 0.1, 0.3]) - 0.1).abs() < 1e-9);
        assert!(mouth_dist(UP, min, max, 1.0, [0.0; 3], id, [0.0, 0.05, 0.1]) > 0.2);
        // a box: the nearest of it, 0 inside
        assert!((mouth_dist(PALM, min, max, 1.0, [0.0; 3], id, [0.0, 0.05, 0.1]) - 0.01).abs() < 1e-9);
        assert!(mouth_dist(PALM, min, max, 1.0, [0.0; 3], id, [0.0, 0.0, 0.1]).abs() < 1e-12);
        // drawn at half its size
        assert!((mouth_dist(PALM, min, max, 0.5, [0.0; 3], id, [0.0, 0.0, 0.2]) - 0.05).abs() < 1e-9);
        // moved and turned: a quarter turn about x puts its top along -y
        let q = [(0.5f64).sqrt(), 0.0, 0.0, (0.5f64).sqrt()];
        let top = add([1.0, 2.0, 3.0], qrot(q, [0.0, 0.0, 0.3]));
        assert!(mouth_dist(UP, min, max, 1.0, [1.0, 2.0, 3.0], q, top).abs() < 1e-9);
    }

    #[test]
    fn the_mouth_is_measured_to_what_is_left() {
        let id = [0.0, 0.0, 0.0, 1.0];
        // a bun 15.3 cm across; its +x half bitten off
        let (min, max) = ([-0.0765, -0.0765, 0.0], [0.0765, 0.0765, 0.07]);
        let cut = [1.0, 0.0, 0.0];
        // from the bitten side: to the cut, not to the box's old face
        assert!((mouth_dist(PALM, min, max, 1.0, [0.0; 3], id, [0.2, 0.0, 0.03]) - 0.1235).abs() < 1e-9);
        assert!((mouth_dist_cut(PALM, min, max, 1.0, cut, ([0.0; 3], id), [0.2, 0.0, 0.03]) - 0.2).abs() < 1e-9);
        // from the other side and from above what is left: as the whole box
        assert!((mouth_dist_cut(PALM, min, max, 1.0, cut, ([0.0; 3], id), [-0.2, 0.0, 0.03]) - 0.1235).abs() < 1e-9);
        assert!((mouth_dist_cut(PALM, min, max, 1.0, cut, ([0.0; 3], id), [-0.03, 0.0, 0.17]) - 0.1).abs() < 1e-9);
        // over the bitten part: to the cut's upper edge
        assert!((mouth_dist_cut(PALM, min, max, 1.0, cut, ([0.0; 3], id), [0.04, 0.0, 0.1]) - 0.05).abs() < 1e-9);
        // a slanted cut (a pizza's tip): the corner is gone
        let s = (0.5f64).sqrt();
        let tip = [s, -s, 0.05];
        let d = mouth_dist_cut(PALM, min, max, 1.0, tip, ([0.0; 3], id), [0.0765, -0.0765, 0.03]);
        assert!((d - (0.0765 * 2.0 * s - 0.05)).abs() < 1e-9, "{d}");
        // no bitten side, or an upright thing: mouth_dist itself
        for m in [[0.2, 0.0, 0.03], [0.0, 0.3, 0.1], [0.01, 0.02, 0.03]] {
            assert_eq!(mouth_dist_cut(PALM, min, max, 0.7, [0.0, 0.0, 0.3], ([0.1, 0.0, 0.0], id), m), mouth_dist(PALM, min, max, 0.7, [0.1, 0.0, 0.0], id, m));
            assert_eq!(mouth_dist_cut(UP, min, max, 1.0, cut, ([0.0; 3], id), m), mouth_dist(UP, min, max, 1.0, [0.0; 3], id, m));
        }
        // moved and turned with the thing: a quarter turn about z puts its bitten +x side along +y
        let q = [0.0, 0.0, s, s];
        let at = ([1.0, 2.0, 3.0], q);
        assert!((mouth_dist_cut(PALM, min, max, 1.0, cut, at, [1.0, 2.2, 3.03]) - 0.2).abs() < 1e-9);
        assert!((mouth_dist_cut(PALM, min, max, 1.0, cut, at, [1.0, 1.8, 3.03]) - 0.1235).abs() < 1e-9);
    }

    #[test]
    fn the_bitten_side_turns_to_the_mouth() {
        use core::f64::consts::{FRAC_PI_2, PI};
        let id = [0.0, 0.0, 0.0, 1.0];
        let centre = [0.01, 0.02, 0.03];
        // on the palm: the side bitten is +x, the mouth is along +y of the middle: a quarter turn to the left
        let t = bite_turn(PALM, [1.0, 0.0], centre, ([0.0; 3], id), [0.01, 0.22, 0.08]).expect("a turn");
        assert!((t - FRAC_PI_2).abs() < 1e-9);
        // a burger of the game's, bitten on -y, the mouth along -x: a quarter turn to the right
        let t2 = bite_turn(PALM, [0.0, -1.0], centre, ([0.0; 3], id), [-0.3, 0.02, 0.0]).expect("a turn");
        assert!((t2 + FRAC_PI_2).abs() < 1e-9);
        // turned so, the bitten side points at the mouth, the middle has not moved, and no further turn is asked
        let (p, q) = turned(([0.0; 3], id), centre, t);
        assert!(close(qrot(q, [1.0, 0.0, 0.0]), [0.0, 1.0, 0.0]) && close(add(p, qrot(q, centre)), centre));
        let again = bite_turn(PALM, [1.0, 0.0], centre, (p, q), [0.01, 0.22, 0.08]).expect("a turn");
        assert!(again.abs() < 1e-9);
        // from a pose of the hand's: the same in the hand's frame
        let hq = turn(2, [0.0, 1.0, 0.0], 0, [0.0, 0.0, 1.0]).expect("a frame");
        let hp = [0.4, -0.2, 1.3];
        let mouth = add(hp, qrot(hq, add(centre, [0.0, -0.2, 0.05])));
        let t3 = bite_turn(PALM, [1.0, 0.0], centre, (hp, hq), mouth).expect("a turn");
        let (p3, q3) = turned((hp, hq), centre, t3);
        let to_mouth = sub(mouth, add(p3, qrot(q3, centre)));
        let side = qrot(q3, [1.0, 0.0, 0.0]);
        assert!(dot(side, to_mouth) > 0.199 && close(add(p3, qrot(q3, centre)), add(hp, qrot(hq, centre))));
        // a bar (the hot dog, bitten at its -x end): end for end when the mouth is at +x, left when it is at -x
        assert_eq!(bite_turn(BAR, [-1.0, 0.0], centre, ([0.0; 3], id), [0.3, 0.05, 0.0]), Some(PI));
        assert_eq!(bite_turn(BAR, [-1.0, 0.0], centre, ([0.0; 3], id), [-0.3, 0.05, 0.0]), Some(0.0));
        let (pb, qb) = turned(([0.0; 3], id), centre, PI);
        assert!(close(qrot(qb, [1.0, 0.0, 0.0]), [-1.0, 0.0, 0.0]) && close(qrot(qb, [0.0, 0.0, 1.0]), [0.0, 0.0, 1.0]));
        assert!(close(add(pb, qrot(qb, centre)), centre));
        // a bar taken again with a bite out of it: bitten at the - end of its long axis, end for end; else as it is
        let (bmin, bmax) = ([-0.09, -0.02, 0.0], [0.09, 0.02, 0.04]);
        assert_eq!(bar_turn(BAR, [-1.0, 0.0], bmin, bmax), PI);
        assert_eq!(bar_turn(BAR, [1.0, 0.0], bmin, bmax), 0.0);
        assert_eq!(bar_turn(BAR, [0.0, 0.0], bmin, bmax), 0.0);
        assert_eq!(bar_turn(PALM, [-1.0, 0.0], bmin, bmax), 0.0);
        assert_eq!(bar_turn(BAR, [0.0, -1.0], [-0.02, -0.09, 0.0], [0.02, 0.09, 0.04]), PI);
        assert_eq!(bar_turn(BAR, [-1.0, 0.0], [-0.02, -0.02, 0.0], [0.02, 0.02, 0.2]), 0.0);
        // nothing to turn: no bitten side, an upright thing, a pouch, the mouth over the middle
        assert!(bite_turn(PALM, [0.0, 0.0], centre, ([0.0; 3], id), [0.3, 0.0, 0.0]).is_none());
        assert!(bite_turn(UP, [1.0, 0.0], centre, ([0.0; 3], id), [0.3, 0.0, 0.0]).is_none());
        assert!(bite_turn(EDGE, [1.0, 0.0], centre, ([0.0; 3], id), [0.3, 0.0, 0.0]).is_none());
        assert!(bite_turn(PALM, [1.0, 0.0], centre, ([0.0; 3], id), [0.012, 0.021, 0.3]).is_none());
        assert!(bite_turn(PALM, [1.0, 0.0], centre, ([0.0; 3], id), [f64::NAN, 0.0, 0.0]).is_none());
    }

    #[test]
    fn the_drinking_hole_is_over_the_thumb_in_either_hand() {
        use core::f64::consts::{FRAC_PI_2, PI};
        // the game's cans: the opening lies on the model's -x; one can is a hair wider along x, the next along y
        let cans = [([-0.0405, -0.0404, 0.0], [0.0391, 0.0390, 0.132]), ([-0.039, -0.040, 0.0], [0.039, 0.039, 0.132])];
        for palm in [right(), left()] {
            // over the thumb: from the thing's axis toward the wrist, SPOUT_OUT of the way round toward the palm's way out
            let (s, c) = SPOUT_OUT.sin_cos();
            let thumb = add(mul(palm.d, -c), mul(palm.n, s));
            for (min, max) in cans {
                let t = take(UP, min, max, &palm, false).expect("a take");
                let local = origin(t.p, t.q, t.centre);
                let yaw = spout_turn(t.hold, PI, local.1, &palm).expect("a turn");
                let (p, q) = turned(local, t.centre, yaw);
                // the opening points at the thumb, the can still stands along the fist and its middle has not moved
                assert!(close(qrot(q, [-1.0, 0.0, 0.0]), thumb), "{:?}", qrot(q, [-1.0, 0.0, 0.0]));
                assert!(close(qrot(q, [0.0, 0.0, 1.0]), palm.t));
                assert!(close(add(p, qrot(q, t.centre)), add(local.0, qrot(local.1, t.centre))));
                // toward the wrist and not into the palm: the side the mouth meets
                assert!(dot(qrot(q, [-1.0, 0.0, 0.0]), palm.d) < -0.9 && dot(qrot(q, [-1.0, 0.0, 0.0]), palm.n) > 0.0);
                // asked again it is there already
                assert!(spout_turn(t.hold, PI, q, &palm).expect("a turn").abs() < 1e-9);
            }
            // a straw a quarter round from +x (on the model's -y) comes to the same place
            let cup = take(UP, [-0.043, -0.043, 0.0], [0.043, 0.043, 0.154], &palm, false).expect("a take");
            let local = origin(cup.p, cup.q, cup.centre);
            let (_, q) = turned(local, cup.centre, spout_turn(cup.hold, -FRAC_PI_2, local.1, &palm).expect("a turn"));
            assert!(close(qrot(q, [0.0, -1.0, 0.0]), thumb));
            // nothing to turn: no hole, a thing not held upright, a thing lying along the thumb's way
            let q0 = origin(cup.p, cup.q, cup.centre).1;
            assert!(spout_turn(UP, f64::NAN, q0, &palm).is_none());
            assert!(spout_turn(BAR, PI, q0, &palm).is_none() && spout_turn(PALM, PI, q0, &palm).is_none());
            let lying = turn(2, thumb, 0, palm.t).expect("a frame");
            assert!(spout_turn(UP, PI, lying, &palm).is_none());
        }
        // the two cans of one shape were a quarter turn apart before the turn (the hair's width chose the side)
        let palm = right();
        let a = take(UP, cans[0].0, cans[0].1, &palm, false).expect("a take");
        let b = take(UP, cans[1].0, cans[1].1, &palm, false).expect("a take");
        assert!(dot(qrot(a.q, [1.0, 0.0, 0.0]), qrot(b.q, [1.0, 0.0, 0.0])).abs() < 1e-9);
    }

    #[test]
    fn a_stemmed_glass_is_held_by_its_stem() {
        // the game's wine glass: 20.8 cm, the bowl from 9.4 cm up, 9.2 cm across; its stem 1.2 cm thick round 4.7 cm
        let (min, max) = ([-0.047, -0.046, 0.0], [0.046, 0.047, 0.208]);
        for palm in [right(), left()] {
            let whole = take(UP, min, max, &palm, false).expect("a take");
            let g = take_at(UP, min, max, &palm, [0.012, 0.047]).expect("a take");
            assert_eq!((g.hold, g.shape), (UP, CYLINDER));
            // the fist closes round the stem, the glass stands as it did, and its own middle is where it was in it
            assert!((g.half[0] - 0.012).abs() < 1e-9 && (g.half[1] - 0.012).abs() < 1e-9 && (g.half[2] - whole.half[2]).abs() < 1e-9);
            assert!(close(qrot(g.q, [0.0, 0.0, 1.0]), palm.t) && g.q == whole.q && close(g.centre, whole.centre));
            // the stem's middle lies at the palm's middle: the glass's own middle 5.7 cm toward the thumb, the stem
            // on the palm's skin
            let off = sub(g.p, palm.skin);
            assert!((dot(off, palm.t) - 0.057).abs() < 1e-9 && (dot(off, palm.n) - 0.024).abs() < 1e-9 && dot(off, palm.d).abs() < 1e-9);
            // the bowl begins above the hand's half width (4.5 cm): 9.4 cm - 4.7 cm of stem above the palm's middle
            assert!(0.094 - 0.047 > 0.045);
            // no stem named, or a thing not held upright: the take as it is
            let same = take_at(UP, min, max, &palm, [0.0, 0.047]).expect("a take");
            assert!(same.p == whole.p && same.half == whole.half && same.q == whole.q);
            let bowl = ([-0.08, -0.08, 0.0], [0.08, 0.08, 0.06]);
            let lying = take(PALM, bowl.0, bowl.1, &palm, false).expect("a take");
            let lying_at = take_at(PALM, bowl.0, bowl.1, &palm, [0.012, 0.03]).expect("a take");
            assert!(lying_at.p == lying.p && lying_at.half == lying.half);
        }
    }

    #[test]
    fn a_thrown_thing_is_a_rod_or_a_slab() {
        // a bottle: a rod along z, lying on its side
        let b = thrown([-0.037, -0.037, 0.0], [0.037, 0.037, 0.298]);
        assert!(b.long == [0.0, 0.0, 1.0] && b.thin.is_none());
        assert!((b.probe - 0.037).abs() < 1e-9 && (b.arm - 0.112).abs() < 1e-9 && (b.flat - 0.037).abs() < 1e-9);
        assert!(close(b.centre, [0.0, 0.0, 0.149]));
        // a pouch: a slab on its broad face
        let p = thrown([-0.075, -0.012, -0.15], [0.075, 0.012, 0.0]);
        assert!(p.thin == Some([0.0, 1.0, 0.0]) && (p.flat - 0.012).abs() < 1e-9);
        // a point: still a body
        let z = thrown([0.0; 3], [0.0; 3]);
        assert!(z.probe > 0.0 && z.inertia > 0.0 && z.arm >= 0.0);
    }
}
