//! Controller gestures and their pending callbacks use monotonic time.
//! AI, animation, timed effects, and ragdoll physics stay on simulation time.
use std::sync::OnceLock;
use std::time::Instant;

pub(super) fn now() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// Only shorten the rearm interval after the gesture recognizer has detected
/// a reversal or a quiet interval. This is never a repeating timer.
pub(super) fn rearmed(elapsed: f64, slowed: bool) -> bool {
    elapsed >= if slowed { 0.055 } else { 0.120 }
}

pub(super) fn in_window(elapsed: f64, duration: f64) -> bool {
    (0.0..=duration).contains(&elapsed)
}

/// The native contact test returns 2 only if every shape was resolved and
/// the end of the sweep was clear. A missing shape must not rearm a touch.
pub(super) fn still_touching(status: f32) -> bool {
    status > 0.5 && status < 1.5
}

pub(super) fn pending_copy(age: f64, same_target: bool, taken: bool, follow: bool) -> bool {
    same_target && !taken && !follow && in_window(age, 0.20)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn return_stroke_uses_real_time() {
        for scale in [1.0, 0.5, 0.15, 0.05, 0.01] {
            let slowed = scale < 1.0;
            assert!(!rearmed(0.035, slowed));
            assert_eq!(rearmed(0.080, slowed), slowed);
            assert!(rearmed(0.125, slowed));
            assert!(!in_window(0.210, 0.20));
            assert!(!in_window(-0.001, 0.20));
        }
        assert!(now() <= now());
    }

    #[test]
    fn complete_crossing_allows_the_next_pass() {
        assert!(still_touching(1.0));
        assert!(!still_touching(2.0));
        assert!(!still_touching(0.0));
    }

    #[test]
    fn delayed_copy_must_have_its_own_pending_contact() {
        assert!(pending_copy(0.09, true, false, false));
        for (age, same, used, follow) in [(0.21,true,false,false),(0.02,false,false,false),
            (0.06,true,true,false),(0.03,true,false,true),(f64::NAN,true,false,false)] {
            assert!(!pending_copy(age, same, used, follow));
        }
    }
}
