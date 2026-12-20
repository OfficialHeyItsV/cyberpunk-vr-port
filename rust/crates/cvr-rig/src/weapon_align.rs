//! EVERY GUN ON THE RIFLES' LINE (r44, 2026-11-24; our 0.2.45 build's include/Anim/WeaponAlignSolve.hpp): the
//! arithmetic of it, apart from the game. vrik::weapon_grip steps it once a batch of pose passes and the arms' solve
//! (vrik::pose_hook) takes the turn.
//!
//! One calibration (the wrist's) says how the drawn hand sits on the controller, and a gun points wherever its own hold
//! has it in that hand. The holds differ: the rifles keep the weapon's slot in the hand exactly as the rig's rest pose has
//! it, a pistol's is turned 16.7 degrees from that, a revolver's 10.7, a double barrel's 11, the Osprey's 13.7. So the hand
//! and the gun are turned together, about the gun's grip, by what the slot is turned from its rest:
//!
//! ```text
//!     C = rest * conj(now)        in the hand's own frame; wrist' = wrist * C
//! ```
//!
//! so that the gun's frame, hand * now, is hand * rest for every gun: the rifles'. The grip stays where it was (the wrist
//! is moved by what the turn would have moved the grip), and a rifle is not touched at all -- a turn under a quarter of a
//! degree is none, to the bit.
//!
//! WHEN THE SLOT IS NOT A HOLD'S (a gun swung as a club, spun, loaded by the game's own animation): it counts in full up
//! to FULL_DEG from its rest and not at all from NONE_DEG (this gun's last steady hold, `home`, stands in for it); and the
//! turn goes after the slot at FOLLOW_DEG_PER_S at the most, and not at all while the slot itself turns faster than
//! FAST_DEG_PER_S.
//!
//! Float throughout, like the rig's own arithmetic; operation for operation as the header.
use cvr_body::cmath;

pub const PI: f32 = std::f32::consts::PI;
/// The slot counts in full up to the first, not at all from the second: deg from its rest.
pub const FULL_DEG: f32 = 21.0;
pub const NONE_DEG: f32 = 27.0;
/// A turn smaller than the first is no turn, from the second it is whole: deg.
pub const DEAD_DEG: f32 = 0.25;
pub const LIVE_DEG: f32 = 0.75;
/// The most the turn and its pivot change while a gun is held.
pub const FOLLOW_DEG_PER_S: f32 = 180.0;
pub const FOLLOW_M_PER_S: f32 = 0.6;
/// The slot is followed in full while it turns slower than the first, not at all from the second: deg a second.
pub const SLOW_DEG_PER_S: f32 = 150.0;
pub const FAST_DEG_PER_S: f32 = 300.0;
/// A hold is steady when the slot has stayed within this much for this long.
pub const STEADY_DEG: f32 = 0.5;
pub const STEADY_S: f32 = 0.10;
/// A hand with no gun in it keeps its turn this long (a gun that is back at once finds it), then loses it over this long.
pub const GRACE_S: f32 = 0.25;
pub const OUT_S: f32 = 0.18;

pub type Q = [f32; 4];
pub type V3 = [f32; 3];
pub const ID: Q = [0.0, 0.0, 0.0, 1.0];

// ---- rotations as x y z w ----
pub fn is_identity(q: &Q) -> bool {
    q[0] == 0.0 && q[1] == 0.0 && q[2] == 0.0 && q[3] == 1.0
}
pub fn finite4(q: &Q) -> bool {
    q[0].is_finite() && q[1].is_finite() && q[2].is_finite() && q[3].is_finite()
}
pub fn finite3(v: &V3) -> bool {
    v[0].is_finite() && v[1].is_finite() && v[2].is_finite()
}
pub fn mul(a: &Q, b: &Q) -> Q {
    let x = a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1];
    let y = a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0];
    let z = a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3];
    let w = a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2];
    [x, y, z, w]
}
pub fn conj(q: &Q) -> Q {
    [-q[0], -q[1], -q[2], q[3]]
}
/// A rotation, its w not negative. False (and no rotation at all) for what is not one.
pub fn unit(q: &mut Q) -> bool {
    let n = cmath::sqrt(q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]);
    if !n.is_finite() || !(n > 1e-6) {
        *q = ID;
        return false;
    }
    let s = (if q[3] < 0.0 { -1.0 } else { 1.0 }) / n;
    for k in 0..4 {
        q[k] *= s;
    }
    true
}
pub fn turn(q: &Q, v: &V3) -> V3 {
    let tx = 2.0 * (q[1] * v[2] - q[2] * v[1]);
    let ty = 2.0 * (q[2] * v[0] - q[0] * v[2]);
    let tz = 2.0 * (q[0] * v[1] - q[1] * v[0]);
    let x = v[0] + q[3] * tx + (q[1] * tz - q[2] * ty);
    let y = v[1] + q[3] * ty + (q[2] * tx - q[0] * tz);
    let z = v[2] + q[3] * tz + (q[0] * ty - q[1] * tx);
    [x, y, z]
}
/// How far a rotation turns, 0..180 deg.
pub fn angle_deg(q: &Q) -> f32 {
    let v = cmath::sqrt(q[0] * q[0] + q[1] * q[1] + q[2] * q[2]);
    2.0 * cmath::atan2(v, q[3].abs()) * (180.0 / PI)
}
/// ...and how far two are apart.
pub fn between_deg(a: &Q, b: &Q) -> f32 {
    angle_deg(&mul(&conj(a), b))
}
/// From a to b by f (0 is a, 1 is b, each to the bit), the short way round.
pub fn toward(a: &Q, b: &Q, f: f32) -> Q {
    if !(f > 0.0) {
        return *a;
    }
    if f >= 1.0 {
        return *b;
    }
    let mut dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let sign = if dot < 0.0 { -1.0 } else { 1.0 };
    dot *= sign;
    let (mut wa, mut wb) = (1.0 - f, f);
    if dot < 0.9995 {
        let th = cmath::acos(dot);
        let s = cmath::sin(th);
        wa = cmath::sin((1.0 - f) * th) / s;
        wb = cmath::sin(f * th) / s;
    }
    let mut r = [0.0f32; 4];
    for k in 0..4 {
        r[k] = a[k] * wa + b[k] * (wb * sign);
    }
    unit(&mut r);
    r
}
pub fn smooth01(x: f32) -> f32 {
    if !(x > 0.0) {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    x * x * (3.0 - 2.0 * x)
}
/// A turn that is too small to be one is none; between the two sizes it comes in smoothly, about the same axis.
pub fn dead(q: &Q) -> Q {
    let deg = angle_deg(q);
    let s = smooth01((deg - DEAD_DEG) / (LIVE_DEG - DEAD_DEG));
    if !(s > 0.0) {
        return ID;
    }
    let sign = if q[3] < 0.0 { -1.0 } else { 1.0 };
    let mut r = [q[0] * sign, q[1] * sign, q[2] * sign, q[3] * sign]; // whole: as it is, its w not negative
    if s < 1.0 {
        let v = cmath::sqrt(q[0] * q[0] + q[1] * q[1] + q[2] * q[2]);
        if !(v > 1e-9) {
            return ID;
        }
        let half = cmath::atan2(v, q[3].abs()) * s;
        let k = cmath::sin(half) / v * sign;
        r = [q[0] * k, q[1] * k, q[2] * k, cmath::cos(half)];
        unit(&mut r);
    }
    r
}

/// What a batch of pose passes finds in one hand.
#[derive(Clone, Copy)]
pub struct Seen {
    /// it holds a firearm, and guns are to be turned
    pub gun: bool,
    /// it holds something that is not one
    pub other: bool,
    /// nothing is to change (the gun is carried in the other hand, and comes back)
    pub frozen: bool,
    /// the gun sits in the hand as its hold has it (no reload of the game's own)
    pub trusted: bool,
    /// another gun than the one last seen in this hand
    pub another: bool,
    /// the weapon's slot in the hand: as the rig's rest pose has it,
    pub rest: Q,
    /// as this batch's pose has it,
    pub now: Q,
    /// and where
    pub at: V3,
}
impl Default for Seen {
    fn default() -> Seen {
        Seen { gun: false, other: false, frozen: false, trusted: false, another: false, rest: ID, now: ID, at: [0.0; 3] }
    }
}

/// One hand's turn.
#[derive(Clone, Copy)]
pub struct Hand {
    // ---- what is applied ----
    /// in the hand's frame: wrist' = wrist * turn
    pub turn: Q,
    /// what that moves the wrist by, in the turned hand's frame: the pivot stays put
    pub shift: V3,
    /// the turn is one
    pub on: bool,
    // ---- how it gets there ----
    /// the gun's grip in the hand: what the turn is about
    pub pivot: V3,
    /// a gun was in the hand at the last step
    pub held: bool,
    /// this gun's turn at its last steady hold, its grip there
    pub home: Q,
    pub home_at: V3,
    pub home_ok: bool,
    /// the turn a hold is being steady about, for this long, s (under 0: none)
    pub steady: Q,
    pub steady_for: f32,
    /// the slot's own turn at the last step with a gun
    pub last: Q,
    /// how long no gun has been in the hand, s
    pub away: f32,
    /// the turn the hand had as the way back to none began
    pub from: Q,
    pub leaving: bool,
    // ---- for the log ----
    /// how far the slot is turned from its rest, deg, how far that counts, and how fast the slot turns, deg a second
    pub live_deg: f32,
    pub weight: f32,
    pub speed: f32,
    /// this step took the gun's first steady hold
    pub home_new: bool,
}
impl Default for Hand {
    fn default() -> Hand {
        Hand::NEW
    }
}
impl Hand {
    /// No turn, nothing seen (a static's first value; Default is this).
    pub const NEW: Hand = Hand {
        turn: ID,
        shift: [0.0; 3],
        on: false,
        pivot: [0.0; 3],
        held: false,
        home: ID,
        home_at: [0.0; 3],
        home_ok: false,
        steady: ID,
        steady_for: -1.0,
        last: ID,
        away: 0.0,
        from: ID,
        leaving: false,
        live_deg: 0.0,
        weight: 0.0,
        speed: 0.0,
        home_new: false,
    };

    pub fn reset(&mut self) {
        *self = Hand::default();
    }

    pub fn apply(&mut self) {
        self.on = !is_identity(&self.turn);
        if !self.on {
            self.shift = [0.0; 3];
            return;
        }
        let moved = turn(&conj(&self.turn), &self.pivot);
        for k in 0..3 {
            self.shift[k] = moved[k] - self.pivot[k];
        }
        if !finite3(&self.shift) || !finite4(&self.turn) {
            self.turn = ID;
            self.shift = [0.0; 3];
            self.on = false;
        }
    }

    pub fn step(&mut self, s: &Seen, dt: f32) {
        self.home_new = false;
        let dt = if !(dt > 0.0) || !dt.is_finite() { 0.001 } else { dt };
        if s.frozen {
            return;
        }
        let mut live = ID;
        let mut gun = s.gun && finite4(&s.rest) && finite4(&s.now) && finite3(&s.at);
        if gun {
            live = mul(&s.rest, &conj(&s.now));
            gun = unit(&mut live);
        }
        if gun {
            let first = !self.held || s.another;
            if s.another {
                self.home_ok = false;
                self.steady_for = -1.0;
            }
            self.held = true;
            self.away = 0.0;
            self.leaving = false;
            self.live_deg = angle_deg(&live);
            self.weight = if s.trusted { 1.0 - smooth01((self.live_deg - FULL_DEG) / (NONE_DEG - FULL_DEG)) } else { 0.0 };
            self.speed = if first { 0.0 } else { between_deg(&self.last, &live) / dt };
            self.last = live;
            // where the turn is to be: the slot's own as far as it counts, this gun's last steady hold for the rest
            let want = dead(&toward(if self.home_ok { &self.home } else { &ID }, &live, self.weight));
            let mut about = [0.0f32; 3];
            for k in 0..3 {
                about[k] = if self.home_ok && self.weight < 1.0 { self.home_at[k] + (s.at[k] - self.home_at[k]) * self.weight } else { s.at[k] };
            }
            // a steady hold is remembered
            if s.trusted && self.live_deg <= FULL_DEG {
                if self.steady_for >= 0.0 && between_deg(&self.steady, &live) <= STEADY_DEG {
                    self.steady_for += dt;
                } else {
                    self.steady = live;
                    self.steady_for = 0.0;
                }
                if self.steady_for >= STEADY_S {
                    self.home_new = !self.home_ok;
                    self.home = live;
                    self.home_at = s.at;
                    self.home_ok = true;
                }
            } else {
                self.steady_for = -1.0;
            }
            if first {
                // a gun that has just come into the hand is on its line from its first frame
                self.turn = want;
                self.pivot = about;
            } else {
                // after it: at once while the slot is still or slow and near, not at all while the gun is swung
                let go = 1.0 - smooth01((self.speed - SLOW_DEG_PER_S) / (FAST_DEG_PER_S - SLOW_DEG_PER_S));
                let left = between_deg(&self.turn, &want);
                let most = FOLLOW_DEG_PER_S * dt * go;
                if left <= most {
                    self.turn = want;
                } else if most > 0.0 {
                    self.turn = toward(&self.turn, &want, most / left);
                }
                let d = [about[0] - self.pivot[0], about[1] - self.pivot[1], about[2] - self.pivot[2]];
                let gap = cmath::sqrt(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
                let reach = FOLLOW_M_PER_S * dt * go;
                if gap <= reach {
                    self.pivot = about;
                } else if reach > 0.0 {
                    for k in 0..3 {
                        self.pivot[k] += d[k] * (reach / gap);
                    }
                }
            }
        } else if s.other {
            // something else has come into the hand: it is held as it always was, from its first frame
            self.turn = ID;
            self.held = false;
            self.leaving = false;
            self.home_ok = false;
            self.steady_for = -1.0;
            self.away = GRACE_S + OUT_S;
            self.live_deg = 0.0;
            self.weight = 0.0;
            self.speed = 0.0;
        } else {
            if self.held {
                self.away = 0.0;
            }
            self.held = false;
            self.away += dt;
            self.live_deg = 0.0;
            self.weight = 0.0;
            self.speed = 0.0;
            if self.away > GRACE_S {
                self.home_ok = false;
                self.steady_for = -1.0;
                if !self.leaving {
                    self.from = self.turn;
                    self.leaving = true;
                }
                let x = (self.away - GRACE_S) / OUT_S;
                if x >= 1.0 {
                    self.turn = ID;
                } else {
                    self.turn = dead(&toward(&self.from, &ID, smooth01(x)));
                }
            }
        }
        self.apply();
    }
}
