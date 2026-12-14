//! Shots at v for the 2.50 edition.
//!
//! Two places decide it, and both are counted for the shots at V and told in the log:
//! - before the shot: TargetShootComponent.ShouldBeHit on V's component (the game's, which Immersive Shooting AI wraps
//!   with its chances and Much Better AI leaves to it): false is a shot fired to miss. For the first misses of a burst
//!   the shooter's own look at V's chest point is noted (its SourceShootComponent.CanSeeSecondaryPointOfTarget: false is
//!   "V behind cover" to that mod, about one hit in ten), and V's sideways speed to the shooter (that mod's dodge).
//! - on the hit: DamageSystem.ModifyHitData (after) for a ranged attack on V: deflected or parried, blocked (a blade with
//!   Bullet Deflect: damageManager.script ProcessDefensiveState), no health damage left, or hurt. At a deflect or a block
//!   who held the stat is noted: the game's melee state (Block or Deflect), the guard (weapon.rs), or nobody -- a stat
//!   nobody holds is what weapon.rs's GRD-02 takes off.
//!
//! A burst (until GAP_S pass without a shot at V, at most BURST_S) is told in one line with DEBUG; a burst of at least
//! QUIET_SHOTS shots at V of which none hurt is told without DEBUG too, at most one line every QUIET_EVERY_S.
use super::lobby_rtti::{self as rt, Val, A};
use super::menu_rt as r;
use crate::script_hooks::{Call, HookFn, Kind};
use red4ext_abi::handle::Handle;
use std::sync::Mutex;
use std::time::Instant;

const GAP_S: f64 = 3.0;
const BURST_S: f64 = 20.0;
const QUIET_SHOTS: u32 = 6;
const QUIET_EVERY_S: f64 = 30.0;
/// The misses of a burst whose cover and speed are looked at (a trace and two reads each).
const MISS_LOOKS: u32 = 12;
/// V's sideways speed to the shooter from which a miss counts as "moving" (m/s).
const MOVING_MS: f64 = 2.0;

#[derive(Default)]
struct Burst {
    start: Option<Instant>,
    last: Option<Instant>,
    /// ShouldBeHit for V: to hit, to miss; of the misses looked at, V behind cover to the shooter, V moving sideways.
    aimed_hit: u32,
    aimed_miss: u32,
    looked: u32,
    cover: u32,
    moving: u32,
    /// Ranged hits that reached V's damage: hurt (and the health damage), deflected or parried, blocked, no damage.
    hurt: u32,
    damage: f64,
    deflected: u32,
    blocked: u32,
    no_damage: u32,
    /// At a deflect or a block, the stat's holder: the game's melee state, the guard, nobody.
    by_game: u32,
    by_guard: u32,
    by_nobody: u32,
}
struct Tally {
    burst: Burst,
    quiet_told: Option<Instant>,
}
static TALLY: Mutex<Tally> = Mutex::new(Tally { burst: Burst { start: None, last: None, aimed_hit: 0, aimed_miss: 0, looked: 0, cover: 0, moving: 0, hurt: 0, damage: 0.0, deflected: 0, blocked: 0, no_damage: 0, by_game: 0, by_guard: 0, by_nobody: 0 }, quiet_told: None });

fn tally() -> std::sync::MutexGuard<'static, Tally> {
    TALLY.lock().unwrap_or_else(|p| p.into_inner())
}
fn begin(b: &mut Burst, now: Instant) {
    if b.start.is_none() {
        b.start = Some(now);
    }
    b.last = Some(now);
}

/// Who holds V's IsBlocking / IsDeflecting at a deflect or a block: 0 the game's melee state Block or Deflect, 1 the
/// guard's own modifier, 2 nobody.
fn holder(pl: &Handle) -> u8 {
    if super::blade::psm_int(pl, "MeleeWeapon").is_some_and(|m| ["Block", "Deflect"].iter().any(|s| m == r::ev("gamePSMMeleeWeapon", s))) {
        0
    } else if super::weapon::guard_on() {
        1
    } else {
        2
    }
}

/// TargetShootComponent.ShouldBeHit (after), on V's component: a shot to hit or to miss.
fn aimed(call: &mut Call) {
    let target = r::o(&call.this(), "GetGameObject", &[]);
    if !r::is_a(&target, "PlayerPuppet") {
        return;
    }
    let to_hit = call.result_bool();
    let now = Instant::now();
    let look = !to_hit && tally().burst.looked < MISS_LOOKS;
    let (mut cover, mut moving) = (false, false);
    if look {
        let shooter = call.arg_handle(0);
        let source = r::o(&shooter, "GetSourceShootComponent", &[]);
        cover = !source.is_null() && !r::b(&source, "CanSeeSecondaryPointOfTarget", &[A::H(&target)]);
        let at = super::belt::m::<[f32; 4]>(&shooter, "GetWorldPosition", &[]).ok();
        let me = super::belt::m::<[f32; 4]>(&target, "GetWorldPosition", &[]).ok();
        let vel = super::belt::m::<[f32; 4]>(&target, "GetVelocity", &[]).ok();
        if let (Some(at), Some(me), Some(vel)) = (at, me, vel) {
            let (dx, dy) = (f64::from(me[0] - at[0]), f64::from(me[1] - at[1]));
            let l = (dx * dx + dy * dy).sqrt();
            if l > 0.01 {
                // the horizontal speed across the line from the shooter
                let side = (f64::from(vel[0]) * -dy + f64::from(vel[1]) * dx) / l;
                moving = side.abs() >= MOVING_MS;
            }
        }
    }
    let mut t = tally();
    let b = &mut t.burst;
    begin(b, now);
    if to_hit {
        b.aimed_hit += 1;
    } else {
        b.aimed_miss += 1;
        if look {
            b.looked += 1;
            b.cover += u32::from(cover);
            b.moving += u32::from(moving);
        }
    }
}

/// DamageSystem.ModifyHitData (after): a ranged hit on V, by what came of it.
fn landed(call: &mut Call) {
    let hit = call.arg_handle(0);
    let field = |name: &str| rt::field(&hit, name).map(|v| v.handle()).unwrap_or_else(Handle::null);
    let data = field("attackData");
    if data.is_null() || rt::field(&hit, "projectionPipeline").is_some_and(|v| v.bool()) {
        return;
    }
    let pl = field("target");
    if !r::is_a(&pl, "PlayerPuppet") {
        return;
    }
    let kind = rt::call(&data, "GetAttackType", &[]).and_then(|o| Val::of(&o).num()).unwrap_or(-1.0);
    if !rt::static_call("AttackData", "IsRangedOnly", &[A::N(kind)]).is_some_and(|o| Val::of(&o).bool()) {
        return;
    }
    let flag = |name: &str| r::b(&data, "HasFlag", &[A::N(r::ev("hitFlag", name))]);
    let deflected = flag("WasBulletDeflected") || flag("WasBulletParried");
    let blocked = !deflected && flag("WasBulletBlocked");
    let computed = field("attackComputed");
    let damage = r::n(&computed, "GetTotalAttackValue", &[A::N(r::ev("gamedataStatPoolType", "Health"))]);
    let who = (deflected || blocked).then(|| holder(&pl));
    let mut t = tally();
    let b = &mut t.burst;
    begin(b, Instant::now());
    if deflected {
        b.deflected += 1;
    } else if blocked {
        b.blocked += 1;
    } else if damage > 0.0 {
        b.hurt += 1;
        b.damage += damage;
    } else {
        b.no_damage += 1;
    }
    match who {
        Some(0) => b.by_game += 1,
        Some(1) => b.by_guard += 1,
        Some(_) => b.by_nobody += 1,
        None => {}
    }
}

/// Each frame (weapon.rs tick): a burst that ended is told.
pub(super) fn tick() {
    let now = Instant::now();
    let mut t = tally();
    let (Some(start), Some(last)) = (t.burst.start, t.burst.last) else { return };
    let quiet_for = now.duration_since(last).as_secs_f64();
    let long = now.duration_since(start).as_secs_f64();
    if quiet_for < GAP_S && long < BURST_S {
        return;
    }
    let b = std::mem::take(&mut t.burst);
    let shots = b.aimed_hit + b.aimed_miss;
    let line = format!(
        "[shots] {:.1} s: {shots} shot(s) fired at V ({} to hit, {} to miss: of {} looked at, {} with V behind cover to the shooter, {} with V moving sideways); {} hit(s) reached V: {} hurt ({:.0} health), {} deflected, {} blocked, {} with no damage (blade stat held by the game's block {}, the guard {}, nobody {}) (SHOT-01)\n",
        last.duration_since(start).as_secs_f64(),
        b.aimed_hit,
        b.aimed_miss,
        b.looked,
        b.cover,
        b.moving,
        b.hurt + b.deflected + b.blocked + b.no_damage,
        b.hurt,
        b.damage,
        b.deflected,
        b.blocked,
        b.no_damage,
        b.by_game,
        b.by_guard,
        b.by_nobody
    );
    let quiet = shots.max(b.hurt + b.deflected + b.blocked + b.no_damage) >= QUIET_SHOTS && b.hurt == 0;
    let due = t.quiet_told.is_none_or(|w| now.duration_since(w).as_secs_f64() >= QUIET_EVERY_S);
    if quiet && due {
        t.quiet_told = Some(now);
        drop(t);
        cvr_host::log!("{line}");
    } else {
        drop(t);
        cvr_host::vlog!("{line}");
    }
}

/// The hooks on members, in reds_hooks' table.
pub(super) const HOOKS: [(&str, &str, Kind, HookFn); 2] = [
    ("TargetShootComponent", "ShouldBeHit", Kind::After, aimed),
    ("DamageSystem", "ModifyHitData", Kind::After, landed),
];
