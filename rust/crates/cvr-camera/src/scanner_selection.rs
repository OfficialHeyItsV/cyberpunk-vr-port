//! Physical scanner input and screen-space target choice. Never rotate the player's view to change targets.
use super::{dot, fresh, CameraFrame, PICK_MAX_SIDE_DEG, PICK_MAX_VERTICAL_DEG};
use std::sync::atomic::{AtomicU64, Ordering};

// Post vertical navigation to the game thread. Do not send arrow keys to the desktop.
static PAGE: AtomicU64 = AtomicU64::new(0);
pub fn queue_page(up: bool, now: u64) {
    PAGE.store((now << 1) | u64::from(up), Ordering::Release);
}
pub fn take_page(now: u64) -> Option<bool> {
    let word = PAGE.swap(0, Ordering::AcqRel);
    fresh(word >> 1, now).then_some(word & 1 != 0)
}

static CONTROLS: AtomicU64 = AtomicU64::new(0);

/// One coherent sample. The on-foot input owner excludes vehicles, takeovers, braindances and modal UI.
pub fn publish_controls(active: bool, trigger: f32, now: u64) {
    let word = if active && trigger.is_finite() {
        (now << 16) | (trigger.clamp(0.0, 1.0) * 65535.0).round() as u64
    } else {
        0
    };
    CONTROLS.store(word, Ordering::Release);
}
pub fn trigger(now: u64) -> Option<f32> {
    let word = CONTROLS.load(Ordering::Acquire);
    fresh(word >> 16, now).then_some((word as u16) as f32 / 65535.0)
}

#[derive(Default)]
pub struct Flick {
    armed: bool,
    held: bool,
    taking: bool,
}
impl Flick {
    /// (consume movement, new step). A stick already held for walking or scrolling cannot generate a switch.
    pub fn poll(&mut self, enabled: bool, trigger: f32, x: f32, y: f32) -> (bool, i32) {
        if !enabled || ![trigger, x, y].iter().all(|v| v.is_finite()) {
            *self = Self::default();
            return (false, 0);
        }
        self.held = trigger > if self.held { 0.30 } else { 0.50 };
        if x.hypot(y) < 0.31 {
            self.taking = false;
            self.armed = self.held;
        }
        if !self.held || y.abs() > 0.68 {
            self.armed = false;
        }
        if self.armed && x.abs() > 0.31 && x.abs() > y.abs() * 1.35 {
            self.taking = true;
            if x.abs() >= 0.78 {
                self.armed = false;
                return (true, if x > 0.0 { 1 } else { -1 });
            }
        }
        (self.taking, 0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub id: u64,
    pub point: [f32; 3],
}

#[derive(Clone, Copy)]
struct Projected {
    index: usize,
    id: u64,
    x: f32,
    y: f32,
    distance: f32,
}
impl CameraFrame {
    fn project_scan(&self, index: usize, target: Target) -> Option<Projected> {
        let p = target.point;
        let ray = [p[0] - self.origin[0], p[1] - self.origin[1], p[2] - self.origin[2]];
        let f = dot(self.forward, ray);
        let x = dot(self.right, ray).atan2(f).to_degrees();
        let y = dot(self.up, ray).atan2(f).to_degrees();
        let distance = dot(ray, ray).sqrt();
        (target.id != 0
            && distance.is_finite()
            && distance > 0.10
            && f > 0.0
            && x.abs() < PICK_MAX_SIDE_DEG
            && y.abs() < PICK_MAX_VERTICAL_DEG)
            .then_some(Projected {
                index,
                id: target.id,
                x,
                y,
                distance,
            })
    }

    /// One total order for both directions. Group near-coincident columns before sorting by distance.
    /// Anchoring to the first column prevents chains of small offsets from merging an entire crowd.
    pub fn scan_order(&self, targets: &[Target], current: Option<u64>, base: [f32; 3], step: i32) -> Vec<usize> {
        let mut visible: Vec<_> = targets.iter().enumerate().filter_map(|(i, t)| self.project_scan(i, *t)).collect();
        let gaze = Target {
            id: 1,
            point: std::array::from_fn(|i| self.origin[i] + base[i] * 10.0),
        };
        let Some(centre) = self.project_scan(0, gaze) else { return vec![] };
        if step == 0 {
            visible.retain(|t| (t.x - centre.x).hypot(t.y - centre.y) < 5.0);
        }
        if step == 0 || (current.is_some() && !visible.iter().any(|t| Some(t.id) == current)) {
            // A deliberate step away from an off-screen lock starts again near the player's gaze.
            visible.sort_by(|a, b| {
                let score = |t: &Projected| (t.x - centre.x).hypot(t.y - centre.y);
                score(a)
                    .total_cmp(&score(b))
                    .then(a.distance.total_cmp(&b.distance))
                    .then(a.id.cmp(&b.id))
            });
        } else {
            visible.sort_by(|a, b| a.x.total_cmp(&b.x));
            let mut i = 0;
            while i < visible.len() {
                let x = visible[i].x;
                let mut j = i + 1;
                while j < visible.len() && visible[j].x - x <= 1.6 {
                    j += 1;
                }
                visible[i..j].sort_by(|a, b| a.distance.total_cmp(&b.distance).then(a.y.total_cmp(&b.y)).then(a.id.cmp(&b.id)));
                i = j;
            }
            if step < 0 {
                visible.reverse();
            }
            if let Some(i) = visible.iter().position(|t| Some(t.id) == current) {
                visible.drain(..=i);
            } else {
                visible.retain(|t| (t.x - centre.x) * step.signum() as f32 >= 0.0);
            }
        }
        visible.into_iter().filter(|t| Some(t.id) != current).map(|t| t.index).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FRAME: CameraFrame = CameraFrame {
        origin: [0.; 3],
        forward: [0., 1., 0.],
        right: [1., 0., 0.],
        up: [0., 0., 1.],
    };
    fn t(id: u64, x: f32, y: f32) -> Target {
        Target { id, point: [x, y, 0.] }
    }
    #[test]
    fn the_same_overlapping_group_cycles_both_ways() {
        let mut a = [
            t(4, 2., 5.),
            t(1, -2., 5.),
            t(3, 0., 6.),
            t(2, 0., 3.),
            t(5, 0., -2.),
            t(6, f32::NAN, 1.),
        ];
        for _ in 0..a.len() {
            for dx in [-0.05, 0., 0.05] {
                a.iter_mut().find(|t| t.id == 3).unwrap().point[0] = dx;
                for (id, step, want) in [
                    (1, 1, 2),
                    (2, 1, 3),
                    (3, 1, 4),
                    (4, -1, 3),
                    (3, -1, 2),
                    (2, -1, 1),
                    (1, -1, 0),
                    (4, 1, 0),
                    (5, 1, 2),
                ] {
                    let result = FRAME.scan_order(&a, Some(id), FRAME.forward, step);
                    assert_eq!(result.first().map(|&i| a[i].id).unwrap_or(0), want);
                }
            }
            a.rotate_left(1);
        }
    }
    #[test]
    fn vertical_stack_follows_head_roll_and_near_miss_is_bounded() {
        let a = [t(1, -1., 5.), t(2, 0., 5.), t(3, 1., 5.)];
        assert_eq!(FRAME.scan_order(&a, None, FRAME.forward, 0), vec![1]);
        let roll = CameraFrame {
            right: [-1., 0., 0.],
            up: [0., 0., -1.],
            ..FRAME
        };
        assert_eq!(roll.scan_order(&a, Some(2), FRAME.forward, 1), vec![0]);
        let high = Target {
            id: 3,
            point: [0., 5., 1.],
        };
        assert_eq!(FRAME.scan_order(&[a[1], high], Some(2), FRAME.forward, 1), vec![1]);
    }
    #[test]
    fn menu_steps_expire_and_are_consumed_once() {
        queue_page(false, 10_000);
        assert_eq!(take_page(10_012), Some(false));
        assert_eq!(take_page(10_012), None);
        queue_page(true, 10_020);
        assert_eq!(take_page(10_420), None);
        publish_controls(true, 1.0, 12_000);
        assert_eq!(trigger(12_010), Some(1.0));
        publish_controls(false, 1.0, 12_020);
        assert_eq!(trigger(12_021), None);
    }
    #[test]
    fn one_press_per_neutral_excursion() {
        let mut f = Flick::default();
        assert_eq!(f.poll(true, 1., 1., 0.), (false, 0));
        for d in [-1, 1] {
            assert_eq!(f.poll(true, 1., 0., 0.), (false, 0));
            assert_eq!(f.poll(true, 1., 0.5 * d as f32, 0.), (true, 0));
            assert_eq!(f.poll(true, 1., d as f32, 0.), (true, d));
            for _ in 0..200 {
                assert_eq!(f.poll(true, 1., d as f32, 0.), (true, 0));
            }
            assert_eq!(f.poll(true, 0., d as f32, 0.), (true, 0));
        }
        assert_eq!(f.poll(true, 1., 0., 0.), (false, 0));
        assert_eq!(f.poll(true, 1., 0.1, 1.), (false, 0));
        assert_eq!(f.poll(true, 1., 1., 0.), (false, 0));
        assert_eq!(f.poll(false, 1., 1., 0.), (false, 0));
    }
}
