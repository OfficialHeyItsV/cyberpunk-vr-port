//! Controller rules for handheld swords. Distances in metres, time on the input clock.
//! These only allow a new probe. The engine still has to return a valid contact.
pub(in crate::mechanics) const RETURN_SECONDS: f64 = 0.045;
pub(in crate::mechanics) const HAND_SAMPLE: f64 = 0.018;
pub(in crate::mechanics) const EDGE: f32 = 0.20;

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

#[derive(Default)]
pub(super) struct Turn {
    direction: [f32; 3],
    back: f32,
    since: f64,
}

impl Turn {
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
        let [x, y, z, _] = delta;
        let [a, b, c] = self.direction;
        let d = x * a + y * b + z * c;
        let norm2 = x * x + y * y + z * z;
        if !norm2.is_finite() || norm2 > 0.45 * 0.45 || now < self.since {
            *self = Self::default();
            return false;
        }
        self.back = (self.back - d).max(0.0);
        now - self.since >= RETURN_SECONDS && self.back >= 0.045 && d < -0.001 && d * d >= 0.04 * norm2
    }
}
