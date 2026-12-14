//! Stick dpad for the 2.50 edition.
use core::sync::atomic::{AtomicI32, Ordering::Relaxed};

static STICK_DPAD_CHORD: AtomicI32 = AtomicI32::new(0);
pub fn stick_dpad_chord() -> i32 {
    STICK_DPAD_CHORD.load(Relaxed)
}
pub fn set_stick_dpad_chord(value: i32) {
    STICK_DPAD_CHORD.store((value != 0) as i32, Relaxed);
}
