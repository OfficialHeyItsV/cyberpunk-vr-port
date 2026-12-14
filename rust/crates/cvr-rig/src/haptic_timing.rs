//! Schedule short events on the first available XR frame.
pub(crate) const SEGS: usize = 3;

#[derive(Clone, Copy)]
pub(crate) struct Envelope {
    pub(crate) amp: [f32; SEGS],
    pub(crate) start: [i64; SEGS],
    pub(crate) end: [i64; SEGS],
    /// First segment not yet started; SEGS = idle.
    pub(crate) next: usize,
    pub(crate) priority: i32,
    pub(crate) row: i32,
    /// When the last segment ends.
    pub(crate) done: i64,
}
pub(crate) const ENVELOPE0: Envelope = Envelope { amp: [0.0; SEGS], start: [0; SEGS], end: [0; SEGS], next: SEGS, priority: 0, row: -1, done: 0 };

impl Envelope {
    pub(crate) fn advance(&mut self, now: i64, freq: i64) -> Option<(f32, f32)> {
        if self.next == SEGS || now < self.start[self.next] || freq <= 0 {
            return None;
        }
        if self.next == 0 {
            let lag = now - self.start[0];
            // Never replay a burst queued before a long stall or pause.
            if lag > freq / 10 {
                self.next = SEGS;
                self.done = now;
                return None;
            }
            // Input often arrives one frame before output. Only align the
            // first sample. The shape and intentional gaps then run in real time.
            for j in 0..SEGS {
                if self.end[j] > self.start[j] {
                    self.start[j] += lag;
                    self.end[j] += lag;
                }
            }
            self.done += lag;
        }
        let mut result = None;
        while self.next < SEGS && self.start[self.next] <= now {
            let j = self.next;
            self.next += 1;
            if self.end[j] <= self.start[j] { continue; }
            let left = (self.end[j] - now) as f64 / freq as f64;
            result = (left > 0.003 && self.amp[j] > 0.).then_some((self.amp[j], left as f32));
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pulse() -> Envelope {
        Envelope { amp: [0.72, 0., 0.], start: [100, 0, 0], end: [112, 0, 0],
            next: 0, done: 112, ..ENVELOPE0 }
    }
    #[test]
    fn short_event_survives_late_output_frame_once() {
        for ms in [100, 108, 111, 115, 122] {
            let mut e = pulse();
            assert_eq!(e.advance(ms, 1000), Some((0.72, 0.012)));
            assert_eq!(e.done, ms + 12);
            assert_eq!(e.advance(ms+1, 1000), None);
        }
    }
    #[test]
    fn two_part_tail_survives_unused_slot() {
        let mut e = Envelope { amp:[1.,0.4,0.], start:[100,112,0], end:[112,144,0],
            done:144, ..pulse() };
        assert_eq!(e.advance(110,1000),Some((1.,0.012)));
        assert_eq!(e.advance(128,1000),Some((0.4,0.026)));
        assert_eq!(e.done,154);
    }
    #[test]
    fn silence_and_tail_keep_their_offsets() {
        let mut e = Envelope { amp:[1.,0.,0.5], start:[100,112,135], end:[112,135,155],
            done:155, ..pulse() };
        assert_eq!(e.advance(99,1000),None);
        assert_eq!(e.advance(110,1000),Some((1.,0.012)));
        assert_eq!(e.advance(122,1000),None);
        assert_eq!(e.advance(144,1000),None);
        assert_eq!(e.advance(145,1000),Some((0.5,0.020)));
    }
    #[test]
    fn stale_request_is_discarded() {
        let mut e = pulse();
        assert_eq!(e.advance(250,1000),None);
        assert_eq!(e.next,SEGS);
        assert_eq!(e.advance(251,1000),None);
    }
}
