// Reuse ordinary_update and the production sweep. Replace only engine inputs,
// callbacks and clock sources. An extra presentation deliberately reuses a pose.
mod melee_slow {
    pub fn slowed() -> Option<f32> {
        Some(0.03)
    }
}
// Use default perk settings and no active finisher for these controller traces.
mod vr_perks {
    pub fn melee_cooldown_mult() -> f64 { 1.0 }
    pub fn any_velocity_strong_enabled() -> bool { false }
    pub fn finisher_action_active() -> bool { false }
    pub fn gesture_live() -> bool { false }
    pub fn gesture_target(_: u64) -> bool { false }
    pub fn velocity_strong_attack(_: f64, _: bool, _: bool) -> bool { unreachable!() }
}
mod lobby_rtti {
    pub enum A { Name(u64) }
    pub struct Val;
    impl Val {
        pub fn of(_: &()) -> Val { Val }
        pub fn bool(self) -> bool { unreachable!() }
    }
    pub fn call(_: &super::blade::Handle, _: &str, _: &[A]) -> Option<()> { unreachable!() }
}
mod melee {
    pub fn melee_trace_on() -> bool { false }
    pub const MELEE_PUSHBACK_SPEED: f64 = 7.0;
    use super::blade::{self, swipe::Motion, Handle, V4};
    pub fn whoosh(_: &Handle, _: bool, _: bool) {}
    pub fn post_leap_strong(_: &Handle) -> bool {
        false
    }
    pub fn is_leap_movement(_: &Handle) -> bool {
        false
    }
    pub fn reach(w: &Handle) -> f64 {
        if blade::hammer(w) { super::hammer::CENTER as f64 } else { 0.919 }
    }
    // A stationary test plane at x=0. Count a single contact when the
    // head passes through the plane and the stroke authorizes a new hit.
    pub fn contacts(
        _: &Handle, w: &Handle, _: i32, to: &[[f64; 3]], from: &[[f64; 3]],
        _: f64, passive: bool, begin: bool, _: bool, _: f64, skin: f32
    ) -> i32 {
        assert!(blade::hammer(w) && !passive);
        assert_eq!(skin, super::hammer::SKIN);
        assert_eq!(to.len(), 18);
        let hit = from.iter().zip(to).any(|(p,q)| p[0] * q[0] <= 0. && (p[0]-q[0]).abs() > 1e-6);
        if begin && hit {
            super::tracking::HITS.set(super::tracking::HITS.get() + 1);
            1
        } else { 0 }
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
    struct CName(u64);
    impl CName { fn hashed(_: &str) -> Self { unreachable!() } }
    use super::blade::{Handle, V4};
    use std::cell::Cell;
    type V3 = [f64; 3];
    type R<T> = Result<T, String>;
    thread_local! {
        static INPUT: Cell<[V4;5]>=const{Cell::new([[0.;4];5])};
        static MID: Cell<(f32,[f32;3])>=const{Cell::new((-1.,[0.;3]))};
        static PRIOR: Cell<(f32,[f32;3])>=const{Cell::new((-1.,[0.;3]))};
        pub(super) static HAMMER: Cell<bool>=const{Cell::new(false)};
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
    fn grip_trail(_: f32) -> [(f32, [f32; 3]); 6] {
        let mut trail = [(-1., [0.; 3]); 6];
        trail[0] = MID.get();
        trail[1] = PRIOR.get();
        trail
    }
    fn fast_told(_: i32) -> Option<i32> {
        None
    }
    fn m<T: From<V4>>(_: &Handle, field: &str, _: &[()]) -> R<T> {
        if field == "GetWorldOrientation" && HAMMER.get() {
            Ok(T::from([0.,0.,0.,1.]))
        } else { Err(String::new()) }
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
    #[test]
    fn hammer_reversals_require_controller_input() {
        HAMMER.set(true);
        for hz in [30, 45, 60, 72, 90, 120, 144, 180] {
            for copies in [1, 2, 4] {
                for scale in [1., 0.2, 0.03] {
                    let mut state = State::default();
                    let p = Handle::npc();
                    let mut j = 0;
                    HITS.set(0);
                    let mut tick = |ctrl: f32, solved: f32| {
                        j += 1;
                        let time = j as f64 / hz as f64;
                        INPUT.set([
                            [(time * 1000.).round() as f32, j as f32, 0., 0.], [0.; 4],
                            [ctrl, 0., 0., 1.], [0.; 4], [0., 0., 0., 1.]
                        ]);
                        super::gesture_time::TIME.set(time);
                        for _ in 0..copies {
                            ordinary_update(&mut state, scale / hz as f64, &p, &p,
                                [solved, 0., 0., 1.], [0., 0., 1., 0.], [0.; 3]).unwrap();
                        }
                    };
                    for _ in 0..hz { tick(-0.40,-0.40); }
                    for pass in 0..4 {
                        let n = (hz as f32 * 0.085).ceil() as i32;
                        for i in 1..=n {
                            let x = (i as f32/n as f32 - 0.5) * if pass%2==0 {0.8} else {-0.8};
                            tick(x,x);
                        }
                    }
                    assert_eq!(HITS.get(), 4, "hz {hz} copies {copies} scale {scale}");
                    // A bounce across the target after tracking has stopped.
                    for x in [-0.26,-0.13,0.07,0.11,0.04,-0.22,-0.4] { tick(-0.4,x); }
                    assert_eq!(HITS.get(),4);
                }
            }
        }
        HAMMER.set(false);
    }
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
    fn solved_rebound_does_not_rearm_the_hand() {
        for scale in [1., 0.22] {
            super::blade::reset();
            HITS.set(0);
            let player = Handle::npc();
            let mut s = State::default();
            let mut tick = |j: i32, ctrl: f32, solved: f32| {
                INPUT.set([
                    [(j * 11) as f32, j as f32, 0., 0.],
                    [0.; 4],
                    [ctrl, 0., 0., 1.],
                    [0.; 4],
                    [0., 0., 0., 1.],
                ]);
                super::gesture_time::TIME.set(j as f64 * 0.011);
                ordinary_update(&mut s, scale * 0.011, &player, &player,
                    [solved, 0., 0., 1.], [0., 0., 1., 0.], [0.; 3]).unwrap();
            };
            for j in 0..=90 { tick(j, -0.25, -0.25); }
            // Physical grip goes right throughout. The solver bounces left
            // through the same target, then catches up with the controller.
            for (i, x) in [-0.15, -0.07, 0.02, 0.08, 0.14, 0.08, 0.02, 0.13, 0.22].into_iter().enumerate() {
                tick(91+i as i32, -0.19 + 0.055*i as f32, x);
            }
            assert_eq!(HITS.get(), 1);
            for (i, x) in [0.16, 0.10, 0.04, -0.03, -0.10, -0.17].into_iter().enumerate() {
                tick(100+i as i32, x, x);
            }
            assert_eq!(HITS.get(), 2);
        }
    }
    #[test]
    fn fast_alternating_cuts_with_one_pose_of_solver_lag() {
        // The sim advances the grip before the solved transform arrives.
        // At low source rates an entire cut can fit into that one interval.
        for hz in [30, 45, 60, 72, 90, 120, 144, 240] {
            for scale in [1., 0.22, 0.03] {
                for (copies, pause) in [(1, 2), (2, 2), (4, 2), (1, 0), (2, 0)] {
                    for (speed, wrist) in [(7., false), (15., false), (23., false), (7., true), (15., true), (23., true)] {
                        super::blade::reset();
                        HITS.set(0);
                        let player = Handle::npc();
                        let mut s = State::default();
                        let steps = (0.40_f32 * hz as f32 / speed).ceil() as i32;
                        let mut j = 0;
                        let mut solved = -0.2_f32;
                        let mut tick = |ctrl: f32| {
                            let t = j as f64 / hz as f64;
                            let q = if wrist { ctrl / (2. * 0.45) } else { 0. };
                            let angle = if wrist { solved / 0.45 } else { 0. };
                            let grip = |x| if wrist { 0. } else { x };
                            INPUT.set([
                                [(t*1000.).round() as f32, j as f32, 0., 0.],
                                [0.; 4], [grip(ctrl), 0., 0., 1.], [0.; 4], [0., 0., -q.sin(), q.cos()],
                            ]);
                            for _ in 0..copies {
                                super::gesture_time::TIME.set(t);
                                ordinary_update(&mut s, scale / hz as f64, &player, &player,
                                    [grip(solved), 0., 0., 1.], [angle.sin(), 0., angle.cos(), 0.], [0.; 3]).unwrap();
                            }
                            j += 1;
                            solved = ctrl;
                        };
                        for _ in 0..=hz { tick(-0.2); }
                        for pass in 0..6 {
                            let side = if pass % 2 == 0 { 1. } else { -1. };
                            for k in 1..=steps {
                                tick(side * (0.4 * k as f32 / steps as f32 - 0.2));
                            }
                            for _ in 0..pause { tick(side * 0.2); }
                            if pause > 0 {
                                assert_eq!(HITS.get(), pass + 1, "hz {hz} x{copies}, scale {scale}, speed {speed}, wrist {wrist}, pass {pass}");
                            }
                        }
                        tick(-0.2);
                        assert_eq!(HITS.get(), 6, "hz {hz} x{copies}, pause {pause}, scale {scale}, speed {speed}, wrist {wrist}");
                    }
                }
            }
        }
    }
    #[test]
    fn delayed_segments_require_fresh_unspent_motion() {
        // No late hit for a body step, a held pose, a tracking jump, a
        // controller moving away from the cut, or a second solver rebound.
        for (name, command, before, landing, delay, expected) in [
            ("cut", 0.20, -0.20, 0.20, 1, 1),
            ("no motion", -0.20, -0.20, 0.20, 1, 0),
            ("opposite", -0.46, -0.20, 0.20, 1, 0),
            ("jump", 0.95, -0.20, 0.20, 1, 0),
            ("stale", 0.20, -0.20, 0.20, 3, 0),
            ("short", -0.198, -0.20, 0.20, 1, 0),
            ("miss", 0.20, -0.20, -0.15, 1, 0),
            ("rebound", 0.20, 0.20, -0.20, 1, 1),
        ] {
            super::blade::reset();
            HITS.set(0);
            let p = Handle::npc();
            let mut s = State::default();
            let mut tick = |j: i32, grip: f32, solved: f32| {
                INPUT.set([
                    [(j * 25) as f32, j as f32, 0., 0.],
                    [0.; 4], [grip, 0., 0., 1.], [0.; 4], [0., 0., 0., 1.],
                ]);
                super::gesture_time::TIME.set(j as f64 * 0.025);
                ordinary_update(&mut s, 0.025, &p, &p,
                    [solved, 0., 0., 1.], [0., 0., 1., 0.], [0.; 3]).unwrap();
            };
            for j in 0..=40 { tick(j, -0.20, -0.20); }
            for j in 41..41+delay { tick(j, command, before); }
            tick(41+delay, command, landing);
            assert_eq!(HITS.get(), expected, "{name}");
        }
    }
    #[test]
    fn oversized_sample_needs_a_continuous_katana_path() {
        for scale in [1., 0.22] {
            for (lead, next, origin, expected) in [
                (-0.27, 0.28, 1., 1),  // 55 cm of the same fast swipe in 14 ms
                (-0.40, 0.28, 1., 0),  // isolated displacement
                (-0.27, 0.28, 2., 0),  // tracking space reset mid-cut
                (-0.27, 0.87, 1., 0),  // implausible jump even with a lead-in
                (-0.47, 0.12, 1., 0),  // previous motion went the other way
            ] {
                super::blade::reset();
                HITS.set(0);
                let p = Handle::npc();
                let mut s = State::default();
                let mut tick = |j: i32, x: f32, serial: f32| {
                    INPUT.set([
                        [(j * 14) as f32, j as f32, 0., 0.], [0.; 4],
                        [x, 0., 0., serial], [0.; 4], [0., 0., 0., 1.],
                    ]);
                    super::gesture_time::TIME.set(j as f64 * 0.014);
                    ordinary_update(&mut s, scale * 0.014, &p, &p,
                        [x, 0., 0., 1.], [0., 0., 1., 0.], [0.; 3]).unwrap();
                };
                for j in 0..=75 { tick(j, -0.40, 1.); }
                tick(76, lead, 1.);
                tick(77, next, origin);
                assert_eq!(HITS.get(), expected, "lead {lead}, next {next}, serial {origin}");
            }
        }
    }
    #[test]
    fn one_frame_backhands_after_a_clear_crossing() {
        for scale in [1., 0.22] {
            for (copies, millis) in [(1, 22), (2, 22), (4, 22), (1, 12), (2, 12)] {
                super::blade::reset();
                HITS.set(0);
                let p = Handle::npc();
                let mut s = State::default();
                let mut j = 0;
                let mut tick = |x: f32| {
                    INPUT.set([
                        [(j * millis) as f32, j as f32, 0., 0.], [0.; 4],
                        [x, 0., 0., 1.], [0.; 4], [0., 0., 0., 1.],
                    ]);
                    let dt = millis as f64 / 1000.;
                    super::gesture_time::TIME.set(j as f64 * dt);
                    for _ in 0..copies {
                        ordinary_update(&mut s, scale * dt, &p, &p,
                            [x, 0., 0., 1.], [0., 0., 1., 0.], [0.; 3]).unwrap();
                    }
                    j += 1;
                };
                for _ in 0..90 { tick(-0.4); }
                tick(-0.08);
                tick(0.12);
                tick(0.4);
                for pass in 1..=6 {
                    let end = if pass % 2 == 1 { 0.4 } else { -0.4 };
                    for _ in 0..(50 / millis) { tick(end); }
                    assert_eq!(HITS.get(), pass);
                    if pass < 6 { tick(-end); }
                }
                for _ in 0..12 { tick(-0.4); }
                tick(0.4);
                assert_eq!(HITS.get(), 6, "stale return");
            }
        }
    }
    #[test]
    fn grip_between_game_frames_must_support_this_cut() {
        for scale in [1., 0.15, 0.40] {
            for (name, when, x, y, tag, delta, expect) in [
                ("aligned", 11, 0.05, 0., 1., 23, 1),
                ("phase", 3, 0.05, 0., 1., 11, 1),
                ("wrong start", 3, 0.05, 0., 1., 11, 0),
                ("stale start", 3, 0.05, 0., 1., 11, 0),
                ("no intermediate", 11, -0.44, 0., 1., 23, 0),
                ("unrelated arc", 11, 0., 0.31, 1., 23, 0),
                ("old", -6, 0., 0., 1., 23, 0),
                ("future", 31, 0., 0., 1., 23, 0),
                ("recenter", 11, 0., 0., 2., 23, 0),
                ("impossible speed", 7, 0., 0., 1., 14, 0),
            ] {
                super::blade::reset();
                HITS.set(0);
                let p = Handle::npc();
                let mut s = State::default();
                let mut tick = |ms: i32, x: f32, serial: f32| {
                    INPUT.set([
                        [ms as f32, ms as f32, 0., 0.], [0.; 4],
                        [x, 0., 0., serial], [0.; 4], [0., 0., 0., 1.],
                    ]);
                    super::gesture_time::TIME.set(ms as f64 / 1000.);
                    for _ in 0..3 {
                        ordinary_update(&mut s, scale * 0.022, &p, &p,
                            [x, 0., 0., 1.], [0., 0., 1., 0.], [0.; 3]).unwrap();
                    }
                };
                for j in 0..=50 { tick(j * 22, -0.44, 1.); }
                MID.set(((1100 + when) as f32, [x, y, 0.]));
                PRIOR.set(match name {
                    "phase" => (1089., [-0.44, 0., 0.]),
                    "wrong start" => (1089., [0.40, 0., 0.]),
                    "stale start" => (1060., [-0.44, 0., 0.]),
                    _ => (-1., [0.; 3]),
                });
                tick(1100 + delta, 0.44, tag);
                MID.set((-1., [0.; 3]));
                PRIOR.set((-1., [0.; 3]));
                tick(1100 + delta + 22, 0.44, tag);
                assert_eq!(HITS.get(), expect, "{name} at {scale}");
            }
        }
    }
    #[test]
    fn two_tick_cut_and_return_at_display_rate() {
        for scale in [0.15, 0.40, 1.] {
            for ms in [10, 11, 12, 13] {
                for (mirror, duplicate) in [(-1., false), (1., false), (-1., true), (1., true)] {
                    super::blade::reset();
                    HITS.set(0);
                    let p = Handle::npc();
                    let mut s = State::default();
                    let mut j = 0;
                    let mut tick = |x: f32| {
                        let x = x * mirror;
                        let stamp = (j * ms) as f32;
                        INPUT.set([
                            [stamp, j as f32, 0., 0.], [0.; 4],
                            [x, 0., 0., 1.], [0.; 4], [0., 0., 0., 1.],
                        ]);
                        super::gesture_time::TIME.set(stamp as f64 / 1000.);
                        for _ in 0..2 {
                            ordinary_update(&mut s, scale * ms as f64 / 1000., &p, &p,
                                [x, 0., 0., 1.], [0., 0., 1., 0.], [0.; 3]).unwrap();
                        }
                        j += 1;
                    };
                    for _ in 0..110 { tick(-0.44); }
                    for pass in 1..=6 {
                        let sign = if pass % 2 == 1 { 1. } else { -1. };
                        if pass != 3 { tick(sign * 0.05); } // one observed return spans the whole arc
                        if duplicate && pass == 1 {
                            tick(sign * 0.05);
                            assert_eq!(HITS.get(), 0, "repeated position alone confirmed a hit");
                        }
                        for _ in 0..5 { tick(sign * 0.44); }
                        assert_eq!(HITS.get(), pass, "{scale}, {ms} ms, mirror {mirror}");
                    }
                }
            }
        }
    }
    #[test]
    fn sparse_first_cut_waits_for_follow_through() {
        for scale in [1., 0.22, 0.15, 0.4] {
            for (next, lateral, serial, delay, expected) in [
                (0.40, 0., 1., 1, 1),
                (0.375, 0., 1., 1, 0),
                (-0.40, 0., 1., 1, 0),
                (0.375, 0.12, 1., 1, 0),
                (0.40, 0., 2., 1, 0),
                (0.40, 0., 1., 4, 0),
                (0.40, 0., 1., 2, 0),   // too little follow-through after a repeat
                (0.475, 0., 1., 2, 1),  // clear movement after one repeat
                (0.475, 0., 1., 3, 0),  // two repeats exhaust the grace period
                (-0.40, 0., 1., 2, 0),  // repeated tracking spike and snap back
            ] {
                super::blade::reset();
                HITS.set(0);
                let p = Handle::npc();
                let mut s = State::default();
                let mut tick = |j: i32, x: f32, y: f32, origin: f32| {
                    INPUT.set([
                        [(j * 22) as f32, j as f32, 0., 0.], [0.; 4],
                        [x, y, 0., origin], [0.; 4], [0., 0., 0., 1.],
                    ]);
                    for _ in 0..3 {
                        super::gesture_time::TIME.set(j as f64 * 0.022);
                        ordinary_update(&mut s, scale * 0.022, &p, &p,
                            [x, 0., y, 1.], [0., 0., 1., 0.], [0.; 3]).unwrap();
                    }
                };
                for j in 0..=50 { tick(j, -0.40, 0., 1.); }
                tick(51, 0.375, 0., 1.);
                assert_eq!(HITS.get(), 0);
                for j in 1..delay {
                    tick(51+j, 0.375, 0., 1.);
                    assert_eq!(HITS.get(), 0);
                }
                tick(51+delay, next, lateral, serial);
                tick(52+delay, next, lateral, serial);
                assert_eq!(HITS.get(), expected, "next {next}, lateral {lateral}, serial {serial}, delay {delay}");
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
