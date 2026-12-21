//! Draw-time controller movement since the last physical hand simulation step.

/// Each hand owns a separate clock for hold, load and surface blending.
pub(crate) fn blend_delta(at: &mut f64, now: f64) -> f64 {
    let elapsed = (now - *at).clamp(0.0, 0.1);
    // Multiple animation passes may fall inside 4 ms. Consume each
    // positive interval once, even when two passes share a frame.
    if now > *at {
        *at = now;
    }
    elapsed
}

/// Player transport is applied separately. At a wall, blend the normal
/// component while allowing the hand to keep moving along the surface.
pub(crate) fn after_step(
    track: [f32; 3],
    sent_track: [f32; 3],
    pm: [f32; 3],
    blocked: [f32; 3],
    touching: bool,
    pressed: bool,
    move_w: f32,
) -> [f32; 3] {
    let mut mv = [0.0f32; 3];
    if move_w > 0.001 {
        // tracking's move since the step, from where tracking was then
        for k in 0..3 {
            mv[k] = (track[k] - sent_track[k] - pm[k]) * move_w;
        }
        if touching {
            let b = blocked;
            let bn = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt();
            if bn > 0.001 {
                let into = (mv[0] * b[0] + mv[1] * b[1] + mv[2] * b[2]) / bn;
                if into > 0.0 {
                    for k in 0..3 {
                        mv[k] -= b[k] / bn * into;
                    }
                }
            }
        }
    }
    // PRESSED, TRACKING'S MOVE ALONG THE SURFACE STILL PASSES; only the part into it and out of it is held
    if pressed || move_w < 0.999 {
        let r = blocked.map(|v| -v);
        let rn = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
        if rn > 0.003 {
            let full = [
                track[0] - sent_track[0] - pm[0],
                track[1] - sent_track[1] - pm[1],
                track[2] - sent_track[2] - pm[2],
            ];
            let projection: f32 = (0..3).map(|k| full[k] * r[k] / rn).sum();
            let w = 1.0 - move_w;
            for k in 0..3 {
                mv[k] += (full[k] - r[k] / rn * projection) * w;
            }
        }
    }
    mv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_draws_count_each_millisecond_once() {
        // In one 10 ms interval the game can solve and draw the same
        // hand more than once. The blend must still advance by 10 ms.
        for times in [&[1.010][..], &[1.001, 1.002, 1.002, 1.003, 1.007, 1.010]] {
            let mut at = 1.0;
            let mut weight = 1.0;
            for &now in times {
                weight *= (-blend_delta(&mut at, now) / 0.04).exp();
            }
            assert!((weight - (-0.25_f64).exp()).abs() < 1e-9, "{weight}");
        }
    }

    #[test]
    fn interrupt_does_not_replay_the_gap() {
        let mut at = 10.0;
        assert_eq!(blend_delta(&mut at, 9.99), 0.);
        assert_eq!(blend_delta(&mut at, 10.0), 0.);
        assert_eq!(blend_delta(&mut at, 50.), 0.1);
        assert_eq!(blend_delta(&mut at, 50.), 0.);
    }

    #[test]
    fn contact_retains_slide_and_blocks_motion_into_either_wall() {
        for side in [-1.0, 1.0] {
            let normal = [0.04 * side, 0., 0.];
            let movement = [0.02 * side, 0.03, -0.01];
            for weight in [0.0, 0.25, 0.50, 0.75, 1.0] {
                let delta = after_step(movement, [0.; 3], [0.; 3], normal, true, true, weight);
                for (actual, expected) in delta.into_iter().zip([0., 0.03, -0.01]) {
                    assert!((actual - expected).abs() < 1e-6);
                }
            }
            let away = [-0.02 * side, 0.03, -0.01];
            assert_eq!(
                after_step(away, [0.; 3], [0.; 3], normal, true, false, 1.),
                away
            );
            assert_eq!(
                after_step(movement, [0.; 3], [0.; 3], normal, false, false, 1.),
                movement
            );
            assert_eq!(
                after_step(movement, [0.; 3], movement, normal, false, false, 1.),
                [0.; 3]
            );
        }
    }
}
