//! PACE (r118): the game's frames against the headset's display cycle, the parts that are plain arithmetic (the
//! callers are cvr-gpu's framegen_core.rs and cvr-xr's frame.rs; tested here).
//!
//! The Steam Frame's refresh is not a whole number (SteamVR's own log: 120.004799 Hz, 108.003021, 144.009216), and the
//! port had two limiters on the game: its own, locked to the display cycle (frame generation's pacing, the refresh
//! cap), and the game's Maximum FPS, which the VRIK mechanic switches on and sets to the rounded rate (60, 90, 120).
//! The game's is the slower by 40 parts in a million and knows nothing of the cycle, so it was the one that held the
//! game, and the frames' phase wandered through the display cycle. Twice a round it crossed the instant the XR thread
//! publishes the next cycle's aim, and there a tick took this cycle's aim or the next one's by chance.

/// PACE-01: how far above the port's own rate the game's Maximum FPS is set while the port holds the game.
pub const LOCK_HEADROOM: f64 = 1.10;
/// PACE-01: the refresh cap holds a game whose own time for a frame is under this share of the display period (0.9
/// before: the time includes the game's own limiter's wait, which with the headroom is 0.91 of the period).
pub const CAP_WORK_SHARE: f64 = 0.98;

/// PACE-01: the game's Maximum FPS for the rate the game should render at (shared [226]). While the port holds the
/// game after its Present (`port_paces`: frame generation's pacing, or the refresh cap) the game's own limiter is set
/// above that rate, so the port's hold, which is locked to the display cycle, is the one that waits; otherwise the
/// rate itself, as before.
pub fn game_lock_hz(hz: f64, port_paces: bool) -> f64 {
    if port_paces && hz.is_finite() && hz > 0.0 {
        hz * LOCK_HEADROOM
    } else {
        hz
    }
}

/// Ticks on the cadence in a row before the aim is stepped.
const RUN: u32 = 4;
/// ...after the stepped aim came more than a cycle from the live one.
const RUN_AFTER_RESYNC: u32 = 64;
/// ...and the run after which that is forgotten.
const SETTLED: u32 = 256;
/// On-cadence ticks before one tick off it is passed over again.
const CLEAN: u32 = 8;
/// A pause between ticks after which the cadence starts again (a menu, a load).
const GAP_US: u64 = 100_000;

/// PACE-02: THE AIM OF A GAME TICK, STEPPED IN WHOLE DISPLAY PERIODS. The XR thread publishes one aim (the instant the
/// frame being built will be shown) per display cycle, and a game tick took the one current when it ran. A tick that
/// runs about when the next cycle's aim is published got this cycle's or the next one's by chance: aims 1 or 3
/// periods apart where the frames are 2 apart (0 or 2 where they are 1), the hands and the head placed for the wrong
/// instant every few frames. While the ticks come a whole number of display periods apart (the port's pacing holds
/// them there) the aim goes on from the last tick's by that number of periods, and is drawn slowly to the live aim
/// (a period in about a second), so it never falls behind for good. The live aim itself whenever the ticks are not
/// on that cadence, after a pause, and when the two are more than a cycle apart.
#[derive(Clone, Copy, Debug)]
pub struct AimStep {
    /// The last tick (0: none yet), microseconds.
    last_us: u64,
    /// Where the cadence puts that tick: the phase the next ones are measured against.
    slot_us: i64,
    /// The aim that tick got, nanoseconds.
    aim: i64,
    run: u32,
    need: u32,
    clean: u32,
    /// Ticks, those that got a stepped aim, those of them whose live aim was a cycle off, and the times the stepped
    /// aim was given up for the live one.
    pub ticks: u64,
    pub stepped: u64,
    pub edges: u64,
    pub resyncs: u64,
    /// PACE-04: ticks the pacing moved later on purpose (a step of the frame queue's drain).
    pub moved: u64,
}
impl Default for AimStep {
    fn default() -> Self {
        Self::new()
    }
}
impl AimStep {
    pub const fn new() -> Self {
        AimStep { last_us: 0, slot_us: 0, aim: 0, run: 0, need: RUN, clean: 0, ticks: 0, stepped: 0, edges: 0, resyncs: 0, moved: 0 }
    }
    fn begin(&mut self, now_us: u64, live: i64) {
        self.last_us = now_us;
        self.slot_us = now_us as i64;
        self.aim = live;
        self.run = 0;
        self.clean = 0;
    }
    /// The aim for the tick at `now_us`: `live` is the aim the XR thread published last, `period` the display period
    /// (both nanoseconds).
    pub fn step(&mut self, now_us: u64, live: i64, period: i64) -> i64 {
        self.step_moved(now_us, live, period, || 0)
    }
    /// PACE-04: `step` for a tick the pacing may have moved later on purpose: `moved` gives the nanoseconds (asked
    /// once, of a new tick only; 0: not moved). The tick's slot and its aim go on by as much, so a step of the frame
    /// queue's drain is neither a tick off the cadence nor an aim behind the frame.
    pub fn step_moved(&mut self, now_us: u64, live: i64, period: i64, moved: impl FnOnce() -> i64) -> i64 {
        if live <= 0 || !(4_000_000..=40_000_000).contains(&period) {
            self.last_us = 0;
            let _ = moved();
            return live;
        }
        if self.last_us == 0 || now_us < self.last_us || now_us - self.last_us > GAP_US {
            let _ = moved();
            self.begin(now_us, live);
            return live;
        }
        // the same tick again (a second move in the frame): its aim
        if (now_us - self.last_us) as i64 * 4000 < period {
            return self.aim;
        }
        let moved = moved();
        if moved != 0 {
            // more than a period at once is not a step of the drain (left over from a time without ticks)
            if !(0..=period).contains(&moved) {
                self.begin(now_us, live);
                return live;
            }
            self.slot_us += moved / 1000;
            self.aim += moved;
            self.moved += 1;
        }
        self.ticks += 1;
        self.last_us = now_us;
        // whole periods since the last tick's slot, and what is left over
        let dt = (now_us as i64 - self.slot_us) * 1000;
        let k = (dt + period / 2).div_euclid(period);
        let d = dt - k * period;
        let stepping = self.run >= self.need;
        if k >= 1 && d.abs() * 10 <= period * 3 {
            self.run = self.run.saturating_add(1);
            self.clean = self.clean.saturating_add(1);
            if self.run >= SETTLED {
                self.need = RUN;
            }
        } else if k >= 1 && stepping && self.clean >= CLEAN {
            // one tick off the cadence (a late frame) is passed over: the nearest whole number of periods
            self.clean = 0;
        } else {
            self.begin(now_us, live);
            return live;
        }
        // the slot follows the ticks slowly, so a rate that is not the display's shows as a growing remainder
        self.slot_us += (k * period + d / 16) / 1000;
        if self.run < self.need {
            self.aim = live;
            return live;
        }
        let free = self.aim + k * period;
        let off = free - live;
        if off.abs() > period + period / 4 {
            // not a race at the cycle's edge: the live aim, and a longer run before the aim is stepped again
            self.resyncs += 1;
            self.run = 0;
            self.clean = 0;
            self.need = RUN_AFTER_RESYNC;
            self.aim = live;
            return live;
        }
        self.stepped += 1;
        if off.abs() * 4 > period {
            self.edges += 1;
        }
        self.aim = free - (off / 32).clamp(-(period / 64), period / 64);
        self.aim
    }
}

/// PACE-04: a display period goes out of the frame queue in this many game frames.
pub const DRAIN_STEPS: u32 = 8;
/// The count a drain starts at: two up for a cycle that found a whole frame waiting, one down for any other.
const FULL: u32 = 8;
const UP: u32 = 2;
const TOP: u32 = 12;
/// After a drain before the next may start, milliseconds.
const QUIET_MS: u64 = 500;
/// This many drains in ten seconds and the queue is left alone for ten.
const MANY: usize = 12;
const MANY_MS: u64 = 10_000;
const REST_MS: u64 = 10_000;

/// PACE-04 (r119): THE FRAME QUEUE DRAINED. Under SteamVR the XR thread takes the game's finished frames in order, the
/// older one not shown yet before the newest (the frame buffer). SteamVR now and then holds xrWaitFrame for two
/// display periods (its streaming driver's "DegateSkipped", about seven times a minute on the Steam Frame in steady
/// play, with no cause named): that cycle shows the last picture again, and from then on every frame waits one
/// period longer for its cycle. The second time a whole finished frame waits behind the one being shown, and the
/// third time there is no room: a real frame is thrown away and the next one shown without the frame between, the
/// picture 25 ms ahead at once (three display periods at 120 Hz). Nothing took the wait back out but a late frame of
/// the game's.
///
/// Now, when cycles keep finding a whole finished frame waiting behind the one they take, the game's next eight
/// frames are released an eighth of a display period later each (the pacing's grid moved with them), so the wait
/// goes back down by one period with every step far too small to see, and the queue has room again for the next
/// skipped cycle. One period of wait is left in: it is what takes a late frame of the game's without a repeat.
#[derive(Clone, Copy, Debug)]
pub struct QueueDrain {
    level: u32,
    /// Steps of the running drain still to make.
    left: u32,
    /// Where the pacing's grid stands: eighths of a display period after mid-cycle.
    eighths: u32,
    quiet_until: u64,
    /// When the last drains started (0: none), milliseconds.
    starts: [u64; MANY],
    /// Cycles that found a whole frame waiting, drains started, their steps made, and the times the queue was left
    /// alone after too many drains.
    pub waiting: u64,
    pub drains: u64,
    pub steps: u64,
    pub rests: u64,
}
impl Default for QueueDrain {
    fn default() -> Self {
        Self::new()
    }
}
impl QueueDrain {
    pub const fn new() -> Self {
        QueueDrain { level: 0, left: 0, eighths: 0, quiet_until: 0, starts: [0; MANY], waiting: 0, drains: 0, steps: 0, rests: 0 }
    }
    /// The XR thread, once a cycle that took a frame under the frame buffer: `waiting` when the cycle took the older
    /// finished frame with the newest finished too.
    pub fn note(&mut self, waiting: bool, now_ms: u64) {
        if waiting {
            self.waiting += 1;
        }
        if self.left > 0 || now_ms < self.quiet_until {
            self.level = 0;
            return;
        }
        self.level = if waiting { (self.level + UP).min(TOP) } else { self.level.saturating_sub(1) };
        if self.level < FULL {
            return;
        }
        self.level = 0;
        let recent = self.starts.iter().filter(|&&t| t != 0 && now_ms.saturating_sub(t) < MANY_MS).count();
        if recent >= MANY {
            self.quiet_until = now_ms + REST_MS;
            self.starts = [0; MANY];
            self.rests += 1;
            return;
        }
        let mut oldest = 0;
        for i in 1..MANY {
            if self.starts[i] < self.starts[oldest] {
                oldest = i;
            }
        }
        self.starts[oldest] = now_ms.max(1);
        self.left = DRAIN_STEPS;
        self.drains += 1;
    }
    /// The Present thread, once a frame the pacing holds on the display's grid: whether this frame is released an
    /// eighth of a period later than its two periods (the grid's `offset` is then already the moved one).
    pub fn step(&mut self, now_ms: u64) -> bool {
        if self.left == 0 {
            return false;
        }
        self.left -= 1;
        self.eighths = (self.eighths + 1) % DRAIN_STEPS;
        self.steps += 1;
        if self.left == 0 {
            self.quiet_until = now_ms + QUIET_MS;
        }
        true
    }
    /// The grid's place after mid-cycle, in display periods (0 except during a drain).
    pub fn offset(&self) -> f64 {
        f64::from(self.eighths) / f64::from(DRAIN_STEPS)
    }
    /// The pacing does not run: no drain, the grid mid-cycle again.
    pub fn stop(&mut self) {
        self.level = 0;
        self.left = 0;
        self.eighths = 0;
    }
}

/// PACE-04: the one queue drain of the process (the XR thread notes, the Present thread steps), the nanoseconds the
/// pacing moved the next game tick by, and the drain's clock.
static QUEUE: std::sync::Mutex<QueueDrain> = std::sync::Mutex::new(QueueDrain::new());
static AIM_MOVED_NS: core::sync::atomic::AtomicI64 = core::sync::atomic::AtomicI64::new(0);
fn clock_ms() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64 + 1
}
/// The drain is off with a file cvr_no_queue_drain.txt beside the game's exe (for a test without it).
fn queue_drain_off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| crate::paths::test_marker("cvr_no_queue_drain.txt"))
}
/// The XR thread's note (QueueDrain::note).
pub fn queue_note(waiting: bool) {
    if queue_drain_off() {
        return;
    }
    QUEUE.lock().unwrap_or_else(|p| p.into_inner()).note(waiting, clock_ms());
}
/// The Present thread's step for a frame held on the display's grid (`period`: the display period, nanoseconds): how
/// much later than its two periods the frame is released and where the grid stands, both in display periods. A
/// moved frame's eighth is left for the next game tick's aim (take_aim_moved).
pub fn queue_step(period: i64) -> (f64, f64) {
    let mut q = QUEUE.lock().unwrap_or_else(|p| p.into_inner());
    if q.step(clock_ms()) {
        AIM_MOVED_NS.fetch_add(period / i64::from(DRAIN_STEPS), core::sync::atomic::Ordering::Relaxed);
        (1.0 / f64::from(DRAIN_STEPS), q.offset())
    } else {
        (0.0, q.offset())
    }
}
/// The pacing does not run (QueueDrain::stop).
pub fn queue_stop() {
    QUEUE.lock().unwrap_or_else(|p| p.into_inner()).stop();
    AIM_MOVED_NS.store(0, core::sync::atomic::Ordering::Relaxed);
}
/// The nanoseconds the pacing moved the next game tick by, taken (AimStep::step_moved).
pub fn take_aim_moved() -> i64 {
    AIM_MOVED_NS.swap(0, core::sync::atomic::Ordering::Relaxed)
}
/// For the DEBUG line: cycles that found a whole frame waiting, drains, their steps, rests.
pub fn queue_counts() -> [u64; 4] {
    let q = QUEUE.lock().unwrap_or_else(|p| p.into_inner());
    [q.waiting, q.drains, q.steps, q.rests]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Steam Frame at "120 Hz" (120.004799 Hz).
    const P: i64 = 8_332_999;
    /// A tiny generator, so the tests are the same every run.
    struct Lcg(u64);
    impl Lcg {
        fn unit(&mut self) -> f64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }
    /// The live aim of a tick at `t_ns`: the display instant of the cycle current then (the cycles begin `phase_ns`
    /// after whole periods) plus a lead.
    fn live(t_ns: i64, phase_ns: i64) -> i64 {
        (t_ns - phase_ns).div_euclid(P) * P + phase_ns + 20_000_000
    }

    #[test]
    fn the_games_lock_gets_headroom_only_while_the_port_paces() {
        // frame generation on a Steam Frame at 120: the VRIK mechanic rounds the lock to a whole number
        assert_eq!((game_lock_hz(60.0024, true) + 0.5).floor(), 66.0);
        assert_eq!((game_lock_hz(60.0024, false) + 0.5).floor(), 60.0);
        // the refresh cap at 90: the game's limiter's frame (1000/99 ms) is under the share the cap holds
        let lock = (game_lock_hz(90.0036, true) + 0.5).floor();
        assert_eq!(lock, 99.0);
        assert!(1000.0 / lock < 1000.0 / 90.0036 * CAP_WORK_SHARE);
        assert_eq!(game_lock_hz(90.0036, false), 90.0036);
        assert_eq!(game_lock_hz(0.0, true), 0.0);
    }

    #[test]
    fn a_race_at_the_cycles_edge_is_stepped_over() {
        // ticks two periods apart that run just where the next cycle's aim is published: by chance this one or the next
        let mut rng = Lcg(7);
        let mut s = AimStep::new();
        let (mut last_aim, mut last_live) = (0i64, 0i64);
        let (mut uneven_live, mut uneven) = (0, 0);
        for n in 0..2000i64 {
            let jitter = ((rng.unit() - 0.5) * 600_000.0) as i64; // +-0.3 ms about the edge
            let t = 1_000_000_000 + n * 2 * P + jitter;
            let l = live(t, 0);
            let a = s.step((t / 1000) as u64, l, P);
            if n > 8 {
                if (l - last_live - 2 * P).abs() > P / 4 {
                    uneven_live += 1;
                }
                if (a - last_aim - 2 * P).abs() > P / 16 {
                    uneven += 1;
                }
                assert!((a - l).abs() <= P + P / 4);
            }
            (last_aim, last_live) = (a, l);
        }
        assert!(uneven_live > 500, "the live aim was uneven {uneven_live} times");
        assert_eq!(uneven, 0);
        assert!(s.edges > 500 && s.resyncs == 0);
    }

    #[test]
    fn the_live_aim_until_the_cadence_is_known_and_after_a_pause() {
        let mut s = AimStep::new();
        let mut t = 5_000_000_000i64;
        for n in 0..40 {
            let l = live(t, 3_000_000);
            let a = s.step((t / 1000) as u64, l, P);
            if n < RUN as i64 {
                assert_eq!(a, l);
            }
            t += 2 * P;
        }
        assert!(s.stepped > 30);
        // a menu: 150 ms without a tick
        t += 150_000_000;
        let before = s.stepped;
        let l = live(t, 3_000_000);
        assert_eq!(s.step((t / 1000) as u64, l, P), l);
        assert_eq!(s.stepped, before);
        // no aim, or no period: the live aim, and nothing kept
        assert_eq!(s.step((t / 1000) as u64 + 16_666, 0, P), 0);
        assert_eq!(s.step((t / 1000) as u64 + 33_332, l, 0), l);
    }

    #[test]
    fn a_game_slower_than_the_display_keeps_the_live_aim() {
        // 81 frames a second at 90 Hz, 97 at 120, 50 with frame generation's 60 unreached and no pacing
        for (period, frame) in [(11_110_667i64, 12_345_679i64), (P, 10_309_278), (P, 20_000_000)] {
            let mut s = AimStep::new();
            let (mut t, mut differ) = (2_000_000_000i64, 0);
            for _ in 0..3000 {
                let l = (t.div_euclid(period)) * period + 20_000_000;
                let a = s.step((t / 1000) as u64, l, period);
                if a != l {
                    differ += 1;
                }
                assert!((a - l).abs() <= period + period / 4);
                t += frame;
            }
            assert!(differ * 20 < 3000, "{differ} of 3000 ticks at {frame} ns were stepped");
            assert_eq!(s.resyncs, 0);
        }
    }

    #[test]
    fn the_aim_is_drawn_to_the_live_aim_once_the_edge_is_crossed() {
        // the ticks' phase drifts over the edge for good: the live aim is a period on from then
        let mut s = AimStep::new();
        let mut last = 0i64;
        for n in 0..400i64 {
            let t = 1_000_000_000 + n * 2 * P;
            let l = live(t, 0) + if n >= 100 { P } else { 0 };
            let a = s.step((t / 1000) as u64, l, P);
            if n > 8 {
                let step = a - last - 2 * P;
                assert!((0..=P / 64).contains(&step), "tick {n} stepped {step} ns off two periods");
            }
            if n >= 300 {
                assert!((a - l).abs() < P / 100);
            }
            last = a;
        }
        assert_eq!(s.resyncs, 0);
    }

    #[test]
    fn a_jump_of_the_live_aim_is_taken_at_once() {
        // a new tracking origin or a change of frame generation starts the aim's lead again
        let mut s = AimStep::new();
        let mut t = 1_000_000_000i64;
        for _ in 0..50 {
            s.step((t / 1000) as u64, live(t, 0), P);
            t += 2 * P;
        }
        let l = live(t, 0) + 3 * P;
        assert_eq!(s.step((t / 1000) as u64, l, P), l);
        assert_eq!(s.resyncs, 1);
        // the live aim for the next 64 ticks, then stepped again
        let before = s.stepped;
        for n in 0..80 {
            t += 2 * P;
            let l = live(t, 0) + 3 * P;
            assert_eq!(s.step((t / 1000) as u64, l, P), l);
            assert_eq!(s.stepped > before, n >= RUN_AFTER_RESYNC as i64 - 1, "tick {n}");
        }
    }

    #[test]
    fn one_late_frame_is_passed_over_and_a_second_call_in_a_tick_gets_the_same_aim() {
        let mut s = AimStep::new();
        let mut t = 1_000_000_000i64;
        let mut last = 0;
        for _ in 0..50 {
            last = s.step((t / 1000) as u64, live(t, 4_000_000), P);
            t += 2 * P;
        }
        // 0.4 of a period late, then back on its slot
        let late = t + P * 2 / 5;
        let a = s.step((late / 1000) as u64, live(late, 4_000_000), P);
        assert_eq!(a, last + 2 * P);
        assert_eq!(s.step((late / 1000) as u64 + 900, live(late, 4_000_000) + P, P), a);
        t += 2 * P;
        assert_eq!(s.step((t / 1000) as u64, live(t, 4_000_000), P), a + 2 * P);
        assert_eq!(s.resyncs, 0);
        // a second late frame right after it is not: the cadence is looked for again, the live aim meanwhile
        let late = t + 2 * P + P * 2 / 5;
        let l = live(late, 4_000_000);
        assert_eq!(s.step((late / 1000) as u64, l, P), l);
        let stepped = s.stepped;
        t = late + 2 * P;
        s.step((t / 1000) as u64, live(t, 4_000_000), P);
        assert_eq!(s.stepped, stepped);
    }

    #[test]
    fn a_whole_frame_waiting_starts_a_drain_of_eight_steps() {
        // with frame generation every other cycle takes a frame: a whole frame waiting shows on those
        let mut q = QueueDrain::new();
        let mut t = 1000u64;
        let mut cycles = 0;
        while q.drains == 0 {
            q.note(cycles % 2 == 0, t);
            t += 8;
            cycles += 1;
            assert!(cycles < 40);
        }
        // not at the first sight of it: after about an eighth of a second
        assert!((12..=20).contains(&cycles), "{cycles} cycles");
        assert_eq!(q.offset(), 0.0);
        for step in 1..=DRAIN_STEPS {
            // the cycles go on finding the frame while the drain runs: no second drain is started
            q.note(true, t);
            assert!(q.step(t), "step {step}");
            assert_eq!(q.offset(), f64::from(step % DRAIN_STEPS) / f64::from(DRAIN_STEPS));
            t += 17;
        }
        assert!(!q.step(t));
        assert_eq!((q.drains, q.steps, q.offset()), (1, 8, 0.0));
        // half a second without another, then again if the frame still waits
        for _ in 0..50 {
            q.note(true, t);
            t += 8;
        }
        assert_eq!(q.drains, 1);
        t += 200;
        for _ in 0..10 {
            q.note(true, t);
            t += 8;
        }
        assert_eq!(q.drains, 2);
    }

    #[test]
    fn a_cycle_now_and_then_with_a_frame_waiting_starts_nothing() {
        let mut q = QueueDrain::new();
        let mut t = 1u64;
        for n in 0..20_000u32 {
            // one in five, and a run of three every thousand cycles
            q.note(n % 5 == 0 || n % 1000 < 3, t);
            assert!(!q.step(t));
            t += 8;
        }
        assert_eq!((q.drains, q.rests), (0, 0));
        assert!(q.waiting > 4000);
    }

    #[test]
    fn too_many_drains_and_the_queue_is_left_alone() {
        // a frame waiting in every cycle whatever is drained: 12 drains in ten seconds, then ten seconds of rest
        let mut q = QueueDrain::new();
        let mut t = 1u64;
        let mut by_second = [0u64; 40];
        for n in 0..40 * 120u32 {
            let before = q.drains;
            q.note(true, t);
            by_second[(n / 120) as usize] += q.drains - before;
            if n % 2 == 0 {
                q.step(t);
            }
            t += 8;
        }
        assert!(by_second.iter().all(|&d| d <= 2), "{by_second:?}");
        assert!(q.rests >= 1 && q.drains <= 12 * 3, "{} drains, {} rests", q.drains, q.rests);
        let first_ten: u64 = by_second[..10].iter().sum();
        assert_eq!(first_ten, 12);
    }

    #[test]
    fn stop_ends_a_drain_and_puts_the_grid_back() {
        let mut q = QueueDrain::new();
        let mut t = 1u64;
        while q.drains == 0 {
            q.note(true, t);
            t += 8;
        }
        assert!(q.step(t) && q.step(t) && q.step(t));
        assert_eq!(q.offset(), 0.375);
        q.stop();
        assert_eq!(q.offset(), 0.0);
        assert!(!q.step(t));
    }

    #[test]
    fn a_tick_the_drain_moved_keeps_its_stepped_aim() {
        // ticks two periods apart, then eight of them an eighth of a period later each (a drain), then two periods
        let run = |told: bool| {
            let mut s = AimStep::new();
            let mut t = 1_000_000_000i64;
            let mut last = 0i64;
            let mut worst = 0i64;
            for n in 0..200i64 {
                let moved = if (60..68).contains(&n) { P / 8 } else { 0 };
                t += 2 * P + moved;
                let l = live(t, 3_000_000);
                let a = s.step_moved((t / 1000) as u64, l, P, || if told { moved } else { 0 });
                if n > 8 {
                    worst = worst.max((a - last - 2 * P - moved).abs());
                }
                last = a;
            }
            (worst, s.moved, s.resyncs)
        };
        // told of it: every aim two periods and the tick's own eighth on from the last (and the slow pull)
        let (worst, moved, resyncs) = run(true);
        assert!(worst <= P / 64, "{worst} ns");
        assert_eq!((moved, resyncs), (8, 0));
        // not told: the cadence is lost and the live aim, a whole period on at once, comes back
        let (worst, moved, _) = run(false);
        assert!(worst > P / 2, "{worst} ns");
        assert_eq!(moved, 0);
    }

    #[test]
    fn a_move_left_over_from_a_pause_is_not_taken() {
        let mut s = AimStep::new();
        let mut t = 1_000_000_000i64;
        for _ in 0..50 {
            t += 2 * P;
            s.step((t / 1000) as u64, live(t, 0), P);
        }
        // more than a period at once: the cadence starts again from the live aim
        t += 2 * P;
        let l = live(t, 0);
        assert_eq!(s.step_moved((t / 1000) as u64, l, P, || 3 * P), l);
        assert_eq!(s.moved, 0);
        // a second call in the same tick does not ask
        let mut asked = false;
        let a = s.step_moved((t / 1000) as u64 + 500, l, P, || {
            asked = true;
            P / 8
        });
        assert!(!asked);
        assert_eq!(a, l);
    }
}
