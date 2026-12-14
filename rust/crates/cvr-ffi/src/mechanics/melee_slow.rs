//! Melee slow for the 2.50 edition.
//!
//! What the game does (its scripts, read in the PC's decompile): the Sandevistan slows the world's time
//! (SandevistanEvents: TimeSystem.SetTimeDilation "sandevistan" to the implant's TimeDilationSandevistanTimeScale, e.g.
//! 0.15) and lets V ignore it (SetIgnoreTimeDilationOnLocalPlayerZero): V, V's animations and the VR hands keep real
//! time; the world, its people and every game effect run on the slowed clock. The port's VR strike is the game's melee
//! Attack_GameEffect, made with 0.05 s of that slowed clock (0.33 s of real time at 0.15, 5 s at 0.01), and the stroke
//! its hit came from was found on that clock too: a hit the game took late could be matched to the next stroke made
//! since with the same record (blade/mod.rs key_of: the newest), one made for another person or claimed already, and
//! was dropped; and the view's hold (CAM-03/04: 750 ms of real time from the stroke) let go before the game's late hit
//! pushed V's camera bone.
//!
//! While the world is slowed (GetActiveTimeDilation under 0.999):
//! - the strike's effect lasts 0.05 s of real time: its duration times the world's scale (world_secs);
//! - the effect's copy of an attack goes to the unclaimed stroke on the hit's own person (blade/mod.rs retarget_copy);
//! - every VR melee strike on a person, and every hit of one the damage pipeline keeps, holds the view as a strike on a
//!   dead body does, counted from when the hit is taken (cvr-rig shot_camera_hold.rs CAM-05, MEL-21's switch).
//! At full time nothing of this changes.
use super::lobby_rtti::{self as rt, A};
use super::menu_rt as r;
use red4ext_abi::handle::Handle;
use std::sync::Mutex;

/// Under this the world's time is slowed.
const SLOW: f64 = 0.999;
/// The least world scale a real-time span is shortened by (a dilation of 0.0001 is taken as 0.01).
const LEAST: f64 = 0.01;
/// Lines of each kind a load.
const LINES: u32 = 24;
/// The strokes remembered for their hits' lines (their attacks by address only, never held: MEL-33).
const STROKES: usize = 16;

struct Stroke {
    attack: usize,
    side: i32,
    number: i32,
    target: u64,
    at: std::time::Instant,
}
struct State {
    strikes: u32,
    ways: u32,
    outcomes: u32,
    passes: u32,
    strokes: Vec<Stroke>,
    /// the hits the pipeline kept (their events by address), for their outcome
    kept: Vec<(usize, i32, std::time::Instant)>,
    said: bool,
}
static STATE: Mutex<State> = Mutex::new(State { strikes: 0, ways: 0, outcomes: 0, passes: 0, strokes: Vec::new(), kept: Vec::new(), said: false });
fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut g = STATE.lock().unwrap_or_else(|p| p.into_inner());
    f(&mut g)
}

/// The world's time scale (TimeSystem.GetActiveTimeDilation); 1 when not known.
pub(super) fn world_scale() -> f64 {
    let ts = super::game_system("GetTimeSystem");
    if ts.is_null() {
        return 1.0;
    }
    // SAFETY: the time system, held.
    unsafe { crate::script_call::call_float(ts.instance, "GetActiveTimeDilation") }.map(f64::from).filter(|s| s.is_finite() && *s >= 0.0).unwrap_or(1.0)
}
/// The world's scale while its time is slowed, else None.
pub(super) fn slowed() -> Option<f64> {
    let s = world_scale();
    (s < SLOW).then_some(s)
}
/// `secs` of real time on the world's clock: times the world's scale while it is slowed (at least LEAST), else as given.
pub(super) fn world_secs(secs: f64, scale: Option<f64>) -> f64 {
    match scale {
        Some(s) => secs * s.max(LEAST),
        None => secs,
    }
}

/// A new player (a load; melee_force.rs player_changed): the lines are told again, the strokes forgotten.
pub(super) fn player_changed() {
    with(|s| {
        (s.strikes, s.ways, s.outcomes, s.passes) = (0, 0, 0, 0);
        s.strokes.clear();
        s.kept.clear();
    });
}

fn side_name(side: i32) -> &'static str {
    if side == 1 {
        "right"
    } else {
        "left"
    }
}
/// The person's health (percent of its most), -1 when not known.
fn health(npc: &Handle) -> f64 {
    let pools = super::game_system("GetStatPoolsSystem");
    if pools.is_null() || npc.is_null() {
        return -1.0;
    }
    let sid = [super::melee::entity_id(npc), 0u64];
    rt::num(&pools, "GetStatPoolValue", &[A::P(sid.as_ptr().cast()), A::N(r::ev("gamedataStatPoolType", "Health")), A::B(true)]).unwrap_or(-1.0)
}
/// How the person stands: dead, dying (no health left, its death not yet taken), downed (defeated, unconscious,
/// incapacitated) or alive; and its health.
fn person(npc: &Handle) -> (&'static str, f64) {
    let h = health(npc);
    let state = if npc.is_null() {
        "not a person"
    } else if r::b(npc, "IsDead", &[]) {
        "dead"
    } else if (0.0..=0.0).contains(&h) {
        "dying (no health left, its death not yet taken)"
    } else if let Some(how) = super::melee_force::downed(npc) {
        how
    } else if !r::b(npc, "IsActive", &[]) {
        "down"
    } else {
        "alive"
    };
    (state, h)
}
fn health_text(h: f64) -> String {
    if h >= 0.0 {
        format!("{h:.0}% health")
    } else {
        String::from("health not known")
    }
}
/// melee.rs attack(): a VR stroke's attack made while the world is slowed (`scale`): the `side` hand's stroke, its
/// record's number, at `speed` m/s, on the person `target_id`; `started` whether the game started it,
/// `effect` its effect's duration on the world's clock. The view is held from it (CAM-05) and the stroke kept for its
/// hits' lines.
#[allow(clippy::too_many_arguments)]
pub(super) fn strike(scale: f64, side: i32, weapon: &Handle, attack: &Handle, number: i32, speed: f64, target_id: u64, started: bool, effect: f64) {
    if started && cvr_settings::melee_force::corpse_steady_on() {
        cvr_rig::vrik::shot_camera_hold::note_slow_melee();
    }
    let npc = super::find_entity(target_id).ok().unwrap_or_else(Handle::null);
    let (state, h) = person(&npc);
    let kind = super::melee_force::kind_of(weapon);
    let (line, first) = with(|s| {
        if started {
            if s.strokes.len() >= STROKES {
                s.strokes.remove(0);
            }
            s.strokes.push(Stroke { attack: attack.instance as usize, side, number, target: target_id, at: std::time::Instant::now() });
        }
        s.strikes += 1;
        let first = !std::mem::replace(&mut s.said, true);
        (s.strikes <= LINES, first)
    });
    if first {
        cvr_host::log!(
            "[slow-melee] the world's time is slowed (x{scale:.3}) and V's is not: a VR stroke's attack lasts 0.05 s of real time, its hit goes to the stroke on its own person, and every melee hit holds the view (SLO-01, CAM-05)\n"
        );
    }
    if line {
        cvr_host::log!(
            "[slow-melee] world x{scale:.3}: the {} {} stroke at {speed:.1} m/s (attack {number}) struck a person {state} ({}): the game {} it (its effect {effect:.4} s of the world's time) (SLO-01)\n",
            side_name(side),
            if kind.is_empty() { "melee" } else { kind },
            health_text(h),
            if started { "started" } else { "did NOT start" }
        );
    }
}

/// melee.rs contacts(): an active stroke of the `side` hand crossed a person while the world is slowed and did not
/// strike (`why`).
pub(super) fn passed(side: i32, npc: &Handle, why: &str) {
    let line = with(|s| {
        s.passes += 1;
        s.passes <= LINES
    });
    if !line {
        return;
    }
    let (state, h) = person(npc);
    cvr_host::log!("[slow-melee] the {} stroke crossed a person {state} ({}) and did not strike: {why} (SLO-01)\n", side_name(side), health_text(h));
}

/// The stroke a hit's attack is (by its key, blade/mod.rs stroke_key): its side and record's number.
fn stroke_of(attack: &Handle) -> Option<(i32, i32, u64)> {
    let key = super::blade::stroke_key(attack)?;
    with(|s| s.strokes.iter().rev().find(|t| t.attack == key && t.at.elapsed().as_secs_f64() < 60.0).map(|t| (t.side, t.number, t.target)))
}

/// blade/hooks.rs process_pipeline: the player's melee hit `hit` in the damage pipeline while the world is slowed:
/// Some(scale), else None (another's hit, or full time).
pub(super) fn pipeline_slowed(data: &Handle) -> Option<f64> {
    if !r::is_a(&r::o(data, "GetInstigator", &[]), "PlayerPuppet") {
        return None;
    }
    slowed()
}
/// blade/hooks.rs process_pipeline: the hit's way through (`how`: kept, or skipped and why; `moved` what retarget_copy
/// did). A kept hit is remembered for its outcome (pipeline_after).
pub(super) fn way(hit: &Handle, attack: &Handle, target: &Handle, kept: bool, how: &str, moved: &str) {
    let stroke = stroke_of(attack);
    let side = stroke.map_or(-1, |t| t.0);
    let line = with(|s| {
        if kept {
            s.kept.retain(|k| k.2.elapsed().as_secs_f64() < 10.0);
            if s.kept.len() >= 32 {
                s.kept.remove(0);
            }
            s.kept.push((hit.instance as usize, side, std::time::Instant::now()));
        }
        s.ways += 1;
        s.ways <= LINES
    });
    if !line {
        return;
    }
    let (state, h) = person(target);
    let whose = match stroke {
        Some((side, number, _)) => format!("the {} stroke's (attack {number})", side_name(side)),
        None => String::from("a stroke's not known here (the game's own attack, or one made before slow motion)"),
    };
    cvr_host::log!("[slow-melee] the game took {whose} hit on a person {state} ({}): {how}{moved} (SLO-01)\n", health_text(h));
}

/// The hit's flags of note, with the game's reason for each ("DealNoDamage:dead").
fn flags_of(data: &Handle) -> String {
    const NAMES: [&str; 12] = [
        "DealNoDamage",
        "WasBlocked",
        "WasDeflected",
        "WasEvaded",
        "WasDodged",
        "ImmortalTarget",
        "TargetWasAlreadyDeadNoStatPool",
        "DamageNullified",
        "FriendlyFireIgnored",
        "Kill",
        "CriticalHit",
        "WeakspotHit",
    ];
    let values: Vec<(f64, &str)> = NAMES.iter().map(|n| (r::ev("hitFlag", n), *n)).filter(|(v, _)| *v >= 0.0).collect();
    let mut out = Vec::new();
    if let Some(list) = rt::field(data, "flags") {
        for i in 0..list.len().min(32) {
            let Some(e) = list.at(i) else { continue };
            let f = e.f("flag").and_then(|v| v.num()).unwrap_or(-1.0);
            let Some((_, name)) = values.iter().find(|(v, _)| *v == f) else { continue };
            let source = e.f("source").map(|v| v.text()).unwrap_or_default();
            out.push(if source.is_empty() || source == "None" { (*name).to_string() } else { format!("{name}:{source}") });
        }
    }
    if out.is_empty() {
        String::from("none of note")
    } else {
        out.join(" ")
    }
}

/// blade/hooks.rs pipeline_seen (after DamageSystem.ProcessPipeline): a hit the pipeline kept in slow motion -- the view
/// held from now (CAM-05: the game takes the hit, and V's animation answers it, on the world's clock), and what it did.
pub(super) fn pipeline_after(hit: &Handle) {
    let key = hit.instance as usize;
    let Some(side) = with(|s| s.kept.iter().position(|k| k.0 == key).map(|i| s.kept.remove(i).1)) else { return };
    if cvr_settings::melee_force::corpse_steady_on() {
        cvr_rig::vrik::shot_camera_hold::note_slow_melee();
    }
    let line = with(|s| {
        s.outcomes += 1;
        s.outcomes <= LINES
    });
    if !line {
        return;
    }
    let data = rt::field(hit, "attackData").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let computed = rt::field(hit, "attackComputed").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let target = rt::field(hit, "target").map(|v| v.handle()).unwrap_or_else(Handle::null);
    let damage = rt::num(&computed, "GetTotalAttackValue", &[A::N(r::ev("gamedataStatPoolType", "Health"))]).unwrap_or(-1.0);
    let (state, h) = person(&target);
    let blocked = !data.is_null() && (r::b(&data, "WasBlocked", &[]) || r::b(&data, "WasDeflectedAny", &[]));
    cvr_host::log!(
        "[slow-melee] {} hit: health damage {damage:.1}{}, flags {}; the person now {state} ({}) (SLO-01)\n",
        if side >= 0 { format!("the {} stroke's", side_name(side)) } else { String::from("a") },
        if blocked { ", blocked or deflected" } else { "" },
        flags_of(&data),
        health_text(h)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_time_spans_on_the_world_clock() {
        assert_eq!(world_secs(0.05, None), 0.05);
        assert!((world_secs(0.05, Some(0.15)) - 0.0075).abs() < 1e-12);
        // a dilation near zero is taken as LEAST
        assert!((world_secs(0.05, Some(0.0001)) - 0.0005).abs() < 1e-12);
        assert!((world_secs(0.05, Some(0.0)) - 0.0005).abs() < 1e-12);
    }
}
