//! Image-space gaze smoothing shared by tracking and rendering. No XR session is needed.

/// A place in an eye's image: u from the left edge (0) to the right (1), v from the top (0) to the bottom (1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub u: f32,
    pub v: f32,
    pub valid: bool,
}
pub const NO_POINT: Point = Point {
    u: 0.5,
    v: 0.5,
    valid: false,
};

/// The follower's timing: a short ease toward the newest gaze (only the tracker's noise; the eye's own saccades are
/// faster than any frame), a hold through brief losses (blinks), then a return to the fixed placement.
#[derive(Clone, Copy, Debug)]
pub struct FollowConfig {
    pub smoothing_ms: f32,
    pub hold_ms: u64,
    pub return_ms: u64,
}
pub const FOLLOW: FollowConfig = FollowConfig {
    smoothing_ms: 12.0,
    hold_ms: 400,
    return_ms: 150,
};
/// Per-eye follower (Follower).
#[derive(Clone, Copy, Debug)]
pub struct Follower {
    u: f32,
    v: f32,
    have: bool,
    last_valid_ms: u64,
}
impl Follower {
    pub const NEW: Follower = Follower {
        u: 0.5,
        v: 0.5,
        have: false,
        last_valid_ms: 0,
    };
    /// Where the centre goes now, and whether gaze (live or held) drives it. `fixed_*`: where the fixed placement puts
    /// it; `dt_ms`: since the last call.
    pub fn update(
        &mut self,
        sample: Point,
        fixed_u: f32,
        fixed_v: f32,
        now_ms: u64,
        dt_ms: f32,
        c: &FollowConfig,
    ) -> (Point, bool) {
        if sample.valid {
            if !self.have {
                (self.u, self.v, self.have) = (sample.u, sample.v, true);
            } else {
                let a = if c.smoothing_ms > 0.0 {
                    1.0 - (-dt_ms.max(0.0) / c.smoothing_ms).exp()
                } else {
                    1.0
                };
                self.u += (sample.u - self.u) * a;
                self.v += (sample.v - self.v) * a;
            }
            self.last_valid_ms = now_ms;
            return (
                Point {
                    u: self.u,
                    v: self.v,
                    valid: true,
                },
                true,
            );
        }
        let fixed = Point {
            u: fixed_u,
            v: fixed_v,
            valid: true,
        };
        if !self.have {
            return (fixed, false);
        }
        let since = now_ms.wrapping_sub(self.last_valid_ms);
        if since <= c.hold_ms {
            return (
                Point {
                    u: self.u,
                    v: self.v,
                    valid: true,
                },
                true,
            );
        }
        let t = if c.return_ms != 0 {
            ((since - c.hold_ms) as f32 / c.return_ms as f32).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if t >= 1.0 {
            *self = Follower {
                u: fixed_u,
                v: fixed_v,
                have: false,
                last_valid_ms: self.last_valid_ms,
            };
            return (fixed, false);
        }
        (
            Point {
                u: self.u + (fixed_u - self.u) * t,
                v: self.v + (fixed_v - self.v) * t,
                valid: true,
            },
            false,
        )
    }
    pub fn reset(&mut self) {
        *self = Follower::NEW;
    }
}
