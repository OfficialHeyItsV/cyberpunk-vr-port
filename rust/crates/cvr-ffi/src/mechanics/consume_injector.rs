// Healing injector only. The kit syringe keeps its original contact action.
// A stable capsule number identifies the body part even when an adjacent
// part becomes nearer. Distances, positions and rotations are in rig space.
#[derive(Clone, Copy)]
struct InjectionSite {
    part: usize,
    bone: i32,
    wrist: i32,
    a: V3,
    b: V3,
    tip: V3,
    axis: V3,
    gap: f64,
    facing: f64,
}
impl InjectionSite {
    fn at(self, t: f64) -> V3 {
        add(self.a, mul(sub(self.b, self.a), t))
    }
    fn frame(self) -> Option<Q> {
        (0..2048)
            .contains(&self.bone)
            .then(|| super::reload_core::bone_rot(self.bone))
            .flatten()
            .filter(valid_rotation)
    }
    fn sense(self) -> (f64, f64) {
        (self.gap, self.facing)
    }
}
fn valid_rotation(q: &Q) -> bool {
    (0.97..=1.03).contains(&q.iter().map(|a| a * a).sum::<f64>())
}
fn inverse_rotation(q: Q) -> Q {
    [-q[0], -q[1], -q[2], q[3]]
}
fn tracked_point(x: [f32; 4]) -> Option<V3> {
    let p = f3(x);
    (x[3] > 0.5 && sp::dot(p, p) < 16.).then_some(p)
}

#[derive(Clone, Copy)]
struct Pierce {
    part: usize,
    bone: i32,
    t: f64,
    rotate: bool,
    wrist_offset: V3,
    wrist_rot: Q,
    controller_offset: V3,
    pulling_since: Option<f64>,
    axis: V3,
    pose: (V3, Q),
    ready: bool,
    dosed: bool,
    down: bool,
}
impl Pierce {
    fn new(site: InjectionSite, raw: V3, trig: f64) -> Option<Self> {
        use super::reload_core as rc;
        if !(0..2048).contains(&site.wrist) {
            return None;
        }
        let wrist = tracked_point(rc::bone_pos(site.wrist)?)?;
        let rot = rc::bone_rot(site.wrist).filter(valid_rotation)?;
        let line = sub(site.b, site.a);
        let t =
            (sp::dot(sub(site.tip, site.a), line) / sp::dot(line, line).max(1e-9)).clamp(0., 1.);
        let centre = site.at(t);
        let frame = site.frame();
        let inv = inverse_rotation(frame.unwrap_or([0., 0., 0., 1.]));
        // Correct overshoot on fast approaches. Keep the end buried by 7 mm.
        let inward = sp::norm(sub(centre, site.tip));
        let seated = add(wrist, mul(inward, site.gap + 0.007));
        if super::belt::dist(raw, seated) > 0.24 {
            return None;
        }
        Some(Self {
            part: site.part,
            bone: site.bone,
            t,
            rotate: frame.is_some(),
            wrist_offset: qrot(inv, sub(seated, centre)),
            wrist_rot: con::qmul(inv, rot),
            controller_offset: qrot(inv, sub(raw, centre)),
            pulling_since: None,
            axis: qrot(inv, site.axis),
            pose: (seated, rot),
            ready: trig < FREE,
            dosed: false,
            down: false,
        })
    }

    // Pulling away is measured with the unrestrained controller, never
    // the pinned hand. A lateral escape avoids trapping the wrist.
    fn follow(&mut self, site: InjectionSite, raw: V3, clock: f64) -> bool {
        if self.part != site.part || self.bone != site.bone {
            return false;
        }
        let frame = if self.rotate {
            let Some(q) = site.frame() else { return false };
            q
        } else {
            [0., 0., 0., 1.]
        };
        let centre = site.at(self.t);
        let delta = sub(
            qrot(inverse_rotation(frame), sub(raw, centre)),
            self.controller_offset,
        );
        let axial = sp::dot(delta, self.axis);
        let lateral = sub(delta, mul(self.axis, axial));
        // Resisting the pull is independent of the animated wrist. Allow a
        // deep approach and lateral drift during the press, then require
        // a deliberate withdrawal. Always release a lost or runaway pose.
        if !keep_injector_seated(axial, sp::dot(lateral,lateral), self.dosed,
            clock, &mut self.pulling_since) { return false; }
        self.pose = (
            add(centre, qrot(frame, self.wrist_offset)),
            con::qmul(frame, self.wrist_rot),
        );
        true
    }
    fn button(&mut self, trig: f64) -> bool {
        if trig < FREE {
            self.down = false;
            self.ready = true;
        }
        if trig >= ARM && std::mem::take(&mut self.ready) && !self.dosed {
            self.down = true;
            return true;
        }
        false
    }
}

fn keep_injector_seated(axial: f64, side_sq: f64, dosed: bool, now: f64, pulling: &mut Option<f64>) -> bool {
    if !axial.is_finite() || !side_sq.is_finite() || !now.is_finite()
        || axial < -0.235 || axial > 0.32 || side_sq > 0.275*0.275 {
        return false;
    }
    let withdrawal = if dosed { 0.105 } else { 0.145 };
    if axial < -withdrawal || axial > 0.245 || side_sq > 0.195*0.195 {
        return now - *pulling.get_or_insert(now) < 0.050;
    }
    *pulling = None;
    true
}

#[test]
fn injector_resists_wrist_drift_and_withdraws_after_dosing() {
    let mut t = None;
    for i in 0..80 {
        assert!(keep_injector_seated(-0.11,0.14*0.14,false,i as f64*0.01,&mut t));
    }
    assert!(keep_injector_seated(-0.17,0.,false,1.,&mut t));
    assert!(keep_injector_seated(-0.03,0.,false,1.03,&mut t));
    assert!(keep_injector_seated(-0.12,0.,true,1.20,&mut t));
    assert!(!keep_injector_seated(-0.12,0.,true,1.27,&mut t));
    assert!(!keep_injector_seated(0.,0.1,false,1.28,&mut t));
    assert!(!keep_injector_seated(f64::NAN,0.,false,1.30,&mut t));
}

// The four fingers keep their fitted barrel contact. Only the thumb moves
// from just above the rear button to its face. Left and right hand XYZ/W.
const INJECTOR_THUMB: [[[[i16; 4]; 3]; 2]; 2] = [
    [
        [
            [-9880, -2619, 2916, 30995],
            [0, 0, 1359, 32739],
            [0, 0, -6181, 32179],
        ],
        [
            [-9981, -1675, 3149, 31005],
            [0, 0, 344, 32765],
            [0, 0, -9683, 31304],
        ],
    ],
    [
        [
            [-10490, -2085, 3860, 30731],
            [0, 0, 763, 32758],
            [0, 0, -9185, 31453],
        ],
        [
            [-10545, -1136, 3980, 30746],
            [0, 0, -297, 32766],
            [0, 0, -11758, 30585],
        ],
    ],
];
fn injector_thumb(side: usize, press: f64) {
    if let Some(f) = hand_fit(&INJECTOR, 0, 0, side, false) {
        let mut joints = f.joints;
        let [a, b] = INJECTOR_THUMB[side];
        for i in 0..3 {
            let q = [0, 1, 2, 3]
                .map(|k| f64::from(a[i][k]) * (1. - press) + f64::from(b[i][k]) * press);
            let scale = 32767. / q.iter().map(|v| v * v).sum::<f64>().sqrt();
            joints[i] = q.map(|v| (v * scale).round() as i16);
        }
        apply_fit(
            side,
            &HandFit {
                centre: f.centre,
                offset: f.offset,
                axes: f.axes,
                mirror: f.mirror,
                joints,
            },
        );
    }
}
fn clear_injector(h: &mut Held, side: usize) {
    if h.contact.press > 0. {
        injector_thumb(side, 0.);
    }
    h.contact = Contact::default();
}
fn injection_input(
    h: &mut Held,
    pl: &Handle,
    side: usize,
    trig: f64,
    wp: V3,
    wq: Q,
    clock: f64,
    cue: &mut Cue,
) -> bool {
    let tip = add(wp, qrot(wq, TIP));
    let locked = h.contact.pin.map(|p| p.part);
    let site = skin_site(pl, side, tip, qrot(wq, [0., 0., -1.]), locked);
    let raw = super::reload_core::raw_hand(side).and_then(tracked_point);
    let (Some(site), Some(raw)) = (site, raw) else {
        clear_injector(h, side);
        *cue = Cue::default();
        return false;
    };
    if let Some(pin) = h.contact.pin.as_mut() {
        if !pin.follow(site, raw, clock) {
            clear_injector(h, side);
            // A brisk pull may already have cleared the 5 cm rearm distance.
            let _ = h.contact.step(Some(site.sense()));
            pulse(side, 0.83, 52);
            return false;
        }
        let activate = pin.button(trig);
        if activate {
            h.contact.pressed_until = clock + 0.105;
        }
        let goal = if pin.down || clock < h.contact.pressed_until {
            1.
        } else {
            0.
        };
        let dt = (clock - h.contact.last).clamp(0., 0.06);
        h.contact.last = clock;
        let p = h.contact.press;
        let next = p + (goal - p).clamp(-dt / 0.075, dt / 0.045);
        if (p - next).abs() > 1e-6 {
            h.contact.press = next;
            injector_thumb(side, next);
        }
        return activate;
    }
    let sample = Some(site.sense());
    if super::melee::melee_trace_on() && (clock - h.contact.last).abs() > 0.058 {
        h.contact.last = clock;
        cvr_host::log!("[injector] side={side} part={} gap={:.3} facing={:.2} clear={}\n",
            site.part, site.gap, site.facing, h.contact.clear);
    }
    if h.contact.approach(sample, true) {
        if let Some(pin) = Pierce::new(site, raw, trig) {
            if super::melee::melee_trace_on() {
                cvr_host::log!("[injector] seated side={side} part={} gap={:.3}\n", site.part, site.gap);
            }
            h.contact.pin = Some(pin);
            h.contact.last = clock;
            *cue = Cue(Some(h.glass.id));
            pulse(side, 0.98, 72);
            return false;
        }
    }
    cue.skin(h.glass.id, side, sample);
    false
}
