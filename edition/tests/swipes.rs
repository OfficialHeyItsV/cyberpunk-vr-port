#![allow(dead_code, unused_variables)]
#[path = "/*GEOMETRY*/"]
mod geometry;
mod mechanics {
    mod gesture_time {
        thread_local! { pub static TIME: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) }; }
        pub fn now() -> f64 {
            TIME.get()
        }
        pub fn in_window(t: f64, limit: f64) -> bool {
            (0.0..=limit).contains(&t)
        }
    }
    mod melee_force {
        use super::blade::*;
        pub fn fast_enough(v: f64) -> bool {
            v >= 2.0
        }
        pub fn downed(_: &Handle) -> Option<()> {
            None
        }
        pub fn corpse(_: &Handle) -> bool {
            false
        }
        pub fn touch_body(_: &Handle, _: V4, _: V4, _: f64, _: &Handle) {}
        pub fn struck_corpse(_: &Handle, _: &Handle, _: &Handle) {}
        pub fn note_downed(_: ()) {}
        pub fn corpse_missed(_: &str) {}
    }
    mod belt {
        pub fn shared(_: i32) -> f32 {
            0.0
        }
    }
    mod blade {
        use crate::geometry as geo;
        use std::{
            cell::{Cell, RefCell},
            rc::Rc,
        };
        #[path = "/*SWIPE*/"]
        mod swipe;
        pub(super) type V4 = [f32; 4];
        type V3 = [f32; 3];
        type Swing = ();
        mod cut {
            pub struct CutShape;
        }
        mod cvr_host {
            macro_rules! log {($($t:tt)*)=>{eprint!($($t)*)}}
            pub(super) use log;
        }
        #[derive(Clone, Default)]
        pub(super) struct Handle {
            instance: *mut u8,
        }
        impl Handle {
            fn null() -> Self {
                Self::default()
            }
            fn npc() -> Self {
                Self {
                    instance: std::ptr::dangling_mut(),
                }
            }
            fn is_null(&self) -> bool {
                self.instance.is_null()
            }
            fn lock(&self) -> Self {
                self.clone()
            }
            fn from_handle(other: &Self) -> Self {
                other.clone()
            }
        }
        type WeakHandle = Handle;
        enum A<'a> {
            H(&'a Handle),
        }
        struct CName(u64);
        impl CName {
            fn hashed(_: &str) -> Self {
                Self(0)
            }
        }
        fn sb(_: &str, _: &str, _: &[A]) -> bool {
            false
        }
        fn b(_: &Handle, s: &str) -> bool {
            s != "IsDead"
        }
        mod r {
            pub fn is_a(h: &super::Handle, _: &str) -> bool {
                !h.is_null()
            }
        }
        mod rpg {
            pub fn behind(_: &super::Handle, _: &super::Handle) -> bool {
                false
            }
        }
        fn v4_of(_: &Handle, _: &str) -> V4 {
            [1., 0., 0., 0.]
        }
        fn lock() {}
        fn confirmed_serial(_: &Handle) -> u32 {
            0
        }
        fn entry_blocked(_: &Handle) -> bool {
            BLOCKED.get()
        }
        fn allowed(_: &Handle, _: &Handle) -> bool {
            true
        }
        fn no_dismember(_: &Handle) -> bool {
            true
        }
        fn sword(_: &Handle) -> bool {
            true
        }
        fn neck_configured(_: &Handle) -> bool {
            false
        }
        fn service_port(_: &Handle) -> V4 {
            ZERO
        }
        fn hand_side(_: &Handle) -> i32 {
            1
        }
        fn eid(h: &Handle) -> u64 {
            h.instance as u64
        }
        fn queries() -> Handle {
            Handle::npc()
        }
        fn hit_representation(h: &Handle) -> Handle {
            h.clone()
        }
        #[derive(Default)]
        struct State {
            touch: Handle,
            attempt: Option<Sh<Impact>>,
            last_probe: Option<Sh<Impact>>,
            sweep_sample: V4,
        }
        thread_local! {
            static STATE:Sh<State>=sh(State::default());
            static BLOCKED:Cell<bool>=const{Cell::new(false)};
            static ASYNC:Cell<bool>=const{Cell::new(false)};
            static STATION:Cell<f32>=const{Cell::new(0.45)};
        }
        fn weapon(_: &Handle) -> Sh<State> {
            STATE.with(Clone::clone)
        }
        fn reset() {
            STATE.with(|s| *s.borrow_mut() = State::default());
            BLOCKED.set(false);
            ASYNC.set(false);
            STATION.set(0.45);
        }
        #[derive(Clone, Copy)]
        pub(super) struct Trace;
        impl Trace {
            fn zeroed() -> Self {
                Self
            }
            fn entity(&self) -> Handle {
                Handle::npc()
            }
            fn position(&self) -> V4 {
                [0., 0., STATION.get(), 1.]
            }
            fn normal(&self) -> V4 {
                [-1., 0., 0., 0.]
            }
        }
        // Test double for scene queries. An origin inside the target has no entry ray.
        fn raycast(_: &Handle, a: &V4, b: &V4, _: &str, _: bool, _: &mut Trace) -> bool {
            let t = (-a[0] / (b[0] - a[0])).clamp(0., 1.);
            let p = lerp(a, b, t);
            a[0].abs() > 0.06 && p[0].abs() <= 0.06 && (p[2] - STATION.get()).abs() < 0.055
        }
        mod bn {
            use super::*;
            pub fn slot_frame(_: *mut (), _: u64) -> Option<()> {
                None
            }
            pub fn swept_contact(_: *mut (), ends: &[V3; 4], grip: Option<&V3>) -> V4 {
                let [a, b, c, d] = *ends;
                let hit = |a, b, c, d| geo::sweep_capsule(a, b, c, d, &[0., 0., STATION.get()], &[0., 1., 0.], 0.06, 0.075);
                let first = hit(&a, &b, &c, &d);
                if first.depth <= 0. {
                    return ZERO;
                }
                let clear = grip.is_some() && hit(&c, &d, &c, &d).depth <= 0.;
                [first.time, first.fraction, first.depth, if clear { 2. } else { 1. }]
            }
        }
        mod melee {
            use super::*;
            pub fn begin_swing(_: &Handle, _: &Handle, _: i32, _: bool, _: f64) -> bool {
                true
            }
            pub fn ordinary_contact(pl: &Handle, w: &Handle, _: &Handle, _: &V4, _: &V4, _: bool, hit: Option<Sh<Impact>>) -> i32 {
                let h = hit.unwrap();
                assert!(can_claim_entry(w, &h.borrow(), pl));
                if !ASYNC.get() {
                    claim(&h)
                }
                1
            }
        }
        fn claim(h: &Sh<Impact>) {
            let mut i = h.borrow_mut();
            i.claimed = true;
            let mut e = i.entry.as_ref().unwrap().borrow_mut();
            assert!(!e.claimed && !e.expired);
            e.claimed = true;
        }
        /*PRODUCTION*/
        fn step(t: f64, from: f32, to: f32, hand: f32, active: bool) -> i32 {
            super::gesture_time::TIME.set(t);
            let w = Handle::npc();
            let grip = |x| [x, 0., 0., 1.];
            let end = |x| [x, 0., swipe::KATANA_TIP[2], 1.];
            sweep(
                &w,
                &w,
                &grip(from),
                &end(from),
                &grip(to),
                &end(to),
                !active,
                true,
                [hand, 0., 0., 0.],
                false,
                4.,
            )
        }
        #[test]
        fn crossings_at_base_middle_and_tip() {
            for station in [0.035, 0.24, 0.46, 0.7, 0.91] {
                reset();
                STATION.set(station);
                let mut x = -0.16;
                for i in 0..15 {
                    assert_eq!(step(i as f64 * 0.065, x, -x, -2. * x, true), 1);
                    x = -x;
                }
            }
            reset();
            STATION.set(1.02);
            assert_eq!(step(0., -0.16, 0.16, 0.32, true), 0);
        }
        #[test]
        fn return_from_inside_without_a_new_entry_ray() {
            reset();
            assert_eq!(step(0., -0.10, 0.01, 0.11, true), 1);
            assert_eq!(step(0.03, 0.01, 0.035, 0.025, true), 0);
            assert_eq!(step(0.06, 0.035, 0.005, -0.030, true), 0);
            assert_eq!(step(0.071, 0.005, -0.025, -0.030, true), 1);
            assert_eq!(step(0.082, -0.025, -0.10, -0.075, true), 0);
            assert_eq!(step(0.14, -0.10, 0.12, 0.22, true), 1);
        }
        #[test]
        fn no_hit_for_holds_tracking_noise_passive_or_lodged() {
            reset();
            assert_eq!(step(0., -0.12, 0., 0.12, true), 1);
            for i in 1..100 {
                let d = if i % 2 == 0 { 0.003 } else { -0.003 };
                assert_eq!(step(i as f64 * 0.012, 0., d, d, true), 0);
            }
            assert_eq!(step(1.5, 0., -0.09, -0.09, false), 0);
            BLOCKED.set(true);
            assert_eq!(step(1.6, -0.09, 0.09, 0.18, true), 0);
        }
        #[test]
        fn late_copy_once_even_if_second_crossing_finishes_first() {
            reset();
            ASYNC.set(true);
            let w = Handle::npc();
            assert_eq!(step(0., -0.14, 0.14, 0.28, true), 1);
            let first = weapon(&w).borrow().attempt.clone().unwrap();
            assert_eq!(step(0.07, 0.14, -0.14, -0.28, true), 1);
            claim(weapon(&w).borrow().attempt.as_ref().unwrap());
            super::gesture_time::TIME.set(0.15);
            assert!(can_claim_entry(&w, &first.borrow(), &w));
            claim(&first);
            assert!(!can_claim_entry(&w, &first.borrow(), &w));
        }
        #[test]
        fn sampled_swipes_through_multiple_frames() {
            for hz in [45, 60, 72, 90, 120, 144] {
                for duration in [0.065, 0.090, 0.12] {
                    let count = (duration * hz as f64).round() as usize;
                    reset();
                    let mut x = -0.13;
                    for pass in 0..10 {
                        let mut hits = 0;
                        let origin = x;
                        for j in 1..=count {
                            let to = origin * (1.0 - 2.0 * j as f32 / count as f32);
                            hits += step((pass * count + j) as f64 / hz as f64, x, to, to - x, true);
                            x = to;
                        }
                        assert_eq!(hits, 1, "{hz} Hz, {duration}s, pass {pass}");
                    }
                }
            }
        }
        #[test]
        fn callback_window_expires_and_jumps_cannot_rearm() {
            reset();
            ASYNC.set(true);
            let w = Handle::npc();
            assert_eq!(step(0., -0.14, 0.14, 0.28, true), 1);
            let first = weapon(&w).borrow().attempt.clone().unwrap();
            assert_eq!(step(0.07, 0.14, -0.14, -0.28, true), 1);
            super::gesture_time::TIME.set(0.21);
            assert!(!can_claim_entry(&w, &first.borrow(), &w));
            let mut turn = swipe::Turn::begin([0.2, 0., 0., 0.], 0.);
            assert!(!turn.returned([-0.5, 0., 0., 0.], 0.1));
            assert!(!turn.returned([-0.1, 0., 0., 0.], 0.2));
        }
        #[test]
        fn repeated_input_at_entry_and_backhand_return() {
            reset();
            assert!(swipe::short_motion(0.0, -0.1, 0.1, true));
            assert_eq!(step(0.0, -0.11, 0.03, 0.0, true), 1);
            assert_eq!(step(0.06, 0.03, -0.04, 0.0, true), 0);
            assert_eq!(step(0.08, -0.04, -0.11, -0.07, true), 1);
        }
        #[test]
        fn alignment_at_multiple_angles() {
            for degrees in [0f32, 25., 45., 60., 75., 85., 90., 125.] {
                let m = degrees.to_radians();
                let input = geo::ContactInput {
                    blade_start: [0., 0., 0.],
                    blade_end: [0., 0., 0.91],
                    motion_end: [m.cos() * 0.16, m.sin() * 0.16, 0.],
                    edge_direction: [1., 0., 0.],
                    ..Default::default()
                };
                let metrics = geo::evaluate_capsule(&input, &[0., 0., 0.48], &[0., 1., 0.], 0.10, 0.15);
                assert!(metrics.valid);
                assert_eq!(metrics.edge_alignment >= swipe::edge_min(true), degrees <= 75.);
                assert_eq!(swipe::aligned(m.cos(), 1., swipe::EDGE), degrees <= 75.);
                assert_eq!(swipe::short_motion(0., m.cos() as f64, 1., true), degrees <= 75.);
            }
            assert_eq!(swipe::edge_min(false), 0.96);
        }
    }
}
