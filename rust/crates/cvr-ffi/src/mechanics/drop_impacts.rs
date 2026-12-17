//! Impacts against dropped VR items. The only owner of pose, sleep and
//! recovery is still Toss. No entity handles cross into the physics thread.
use super::*;
use cvr_rig::vrik::physhands::loose::{read_drop_frame, LooseFrame, TRACK_DROPS};
use std::sync::atomic::Ordering::Relaxed;
use std::time::Instant;

#[derive(Default)]
pub(super) struct Motion {
    last: LooseFrame,
    next: LooseFrame,
}
static SHOTS: Mutex<Vec<(Instant, V3, V3)>> = Mutex::new(Vec::new());
pub(in crate::mechanics) fn has_drops() -> bool {
    TRACK_DROPS.load(Relaxed)
}
pub(super) fn watch(on: bool) {
    TRACK_DROPS.store(on, Relaxed);
    if !on {
        SHOTS.lock().unwrap_or_else(|p| p.into_inner()).clear();
    }
}
pub(in crate::mechanics) fn shot(origin: V3, dir: V3) {
    if !has_drops()
        || !origin.iter().all(|p| p.is_finite())
        || !(0.99..1.01).contains(&dot(dir, dir))
    {
        return;
    }
    let mut q = SHOTS.lock().unwrap_or_else(|p| p.into_inner());
    if q.len() < 64 && has_drops() {
        q.push((Instant::now(), origin, dir));
    }
}

fn minus(a: V3, b: V3) -> V3 {
    [0, 1, 2].map(|i| a[i] - b[i])
}
fn plus(a: V3, b: V3) -> V3 {
    [0, 1, 2].map(|i| a[i] + b[i])
}
fn times(v: V3, s: f64) -> V3 {
    v.map(|c| c * s)
}
fn target(b: &Flying) -> bool {
    b.id != 0 && b.def.half.iter().all(|x| x.is_finite() && *x > 0.0)
}
fn velocity(b: &Flying) -> V3 {
    if b.settled || b.rest.is_some() {
        [0.0; 3]
    } else {
        b.v
    }
}
fn mass(b: &Flying) -> f64 {
    if b.empty {
        0.32
    } else {
        1.0
    }
}

// Clip a swept segment on one separating axis. Retain entry time and
// normal, including a contact on a face at the beginning of the frame.
struct Window {
    near: f64,
    far: f64,
    n: V3,
}
impl Window {
    fn new(end: f64) -> Self {
        Self {
            near: f64::NEG_INFINITY,
            far: end,
            n: [0.0; 3],
        }
    }
    fn clip(&mut self, origin: V3, delta: V3, axis: V3, r: f64) -> bool {
        let o = dot(origin, axis);
        let d = dot(delta, axis);
        if d.abs() < 1e-9 {
            return o.abs() <= r;
        }
        let t = -o / d;
        let k = r / d.abs();
        if t - k > self.near {
            self.near = t - k;
            self.n = times(axis, -d.signum());
        }
        self.far = self.far.min(t + k);
        self.near <= self.far && self.far >= 0.0
    }
}
const AXES: [V3; 3] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
#[derive(Clone, Copy)]
struct Shape {
    c: V3,
    axes: [V3; 3],
    half: V3,
}
impl Shape {
    fn of(b: &Flying) -> Self {
        Self {
            c: b.c,
            axes: AXES.map(|a| qrot(b.q, a)),
            half: b.def.half,
        }
    }
    fn radius(&self, axis: V3) -> f64 {
        (0..3)
            .map(|i| dot(axis, self.axes[i]).abs() * self.half[i])
            .sum()
    }
    fn closest(&self, p: V3) -> V3 {
        let mut r = self.c;
        for i in 0..3 {
            let along = dot(minus(p, self.c), self.axes[i]).clamp(-self.half[i], self.half[i]);
            r = plus(r, times(self.axes[i], along));
        }
        r
    }
    fn ray(&self, origin: V3, dir: V3, limit: f64) -> Option<f64> {
        let mut w = Window::new(limit);
        for i in 0..3 {
            if !w.clip(minus(origin, self.c), dir, self.axes[i], self.half[i]) {
                return None;
            }
        }
        Some(w.near.max(0.0))
    }
    // Continuous OBB vs OBB over the frame, with both bodies moving.
    // Return the point on self relative to its centre, and the impulse normal.
    fn sweep(&self, other: &Shape, travel: V3) -> Option<(V3, V3)> {
        let delta = minus(other.c, self.c);
        if len3(delta) > len3(self.half) + len3(other.half) + len3(travel) {
            return None;
        }
        let mut w = Window::new(1.0);
        let mut test = |n| w.clip(delta, travel, n, self.radius(n) + other.radius(n));
        for &axis in self.axes.iter().chain(&other.axes) {
            if !test(axis) {
                return None;
            }
        }
        for a in self.axes {
            for b in other.axes {
                let axis = cross(a, b);
                let l = len3(axis);
                if l > 1e-6 && !test(times(axis, 1.0 / l)) {
                    return None;
                }
            }
        }
        // Suppress separating overlaps and contacts at rest.
        if w.near < 0.0 && dot(delta, travel) >= 0.0 {
            return None;
        }
        let at = plus(other.c, times(travel, w.near.max(0.0)));
        Some((minus(self.closest(at), self.c), times(w.n, -1.0)))
    }
}

fn kick(b: &mut Flying, arm: V3, dv: V3) {
    let spin = if b.settled || b.rest.is_some() {
        [0.0; 3]
    } else {
        b.w
    };
    b.v = clamp_len(plus(velocity(b), dv), MAX_V);
    b.w = clamp_len(
        plus(spin, times(cross(arm, dv), 1.0 / b.def.inertia.max(0.0001))),
        MAX_W,
    );
    b.settled = false;
    b.rest = None;
    b.rest_at = None;
    b.floor = None;
    b.t = 0.0;
    b.touch = 0.0;
}
impl Toss {
    pub(super) fn check_targets(&mut self) {
        if !self.live.iter().any(target) {
            watch(false);
            self.impacts = Motion::default();
        }
    }
    fn bullet(&mut self, p: V3, d: V3) {
        let Some((i, t)) = self
            .live
            .iter()
            .enumerate()
            .filter(|(_, b)| target(b))
            .filter_map(|(i, b)| Shape::of(b).ray(p, d, 64.0).map(|t| (i, t)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return;
        };
        let hit = plus(p, times(d, t));
        // Stop just before the surface. Do not let a wall or table transmit a shot.
        if t > 0.002
            && self
                .rays
                .ray_first_hard(&self.cfg, p, minus(hit, times(d, 0.002)))
                .is_some()
        {
            return;
        }
        let b = &mut self.live[i];
        let dv = plus(times(d, 2.2 / mass(b).sqrt()), [0., 0., 0.85]);
        kick(b, minus(hit, b.c), dv);
    }
    fn pairs(&mut self, dt: f64) {
        for i in 0..self.live.len() {
            let (prev, tail) = self.live.split_at_mut(i);
            let a = &mut tail[0];
            if !target(a) || a.struck_until > self.clock {
                continue;
            }
            for b in prev
                .iter_mut()
                .filter(|b| target(b) && b.struck_until <= self.clock)
            {
                let v = minus(velocity(b), velocity(a));
                if dot(v, v) < 0.04 {
                    continue;
                }
                let sa = Shape::of(a);
                let sb = Shape::of(b);
                let Some((arm, n)) = sa.sweep(&sb, times(v, dt)) else {
                    continue;
                };
                let speed = dot(v, n);
                if speed < 0.2 {
                    continue;
                }
                let impulse = 1.32 * speed / (1.0 / mass(a) + 1.0 / mass(b));
                let arm_b = minus(sb.closest(a.c), b.c);
                kick(a, arm, times(n, impulse / mass(a)));
                kick(b, arm_b, times(n, -impulse / mass(b)));
                a.struck_until = self.clock + 0.045;
                b.struck_until = a.struck_until;
                break;
            }
        }
    }
    fn loose_contacts(&mut self) {
        let m = &mut self.impacts;
        if !read_drop_frame(m.last.time, &mut m.next) {
            return;
        }
        let dt = m.next.time - m.last.time;
        if (0.001..=0.12).contains(&dt) {
            for (i, o) in m.next.bounds.iter().enumerate() {
                let Some(prev) = m
                    .last
                    .bounds
                    .get(i)
                    .filter(|p| p.key == o.key)
                    .or_else(|| m.last.bounds.iter().find(|p| p.key == o.key))
                else {
                    continue;
                };
                let travel = minus(o.centre, prev.centre);
                let speed = len3(travel) / dt;
                if !(0.30..=32.0).contains(&speed) {
                    continue;
                }
                let shape = Shape {
                    c: prev.centre,
                    half: o.half,
                    axes: AXES,
                };
                for b in &mut self.live {
                    if !target(b) || b.struck_until > self.clock {
                        continue;
                    }
                    let relative = minus(travel, times(velocity(b), dt));
                    let Some((arm, n)) = Shape::of(b).sweep(&shape, relative) else {
                        continue;
                    };
                    let closing = dot(n, relative) / dt;
                    if closing < 0.25 {
                        continue;
                    }
                    let impulse = times(n, (0.74 * closing / mass(b).sqrt()).min(8.0));
                    kick(b, arm, impulse);
                    b.struck_until = self.clock + 0.085;
                }
            }
        }
        std::mem::swap(&mut m.last, &mut m.next);
    }
    pub(super) fn contacts(&mut self, dt: f64, paused: bool) {
        let shots = std::mem::take(&mut *SHOTS.lock().unwrap_or_else(|p| p.into_inner()));
        if paused {
            self.impacts.last.time = 0.0;
            return;
        }
        for (when, p, d) in shots {
            if when.elapsed().as_secs_f64() < 0.25 {
                self.bullet(p, d);
            }
        }
        self.loose_contacts();
        self.pairs(dt.min(3.0 * STEP));
    }
}
