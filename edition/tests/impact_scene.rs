extern crate self as cvr_rig;
pub mod vrik {
    pub mod physhands {
        pub mod loose {
            use std::sync::{atomic::AtomicBool, Mutex};
            pub static TRACK_DROPS: AtomicBool = AtomicBool::new(false);
            #[derive(Default, Clone)]
            pub struct LooseFrame {
                pub time: f64,
                pub bounds: Vec<Bounds>,
            }
            #[derive(Clone)]
            pub struct Bounds {
                pub centre: [f64; 3],
                pub half: [f64; 3],
                pub key: (u64, u64),
            }
            pub static FRAME: Mutex<LooseFrame> = Mutex::new(LooseFrame {
                time: 0.,
                bounds: vec![],
            });
            pub fn read_drop_frame(last: f64, out: &mut LooseFrame) -> bool {
                let s = FRAME.lock().unwrap();
                if s.time <= last {
                    return false;
                }
                out.clone_from(&s);
                true
            }
        }
    }
}
mod mechanics {
    use crate::vrik::physhands::loose::*;
    use std::sync::Mutex;
    type V3 = [f64; 3];
    type Q = [f64; 4];
    /*math*/
    #[derive(Default)]
    struct Rays(bool);
    impl Rays {
        fn ray_first_hard(&mut self, _: &(), _: V3, _: V3) -> Option<()> {
            self.0.then_some(())
        }
    }
    #[derive(Default)]
    struct Toss {
        live: Vec<Flying>,
        clock: f64,
        impacts: impacts::Motion,
        rays: Rays,
        cfg: (),
    }
    struct Body {
        half: V3,
        inertia: f64,
    }
    struct Flying {
        empty: bool,
        settled: bool,
        rest: Option<f64>,
        rest_at: Option<f64>,
        t: f64,
        touch: f64,
        v: V3,
        w: V3,
        c: V3,
        q: Q,
        id: u64,
        def: Body,
        floor: Option<()>,
        struck_until: f64,
    }
    #[path = "/*source*/"]
    mod impacts;
    const ZERO: V3 = [0.; 3];
    const Y: V3 = [0., 1., 0.];
    fn can(y: f64) -> Flying {
        Flying {
            empty: true,
            settled: true,
            rest: Some(2.),
            rest_at: Some(4.),
            t: 6.,
            touch: 1.,
            v: [0.1; 3],
            w: [0.1; 3],
            c: [0., y, 0.],
            q: [0., 0., 0., 1.],
            id: 87,
            def: Body {
                half: [0.033, 0.033, 0.061],
                inertia: 0.0016,
            },
            floor: Some(()),
            struck_until: 0.,
        }
    }
    fn scene() -> Toss {
        impacts::watch(false);
        impacts::watch(true);
        *FRAME.lock().unwrap() = LooseFrame::default();
        Toss {
            clock: 7.,
            live: vec![can(2.)],
            ..Default::default()
        }
    }
    fn fire(s: &mut Toss, from: V3) {
        impacts::shot(from, Y);
        s.contacts(0.016, false);
    }
    #[test]
    fn empty_can_wakes_spins_and_keeps_identity() {
        let mut s = scene();
        fire(&mut s, [0.023, 0., 0.04]);
        let b = &s.live[0];
        assert_eq!(b.id, 87);
        assert!(!b.settled && b.rest.is_none() && b.rest_at.is_none() && b.floor.is_none());
        assert_eq!(b.t, 0.);
        assert!(b.v[1] > 3. && b.v[2] > 0. && b.w[0] < 0. && b.w[2] > 0.);
        let mut full = scene();
        full.live[0].empty = false;
        fire(&mut full, ZERO);
        assert!(full.live[0].v[1] < b.v[1]);
    }
    #[test]
    fn rotation_changes_hit_extent_and_misses_stay_asleep() {
        let mut s = scene();
        fire(&mut s, [0.049, 0., 0.]);
        fire(&mut s, [0., 2.3, 0.]);
        assert!(s.live[0].settled);
        let t = 0.5_f64.sqrt();
        s.live[0].q = [0., t, 0., t];
        fire(&mut s, [0.049, 0., 0.]);
        assert!(!s.live[0].settled);
    }
    #[test]
    fn wall_and_nearest_target_occlude_and_lids_do_not() {
        let mut s = scene();
        let mut lid = can(0.5);
        lid.def.half = ZERO;
        s.live.extend([can(1.), lid]);
        s.rays.0 = true;
        fire(&mut s, ZERO);
        assert!(s.live.iter().all(|b| b.settled));
        s.rays.0 = false;
        fire(&mut s, ZERO);
        assert!(s.live[0].settled && !s.live[1].settled && s.live[2].settled);
    }
    #[test]
    fn paused_reclaimed_and_invalid_shots_cannot_transfer_to_new_drops() {
        let mut s = scene();
        impacts::shot(ZERO, Y);
        s.contacts(0.02, true);
        s.contacts(0.02, false);
        assert!(s.live[0].settled);
        impacts::shot(ZERO, Y);
        s.live.clear();
        s.check_targets();
        assert!(!impacts::has_drops());
        impacts::watch(true);
        s.live.push(can(1.));
        impacts::shot(ZERO, ZERO);
        impacts::shot(ZERO, [f64::NAN; 3]);
        fire(&mut s, [f64::INFINITY; 3]);
        assert!(s.live[0].settled);
    }
    #[test]
    fn fast_throws_push_lighter_empties_and_transfer_momentum_once() {
        for hz in [20., 30., 45., 60., 72., 90., 120., 144., 240.] {
            let mut s = scene();
            let mut moving = can(2. - 0.06 - 6. / hz);
            moving.empty = false;
            moving.v = [0., 12., 0.];
            moving.settled = false;
            moving.rest = None;
            s.live.push(moving);
            s.contacts(1. / hz, false);
            let v = s.live[0].v[1];
            assert!(v > 8. && s.live[1].v[1] < 12., "{hz} {v}");
            s.contacts(1. / hz, false);
            assert_eq!(s.live[0].v[1], v);
        }
    }
    fn sample(s: &mut Toss, t: f64, y: f64, key: u64) {
        *FRAME.lock().unwrap() = LooseFrame {
            time: t,
            bounds: vec![Bounds {
                key: (key, 99),
                centre: [0., y, 0.],
                half: [0.04; 3],
            }],
        };
        s.contacts(0.02, false);
    }
    #[test]
    fn physics_sweep_survives_tunnelling_rejects_reuse_teleports_and_stalls() {
        let mut s = scene();
        sample(&mut s, 1., 1.8, 1);
        sample(&mut s, 1.02, 2.2, 2);
        sample(&mut s, 1.021, 1.8, 2);
        sample(&mut s, 1.3, 2.2, 2);
        assert!(s.live[0].settled);
        sample(&mut s, 1.32, 1.8, 2);
        assert!(s.live[0].v[1] < -1.);
        assert!(!s.live[0].settled);
    }
    #[test]
    fn automatic_fire_keeps_velocity_and_rotation_finite_and_bounded() {
        let mut s = scene();
        for _ in 0..1000 {
            impacts::shot([0.03, 0., 0.05], Y);
        }
        s.contacts(0.02, false);
        assert!(len3(s.live[0].v) <= MAX_V + 1e-9 && len3(s.live[0].w) <= MAX_W + 1e-9);
    }
}
