// Reuse ordinary_update and the production sweep. Replace only engine inputs,
// callbacks and clock sources. An extra presentation deliberately reuses a pose.
mod melee_slow {
    pub fn slowed() -> Option<f32> {
        Some(0.03)
    }
}
mod melee {
    use super::blade::{self, swipe::Motion, Handle, V4};
    pub fn whoosh(_: &Handle, _: bool, _: bool) {}
    pub fn post_leap_strong(_: &Handle) -> bool {
        false
    }
    pub fn is_leap_movement(_: &Handle) -> bool {
        false
    }
    pub fn reach(_: &Handle) -> f64 {
        0.919
    }
    pub fn sweep_hit(
        p: &Handle,
        w: &Handle,
        a: V4,
        b: V4,
        c: V4,
        d: V4,
        _: f64,
        passive: bool,
        motion: Motion,
        begin: bool,
        strong: bool,
        v: f64,
    ) -> i32 {
        let n = blade::sweep(p, w, &c, &d, &a, &b, passive, begin, motion, strong, v);
        super::tracking::HITS.set(super::tracking::HITS.get() + n);
        n
    }
}
mod melee_collide {
    pub fn note_motion(_: &super::blade::Handle, _: [f32; 4], _: f64, _: [f64; 3]) {}
}
mod tracking {
    use super::blade::{Handle, V4};
    use std::cell::Cell;
    type V3 = [f64; 3];
    type R<T> = Result<T, String>;
    thread_local! {
        static INPUT: Cell<[V4;5]>=const{Cell::new([[0.;4];5])};
        pub(super) static HITS: Cell<i32>=const{Cell::new(0)};
    }
    #[derive(Default)]
    struct State {
        sample_ids: u64,
        ordinary: Option<Ordinary>,
        ordinary_clock: f64,
    }
    fn trace() -> bool {
        false
    }
    fn paused() -> bool {
        false
    }
    fn weapon_trigger() -> bool {
        false
    }
    fn native_frame(_: &str) -> Option<[V4; 5]> {
        Some(INPUT.get())
    }
    fn fast_told(_: i32) -> Option<i32> {
        None
    }
    fn m<T>(_: &Handle, _: &str, _: &[()]) -> R<T> {
        Err(String::new())
    }
    macro_rules! log {
        ($($tt:tt)*) => {{}};
    }
    mod cvr_settings {
        pub(super) mod melee_force {
            pub fn arm_strike_on() -> bool {
                true
            }
            /*SETTINGS*/
        }
    }
    /*INPUT*/
    fn replay(rate: i32, copies: i32, scale: f64, wrist: bool, moving: bool, speed: f32) -> i32 {
        super::blade::reset();
        HITS.set(0);
        let p = Handle::npc();
        let mut s = State::default();
        let steps = (rate as f32 * 0.46 / speed).ceil() as i32;
        let mut run = |j: i32, x: f32| {
            let t = j as f64 / rate as f64;
            let stamp = ((t * 1000.).round() + 16_776_777.) % 16_777_216.;
            let angle = if wrist { x / 0.57 } else { 0. };
            let pos = if wrist { 0. } else { x };
            let ctrl = if moving { pos } else { 0. };
            let q = if moving { angle / 2. } else { 0. };
            INPUT.set([
                [stamp as f32, j as f32, 0., 0.],
                [0.; 4],
                [ctrl, 0., 0., 1.],
                [0.; 4],
                [0., q.sin(), 0., q.cos()],
            ]);
            for _ in 0..copies {
                super::gesture_time::TIME.set(t);
                ordinary_update(
                    &mut s,
                    scale / f64::from(rate),
                    &p,
                    &p,
                    [pos, 0., 0., 1.],
                    [angle.sin(), 0., angle.cos(), 0.],
                    [0.; 3],
                )
                .unwrap();
            }
        };
        for j in 0..=rate {
            run(j, -0.23)
        }
        for pass in 0..10 {
            for k in 1..=steps {
                let x = (k as f32 / steps as f32 - 0.5) * 0.46;
                run(rate + pass * steps + k, if pass % 2 == 0 { x } else { -x });
            }
        }
        HITS.get()
    }
    #[test]
    fn simulated_input_to_contact() {
        for hz in [30, 45, 60, 72, 90, 120, 144, 180, 200, 240, 300, 360] {
            for mult in [1, 2, 4] {
                for scale in [1., 0.2, 0.03] {
                    for rot in [false, true] {
                        for speed in [6., 13., 22.] {
                            let result = replay(hz, mult, scale, rot, true, speed);
                            assert_eq!(result, 10, "hz {hz} repeat {mult} scale {scale} wrist {rot} speed {speed}");
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn no_tracking_motion_no_hit() {
        for wrist in [false, true] {
            assert_eq!(replay(90, 3, 0.05, wrist, false, 16.), 0);
        }
    }
}
