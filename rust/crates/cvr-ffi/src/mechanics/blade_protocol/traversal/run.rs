//! Body-relative wall detection and capsule clearance for a held run.
//! Only entry uses controller side. Once planted, looking back must never
//! transfer the anchor to the other wall of a corridor.
use super::{dot3, len3, norm3, sub3, tangent_motion, v3_add, v3_mul};

type V = [f32; 3];
pub(super) type Plane = (V, V);
const HEIGHTS: [f32; 3] = [0.90, 1.40, 0.40];
const RADIUS: f32 = 0.40;
const ACQUIRE: f32 = RADIUS + 0.30;
pub(super) const PERIOD: f64 = 0.025;
pub(super) const HOLD: f32 = 0.22;

pub(super) fn chord(grip: f32, trigger: f32, planted: bool, running: bool) -> bool {
    if running {
        grip >= HOLD && trigger >= HOLD
    } else {
        grip >= (if planted { 0.32 } else { 0.55 }) && trigger >= 0.55
    }
}

// When facing square into the wall, give the existing lateral stroke
// detector one sample window. Otherwise the chord chooses a direction
// before the hand starts moving and can launch against the player's pull.
pub(super) const STROKE_WINDOW: f32 = 0.095;

pub(super) fn direction(side: usize, n: V, gaze: V, held: f32) -> Option<V> {
    let along = tangent_motion(gaze, n);
    if len3(along) > 0.10 {
        return Some(norm3(along));
    }
    if held < STROKE_WINDOW {
        return None;
    }
    // With no stroke or lateral gaze, lead with the requested hand.
    let right = if dot3(gaze, n) <= 0. { 1. } else { -1. };
    Some(v3_mul(
        norm3([-n[1], n[0], 0.]),
        if side == 1 { right } else { -right },
    ))
}

pub(super) fn static_cast() -> impl FnMut(V, V) -> Option<Plane> {
    let sq = crate::mechanics::game_system("GetSpatialQueriesSystem");
    move |from, to| {
        let mut hit = super::super::TraceHit::default();
        super::super::raycast_method(
            &sq,
            from,
            to,
            "Static",
            false,
            false,
            &mut hit,
            "SyncRaycastByCollisionGroup",
        )
        .then_some((hit.pos, hit.normal))
    }
}

// Cyberfall's three levels and forward diagonal, restricted to the hand
// requesting the run. A blade strike still works at full arm reach.
pub(super) fn acquire(
    side: usize,
    feet: V,
    hand: V,
    forward: V,
    mut cast: impl FnMut(V, V) -> Option<Plane>,
) -> Option<Plane> {
    let flat = [forward[0], forward[1], 0.];
    if !(0.1..=100.).contains(&len3(flat)) {
        return None;
    }
    let along = norm3(flat);
    let toward = v3_mul([-along[1], along[0], 0.], if side == 0 { 1. } else { -1. });
    let mut best = None;
    let mut gap = ACQUIRE;
    for height in HEIGHTS {
        let from = v3_add(feet, [0., 0., height]);
        for ray in [toward, v3_add(toward, along)] {
            let Some((at, n)) = cast(from, v3_add(from, v3_mul(ray, ACQUIRE))) else {
                continue;
            };
            if n[2].abs() > 0.2 || !super::climb_surface(n) || dot3(n, toward) > -0.5 {
                continue;
            }
            let normal = norm3([n[0], n[1], 0.]);
            let d = dot3(sub3(feet, at), normal);
            if (0.03..=gap).contains(&d) {
                gap = d;
                best = Some((
                    sub3(hand, v3_mul(normal, dot3(sub3(hand, at), normal))),
                    normal,
                ));
            }
        }
    }
    best
}

pub(super) fn surface(
    feet: V,
    point: V,
    normal: V,
    dir: V,
    mut cast: impl FnMut(V, V) -> Option<Plane>,
) -> Option<Plane> {
    for ahead in [0., 1.35] {
        for height in HEIGHTS {
            let from = v3_add(feet, [0., 0., height]);
            let end = sub3(v3_add(from, v3_mul(dir, ahead)), v3_mul(normal, 1.35));
            if let Some((pos, n)) = cast(from, end) {
                if let Some(plane) = super::run_plane(feet, point, normal, dir, pos, n) {
                    return Some(plane);
                }
            }
        }
    }
    None
}

// Test the inner edge of the capsule ahead. Find the first clear path
// around trim and pillars. A full corner has no valid bypass.
pub(super) fn clearance(
    feet: V,
    point: V,
    normal: V,
    dir: V,
    speed: f32,
    mut cast: impl FnMut(V, V) -> Option<Plane>,
) -> Option<f32> {
    let base = sub3(feet, v3_mul(normal, dot3(sub3(feet, point), normal)));
    let look = RADIUS + speed * 0.15;
    for offset in [0.05, 0.15, 0.30, 0.50] {
        let origin = v3_add(base, v3_mul(normal, offset));
        let mut nearest = f32::INFINITY;
        for height in HEIGHTS {
            let from = v3_add(origin, [0., 0., height]);
            if let Some((hit, n)) = cast(from, v3_add(from, v3_mul(dir, look))) {
                if dot3(n, dir) < -0.5 {
                    nearest = nearest.min(dot3(sub3(hit, from), dir));
                }
            }
        }
        if !nearest.is_finite() {
            return Some(offset);
        }
        if offset == 0.50 && nearest > RADIUS + speed * 0.05 {
            return Some(0.05);
        }
    }
    None
}

pub(super) fn lateral(gap: f32, clearance: f32) -> f32 {
    // Match the capsule to the new plane without snapping the player.
    let target = RADIUS + 0.04 + clearance;
    ((target - gap) * 18.).clamp(-3.6, 5.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    const UP: V = [0., 0., 1.];
    const FWD: V = [0., 1., 0.];
    const OUT: V = [1., 0., 0.];

    #[test]
    fn pressure_dip_holds_without_turning_a_light_touch_into_a_run() {
        for pressure in [0.23, 0.32, 0.48, 0.50] {
            assert!(chord(pressure, pressure, true, true));
            assert!(!chord(pressure, 1., false, false));
            assert!(!chord(1., pressure, true, false));
        }
        assert!(chord(0.36, 0.80, true, false));
        assert!(chord(0.8, 0.80, false, false));
        for value in [0., 0.15, f32::NAN] {
            assert!(!chord(value, 1., true, true));
            assert!(!chord(1., value, true, true));
        }
    }

    #[test]
    fn both_sides_can_catch_the_low_diagonal_when_the_blade_misses() {
        for (side, sign) in [(0, 1.), (1, -1.)] {
            let n = v3_mul(OUT, sign);
            let feet = [sign * 0.6, 0., 0.];
            let hand = [sign * 0.22, 0.12, 1.18];
            let wall = |from: V, to: V| {
                (from[2] < 0.5 && to[1] > 0.5 && sign * to[0] < 0.)
                    .then_some(([0., 0.60, from[2]], n))
            };
            let (at, normal) = acquire(side, feet, hand, FWD, wall).unwrap();
            assert_eq!(normal, n);
            assert_eq!(at, [0., hand[1], hand[2]]);
            assert_eq!(
                direction(side, n, v3_mul(FWD, -1.), 0.),
                Some(v3_mul(FWD, -1.))
            );
            assert!(acquire(1 - side, feet, hand, FWD, wall).is_none());
            for bad in [UP, v3_mul(UP, -1.), v3_mul(n, -1.), FWD, [f32::NAN; 3]] {
                assert!(acquire(side, feet, hand, FWD, |_, _| Some(([0.; 3], bad))).is_none());
            }
        }
    }

    #[test]
    fn square_on_waits_for_a_stroke_then_uses_the_leading_hand() {
        for (side, sign) in [(0, -1.), (1, 1.)] {
            for hz in [30, 45, 72, 90, 120, 144, 240] {
                let dt = 1. / hz as f32;
                let mut held = 0.;
                let gaze = [-0.998, 0.04, 0.];
                while held < STROKE_WINDOW {
                    assert!(direction(side, OUT, gaze, held).is_none());
                    held += dt;
                }
                assert_eq!(direction(side, OUT, gaze, held), Some(v3_mul(FWD, sign)));
                assert_eq!(direction(side, OUT, FWD, 0.), Some(FWD));
            }
        }
    }

    #[test]
    fn stay_on_the_original_side_through_seams() {
        let feet = [0.6, 12., 3.];
        let point = [0., 8., 4.1];
        let (pos, normal) = surface(feet, point, OUT, FWD, |from, to| {
            (to[1] > from[1] && from[2] > 4.).then_some(([0., 12.6, from[2]], OUT))
        })
        .unwrap();
        assert_eq!(pos, [0., 12., 4.1]);
        assert_eq!(normal, OUT);
        assert!(surface(feet, point, OUT, FWD, |_, _| Some((
            [1., 0., 0.],
            [-1., 0., 0.]
        )))
        .is_none());
        assert!(surface(feet, point, OUT, FWD, |_, _| None).is_none());
    }

    #[test]
    fn follow_a_measured_outside_bevel_without_crossing_a_right_angle() {
        // Measured adjacent normals at the bevel in the simulator.
        let n = [0.9961947, -0.08715534, 0.];
        let next = [0.6436932, -0.7652835, 0.];
        let dir = [n[1], -n[0], 0.];
        let plant = [0., 0., 1.2];
        let feet = v3_add(v3_mul(n, 0.49), v3_mul(dir, 0.11));
        let (point, normal) = surface(feet, plant, n, dir, |_, _| Some(([0.; 3], next))).unwrap();
        assert!(dot3(next, normal) > 0.999);
        assert!(dot3(point, next).abs() < 0.001);
        assert!(surface(feet, plant, n, dir, |_, _| Some(([0.; 3], dir))).is_none());
        assert!(surface(feet, plant, n, dir, |_, _| Some((v3_mul(next, -1.), next))).is_none());
    }

    #[test]
    fn skirt_trim_but_never_steer_through_a_solid_corner() {
        let feet = [0.49, 0., 0.];
        let speed = super::super::RUN_PACE;
        for (depth, expected) in [
            (0., Some(0.05)),
            (0.12, Some(0.15)),
            (0.25, Some(0.30)),
            (0.41, Some(0.50)),
            (1.5, None),
        ] {
            let result = clearance(feet, [0.; 3], OUT, FWD, speed, |from, to| {
                (from[0] < depth && to[1] > 0.8 && from[2] < 0.5)
                    .then_some(([from[0], 0.8, from[2]], [0., -1., 0.]))
            });
            assert_eq!(result, expected);
        }
        for hz in [24, 30, 45, 60, 72, 90, 120, 144, 240] {
            let mut gap = feet[0];
            for _ in 0..(0.15 * hz as f32) as usize {
                gap += lateral(gap, 0.50) / hz as f32;
            }
            assert!((0.82..0.97).contains(&gap), "{hz}: {gap}");
            for _ in 0..hz / 2 {
                gap += lateral(gap, 0.05) / hz as f32;
            }
            assert!((gap - 0.49).abs() < 0.001);
        }
    }
}
