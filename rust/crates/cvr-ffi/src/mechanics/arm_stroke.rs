//! Stroke boundaries for physical fists, arm blades and wire. Contact with a
//! second shape on the same NPC is not a new stroke. Only the controller
//! can start one. Solved geometry remains responsible for the actual hit.
type Vec3 = [f64; 3];

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn length(v: Vec3) -> f64 {
    dot(v, v).sqrt()
}

// A rotation vector makes the sign of a wrist-led reversal independent of
// the quaternion hemisphere the tracking runtime happened to publish.
pub(super) fn motion(delta: Vec3, a: [f32; 4], b: [f32; 4], lever: f64) -> [f64; 6] {
    let [x, y, z, w] = a.map(f64::from);
    let [i, j, k, r] = b.map(f64::from);
    let sign = if x * i + y * j + z * k + w * r < 0.0 { -1.0 } else { 1.0 };
    let scale = 2.0 * lever * sign;
    [
        delta[0],
        delta[1],
        delta[2],
        (w * i - x * r + y * k - z * j) * scale,
        (w * j - y * r + z * i - x * k) * scale,
        (w * k - z * r + x * j - y * i) * scale,
    ]
}

fn mag(v: [f64; 6]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

#[derive(Default)]
pub(super) struct Stroke {
    direction: Option<[f64; 6]>,
    travel: [f64; 6],
    last_motion: Option<f64>,
    began: Option<f64>,
    live_until: f64,
    withdrawing: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Step {
    pub begin: bool,
    pub active: bool,
}

impl Stroke {
    // dt and now use real tracking seconds, including during time dilation.
    pub fn step(&mut self, now: f64, dt: f64, delta: [f64; 6], speed: f64, threshold: f64, wire: bool, withdrawal: bool) -> Step {
        let n = mag(delta);
        let moving = dt > 0.0 && n > 0.0001 && n >= dt;
        let quiet = self.last_motion.is_none_or(|t| now - t >= 0.085);
        let mut begin = false;
        if quiet {
            self.direction = None;
            self.travel = [0.0; 6];
        }
        if moving {
            self.last_motion = Some(now);
            // Close the stroke on the first receding sample, even if the
            // solved fist is still travelling out. Near the shoulder the
            // last leg of a withdrawal may look like a sideways movement.
            // Remember the direction so that cannot start a second punch.
            if withdrawal {
                self.direction = Some(delta);
                self.travel = [0.0; 6];
                self.withdrawing = true;
                return Step::default();
            }
            let cosine = |d: [f64; 6]| d.iter().zip(delta).map(|(a, b)| *a * b).sum::<f64>() / (mag(d).max(1e-8) * n);
            let reversal = self.direction.is_some_and(|d| cosine(d) < -0.30);
            if self.direction.is_none() || reversal {
                if cosine(self.travel) < -0.1 {
                    self.travel = [0.0; 6];
                }
                for (x, y) in self.travel.iter_mut().zip(delta) {
                    *x += y;
                }
                // A tiny tracking correction cannot rearm a hand. A full
                // low-frame-rate crossing can qualify in a single sample.
                if mag(self.travel) >= if wire { 0.055 } else { 0.028 }
                    && n / dt >= threshold * 0.8
                    && speed >= threshold
                    && self.began.is_none_or(|t| now - t >= 0.055)
                {
                    self.began = Some(now);
                    self.direction = Some(self.travel);
                    self.travel = [0.0; 6];
                    self.withdrawing = false;
                    begin = true;
                }
            } else {
                self.travel = [0.0; 6];
            }
            if self.direction.is_some() && !self.withdrawing && speed >= threshold {
                self.live_until = now + if wire { 0.45 } else { 0.045 };
            }
        }
        Step {
            begin,
            active: self.began.is_some() && !self.withdrawing && now <= self.live_until,
        }
    }
}

// Inward withdrawal from a punch or thrust is recovery. Use the local
// grip relative to the head so turning, strafing and either hand work equally.
// Sideways hooks and vertical cuts are still valid in both directions.
pub(super) fn withdrawing(old: Vec3, new: Vec3) -> bool {
    let direction = [old[0] + new[0], old[1] + new[1], 0.0];
    let delta = [new[0] - old[0], new[1] - old[1], new[2] - old[2]];
    length(delta) > 0.004 && dot(direction, delta) < -0.78 * length(direction) * length(delta)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_presentations_and_a_real_return() {
        for hz in [30, 45, 60, 72, 80, 90, 120, 144, 165] {
            let dt = 1.0 / hz as f64;
            for wire in [true, false] {
                let mut s = Stroke::default();
                let mut starts = 0;
                for frame in 0..hz * 2 {
                    let t = frame as f64 * dt;
                    let dir = if (t * 5.0) as usize % 2 == 0 { 1.0 } else { -1.0 };
                    let step = s.step(t, dt, [dir * 5.0 * dt, 0., 0., 0., 0., 0.], 5., 3., wire, false);
                    starts += usize::from(step.begin);
                    assert!(!s.step(t, 0., [0.; 6], 5., 3., wire, false).begin);
                }
                assert_eq!(starts, 10, "{hz} Hz, wire {wire}");
            }
        }
    }
    #[test]
    fn withdrawal_and_settle() {
        let mut s = Stroke::default();
        let out = [0., 0., -0.1, 0., 0., 0.];
        assert!(s.step(1., 0.02, out, 5., 2., false, false).begin);
        assert!(!s.step(1.31, 0.02, out.map(|x| -x), 5., 2., false, true).active);
        assert!(s.step(1.5, 0.02, out, 5., 2., false, false).begin);
        assert!(!s.step(1.7, 0.02, [0.; 6], 0., 2., false, false).active);
        assert!(withdrawing([0., 0.6, 1.2], [0., 0.5, 1.2]));
        assert!(!withdrawing([0., 0.6, 1.2], [0.2, 0.6, 1.2]));
        assert!(!withdrawing([0., 0.6, 1.2], [0., 0.6, 1.0]));
    }
    #[test]
    fn short_recovery_cannot_mute_followup() {
        let mut s = Stroke::default();
        let out = [0., 0., -0.1, 0., 0., 0.];
        assert!(s.step(1., 0.02, out, 5., 2., false, false).begin);
        let recovery = s.step(1.04, 0.02, out.map(|x| -x), 5., 2., false, true);
        assert!(!recovery.begin && !recovery.active);
        assert!(s.step(1.08, 0.02, out, 5., 2., false, false).begin);
        for side in [1., -1.] {
            assert!(withdrawing([side * 0.055, -0.75, 0.], [side * 0.11, -0.57, 0.]));
            assert!(!withdrawing([side * 0.47, -0.56, 0.], [side * 0.36, -0.56, 0.]));
        }
    }
    #[test]
    fn recovery_leaves_radial_cone_and_repeats() {
        let mut s = Stroke::default();
        let out = [0.04, 0., -0.12, 0., 0., 0.];
        let back = out.map(|x| -x);
        assert!(s.step(1., 0.02, out, 5., 2., false, false).begin);
        assert!(!s.step(1.12, 0.02, back, 0.5, 2., false, true).active);
        assert!(!s.step(1.14, 0.02, back, 5., 2., false, false).active);
        assert!(s.step(1.16, 0.02, out, 5., 2., false, false).begin);
    }

    #[test]
    fn wrist_roll_and_sign_changes() {
        let a = [0., 0., 0., 1.];
        let b = [0., 0.1, 0., 0.9949874];
        assert_eq!(motion([0.; 3], a, b, 0.5), motion([0.; 3], a, b.map(|v| -v), 0.5));
        let mut s = Stroke::default();
        assert!(s.step(0.1, 0.02, motion([0.; 3], a, b, 0.5), 5., 3., false, false).begin);
        assert!(s.step(0.2, 0.02, motion([0.; 3], b, a, 0.5), 5., 3., false, false).begin);
    }
}
