//! Player sledgehammers (both the normal and Sasquatch variants). Metres in the
//! weapon entity's frame. Z runs up the shaft, the two striking faces oppose on Y.
//! Measured on the player mesh vertices. Its file bounds include unused space.
pub(super) const CENTER: f32 = 0.621;
const GRIP: f32 = -0.105;
pub(super) const BOXES: [[f32; 6]; 5] = [
    [-0.016, 0.016, -0.021, 0.021, -0.219, 0.092],
    [-0.016, 0.016, -0.021, 0.021, 0.092, 0.300],
    [-0.016, 0.016, -0.021, 0.021, 0.300, 0.502],
    [-0.016, 0.016, -0.043, 0.063, 0.502, 0.551],
    [-0.078, 0.078, -0.125, 0.137, 0.551, 0.692],
];

// Nine overlapping rounded rails. The narrow neck and handle meet scenery,
// but only the steel head awards damage. No virtual bridge back to the wrist.
pub(super) const SKIN: f32 = 0.034;
type Point = [f64; 3];
type V = [f32; 4];
pub(super) const POINTS: usize = 2 * GRID.len();
type Head = [Point; POINTS];
const GRID: [(f32, f32); 9] = [
    (0., 0.),
    (0., 0.037),
    (0., -0.036),
    (0.044, 0.),
    (-0.044, 0.),
    (0.044, 0.037),
    (-0.044, 0.037),
    (0.044, -0.036),
    (-0.044, -0.036),
];

fn turn([x, y, z, w]: V, [a, b, c]: [f32; 3]) -> [f32; 3] {
    let (i, j, k) = (2. * (y * c - z * b), 2. * (z * a - x * c), 2. * (x * b - y * a));
    [a + w * i + y * k - z * j, b + w * j + z * i - x * k, c + w * k + x * j - y * i]
}

fn head(pivot: [f32; 3], q: V) -> Head {
    std::array::from_fn(|i| {
        let (x, z) = GRID[i / 2];
        let y = if i % 2 == 0 { -0.125 + SKIN } else { 0.137 - SKIN };
        let point = turn(q, [x, y, CENTER - GRIP + z]);
        std::array::from_fn(|k| f64::from(pivot[k] + point[k]))
    })
}

fn pivot(origin: V, q: V) -> [f32; 3] {
    let delta = turn(q, [0., 0., GRIP]);
    std::array::from_fn(|i| origin[i] + delta[i])
}

// Split fast rotations around the hand. A single chord can both miss the
// outside of the arc and strike well inside it. A quaternion sign flip is
// the same pose. Keep all substeps in the same physical swing.
pub(super) fn sweep(start: V, a: V, end: V, mut b: V, mut test: impl FnMut(&Head, &Head) -> i32) -> i32 {
    let dot = |p: V, q: V| (0..4).map(|i| p[i] * q[i]).sum::<f32>();
    if !(0.998..=1.002).contains(&dot(a, a)) || !(0.998..=1.002).contains(&dot(b, b)) {
        return 0;
    }
    let d = dot(a, b);
    if d < 0. {
        b = b.map(|v| -v);
    }
    let steps = ((2. * d.abs().min(1.).acos() / 0.18).ceil() as usize).clamp(1, 18);
    let p = pivot(start, a);
    let r = pivot(end, b);
    let mut old = head(p, a);
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let q = std::array::from_fn(|k| a[k] + t * (b[k] - a[k]));
        let n = dot(q, q).sqrt();
        let new = head(std::array::from_fn(|k| p[k] + t * (r[k] - p[k])), q.map(|v| v / n));
        let hits = test(&old, &new);
        if hits > 0 {
            return hits;
        }
        old = new;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    const I: V = [0., 0., 0., 1.];
    #[test]
    fn rails_cover_both_faces_and_stay_inside_head() {
        let h = head([0., 0., GRIP], I);
        for k in 0..3 {
            let low = h.iter().map(|v| v[k]).fold(f64::INFINITY, f64::min) - SKIN as f64;
            let high = h.iter().map(|v| v[k]).fold(f64::NEG_INFINITY, f64::max) + SKIN as f64;
            assert!((low - BOXES[4][2 * k] as f64).abs() < 1e-5 && (high - BOXES[4][2 * k + 1] as f64).abs() < 1e-5);
        }
        for x in -44..=44 {
            for z in -36..=37 {
                assert!(GRID.iter().any(|(a, b)| (x as f32 / 1000. - a).hypot(z as f32 / 1000. - b) <= SKIN));
            }
        }
    }
    #[test]
    fn rotating_about_hand_stays_on_arc() {
        let s = std::f32::consts::FRAC_1_SQRT_2;
        let mut n = 0;
        sweep([0., 0., -GRIP, 1.], I, [-GRIP, 0., 0., 1.], [0., s, 0., s], |a, b| {
            n += 1;
            for p in [a, b] {
                assert!((p[0][0].hypot(p[0][2]) - f64::from(CENTER - GRIP)).abs() < 1e-5);
            }
            0
        });
        assert!(n >= 9);
    }
    #[test]
    fn no_false_turn_on_sign_flip_or_invalid_pose() {
        let mut n = 0;
        sweep([0.; 4], I, [0.; 4], I.map(|v| -v), |a, b| {
            n += 1;
            assert_eq!(a, b);
            0
        });
        assert_eq!(n, 1);
        assert_eq!(sweep([0.; 4], I, [0.; 4], [f32::NAN; 4], |_, _| panic!()), 0);
    }
}
