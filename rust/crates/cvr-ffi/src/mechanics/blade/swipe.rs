//! Controller rules for handheld swords. Distances in metres, time on the input clock.
//! These only allow a new probe. The engine still has to return a valid contact.
pub(in crate::mechanics) const CONTACT_SKIN: f32 = 0.038;
pub(in crate::mechanics) const RETURN_SECONDS: f64 = 0.045;
pub(in crate::mechanics) const HAND_SAMPLE: f64 = 0.018;
pub(in crate::mechanics) const EDGE: f32 = 0.20;

/// Only after a katana swipe has supporting XR history. Allow for sample
/// timing jitter of one 90 Hz sample. The longer window still has to
/// pass the speed check and a single return cannot exceed 85 cm.
pub(in crate::mechanics) fn tracked_limit(seconds: f64) -> f64 {
    ((seconds + 1.0 / 90.0) * 42.0).min(0.85)
}

// No gap is ever used as an attack. Only the next, independently
// verified stroke may start from an unchanged pose after a short hitch.
pub(in crate::mechanics) fn rest_after_hitch(dt: f64, travel: f64, turn: f64) -> bool {
    dt > 0.100 && dt <= 0.200 && (0.0..=0.015).contains(&travel) && (0.0..=0.05).contains(&turn)
}

#[test]
fn hitch_is_not_a_tracking_jump() {
    assert!(rest_after_hitch(0.148, 0.0, 0.0));
    for (dt, travel, turn) in [(0.098,0.,0.), (0.205,0.,0.), (0.148,0.49,0.), (0.148,0.,0.2), (0.148,f64::NAN,0.)] {
        assert!(!rest_after_hitch(dt,travel,turn));
    }
}

// w_katana__common in hand_collision/weapon_shapes.json. Use the centre of
// the last mesh section when the attachment is missing or still at the grip.
pub(super) const KATANA_TIP: [f32; 4] = [0.0, -0.0551, 0.9177, 0.0];

pub(super) fn edge_min(sword: bool) -> f32 {
    if sword {
        EDGE
    } else {
        0.96
    }
}

pub(super) fn aligned(projection: f32, distance_squared: f32, minimum: f32) -> bool {
    projection > 0.0 && projection * projection >= distance_squared * minimum * minimum
}

pub(super) fn blade_start(sword: bool, length: f32) -> f32 {
    if sword {
        (0.03 / length.max(0.03)).min(0.10)
    } else {
        0.10
    }
}

pub(in crate::mechanics) fn short_motion(along: f64, across: f64, distance: f64, sword: bool) -> bool {
    // Preserve existing backhand and axial gestures. Relax the forward
    // edge test for short strokes, including the beginning of a return.
    along.max(across.abs()) >= 0.65 * distance || (sword && across >= f64::from(EDGE) * distance)
}

/// During a gesture combo the visual grip can stay seated in the target
/// across two thrusts. Measure withdrawal and renewed advance from the
/// tracked hand, along the original thrust axis. Never count the extraction.
#[derive(Default)]
pub(super) struct Restab {
    back: f32,
    forward: f32,
    withdrawn: bool,
}
impl Restab {
    pub(super) fn advance(&mut self, axis: &V4, hand: &V4, seconds: f64) -> bool {
        let delta = dot(axis, hand);
        let length2 = dot(hand, hand);
        if !delta.is_finite() || !length2.is_finite() || !(0.0..=0.100).contains(&seconds)
            || length2 > (tracked_limit(seconds) as f32).max(0.45).powi(2)
        {
            *self = Self::default();
            return false;
        }
        if !self.withdrawn {
            self.back = (self.back - delta).max(0.0);
            self.withdrawn = self.back >= 0.085;
            return false;
        }
        self.forward = (self.forward + delta).max(0.0);
        self.forward >= 0.045 && delta > 0.001 && delta * delta >= 0.36 * length2
    }
}

#[test]
fn restab_requires_a_pullback_then_a_second_drive() {
    let axis = [0., 1., 0., 0.];
    for hz in [30., 45., 60., 72., 90., 120., 144.] {
        let mut rearm = Restab::default();
        let mut sample = |dy| rearm.advance(&axis, &[0., dy, 0., 0.], 1. / hz);
        for _ in 0..6 {
            for d in [0.055, -0.01, 0., -0.01, 0.01] { assert!(!sample(d)); }
        }
        for _ in 0..5 { assert!(!sample(-0.021)); }
        for _ in 0..20 {
            assert!(!sample(0.002));
            assert!(!sample(-0.002));
        }
        assert!(!sample(0.035));
        assert!(sample(0.016));
    }
}

#[test]
fn restab_rejects_tracking_jumps_and_lateral_motion() {
    let axis = [0., 1., 0., 0.];
    let mut r = Restab::default();
    for d in [[0., -0.2, 0., 0.], [0.1, 0., 0., 0.], [0., 1.5, 0., 0.], [0., 0.12, 0., 0.],
              [0., -0.15, 0., 0.], [0., f32::NAN, 0., 0.], [0., 0.12, 0., 0.]] {
        assert!(!r.advance(&axis, &d, 0.011));
    }
}

#[derive(Default)]
pub(super) struct Turn {
    direction: [f32; 3],
    back: f32,
    since: f64,
}

/// Only the reversal signal of an already verified controller path.
/// Keep the same 1 cm rounding margin below the single-tick limit at
/// short intervals too. Never shorten the sweep, impulse or thrust.
pub(in crate::mechanics) fn direction_sample(motion: V4, translation: f64, seconds: f64) -> V4 {
    if !(0.004..=0.100).contains(&seconds) { return motion; }
    let limit = (tracked_limit(seconds) - 0.01).max(0.45);
    if translation > limit { mul(&motion, (limit / translation) as f32) } else { motion }
}

impl Turn {
    // A hit on the arm and a second contact on the chest a frame later
    // belong to one pass. A crossed and cleared return needs no time gate.
    pub(super) fn continuing(&self, motion: V4, now: f64) -> bool {
        let [a,b,c] = self.direction;
        let [x,y,z,_] = motion;
        (0.0..0.16).contains(&(now - self.since))
            && a*x + b*y + c*z >= -(0.15 * (x*x + y*y + z*z).sqrt()).max(0.003)
    }

    pub(super) fn begin(delta: [f32; 4], now: f64) -> Self {
        let [x, y, z, _] = delta;
        let n = (x * x + y * y + z * z).sqrt();
        let direction = if n > 0.001 && n.is_finite() {
            [x / n, y / n, z / n]
        } else {
            [0.0; 3]
        };
        Self {
            direction,
            since: now,
            back: 0.0,
        }
    }

    /// Integrate signed travel back from the turning point. A stationary
    /// controller, a continuing pass or small tracking noise cannot rearm.
    pub(super) fn returned(&mut self, delta: [f32; 4], now: f64) -> bool {
        self.returned_sample(delta, now, 0.0)
    }

    pub(super) fn returned_sample(&mut self, delta: [f32; 4], now: f64, seconds: f64) -> bool {
        let [x, y, z, _] = delta;
        let [a, b, c] = self.direction;
        let d = x * a + y * b + z * c;
        let norm2 = x * x + y * y + z * z;
        // A validated XR interval can cover more than 45 cm at the outer station.
        let timed = (0.004..=0.100).contains(&seconds);
        let limit = if timed {
            (seconds as f32 * 36.).clamp(0.45, 1.85).max(tracked_limit(seconds) as f32)
        } else {
            0.45
        };
        if !norm2.is_finite() || norm2 > limit * limit || now < self.since {
            *self = Self::default();
            return false;
        }
        self.back = (self.back - d).max(0.0);
        let interval = if timed && self.back >= 0.065 { 0.024 } else { RETURN_SECONDS };
        now - self.since >= interval && self.back >= 0.045 && d < -0.001 && d * d >= 0.04 * norm2
    }
}

use super::{add, dist, dot, lerp, mul, norm, sub, V4};

/// Only a new tracking sample advances katana collision history. The clock is
/// XR time, independent of simulation speed and presentation cadence.
pub(in crate::mechanics) fn duplicate(katana: bool, previous: f32, current: f32) -> bool {
    katana && previous == current
}

/// The controller must move too. Like Mantis, allow rotation and translation,
/// capped by the motion of the solved blade relative to the player.
pub(in crate::mechanics) fn driven(grip: f64, radians: f64, solved: f64) -> f64 {
    if !grip.is_finite() || !radians.is_finite() || !solved.is_finite() {
        return 0.;
    }
    grip.max(radians * 0.65).min(solved).max(0.)
}

pub(in crate::mechanics) fn moving(distance: f64, seconds: f64) -> bool {
    (0.004..=0.100).contains(&seconds) && distance >= 0.003 && distance.is_finite()
}

#[derive(Clone, Copy)]
pub(in crate::mechanics) struct Motion {
    pub hand: V4,
    pub turn: V4,
    pub seconds: f64,
}
impl From<V4> for Motion {
    fn from(hand: V4) -> Self {
        Self {
            hand,
            turn: hand,
            seconds: 0.,
        }
    }
}

/// Interpolate the *axis*, not the tip chord. Pure translation still has one
/// continuous sweep. A 15-degree step loses under 8 mm at common katana reach.
/// Exact opposite directions have no unique rotation plane.
pub(super) struct Arc {
    pub count: u32,
    old: (V4, V4),
    new: (V4, V4),
    angle: f32,
}
impl Arc {
    pub(super) fn new(a: V4, b: V4, c: V4, d: V4, enabled: bool) -> Self {
        let angle = if enabled {
            dot(&norm(&sub(&b, &a)), &norm(&sub(&d, &c))).clamp(-1., 1.).acos()
        } else {
            0.
        };
        let count = if angle.is_finite() && angle < std::f32::consts::PI - 0.001 {
            (angle / (std::f32::consts::PI / 12.)).ceil().clamp(1., 12.) as u32
        } else {
            1
        };
        Self {
            count,
            old: (a, b),
            new: (c, d),
            angle,
        }
    }

    pub(super) fn at(&self, i: u32) -> (V4, V4) {
        if i == 0 {
            return self.old;
        }
        if i >= self.count {
            return self.new;
        }
        let (a, b) = self.old;
        let (c, d) = self.new;
        let t = i as f32 / self.count as f32;
        let base = lerp(&a, &c, t);
        let length = dist(&a, &b) * (1. - t) + dist(&c, &d) * t;
        let axis = norm(&add(
            &mul(&norm(&sub(&b, &a)), ((1. - t) * self.angle).sin()),
            &mul(&norm(&sub(&d, &c)), (t * self.angle).sin()),
        ));
        (base, add(&base, &mul(&axis, length)))
    }

    pub(super) fn speed(&self, from: &V4, to: &V4, seconds: f64) -> f64 {
        let rate = f64::from(dist(from, to)) * f64::from(self.count) / seconds;
        if (0.004..=0.100).contains(&seconds) && rate.is_finite() {
            rate.min(30.)
        } else {
            0.
        }
    }
}

pub(super) fn closest_fraction(p: &V4, a: &V4, b: &V4) -> f32 {
    let ab = sub(b, a);
    let d = dot(&ab, &ab);
    if d > 1e-7 {
        (dot(&sub(p, a), &ab) / d).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Distance to the swept blade, including the ends of the active interval.
/// Adjacent samples are at most 10 mm apart for a normal swipe. The closest
/// measured distance is conservative, even at the subdivision limit.
pub(super) fn surface_gap(point: &V4, a: &V4, b: &V4, c: &V4, d: &V4) -> f32 {
    let n = ((dist(a,c).max(dist(b,d)) * 100.0).ceil() as u32).clamp(1, 96);
    let mut gap = f32::INFINITY;
    let mut station = 0.0;
    for j in 0..=n {
        let t = j as f32 / n as f32;
        let (root, tip) = (lerp(a, c, t), lerp(b, d, t));
        let u = closest_fraction(point, &root, &tip);
        let distance = dist(point, &lerp(&root, &tip, u));
        if distance < gap {
            gap = distance;
            station = u;
        }
    }
    // Follow the best station through time. Unlike a diagonal between
    // different stations this segment lies entirely on the swept surface.
    let from = lerp(a, b, station);
    let to = lerp(c, d, station);
    gap.min(dist(point, &super::closest(point, &from, &to)))
}

#[cfg(test)]
mod reversal_tests {
    use super::*;

    #[test]
    fn fast_return_rearms_only_after_the_tracking_check() {
        let previous = [-0.35, 0., 0., 0.];
        let delta = [0.88, 0., 0., 0.];
        // An unverified jump that spans the whole arc must stay rejected.
        assert!(!Turn::begin(previous, 0.).returned_sample(delta, 0.078, 0.008));
        // This 8 ms game tick had a separate, verified intermediate grip.
        let turn = direction_sample(delta, 0.88, 0.008);
        assert!(!Turn::begin(previous, 0.).returned_sample(turn, 0.012, 0.008));
        assert!(!Turn::begin(delta, 0.).returned_sample(turn, 0.078, 0.008));
        assert!(Turn::begin(previous, 0.).returned_sample(turn, 0.078, 0.008));
    }
}
