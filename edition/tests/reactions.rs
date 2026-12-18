// Model the engine boundary. Real gesture, zone, force and animation code is inserted by swipes.py.
mod menu_rt {
    pub fn ev(_: &str, zone: &str) -> f64 {
        [
            "ArmLeft",
            "ArmRight",
            "LegLeft",
            "LegRight",
            "Head",
            "Chest",
            "HandLeft",
            "HandRight",
        ]
        .iter()
        .position(|k| *k == zone)
        .unwrap() as f64
    }
}
mod belt {
    pub fn m<T: From<[f32; 4]>>(_: &super::blade::Handle, name: &str, _: &[()]) -> Result<T, ()> {
        Ok(T::from(if name == "GetWorldPosition" {
            [10., 2., 0., 1.]
        } else {
            [0., 0., 0., 1.]
        }))
    }
    pub fn shared(_: i32) -> f32 {
        0.
    }
}
mod force_settings {
    /*FORCE_MATH*/

    #[test]
    fn speed_curve_and_impulse() {
        for kind in ["Wea_Knife","Wea_ShortBlade","Wea_Machete","Wea_Sword","Wea_LongBlade","Wea_Axe","Wea_Chainsword",
            "Wea_OneHandedClub","Wea_TwoHandedClub","Wea_Hammer","Wea_Melee","Wea_Fists","Cyb_StrongArms","Cyb_MantisBlades","Cyb_NanoWires"] {
            for full in [3.,5.,8.] {
                let reference = if kind == "Cyb_StrongArms" { full * (4./6.) } else { full };
                for n in 1..=300 {
                    let v = n as f64 / 10.;
                    let f = force(v,weight(kind),false);
                    assert!((swing_factor(kind,v,full) * reference - v).abs()<1e-8);
                    assert!((kill_impulse(f,0.25) - v * weight(kind) * 0.5).abs()<1e-8);
                    for part in 0..6 {
                        let (distance,onset)=linear_recoil(f,4.5,part,1.);
                        let limit=flinch_reach(10.,4.5,part,1.);
                        assert!(distance<=limit && onset>=1.);
                        assert!((distance*onset - limit*0.7*f/4.5).abs()<1e-8);
                        assert!((recoil_curve(FLINCH_PEAK,onset)-1.).abs()<1e-8);
                        assert_eq!(recoil_curve(FLINCH_SECS,onset),0.);
                    }
                }
            }
            assert_eq!(swing_factor(kind,f64::NAN,5.),0.);
            assert_eq!(swing_factor(kind,100.,5.),swing_factor(kind,30.,5.));
        }
        for k in ["Wea_Katana",""] {
            for v in [0.,3.,5.,8.,12.,30.] {
                assert_eq!(swing_factor(k,v,5.), damage_factor(v,5.));
            }
        }
    }

    pub fn flinch_on() -> bool {
        super::fake_rig::ON.get()
    }
    pub fn flinch_scale() -> f32 {
        1.
    }
    pub fn stagger_force() -> f32 {
        STAGGER_DEFAULT
    }
    pub fn publish_flinch(_: &str, _: f32) {}
    pub const PART_NAMES: [&str; 6] = ["left arm", "right arm", "left leg", "right leg", "head", "chest"];
}
mod fake_rig {
    use std::cell::{Cell, RefCell};
    thread_local! {
        pub static GOING_DOWN: Cell<bool>=const{Cell::new(false)};
        pub static ON: Cell<bool>=const{Cell::new(true)};
        pub static FREE: Cell<i32>=const{Cell::new(1)};
        pub static CALLS: RefCell<Vec<(i32,i32,[f32;4])>>=const{RefCell::new(Vec::new())};
    }
    pub fn strike(side: i32, part: i32, target: &[f32; 4]) -> f32 {
        if FREE.get() != side {
            return -1.;
        }
        CALLS.with(|v| v.borrow_mut().push((side, part, *target)));
        0.
    }
}
mod melee_flinch {
    use super::{blade::Handle, force_settings as mf, menu_rt as r};
    use std::sync::Mutex;
    mod cvr_host {
        macro_rules! log {
            ($($t:tt)*) => {{}};
        }
        pub(super) use log;
        pub(super) use log as vlog;
    }
    /*FLINCH*/
}
#[test]
fn confirmed_contact_displacement_and_release() {
    use super::mechanics::{blade::*, fake_rig::*, gesture_time::TIME, melee_flinch as f, melee_force::confirmed_blade};
    let who = Handle::npc();
    let enter = [10., 2., 1.7, 1.];
    let mut impact = Impact {
        contact_point: enter,
        contact_speed: 2.1,
        sweep_from: [9.85, 2., 1.7, 1.],
        sweep_to: [10.3, 2., 1.7, 1.],
        ..Default::default()
    };
    let hit = |p: &Impact, zone: f64| confirmed_blade(&who, &who, 1, zone, enter, p);
    let latest = || CALLS.with(|v| *v.borrow().last().unwrap());
    ON.set(false);
    hit(&impact, 4.);
    assert!(CALLS.with(|v| v.borrow().is_empty()));
    ON.set(true);
    for (zone, part) in [0, 1, 2, 3, 4, 5, 0, 1].iter().enumerate() {
        TIME.set(1.);
        impact.contact_speed = 2.1;
        hit(&impact, zone as f64);
        let (side, k, pos) = latest();
        assert_eq!((side, k), (1, *part));
        assert!(pos[0] > 0. && pos[0] < 0.08 && (pos[2] - 1.7).abs() < 1e-5);
        TIME.set(1.06);
        f::tick();
        let soft = latest().2[0];
        impact.contact_speed = 23.;
        hit(&impact, zone as f64);
        TIME.set(1.12);
        f::tick();
        let hard = latest().2[0];
        assert!(hard > soft && hard <= 0.201);
        TIME.set(1.7);
        f::tick();
        assert!(!f::busy(1));
        assert_eq!(latest().2[3], 0.);
    }
    FREE.set(0);
    std::mem::swap(&mut impact.sweep_from, &mut impact.sweep_to);
    hit(&impact, 4.);
    assert!(latest().2[0] < 0. && f::busy(0));
    GOING_DOWN.set(true);
    f::tick();
    assert!(!f::busy(0));
    let count = CALLS.with(|v| v.borrow().len());
    hit(&impact, 2.);
    assert_eq!(count, CALLS.with(|v| v.borrow().len()));
    GOING_DOWN.set(false);
    FREE.set(-1);
    hit(&impact, 5.);
    assert!(!f::busy(0) && !f::busy(1));
}
