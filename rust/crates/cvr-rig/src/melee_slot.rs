//! Pure melee weapon slot lock state machine (`WeaponRight` / `WeaponLeft` neutral grip capture + bullet-deflect window).
//!
//! Tested directly by `cargo test -p cvr-rig`; bridged to the player skeleton pose pass in `vrik::melee_slot_lock`.

const CACHE_CAP: usize = 32;

/// Minimum stability duration & distinct batch ticks in `MeleeIdle` before committing neutral `(pos, rot)`.
const STABLE_MIN_MS: u64 = 90;
const STABLE_MIN_TICKS: u32 = 4;
const STABLE_TICK_GAP_MS: u64 = 8;
const STABLE_MAX_POS_M: f32 = 0.0006; // 0.6 mm
const STABLE_MAX_ANG_DEG: f32 = 0.40;
const MAX_SLOT_OFFSET_M: f32 = 0.50;

/// Smooth bullet-deflect allow window timings (matches CP2077's 400 ms `KatanaMagFieldHitDelayEvent` + margin).
const BULLET_ATTACK_MS: u64 = 35;
const BULLET_HOLD_MS: u64 = 450;
const BULLET_RETURN_MS: u64 = 120;

#[derive(Clone, Copy)]
struct CachedPose {
    key: u64,
    side: u8,
    pos: [f32; 3],
    rot: [f32; 4],
}

impl CachedPose {
    const EMPTY: Self = Self {
        key: 0,
        side: 0,
        pos: [0.0; 3],
        rot: [0.0, 0.0, 0.0, 1.0],
    };
}

#[derive(Clone, Copy)]
struct PendingCapture {
    key: u64,
    side: u8,
    pos: [f32; 3],
    rot: [f32; 4],
    started_ms: u64,
    last_tick_ms: u64,
    distinct_ticks: u32,
}

#[derive(Clone, Copy)]
struct BulletWindow {
    attack_start_ms: u64,
    hold_until_ms: u64,
    return_end_ms: u64,
}

impl BulletWindow {
    const NONE: Self = Self {
        attack_start_ms: 0,
        hold_until_ms: 0,
        return_end_ms: 0,
    };

    fn notify(&mut self, now_ms: u64) {
        let cur_w = self.lock_weight(now_ms);
        if cur_w >= 0.9999 {
            self.attack_start_ms = now_ms;
        } else if cur_w > 0.0001 && now_ms > self.hold_until_ms {
            let elapsed_equiv = ((1.0 - cur_w).clamp(0.0, 1.0) * BULLET_ATTACK_MS as f32) as u64;
            self.attack_start_ms = now_ms.saturating_sub(elapsed_equiv);
        }
        self.hold_until_ms = now_ms.saturating_add(BULLET_HOLD_MS);
        self.return_end_ms = self.hold_until_ms.saturating_add(BULLET_RETURN_MS);
    }

    fn lock_weight(&self, now_ms: u64) -> f32 {
        if self.hold_until_ms == 0 || now_ms >= self.return_end_ms {
            return 1.0;
        }
        let attack_end = self.attack_start_ms.saturating_add(BULLET_ATTACK_MS);
        if now_ms < attack_end && BULLET_ATTACK_MS > 0 {
            let u = (now_ms.saturating_sub(self.attack_start_ms) as f32 / BULLET_ATTACK_MS as f32).clamp(0.0, 1.0);
            return 1.0 - smoothstep(u);
        }
        if now_ms <= self.hold_until_ms {
            return 0.0;
        }
        let u = (now_ms.saturating_sub(self.hold_until_ms) as f32 / BULLET_RETURN_MS as f32).clamp(0.0, 1.0);
        smoothstep(u)
    }
}

// Negative phase is a one-way roll around the index finger. -1 is
// icepick, -2 wraps to the identical forward grip at 0. Positive phase
// is a separate reversible throw pose driven by the off-hand trigger.
#[derive(Clone, Copy)]
struct KnifeMotion {
    phase: f32,
    last: u64,
    reverse: bool,
    pressed: bool,
    tossing: bool,
}
impl KnifeMotion {
    const NEW: Self = Self { phase: 0., last: 0, reverse: false, pressed: false, tossing: false };

    fn step(&mut self, ms: u64, trigger: f32, throw: f32) {
        let dt = if self.last == 0 { 0. } else { ms.saturating_sub(self.last).min(45) as f32 * 0.001 };
        self.last = ms;
        self.tossing = throw >= if self.tossing { 0.30 } else { 0.56 };
        if trigger < 0.30 {
            self.pressed = false;
        } else if trigger >= 0.56 && !self.pressed {
            self.pressed = true;
            if !self.tossing {
                self.reverse = !self.reverse;
            }
        }
        let reverse = self.reverse && !self.tossing;
        if self.phase < 0. || (self.phase == 0. && reverse) {
            // Never retrace a half turn, even when the next click lands
            // mid-animation. Resume the throw track only at forward grip.
            let stop = if reverse && self.phase >= -1. { -1. } else { -2. };
            self.phase = (self.phase - dt * 4.0).max(stop);
            if self.phase <= -2. { self.phase = 0.; }
        } else {
            let goal = if self.tossing { 1. } else { 0. };
            self.phase += (goal - self.phase).clamp(-dt * 3.6, dt * 3.6);
        }
    }

    fn pose(&self, pos: [f32; 3], rot: [f32; 4]) -> ([f32; 3], [f32; 4]) {
        // Mirror only the free roll of the throw wind-up in the local XY
        // plane. Both the resting grip and the measured catch stay fixed.
        const Q: [[f32; 4]; 5] = [
            [0., 0., 0., 1.],
            [-0.7543, 0.1389, 0.0617, 0.6387],
            [-0.9948, 0.076, 0.0682, 0.],
            [-0.4173, 0.0952, -0.2111, -0.8788],
            [0.4256, -0.3681, -0.6132, -0.5544],
        ];
        const P: [[f32; 3]; 5] = [
            [0.; 3], [-0.0287, 0.0302, 0.006], [-0.0282, 0.0487, 0.0098],
            [-0.0194, 0.0641, 0.0151], [-0.0156, 0.069, 0.0171],
        ];
        let u = self.phase.abs();
        let t = u * (0.58 + 0.42 * u * (3. - 2. * u));
        let (offset, turn) = if self.phase < 0. {
            // Counterclockwise from the palm side. Continue through the
            // measured icepick grip to a full turn on the second press.
            // Quaternion angles here are half the physical rotation.
            // Reserve time either side of the rotation to release and catch.
            let half = if u <= 1. { u } else { u - 1. };
            let travel = smoothstep(((half - 0.095) / 0.81).clamp(0., 1.));
            let ice = -1.5657;
            let angle = if u <= 1. { ice * travel } else { ice - (core::f32::consts::PI + ice) * travel };
            let (a, w) = angle.sin_cos();
            let q = [0.9989*a, -0.0263*a, 0.0393*a, w];
            ([0.0003*a*a, 0.0238*(2.*angle).sin(), -0.0476*a*a], q)
        } else {
            let i = ((4. * t) as usize).min(3);
            let v = 4. * t - i as f32;
            (lerp3(P[i], P[i+1], v), nlerp_quat(Q[i], Q[i+1], v))
        };
        let compose = |[x,y,z,w]: [f32;4], [a,b,c,d]: [f32;4]| [
            w*a+x*d+y*c-z*b, w*b-x*c+y*d+z*a, w*c+x*b-y*a+z*d, w*d-x*a-y*b-z*c
        ];
        let [x,y,z,w] = rot;
        let off = compose(compose(rot,[offset[0],offset[1],offset[2],0.]),[-x,-y,-z,w]);
        let out = [pos[0]+off[0], pos[1]+off[1], pos[2]+off[2]];
        let q = compose(rot,turn);
        (out, nlerp_quat(q,q,0.))
    }
}

// Order matches the rig chains. Keep an index/thumb pivot while the
// middle, ring and little fingers clear the moving handle in succession.
fn knife_fingers(phase: f32) -> [f32;5] {
    let u = phase.abs().fract();
    let pulse = |delay: f32, peak:f32| {
        let open = smoothstep(((u-delay)/0.24).clamp(0.,1.));
        let catch = smoothstep(((1.-u-delay)/0.26).clamp(0.,1.));
        open * catch * peak
    };
    [pulse(0.08,0.38),pulse(0.045,0.76),pulse(0.015,0.91),pulse(0.,0.97),pulse(0.01,0.51)]
}

#[test]
fn knife_guides_handle_then_recatches() {
    for p in [0., -1., -2., 1.] { assert_eq!(knife_fingers(p),[0.;5]); }
    for p in [-0.5,-1.5,0.5] {
        let [i,m,r,l,t] = knife_fingers(p);
        assert!(i < t && t < m && m < r && r < l && l > 0.9);
    }
}

#[test]
fn knife_roll_keeps_direction_through_second_click() {
    for delay in [63, 140, 320] {
        for dt in [5, 11, 17, 33, 44] {
            let mut k = KnifeMotion::NEW;
            let mut last = [0., 0., 0., 1.];
            let mut sweep = 0.;
            for ms in (0..1000).step_by(dt) {
                // Each edge must be visible to the sampled controller.
                let down = ms == 0 || (delay..delay + 56).contains(&ms);
                k.step(100 + ms, if down {1.} else {0.}, 0.);
                let (_, q) = k.pose([0.;3], [0.,0.,0.,1.]);
                let dot: f32 = (0..4).map(|i| last[i]*q[i]).sum();
                let projected = (last[3]*q[0] - last[0]*q[3])*dot.signum();
                assert!(projected <= 0.00001);
                sweep += quat_angle_deg(last, q);
                last = q;
            }
            assert!((sweep-360.).abs() < 0.5, "roll {delay}/{dt}: {sweep}");
            assert_eq!(k.phase, 0.);
        }
    }
}

#[test]
fn knife_return_and_interrupted_spin_are_continuous() {
    for step in [6, 11, 16, 33] {
        let mut k = KnifeMotion::NEW;
        let mut ms = 250;
        let mut old = ([0.;3], [0.,0.,0.,1.]);
        for (rt, lt, time, target) in [
            (1.,0.,400,Some(-1.)), (1.,0.,320,Some(-1.)), (0.,0.,70,Some(-1.)),
            (1.,0.,310,Some(0.)), (0.,1.,152,None), (0.,0.,62,None), (0.,1.,90,None),
            (0.,0.,85,None), (0.,1.,460,Some(1.)), (0.,0.,540,Some(0.)),
        ] {
            for _ in 0..time/step {
                ms += step;
                k.step(ms,rt,lt);
                let p = k.pose([0.;3],[0.,0.,0.,1.]);
                assert!(dist3(p.0,old.0) <= 0.0015 * step as f32);
                assert!(quat_angle_deg(p.1,old.1) <= 3.0 * step as f32);
                old = p;
            }
            if let Some(target) = target { assert_eq!(k.phase,target); }
        }
    }
}

pub struct MeleeSlotLock {
    knife: Option<KnifeMotion>,
    pub eligible: bool,
    pub active_key: u64,
    pub active_side: u8,
    pub can_capture: bool,
    rig_rev: u64,
    cache: [CachedPose; CACHE_CAP],
    cache_len: usize,
    cache_next: usize,
    pending: Option<PendingCapture>,
    bullet: BulletWindow,
    pub bullet_events: u32,
}

impl MeleeSlotLock {
    pub const fn new() -> Self {
        Self {
            knife: None,
            eligible: false,
            active_key: 0,
            active_side: 1,
            can_capture: false,
            rig_rev: 0,
            cache: [CachedPose::EMPTY; CACHE_CAP],
            cache_len: 0,
            cache_next: 0,
            pending: None,
            bullet: BulletWindow::NONE,
            bullet_events: 0,
        }
    }

    pub(crate) fn knife_release(&self) -> Option<[f32; 5]> {
        let phase = self.knife?.phase;
        let weights = knife_fingers(phase);
        weights.iter().any(|&v| v > 0.).then_some(weights)
    }

    pub fn knife_input(&mut self, now: u64, trigger: f32, throw: f32) {
        self.knife.get_or_insert(KnifeMotion::NEW).step(now, trigger, throw);
    }

    pub fn reset(&mut self) {
        self.knife = None;
        self.eligible = false;
        self.active_key = 0;
        self.active_side = 1;
        self.can_capture = false;
        self.cache_len = 0;
        self.cache_next = 0;
        self.pending = None;
        self.bullet = BulletWindow::NONE;
    }

    pub fn set_active(&mut self, eligible: bool, weapon_key: u64, side: usize, can_capture_neutral: bool) {
        if !eligible || weapon_key == 0 || side > 1 {
            self.knife = None;
            self.eligible = false;
            self.active_key = 0;
            self.can_capture = false;
            self.pending = None;
            return;
        }
        let side_u8 = side as u8;
        if !self.eligible || self.active_key != weapon_key || self.active_side != side_u8 {
            self.knife = None;
            self.pending = None;
        }
        self.eligible = true;
        self.active_key = weapon_key;
        self.active_side = side_u8;
        self.can_capture = can_capture_neutral;
    }

    pub fn notify_bullet_block_at(&mut self, now_ms: u64) {
        self.bullet.notify(now_ms);
        self.bullet_events = self.bullet_events.wrapping_add(1);
    }

    fn sync_rig_rev(&mut self, rig_rev: u64) {
        if self.rig_rev != rig_rev {
            self.rig_rev = rig_rev;
            self.cache_len = 0;
            self.cache_next = 0;
            self.pending = None;
        }
    }

    fn find_cached(&self, key: u64, side: u8) -> Option<([f32; 3], [f32; 4])> {
        for i in 0..self.cache_len {
            let e = self.cache[i];
            if e.key == key && e.side == side {
                return Some((e.pos, e.rot));
            }
        }
        None
    }

    pub fn has_cached(&self, key: u64, side: usize, rig_rev: u64) -> bool {
        if self.rig_rev != rig_rev || key == 0 || side > 1 {
            return false;
        }
        self.find_cached(key, side as u8).is_some()
    }

    fn insert_cache(&mut self, key: u64, side: u8, pos: [f32; 3], rot: [f32; 4]) {
        for i in 0..self.cache_len {
            if self.cache[i].key == key && self.cache[i].side == side {
                self.cache[i].pos = pos;
                self.cache[i].rot = rot;
                return;
            }
        }
        let idx = if self.cache_len < CACHE_CAP {
            let i = self.cache_len;
            self.cache_len += 1;
            i
        } else {
            let i = self.cache_next;
            self.cache_next = (self.cache_next + 1) % CACHE_CAP;
            i
        };
        self.cache[idx] = CachedPose { key, side, pos, rot };
    }

    /// Process one pose pass for the active melee slot bone.
    /// Returns `(out_pose, just_captured)`.
    pub fn process_pass(
        &mut self,
        rig_rev: u64,
        now_ms: u64,
        anim_pos: [f32; 3],
        anim_rot: [f32; 4],
    ) -> (Option<([f32; 3], [f32; 4])>, bool) {
        if !self.eligible || self.active_key == 0 {
            return (None, false);
        }
        self.sync_rig_rev(rig_rev);

        let key = self.active_key;
        let side = self.active_side;
        let lock_w = self.bullet.lock_weight(now_ms);

        if let Some((neutral_pos, neutral_rot)) = self.find_cached(key, side) {
            if let Some(knife) = self.knife {
                return (Some(knife.pose(neutral_pos, neutral_rot)), false);
            }
            if lock_w <= 0.0001 {
                return (None, false);
            }
            if lock_w >= 0.9999 {
                return (Some((neutral_pos, neutral_rot)), false);
            }
            let pos = lerp3(anim_pos, neutral_pos, lock_w);
            let rot = nlerp_quat(anim_rot, neutral_rot, lock_w);
            return (Some((pos, rot)), false);
        }

        if !self.can_capture || lock_w < 0.999 {
            self.pending = None;
            return (None, false);
        }
        let Some(norm_rot) = sanitize_pose(anim_pos, anim_rot) else {
            self.pending = None;
            return (None, false);
        };

        match &mut self.pending {
            Some(p) if p.key == key && p.side == side => {
                let (max_dist, max_angle) = if self.knife.is_some() { (0.0025,2.) } else { (STABLE_MAX_POS_M,STABLE_MAX_ANG_DEG) };
                if dist3(anim_pos, p.pos) <= max_dist && quat_angle_deg(norm_rot, p.rot) <= max_angle {
                    if now_ms.saturating_sub(p.last_tick_ms) >= STABLE_TICK_GAP_MS {
                        p.distinct_ticks = p.distinct_ticks.saturating_add(1);
                        p.last_tick_ms = now_ms;
                    }
                    if p.distinct_ticks >= STABLE_MIN_TICKS && now_ms.saturating_sub(p.started_ms) >= STABLE_MIN_MS {
                        self.insert_cache(key, side, anim_pos, norm_rot);
                        self.pending = None;
                        return (Some((anim_pos, norm_rot)), true);
                    }
                } else {
                    *p = PendingCapture {
                        key,
                        side,
                        pos: anim_pos,
                        rot: norm_rot,
                        started_ms: now_ms,
                        last_tick_ms: now_ms,
                        distinct_ticks: 1,
                    };
                }
            }
            _ => {
                self.pending = Some(PendingCapture {
                    key,
                    side,
                    pos: anim_pos,
                    rot: norm_rot,
                    started_ms: now_ms,
                    last_tick_ms: now_ms,
                    distinct_ticks: 1,
                });
            }
        }
        (None, false)
    }
}

#[inline]
fn smoothstep(u: f32) -> f32 {
    u * u * (3.0 - 2.0 * u)
}

#[inline]
fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[inline]
fn dist3(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

pub(crate) fn nlerp_quat(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let s = if dot < 0.0 { -1.0 } else { 1.0 };
    let mut o = [
        a[0] + (b[0] * s - a[0]) * t,
        a[1] + (b[1] * s - a[1]) * t,
        a[2] + (b[2] * s - a[2]) * t,
        a[3] + (b[3] * s - a[3]) * t,
    ];
    let n = (o[0] * o[0] + o[1] * o[1] + o[2] * o[2] + o[3] * o[3]).sqrt();
    if n > 1e-6 {
        for c in &mut o {
            *c /= n;
        }
        o
    } else {
        b
    }
}

fn sanitize_pose(pos: [f32; 3], rot: [f32; 4]) -> Option<[f32; 4]> {
    if !pos.iter().all(|v| v.is_finite()) || !rot.iter().all(|v| v.is_finite()) {
        return None;
    }
    if (pos[0] * pos[0] + pos[1] * pos[1] + pos[2] * pos[2]).sqrt() > MAX_SLOT_OFFSET_M {
        return None;
    }
    let n = (rot[0] * rot[0] + rot[1] * rot[1] + rot[2] * rot[2] + rot[3] * rot[3]).sqrt();
    if n < 0.5 {
        return None;
    }
    Some([rot[0] / n, rot[1] / n, rot[2] / n, rot[3] / n])
}

fn quat_angle_deg(a: [f32; 4], b: [f32; 4]) -> f32 {
    let d = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]).abs().min(1.0);
    2.0 * d.acos() * 57.295_779_5
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q_axis_z(deg: f32) -> [f32; 4] {
        let h = deg.to_radians() * 0.5;
        [0.0, 0.0, h.sin(), h.cos()]
    }

    #[test]
    fn captures_after_stable_idle_and_locks_block_hold_targeting() {
        let mut lk = MeleeSlotLock::new();
        let katana_key = 0x1111_2222;
        let idle_p = [-0.0647, 0.0320, 0.0295];
        let idle_q = q_axis_z(0.0);
        let blk_p = [-0.0635, 0.0387, 0.0312];
        let blk_q = q_axis_z(21.02);

        // Equipping (not Idle yet): never captures even if stable.
        lk.set_active(true, katana_key, 1, false);
        for i in 0..8 {
            assert!(lk.process_pass(1, 1000 + i * 25, blk_p, blk_q).0.is_none());
        }
        assert!(!lk.has_cached(katana_key, 1, 1));

        // Now enters MeleeIdle (`can_capture = true`): settles over >=90 ms and >=4 distinct ticks.
        lk.set_active(true, katana_key, 1, true);
        assert!(lk.process_pass(1, 1200, idle_p, idle_q).0.is_none());
        assert!(lk.process_pass(1, 1202, idle_p, idle_q).0.is_none()); // same-frame shadow pass (<8ms gap)
        assert!(lk.process_pass(1, 1230, idle_p, idle_q).0.is_none());
        assert!(lk.process_pass(1, 1265, idle_p, idle_q).0.is_none());
        let (committed, just_cap) = lk.process_pass(1, 1300, idle_p, idle_q);
        assert!(committed.is_some() && just_cap);
        assert!(lk.has_cached(katana_key, 1, 1));

        // Entering MeleeBlock (+21 deg tilt) or MeleeHold or MeleeTargeting: locked strictly to idle!
        lk.set_active(true, katana_key, 1, false);
        let (op, oq) = lk.process_pass(1, 1400, blk_p, blk_q).0.expect("locked in block");
        assert!(dist3(op, idle_p) < 1e-6);
        assert!(quat_angle_deg(oq, idle_q) < 1e-4);

        // Even Knife 179 deg flip is pinned strictly to idle!
        let flip_q = q_axis_z(179.4);
        let (_, oq2) = lk.process_pass(1, 1450, [-0.05, -0.01, 0.02], flip_q).0.expect("locked in flip");
        assert!(quat_angle_deg(oq2, idle_q) < 1e-4);
    }

    #[test]
    fn bullet_block_smoothly_unlocks_and_returns_to_neutral() {
        let mut lk = MeleeSlotLock::new();
        let key = 0xAA01;
        let idle_p = [-0.064, 0.032, 0.029];
        let idle_q = q_axis_z(0.0);
        let deflect_p = [-0.060, 0.044, 0.031];
        let deflect_q = q_axis_z(18.0);

        lk.set_active(true, key, 1, true);
        for t in [100u64, 135, 170, 210] {
            let _ = lk.process_pass(1, t, idle_p, idle_q);
        }
        assert!(lk.has_cached(key, 1, 1));

        // Bullet blocked at t=500 -> attack ramp 500..535, full native anim 535..950, smooth return 950..1070.
        lk.notify_bullet_block_at(500);
        let (_, q_mid_attack) = lk.process_pass(1, 517, deflect_p, deflect_q).0.expect("blending open");
        let ang_mid = quat_angle_deg(q_mid_attack, idle_q);
        assert!(ang_mid > 4.0 && ang_mid < 14.0, "expected smooth open blend, got {ang_mid}");

        // During hold window (t=600..950): returns None -> 100% native bullet-deflect animation untouched!
        assert!(lk.process_pass(1, 600, deflect_p, deflect_q).0.is_none());
        assert!(lk.process_pass(1, 900, deflect_p, deflect_q).0.is_none());

        // Second bullet at t=800 refreshes hold window continuously until t=1250!
        lk.notify_bullet_block_at(800);
        assert!(lk.process_pass(1, 1200, deflect_p, deflect_q).0.is_none());

        // Mid-return at t=1310 (60 ms into 120 ms return): smoothly halfway back to neutral!
        let (_, q_ret) = lk.process_pass(1, 1310, deflect_p, deflect_q).0.expect("blending back");
        let ang_ret = quat_angle_deg(q_ret, idle_q);
        assert!(ang_ret > 5.0 && ang_ret < 13.0, "expected smooth return blend, got {ang_ret}");

        // After return completes (t=1400): strictly 0.00 deg neutral again!
        let (p_done, q_done) = lk.process_pass(1, 1400, deflect_p, deflect_q).0.expect("fully relocked");
        assert!(dist3(p_done, idle_p) < 1e-6);
        assert!(quat_angle_deg(q_done, idle_q) < 1e-4);
    }

    #[test]
    fn switching_weapons_and_hands_never_cross_contaminates_grips() {
        let mut lk = MeleeSlotLock::new();
        let katana = 0x10;
        let bat = 0x20;
        let kat_p = [-0.064, 0.032, 0.029];
        let bat_p = [-0.041, -0.068, 0.027];
        let id_q = [0.0, 0.0, 0.0, 1.0];

        // Capture katana on right hand.
        lk.set_active(true, katana, 1, true);
        for t in [0, 35, 70, 110] {
            let _ = lk.process_pass(1, t, kat_p, id_q);
        }
        assert!(lk.has_cached(katana, 1, 1));

        // Switch to bat: must NOT apply katana's grip while bat is uncached!
        lk.set_active(true, bat, 1, false);
        assert!(lk.process_pass(1, 200, bat_p, id_q).0.is_none());

        // Capture bat in Idle.
        lk.set_active(true, bat, 1, true);
        for t in [300, 335, 370, 410] {
            let _ = lk.process_pass(1, t, bat_p, id_q);
        }
        assert!(lk.has_cached(bat, 1, 1));

        // Switch back to katana -> immediate cache hit on frame 0 even if can_capture == false!
        lk.set_active(true, katana, 1, false);
        let (p_back, _) = lk.process_pass(1, 500, [0.0, 0.0, 0.0], id_q).0.expect("katana cached");
        assert!(dist3(p_back, kat_p) < 1e-6);

        // Left hand katana has its own separate side entry (does not reuse right hand's WeaponRight local coords!).
        assert!(!lk.has_cached(katana, 0, 1));

        // Firearm / empty hands -> inactive, returns None without clearing cache.
        lk.set_active(false, 0, 1, false);
        assert!(lk.process_pass(1, 600, [0.0; 3], id_q).0.is_none());
        assert!(lk.has_cached(katana, 1, 1));

        // Rig revision bump invalidates cached poses cleanly.
        assert!(!lk.has_cached(katana, 1, 2));
    }
}
