//! Smoke toss for the 2.50 edition.
//!
//! THE GESTURE. The trigger of the hand holding the cigarette, pressed past ARM and let go below FREE; the grip of the
//! hand holding the lighter, squeezed and let go. A pulse on the press, a lighter tick as it leaves the hand. Every throw
//! wants a fresh press: a trigger or a grip already held when the prop came into that hand does nothing until it has
//! been let go once. None of it while V drives (the triggers are the throttle and the brake there), in a menu, the world
//! map or a pause, for a hand on the steering wheel (shared slot [163]: that grip is the wheel's), or for a trigger
//! pressed at the mouth (smoke.rs's mouth_tick says which: that press puts the cigarette in or takes it out). A throw
//! armed and then overtaken by one of those, or by the prop leaving the hand any other way (a weapon drawn, the
//! cigarette put in the mouth), is called off: nothing flies and the hand keeps what it has.
//!
//! WHAT FLIES. smoke.rs takes the held prop off its slot (toss_cig, toss_lighter). What flies is a second entity of the
//! same template, spawned out of sight under the floor the moment the press arms the throw, so it is in by the time the
//! hand lets go, and put exactly where the held one was. It goes through the port's own spawn system under TAG (with
//! Cyber Engine Tweaks installed too: ent_spawn's exEntitySpawner has no tags), so whatever is left of it is found and
//! removed, and nothing of it goes into a save. The cigarette's is our own copy of its template with one effect more,
//! its landing sparks (cyberpunkvrport_smoking.archive, SMK-02); without that archive it is the held one's template
//! again, and lands without them.
//!
//! HOW HARD. The prop's own path in the world, sampled every frame from the press: the velocity is the PEAK of the last
//! 0.2 s averaged with its two neighbours, not the speed at the instant of release -- a hand lets go after the swing has
//! begun to slow. V's own travel is measured beside it and taken out first, so the hand's part can be given a little
//! more weight (an arm in VR throws against nothing and comes out short) without a cigarette flicked from a running car
//! leaving at 1.3 times the car. The spin is the prop's own turn over its last 0.06 s.
//!
//! HOW IT FALLS. The reload's thrown magazine: gravity and air drag, a tumble about the centre of mass, three swept
//! probes along the body against static world geometry -- belt_flight.rs's rays and soft list (foliage and grass
//! skipped), and its floor of last resort at V's feet -- an off-centre contact impulse with Coulomb friction, and a short
//! settle into the pose it lies in: a cigarette rolls on to its side, the lighter falls flat on the broad face it was
//! already showing.
//!
//! WHAT IS LEFT. The smoke props use KEEP and LIFE. Nearby consumables persist until pickup or distance cleanup. All of them
//! with no player (a save loading, the main menu). A lit cigarette keeps its glow and its smoke where it lands, and they
//! die down a minute or so after it has come to rest; the first time it hits something harder than LAND_SPARK a few
//! sparks jump off its tip (vrp_land_sparks) and are gone within a second. Its effects are its own: started without
//! persistOnDetach, and stopped before it goes.
use super::belt::{conj, f3, f4, m, native, qmul, qrot, Cfg, Q, V3};
use super::belt_flight::Flights;
use super::lobby_rtti::{self as rt, A};
use crate::script_call::Value;
use cvr_host::log;
use red4ext_abi::cname::CName;
use red4ext_abi::handle::Handle;
use std::collections::HashSet;
use std::sync::Mutex;

#[path = "drop_impacts.rs"]
mod impacts;
pub(super) use impacts::{has_drops,shot};

const TAG: &str = "VRSmokeToss";

/// A body, in its entity's own frame (+Y forward, +Z up), measured off the meshes the templates draw (WolvenKit's CMesh
/// boundingBox): the cigarette 79 mm long along +Y, the tip at +Y, its middle 26.5 mm out from the origin; the lighter
/// 25.6 x 78.2 x 8.0 mm about its origin, the flame end at +Y. probe/arm: three spheres along the long axis, at the
/// middle and `arm` either way, together end to end; flat: how high the middle sits once it lies down; inertia: per unit
/// mass about a cross axis, (L^2 + d^2)/12; bounce/friction against the world (the magazine's 0.55 friction brought down
/// to 0.40: a cigarette thrown at the ground skids a hand's width, the lighter skitters on for most of a metre); drag:
/// quadratic, per metre. No thin axis: a rod, lying along the surface; with one: a box, lying on a broad face.
/// CON-04 (r120): named by consume.rs, whose food and drink fly as bodies made by `body`.
pub(super) struct Body {
    name: &'static str,
    ent: &'static str,
    fallback: Option<&'static str>,
    look: &'static str,
    centre: V3,
    long: V3,
    thin: Option<V3>,
    probe: f64,
    arm: f64,
    flat: f64,
    inertia: f64,
    standing_half: f64,
    half: V3,
    bounce: f64,
    friction: f64,
    drag: f64,
}
/// What a hand holds, smoke::held's 1 and 2: the cigarette and the lighter.
static BODY: [Body; 2] = [
    Body {
        name: "cigarette",
        half: [0.0;3],
        ent: "base\\vrport\\smoking\\vrp_cigarette_thrown.ent",
        fallback: Some("base\\items\\interactive\\recreation\\int_recreation_001__cigarette_i_stick.ent"),
        look: "",
        centre: [-0.0009, 0.0265, -0.0002],
        long: [0.0, 1.0, 0.0],
        thin: None,
        probe: 0.005,
        arm: 0.032,
        flat: 0.0047,
        inertia: 0.00053,
        standing_half: 0.0,
        bounce: 0.15,
        friction: 0.40,
        drag: 0.15,
    },
    Body {
        name: "lighter",
        half: [0.0;3],
        ent: "base\\items\\interactive\\apparel\\int_apparel_001__lighter_a.ent",
        fallback: None,
        look: "item_appearance_0",
        centre: [0.0, 0.0, 0.0],
        long: [0.0, 1.0, 0.0],
        thin: Some([0.0, 0.0, 1.0]),
        probe: 0.008,
        arm: 0.030,
        flat: 0.0040,
        inertia: 0.00055,
        standing_half: 0.0,
        bounce: 0.30,
        friction: 0.40,
        drag: 0.03,
    },
];

// The reload's constants (its thrown magazine's), where they are not the body's own.
const GRAVITY: f64 = 9.81;
/// 1/s, in flight.
const SPIN_AIR: f64 = 0.50;
/// A contact closing slower than this does not bounce at all.
const REST_E: f64 = 0.35;
/// Shed per contact.
const SPIN_DAMP: f64 = 0.10;
/// Seconds of accumulated contact after which it simply lies down.
const TOUCH_REST: f64 = 0.25;
/// m/s: a contact leaving less than this is the end of it.
const REST_V: f64 = 0.40;
/// Seconds to lie down.
const SETTLE: f64 = 0.18;
/// m/s a hand may give it, over V's own travel; rad/s.
const MAX_V: f64 = 12.0;
const MAX_W: f64 = 30.0;
/// The floor of last resort, this far above V's feet.
const FLOOR_LIFT: f64 = 0.02;
/// Seconds: the longest integration step (a slow frame is cut in up to three).
const STEP: f64 = 0.02;
/// Seconds in the air before it is taken away (fell out of the world).
const FLIGHT_MAX: f64 = 10.0;

// The throw: the peak looked for in WINDOW s, the spin measured over SPIN s, HIST samples kept (a quarter second at
// 90 Hz), the grenade's filter EMA (one frame of tracking jitter is metres per second); the hand's part of a real throw
// weighted GAIN from GAIN_LO m/s (below it a prop is let go of, not thrown) in full from GAIN_HI; V turned further than
// SNAP rad in one frame (a snap turn) and the window starts again.
const WINDOW: f64 = 0.20;
const SPIN: f64 = 0.06;
const HIST: usize = 24;
const EMA: f64 = 0.45;
const GAIN: f64 = 1.30;
const GAIN_LO: f64 = 0.30;
const GAIN_HI: f64 = 1.00;
const SNAP: f64 = 0.15;
/// The cigarette's trigger: pressed past ARM, let go below FREE.
const ARM: f64 = 0.70;
const FREE: f64 = 0.40;
const KEEP: usize = 6;
const LIFE: f64 = 120.0;
const FAR: f64 = 40.0;
/// Seconds a lit cigarette keeps smoking, and glowing, once it is down.
const SMOKE_FOR: f64 = 60.0;
const EMBER_FOR: f64 = 90.0;
/// m/s: a lit cigarette hitting something harder than this sparks, once.
const LAND_SPARK: f64 = 1.0;
/// Seconds a copy is waited for before it is given up.
const RESOLVE_FOR: f64 = 6.0;
/// Throws (and landings that sparked) logged per session.
const TOLD: u32 = 8;
/// The pulses (VRHapticEvent): 20 the VR menu's click (the press), 1 the belt's light tick (it leaves the hand).
const PULSE_PRESS: i32 = 20;
const PULSE_GO: i32 = 1;

// ---------------------------------------------------------------- helpers
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn len3(v: V3) -> f64 {
    dot(v, v).sqrt()
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn clamp_len(v: V3, max: f64) -> V3 {
    let l = len3(v);
    if l > max {
        v.map(|c| c / l * max)
    } else {
        v
    }
}
fn qnorm(q: Q) -> Q {
    let l = q.iter().map(|c| c * c).sum::<f64>().sqrt();
    if l < 1e-9 {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        q.map(|c| c / l)
    }
}
/// The shortest way between two orientations (the reload's: the settle can turn a body through 90 degrees).
fn qslerp(a: Q, b: Q, t: f64) -> Q {
    let mut d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let s = if d < 0.0 { -1.0 } else { 1.0 };
    d *= s;
    let (w1, w2) = if d > 0.9995 {
        (1.0 - t, t * s)
    } else {
        let th = d.acos();
        let sn = th.sin();
        (((1.0 - t) * th).sin() / sn, s * (t * th).sin() / sn)
    };
    qnorm([a[0] * w1 + b[0] * w2, a[1] * w1 + b[1] * w2, a[2] * w1 + b[2] * w2, a[3] * w1 + b[3] * w2])
}
/// The smallest turn that takes direction a to direction b (both of unit length).
fn arc(a: V3, b: V3) -> Q {
    let d = dot(a, b);
    if d < -0.999999 {
        // a x (1,0,0), else a x (0,1,0)
        let mut p = [0.0, a[2], -a[1]];
        if len3(p) < 1e-3 {
            p = [-a[2], 0.0, a[0]];
        }
        let l = len3(p);
        return [p[0] / l, p[1] / l, p[2] / l, 0.0];
    }
    let c = cross(a, b);
    let w = 1.0 + d;
    let l = (dot(c, c) + w * w).sqrt();
    [c[0] / l, c[1] / l, c[2] / l, w / l]
}
fn say(msg: &str) {
    log!("[SmokeToss] {msg} (from Rust)\n");
}
fn once(told: &mut HashSet<String>, key: String, msg: impl FnOnce() -> String) {
    if told.insert(key) {
        say(&msg());
    }
}
/// The game paused (or not yet begun).
fn paused() -> bool {
    let rh = super::requests_handler().ok().filter(|r| !r.is_null());
    rh.is_some_and(|r| m::<bool>(&r, "IsPreGame", &[]) == Ok(true) || m::<bool>(&r, "IsGamePaused", &[]) == Ok(true))
}
fn mounted(pl: &Handle) -> bool {
    !rt::global_obj("GetMountedVehicle", &[A::H(pl)]).is_null()
}
fn driving(pl: &Handle) -> bool {
    let veh = rt::global_obj("GetMountedVehicle", &[A::H(pl)]);
    !veh.is_null() && m::<bool>(&veh, "IsPlayerDriver", &[]) == Ok(true)
}
/// That hand (0 the left, 1 the right) on the steering wheel: shared slot [163], bit 0 the right, bit 1 the left, as
/// the driving feature publishes it.
fn on_wheel(side: usize) -> bool {
    let w = (f64::from(super::belt::shared(163)) + 0.5).floor() as i64;
    if side == 1 {
        w % 2 == 1
    } else {
        (w / 2) % 2 == 1
    }
}
fn delete_copy(id: u64) {
    if id != 0 {
        crate::spawn_system::delete_spawned(id);
    }
}
/// toss.lua's floorHolds: belt_flight's (the ground under the body and under V compared: a drop of more than 5 cm is
/// one the body falls down), and not when the real ground is right under it, within 10 cm -- the rays are about to meet
/// that one, and a body stopped on the floor of last resort, 2 cm over V's feet, would hang that far above it.
fn floor_holds(rays: &mut Flights, cfg: &Cfg, x: f64, y: f64, fz: f64) -> bool {
    let below = rays.ray_first_hard(cfg, [x, y, fz + 0.1], [x, y, fz - 50.0]).map(|h| h.0[2]);
    if below.is_some_and(|b| b < fz && b >= fz - 0.10) {
        return false;
    }
    rays.floor_holds(cfg, x, y, fz)
}

// ---------------------------------------------------------------- the state
/// One sample of the prop's path: where it is and how it is turned, and where V is and how V is turned, on the clock.
#[derive(Clone, Copy)]
struct Sample {
    t: f64,
    p: V3,
    q: Q,
    vp: V3,
    vq: Q,
}
/// A throw armed: the press made, the hand not yet let go; its copy spawned (0 none), the held prop last seen, the
/// hand's part of the velocity (filtered, with its history) and V's own beside it.
struct Armed {
    side: usize,
    what: i32,
    id: u64,
    obj: Handle,
    hist: [[f64; 4]; HIST],
    hn: usize,
    trail: Vec<(f64, Q)>,
    v: V3,
    pv: V3,
    last: Option<Sample>,
}
#[derive(Default)]
struct Hand {
    /// What it holds (smoke::held): 0 neither, 1 the cigarette, 2 the lighter.
    what: i32,
    /// Let go since it came into the hand (a fresh press wanted).
    ready: bool,
    armed: Option<Armed>,
}
/// A body in the world: its copy, flying or lying; c its middle.
struct Flying {
    empty: bool,
    struck_until: f64,
    def: &'static Body,
    id: u64,
    ent: Handle,
    born: f64,
    t: f64,
    c: V3,
    v: V3,
    w: V3,
    q: Q,
    /// Lying down: the seconds of it, from (q0, c0) to (q1, c1).
    rest: Option<f64>,
    q0: Q,
    q1: Q,
    c0: V3,
    c1: V3,
    settled: bool,
    touch: f64,
    hardest: f64,
    lit: bool,
    scale_y: f64,
    rest_at: Option<f64>,
    smoking: bool,
    glowing: bool,
    sparked: bool,
    told_soft: bool,
    shown: bool,
    /// Whether the floor of last resort holds, and where that was asked.
    floor: Option<(bool, f64, f64)>,
    /// The effects it has going.
    fx: Vec<&'static str>,
}
#[derive(Default)]
struct Toss {
    impacts: impacts::Motion,
    owner: usize,
    clock: f64,
    hands: [Hand; 2],
    /// The bodies in the world, oldest first.
    live: Vec<Flying>,
    throws: u32,
    sparks: u32,
    told: HashSet<String>,
    far_at: f64,
    /// The tag swept once, at the first frame with a player.
    swept: bool,
    /// V's height last frame (a jump or a fall: no floor of last resort).
    pz: Option<f64>,
    /// A body's own template is in no archive: its fallback from then on.
    own_missing: [bool; 2],
    /// belt_flight's rays (their preset memory), with an empty belt config: its defaults, toss.lua's.
    rays: Flights,
    cfg: Cfg,
}
// SAFETY: the state is used on the game's main thread only (the mechanics' tick).
unsafe impl Send for Toss {}
static TOSS: Mutex<Option<Toss>> = Mutex::new(None);

fn entity_of(b: &mut Flying) -> Handle {
    if b.ent.is_null() {
        b.ent = crate::spawn_system::spawned(b.id);
    }
    b.ent.clone()
}
/// The entity's origin where the body's middle is.
fn place(b: &Flying) -> bool {
    let o = qrot(b.q, b.def.centre);
    super::reload_core::place_ent(&b.ent, [b.c[0] - o[0], b.c[1] - o[1], b.c[2] - o[2]], b.q)
}
/// on: started, else stopped. Never persistOnDetach: the body holds its effects for as long as it is in the world, and
/// an effect that outlived it went on burning where it had been, with nothing left to stop it.
fn effect(b: &mut Flying, name: &'static str, on: bool) {
    if b.ent.is_null() {
        return;
    }
    let n = A::Name(CName::hashed(name).0);
    if on {
        rt::static_call("GameObjectEffectHelper", "StartEffectEvent", &[A::H(&b.ent), n, A::B(false)]);
        if !b.fx.contains(&name) {
            b.fx.push(name);
        }
    } else {
        rt::static_call("GameObjectEffectHelper", "StopEffectEvent", &[A::H(&b.ent), n]);
        b.fx.retain(|f| *f != name);
    }
}
/// Whatever it still has going, stopped, before the body goes.
fn quench(b: &mut Flying) {
    let mut names = b.fx.clone();
    names.sort_unstable();
    for name in names {
        effect(b, name, false);
    }
}

// ---------------------------------------------------------------- the hand
/// One sample of the prop's path on this frame's clock.
fn sample(a: &mut Armed, pl: &Handle, now: f64) {
    let obj = super::smoke::held_object(pl, a.side);
    if !obj.is_null() {
        a.obj = obj;
    }
    if a.obj.is_null() {
        return;
    }
    let (Ok(p), Ok(q)) = (m::<[f32; 4]>(&a.obj, "GetWorldPosition", &[]), m::<[f32; 4]>(&a.obj, "GetWorldOrientation", &[])) else { return };
    sample_at(a, pl, now, f3(p), f4(q));
}
/// CON-04 (r120): the sample itself, the prop at (p, q) in the world (consume.rs's food and drink hang on the hand's
/// slot, and are sampled where the slot carries them).
fn sample_at(a: &mut Armed, pl: &Handle, now: f64, p: V3, q: Q) {
    let (Ok(vp), Ok(vq)) = (m::<[f32; 4]>(pl, "GetWorldPosition", &[]), m::<[f32; 4]>(pl, "GetWorldOrientation", &[])) else { return };
    let (vp, vq) = (f3(vp), f4(vq));
    if let Some(prev) = a.last {
        let dt = now - prev.t;
        let d = (vq[0] * prev.vq[0] + vq[1] * prev.vq[1] + vq[2] * prev.vq[2] + vq[3] * prev.vq[3]).abs();
        let turn = if d < 1.0 { 2.0 * d.acos() } else { 0.0 };
        if dt > 0.1 || turn > SNAP {
            // a hitch, a load or a snap turn: what came before says nothing about this throw
            a.hn = 0;
            a.trail.clear();
            a.v = [0.0; 3];
            a.pv = [0.0; 3];
        } else if dt > 1e-4 {
            let iv = 1.0 / dt;
            for k in 0..3 {
                let pvk = (vp[k] - prev.vp[k]) * iv;
                a.pv[k] += (pvk - a.pv[k]) * EMA;
                a.v[k] += ((p[k] - prev.p[k]) * iv - pvk - a.v[k]) * EMA;
            }
            a.hn += 1;
            a.hist[(a.hn - 1) % HIST] = [a.v[0], a.v[1], a.v[2], now];
        }
    }
    a.last = Some(Sample { t: now, p, q, vp, vq });
    a.trail.push((now, q));
    while a.trail.len() > 2 && now - a.trail[1].0 > SPIN {
        a.trail.remove(0);
    }
}
/// The release velocity, the hand's part: the peak of the window and its two neighbours (newest first, in order).
fn release_velocity(a: &Armed, now: f64) -> V3 {
    let n = a.hn.min(HIST);
    let seq: Vec<[f64; 4]> = (0..n).map(|k| a.hist[(a.hn - 1 - k) % HIST]).filter(|e| now - e[3] <= WINDOW).collect();
    if seq.is_empty() {
        return a.v;
    }
    let (mut peak, mut best) = (0, -1.0);
    for (i, e) in seq.iter().enumerate() {
        let l = len3([e[0], e[1], e[2]]);
        if l > best {
            (best, peak) = (l, i);
        }
    }
    let p = seq[peak];
    if peak > 0 && peak + 1 < seq.len() {
        let (a, b) = (seq[peak - 1], seq[peak + 1]);
        return [(a[0] + p[0] + b[0]) / 3.0, (a[1] + p[1] + b[1]) / 3.0, (a[2] + p[2] + b[2]) / 3.0];
    }
    [p[0], p[1], p[2]]
}
/// The spin: q_last * conj(q_first) over the trail, whose vector part is half the axis times the angle.
fn release_spin(a: &Armed) -> V3 {
    let (Some(first), Some(last)) = (a.trail.first(), a.trail.last()) else { return [0.0; 3] };
    let span = last.0 - first.0;
    if a.trail.len() < 2 || span <= 1e-4 {
        return [0.0; 3];
    }
    let d = qmul(last.1, conj(first.1));
    let s = if d[3] < 0.0 { -2.0 } else { 2.0 } / span;
    clamp_len([d[0] * s, d[1] * s, d[2] * s], MAX_W)
}

// ---------------------------------------------------------------- the flight
fn settle_on(b: &mut Flying, hp: V3, hn: V3) {
    let (d, q) = (b.def, b.q);
    let turn = match d.thin {
        None => {
            // a rod lies along the surface: its long axis is brought into the plane by the shortest turn
            let l = qrot(q, d.long);
            let dn = dot(l, hn);
            let mut t = [l[0] - dn * hn[0], l[1] - dn * hn[1], l[2] - dn * hn[2]];
            if len3(t) < 1e-3 {
                // standing on its end: it falls the way it was going, or any way along the surface
                let vd = dot(b.v, hn);
                t = [b.v[0] - vd * hn[0], b.v[1] - vd * hn[1], b.v[2] - vd * hn[2]];
                if len3(t) < 1e-3 {
                    let (ex, ey) = if hn[0].abs() > 0.9 { (0.0, 1.0) } else { (1.0, 0.0) };
                    let ed = ex * hn[0] + ey * hn[1];
                    t = [ex - ed * hn[0], ey - ed * hn[1], -ed * hn[2]];
                }
            }
            let tl = len3(t);
            arc(l, [t[0] / tl, t[1] / tl, t[2] / tl])
        }
        Some(thin) => {
            // a box lies on the broad face it is already showing: its thin axis turned on to the normal
            let t = qrot(q, thin);
            arc(t, if dot(t, hn) < 0.0 { hn.map(|c| -c) } else { hn })
        }
    };
    b.q0 = q;
    b.q1 = qnorm(qmul(turn, q));
    // its middle comes to `flat` over the surface, where it already is along it
    let c = b.c;
    let hgt = (c[0] - hp[0]) * hn[0] + (c[1] - hp[1]) * hn[1] + (c[2] - hp[2]) * hn[2];
    b.c0 = c;
    b.c1 = [c[0] + hn[0] * (d.flat - hgt), c[1] + hn[1] * (d.flat - hgt), c[2] + hn[2] * (d.flat - hgt)];
    b.rest = Some(0.0);
    b.v = [0.0; 3];
    b.w = [0.0; 3];
}
fn step(b: &mut Flying, h: f64, fz: Option<f64>, rays: &mut Flights, cfg: &Cfg) {
    b.t += h;
    if let Some(rest) = b.rest {
        let rest = rest + h;
        b.rest = Some(rest);
        let t = (rest / SETTLE).min(1.0);
        b.q = qslerp(b.q0, b.q1, t);
        for k in 0..3 {
            b.c[k] = b.c0[k] + (b.c1[k] - b.c0[k]) * t;
        }
        if t >= 1.0 {
            b.settled = true;
        }
        return;
    }
    let d = b.def;
    b.v[2] -= GRAVITY * h;
    let sp = len3(b.v);
    if sp > 1e-6 && d.drag > 0.0 {
        let f = 1.0 / (1.0 + d.drag * sp * h);
        b.v = b.v.map(|c| c * f);
    }
    let sg = (1.0 - SPIN_AIR * h).max(0.0);
    b.w = b.w.map(|c| c * sg);
    // the tumble: q' = q + 0.5 h (w (x) q), w in world axes
    if dot(b.w, b.w) > 1e-8 {
        let a = qmul([b.w[0] * 0.5 * h, b.w[1] * 0.5 * h, b.w[2] * 0.5 * h, 0.0], b.q);
        b.q = qnorm([b.q[0] + a[0], b.q[1] + a[1], b.q[2] + a[2], b.q[3] + a[3]]);
    }
    let (c, q) = (b.c, b.q);
    let nc = [c[0] + b.v[0] * h, c[1] + b.v[1] * h, c[2] + b.v[2] * h];
    let s = [nc[0] - c[0], nc[1] - c[1], nc[2] - c[2]];
    let sl = len3(s);
    // THREE PROBES ALONG THE BODY, each swept from where it was to where it is going and one radius further
    let ax = qrot(q, d.long);
    let rr = d.probe;
    // (penetration, point, normal, the probe's offset from the middle)
    let mut touching: Vec<(f64, V3, V3, V3)> = Vec::new();
    for pi in [-1.0, 0.0, 1.0] {
        let o = ax.map(|c| c * d.arm * pi);
        let p1 = [c[0] + o[0], c[1] + o[1], c[2] + o[2]];
        let q1 = [nc[0] + o[0], nc[1] + o[1], nc[2] + o[2]];
        let mut hit = None;
        if sl > 1e-4 {
            let kk = (sl + rr) / sl;
            hit = rays.ray_first_hard(cfg, p1, [p1[0] + s[0] * kk, p1[1] + s[1] * kk, p1[2] + s[2] * kk]).map(|(hp, hn, _)| (hp, hn));
            // a face it is LEAVING is no contact: a ray started inside geometry, or the far side of a thin surface
            if hit.is_some_and(|(_, hn)| dot(b.v, hn) > -1e-4) {
                hit = None;
            }
        }
        if let Some(fz) = fz.filter(|fz| hit.is_none() && b.v[2] < 0.0 && q1[2] - rr <= *fz && p1[2] - rr >= *fz - 0.01) {
            // nothing from the world, crossing the level of V's feet from above: the floor of last resort, if the
            // ground under the body is not lower than the ground under V
            let holds = match b.floor {
                Some((ok, x, y)) if len3([q1[0] - x, q1[1] - y, 0.0]) <= 0.5 => ok,
                _ => {
                    let ok = floor_holds(rays, cfg, q1[0], q1[1], fz);
                    b.floor = Some((ok, q1[0], q1[1]));
                    ok
                }
            };
            if holds {
                hit = Some(([q1[0], q1[1], fz], [0.0, 0.0, 1.0]));
            }
        }
        if let Some((hp, hn)) = hit {
            let pen = rr + 0.001 - ((q1[0] - hp[0]) * hn[0] + (q1[1] - hp[1]) * hn[1] + (q1[2] - hp[2]) * hn[2]);
            if pen > 0.0 {
                touching.push((pen, hp, hn, o));
            }
        }
    }
    b.c = nc;
    // CON-20: set a gently released upright drink down on its base.
    // Ordinary throws and the smoking system use the original collision response.
    if d.name == "upright drink" && len3(b.v) < 1.85 && len3(b.w) < 3.2 {
        let up = qrot(q,[0.0,0.0,1.0]);
        if let Some(&(_,hp,hn,_)) = touching.iter().find(|(_,_,n,_)| n[2] > 0.94 && dot(up,*n) > 0.935) {
            let height = d.standing_half;
            if height > 0.0 {
                let offset = height-dot([nc[0]-hp[0],nc[1]-hp[1],nc[2]-hp[2]],hn);
                b.q0 = q;
                b.q1 = qnorm(qmul(arc(up,hn),q));
                b.c0 = nc;
                b.c1 = [nc[0]+hn[0]*offset,nc[1]+hn[1]*offset,nc[2]+hn[2]*offset];
                b.v = [0.0;3];
                b.w = [0.0;3];
                b.rest = Some(0.0);
                return;
            }
        }
    }
    // EVERY penetrating probe is answered (one alone pumps a long body up: the reload measured 49 m/s from it)
    let ii = d.inertia;
    for &(pen, _, hn, r) in &touching {
        let corr = pen - 0.001;
        if corr > 0.0 {
            for k in 0..3 {
                b.c[k] += hn[k] * corr * 0.8;
            }
        }
        let wr = cross(b.w, r);
        let cv = [b.v[0] + wr[0], b.v[1] + wr[1], b.v[2] + wr[2]];
        let vn = dot(cv, hn);
        if vn < 0.0 {
            if -vn > b.hardest {
                b.hardest = -vn;
            }
            let e2 = if -vn > REST_E { d.bounce } else { 0.0 };
            let cx = cross(r, hn);
            let kn = 1.0 + dot(cx, cx) / ii;
            let jn = -(1.0 + e2) * vn / kn;
            for k in 0..3 {
                b.v[k] += hn[k] * jn;
                b.w[k] += cx[k] * jn / ii;
            }
            let t = [cv[0] - vn * hn[0], cv[1] - vn * hn[1], cv[2] - vn * hn[2]];
            let tl = len3(t);
            if tl > 1e-6 {
                let u = t.map(|c| c / tl);
                let dx = cross(r, u);
                let kt = 1.0 + dot(dx, dx) / ii;
                let jt = (tl / kt).min(d.friction * jn);
                for k in 0..3 {
                    b.v[k] -= u[k] * jt;
                    b.w[k] -= dx[k] * jt / ii;
                }
            }
            b.w = clamp_len(b.w.map(|c| c * (1.0 - SPIN_DAMP)), MAX_W);
        }
    }
    if let Some(&(_, hp, hn, _)) = touching.last() {
        b.touch += h;
        // a rod's roll about its own length is not seen, and the contacts (on its axis) never shed it: left out
        let mut w = b.w;
        if d.thin.is_none() {
            let wd = dot(w, ax);
            w = [w[0] - wd * ax[0], w[1] - wd * ax[1], w[2] - wd * ax[2]];
        }
        if (len3(b.v) < REST_V && len3(w) < 3.0) || b.touch > TOUCH_REST {
            settle_on(b, hp, hn);
        }
    }
}

impl Toss {
    /// The body's own template, else the held prop's (the thrown cigarette's own is in cyberpunkvrport_smoking.archive):
    /// spawned out of sight, 10 m under V, under the tag.
    fn spawn_copy(&mut self, pl: &Handle, k: usize) -> u64 {
        let def = &BODY[k];
        let Ok(p) = m::<[f32; 4]>(pl, "GetWorldPosition", &[]) else {
            once(&mut self.told, format!("spawnpos{}", def.name), || format!("the {} could not be spawned: V has no position", def.name));
            return 0;
        };
        let at = [p[0], p[1], p[2] - 10.0, 1.0];
        let look = if def.look.is_empty() { 0 } else { CName::hashed(def.look).0 };
        let tags = [CName::hashed(TAG).0];
        let mut id = 0;
        if !self.own_missing[k] {
            id = crate::spawn_system::spawn_template_tagged(def.ent, look, &at, &[0.0, 0.0, 0.0, 1.0], &tags);
            // the spawn system there and still no copy: the template is in no archive (it logged so)
            self.own_missing[k] = id == 0 && crate::spawn_system::available();
        }
        if id == 0 {
            if let Some(fallback) = def.fallback {
                id = crate::spawn_system::spawn_template_tagged(fallback, look, &at, &[0.0, 0.0, 0.0, 1.0], &tags);
                if id != 0 {
                    once(&mut self.told, format!("fallback{}", def.name), || format!("the thrown {} is the held one's template: it lands without sparks", def.name));
                }
            }
        }
        if id == 0 {
            once(&mut self.told, format!("spawn0{}", def.name), || format!("the spawn system made no {} ({})", def.name, def.ent));
        }
        id
    }
    /// The body taken out of the world: its effects stopped, its copy deleted -- unless the spawn system has let it go
    /// already (its world went), when there is nothing left to touch.
    fn remove(&mut self, i: usize) {
        let mut b = self.live.remove(i);
        if b.def.half[0]>0.0 {self.check_targets();}
        if crate::spawn_system::managed(b.id) {
            quench(&mut b);
            delete_copy(b.id);
        }
    }
    fn arm(&mut self, pl: &Handle, side: usize, what: i32) {
        let id = self.spawn_copy(pl, if what == 1 { 0 } else { 1 });
        let mut a = Armed { side, what, id, obj: Handle::null(), hist: [[0.0; 4]; HIST], hn: 0, trail: Vec::new(), v: [0.0; 3], pv: [0.0; 3], last: None };
        super::smoke::haptic(PULSE_PRESS, side);
        sample(&mut a, pl, self.clock);
        self.hands[side].armed = Some(a);
    }
    fn cancel(&mut self, side: usize, why: &str) {
        let Some(a) = self.hands[side].armed.take() else { return };
        delete_copy(a.id);
        if self.throws < TOLD {
            say(&format!("{} throw called off: {why}", BODY[if a.what == 1 { 0 } else { 1 }].name));
        }
    }
    fn throw(&mut self, pl: &Handle, side: usize) {
        let Some(a) = self.hands[side].armed.take() else { return };
        let def = &BODY[if a.what == 1 { 0 } else { 1 }];
        let now = self.clock;
        // what the smoke knows of the cigarette, read before it lets go of it
        let lit = a.what == 1 && super::smoke::is_lit(pl);
        let scale_y = if a.what == 1 && !a.obj.is_null() {
            native::<f32>("GetVRSmokeCigVisualScaleY", &[Value::Handle(&a.obj)]).map_or(-1.0, f64::from)
        } else {
            -1.0
        };
        let gone = if a.what == 1 { super::smoke::toss_cig(pl) } else { super::smoke::toss_lighter(pl) };
        if !gone {
            delete_copy(a.id);
            if self.throws < TOLD {
                say(&format!("{} throw refused by the game side", def.name));
            }
            return;
        }
        super::smoke::haptic(PULSE_GO, a.side);
        self.throws += 1;
        let Some(last) = a.last.filter(|_| a.id != 0) else {
            // nothing to show it with: it is simply gone from the hand
            delete_copy(a.id);
            if self.throws <= TOLD {
                say(&format!("{} thrown with nothing to fly (pose {}, copy {})", def.name, a.last.is_some(), a.id != 0));
            }
            return;
        };
        // the hand's part, weighted, on top of V's own travel
        let mut r = release_velocity(&a, now);
        let mut sp = len3(r);
        let g = 1.0 + (GAIN - 1.0) * ((sp - GAIN_LO) / (GAIN_HI - GAIN_LO)).clamp(0.0, 1.0);
        r = r.map(|c| c * g);
        sp *= g;
        if sp > MAX_V {
            r = r.map(|c| c / sp * MAX_V);
            sp = MAX_V;
        }
        let w = release_spin(&a);
        let q = qnorm(last.q);
        let o = qrot(q, def.centre);
        // the velocity was the origin's; the middle of a spinning body moves by w x r on top of it
        let wo = cross(w, o);
        let v = [a.pv[0] + r[0] + wo[0], a.pv[1] + r[1] + wo[1], a.pv[2] + r[2] + wo[2]];
        let c = [last.p[0] + o[0], last.p[1] + o[1], last.p[2] + o[2]];
        self.live.push(Flying {
            empty:false,struck_until:0.0,
            def,
            id: a.id,
            ent: Handle::null(),
            born: now,
            t: 0.0,
            c,
            v,
            w,
            q,
            rest: None,
            q0: q,
            q1: q,
            c0: c,
            c1: c,
            settled: false,
            touch: 0.0,
            hardest: 0.0,
            lit,
            scale_y,
            rest_at: None,
            smoking: false,
            glowing: false,
            sparked: false,
            told_soft: false,
            shown: false,
            floor: None,
            fx: Vec::new(),
        });
        while self.live.iter().filter(|x|!food(x,x.id)).count() > KEEP {
            let Some(i)=self.live.iter().position(|x|!food(x,x.id)) else {break};
            self.remove(i);
        }
        if self.throws <= TOLD {
            let spin = len3(w);
            say(&format!(
                "{} thrown at {:.1} m/s (the hand {sp:.1}, V {:.1}), spin {spin:.0} rad/s{}",
                def.name,
                len3(v),
                len3(a.pv),
                if lit { ", lit" } else { "" }
            ));
        }
    }
    /// One hand, one frame.
    fn hand_tick(&mut self, pl: &Handle, side: usize, held: i32, trig: f64, grip: bool, block: Option<&str>) {
        if held != self.hands[side].what {
            self.cancel(side, "the hand no longer holds it");
            self.hands[side].what = held;
            self.hands[side].ready = false;
        }
        if held != 1 && held != 2 {
            return;
        }
        let (pressed, released) = if held == 1 { (trig >= ARM, trig < FREE) } else { (grip, !grip) };
        if self.hands[side].armed.is_some() {
            if let Some(why) = block {
                self.cancel(side, why);
                return;
            }
            let now = self.clock;
            if let Some(a) = self.hands[side].armed.as_mut() {
                sample(a, pl, now);
            }
            if released {
                self.throw(pl, side);
            }
            return;
        }
        if released {
            self.hands[side].ready = true;
            return;
        }
        if pressed && self.hands[side].ready {
            // this press is spent, thrown or not
            self.hands[side].ready = false;
            if block.is_none() {
                self.arm(pl, side, held);
            }
        }
    }
    /// Every body in the world, one frame: flown, placed, its fire tended, and taken away when its time is up.
    fn bodies(&mut self, pl: &Handle, dt: f64, paused: bool) {
        if self.live.is_empty() {
            return;
        }
        let vp = m::<[f32; 4]>(pl, "GetWorldPosition", &[]).ok().map(f3);
        // THE FLOOR OF LAST RESORT is V's feet, so not while they are off the ground: in a seat (the seat is no floor --
        // a cigarette out of the window would stop beside the car at its height), or in a jump or a fall
        let mut fz = vp.map(|p| p[2] + FLOOR_LIFT);
        if let Some(p) = vp {
            let vz = match self.pz {
                Some(z) if dt > 0.0 => (p[2] - z) / dt,
                _ => 0.0,
            };
            if vz.abs() > 1.0 || (fz.is_some() && mounted(pl)) {
                fz = None;
            }
        }
        self.pz = vp.map(|p| p[2]);
        let far_check = self.clock >= self.far_at;
        if far_check {
            self.far_at = self.clock + 0.5;
        }
        let clock = self.clock;
        for i in (0..self.live.len()).rev() {
            let b = &mut self.live[i];
            // (ours) the spawn system let it go (its world went): nothing of it is left to touch
            let gone = !crate::spawn_system::managed(b.id);
            let e = if gone { Handle::null() } else { entity_of(b) };
            let age = clock - b.born;
            let drop = if gone {
                true
            } else if e.is_null() && age > RESOLVE_FOR {
                once(&mut self.told, "resolve".to_string(), || format!("the thrown {} never came into the world", b.def.name));
                true
            } else if (age > LIFE && !food(b,b.id)) || (!b.settled && b.t > FLIGHT_MAX) {
                true
            } else if let Some(p) = vp {
                b.c[2] < p[2] - 60.0 || (far_check && super::belt::dist(b.c, p) > FAR)
            } else {
                false
            };
            if drop {
                self.remove(i);
                continue;
            }
            if !paused && !b.settled {
                let n = ((dt / STEP).ceil() as i32).clamp(1, 3);
                let h = (dt / f64::from(n)).min(STEP);
                for _ in 0..n {
                    if b.settled {
                        break;
                    }
                    step(b, h, fz, &mut self.rays, &self.cfg);
                }
                if b.settled {
                    b.rest_at = Some(clock);
                }
            }
            if e.is_null() {
                continue;
            }
            let mut placed = true;
            if !b.shown {
                b.shown = true;
                if b.scale_y > 0.01 {
                    native::<i32>("SetVRSmokeCigVisualScale", &[Value::Handle(&e), Value::Float(b.scale_y as f32)]);
                }
                if b.lit {
                    effect(b, "ember_passive", true);
                    effect(b, "smoke_trail", true);
                    (b.glowing, b.smoking) = (true, true);
                }
                placed = place(b);
            } else if !b.settled || b.rest_at == Some(clock) {
                placed = place(b);
            }
            if !placed {
                once(&mut self.told, "place".to_string(), || format!("the thrown {} could not be moved", b.def.name));
            }
            // a couple of sparks off the tip where it first lands, and no more (they are done in a second)
            if b.lit && !b.sparked && b.hardest > LAND_SPARK {
                b.sparked = true;
                effect(b, "vrp_land_sparks", true);
                self.sparks += 1;
                if self.sparks <= TOLD {
                    say(&format!("{} landed at {:.1} m/s: its sparks", b.def.name, b.hardest));
                }
            }
            if b.lit && !b.sparked && b.rest_at.is_some() && !b.told_soft {
                b.told_soft = true;
                if self.sparks < TOLD {
                    say(&format!("{} came to rest without sparks (its hardest knock {:.1} m/s)", b.def.name, b.hardest));
                }
            }
            if let Some(at) = b.rest_at {
                let down = clock - at;
                if b.smoking && down > SMOKE_FOR {
                    b.smoking = false;
                    effect(b, "smoke_trail", false);
                }
                if b.glowing && down > EMBER_FOR {
                    b.glowing = false;
                    effect(b, "ember_passive", false);
                }
            }
        }
    }
    fn tick(&mut self, pl: &Handle, trig: Option<[f64; 2]>, grip: [bool; 2], dt: f64, mouth: [bool; 2]) {
        let dt = if dt > 0.0 { dt.min(0.25) } else { 0.016 };
        if !self.swept {
            // once, before anything of this session's is spawned: whatever is still in the world under the tag
            self.swept = true;
            crate::spawn_system::delete_tagged(CName::hashed(TAG).0);
        }
        let paused = paused();
        if !paused {
            self.clock += dt;
        }
        match trig {
            None => {
                for side in 0..2 {
                    self.cancel(side, "no input");
                    self.hands[side].what = 0;
                    self.hands[side].ready = false;
                }
            }
            Some(t) => {
                let held = super::smoke::held(pl);
                let menu = if paused {
                    Some("the game paused")
                } else if super::belt::shared(81) > 0.5 {
                    Some("a menu")
                } else {
                    None
                };
                let mut drives = None;
                for side in 0..2 {
                    let what = held[side];
                    let mut block = menu;
                    if block.is_none() && what == 1 {
                        if *drives.get_or_insert_with(|| driving(pl)) {
                            block = Some("V drives");
                        }
                    } else if block.is_none() && what == 2 && on_wheel(side) {
                        block = Some("that hand is on the wheel");
                    }
                    if block.is_none() && mouth[side] {
                        block = Some("at the mouth");
                    }
                    self.hand_tick(pl, side, what, t[side], grip[side], block);
                }
            }
        }
        if has_drops() {self.contacts(dt,paused);}
        self.bodies(pl, dt, paused);
    }
    /// Everything this has in the world, gone (and a fresh session sweeps the tag on its first frame, Toss::tick).
    fn clear(&mut self) {
        for side in 0..2 {
            if let Some(a) = self.hands[side].armed.take() {
                delete_copy(a.id);
            }
            self.hands[side].what = 0;
            self.hands[side].ready = false;
        }
        for i in (0..self.live.len()).rev() {
            self.remove(i);
        }
        crate::spawn_system::delete_tagged(CName::hashed(TAG).0);
    }
    fn lost(&mut self) {
        impacts::watch(false);
        self.impacts=impacts::Motion::default();
        if !self.live.is_empty() || self.hands.iter().any(|h| h.armed.is_some()) {
            self.clear();
        }
        self.throws = 0;
        self.sparks = 0;
        self.told.clear();
    }
}

// ---------------------------------------------------------------- the bridge's
/// After smoke::tick (which saw the cigarette where the mouth left it): trig the triggers (0..1, the left and the
/// right), None with no input this frame -- an armed throw is called off, and what is already flying flies on; grip
/// the grips (the left, the right); mouth smoke::tick's answer, the hands whose triggers are the mouth's this frame.
pub(super) fn tick(pl: &Handle, trig: Option<[f64; 2]>, grip: [bool; 2], dt: f64, mouth: [bool; 2]) {
    let mut g = TOSS.lock().unwrap_or_else(|p| p.into_inner());
    let s = g.get_or_insert_with(Toss::default);
    let owner = pl.instance as usize;
    if s.owner != owner {
        // another player: the last one's world is gone, and what was in it
        s.lost();
        s.owner = owner;
    }
    s.tick(pl, trig, grip, dt, mouth);
}
/// No player (a save loading, the main menu): what was thrown goes with the world it was in, and the counts start
/// again.
pub(super) fn lost() {
    let mut g = TOSS.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(s) = g.as_mut() {
        s.lost();
    }
}

pub(super) struct Path(Armed);
impl Path {
    pub(super) fn start(side: usize) -> Path {
        Path(Armed { side, what: 3, id: 0, obj: Handle::null(), hist: [[0.0; 4]; HIST], hn: 0, trail: Vec::new(), v: [0.0; 3], pv: [0.0; 3], last: None })
    }
    /// One frame: the thing at (p, q) in the world.
    pub(super) fn sample(&mut self, pl: &Handle, p: V3, q: Q) {
        let now = TOSS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map_or(0.0, |s| s.clock);
        sample_at(&mut self.0, pl, now, p, q);
    }
}
/// CON-04: what a food or a drink flies as (consume.rs makes one per model thrown and keeps it for the session): its
/// middle, its long axis, its thin axis when it is a slab, the probes, how high it lies, its inertia; a bottle's
/// bounce, the lighter's friction and drag.
#[allow(clippy::too_many_arguments)]
pub(super) fn body(name: &'static str, centre: V3, long: V3, thin: Option<V3>, probe: f64, arm: f64, flat: f64, inertia: f64, standing_half: f64, half:V3) -> &'static Body {
    Box::leak(Box::new(Body { name, ent: "", fallback: None, look: "", centre, long, thin, probe, arm, flat, inertia, standing_half, half, bounce: 0.25, friction: 0.40, drag: 0.03 }))
}
/// CON-04: the held thing itself flies -- no copy: `id` is the entity consume.rs held, let go of its slot -- with the
/// cigarette's release (the peak of the hand's last 0.2 s, V's own travel under it, the spin of its last 0.06 s), its
/// flight and landing. Consumables stay recoverable until V is FAR away. False
/// when there was no path to throw it along (it is the caller's to delete then).
pub(super) fn fly(path: Path, def: &'static Body, id: u64, empty:bool) -> bool {
    let mut g = TOSS.lock().unwrap_or_else(|p| p.into_inner());
    let s = g.get_or_insert_with(Toss::default);
    let a = path.0;
    let Some(last) = a.last.filter(|_| id != 0) else { return false };
    let now = s.clock;
    let mut r = release_velocity(&a, now);
    let mut sp = len3(r);
    let gain = 1.0 + (GAIN - 1.0) * ((sp - GAIN_LO) / (GAIN_HI - GAIN_LO)).clamp(0.0, 1.0);
    r = r.map(|c| c * gain);
    sp *= gain;
    if sp > MAX_V {
        r = r.map(|c| c / sp * MAX_V);
    }
    let w = release_spin(&a);
    let q = qnorm(last.q);
    let o = qrot(q, def.centre);
    let wo = cross(w, o);
    let v = [a.pv[0] + r[0] + wo[0], a.pv[1] + r[1] + wo[1], a.pv[2] + r[2] + wo[2]];
    let c = [last.p[0] + o[0], last.p[1] + o[1], last.p[2] + o[2]];
    s.throws += 1;
    s.live.push(Flying {
        empty,struck_until:0.0,
        def,
        id,
        ent: Handle::null(),
        born: now,
        t: 0.0,
        c,
        v,
        w,
        q,
        rest: None,
        q0: q,
        q1: q,
        c0: c,
        c1: c,
        settled: false,
        touch: 0.0,
        hardest: 0.0,
        lit: false,
        scale_y: -1.0,
        rest_at: None,
        smoking: false,
        glowing: false,
        sparked: false,
        told_soft: false,
        shown: false,
        floor: None,
        fx: Vec::new(),
    });
    if def.half[0]>0.0 { impacts::watch(true); }
    // Removed lids and smoke should never evict a recoverable drink.
    while s.live.iter().filter(|x| !food(x,x.id)).count() > KEEP {
        let Some(i)=s.live.iter().position(|x|!food(x,x.id)) else {break};
        s.remove(i);
    }
    true
}


// CON-20. The consumable owns its prop. Give its pose and detach it from
// simulation atomically on pickup. Never touch a smoking prop or delete a
// reclaimed entity. No calls back into consume while holding TOSS.
fn food(b: &Flying, id: u64) -> bool {
    id != 0 && b.id == id && matches!(b.def.name, "food or drink" | "upright drink" | "removed lid")
}
pub(super) fn food_pose(id: u64) -> Option<(V3,Q)> {
    let g = TOSS.lock().unwrap_or_else(|p| p.into_inner());
    let b = g.as_ref()?.live.iter().find(|b|food(b,id))?;
    let o = qrot(b.q,b.def.centre);
    Some(([b.c[0]-o[0],b.c[1]-o[1],b.c[2]-o[2]], b.q))
}
pub(super) fn reclaim(id:u64) -> bool {
    let mut g = TOSS.lock().unwrap_or_else(|p| p.into_inner());
    let Some(s) = g.as_mut() else { return false };
    let Some(i) = s.live.iter().position(|b|food(b,id)) else { return false };
    s.live.remove(i);
    s.check_targets();
    true
}
