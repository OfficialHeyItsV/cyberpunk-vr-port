//! THE TRIGGER FINGER (r43, 2026-11-24; our 0.2.45 build's include/Anim/WeaponGripSolve.hpp): where the index finger's
//! three joints go for its pad to lie on a gun's trigger, and whether a tracked finger is on the trigger at all.
//! vrik::weapon_grip feeds it from the pose and writes what it returns; nothing in this file knows the game.
//!
//! THE SOLVE works in the KNUCKLE'S REST FRAME: the frame of the finger's first bone as the rig's open hand has it, its
//! origin the knuckle. The rig's finger bones run along their own x and every finger joint bends about its own -z, on
//! both hands. So with `d` the finger's line at rest and a = (0, 0, -1):
//!
//!   n = a x d       the side the pad is on: flexion turns d toward n
//!   abduction       the knuckle's sideways swing about n (never a middle or last joint's: those are hinges), taking the
//!                   finger's plane through the point: d2 = d cos(al) - a sin(al)
//!   flexion         three angles about a, in the plane of d2 and n
//!
//! In that plane the pad is a point on the last bone's skin: `along` metres from the last joint along the bone and `pad`
//! metres off its line toward n. The search is over the LAST joint's bend and the pad's place along the last bone; the
//! middle joint's bend is the one that puts the pad at the point's distance from the knuckle and the knuckle's bend the
//! one that turns the finger to it (the FREE pose); both are then held to their ranges, and the miss is the pad's real
//! distance from the point. Weighed are: the miss, the pad not facing the way it should, the pad far from the middle of
//! the fingertip, and a last joint that does not bend with the middle one (about 0.55 of it). Its least is found by
//! Newton steps (slope and curvature by differences).
//!
//! THE LIFT (Lift below) is for a hand with finger tracking: the index finger's measured bend, 0 straight .. 1 closed,
//! read as on the trigger or off it, from levels learned while the gun is held.
//!
//! The solve is double throughout and the lift float, as the header was; operation for operation.
use cvr_body::cmath;

pub const PI: f64 = 3.14159265358979323846;
pub const DEG: f64 = PI / 180.0;
/// Each joint's range, flexion from the straight finger: the knuckle, the middle joint, the last joint.
pub const FLEX_LO: [f64; 3] = [-15.0 * DEG, 2.0 * DEG, 0.0 * DEG];
pub const FLEX_HI: [f64; 3] = [75.0 * DEG, 112.0 * DEG, 78.0 * DEG];
pub const ABDUCT_MOST: f64 = 35.0 * DEG;
/// What the pad's facing may ask of the last bone's direction in the plane.
pub const PHI_LO: f64 = 35.0 * DEG;
pub const PHI_HI: f64 = 135.0 * DEG;
/// Where along the last bone the pad may meet the trigger, from the last joint.
pub const ALONG_LO: f64 = 0.004;
pub const ALONG_HI: f64 = 0.018;
const W_MISS: f64 = 60.0e4;
const W_PHI: f64 = 1.0;
const W_ALONG: f64 = 0.35e4;
const W_CURL: f64 = 1.2;
const CURL_SHARE: f64 = 0.55;
const BEND_STEPS: i32 = 21;
const ALONG_STEPS: i32 = 8;
/// The pad's place is searched in units of 10 mm; the differences' step; the most Newton steps of one solve, and the most
/// times one is damped before it is given up.
const ALONG_UNIT: f64 = 0.010;
const DIFF_STEP: f64 = 1.0e-5;
const NEWTON_STEPS: i32 = 12;
const DAMP_STEPS: i32 = 14;
/// The point's distance from the knuckle seen along n: no sideways swing of the finger .. all of it.
const NEAR_NONE: f64 = 0.004;
const NEAR_FAR: f64 = 0.012;

/// What the solve is given: all in the knuckle's rest frame, metres.
#[derive(Clone, Copy)]
pub struct Finger {
    /// the point the pad goes to, from the knuckle
    pub v: [f64; 3],
    /// the finger's line at rest (unit, across z)
    pub d: [f64; 3],
    /// the way the pad should face (unit): out of the pad, into the trigger
    pub b: [f64; 3],
    /// the pad's skin off the last bone's line
    pub pad: f64,
    /// the first and the second bone's lengths
    pub l1: f64,
    pub l2: f64,
    /// where along the last bone the pad sits by choice
    pub along: f64,
}
impl Default for Finger {
    fn default() -> Finger {
        Finger { v: [0.0; 3], d: [0.0; 3], b: [0.0; 3], pad: 0.0079, l1: 0.04, l2: 0.023, along: 0.012 }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Solved {
    /// radians, each within its range
    pub abduct: f64,
    pub flex: [f64; 3],
    /// metres the pad is off the point
    pub miss: f64,
    /// the last bone's direction in the plane, the pad's place along it
    pub phi: f64,
    pub along: f64,
    pub cost: f64,
    /// from the whole search, not followed from the solve before
    pub searched: bool,
    /// every number above is a number
    pub ok: bool,
}
impl Solved {
    /// No solve yet.
    pub const NONE: Solved = Solved { abduct: 0.0, flex: [0.0; 3], miss: 0.0, phi: 0.0, along: 0.0, cost: 0.0, searched: false, ok: false };
}

fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}
fn dot(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn wrap(mut x: f64) -> f64 {
    if x > PI {
        x -= 2.0 * PI;
    }
    if x < -PI {
        x += 2.0 * PI;
    }
    x
}

#[derive(Clone, Copy, Default)]
struct Plane {
    u: f64,
    w: f64,
    alpha: f64,
    phi_pref: f64,
    out: f64,
}
/// One place of the search: the last joint's bend x0 and the pad's place x1 (in ALONG_UNIT), what they weigh, the three
/// flexions held to their ranges, and the miss.
#[derive(Clone, Copy, Default)]
struct Place {
    c: f64,
    x0: f64,
    x1: f64,
    miss: f64,
    t: [f64; 3],
}

fn weigh(pl: &Plane, f: &Finger, o: &mut Place) {
    let s = o.x1 * ALONG_UNIT;
    // the pad from the middle joint, in the second bone's frame: its distance and its bearing off the bone
    let qx = f.l2 + s * o.x0.cos() - f.pad * o.x0.sin();
    let qy = s * o.x0.sin() + f.pad * o.x0.cos();
    let (m, gamma) = (qx.hypot(qy), qy.atan2(qx));
    let (rho, bearing) = (pl.u.hypot(pl.w), pl.w.atan2(pl.u));
    let c = clamp((rho * rho - f.l1 * f.l1 - m * m) / (2.0 * f.l1 * m), -1.0, 1.0);
    // the free pose: the pad on the point whatever the joints' ranges
    let free2 = c.acos() - gamma;
    let free1 = wrap(bearing - (m * (free2 + gamma).sin()).atan2(f.l1 + m * (free2 + gamma).cos()));
    // the pose drawn: the pad from the knuckle with the middle joint within its range, then the knuckle within its own
    o.t[1] = clamp(free2, FLEX_LO[1], FLEX_HI[1]);
    let px = f.l1 + m * (o.t[1] + gamma).cos();
    let py = m * (o.t[1] + gamma).sin();
    let reach = py.atan2(px);
    o.t[0] = clamp(wrap(bearing - reach), FLEX_LO[0], FLEX_HI[0]);
    o.t[2] = o.x0;
    let dist = px.hypot(py);
    o.miss = (dist * (o.t[0] + reach).cos() - pl.u).hypot(dist * (o.t[0] + reach).sin() - pl.w);
    let d_phi = free1 + free2 + o.x0 - pl.phi_pref;
    let d_along = s - f.along;
    let d_curl = o.x0 - CURL_SHARE * free2;
    o.c = W_MISS * o.miss * o.miss;
    o.c += W_PHI * (d_phi * d_phi) + W_ALONG * (d_along * d_along) + W_CURL * (d_curl * d_curl);
}
fn weigh_at(pl: &Plane, f: &Finger, x0: f64, x1: f64) -> f64 {
    let mut p = Place { x0, x1, ..Default::default() };
    weigh(pl, f, &mut p);
    p.c
}

/// The least of the weighed sum from `o`: Newton steps within the two numbers' ranges, each damped only as far as it
/// takes for the sum to go down.
fn descend(pl: &Plane, f: &Finger, o: &mut Place) {
    let h = DIFF_STEP;
    let (lo0, hi0, lo1, hi1) = (FLEX_LO[2], FLEX_HI[2], ALONG_LO / ALONG_UNIT, ALONG_HI / ALONG_UNIT);
    for _ in 0..NEWTON_STEPS {
        let (fp0, fm0) = (weigh_at(pl, f, o.x0 + h, o.x1), weigh_at(pl, f, o.x0 - h, o.x1));
        let (fp1, fm1) = (weigh_at(pl, f, o.x0, o.x1 + h), weigh_at(pl, f, o.x0, o.x1 - h));
        let (fpp, fmm) = (weigh_at(pl, f, o.x0 + h, o.x1 + h), weigh_at(pl, f, o.x0 - h, o.x1 - h));
        let (fpm, fmp) = (weigh_at(pl, f, o.x0 + h, o.x1 - h), weigh_at(pl, f, o.x0 - h, o.x1 + h));
        let (g0, g1) = ((fp0 - fm0) / (2.0 * h), (fp1 - fm1) / (2.0 * h));
        let (h00, h11) = ((fp0 - 2.0 * o.c + fm0) / (h * h), (fp1 - 2.0 * o.c + fm1) / (h * h));
        let h01 = (fpp - fpm - fmp + fmm) / (4.0 * h * h);
        let mut moved = false;
        let mut lam = 0.0;
        for _ in 0..DAMP_STEPS {
            let (a, d) = (h00 + lam, h11 + lam);
            let det = a * d - h01 * h01;
            if a > 0.0 && d > 0.0 && det > 1.0e-12 * a * d {
                let d0 = (-g0 * d + g1 * h01) / det;
                let d1 = (g0 * h01 - g1 * a) / det;
                let mut x = Place { x0: clamp(o.x0 + d0, lo0, hi0), x1: clamp(o.x1 + d1, lo1, hi1), ..Default::default() };
                // a number held at its range's end: the other's step is the best for that
                if x.x0 != o.x0 + d0 && x.x1 == o.x1 + d1 {
                    x.x1 = clamp(o.x1 - (g1 + h01 * (x.x0 - o.x0)) / d, lo1, hi1);
                } else if x.x1 != o.x1 + d1 && x.x0 == o.x0 + d0 {
                    x.x0 = clamp(o.x0 - (g0 + h01 * (x.x1 - o.x1)) / a, lo0, hi0);
                }
                weigh(pl, f, &mut x);
                if x.c < o.c {
                    let (m0, m1) = ((x.x0 - o.x0).abs(), (x.x1 - o.x1).abs());
                    moved = (if m0 < m1 { m1 } else { m0 }) > 1.0e-9;
                    *o = x;
                    break;
                }
            }
            lam = if lam == 0.0 { 1.0e-3 } else { lam * 6.0 };
        }
        if !moved {
            break;
        }
    }
}

/// `near`: the solve of the frame before. It is followed (taken down from where it was) and kept unless the whole search
/// finds something clearly better, so two poses that weigh about the same never alternate from frame to frame. `search`
/// false with a `near` given skips the whole search (it costs six times the following; the caller runs it every few
/// frames).
pub fn solve_finger(f: &Finger, near: Option<&Solved>, search: bool) -> Solved {
    let a = [0.0, 0.0, -1.0];
    let n = [a[1] * f.d[2] - a[2] * f.d[1], a[2] * f.d[0] - a[0] * f.d[2], a[0] * f.d[1] - a[1] * f.d[0]];
    let mut pl = Plane { w: dot(&f.v, &n), ..Default::default() };
    let vp = [f.v[0] - pl.w * n[0], f.v[1] - pl.w * n[1], f.v[2] - pl.w * n[2]];
    let up = dot(&vp, &vp).sqrt();
    pl.alpha = if up < 1e-6 { 0.0 } else { (-dot(&vp, &a) / up).atan2(dot(&vp, &f.d) / up) };
    pl.alpha = clamp(pl.alpha, -ABDUCT_MOST, ABDUCT_MOST);
    // A point nearly under the knuckle (seen along n) has no bearing worth turning the finger's plane to: within NEAR_FAR
    // of it the swing is taken off, to none at NEAR_NONE.
    {
        let k = clamp((up - NEAR_NONE) / (NEAR_FAR - NEAR_NONE), 0.0, 1.0);
        pl.alpha *= k * k * (3.0 - 2.0 * k);
    }
    let (ca, sa) = (pl.alpha.cos(), pl.alpha.sin());
    let d2 = [f.d[0] * ca - a[0] * sa, f.d[1] * ca - a[1] * sa, f.d[2] * ca - a[2] * sa];
    pl.u = dot(&f.v, &d2);
    let (bu, bn) = (dot(&f.b, &d2), dot(&f.b, &n));
    pl.phi_pref = if (bu * bu + bn * bn) > 1e-8 { (-bu).atan2(bn) } else { 90.0 * DEG };
    pl.phi_pref = clamp(pl.phi_pref, PHI_LO, PHI_HI);
    let across = [a[0] * ca + f.d[0] * sa, a[1] * ca + f.d[1] * sa, a[2] * ca + f.d[2] * sa];
    pl.out = dot(&f.v, &across);

    let (lo0, hi0, lo1, hi1) = (FLEX_LO[2], FLEX_HI[2], ALONG_LO / ALONG_UNIT, ALONG_HI / ALONG_UNIT);
    let mut best = Place::default();
    let (mut have, mut searched) = (false, false);
    if search || near.is_none() {
        for i in 0..BEND_STEPS {
            for j in 0..ALONG_STEPS {
                let mut x = Place {
                    x0: lo0 + (hi0 - lo0) * f64::from(i) / f64::from(BEND_STEPS - 1),
                    x1: lo1 + (hi1 - lo1) * f64::from(j) / f64::from(ALONG_STEPS - 1),
                    ..Default::default()
                };
                weigh(&pl, f, &mut x);
                if !have || x.c < best.c {
                    best = x;
                    have = true;
                }
            }
        }
        descend(&pl, f, &mut best);
        searched = true;
    }
    if let Some(near) = near {
        let mut x = Place { x0: clamp(near.flex[2], lo0, hi0), x1: clamp(near.along / ALONG_UNIT, lo1, hi1), ..Default::default() };
        weigh(&pl, f, &mut x);
        descend(&pl, f, &mut x);
        if !have || x.c <= best.c * 1.10 + 1e-6 {
            best = x;
            searched = false;
        }
    }
    let mut r = Solved { abduct: pl.alpha, flex: best.t, ..Default::default() };
    r.phi = best.t[0] + best.t[1] + best.t[2];
    r.along = best.x1 * ALONG_UNIT;
    r.cost = best.c;
    r.searched = searched;
    r.miss = (best.miss * best.miss + pl.out * pl.out).sqrt();
    r.ok = r.abduct.is_finite() && r.flex[0].is_finite() && r.flex[1].is_finite() && r.flex[2].is_finite() && r.along.is_finite() && r.miss.is_finite();
    r
}

/// The three joints' turns from the rest pose as quaternions (x y z w), each in its own bone's rest frame: the knuckle's
/// swing and bend, the middle joint's bend, the last joint's. A bone's parent-local rotation is its reference rotation
/// times its turn.
pub fn finger_turns(d: &[f64; 3], abduct: f64, flex: &[f64; 3]) -> [[f32; 4]; 3] {
    let a = [0.0, 0.0, -1.0];
    let n = [a[1] * d[2] - a[2] * d[1], a[2] * d[0] - a[0] * d[2], a[0] * d[1] - a[1] * d[0]];
    let (ha, hc) = ((abduct * 0.5).sin(), (abduct * 0.5).cos());
    let aq = [n[0] * ha, n[1] * ha, n[2] * ha, hc];
    let (hf, hw) = ((flex[0] * 0.5).sin(), (flex[0] * 0.5).cos());
    let bq = [a[0] * hf, a[1] * hf, a[2] * hf, hw];
    // A * B (Hamilton): the bend first, then the swing
    let q1 = [
        (aq[3] * bq[0] + aq[0] * bq[3] + aq[1] * bq[2] - aq[2] * bq[1]) as f32,
        (aq[3] * bq[1] - aq[0] * bq[2] + aq[1] * bq[3] + aq[2] * bq[0]) as f32,
        (aq[3] * bq[2] + aq[0] * bq[1] - aq[1] * bq[0] + aq[2] * bq[3]) as f32,
        (aq[3] * bq[3] - aq[0] * bq[0] - aq[1] * bq[1] - aq[2] * bq[2]) as f32,
    ];
    let q2 = [0.0f32, 0.0, (-(flex[1] * 0.5).sin()) as f32, ((flex[1] * 0.5).cos()) as f32];
    let q3 = [0.0f32, 0.0, (-(flex[2] * 0.5).sin()) as f32, ((flex[2] * 0.5).cos()) as f32];
    [q1, q2, q3]
}

/// THE SQUEEZE. A pulled trigger closes the finger's last two joints a little more, the pad going back `travel` metres at
/// a full pull (pull 0..1): each takes travel / 0.044 radians. What a joint cannot take at its range's end goes to the
/// last joint, twice over (its lever is half as long).
pub fn squeeze(flex: &mut [f64; 3], pull: f64, travel: f64) {
    if !(pull > 0.0) || !(travel > 0.0) {
        return;
    }
    let each = (if pull > 1.0 { 1.0 } else { pull }) * travel / 0.044;
    let middle = {
        let (x, hi) = (flex[1] + each, FLEX_HI[1]);
        if hi < x {
            hi
        } else {
            x
        }
    };
    let left = each - (middle - flex[1]);
    flex[1] = middle;
    let (x, hi) = (flex[2] + each + 2.0 * left, FLEX_HI[2]);
    flex[2] = if hi < x { hi } else { x };
}

/// How far the trigger is pulled, 0..1, from the controller's trigger value: nothing in its first 2 %, all of it at the
/// 85 % the port fires at.
pub fn pull_of(trigger: f32) -> f32 {
    let x = (trigger - 0.02) / (0.85f32 - 0.02f32);
    if !(x > 0.0) {
        0.0
    } else if x > 1.0 {
        1.0
    } else {
        x
    }
}

/// One step of an exponential ease toward `to` over `dt` seconds.
pub fn ease(from: f32, to: f32, dt: f32, tau: f32) -> f32 {
    if !(tau > 1e-4) {
        return to;
    }
    from + (to - from) * (1.0 - cmath::exp(-dt / tau))
}

/// WHETHER A TRACKED INDEX FINGER IS ON THE TRIGGER. The bend measured for it (vrik::fingergrip: 0 straight .. 1 closed)
/// has no fixed level for "on the trigger", so the two levels are learned while a gun is held:
///
///   low    the lowest the finger has rested at in the last three minutes (of the bend's upper envelope, so a dropout to
///          zero is not a lift)
///   top    the bend a frame before a pull of the trigger begins; before the first pull, the highest it has rested at
///
/// With the two at least LIFT_GAP apart the finger is OFF the trigger below their middle and back ON three quarters of
/// the way up. With only one level seen and no pull yet, a finger straighter than `prior` is off. Otherwise it is on the
/// trigger. A trigger being pulled has the finger on it whatever the bend says.
#[derive(Clone, Copy, Default)]
pub struct LiftLevels {
    pub off: f32,
    pub on: f32,
    pub known: bool,
}
#[derive(Clone, Copy)]
pub struct Lift {
    /// on the trigger
    pub on: bool,
    pub pulling: bool,
    pub pulls: i32,
    /// the bend's upper envelope: up at once, down 2 a second
    pub env: f32,
    pub low: f32,
    pub rest_high: f32,
    pub touch: f32,
    pub rest: f32,
    pub bucket: [f32; Lift::BUCKETS],
    pub bucket_n: usize,
    pub bucket_at: usize,
    pub bucket_age: f32,
    pub off_for: f32,
    /// the bend a frame before (below 0: none -- the frame before was not one of these)
    pub prev: f32,
}
impl Default for Lift {
    fn default() -> Lift {
        Lift::NEW
    }
}
impl Lift {
    /// A gun's first frame: on the trigger, nothing learned.
    pub const NEW: Lift = Lift {
        on: true,
        pulling: false,
        pulls: 0,
        env: -1.0,
        low: -1.0,
        rest_high: -1.0,
        touch: -1.0,
        rest: -1.0,
        bucket: [0.0; Lift::BUCKETS],
        bucket_n: 0,
        bucket_at: 0,
        bucket_age: 0.0,
        off_for: 0.0,
        prev: -1.0,
    };
    pub const LIFT_GAP: f32 = 0.08;
    pub const BUCKETS: usize = 18;
    pub const BUCKET_S: f32 = 10.0;

    pub fn top(&self) -> f32 {
        if self.pulls > 0 {
            self.touch
        } else {
            self.rest_high
        }
    }
    /// `cfg_off`, `cfg_on`: the two levels set by hand (weapongrip.ini lift_off / lift_on), used when on > off > 0.
    pub fn levels(&self, cfg_off: f32, cfg_on: f32, prior: f32) -> LiftLevels {
        if cfg_off > 0.0 && cfg_on > cfg_off {
            return LiftLevels { off: cfg_off, on: cfg_on, known: true };
        }
        let top = self.top();
        if self.low >= 0.0 && top >= 0.0 && top - self.low >= Lift::LIFT_GAP {
            let gap = top - self.low;
            return LiftLevels { off: cmath::min(self.low + 0.5 * gap, top - 0.05), on: cmath::min(self.low + 0.75 * gap, top - 0.02), known: true };
        }
        if self.pulls == 0 && prior > 0.0 {
            return LiftLevels { off: prior, on: prior + 0.06, known: true };
        }
        LiftLevels::default()
    }
    /// Each frame the gun is held by a tracked hand: the index finger's bend, the controller's trigger value, the frame's
    /// seconds. Returns whether the finger is on the trigger.
    pub fn step(&mut self, curl: f32, trigger: f32, dt: f32, cfg_off: f32, cfg_on: f32, prior: f32) -> bool {
        if !curl.is_finite() || !trigger.is_finite() {
            return self.on;
        }
        let dt = if !(dt > 0.0) {
            0.0
        } else if dt > 0.1 {
            0.1
        } else {
            dt
        };
        let curl = if curl < 0.0 {
            0.0
        } else if curl > 1.0 {
            1.0
        } else {
            curl
        };
        self.env = if self.env < 0.0 { curl } else { cmath::max(curl, self.env - 2.0 * dt) };
        // the lowest of the envelope in the last BUCKETS * BUCKET_S seconds
        if self.bucket_n == 0 {
            self.bucket[0] = self.env;
            self.bucket_n = 1;
            self.bucket_at = 0;
            self.bucket_age = 0.0;
        } else {
            self.bucket_age += dt;
            if self.bucket_age >= Lift::BUCKET_S {
                self.bucket_age = 0.0;
                self.bucket_at = (self.bucket_at + 1) % Lift::BUCKETS;
                self.bucket[self.bucket_at] = self.env;
                if self.bucket_n < Lift::BUCKETS {
                    self.bucket_n += 1;
                }
            } else {
                self.bucket[self.bucket_at] = cmath::min(self.bucket[self.bucket_at], self.env);
            }
        }
        self.low = self.bucket[0];
        for k in 1..self.bucket_n {
            self.low = cmath::min(self.low, self.bucket[k]);
        }
        let pull = if self.pulling { trigger > 0.015 } else { trigger > 0.03 };
        if pull && !self.pulling {
            // the bend a frame BEFORE the trigger moved, where there is one: a quick pull has gone a long way in its first
            // frame, and taken for the finger resting on the trigger it would put the levels above where it rests
            let was = if self.prev >= 0.0 { cmath::min(self.prev, curl) } else { curl };
            self.touch = if self.pulls > 0 { self.touch + 0.4 * (was - self.touch) } else { was };
            self.pulls += 1;
        }
        self.pulling = pull;
        self.prev = curl;
        if self.pulls == 0 {
            self.rest = if self.rest < 0.0 { curl } else { ease(self.rest, curl, dt, 0.05) };
            self.rest_high = cmath::max(self.rest_high, self.rest);
        }
        let lv = self.levels(cfg_off, cfg_on, prior);
        if pull || !lv.known {
            self.on = true;
            self.off_for = 0.0;
        } else if self.on {
            // off only once it has stayed below for a moment: one bad sample is not a lift
            self.off_for = if curl < lv.off { self.off_for + dt } else { 0.0 };
            if self.off_for >= 0.04 {
                self.on = false;
                self.off_for = 0.0;
            }
        } else if curl > lv.on {
            self.on = true;
        }
        self.on
    }
}
