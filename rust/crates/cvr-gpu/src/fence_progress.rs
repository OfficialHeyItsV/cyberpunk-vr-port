//! D3D12 returns u64::MAX for a removed device. A successful wait can
//! also belong to an earlier request, so only the observed value proves readiness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    Pending,
    Ready,
    Removed,
}

#[inline]
pub fn progress(completed: u64, target: u64) -> Progress {
    match completed {
        u64::MAX => Progress::Removed,
        n if n >= target => Progress::Ready,
        _ => Progress::Pending,
    }
}

#[test]
fn completion_requires_a_live_device_and_the_right_ticket() {
    assert_eq!(progress(0, 0), Progress::Ready);
    assert_eq!(progress(6, 7), Progress::Pending);
    assert_eq!(progress(7, 7), Progress::Ready);
    assert_eq!(progress(8, 7), Progress::Ready);
    assert_eq!(progress(u64::MAX, 0), Progress::Removed);
    assert_eq!(progress(u64::MAX, u64::MAX), Progress::Removed);
}
