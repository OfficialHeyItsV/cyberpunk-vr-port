//! Decode the existing bounded test controls. Never turn an expired sample into input.
const MAX_LIFETIME_MS: i32 = 10_000;

pub(crate) fn active_deadline(sample: u64, now: u32) -> Option<u32> {
    let deadline = (sample >> 32) as u32;
    // GetTickCount wraps at 32 bits. The writer caps the horizon at ten seconds.
    let remaining = deadline.wrapping_sub(now) as i32;
    (sample != 0 && (1..=MAX_LIFETIME_MS).contains(&remaining)).then_some(deadline)
}

pub(crate) fn stick(sample: u64, now: u32) -> Option<(f32, f32)> {
    active_deadline(sample, now)?;
    let axis = |word: u64| word as i16 as f32 / 32767.0;
    Some((axis(sample), axis(sample >> 16)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_input_expires_across_clock_wrap_and_keeps_axis_signs() {
        let sample = (5u64 << 32) | (0x8001 << 16) | 0x7fff;
        assert_eq!(stick(sample, u32::MAX), Some((1., -1.)));
        assert_eq!(stick(sample, 5), None);
        assert_eq!(stick(sample, 6), None);
        assert_eq!(active_deadline(0, u32::MAX), None);
        assert_eq!(active_deadline(10_000 << 32, 0), Some(10_000));
        assert_eq!(active_deadline(10_001 << 32, 0), None);
        assert_eq!(active_deadline(1, u32::MAX), Some(0));
    }
}
