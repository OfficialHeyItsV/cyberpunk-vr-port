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

// A security camera is a distinct viewpoint. The device system also owns turrets and quest
// devices, which retain their own controls and must never opt in just because a panel is up.
static CAMERA: AtomicU64 = AtomicU64::new(0);
static REMOTE_CAR: AtomicU64 = AtomicU64::new(0);
pub fn camera(id: u64) {
    CAMERA.store(id, Ordering::Release);
}
/// Resolve a close pair only when the new object is almost exactly under the ray.
pub fn prefer_neighbour(current: f32, candidate: f32) -> bool {
    candidate < 0.8 && candidate + 0.65 < current
}
pub fn security_camera() -> u64 {
    CAMERA.load(Ordering::Acquire)
}
pub fn remote_car(id: u64) {
    REMOTE_CAR.store(id, Ordering::Release);
}
pub fn remote_driving() -> bool {
    REMOTE_CAR.load(Ordering::Acquire) != 0
}
pub fn remote_source() -> u64 {
    let camera = CAMERA.load(Ordering::Acquire);
    if camera != 0 {
        camera
    } else {
        REMOTE_CAR.load(Ordering::Acquire)
    }
}

/// Keep a confirmed gesture down through brief gaps in the device's Vision report.
/// Do not synthesize another press, change the game's vision or survive an explicit exit.
#[derive(Default)]
pub struct CameraGesture {
    source: u64,
    confirmed: Option<u64>,
}
impl CameraGesture {
    pub fn observe(&mut self, latch: &mut bool, camera: u64, vision: i32, now: u64) -> i32 {
        if self.source != 0 && self.source != camera {
            *latch = false;
        }
        if !*latch || camera == 0 {
            *self = Self::default();
            return vision;
        }
        self.source = camera;
        if vision == 1 {
            self.confirmed = Some(now);
        }
        if self.confirmed.is_some_and(|t| now >= t && now - t <= 250) {
            1
        } else {
            vision
        }
    }
}

#[derive(Default)]
pub struct SeatControls {
    active: bool,
    source: u64,
    entered_down: bool,
    pedal: bool,
    exit: bool,
    stick: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SeatInput {
    pub trigger: f32,
    pub block_fire: bool,
    pub block_exit: bool,
    pub block_stick: bool,
}
impl SeatControls {
    /// Entering a scan on the gas pedal isn't a lock. Closing it while locked isn't a new
    /// accelerator, shot or exit command. Release each input independently to hand it back.
    pub fn poll(&mut self, source: u64, seated: bool, active: bool, rt: f32, x: bool, axis: f32) -> SeatInput {
        let rt = if rt.is_finite() { rt.clamp(0.0, 1.0) } else { 0.0 };
        let down = rt > 0.10;
        let scanning = active && (seated || source != 0);
        if !scanning || !down {
            self.entered_down = false;
        } else if !self.active || self.source != source {
            self.entered_down = true;
        }
        self.pedal = down && (scanning || self.pedal);
        self.exit = x && (scanning || self.exit);
        self.stick = axis > 0.28 && ((scanning && seated) || self.stick);
        self.active = scanning;
        self.source = source;
        SeatInput {
            trigger: if self.entered_down { 0.0 } else { rt },
            block_fire: scanning || self.pedal,
            block_exit: scanning || self.exit,
            block_stick: self.stick && !scanning,
        }
    }
}

// The targeting state can still describe V's body when the view is on a remote vehicle.
// Carry only the pre-lock eye offset between threads and apply it to the live lens.
static EYES: std::sync::Mutex<(u64, super::GazeTangents)> =
    std::sync::Mutex::new((0, super::GazeTangents { x: 0., y: 0. }));
pub fn publish_eyes(eyes: Option<super::GazeTangents>, now: u64) {
    let sample = eyes.filter(|g| g.x.is_finite() && g.y.is_finite());
    *EYES.lock().unwrap_or_else(|p| p.into_inner()) =
        (if sample.is_some() { now } else { 0 }, sample.unwrap_or_default());
}
pub fn eye_ray(frame: &CameraFrame, now: u64) -> Option<[f32; 3]> {
    let (at, eyes) = *EYES.lock().unwrap_or_else(|p| p.into_inner());
    if at == 0 || !fresh(at, now) {
        return None;
    }
    // degrees_between consumes unit vectors. A tangent ray grows with eccentricity.
    let ray = frame.ray(eyes);
    let length = dot(ray, ray).sqrt();
    (length > 0.0 && length.is_finite()).then(|| ray.map(|v| v / length))
}
pub fn remote_ray(frame: &CameraFrame, now: u64) -> [f32; 3] {
    eye_ray(frame, now).unwrap_or(frame.forward)
}

static CONTROLS: AtomicU64 = AtomicU64::new(0);

/// One coherent sample from the active scanner, excluding modal UI and unrelated takeovers.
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
    /// Angular error from the unpinned ray in the active view, including elevation.
    pub fn scan_error(&self, ray: [f32; 3], point: [f32; 3]) -> Option<f32> {
        let d = std::array::from_fn(|i| point[i] - self.origin[i]);
        let length = dot(d, d).sqrt();
        if !length.is_finite() || length < 0.1 {
            return None;
        }
        Some(super::degrees_between(ray, d.map(|v| v / length)))
    }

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

    /// On return to head aiming a rear chest can project nearer to the reticle
    /// even though the ray crosses a closer body first. Keep the normal five-degree
    /// cone, then prefer the first direct hit. Explicit cycling can still reach both.
    pub fn head_return_order(&self, targets: &[Target]) -> Vec<usize> {
        let mut order = self.scan_order(targets, None, self.forward, 0);
        let depth = |&index: &usize| {
            let d = std::array::from_fn(|i| targets[index].point[i] - self.origin[i]);
            let along = dot(self.forward, d);
            let offset = std::array::from_fn(|i| d[i] - along * self.forward[i]);
            if dot(offset, offset) <= 0.22 * 0.22 { along } else { f32::INFINITY }
        };
        // Stable sort keeps angular order for all remaining candidates.
        order.sort_by(|a, b| depth(a).total_cmp(&depth(b)));
        order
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
    fn head_return_keeps_the_front_target_and_allows_cycling_behind() {
        let front = Target { id: 2, point: [0., 3.5, -0.18] };
        let back = Target { id: 3, point: [0., 5., -0.02] };
        let group = [back, front, t(4, 2., 4.)];
        assert_eq!(FRAME.head_return_order(&group), vec![1, 0]);
        assert_eq!(FRAME.scan_order(&group, Some(2), FRAME.forward, 1)[0], 0);
        // A miss to one side is still a miss, even if the entity is closer.
        assert_eq!(FRAME.head_return_order(&[t(1, 0.3, 4.), back]), vec![1, 0]);
        assert!(FRAME.head_return_order(&[t(1, 1., 3.), t(2, 0., -3.)]).is_empty());
    }
    #[test]
    fn tight_pair_prefers_a_centered_neighbour_but_resists_jitter() {
        assert!(prefer_neighbour(1.7, 0.05));
        assert!(!prefer_neighbour(1.2, 0.65));
        assert!(!prefer_neighbour(3.0, 1.0));
        assert!(!prefer_neighbour(1.7, f32::NAN));
    }
    #[test]
    fn device_gesture_survives_only_a_brief_gap_on_the_same_camera() {
        let mut g = CameraGesture::default();
        let mut requested = true;
        assert_eq!(g.observe(&mut requested, 9, 0, 1), 0);
        assert_eq!(g.observe(&mut requested, 9, 1, 100), 1);
        assert_eq!(g.observe(&mut requested, 9, -1, 200), 1);
        assert_eq!(g.observe(&mut requested, 9, 0, 350), 1);
        assert_eq!(g.observe(&mut requested, 9, 0, 351), 0);
        g.observe(&mut requested, 9, 1, 400);
        g.observe(&mut requested, 10, 1, 405);
        assert!(!requested);
        requested = true;
        g.observe(&mut requested, 10, 1, 410);
        requested = false;
        assert_eq!(g.observe(&mut requested, 10, 0, 411), 0);
        requested = true;
        assert_eq!(g.observe(&mut requested, 10, 0, 412), 0);
        g.observe(&mut requested, 0, 0, 413);
        assert!(!requested);
    }
    #[test]
    fn remote_chase_view_uses_the_lens_not_the_body() {
        let lens = CameraFrame {
            origin: [-6., 0., 2.2], forward: [1., 0., 0.], right: [0., -1., 0.], up: [0., 0., 1.],
        };
        let crowd = [Target { id: 2, point: [5., 0., 1.5] }, Target { id: 3, point: [5., -2., 1.5] }];
        publish_eyes(Some(super::super::GazeTangents { x: 0.5, y: 0.0 }), 9_490);
        let side = eye_ray(&lens, 9_491).unwrap();
        assert!((dot(side, side) - 1.).abs() < 0.0001);
        assert!(super::super::degrees_between(side, lens.forward) > 26.);
        publish_eyes(None, 9_500);
        assert_eq!(eye_ray(&lens, 9_501), None);
        assert_eq!(lens.scan_order(&crowd, None, remote_ray(&lens, 9_501), 0), vec![0]);
        publish_eyes(Some(super::super::GazeTangents { x: 0.18, y: -0.06 }), 9_502);
        assert_eq!(lens.scan_order(&crowd, None, remote_ray(&lens, 9_503), 0), vec![1]);
        assert_eq!(remote_ray(&lens, 11_000), lens.forward);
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
    fn driving_and_scanning_require_distinct_presses() {
        for source in [0, 42] {
            let mut state = SeatControls::default();
            for _ in 0..30 {
                assert!(!state.poll(source, true, false, 0.82, false, 0.).block_fire);
            }
            let entered = state.poll(source, true, true, 0.82, false, 0.);
            assert_eq!(entered.trigger, 0.);
            assert!(entered.block_fire);
            state.poll(source, true, true, 0., false, 0.);
            assert_eq!(state.poll(source, true, true, 0.93, true, 1.).trigger, 0.93);
            for _ in 0..150 {
                let tail = state.poll(source, true, false, 0.93, true, 1.);
                assert!(tail.block_fire && tail.block_stick && tail.block_exit);
            }
            let partial = state.poll(source, true, false, 0., true, 1.);
            assert!(partial.block_exit && !partial.block_fire && partial.block_stick);
            state.poll(source, true, false, 0., false, 0.);
            let fresh = state.poll(source, true, false, 1., true, 1.);
            assert!(!fresh.block_fire && !fresh.block_exit && !fresh.block_stick);
        }
    }
    #[test]
    fn moving_between_cameras_does_not_carry_a_lock() {
        let mut s = SeatControls::default();
        s.poll(4, false, true, 0., false, 0.);
        assert_eq!(s.poll(4, false, true, 1., false, 0.).trigger, 1.);
        assert_eq!(s.poll(5, false, true, 1., false, 0.).trigger, 0.);
        s.poll(5, false, true, 0., false, 0.);
        assert_eq!(s.poll(5, false, true, 1., false, 0.).trigger, 1.);
        let on_foot = SeatControls::default().poll(0, false, true, 1., false, 1.);
        assert_eq!(on_foot.trigger, 1.);
        assert!(!on_foot.block_stick && !on_foot.block_exit);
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
