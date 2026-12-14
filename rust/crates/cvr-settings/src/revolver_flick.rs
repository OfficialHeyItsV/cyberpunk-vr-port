//! Revolver flick for the 2.50 edition.
use core::sync::atomic::{AtomicI32, Ordering::Relaxed};

pub const DEFAULT: i32 = 100;
pub const MIN: i32 = 25;
pub const MAX: i32 = 300;
static SENSITIVITY: AtomicI32 = AtomicI32::new(DEFAULT);
/// The sensitivity in percent.
pub fn sensitivity() -> i32 {
    SENSITIVITY.load(Relaxed)
}
pub fn set_sensitivity(value: i32) {
    SENSITIVITY.store(value.clamp(MIN, MAX), Relaxed);
}
/// What the speeds asked are multiplied by: 1 at 100%, 0.5 at 200%.
pub fn threshold_scale() -> f64 {
    100.0 / f64::from(sensitivity().clamp(MIN, MAX))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scale_and_clamp() {
        set_sensitivity(100);
        assert_eq!(threshold_scale(), 1.0);
        set_sensitivity(200);
        assert_eq!(threshold_scale(), 0.5);
        set_sensitivity(1000);
        assert_eq!(sensitivity(), MAX);
        set_sensitivity(0);
        assert_eq!(sensitivity(), MIN);
        set_sensitivity(DEFAULT);
    }
}
